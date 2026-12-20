//! OS string, a `&CStr` made of TCHARs

use core::slice;
use core::fmt::{self, Write};
use core::error::Error;
use core::mem;
use core::ops::{Deref, Index};
use core::str::Utf8Error;
use core::num::NonZeroU8;
use core::ops::Add;
use core::cmp::Ordering;

extern crate alloc;
use alloc::string::FromUtf16Error;
use alloc::borrow::{ToOwned, Cow, Borrow};
use alloc::vec;
use alloc::vec::Vec;
use alloc::string::String;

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

/// Character that uses platform-dependent encoding
/// - On Windows, it is [`u16`]
/// - On Unix platforms, it is [`u8`]
pub type OsChar = sys::OsChar;

/// Reference to a platform-native ffi string
/// - On Unix systems, strings are arbitraty byte sequences that are expected to use at least partially valid UTF-8 encoding
/// - On Windows, native strings use UTF-16 encoding but may contain arbitrary 16-bit values
/// - In Rust, [`String`]s are always valid UTF-8 and may contain zeros
///
/// Unlike std's `OsStr`, this type DOES NOT contain a superset of UTF-8. It always uses encoding provided by current platform and can be cast to `*const u8` (unix) or `LPCWSTR` (windows) without conversion. It is always null-terminated
///
/// Think of it as of a `&CStr` made of TCHARs
// As in std, repr(transparent) is an implementation detail needed for conversion from &[u8], and is not a stable API guarantee
#[repr(transparent)]
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct OsStr {
    inner: [OsChar],
}

impl OsStr {
    /// Constructs a new `OsStr` from a given slice
    /// # Safety
    /// Slice has to be zero terminated. If it contains other zeroes, it will be truncated - it is not a memory safety error, but is a severe logic error. You should almost always use the [`OsStr::new`] method
    pub const unsafe fn new_unchecked(slice: &[OsChar]) -> &OsStr {
        // safe as long as it is repr(transparent)
        unsafe { mem::transmute(slice) }
    }

    /// Constructs a new `OsStr` from a given slice, checking that a slice is valid
    /// # Errors
    /// Returns error if slice is not null terminated, or contains zeros other than null terminator
    pub fn new(slice: &[OsChar]) -> Result<&OsStr, OsStrError> {
        if slice.is_empty() { return Err(OsStrError::NotTerminated); }
        let last = slice.len() - 1;
        if slice[last] != 0 { return Err(OsStrError::NotTerminated); }
        for &c in &slice[..last] {
            if c == 0 { return Err(OsStrError::HasZeroes); }
        }
        // Everything clear
        Ok(unsafe { OsStr::new_unchecked(slice) })
    }

    /// Constructs a new `OsStr` from a given pointer to a null-terminated multibyte string (unix) or null-terminated wide string (windows)
    /// # Safety
    /// Pointer must contain a valid null-terminated string in platform encoding - `*char` on unix and `*wchar_t` on windows. Also make sure it didn't contain any zeroes before the null terminator - it is a logic error
    pub const unsafe fn from_ptr<'a>(ptr: *const OsChar) -> &'a OsStr {
        let mut i = ptr;
        unsafe {
            // Find the null terminator
            while *i != 0 { i = i.add(1); }
        }
        let len = unsafe { i.offset_from(ptr) };
        // add null terminator
        let len = len + 1;
        let slice = unsafe { slice::from_raw_parts(ptr, len as usize) };
        unsafe { OsStr::new_unchecked(slice) }
    }

    /// Converts this `OsStr` into a `*char` or `*wchar_t` pointer (depending on platform)
    pub const fn as_ptr(&self) -> *const OsChar {
        self.inner.as_ptr()
    }

