use core::cmp::Ordering;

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

pub fn cmp_scalar(utf16: &[u16], s: &str) -> Ordering {
    let mut decoded = char::decode_utf16(utf16.iter().copied());
    let mut chars = s.chars();

    loop {
        match (decoded.next(), chars.next()) {
            (None, None) => return Ordering::Equal,
            (Some(Ok(a)), Some(b)) => match a.cmp(&b) {
                Ordering::Equal => continue,
                ord => return ord,
            },
            (_, Some(_)) => return Ordering::Less,
            (Some(_), _) => return Ordering::Greater,
        }
    }
}
