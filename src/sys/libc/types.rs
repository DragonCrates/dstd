use core::mem::MaybeUninit;

pub type Padding<T> = MaybeUninit<T>;

pub use super::time::time_t;
pub type uid_t = u32;
pub type gid_t = u32;

#[cfg(target_os = "linux")]
crate::block! {
    pub type dev_t = u64;
    pub type mode_t = u32;
    pub type ino_t = u64;
    pub type ino64_t = u64;
    pub type blkcnt_t = i64;
    pub type off_t = i64;
    pub type off64_t = i64;
}

#[cfg(target_os = "android")]
crate::block! {
    use core::ffi::c_ulong;
    pub type dev_t = c_ulong;
    pub type ino_t = c_ulong;
    //pub type ino64_t = u64;
    pub type nlink_t = u32;

    #[cfg(target_pointer_width = "32")]
    crate::block! {
        pub type mode_t = u16;

        use core::ffi::c_longlong;
        pub type off64_t = c_longlong;
    }

    #[cfg(target_pointer_width = "64")]
    crate::block! {
        pub type mode_t = u32;
        pub type off64_t = i64;
    }
}
