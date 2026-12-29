// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The heads of requests and answers (docs/mailbox.md, "Requests"). Behind a web
//! server they are those of HTTP/1.1, read strictly: a request that two readers
//! could understand in two ways is refused, so the web server and this one never
//! disagree about where a request ends. From a device they come over HTTP/2
//! ([`crate::line`]).

use std::time::Instant;

use cbb_core::http2::Request;
use cbb_core::secret::Zeroizing;

use crate::fail::{Code, Fail, Result};
use crate::net::{Cut, Wire};
use cbb_core::mailbox::names::{Name, Token, unhex};

/// The request line and the headers together.
pub const HEAD_MAX: usize = 8 << 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method {
    Get,
    Put,
    Post,
    Delete,
    Other,
}

impl Method {
    fn of(name: &str) -> Method {
        match name {
            "GET" => Method::Get,
            "PUT" => Method::Put,
            "POST" => Method::Post,
            "DELETE" => Method::Delete,
            _ => Method::Other,
        }
    }
}

/// The first part of a request.
pub struct Head {
    pub method: Method,
    pub path: String,
    headers: Vec<(String, String)>,
    /// The length of the body; none without the header.
    pub length: Option<u64>,
    /// Whether the client waits for a word before it sends the body.
    pub expects: bool,
    /// Whether another request may follow.
    pub keep: bool,
}

fn bad(why: &str) -> Fail {
    Fail::why(Code::Malformed, why)
}

/// The characters of a token of HTTP.
fn is_token(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

impl Head {
    /// The head of a request of HTTP/2, which is checked already.
    pub fn of(r: &Request) -> Result<Head> {
        let text = |b: &[u8]| String::from_utf8(b.to_vec()).map_err(|_| bad("a byte that is no text"));
        let headers: Vec<_> = r.fields.iter().map(|(n, v)| Ok((text(n)?, text(v)?))).collect::<Result<_>>()?;
        let method = Method::of(&text(&r.method)?);
        let mut h = Head { method, path: text(&r.path)?, headers, length: None, expects: false, keep: true };
        h.length = h.one("content-length")?.and_then(|n| n.parse().ok());
        Ok(h)
    }

    /// Reads the text of a head, without the empty line at its end.
    pub fn parse(b: &[u8]) -> Result<Head> {
        let text = std::str::from_utf8(b)
            .ok()
            .filter(|t| t.bytes().all(|b| b == b'\t' || b == b'\r' || b == b'\n' || (32..127).contains(&b)));
        let text = text.ok_or_else(|| bad("a byte that is no text"))?;
        let mut lines = text.split("\r\n");
        let first = lines.next().unwrap_or_default();
        let mut parts = first.split(' ');
        let (Some(method), Some(path), Some(version), None) = (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(bad("the request line"));
        };
        if version != "HTTP/1.1" || !path.starts_with('/') || !is_token(method) {
            return Err(bad("the request line"));
        }
        let method = Method::of(method);
        let mut headers = Vec::new();
        for line in lines {
            let (name, value) = line.split_once(':').ok_or_else(|| bad("a header without a colon"))?;
            // White space before the colon, a folded line and a bare CR or LF
            // are what readers disagree about.
            if !is_token(name) || value.contains(['\r', '\n']) {
                return Err(bad("a header's form"));
            }
            headers.push((name.to_ascii_lowercase(), value.trim_matches([' ', '\t']).to_string()));
        }
        let mut h = Head { method, path: path.to_string(), headers, length: None, expects: false, keep: true };
        if h.one("host")?.is_none() {
            return Err(bad("no Host"));
        }
        if h.one("transfer-encoding")?.is_some() {
            return Err(bad("Transfer-Encoding"));
        }
        if let Some(n) = h.one("content-length")? {
            let plain = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
            let n = n.parse().ok().filter(|_| plain);
            h.length = Some(n.ok_or_else(|| bad("Content-Length"))?);
        }
        h.expects = match h.one("expect")? {
            None => false,
            Some(e) if e.eq_ignore_ascii_case("100-continue") => true,
            Some(_) => return Err(bad("Expect")),
        };
        h.keep = !h.headers.iter().any(|(n, v)| {
            n == "connection" && v.split(',').any(|o| o.trim_matches([' ', '\t']).eq_ignore_ascii_case("close"))
        });
        Ok(h)
    }

    /// The value of a header that may stand there once.
    pub fn one(&self, name: &str) -> Result<Option<&str>> {
        let mut all = self.headers.iter().filter(|(n, _)| n == name);
        let first = all.next().map(|(_, v)| v.as_str());
        if all.next().is_some() {
            return Err(bad("a header twice"));
        }
        Ok(first)
    }

    /// The token of the request. One that is absent or has another form is
    /// not right, like any other.
    pub fn token(&self) -> Result<Token> {
        let t = self.one("authorization")?.and_then(|v| v.split_once(' '));
        let t = t.filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer")).and_then(|(_, t)| unhex(t));
        t.map(Zeroizing::new).ok_or_else(|| Fail::new(Code::Refused))
    }

    /// How long units are kept, in seconds; 0 for those that are only passed on.
    pub fn life(&self) -> Result<u64> {
        let v = self.one("cbb-life")?.filter(|v| v.bytes().all(|b| b.is_ascii_digit()));
        v.and_then(|v| v.parse().ok()).ok_or_else(|| bad("CBB-Life"))
    }
}

/// What a path names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Server,
    Box(Name),
    Live(Name),
    Units(Name),
    /// The units up to this number.
    Upto(Name, u64),
}

