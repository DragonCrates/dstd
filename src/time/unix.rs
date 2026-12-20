use core::ptr;
use core::ffi::c_long;
use core::ops::{Add, Sub};

use super::{TimeDelta, FormatTime};
use crate::io::Error;
use crate::sys::libc::errno;
use crate::sys::libc::time::*;

// TimeDelta is equal to a timespec
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(TimeDelta);

impl Instant {
    pub fn now() -> Instant {
        let mut out = timespec::default();
        let ret = unsafe { clock_gettime(
            CLOCK_MONOTONIC, // clockid
            &mut out, // tp
        ) };
        assert!(ret != -1, "clock_gettime failed: {}", Error::last_os_error());
        Instant(TimeDelta::new_normalized(out.tv_sec, out.tv_nsec as u32))
    }

    pub fn duration_since(&self, earlier: Instant) -> TimeDelta {
        self.0 - earlier.0
    }
}

impl Add<TimeDelta> for Instant {
    type Output = Instant;
    fn add(self, rhs: TimeDelta) -> Instant {
        Instant(self.0 + rhs)
    }
}

impl Sub<TimeDelta> for Instant {
    type Output = Instant;
    fn sub(self, rhs: TimeDelta) -> Instant {
        Instant(self.0 - rhs)
    }
}

fn tm_to_formattime(tm: tm) -> FormatTime {
    FormatTime {
        year: tm.tm_year + 1900,
        mon: tm.tm_mon as u8,
        day: tm.tm_mday as u8,
        hour: tm.tm_hour as u8,
        min: tm.tm_min as u8,
        sec: tm.tm_sec as u8,
        weekday: tm.tm_wday as u8,
        tz_offset: tm.tm_gmtoff as i32,
    }
}

pub fn gmtime(time: i64) -> Option<FormatTime> {
    let mut tm = tm::default();
    let ret = unsafe { gmtime_r(
        &time, // timep
        &mut tm, // result
    ) };
    if ret.is_null() { return None; }
    Some(tm_to_formattime(tm))
}

pub fn localtime(time: i64) -> Option<FormatTime> {
    let mut tm = tm::default();
    let ret = unsafe { localtime_r(
        &time, // timep
        &mut tm, // result
    ) };
    if ret.is_null() { return None; }
    Some(tm_to_formattime(tm))
}

pub fn sleep(dur: TimeDelta) {
    if dur.as_millis() < 0 {
        // skip sleeping if duration is negative
        if cfg!(debug_assertions) {
            panic!("cannot sleep for a negative duration");
        }
        return;
    }

    let start = Instant::now().0;
    let end = start + dur;
    let end = timespec {
        tv_sec: end.as_secs(),
        tv_nsec: end.subsec_nanos() as c_long,
    };
    loop {
        let res = unsafe { clock_nanosleep(
            CLOCK_MONOTONIC, // clockid
            TIMER_ABSTIME, // flags
            &end, // t
            ptr::null_mut(), // remain
        ) };
        if res == 0 {
            break;
        } else if res == errno::EINTR {
            // interrupted by signal
        } else {
            panic!("clock_nanosleep failed: {}", Error::from_raw_os_error(res));
        }
    }
}

pub fn time() -> TimeDelta {
    let mut out = timespec::default();
    let ret = unsafe { clock_gettime(
        CLOCK_REALTIME, // clockid
        &mut out, // tp
    ) };
    assert!(ret != -1, "clock_gettime failed: {}", Error::last_os_error());
    TimeDelta::new_normalized(out.tv_sec, out.tv_nsec as u32)
}
