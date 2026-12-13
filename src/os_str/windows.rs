extern crate alloc;
use alloc::borrow::Cow;
use alloc::vec;

use super::{OsStr, OsString, OsStrError};

pub type OsChar = u16;

pub fn to_buffer_or_owned<'a>(s: &str, buf: &'a mut [OsChar]) -> Result<Cow<'a, OsStr>, OsStrError> {
    // Check for interior nuls
    for &c in s.as_bytes() {
        if c == 0 { return Err(OsStrError::HasZeroes); }
    }

    // Null-terminated UTF-16 len
    let len = s.encode_utf16().count()+1;

    let fill = |buf: &mut [u16]| {
        for (i, c) in s.encode_utf16().enumerate() {
            buf[i] = c;
        }
        // Insert null-terminator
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
