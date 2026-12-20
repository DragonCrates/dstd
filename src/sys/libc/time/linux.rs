use core::ffi::c_int;

/// Clock ID for the clock and timer functions
pub type clockid_t = c_int;
pub const CLOCK_REALTIME: clockid_t = 0;
pub const CLOCK_MONOTONIC: clockid_t = 1;
pub const TIMER_ABSTIME: c_int = 0x01;
