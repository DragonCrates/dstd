extern crate alloc;
use alloc::borrow::Cow;
use alloc::vec;

use super::{OsStr, OsString, OsStrError};

pub type OsChar = u8;

pub fn to_buffer_or_owned<'a>(s: &str, buf: &'a mut [OsChar]) -> Result<Cow<'a, OsStr>, OsStrError> {
    // Check for interior nuls
    for &c in s.as_bytes() {
        if c == 0 { return Err(OsStrError::HasZeroes); }
    }

    // Null-terminated len
    let len = s.len()+1;

    let fill = |buf: &mut [u8]| {
        buf[..len-1].copy_from_slice(s.as_bytes());
        // Insert null terminator
        buf[len-1] = 0;
    };

    if buf.len() >= len {
        fill(buf);
        // Safety: The string does not contain interior nuls and is properly null terminated
        let os_str = unsafe { OsStr::new_unchecked(&buf[..len]) };
        Ok(Cow::Borrowed(os_str))
    } else {
        let mut buf = vec![0; len];
        fill(&mut buf);
        // Safety: same as above
        let os_string = unsafe { OsString::new_unchecked(buf) };
        Ok(Cow::Owned(os_string))
    }
}
