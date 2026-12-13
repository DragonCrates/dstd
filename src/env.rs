//! Process environment functions

extern crate alloc;
use alloc::string::{String, ToString};

use crate::os_str::{OsStr, OsStrBuf, OsChar};

// TODO windows.rs unix.rs
#[cfg(unix)]
crate::block! {
    unsafe extern "C" {
        fn getenv(name: *const u8) -> *mut u8;
        static environ: *const *const u8;
    }

    fn getenviron() -> *const *const u8 {
        unsafe { environ }
    }
}
#[cfg(windows)]
crate::block! {
    unsafe extern "system" {
        #[link_name = "_wgetenv"]
        fn getenv(name: *const u16) -> *mut u16;
        fn __p__wenviron() -> *const *const *const u16;
    }

    fn getenviron() -> *const *const u16 {
        unsafe {
            let mut wenviron = *__p__wenviron();
            // wenviron is not initialized in programs that use main instead of wmain
            if wenviron.is_null() {
                getenv([0].as_ptr());
                wenviron = *__p__wenviron();
            }
            wenviron
        }
    }
}

pub(crate) static mut ARGS: &[*const OsChar] = &[];

/// Iterator that returns commandline args. Returned by [`args`]
pub struct Args {
    index: usize,
}

/// Returns commandline arguments
/// # Example
/// ```
/// # use dstd::println;
/// use dstd::env;
/// for arg in env::args() {
///     println!("{arg}");
/// }
/// ```
pub fn args() -> Args {
    Args { index: 0 }
}

impl Iterator for Args {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        let args = unsafe { ARGS };
        let ptr = args.get(self.index)?;
        self.index += 1;

        let s = unsafe { OsStr::from_ptr(*ptr) };
        Some(s.to_utf8().unwrap().into_owned())
    }
}

/// Iterator that returns environment variables
pub struct Vars {
    i: *const *const OsChar,
}

/// Returns env vars
pub fn vars() -> Vars {
    Vars { i: getenviron() }
}

impl Iterator for Vars {
    type Item = (String, String);

    fn next(&mut self) -> Option<(String, String)> {
        let ptr = unsafe { *self.i };
        if ptr.is_null() { return None; }
        self.i = unsafe { self.i.add(1) };

        let os_str = unsafe { OsStr::from_ptr(ptr) };
        let s = os_str.to_utf8().unwrap();
        let eq = s.find('=').unwrap();
        let name = s[..eq].to_string();
        let value = s[eq+1..].to_string();
        Some((name, value))
    }
}

/// Retrieves env var by name
/// # Panics
/// Function panics when variable's value contains invalid unicode
pub fn var(name: &str) -> Option<String> {
    // Variables with '\0' inside the name never exist, so we return `None`
    let name_os = OsStrBuf::from_str(name).ok()?;

    let ret = unsafe { getenv(name_os.as_ptr()) };
    if ret.is_null() { return None; }

    let ret_os = unsafe { OsStr::from_ptr(ret) };
    let ret_str = ret_os.to_utf8().unwrap().into_owned();
    Some(ret_str)
}

// TODO: ArgsOs, VarsOs, var_os
// TODO: implement Index for Args
// TODO: on linux, add to initialization vector (__attribute__((constructor)))

// TODO: unsafe setenv
