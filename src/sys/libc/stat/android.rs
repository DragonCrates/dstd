use core::ffi::{c_int, c_uint, c_long, c_ulong};
use crate::sys::libc::types::*;

#[cfg(target_arch = "aarch64")]
#[repr(C)]
pub struct stat64 {
    pub st_dev: dev_t,
    pub st_ino: ino_t,
    pub st_mode: c_uint,
    pub st_nlink: nlink_t,
    pub st_uid: uid_t,
    pub st_gid: gid_t,
    pub st_rdev: dev_t,
    __pad1: Padding<c_ulong>,
    pub st_size: off64_t,
    pub st_blksize: c_int,
    __pad2: Padding<c_int>,
    pub st_blocks: c_long,
    pub st_atime: time_t,
    pub st_atime_nsec: c_long,
    pub st_mtime: time_t,
    pub st_mtime_nsec: c_long,
    pub st_ctime: time_t,
    pub st_ctime_nsec: c_long,
    __unused4: Padding<c_uint>,
    __unused5: Padding<c_uint>,
}

impl stat64 {
    pub fn st_mtime(&self) -> time_t { self.st_mtime }
    pub fn st_mtime_nsec(&self) -> c_long { self.st_mtime_nsec }
}
