use core::ffi::{c_int, c_long, c_char};

#[cfg(any(target_os = "linux", target_os = "android"))]
crate::block! {
    mod linux;
    pub use linux::*;
}

pub type time_t = i64;

#[derive(Default)]
#[repr(C)]
pub struct tm {
    /// [0, 60] Seconds
    pub tm_sec: c_int,
    /// [0, 59] Minutes
    pub tm_min: c_int,
    /// [0, 23] Hour
    pub tm_hour: c_int,
    /// [1, 31] Day of the month
    pub tm_mday: c_int,
    /// [0, 11] Month (January = 0)
    pub tm_mon: c_int,
    /// Year minus 1900
    pub tm_year: c_int,
    /// [0, 6] Day of the week (Sunday = 0)
    pub tm_wday: c_int,
    /// [0, 365] Day of the year (Jan/01 = 0)
    pub tm_yday: c_int,
    /// Daylight savings flag
    pub tm_isdst: c_int,
    /// Seconds East of UTC
    pub tm_gmtoff: c_long,
    /// Timezone abbreviation
    pub tm_zone: *const c_char,
}

#[derive(Default)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: time_t,
    pub tv_nsec: c_long,
}

unsafe extern "C" {
    /// Retrieve the time of the specified clock clockid
    pub fn clock_gettime(clockid: clockid_t, tp: *mut timespec) -> c_int;
    /// High-resolution sleep with specifiable clock
    pub fn clock_nanosleep(
        clockid: clockid_t,
        flags: c_int,
        t: *const timespec,
        remain: *mut timespec,
    ) -> c_int;
    /// Converts the calendar time timep to broken-down time representation, expressed in Coordinated Universal Time (UTC)
    pub fn gmtime_r(timep: *const time_t, result: *mut tm) -> *mut tm;
    /// Converts the calendar time timep to broken-down time representation, expressed relative to the user's specified timezone
    pub fn localtime_r(timep: *const time_t, result: *mut tm) -> *mut tm;
}