    /// Attempts to decode the `OsStr` into [`&str`]. The resulting string does not contain the null-terminator. Returns [`Cow::Owned`] on Windows and [`Cow::Borrowed`] on Linux
    /// # Errors
    /// Returns error if it contains any invalid code points
    pub fn to_utf8(&self) -> Result<Cow<'_, str>, OsUtf8Error> {
        #[cfg(windows)]
        return Ok(Cow::Owned(String::from_utf16(self.as_chars())?));
        #[cfg(unix)]
        return Ok(Cow::Borrowed(str::from_utf8(self.as_chars())?))
    }

    /// Decodes the `OsStr` into native [`String`], replacing any invalid characters. On Windows, it always returns [`Cow::Owned`]. On Linux, it will return [`Cow::Borrowed`] if the string didn't contain any invalid characters
    pub fn to_utf8_lossy(&self) -> Cow<'_, str> {
        #[cfg(windows)]
        return Cow::Owned(String::from_utf16_lossy(self.as_chars()));
        #[cfg(unix)]
        return String::from_utf8_lossy(self.as_chars())
    }

    /// Returns string contents without the null terminator
    pub fn as_chars(&self) -> &[OsChar] {
        let len = self.len();
        &self.inner[..len]
    }

    /// Returns full string contents
    pub fn as_chars_with_nul(&self) -> &[OsChar] {
        &self.inner
    }

    /// Returns string length, without the null terminator
    #[allow(clippy::len_zero)]
    pub fn len(&self) -> usize {
        debug_assert!(self.inner.len() > 0);
        self.inner.len() - 1
    }

    /// Returns `true` if `OsStr` is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Converts this `OsStr` into an owned [`OsString`]
    pub fn to_os_string(&self) -> OsString {
        unsafe { OsString::new_unchecked(self.inner.to_vec()) }
    }
}

impl ToOwned for OsStr {
    type Owned = OsString;

    fn to_owned(&self) -> OsString {
        self.to_os_string()
    }

    fn clone_into(&self, target: &mut OsString) {
        target.inner.clear();
        target.inner.extend_from_slice(&self.inner);
    }
}

#[cfg(windows)]
impl fmt::Debug for OsStr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for ch in char::decode_utf16(self.as_chars().iter().copied()) {
            match ch {
                Ok(ch) => f.write_char(ch)?,
                Err(err) => write!(f, "\\u{{{:X}}}", err.unpaired_surrogate())?,
            }
        }
        Ok(())
    }
}

#[cfg(unix)]
impl fmt::Debug for OsStr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for chunk in self.as_chars().utf8_chunks() {
            for ch in chunk.valid().chars() {
                // Also filter out ASCII control characters
                if ch < ' ' {
                    write!(f, "\\x{:02x}", ch as u8)?;
                } else {
                    f.write_char(ch)?;
                }
            }

            for byte in chunk.invalid() {
                write!(f, "\\x{:02x}", byte)?;
            }
        }
        Ok(())
    }
}

#[cfg(windows)]
impl fmt::Display for OsStr {
    /// Implement [`Display`] by replacing all invalid characters with `\u{FFFD}`
    ///
    /// [`Display`]: fmt::Display
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for ch in char::decode_utf16(self.as_chars().iter().copied()) {
            f.write_char(ch.unwrap_or('\u{FFFD}'))?;
        }
        Ok(())
    }
}

#[cfg(unix)]
impl fmt::Display for OsStr {
    /// Implement [`Display`] by replacing all invalid characters with `\u{FFFD}`
    ///
    /// [`Display`]: fmt::Display
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for chunk in self.as_chars().utf8_chunks() {
            for ch in chunk.valid().chars() {
                f.write_char(ch)?;
            }

            for _ in chunk.invalid() {
                f.write_char('\u{FFFD}')?;
            }
        }
        Ok(())
    }
}

impl Index<usize> for OsStr {
    type Output = OsChar;
    fn index(&self, index: usize) -> &OsChar {
        &self.as_chars_with_nul()[index]
    }
}

impl PartialEq<&str> for OsStr {
    fn eq(&self, other: &&str) -> bool {
        sys::cmp_scalar(self.as_chars(), other) == Ordering::Equal
    }
}

impl PartialOrd<&str> for OsStr {
    fn partial_cmp(&self, other: &&str) -> Option<Ordering> {
        Some(sys::cmp_scalar(self.as_chars(), other))
    }
}

/// Error returned by [`OsStr::new`]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsStrError {
    /// C string is not null terminated
    NotTerminated,
    /// C string has zeroes before null terminator
    HasZeroes
}

impl fmt::Display for OsStrError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            OsStrError::NotTerminated => f.write_str("c string is not null terminated"),
            OsStrError::HasZeroes => f.write_str("c string has zeroes before null terminator"),
        }
    }
}

impl Error for OsStrError {}

/// Error returned by [`OsStr::to_utf8`]
#[derive(Debug)]
pub enum OsUtf8Error {
    /// Utf-8 conversion error
    Utf8(Utf8Error),
    /// Utf-16 conversion error
    Utf16(FromUtf16Error),
}

impl From<Utf8Error> for OsUtf8Error {
    fn from(err: Utf8Error) -> OsUtf8Error {
        OsUtf8Error::Utf8(err)
    }
}

impl From<FromUtf16Error> for OsUtf8Error {
    fn from(err: FromUtf16Error) -> OsUtf8Error {
        OsUtf8Error::Utf16(err)
    }
}