impl Target {
    /// The place of a path. A name of another form is a request without
    /// this page's form; everything else that is not on it is unknown.
    pub fn of(path: &str) -> Result<Target> {
        let unknown = || Fail::new(Code::Unknown);
        let rest = path.strip_prefix("/cbb/1/").ok_or_else(unknown)?;
        let parts: Vec<&str> = rest.split('/').collect();
        if parts == ["server"] {
            return Ok(Target::Server);
        }
        let ["box", name, rest @ ..] = parts.as_slice() else { return Err(unknown()) };
        let name = unhex(name).map(Name).ok_or_else(|| bad("a name's form"))?;
        match rest {
            [] => Ok(Target::Box(name)),
            ["live"] => Ok(Target::Live(name)),
            ["units"] => Ok(Target::Units(name)),
            ["units", n] => {
                let n = unhex(n).map(u64::from_be_bytes).ok_or_else(|| bad("a number's form"))?;
                Ok(Target::Upto(name, n))
            }
            _ => Err(unknown()),
        }
    }
}

/// Reads the head of the next request. arrived runs when its first line is
/// there. None when the client ended the connection, or sent nothing until
/// idle.
pub fn next(wire: &mut Wire, idle: Instant, all: std::time::Duration, arrived: impl FnOnce()) -> Result<Option<Head>> {
    let mut arrived = Some(arrived);
    let mut until = None;
    let mut seen = 0;
    loop {
        let b = wire.unread();
        if !b.is_empty() && until.is_none() {
            until = Some(Instant::now() + all);
        }
        // The end may lie across two reads.
        let start = seen;
        if b.get(start..).is_some_and(|b| b.contains(&b'\n'))
            && let Some(f) = arrived.take()
        {
            f();
        }
        let from = start.saturating_sub(3);
        if let Some(at) = b.get(from..).and_then(|b| b.windows(4).position(|w| w == b"\r\n\r\n")) {
            let end = from + at;
            if end + 4 > HEAD_MAX {
                return Err(bad("a head over 8 KiB"));
            }
            let head = Head::parse(b.get(..end).unwrap_or_default());
            wire.take(end + 4);
            return head.map(Some);
        }
        seen = b.len();
        if seen >= HEAD_MAX {
            return Err(bad("a head over 8 KiB"));
        }
        match wire.more(until.unwrap_or(idle), until.is_none()) {
            Ok(true) => {}
            // The end, before a request or within one.
            Ok(false) | Err(Cut::Gone(_)) => return Ok(None),
            Err(Cut::Time) if until.is_none() => return Ok(None),
            Err(Cut::Stopped) => return Ok(None),
            Err(Cut::Time) => return Err(Fail::new(Code::Slow)),
        }
    }
}

