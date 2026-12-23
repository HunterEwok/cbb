// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The answers of a web server in HTTP/1.1 ([RFC 9112]), without I/O: the
//! head, a header of it, and a body in chunks. A reader that takes less than
//! HTTP allows and refuses what two readers could understand in two ways.
//!
//! [RFC 9112]: https://www.rfc-editor.org/rfc/rfc9112

use alloc::format;
use alloc::vec::Vec;

use crate::error::{Error, Result};

/// How the body of a response ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// After so many bytes.
    Length(u64),
    /// In HTTP/1.1's chunks (`Chunked` reads them).
    Chunked,
    /// When the server closes the connection.
    Close,
}

/// The head of an HTTP/1.1 response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Head {
    pub status: u16,
    /// The head's length in bytes, with the blank line after it.
    pub len: usize,
    pub body: Body,
    /// The server closes the connection after this response.
    pub close: bool,
}

/// The most a response's head may be.
const MAX_HEAD: usize = 16 << 10;

/// Reads the head of a response at the start of buf: None while it has not
/// all come.
pub fn parse_head(buf: &[u8]) -> Result<Option<Head>> {
    let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
        if buf.len() > MAX_HEAD {
            return Err(Error::msg(crate::en!("the web server's answer has a head that does not end")));
        }
        return Ok(None);
    };
    if end > MAX_HEAD {
        return Err(Error::msg(crate::en!("the web server's answer has a head that does not end")));
    }
    let bad = || Error::msg(crate::en!("the web server does not answer in HTTP/1.1"));
    let head = core::str::from_utf8(buf.get(..end).ok_or_else(bad)?).map_err(|_| bad())?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or_else(bad)?;
    let rest =
        status_line.strip_prefix("HTTP/1.1 ").or_else(|| status_line.strip_prefix("HTTP/1.0 ")).ok_or_else(bad)?;
    let code = rest.get(..3).ok_or_else(bad)?;
    if !code.bytes().all(|b| b.is_ascii_digit()) || rest.as_bytes().get(3).is_some_and(|&b| b != b' ') {
        return Err(bad());
    }
    let status: u16 = code.parse().map_err(|_| bad())?;
    let mut body = Body::Close;
    let mut length = None;
    let mut close = status_line.starts_with("HTTP/1.0");
    for line in lines {
        let (name, value) = line.split_once(':').ok_or_else(bad)?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("transfer-encoding") {
            if !value.eq_ignore_ascii_case("chunked") {
                return Err(Error::msg(crate::en!("the web server sends its answer in {}", format!("{:?}", value))));
            }
            body = Body::Chunked;
        } else if name.eq_ignore_ascii_case("content-length") {
            let n: u64 = value.parse().map_err(|_| bad())?;
            if length.is_some_and(|l| l != n) {
                return Err(bad());
            }
            length = Some(n);
        } else if name.eq_ignore_ascii_case("connection") {
            close = value.split(',').any(|t| t.trim().eq_ignore_ascii_case("close"));
        }
    }
    if body == Body::Chunked {
        if length.is_some() {
            return Err(bad());
        }
    } else if let Some(n) = length {
        body = Body::Length(n);
    } else if status == 204 || status == 304 || (100..200).contains(&status) {
        body = Body::Length(0);
    }
    if body == Body::Close {
        close = true;
    }
    Ok(Some(Head { status, len: end.saturating_add(4), body, close }))
}

/// The value of a header in a head that [`parse_head`] took; None if it is
/// absent, and if it comes twice, because then nobody knows which one holds.
pub fn header<'a>(head: &'a [u8], name: &str) -> Option<&'a str> {
    let text = core::str::from_utf8(head).ok()?;
    let mut all = text.split("\r\n").skip(1).filter_map(|l| l.split_once(':'));
    let mut of_name = all.by_ref().filter(|(n, _)| n.eq_ignore_ascii_case(name));
    let value = of_name.next()?.1.trim();
    of_name.next().is_none().then_some(value)
}