impl fmt::Display for OsUtf8Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            OsUtf8Error::Utf8(err) => err.fmt(f),
            OsUtf8Error::Utf16(err) => err.fmt(f),
        }
    }
}

impl Error for OsUtf8Error {}

/// An owned [`OsStr`]
#[derive(Default, Clone, PartialEq, Eq)]
pub struct OsString {
    // invariant: this vector is allowed to be empty
    inner: Vec<OsChar>,
}

const EMPTY_OS_STR: &OsStr = unsafe { OsStr::new_unchecked(&[0]) };

impl OsString {
    /// Constructs a new `OsString` from a given character vector
    /// # Safety
    /// Same as of [`OsStr`], last element has to be zero, and must not contain any other zeroes
    pub unsafe fn new_unchecked(v: Vec<OsChar>) -> OsString {
        OsString { inner: v }
    }

    /// Creates an empty `OsString`. This function does not allocate
    pub const fn new() -> OsString {
        OsString { inner: vec![] }
    }

    /// Constructs a new `OsString` from a given character vector, additionally checking it for validity. The vector has to be null-terminated
    /// # Errors
    /// Returns error if string is not null-terminated or if it contains zeros other than null terminator
    pub fn from_vec(v: Vec<OsChar>) -> Result<OsString, OsStrError> {
        if !v.is_empty() {
            // Check
            let _ = OsStr::new(&v)?;
        }
        // valid, ok
        Ok(unsafe { OsString::new_unchecked(v) })
    }

    /// Constructs a new `OsString` from the provided `&str`
    ///
    /// It is more straightforward than `OsString::from_string(s.to_string())`. `from_string` never reuses allocations on windows, so you will end up allocating twice. Use `from_str` if you don't own the string you are converting from
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Result<OsString, OsStrError> {
        // Check for interior nuls
        if s.as_bytes().contains(&0) { return Err(OsStrError::HasZeroes); }

        let mut out = vec![];

        #[cfg(windows)]
        out.extend(s.encode_utf16());

        #[cfg(unix)]
        out.extend(s.as_bytes());

        // Insert the null terminator
        out.push(0);

        // The string is null terminated and does not contain interior nuls
        let out = unsafe { OsString::new_unchecked(out) };
        Ok(out)
    }

    /// Constructs a new `OsString` from a [`String`]. Reuses allocation if possible
    ///
    /// This function always adds null terminator. Original string should not be null-terminated - you will get an error
    pub fn from_string(mut s: String) -> Result<OsString, OsStrError> {
        // Insert null-terminator
        s.push('\0');

        #[cfg(unix)]
        return OsString::from_vec(s.into_bytes());

        #[cfg(windows)] {
            // Check for interior nuls
            let last = s.len() - 1;
            let slice = s.as_bytes();
            for &c in &slice[..last] {
                if c == 0 { return Err(OsStrError::HasZeroes); }
            }

            // Encode
            let mut out = vec![];
            out.extend(s.encode_utf16());

            // The string does not have interior nulls and is properly null terminated
            let out = unsafe { OsString::new_unchecked(out) };
            Ok(out)
        }
    }

    /// Returns the internal vector holding the bytes
    pub fn into_vec(self) -> Vec<OsChar> {
        self.inner
    }

    /// Converts this `OsString` into an `OsStr` reference
    pub fn as_os_str(&self) -> &OsStr {
        if self.inner.is_empty() {
            EMPTY_OS_STR
        } else {
            unsafe { OsStr::new_unchecked(&self.inner) }
        }
    }

    /// Appends a character
    /// # Panics
    /// Panics if `c == 0`
    pub fn push(&mut self, c: OsChar) {
        if c == 0 {
            panic!("attempt to push a null into OsString");
        } else {
            if let Some(zero) = self.inner.pop() {
                debug_assert!(zero == 0, "corrupt OsString");
            }
            self.inner.push(c);
            self.inner.push(0);
        }
    }

    /// Appends a slice of [`OsChar`] values
    /// # Panics
    /// Panics if the slice contains interior nulls
    pub fn push_chars(&mut self, s: &[OsChar]) {
        // check nuls
        for c in s {
            if *c == 0 {
                panic!("attempt to push a null into OsString");
            }
        }
        // remove nul
        if let Some(zero) = self.inner.pop() {
            debug_assert!(zero == 0, "corrupt OsString");
        }
        // push
        self.inner.extend(s);
        self.inner.push(0);
    }

    /// Appends an [`OsStr`]. This operation is infallible
    pub fn push_os_str(&mut self, s: &OsStr) {
        // Remove nul
        if let Some(zero) = self.inner.pop() {
            debug_assert!(zero == 0, "corrupt OsString");
        }

        // Push
        self.inner.extend(s.as_chars_with_nul());
    }
}