/// What an answer carries.
pub enum Body {
    /// Nothing, as its status says.
    None,
    /// These bytes, of this type; none of no type.
    Whole(Option<&'static str>, Vec<u8>),
    /// Bytes of this type that come without a known end.
    Goes(&'static str),
}

/// An answer: its status, its headers, and its body.
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Body,
}

pub const CBOR: &str = "application/cbor";
pub const BYTES: &str = "application/octet-stream";

impl Answer {
    pub fn new(status: u16, body: Body) -> Answer {
        Answer { status, headers: Vec::new(), body }
    }

    pub fn header(mut self, name: &'static str, value: String) -> Answer {
        self.headers.push((name, value));
        self
    }

    /// All headers but those that only HTTP/1.1 has.
    fn all(&self, date_ms: u64) -> Vec<(&'static str, String)> {
        let mut all = vec![("Date", date(date_ms / 1000)), ("Cache-Control", "no-store".into())];
        let (kind, length) = match &self.body {
            Body::None => (None, None),
            Body::Whole(kind, b) => (*kind, Some(b.len())),
            Body::Goes(kind) => (Some(*kind), None),
        };
        all.extend(kind.map(|k| ("Content-Type", k.into())));
        all.extend(length.map(|n| ("Content-Length", n.to_string())));
        all.extend(self.headers.iter().cloned());
        all
    }

    /// The fields of HTTP/2.
    pub fn fields(&self, date_ms: u64) -> Vec<(String, String)> {
        self.all(date_ms).into_iter().map(|(n, v)| (n.to_ascii_lowercase(), v)).collect()
    }

