use core::ffi::{c_int, c_long};
use crate::sys::libc::types::*;

#[cfg(target_arch = "aarch64")]
crate::block! {
    pub type ino_t = u64;
    pub type nlink_t = u32;
    pub type blksize_t = i32;
    pub type blkcnt64_t = i64;

    #[repr(C)]
    pub struct stat64 {
        pub st_dev: dev_t,
        pub st_ino: ino_t,
        pub st_mode: mode_t,
        pub st_nlink: nlink_t,
        pub st_uid: uid_t,
        pub st_gid: gid_t,
        pub st_rdev: dev_t,
        __pad1: Padding<dev_t>,
        pub st_size: off64_t,
        pub st_blksize: blksize_t,
        __pad2: Padding<c_int>,
        pub st_blocks: blkcnt64_t,
        pub st_atime: time_t,
        pub st_atime_nsec: c_long,
        pub st_mtime: time_t,
        pub st_mtime_nsec: c_long,
        pub st_ctime: time_t,
        pub st_ctime_nsec: c_long,
        __unused: Padding<[c_int; 2]>,
    }
}

impl stat64 {
    pub fn st_mtime(&self) -> time_t { self.st_mtime }
    pub fn st_mtime_nsec(&self) -> c_long { self.st_mtime_nsec }
}
