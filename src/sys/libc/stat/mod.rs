use core::ffi::{c_char, c_int};
use core::mem;
use super::types::mode_t;

#[cfg(all(target_os = "linux", target_env = "gnu"))]
crate::block! {
    mod glibc;
    pub use glibc::*;
}

#[cfg(all(target_os = "linux", target_env = "musl"))]
crate::block! {
    mod musl;
    pub use musl::*;
}

#[cfg(target_os = "android")]
crate::block! {
    mod android;
    pub use android::*;
}

impl Default for stat64 {
    fn default() -> stat64 {
        unsafe { mem::zeroed() }
    }
}

unsafe extern "C" {
    pub fn stat64(path: *const c_char, statbuf: *mut stat64) -> c_int;
    pub fn fstat64(fd: c_int, statbuf: *mut stat64) -> c_int;
}

pub const S_IFMT: mode_t = 0o00170000;
//pub const S_IFSOCK: mode_t = 0o0140000;
pub const S_IFLNK: mode_t = 0o0120000;
pub const S_IFREG: mode_t = 0o0100000;
//pub const S_IFBLK: mode_t = 0o0060000;
pub const S_IFDIR: mode_t = 0o0040000;
//pub const S_IFCHR: mode_t = 0o0020000;
//pub const S_IFIFO: mode_t = 0o0010000;
