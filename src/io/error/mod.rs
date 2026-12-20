use core::fmt::{self, Debug, Display};
use core::str::Utf8Error;
use core::ptr::NonNull;

use crate::os_str::OsStrError;

#[cfg(windows)]
crate::block! {
    mod windows;
    use windows as sys;
}

#[cfg(unix)]
crate::block! {
    mod unix;
    use unix as sys;
}

mod ai_error;
pub(crate) use ai_error::AiError;
mod kind;
pub use kind::ErrorKind;
mod repr;
use repr::Repr;
mod custom_data;
use custom_data::CustomData;

/// Raw OS error type. `c_int` on Linux and `DWORD` on Windows
pub type RawError = sys::RawError;

/// Retrieves the last OS error
///
/// This is equivalent to calling `GetLastError()` on Windows or dereferencing `errno` on Unix platforms
pub fn last_os_error() -> RawError {
    sys::last_os_error()
}

/// Result type alias for I/O operations
pub type Result<T> = core::result::Result<T, Error>;

/// The error of any I/O operations
pub struct Error {
    repr: Repr,
}

impl Error {
    /// Constructs a new error from a raw OS error
    pub fn from_raw_os_error(code: RawError) -> Error {
        Error { repr: Repr::new_os(code) }
    }

    /// Retrieves the last OS error
    pub fn last_os_error() -> Error {
        Error::from_raw_os_error(last_os_error())
    }

    /// Returns the corresponding [`ErrorKind`] for this error
    pub fn kind(&self) -> ErrorKind {
        match self.repr.decode() {
            ErrorData::Os(os) => sys::os_to_errorkind(os),
            ErrorData::Simple(kind) => kind,
            ErrorData::SimpleMessage(msg) => msg.kind,
            ErrorData::Custom(custom) => custom.get_kind(),
        }
    }

    /// Returns the container raw OS error if it was one
    /// # Example
    /// ```
    /// # use dstd::io::Error;
    /// let errno = Error::last_os_error().raw_os_error().unwrap();
    /// println!("Errno: {errno}");
    /// ```
    pub fn raw_os_error(&self) -> Option<RawError> {
        match self.repr.decode() {
            ErrorData::Os(err) => Some(err),
            _ => None,
        }
    }

    /// Constructs an error from an [`ErrorKind`]
    ///
    /// This function does not allocate on heap
    pub const fn simple(kind: ErrorKind) -> Error {
        Error { repr: Repr::new_simple(kind) }
    }

    /// Constructs an error from a custom error type
    ///
    /// This function allocates on heap
    pub fn new<E>(kind: ErrorKind, err: E) -> Error
    where
        E: core::error::Error + Send + Sync + 'static
    {
        let custom = Custom(CustomData::new(kind, err));
        let repr = Repr::new_custom(custom);
        Error { repr }
    }

    /// Shorthand for [`Error::new`] with [`ErrorKind::Other`]
    pub fn other<E>(err: E) -> Error
    where
        E: core::error::Error + Send + Sync + 'static
    {
        Error::new(ErrorKind::Other, err)
    }

    pub(crate) const fn from_const(msg: &'static SimpleMessage) -> Error {
        Error { repr: Repr::new_simple_message(msg) }
    }
}

impl Drop for Error {
    #[allow(clippy::single_match)]
    fn drop(&mut self) {
        match self.repr.decode() {
            ErrorData::Custom(custom) => unsafe { CustomData::drop(custom.0) },
            _ => {}
        }
    }
}

enum ErrorData {
    Os(RawError),
    Simple(ErrorKind),
    SimpleMessage(&'static SimpleMessage),
    Custom(Custom),
}

pub(crate) struct SimpleMessage {
    pub(crate) kind: ErrorKind,
    pub(crate) msg: &'static str,
}

struct Custom(NonNull<CustomData>);

// SAFETY: CustomData is Send + Sync
unsafe impl Send for Custom {}
unsafe impl Sync for Custom {}

impl Custom {
    fn get_err(&self) -> &(dyn core::error::Error + Send + Sync + 'static) {
        unsafe { &*CustomData::get(self.0) }
    }

    fn get_kind(&self) -> ErrorKind {
        unsafe { CustomData::kind(self.0) }
    }
}

impl Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.repr.decode() {
            ErrorData::Os(errno) => f.debug_struct("Os")
                .field("code", &errno)
                .field("msg", &sys::strerror(errno))
                .finish(),
            ErrorData::Simple(kind) => f.debug_tuple("Kind")
                .field(&kind)
                .finish(),
            ErrorData::SimpleMessage(msg) => f.debug_struct("Error")
                .field("kind", &msg.kind)
                .field("message", &msg.msg)
                .finish(),
            ErrorData::Custom(custom) => Debug::fmt(&custom.get_err(), f),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.repr.decode() {
            ErrorData::Os(errno) => f.write_str(&sys::strerror(errno)),
            ErrorData::Simple(kind) => Display::fmt(&kind, f),
            ErrorData::SimpleMessage(msg) => f.write_str(msg.msg),
            ErrorData::Custom(custom) => Display::fmt(&custom.get_err(), f),
        }
    }
}

