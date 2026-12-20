use core::ffi::{c_int, c_char, c_void};
use core::ptr::addr_of;

use crate::io::{self, Error, SeekFrom};
use crate::os_str::{OsChar, OsStr, OsStrBuf};
use crate::sys::libc::Fd;
use crate::sys::libc::fcntl::{self, open};
use crate::sys::libc::unistd::{read, write, lseek, close};
use crate::sys::libc::stat::*;
use crate::sys::libc::dirent::*;
use crate::sys::libc::errno::errno;
use crate::time::TimeDelta;

use super::{OpenOptions, Metadata, FileType};

pub type RawHandle = Fd;

fn opts_to_flags(opts: &OpenOptions) -> c_int {
    let mut flags = fcntl::O_CLOEXEC;
    match (opts.read, opts.write) {
        (false, false) => flags |= fcntl::O_RDONLY,
        (true, false) => flags |= fcntl::O_RDONLY,
        (false, true) => flags |= fcntl::O_WRONLY,
        (true, true) => flags |= fcntl::O_RDWR,
    }
    if opts.append { flags |= fcntl::O_APPEND; }
    if opts.truncate { flags |= fcntl::O_TRUNC; }
    if opts.create { flags |= fcntl::O_CREAT; }
    if opts.excl { flags |= fcntl::O_EXCL; }
    flags
}

#[derive(Debug)]
pub struct File {
    fd: Fd,
}

impl File {
    pub fn open(name: &OsStr, opts: &OpenOptions) -> io::Result<File> {
        let flags = opts_to_flags(opts);
        let fd = unsafe { open(name.as_ptr() as *const c_char, flags, 0o666) };
        if fd == -1 { return Err(Error::last_os_error()); }
        Ok(File { fd })
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        let mut s = stat64::default();
        let ret = unsafe { fstat64(self.fd, &mut s) };
        if ret == -1 { return Err(Error::last_os_error()); }

        Ok(Metadata {
            file_type: FileType {
                is_file: (s.st_mode & S_IFMT) == S_IFREG,
                is_dir: (s.st_mode & S_IFMT) == S_IFDIR,
                is_symlink: (s.st_mode & S_IFMT) == S_IFLNK,
            },
            size: s.st_size as u64,
            modified: TimeDelta::new(s.st_mtime(), s.st_mtime_nsec() as u32),
        })
    }

    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        let ret = unsafe { read(self.fd, buf.as_mut_ptr() as *mut c_void, buf.len()) };
        if ret == -1 { return Err(Error::last_os_error()); }
        Ok(ret as usize)
    }

    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        let ret = unsafe { write(self.fd, buf.as_ptr() as *const c_void, buf.len()) };
        if ret == -1 { return Err(Error::last_os_error()); }
        Ok(ret as usize)
    }

    pub fn seek(&self, pos: SeekFrom) -> io::Result<u64> {
        let (offset, whence) = pos.to_flags();
        let ret = unsafe { lseek(self.fd, offset, whence) };
        if ret == -1 { return Err(Error::last_os_error()); }
        Ok(ret as u64)
    }
}

impl Drop for File {
    fn drop(&mut self) {
        unsafe { close(self.fd); }
    }
}

pub fn metadata(name: &OsStr) -> io::Result<Metadata> {
    let mut s = stat64::default();
    let ret = unsafe { stat64(name.as_ptr() as *const c_char, &mut s) };
    if ret == -1 { return Err(Error::last_os_error()); }

    Ok(Metadata {
        file_type: FileType {
            is_file: (s.st_mode & S_IFMT) == S_IFREG,
            is_dir: (s.st_mode & S_IFMT) == S_IFDIR,
            is_symlink: (s.st_mode & S_IFMT) == S_IFLNK,
        },
        size: s.st_size as u64,
        modified: TimeDelta::new(s.st_mtime(), s.st_mtime_nsec() as u32),
    })
}

#[derive(Debug)]
pub struct ReadDir {
    dir: *mut DIR
}

pub fn read_dir(name: &OsStr) -> io::Result<ReadDir> {
    let dir = unsafe { opendir(name.as_ptr() as *const c_char) };
    if dir.is_null() { return Err(Error::last_os_error()); }
    Ok(ReadDir { dir })
}

impl ReadDir {
    pub fn next_entry(&mut self) -> Option<io::Result<DirEntry>> {
        unsafe { *errno() = 0; }
        let dirent = unsafe { readdir64(self.dir) };
        if dirent.is_null() {
            let errno = io::last_os_error();
            if errno == 0 {
                return None;
            } else {
                return Some(Err(Error::from_raw_os_error(errno)));
            }
        }

        let d_type = unsafe { (*dirent).d_type };
        Some(Ok(DirEntry {
            file_type: FileType {
                is_file: d_type == DT_REG,
                is_dir: d_type == DT_DIR,
                is_symlink: d_type == DT_LNK,
            },
            // Take addr of dirent.d_name -> make OsStr -> turn into OsStrBuf
            file_name: unsafe { OsStr::from_ptr(addr_of!((*dirent).d_name[0]) as *const OsChar).into() },
        }))
    }
}

impl Drop for ReadDir {
    fn drop(&mut self) {
        unsafe { closedir(self.dir); }
    }
}

pub struct DirEntry {
    file_type: FileType,
    file_name: OsStrBuf,
}

impl DirEntry {
    pub fn file_type(&self) -> FileType {
        self.file_type.clone()
    }

    pub fn file_name(&self) -> OsStrBuf {
        self.file_name.clone()
    }
}
