use core::ffi::{c_uint, c_long};
use crate::sys::libc::types::*;
use crate::sys::libc::time::timespec;

#[cfg(target_arch = "x86_64")]
crate::block! {
    type ino_t = u64;
    type nlink_t = u64;
    type off_t = i64;
    type blksize_t = c_long;
    type blkcnt_t = i64;

    #[repr(C)]
    pub struct stat64 {
        pub st_dev: dev_t,
        pub st_ino: ino_t,
        pub st_nlink: nlink_t,

        pub st_mode: mode_t,
        pub st_uid: uid_t,
        pub st_gid: gid_t,
        __pad0: Padding<c_uint>,
        pub st_rdev: dev_t,
        pub st_size: off_t,
        pub st_blksize: blksize_t,
        pub st_blocks: blkcnt_t,

        pub st_atim: timespec,
        pub st_mtim: timespec,
        pub st_ctim: timespec,

        __unused: Padding<[c_long; 3]>,
    }
}

impl stat64 {
    pub fn st_mtime(&self) -> time_t { self.st_mtim.tv_sec }
    pub fn st_mtime_nsec(&self) -> c_long { self.st_mtim.tv_nsec }
}
