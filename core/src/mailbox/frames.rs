// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The frames of the format, of a live answer: a length of 4 bytes,
//! big-endian, then a CBOR map (docs/mailbox.md, "Live").

use alloc::vec::Vec;

use super::answer::Failure;
use super::unit::UNIT;
use crate::cbor::{Encoder, Value, decode};

/// The kinds of frame on a live connection, as key 0 names them.
pub const READY: u64 = 1;
pub const ARRIVED: u64 = 2;
pub const ALL: u64 = 3;
pub const PING: u64 = 4;
pub const END: u64 = 5;

/// The longest frame: a unit, and what stands around its bytes.
const LONGEST: usize = UNIT + 64;

/// Puts the length before a map.
pub fn frame(map: Vec<u8>) -> Vec<u8> {
    let mut out = u32::try_from(map.len()).unwrap_or(u32::MAX).to_be_bytes().to_vec();
    out.extend_from_slice(&map);
    out
}

/// A frame of key 0, its kind, and what fill adds: n more keys.
pub fn of(kind: u64, n: usize, fill: impl FnOnce(&mut Encoder) -> &mut Encoder) -> Vec<u8> {
    let mut e = Encoder::new();
    e.map(n.saturating_add(1)).uint(0).uint(kind);
    fill(&mut e);
    frame(e.finish())
}

/// The frame of a unit: with its number if the server keeps it.
pub fn unit(number: Option<u64>, bytes: &[u8]) -> Vec<u8> {
    match number {
        Some(n) => of(ARRIVED, 2, |e| e.uint(1).uint(n).uint(2).bytes(bytes)),
        None => of(ARRIVED, 1, |e| e.uint(2).bytes(bytes)),
    }
}

/// A ping with so many bytes that say nothing.
pub fn ping(pad: usize) -> Vec<u8> {
    of(PING, 1, |e| e.uint(1).bytes(&alloc::vec![0; pad.min(UNIT)]))
}

/// What a live connection says.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Heard {
    /// The connection is there; the longest time between two pings, in seconds.
    Ready(u64),
    /// A unit, with its number if the server keeps it until the owner erases
    /// it. The numbers grow.
    Unit(Option<u64>, Vec<u8>),
    /// Everything that lay in the mailbox has come; what follows is new.
    All,
    /// The connection lives.
    Ping,
    /// The last frame.
    End(End),
}

/// Why the server ends a live connection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    /// Another connection of the owner took its place.
    Another,
    /// The mailbox closed.
    Closed,
    /// The server stops.
    Stops,
    /// A reason that this version does not know.
    Other(u64),
}

/// Reads the body of a live answer, in pieces of any size.
#[derive(Default)]
pub struct Reader {
    plain: Vec<u8>,
}

impl Reader {
    /// Takes the next bytes of the body as they came.
    pub fn push(&mut self, data: &[u8]) {
        self.plain.extend_from_slice(data);
    }

    /// The next frame that has all come. One of a kind that this version
    /// does not know is skipped.
    pub fn take(&mut self) -> Result<Option<Heard>, Failure> {
        loop {
            let Some((head, rest)) = self.plain.split_first_chunk::<4>() else { return Ok(None) };
            let n = u32::from_be_bytes(*head) as usize;
            if n > LONGEST {
                return Err(Failure::unread(&alloc::format!("a frame of {n} bytes")));
            }
            let Some(map) = rest.get(..n) else { return Ok(None) };
            let heard = Heard::read(map);
            self.plain.drain(..n.saturating_add(4));
            if let Some(h) = heard? {
                return Ok(Some(h));
            }
        }
    }
}

impl Heard {
    fn read(map: &[u8]) -> Result<Option<Heard>, Failure> {
        let v = decode(map).map_err(|r| Failure::unread(r.name()))?;
        let lacks = || Failure::unread("a frame without its keys");
        let number = |k| v.get(k).and_then(Value::as_uint).ok_or_else(lacks);
        Ok(Some(match number(0)? {
            READY => Heard::Ready(number(1)?),
            ARRIVED => {
                let bytes = v.get(2).and_then(Value::as_bytes).filter(|b| b.len() == UNIT).ok_or_else(lacks)?;
                Heard::Unit(v.get(1).map(|_| number(1)).transpose()?, bytes.to_vec())
            }
            ALL => Heard::All,
            PING => Heard::Ping,
            END => Heard::End(match number(1)? {
                1 => End::Another,
                2 => End::Closed,
                3 => End::Stops,
                n => End::Other(n),
            }),
            _ => return Ok(None),
        }))
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    /// What a reader hears of a body that comes in pieces of this size.
    fn hears(body: &[u8], size: usize) -> Vec<Heard> {
        let mut r = Reader::default();
        let mut got = Vec::new();
        for piece in body.chunks(size) {
            r.push(piece);
            while let Some(h) = r.take().unwrap() {
                got.push(h);
            }
        }
        got
    }

    #[test]
    fn frames_read_the_same_in_any_pieces() {
        let body = [
            of(READY, 1, |e| e.uint(1).uint(30)),
            of(9, 1, |e| e.uint(1).text("of a later version")),
            unit(Some(1 << 62), &[7; UNIT]),
            of(ALL, 0, |e| e),
            of(PING, 0, |e| e),
            unit(None, &[8; UNIT]),
            ping(UNIT + 1),
            unit(Some(1), &[9; UNIT]),
            of(END, 1, |e| e.uint(1).uint(3)),
        ]
        .concat();
        let want = [
            Heard::Ready(30),
            Heard::Unit(Some(1 << 62), vec![7; UNIT]),
            Heard::All,
            Heard::Ping,
            Heard::Unit(None, vec![8; UNIT]),
            Heard::Ping,
            Heard::Unit(Some(1), vec![9; UNIT]),
            Heard::End(End::Stops),
        ];
        for size in (1..100).chain([1000, body.len()]) {
            assert_eq!(hears(&body, size), want, "pieces of {size}");
        }
    }

    #[test]
    fn what_is_no_frame_is_refused() {
        let read = |f: Vec<u8>| {
            let mut r = Reader::default();
            r.push(&f);
            r.take()
        };
        for bad in [
            frame(vec![0xff]),
            of(READY, 0, |e| e),
            of(ARRIVED, 1, |e| e.uint(2).uint(1)),
            of(ARRIVED, 1, |e| e.uint(1).uint(3)),
            of(ARRIVED, 2, |e| e.uint(1).bytes(b"3").uint(2).bytes(&[7; UNIT])),
            unit(Some(1), &[7; UNIT - 1]),
            unit(None, &[7; UNIT + 1]),
            frame(vec![0xa0]),
        ] {
            assert_eq!(read(bad).unwrap_err().code, "server/unread");
        }
        for (n, end) in [(1, End::Another), (2, End::Closed), (7, End::Other(7))] {
            assert_eq!(read(of(END, 1, |e| e.uint(1).uint(n))).unwrap(), Some(Heard::End(end)));
        }
        // A longer frame is not waited for.
        let mut r = Reader::default();
        let longer = (LONGEST as u32 + 1).to_be_bytes();
        r.push(&longer);
        assert_eq!(r.take().unwrap_err().code, "server/unread");
    }
}
