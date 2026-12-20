use core::sync::atomic::{AtomicI64, Ordering};
use core::ops::{Add, Sub};
use core::ffi::c_long;

use crate::sys::windows::minwindef::*;
use crate::sys::windows::minwinbase::*;
use crate::sys::windows::profileapi::*;
use crate::sys::windows::time::*;
use super::{TimeDelta, FormatTime};

static FREQ: AtomicI64 = AtomicI64::new(0);
/// Returns number of ticks per second for QPC
fn get_freq() -> LARGE_INTEGER {
    let mut freq = FREQ.load(Ordering::Relaxed);

    if freq == 0 {
        // Initialize
        unsafe {
            // On Windows XP and later, QueryPerformanceFrequency always succeeds with valid parameters
            // and never returns zero, so the return value is not checked
            QueryPerformanceFrequency(&mut freq);
        }
        FREQ.store(freq, Ordering::Relaxed);
    }

    freq
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(LARGE_INTEGER);

const NANOS_PER_SEC: i64 = 1_000_000_000;
impl Instant {
    pub fn now() -> Instant {
        let mut li: LARGE_INTEGER = 0;
        unsafe { QueryPerformanceCounter(&mut li); }
        Instant(li)
    }

    pub fn duration_since(&self, earlier: Instant) -> TimeDelta {
        Instant(self.0 - earlier.0).as_duration()
    }

    fn as_duration(&self) -> TimeDelta {
        let freq = get_freq();
        // Need div_euclid because count may be negative
        let secs = self.0.div_euclid(freq);
        let nanos = self.0.rem_euclid(freq) * NANOS_PER_SEC / freq;
        TimeDelta::new_normalized(secs, nanos as u32)
    }

    fn from_duration(dur: TimeDelta) -> Instant {
        let secs = dur.as_secs();
        let nanos = dur.subsec_nanos() as i64;
        let freq = get_freq();
        Instant(secs * freq + nanos * freq / NANOS_PER_SEC)
    }
}

impl Add<TimeDelta> for Instant {
    type Output = Instant;
    fn add(self, rhs: TimeDelta) -> Instant {
        Instant(self.0 + Instant::from_duration(rhs).0)
    }
}

impl Sub<TimeDelta> for Instant {
    type Output = Instant;
    fn sub(self, rhs: TimeDelta) -> Instant {
        Instant(self.0 - Instant::from_duration(rhs).0)
    }
}

fn tm_to_formattime(tm: tm, gmtoff: c_long) -> FormatTime {
    FormatTime {
        year: tm.tm_year + 1900,
        mon: tm.tm_mon as u8,
        day: tm.tm_mday as u8,
        hour: tm.tm_hour as u8,
        min: tm.tm_min as u8,
        sec: tm.tm_sec as u8,
        weekday: tm.tm_wday as u8,
        tz_offset: gmtoff as i32,
    }
}

// TODO: these functions use crt. Should be replaced with winapi
pub fn gmtime(time: i64) -> Option<FormatTime> {
    unsafe {
        let mut t = tm::default();
        let ret = _gmtime64_s(&mut t, &time);
        if ret != 0 { return None; }
        Some(tm_to_formattime(t, 0))
    }
}

pub fn localtime(time: time_t) -> Option<FormatTime> {
    unsafe {
        let mut t = tm::default();
        let ret = _localtime64_s(&mut t, &time);
        if ret != 0 { return None; }

        // Retrieve gmtoff
        let mut gmtoff = 0;
        let ret = _get_timezone(&mut gmtoff);
        if ret != 0 { return None; }
        let mut dstbias = 0;
        let ret = _get_dstbias(&mut dstbias);
        if ret != 0 { return None; }
        // `_get_timezone` returns seconds WEST of UTC, and `tm_gmtoff` is seconds EAST of UTC. So, make it negative
        Some(tm_to_formattime(t, -(gmtoff + dstbias)))
    }
}

unsafe extern "system" {
    fn Sleep(
        /* [in] */ dwMilliseconds: DWORD
    );
}

pub fn sleep(dur: TimeDelta) {
    if dur.as_millis() < 0 {
        // skip sleeping if duration is negative
        if cfg!(debug_assertions) {
            panic!("cannot sleep for a negative duration");
        }
        return;
    }

    unsafe { Sleep(dur.as_millis() as DWORD); }
}

const WINDOWS_TICK: i64 = 10_000_000;
const SEC_TO_UNIX_EPOCH: i64 = 11644473600;
fn filetime_to_timedelta(ft: FILETIME) -> TimeDelta {
    let t = (ft.dwHighDateTime as i64) << 32 | ft.dwLowDateTime as i64;
    let relative_to_unix_100ns = t - SEC_TO_UNIX_EPOCH * WINDOWS_TICK;
    let secs = relative_to_unix_100ns / WINDOWS_TICK;
    let nanos = relative_to_unix_100ns % WINDOWS_TICK * 100;
    TimeDelta::new_normalized(secs, nanos as u32)
}

pub fn time() -> TimeDelta {
    let mut out = FILETIME::default();
    unsafe { GetSystemTimeAsFileTime(&mut out); }
    filetime_to_timedelta(out)
}
