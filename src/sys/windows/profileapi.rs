use super::minwindef::*;

unsafe extern "system" {
    /// Retrieves the current value of the performance counter
    pub fn QueryPerformanceCounter(
        /* [out] */ lpPerformanceCount: *mut LARGE_INTEGER
    ) -> BOOL;
    /// Retrieves the frequency of the performance counter
    pub fn QueryPerformanceFrequency(
        /* [out] */ lpFrequency: *mut LARGE_INTEGER
    ) -> BOOL;
}
