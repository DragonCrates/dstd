use core::ffi::{c_int, c_long};
use super::minwinbase::*;
use super::corecrt::errno_t;

pub type time_t = i64;

unsafe extern "system" {
    /// Converts a time_t time value to a tm structure
    pub fn _gmtime64_s(tmDest: *mut tm, sourceTime: *const time_t) -> errno_t;
    /// Converts a time value and corrects for the local time zone
    pub fn _localtime64_s(tmDest: *mut tm, sourceTime: *const time_t) -> errno_t;
    /// Retrieves the difference in seconds between coordinated universal time (UTC) and local time
    pub fn _get_timezone(seconds: *mut c_long) -> errno_t;
    /// Retrieves the number of seconds to add to the standard timezone to get the daylight savings version
    pub fn _get_dstbias(seconds: *mut c_long) -> errno_t;
    /// Retrieves the current system date and time. The information is in Coordinated Universal Time (UTC) format.
    pub fn GetSystemTimeAsFileTime(
        /* [out] */ lpSystemTimeAsFileTime: LPFILETIME
    );
}

#[derive(Default)]
#[repr(C)]
pub struct tm {
    pub tm_sec: c_int,
    pub tm_min: c_int,
    pub tm_hour: c_int,
    pub tm_mday: c_int,
    pub tm_mon: c_int,
    pub tm_year: c_int,
    pub tm_wday: c_int,
    pub tm_yday: c_int,
    pub tm_isdst: c_int,
}