/// Reads a body in HTTP/1.1's chunks as it comes, in pieces of any size.
#[derive(Default)]
pub struct Chunked {
    buf: Vec<u8>,
    state: Chunk,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Chunk {
    /// The line with the next chunk's size.
    #[default]
    Size,
    /// So many bytes of a chunk still to come.
    Data(usize),
    /// The line end after a chunk.
    DataEnd,
    /// The trailer after the last chunk, up to its blank line.
    Trailer,
    Done,
}

/// The longest line of a chunk's size or of the trailer.
const MAX_LINE: usize = 4 << 10;

impl Chunked {
    /// Takes the next bytes and adds the body's bytes they hold to out.
    pub fn push(&mut self, data: &[u8], out: &mut Vec<u8>) -> Result<()> {
        let bad = || Error::msg(crate::en!("the web server's answer has a bad chunk"));
        let mut buf = core::mem::take(&mut self.buf);
        buf.extend_from_slice(data);
        let mut rest = buf.as_slice();
        loop {
            match self.state {
                Chunk::Done => {
                    rest = &[];
                    break;
                }
                Chunk::Data(n) => {
                    let (now, after) = rest.split_at(n.min(rest.len()));
                    out.extend_from_slice(now);
                    rest = after;
                    if now.len() < n {
                        self.state = Chunk::Data(n.saturating_sub(now.len()));
                        break;
                    }
                    self.state = Chunk::DataEnd;
                }
                Chunk::DataEnd => match rest {
                    [b'\r', b'\n', after @ ..] => {
                        rest = after;
                        self.state = Chunk::Size;
                    }
                    [] | [b'\r'] => break,
                    _ => return Err(bad()),
                },
                Chunk::Size | Chunk::Trailer => {
                    let Some(end) = rest.windows(2).position(|w| w == b"\r\n") else {
                        if rest.len() > MAX_LINE {
                            return Err(bad());
                        }
                        break;
                    };
                    if end > MAX_LINE {
                        return Err(bad());
                    }
                    let (line, after) = rest.split_at(end);
                    rest = after.get(2..).unwrap_or_default();
                    if self.state == Chunk::Trailer {
                        if line.is_empty() {
                            self.state = Chunk::Done;
                        }
                        continue;
                    }
                    let size = line.split(|&b| b == b';').next().unwrap_or_default();
                    let size = core::str::from_utf8(size).map_err(|_| bad())?.trim();
                    if size.is_empty() || size.len() > 8 {
                        return Err(bad());
                    }
                    let n = usize::from_str_radix(size, 16).map_err(|_| bad())?;
                    self.state = if n == 0 { Chunk::Trailer } else { Chunk::Data(n) };
                }
            }
        }
        self.buf = rest.to_vec();
        Ok(())
    }

    /// Reports whether the last chunk and the trailer have come.
    pub fn done(&self) -> bool {
        self.state == Chunk::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_responses() {
        let h = parse_head(b"HTTP/1.1 200 OK\r\nX-Padding: XXX\r\nTransfer-Encoding: chunked\r\n\r\nrest")
            .unwrap()
            .unwrap();
        assert_eq!((h.status, h.body, h.close), (200, Body::Chunked, false));
        assert_eq!(h.len, 63);
        let h = parse_head(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nConnection: close\r\n\r\n").unwrap().unwrap();
        assert_eq!((h.body, h.close), (Body::Length(0), true));
        let h = parse_head(b"HTTP/1.1 400 Bad Request\r\n\r\n").unwrap().unwrap();
        assert_eq!((h.status, h.body, h.close), (400, Body::Close, true));
        assert_eq!(parse_head(b"HTTP/1.1 200 OK\r\nA: b\r\n").unwrap(), None);
        assert!(parse_head(b"SSH-2.0-x\r\n\r\n").is_err());
        assert!(parse_head(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\n\r\n").is_err());
        assert!(parse_head(b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\n").is_err());
        assert!(parse_head(b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\n").is_err());
        assert!(parse_head(&alloc::vec![b'a'; MAX_HEAD + 1]).is_err());
    }

    #[test]
    fn reads_chunks_in_any_pieces() {
        let body = b"5;ext=1\r\nhello\r\n1\r\n \r\n6\r\nworld!\r\n0\r\nTrailer: x\r\n\r\n";
        for size in 1..body.len() {
            let mut c = Chunked::default();
            let mut out = Vec::new();
            for piece in body.chunks(size) {
                c.push(piece, &mut out).unwrap();
            }
            assert_eq!(out, b"hello world!", "pieces of {size}");
            assert!(c.done());
        }
        let mut out = Vec::new();
        assert!(Chunked::default().push(b"zz\r\n", &mut out).is_err());
        assert!(Chunked::default().push(b"2\r\nabXX", &mut out).is_err());
        assert!(Chunked::default().push(b"123456789\r\n", &mut out).is_err());
        assert!(Chunked::default().push(&alloc::vec![b'1'; MAX_LINE + 1], &mut out).is_err());
    }

    #[test]
    fn a_header_is_read_once() {
        let head = b"HTTP/1.1 200 OK\r\nETag:  \"a:b\" \r\nTwo: 1\r\ntwo: 2\r\n\r\n";
        assert_eq!(header(head, "etag"), Some("\"a:b\""));
        assert_eq!((header(head, "two"), header(head, "none"), header(b"\xff", "a")), (None, None, None));
    }
}
