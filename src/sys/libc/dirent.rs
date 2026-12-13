use core::ffi::{c_void, c_char, c_uchar, c_int, c_ushort};
pub type DIR = c_void;

unsafe extern "C" {
    /// The opendir() function opens a directory stream corresponding to the directory name, and returns a pointer to the directory stream
    pub fn opendir(dirname: *const c_char) -> *mut DIR;
    /// The readdir() function returns a pointer to a dirent structure representing the next directory entry in the directory stream pointed to by dirp. It returns NULL on reaching the end of the directory stream or if an error occurred.
    pub fn readdir64(dirp: *mut DIR) -> *mut dirent64;
    /// The closedir() function closes the directory stream associated with dirp. A successful call to closedir() also closes the underlying file descriptor associated with dirp. The directory stream descriptor dirp is not available after this call.
    pub fn closedir(dirp: *mut DIR) -> c_int;
}

#[cfg(target_os = "linux")]
crate::block! {
    use super::types::{ino64_t, off64_t};

    #[repr(C)]
    pub struct dirent64 {
        pub d_ino: ino64_t,
        pub d_off: off64_t,
        pub d_reclen: c_ushort,
        pub d_type: c_uchar,
        pub d_name: [c_char; 256],
    }
}

#[cfg(target_os = "android")]
#[repr(C)]
pub struct dirent64 {
    pub d_ino: u64,
    pub d_off: i64,
    pub d_reclen: c_ushort,
    pub d_type: c_uchar,
    pub d_name: [c_char; 256],
}

//pub const DT_UNKNOWN: c_uchar = 0;
//pub const DT_FIFO: c_uchar = 1;
//pub const DT_CHR: c_uchar = 2;
pub const DT_DIR: c_uchar = 4;
//pub const DT_BLK: c_uchar = 6;
pub const DT_REG: c_uchar = 8;
pub const DT_LNK: c_uchar = 10;
//pub const DT_SOCK: c_uchar = 12;
