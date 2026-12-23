// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The frames of the format, on a live connection and between a hub's
//! service and the server: a length of 4 bytes, big-endian, then a CBOR map
//! (docs/mailbox.md, "Live" and "The server on a hub").

use std::io::{self, Read};

use cbb_core::cbor::Encoder;

/// Puts the length before a map.
pub fn frame(map: Vec<u8>) -> Vec<u8> {
    let mut out = u32::try_from(map.len()).unwrap_or(u32::MAX).to_be_bytes().to_vec();
    out.extend_from_slice(&map);
    out
}

/// A frame of key 0, its kind, and what fill adds: n more keys.
pub fn of(kind: u64, n: usize, fill: impl FnOnce(&mut Encoder) -> &mut Encoder) -> Vec<u8> {
    let mut e = Encoder::new();
    e.map(1 + n).uint(0).uint(kind);
    fill(&mut e);
    frame(e.finish())
}

/// Reads one frame of at most max bytes; None at the end of the input.
pub fn read(r: &mut impl Read, max: usize) -> io::Result<Option<Vec<u8>>> {
    let mut head = [0u8; 4];
    let mut have = 0;
    while let Some(rest) = head.get_mut(have..).filter(|r| !r.is_empty()) {
        match r.read(rest) {
            Ok(0) if have == 0 => return Ok(None),
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => have += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    let n = u32::from_be_bytes(head) as usize;
    if n > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("a frame of {n} bytes, over {max}")));
    }
    let mut b = vec![0; n];
    r.read_exact(&mut b)?;
    Ok(Some(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_go_and_come() {
        let two = [of(4, 0, |e| e), of(2, 1, |e| e.uint(1).bytes(b"abc"))].concat();
        let mut r = &two[..];
        assert_eq!(read(&mut r, 9).unwrap().unwrap(), [0xa1, 0, 4]);
        assert_eq!(read(&mut r, 9).unwrap().unwrap(), [0xa2, 0, 2, 1, 0x43, b'a', b'b', b'c']);
        assert!(read(&mut r, 9).unwrap().is_none());
        assert_eq!(read(&mut &two[..], 2).unwrap_err().kind(), io::ErrorKind::InvalidData);
        for cut in [2, 5] {
            assert_eq!(read(&mut &two[..cut], 9).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        }
    }
}