    /// The bytes of HTTP/1.1, with the body if it is known.
    pub fn text(&self, date_ms: u64, keep: bool) -> Vec<u8> {
        let mut s = format!("HTTP/1.1 {} {}\r\n", self.status, reason(self.status));
        for (n, v) in self.all(date_ms) {
            s += &format!("{n}: {v}\r\n");
        }
        if matches!(self.body, Body::Goes(_)) {
            s += "Transfer-Encoding: chunked\r\n";
        }
        if !keep {
            s += "Connection: close\r\n";
        }
        let mut b = (s + "\r\n").into_bytes();
        if let Body::Whole(_, body) = &self.body {
            b.extend_from_slice(body);
        }
        b
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        408 => "Request Timeout",
        409 => "Conflict",
        411 => "Length Required",
        412 => "Precondition Failed",
        413 => "Content Too Large",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        507 => "Insufficient Storage",
        _ => "Unknown",
    }
}

/// The date of HTTP (RFC 9110, 5.6.7), from seconds since 1970.
fn date(s: u64) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let (days, s) = (s / 86_400, s % 86_400);
    // Howard Hinnant, "chrono-Compatible Low-Level Date Algorithms",
    // civil_from_days, for days since 1970 and later: years begin in March.
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 2 } else { mp - 10 };
    let year = yoe + era * 400 + u64::from(month < 2);
    let (weekday, month) = (DAYS[(days % 7) as usize], MONTHS[(month % 12) as usize]);
    format!("{weekday}, {day:02} {month} {year:04} {:02}:{:02}:{:02} GMT", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn parse(s: &str) -> Result<Head> {
        Head::parse(s.as_bytes())
    }

    fn with(headers: &str) -> Result<Head> {
        parse(&format!("GET /x HTTP/1.1\r\nHost: h{headers}"))
    }

    #[test]
    fn one_reading_of_a_request() {
        let h =
            with("\r\nContent-Length: 12\r\nEXPECT: 100-Continue\r\nCookie: a\r\nCookie: b\r\nConnection: x, Close")
                .unwrap();
        assert_eq!(
            (h.method, h.path.as_str(), h.length, h.expects, h.keep),
            (Method::Get, "/x", Some(12), true, false)
        );
        assert!(with("").unwrap().keep);
        assert_eq!(parse("PATCH /x HTTP/1.1\r\nHost: h").unwrap().method, Method::Other);
        for bad in [
            "GET /x HTTP/1.1",
            "GET /x HTTP/1.0\r\nHost: h",
            "GET  /x HTTP/1.1\r\nHost: h",
            "GET http://h/x HTTP/1.1\r\nHost: h",
            "G(T /x HTTP/1.1\r\nHost: h",
            "GET /x HTTP/1.1\r\nHost: h\r\nHost: h",
            "GET /x HTTP/1.1\nHost: h",
            "GET /\u{e9} HTTP/1.1\r\nHost: h",
            "",
        ] {
            assert_eq!(parse(bad).err().map(|f| f.code), Some(Code::Malformed), "{bad:?}");
        }
        for bad in [
            "Transfer-Encoding: chunked",
            "Transfer-Encoding: identity",
            "Content-Length: 1\r\nContent-Length: 1",
            "Content-Length: +1",
            "Content-Length: 1, 1",
            "Content-Length:",
            "Content-Length: 99999999999999999999",
            "Expect: something",
            "Folded: a\r\n b",
            "Space : a",
            "nothing",
            "Bare: a\rb",
            "Bare: a\nb",
        ] {
            assert_eq!(with(&format!("\r\n{bad}")).err().map(|f| f.code), Some(Code::Malformed), "{bad:?}");
        }
    }

    #[test]
    fn what_the_headers_say() {
        let hex64 = "ab".repeat(32);
        assert_eq!(*with(&format!("\r\nAuthorization: bearer {hex64}")).unwrap().token().unwrap(), [0xab; 32]);
        for no in ["", "\r\nAuthorization: Basic abab", "\r\nAuthorization: Bearer ab"] {
            assert_eq!(with(no).unwrap().token().err().unwrap().code, Code::Refused);
        }
        assert_eq!([0, 60].map(|n| with(&format!("\r\nCBB-Life: {n}")).unwrap().life().unwrap()), [0, 60]);
        for no in ["", "\r\nCBB-Life: -1", "\r\nCBB-Life: +1", "\r\nCBB-Life:"] {
            assert_eq!(with(no).unwrap().life().err().unwrap().code, Code::Malformed);
        }
    }

    #[test]
    fn paths_have_one_spelling() {
        let (n, t) = ("0a".repeat(32), "0b".repeat(8));
        let name = Name([10; 32]);
        let at = |p: &str| Target::of(&format!("/cbb/1/{p}")).map_err(|f| f.code);
        assert_eq!(at("server"), Ok(Target::Server));
        assert_eq!(at(&format!("box/{n}")), Ok(Target::Box(name)));
        assert_eq!(at(&format!("box/{n}/live")), Ok(Target::Live(name)));
        assert_eq!(at(&format!("box/{n}/units")), Ok(Target::Units(name)));
        assert_eq!(at(&format!("box/{n}/units/{t}")), Ok(Target::Upto(name, 0x0b0b_0b0b_0b0b_0b0b)));
        for p in [
            format!("box/{}", n.to_uppercase()),
            format!("box/{n}0"),
            format!("box/{n}/units/{t}0"),
            format!("box/{n}/units/{}", &t[1..]),
            format!("box/{n}/units/{}", t.to_uppercase()),
            format!("box/{n}/units/+{}", &t[1..]),
            format!("box/{n}/units/copy"),
            format!("box/{n}/units/"),
        ] {
            assert_eq!(at(&p), Err(Code::Malformed), "{p}");
        }
        for p in [
            "",
            "server/",
            "server?x",
            "group",
            &format!("group/{n}"),
            &format!("box/{n}/"),
            &format!("box/{n}/items"),
            &format!("box/{n}/units/copy/{t}"),
            &format!("box/{n}/units/{t}/{t}"),
        ] {
            assert_eq!(at(p), Err(Code::Unknown), "{p}");
        }
        assert_eq!(Target::of("/cbb/2/server").err().unwrap().code, Code::Unknown);
    }

    #[test]
    fn dates_are_right() {
        for (s, text) in [
            (0, "Thu, 01 Jan 1970 00:00:00 GMT"),
            (784_111_777, "Sun, 06 Nov 1994 08:49:37 GMT"),
            (951_782_400, "Tue, 29 Feb 2000 00:00:00 GMT"),
            (1_798_761_599, "Thu, 31 Dec 2026 23:59:59 GMT"),
        ] {
            assert_eq!(date(s), text);
        }
    }

    proptest! {
        /// Whatever comes, it is read or refused.
        #[test]
        fn any_bytes_are_read_or_refused(b in proptest::collection::vec(any::<u8>(), 0..200), s in "[ -~\r\n:]{0,99}") {
            let _ = Head::parse(&b);
            let _ = with(&format!("\r\n{s}")).map(|h| (h.token().is_ok(), h.life().is_ok()));
            let _ = Target::of(&s);
        }
    }
}
