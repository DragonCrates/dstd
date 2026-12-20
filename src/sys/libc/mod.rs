#![allow(non_camel_case_types)]
#![allow(clippy::upper_case_acronyms)]

pub type Fd = core::ffi::c_int;
pub type c_ssize_t = isize;
pub type c_size_t = usize;

pub mod dirent;
pub mod errno;
pub mod fcntl;
pub mod socket;
pub mod stat;
pub mod time;
pub mod types;
pub mod unistd;