impl core::error::Error for Error {}

impl From<Utf8Error> for Error {
    fn from(_value: Utf8Error) -> Error {
        const_error!(ErrorKind::InvalidData, "stream did not contain valid utf-8 data")
    }
}

impl From<OsStrError> for Error {
    fn from(value: OsStrError) -> Error {
        match value {
            OsStrError::NotTerminated => const_error!(ErrorKind::InvalidData, "c string was not null terminated"),
            OsStrError::HasZeroes => const_error!(ErrorKind::InvalidData, "c string has zeroes before null terminator"),
        }
    }
}

impl From<ErrorKind> for Error {
    fn from(value: ErrorKind) -> Error {
        Error::simple(value)
    }
}

macro_rules! const_error {
    ($kind:expr, $msg:literal) => {{
        use $crate::io::SimpleMessage;
        const SIMPLE_MESSAGE: SimpleMessage = SimpleMessage {
            kind: $kind,
            msg: $msg,
        };
        $crate::io::Error::from_const(&SIMPLE_MESSAGE)
    }}
}
pub(crate) use const_error;

#[cfg(test)]
mod tests {
    extern crate alloc;
    use super::*;

    #[test]
    fn error_from_error_kind() {
        let e: Error = ErrorKind::NotFound.into();
        assert_eq!(e.kind(), ErrorKind::NotFound);
        assert_eq!(e.raw_os_error(), None);
    }

    #[test]
    fn error_simple() {
        let e = Error::simple(ErrorKind::PermissionDenied);
        assert_eq!(e.kind(), ErrorKind::PermissionDenied);
        assert_eq!(e.raw_os_error(), None);
    }

    #[test]
    fn error_from_raw_os_error() {
        let e = Error::from_raw_os_error(0);
        assert_eq!(e.raw_os_error(), Some(0));
    }

    #[test]
    fn error_new_and_other() {
        use alloc::string::ToString;

        #[derive(Debug)]
        struct MyErr(&'static str);
        impl core::fmt::Display for MyErr {
            fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
                f.write_str(self.0)
            }
        }
        impl core::error::Error for MyErr {}

        let e = Error::new(ErrorKind::Interrupted, MyErr("custom"));
        assert_eq!(e.kind(), ErrorKind::Interrupted);
        assert_eq!(e.raw_os_error(), None);
        assert_eq!(e.to_string(), "custom");

        let e2 = Error::other(MyErr("other"));
        assert_eq!(e2.kind(), ErrorKind::Other);
        assert_eq!(e2.raw_os_error(), None);
        assert_eq!(e2.to_string(), "other");
    }

    #[test]
    fn custom_error_drops_inner() {
        use core::sync::atomic::{AtomicUsize, Ordering};

        static DROP_COUNT: AtomicUsize = AtomicUsize::new(0);

        #[derive(Debug)]
        struct DropTracker;
        impl core::fmt::Display for DropTracker {
            fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
                f.write_str("drop tracker")
            }
        }
        impl core::error::Error for DropTracker {}
        impl Drop for DropTracker {
            fn drop(&mut self) {
                DROP_COUNT.fetch_add(1, Ordering::SeqCst);
            }
        }

        let e = Error::new(ErrorKind::Other, DropTracker);
        assert_eq!(DROP_COUNT.load(Ordering::SeqCst), 0);

        drop(e);
        assert_eq!(DROP_COUNT.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn error_debug_display() {
        use alloc::format;
        let e = Error::simple(ErrorKind::NotFound);
        let _ = format!("{:?}", e);
        let _ = format!("{}", e);

        let e2 = Error::from_raw_os_error(12345);
        let _ = format!("{:?}", e2);
        let _ = format!("{}", e2);
    }

    #[test]
    #[allow(invalid_from_utf8)]
    fn error_from_utf8_error() {
        let bytes = [0xFF, 0xFE];
        let err = core::str::from_utf8(&bytes).unwrap_err();
        let e: Error = err.into();
        assert_eq!(e.kind(), ErrorKind::InvalidData);
    }

    #[test]
    fn test_const_error() {
        use alloc::string::ToString;

        let e = const_error!(ErrorKind::InvalidData, "error test");
        assert_eq!(e.kind(), ErrorKind::InvalidData);
        assert_eq!(e.to_string(), "error test");
    }
}
