use core::fmt;

use crate::io::{self, Read, Write, Seek, SeekFrom};
use crate::os_str::{OsChar, OsStrBuf, TryIntoOs};
use crate::sync::Arc;
use crate::time::{SystemTime, TimeDelta};

#[cfg(windows)]
crate::block! {
    mod windows;
    use windows as sys;
}

#[cfg(unix)]
crate::block! {
    mod unix;
    use unix as sys;
}

pub type RawHandle = sys::RawHandle;

#[derive(Default)]
pub struct OpenOptions {
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    excl: bool,
}

impl OpenOptions {
    pub fn new() -> OpenOptions {
        OpenOptions::default()
    }

    pub fn read(&mut self, val: bool) -> &mut OpenOptions {
        self.read = val;
        self
    }

    pub fn write(&mut self, val: bool) -> &mut OpenOptions {
        self.write = val;
        self
    }

    pub fn append(&mut self, val: bool) -> &mut OpenOptions {
        self.append = val;
        self
    }

    pub fn truncate(&mut self, val: bool) -> &mut OpenOptions {
        self.truncate = val;
        self
    }

    pub fn create(&mut self, val: bool) -> &mut OpenOptions {
        self.create = val;
        self
    }

    pub fn create_new(&mut self, val: bool) -> &mut OpenOptions {
        if val { self.create = true; }
        self.excl = val;
        self
    }

    pub fn open<T: TryIntoOs>(&self, name: T) -> io::Result<File> {
        let name_os = name.try_into_os()?;

        let file = sys::File::open(&name_os, self)?;
        Ok(File { file })
    }
}

pub struct File {
    file: sys::File,
}

impl File {
    pub fn options() -> OpenOptions {
        OpenOptions::new()
    }

    pub fn create<T: TryIntoOs>(name: T) -> io::Result<File> {
        File::options().write(true).create(true).truncate(true).open(name)
    }

    pub fn create_new<T: TryIntoOs>(name: T) -> io::Result<File> {
        File::options().write(true).create_new(true).open(name)
    }

    pub fn open<T: TryIntoOs>(name: T) -> io::Result<File> {
        File::options().read(true).open(name)
    }

    /// Returns metadata for this file. Equivalent to calling `fstat`
    pub fn metadata(&self) -> io::Result<Metadata> {
        self.file.metadata()
    }

    /// Read data from this file. Unlike [`Read::read`], this method does not require a `&mut` reference
    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }

    /// Write data to this file. Unlike [`Write::write`], this method does not require a `&mut` reference
    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        self.file.write(buf)
    }

    /// Seeks this file. Unlike [`Seek::seek`], this method does not require a `&mut` reference
    pub fn seek(&self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.file.write(buf)
    }
}

impl Seek for File {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.file.fmt(f)
    }
}

/// File information returned by the [`metadata`] call
#[derive(Debug, Clone)]
pub struct Metadata {
    file_type: FileType,
    size: u64,
    modified: TimeDelta,
}

impl Metadata {
    /// Returns the file type for this metadata
    pub fn file_type(&self) -> FileType {
        self.file_type.clone()
    }

    /// Returns `true` if this file is a directory
    pub fn is_dir(&self) -> bool {
        self.file_type.is_dir
    }

    /// Returns the total size of this file in bytes
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> u64 {
        self.size
    }

    /// Returns the modification time of this file
    pub fn modified(&self) -> SystemTime {
        SystemTime::from_duration(self.modified)
    }
}

/// Queries the filesystem to get information about the file `name`
///
/// This function traverses symlinks - it is equivalent to the `stat` call
pub fn metadata<T: TryIntoOs>(name: T) -> io::Result<Metadata> {
    let name_os = name.try_into_os()?;
    sys::metadata(&name_os)
}

/// Iterator over directory entries. Returned by [`read_dir`]
#[derive(Debug)]
pub struct ReadDir {
    read_dir: sys::ReadDir,
    name: Arc<OsStrBuf>,
}

/// Returns an iterator over directory entries
///
/// The iterator yields [`DirEntry`] objects. This function is equivalent to the `opendir` call
pub fn read_dir<T: TryIntoOs>(name: T) -> io::Result<ReadDir> {
    let name_os = name.try_into_os()?;
    let read_dir = sys::read_dir(&name_os)?;
    Ok(ReadDir { read_dir, name: Arc::new(name_os) })
}

impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;
    fn next(&mut self) -> Option<io::Result<DirEntry>> {
        let entry = match self.read_dir.next_entry() {
            Some(entry) => match entry {
                Ok(entry) => entry,
                Err(err) => return Some(Err(err)),
            }
            None => return None,
        };

        Some(Ok(DirEntry {
            file_type: entry.file_type(),
            path: Arc::clone(&self.name),
            name: entry.file_name(),
        }))
    }
}

/// Entries returned by the [`ReadDir`] iterator
pub struct DirEntry {
    file_type: FileType,
    path: Arc<OsStrBuf>,
    name: OsStrBuf,
}

impl DirEntry {
    /// Returns the file type of this entry
    pub fn file_type(&self) -> FileType {
        self.file_type.clone()
    }

    /// Returns the file name of this entry
    pub fn file_name(&self) -> OsStrBuf {
        self.name.clone()
    }

    /// Returns the relative file path to this entry
    ///
    /// This path is made by joining the original path to [`read_dir`] with the filename of this entry
    pub fn path(&self) -> OsStrBuf {
        let mut buf = (*self.path).clone();
        if buf.as_chars().last().copied() != Some(b'/' as OsChar) {
            buf.push(b'/' as OsChar);
        }
        buf.push_os_str(&self.name);
        buf
    }
}

/// A structure representing the file type
#[derive(Debug, Clone)]
pub struct FileType {
    is_file: bool,
    is_dir: bool,
    is_symlink: bool,
}

impl FileType {
    /// Returns `true` if this file is indeed a file
    pub fn is_file(&self) -> bool {
        self.is_file
    }

    /// Returns `true` if this file is a directory
    pub fn is_dir(&self) -> bool {
        self.is_dir
    }

    /// Returns `true` if this file is a symlink
    pub fn is_symlink(&self) -> bool {
        self.is_symlink
    }
}
