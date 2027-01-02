// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One request of HTTP/1.1 on a connection of its own, for the push services that do not
//! speak HTTP/2: the servers of UnifiedPush's distributors, and Huawei's.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Instant;

/// The most that is read of an answer.
const MAX_ANSWER: usize = 4096;

/// A stream whose every read and write waits only for what is left of
/// the send's deadline, so a peer that answers a byte at a time still ends
/// at the deadline.
pub struct Timed<S> {
    pub s: S,
    pub tcp: TcpStream,
    pub until: Instant,
}

impl<S> Timed<S> {
    fn arm(&self) -> std::io::Result<()> {
        let left = self
            .until
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::TimedOut))?;
        self.tcp.set_read_timeout(Some(left))?;
        self.tcp.set_write_timeout(Some(left))
    }
}

impl<S: Read> Read for Timed<S> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.arm()?;
        self.s.read(buf)
    }
}

impl<S: Write> Write for Timed<S> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.arm()?;
        self.s.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.arm()?;
        self.s.flush()
    }
}

/// Sends a request that closes its connection, and returns its answer: the status line and
/// the head, and with `whole` the body too.
pub fn exchange(mut s: impl Read + Write, head: &str, body: &[u8], whole: bool) -> std::io::Result<Vec<u8>> {
    s.write_all(head.as_bytes())?;
    s.write_all(body)?;
    s.flush()?;
    let mut answer = Vec::new();
    let mut buf = [0u8; 1024];
    while answer.len() < MAX_ANSWER {
        match s.read(&mut buf) {
            Ok(0) => break,
            // What came is read, whatever ended it.
            Err(e) if answer.is_empty() => return Err(e),
            Err(_) => break,
            Ok(n) => answer.extend_from_slice(&buf[..n.min(MAX_ANSWER - answer.len())]),
        }
        if over(&answer, whole) {
            break;
        }
    }
    Ok(answer)
}

/// Whether what is read of an answer is there: with `whole` the body of the length that
/// the head says, and one without a length goes on until the server closes.
fn over(answer: &[u8], whole: bool) -> bool {
    let Some(at) = answer.windows(4).position(|w| w == b"\r\n\r\n") else { return false };
    let length = || field(answer, "content-length")?.parse::<usize>().ok();
    !whole || length().is_some_and(|n| answer.len() - at - 4 >= n)
}

/// A field of an answer's head.
pub fn field(answer: &[u8], name: &str) -> Option<String> {
    let text = String::from_utf8_lossy(answer);
    text.split("\r\n").skip(1).take_while(|l| !l.is_empty()).find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case(name).then(|| v.trim().to_string())
    })
}

/// The status of an answer: exactly three digits, then a space or the end of the line.
pub fn status(answer: &[u8]) -> Option<u16> {
    let line = answer.split(|b| *b == b'\r').next()?;
    let rest = line.strip_prefix(b"HTTP/1.1 ").or_else(|| line.strip_prefix(b"HTTP/1.0 "))?;
    if rest.len() > 3 && rest.get(3) != Some(&b' ') {
        return None;
    }
    let digits = rest.get(..3).filter(|s| s.iter().all(u8::is_ascii_digit))?;
    std::str::from_utf8(digits).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_read_as_far_as_it_is_asked_for() {
        let head = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n";
        assert!(!over(&head[..head.len() - 1], false));
        assert!(over(head, false), "the body is not asked for");
        assert!(!over(&[&head[..], b"{}"].concat(), true));
        assert!(over(&[&head[..], b"{  }"].concat(), true));
        assert!(!over(b"HTTP/1.1 200 OK\r\n\r\n{}", true), "until the server closes");
        assert_eq!(field(head, "content-length").as_deref(), Some("4"));
        assert_eq!(field(b"HTTP/1.1 200 OK\r\n\r\nContent-Length: 4", "content-length"), None, "not of the body");
    }

    #[test]
    fn a_status_is_three_digits() {
        for (line, is) in [
            ("HTTP/1.1 200 OK", Some(200)),
            ("HTTP/1.0 503", Some(503)),
            ("HTTP/1.1 2000", None),
            ("HTTP/1.1 20", None),
            ("HTTP/1.1 +20 OK", None),
            ("HTTP/2 200 OK", None),
            ("", None),
        ] {
            assert_eq!(status(format!("{line}\r\n\r\n").as_bytes()), is, "{line}");
        }
    }
}
