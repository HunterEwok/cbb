// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The frames of the format, on a live connection and between a hub's
//! service and the server: a length of 4 bytes, big-endian, then a CBOR map
//! (docs/mailbox.md, "Live" and "The server on a hub").

use alloc::vec::Vec;

use super::answer::Failure;
use crate::cbor::{Encoder, Value, decode};
use crate::http::Chunked;

/// The kinds of frame on a live connection, as key 0 names them.
pub const READY: u64 = 1;
pub const MESSAGE: u64 = 2;
pub const KEPT: u64 = 3;
pub const PING: u64 = 4;
pub const END: u64 = 5;

/// What a frame has beside the bytes of a message, at most.
const BESIDE: usize = 64;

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

/// What a live connection says.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Heard {
    /// From now on messages arrive; the seconds between two pings.
    Ready(u64),
    /// One message that a putter sent.
    Message(Vec<u8>),
    /// Something new is kept: list the items.
    Kept,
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

/// Reads the body of a live connection, in pieces of any size.
pub struct Reader {
    chunks: Chunked,
    plain: Vec<u8>,
    most: usize,
}

impl Reader {
    /// A reader that takes messages of at most `message` bytes: what the
    /// tier allows, or less if the device has less room.
    pub fn new(message: usize) -> Reader {
        Reader { chunks: Chunked::default(), plain: Vec::new(), most: message.saturating_add(BESIDE) }
    }

    /// Takes the next bytes of the body as they came.
    pub fn push(&mut self, data: &[u8]) -> Result<(), Failure> {
        self.chunks.push(data, &mut self.plain).map_err(|e| Failure::unread(&e.for_log()))
    }

    /// Whether the body is over: nothing more comes.
    pub fn over(&self) -> bool {
        self.chunks.done()
    }

    /// The next frame that has all come. One of a kind that this version
    /// does not know is skipped.
    pub fn take(&mut self) -> Result<Option<Heard>, Failure> {
        loop {
            let Some((head, rest)) = self.plain.split_first_chunk::<4>() else { return Ok(None) };
            let n = u32::from_be_bytes(*head) as usize;
            if n > self.most {
                return Err(Failure::unread(&alloc::format!("a frame of {n} bytes, over {}", self.most)));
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
            MESSAGE => Heard::Message(v.get(1).and_then(Value::as_bytes).ok_or_else(lacks)?.to_vec()),
            KEPT => Heard::Kept,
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
    use alloc::format;
    use alloc::vec;

    use super::*;

    fn chunked(frames: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::new();
        for f in frames {
            out.extend(format!("{:x}\r\n", f.len()).bytes());
            out.extend(f);
            out.extend(b"\r\n");
        }
        out
    }

    #[test]
    fn frames_read_the_same_in_any_pieces() {
        let body = chunked(&[
            of(READY, 1, |e| e.uint(1).uint(30)),
            of(9, 1, |e| e.uint(1).text("of a later version")),
            of(MESSAGE, 1, |e| e.uint(1).bytes(b"abc")),
            [of(KEPT, 0, |e| e), of(PING, 0, |e| e)].concat(),
            of(END, 1, |e| e.uint(1).uint(3)),
        ]);
        let body = [body, b"0\r\n\r\n".to_vec()].concat();
        for size in 1..=body.len() {
            let mut r = Reader::new(3);
            let mut got = Vec::new();
            for piece in body.chunks(size) {
                r.push(piece).unwrap();
                while let Some(h) = r.take().unwrap() {
                    got.push(h);
                }
            }
            let want =
                [Heard::Ready(30), Heard::Message(b"abc".to_vec()), Heard::Kept, Heard::Ping, Heard::End(End::Stops)];
            assert_eq!((got.as_slice(), r.over()), (&want[..], true), "pieces of {size}");
        }
    }

    #[test]
    fn what_is_no_frame_is_refused() {
        let read = |f: Vec<u8>| {
            let mut r = Reader::new(100);
            r.push(&chunked(&[f])).unwrap();
            r.take()
        };
        let long = of(MESSAGE, 1, |e| e.uint(1).bytes(&[0; 200]));
        for bad in
            [long, frame(vec![0xff]), of(READY, 0, |e| e), of(MESSAGE, 1, |e| e.uint(1).uint(1)), frame(vec![0xa0])]
        {
            assert_eq!(read(bad).unwrap_err().code, "server/unread");
        }
        for (n, end) in [(1, End::Another), (2, End::Closed), (7, End::Other(7))] {
            assert_eq!(read(of(END, 1, |e| e.uint(1).uint(n))).unwrap(), Some(Heard::End(end)));
        }
        assert_eq!(Reader::new(1).push(b"no size\r\n").unwrap_err().code, "server/unread");
    }
}