impl Add<&OsStr> for OsString {
    type Output = OsString;

    fn add(mut self, rhs: &OsStr) -> OsString {
        self.push_os_str(rhs);
        self
    }
}

impl AsRef<OsStr> for OsString {
    fn as_ref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl Borrow<OsStr> for OsString {
    fn borrow(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl Deref for OsString {
    type Target = OsStr;
    fn deref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl fmt::Debug for OsString {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.as_os_str().fmt(f)
    }
}

/// An [`OsString`]-like buffer which can hold up to 255 characters without allocation
#[derive(Clone)]
pub struct OsStrBuf {
    inner: OsStrBufInner
}

// Should fit in u8
const MAX_LEN: usize = 255;

#[allow(clippy::large_enum_variant)]
#[derive(Clone)]
enum OsStrBufInner {
    Stack {
        len: NonZeroU8,
        inner: [OsChar; MAX_LEN]
    },

    Owned(OsString),
}

impl OsStrBuf {
    /// Constructs new [`OsStrBuf`] from [`&str`]
    /// # Errors
    /// Returns an error if `s` contains any nuls (`\0` character)
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Result<OsStrBuf, OsStrError> {
        let mut buf = [0; MAX_LEN];
        let len = match sys::to_buffer_or_owned(s, &mut buf)? {
            Cow::Borrowed(s) => s.as_chars_with_nul().len(),
            Cow::Owned(s) => return Ok(OsStrBuf { inner: OsStrBufInner::Owned(s) }),
        };
        let len = NonZeroU8::new(len as u8).unwrap();
        Ok(OsStrBuf { inner: OsStrBufInner::Stack { len, inner: buf } })
    }

    /// Constructs new [`OsStrBuf`] from [`String`]
    /// # Errors
    /// Returns an error if `s` contains any nuls (`\0` character)
    pub fn from_string(s: String) -> Result<OsStrBuf, OsStrError> {
        let ret = OsString::from_string(s)?;
        Ok(OsStrBuf { inner: OsStrBufInner::Owned(ret) })
    }

    /// Constructs new [`OsStrBuf`] from [`OsStr`]. This operation is infallible
    pub fn from_os_str(s: &OsStr) -> OsStrBuf {
        let len = s.as_chars_with_nul().len();

        let fill = |buf: &mut [OsChar]| {
            buf.copy_from_slice(s.as_chars_with_nul());
        };

        if len <= MAX_LEN {
            let mut buf = [0; MAX_LEN];
            fill(&mut buf[..len]);
            let len = NonZeroU8::new(len as u8).unwrap();
            OsStrBuf { inner: OsStrBufInner::Stack { len, inner: buf } }
        } else {
            let mut buf = vec![0; len];
            fill(&mut buf);
            // Buf contains `s`, a valid `&OsStr`
            let buf = unsafe { OsString::new_unchecked(buf) };
            OsStrBuf { inner: OsStrBufInner::Owned(buf) }
        }
    }

    /// Constructs new [`OsStrBuf`] from [`OsString`]. This operation is infallible
    pub fn from_os_string(s: OsString) -> OsStrBuf {
        OsStrBuf { inner: OsStrBufInner::Owned(s) }
    }

    /// Returns the contained [`OsStr`]
    pub fn as_os_str(&self) -> &OsStr {
        match self.inner {
            OsStrBufInner::Stack { len, ref inner } => unsafe { OsStr::new_unchecked(&inner[..len.get() as usize]) },
            OsStrBufInner::Owned(ref s) => s.as_os_str(),
        }
    }

    /// Converts into [`OsString`]
    pub fn into_os_string(self) -> OsString {
        match self.inner {
            OsStrBufInner::Stack { len, inner } => unsafe { OsStr::new_unchecked(&inner[..len.get() as usize]).to_os_string() },
            OsStrBufInner::Owned(s) => s,
        }
    }

    /// Appends a character
    /// # Panics
    /// Panics if `c == 0`
    #[allow(clippy::int_plus_one)]
    pub fn push(&mut self, c: OsChar) {
        if c == 0 {
            panic!("attempt to push a null into OsString");
        }

        match self.inner {
            OsStrBufInner::Stack { len, ref mut inner } => {
                let len = len.get() as usize;
                if len + 1 <= MAX_LEN {
                    inner[len-1] = c;
                    inner[len] = 0;
                } else {
                    let mut owned = self.as_os_str().to_os_string();
                    owned.push(c);
                    self.inner = OsStrBufInner::Owned(owned);
                }
            }
            OsStrBufInner::Owned(ref mut s) => s.push(c),
        }
    }

    /// Appends a slice of [`OsChar`] values
    /// # Panics
    /// Panics if the slice contains interior nulls
    pub fn push_chars(&mut self, s: &[OsChar]) {
        // check nuls
        for c in s {
            if *c == 0 {
                panic!("attempt to push a null into OsString");
            }
        }

        match self.inner {
            OsStrBufInner::Stack { len, ref mut inner } => {
                let len = len.get() as usize;
                let newlen = len + s.len();
                if newlen <= MAX_LEN {
                    inner[len-1..newlen-1].copy_from_slice(s);
                    inner[newlen-1] = 0;
                } else {
                    let mut owned = self.as_os_str().to_os_string();
                    owned.push_chars(s);
                    self.inner = OsStrBufInner::Owned(owned);
                }
            }
            OsStrBufInner::Owned(ref mut owned) => owned.push_chars(s),
        }
    }

    /// Appends an [`OsStr`]. This operation is infallible
    pub fn push_os_str(&mut self, s: &OsStr) {
        match self.inner {
            OsStrBufInner::Stack { len, ref mut inner } => {
                let len = len.get() as usize;
                let newlen = len + s.len();
                if newlen <= MAX_LEN {
                    inner[len-1..newlen].copy_from_slice(s.as_chars_with_nul());
                } else {
                    let mut owned = self.as_os_str().to_os_string();
                    owned.push_os_str(s);
                    self.inner = OsStrBufInner::Owned(owned);
                }
            }
            OsStrBufInner::Owned(ref mut owned) => owned.push_os_str(s),
        }
    }
}

impl AsRef<OsStr> for OsStrBuf {
    fn as_ref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl Deref for OsStrBuf {
    type Target = OsStr;
    fn deref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl TryFrom<&str> for OsStrBuf {
    type Error = OsStrError;
    fn try_from(value: &str) -> Result<OsStrBuf, OsStrError> {
        OsStrBuf::from_str(value)
    }
}

impl TryFrom<String> for OsStrBuf {
    type Error = OsStrError;
    fn try_from(value: String) -> Result<OsStrBuf, OsStrError> {
        OsStrBuf::from_string(value)
    }
}

impl From<&OsStr> for OsStrBuf {
    fn from(value: &OsStr) -> OsStrBuf {
        OsStrBuf::from_os_str(value)
    }
}

impl From<OsString> for OsStrBuf {
    fn from(value: OsString) -> OsStrBuf {
        OsStrBuf::from_os_string(value)
    }
}

impl fmt::Debug for OsStrBuf {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.as_os_str().fmt(f)
    }
}

impl fmt::Display for OsStrBuf {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.as_os_str().fmt(f)
    }
}

impl PartialEq<&str> for OsStrBuf {
    fn eq(&self, other: &&str) -> bool {
        self.as_os_str().eq(other)
    }
}

impl PartialOrd<&str> for OsStrBuf {
    fn partial_cmp(&self, other: &&str) -> Option<Ordering> {
        self.as_os_str().partial_cmp(other)
    }
}

/// Trait for conversion from various string types into [`OsStrBuf`]
///
/// This trait exists because [`TryInto`] allows any error type, while we need only [`OsStrError`]
pub trait TryIntoOs {
    fn try_into_os(self) -> Result<OsStrBuf, OsStrError>;
}

impl TryIntoOs for &str {
    fn try_into_os(self) -> Result<OsStrBuf, OsStrError> {
        OsStrBuf::from_str(self)
    }
}

impl TryIntoOs for String {
    fn try_into_os(self) -> Result<OsStrBuf, OsStrError> {
        OsStrBuf::from_string(self)
    }
}

impl TryIntoOs for &OsStr {
    fn try_into_os(self) -> Result<OsStrBuf, OsStrError> {
        Ok(OsStrBuf::from_os_str(self))
    }
}

impl TryIntoOs for OsString {
    fn try_into_os(self) -> Result<OsStrBuf, OsStrError> {
        Ok(OsStrBuf::from_os_string(self))
    }
}

impl TryIntoOs for &OsString {
    fn try_into_os(self) -> Result<OsStrBuf, OsStrError> {
        Ok(OsStrBuf::from_os_str(self.as_os_str()))
    }
}

impl TryIntoOs for OsStrBuf {
    fn try_into_os(self) -> Result<OsStrBuf, OsStrError> {
        Ok(self)
    }
}
