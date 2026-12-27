// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The heads of requests and responses (RFC 9113, section 8). What two readers
//! could understand in two ways is refused.

use alloc::vec::Vec;

use super::hpack::{Field, Text};

/// The head of a request, as a server gets it.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: Text,
    pub path: Text,
    /// The name of the server, from `:authority` or `host`.
    pub authority: Text,
    pub fields: Vec<Field>,
}

/// The head of a response, as a client gets it.
#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub fields: Vec<Field>,
}

/// The value of a field; None if it is absent, and if it comes twice, because then
/// nobody knows which one holds.
fn only<'a>(fields: &'a [Field], name: &str) -> Option<&'a [u8]> {
    let mut all = fields.iter().filter(|(n, _)| **n == *name.as_bytes());
    let (_, value) = all.next()?;
    all.next().is_none().then_some(value)
}

impl Request {
    /// The value of a field that comes once; `name` in lower case.
    pub fn field(&self, name: &str) -> Option<&[u8]> {
        only(&self.fields, name)
    }

    /// The head of these fields; an error says what is wrong with them.
    pub(super) fn read(fields: Vec<Field>) -> Result<(Request, Option<u64>), &'static str> {
        let mut fields = fields.into_iter().peekable();
        let (mut method, mut scheme, mut authority, mut path) = (None, None, None, None);
        while let Some((name, value)) = fields.next_if(|(name, _)| name.starts_with(b":")) {
            let place = match &*name {
                b":method" => &mut method,
                b":scheme" => &mut scheme,
                b":authority" => &mut authority,
                b":path" => &mut path,
                _ => return Err("a request with an unknown pseudo-header field"),
            };
            if place.replace(value).is_some() {
                return Err("a request with a pseudo-header field twice");
            }
        }
        let fields: Vec<Field> = fields.collect();
        let length = check(&fields)?;
        let (Some(method), Some(_), Some(path)) = (method, scheme, path) else {
            return Err("a request without a method, a scheme or a path");
        };
        if method.is_empty() || !method.iter().all(|b| token(*b)) {
            return Err("a request with a bad method");
        }
        if !(path.starts_with(b"/") || *path == *b"*") || !path.iter().all(|b| (0x21..0x7f).contains(b)) {
            return Err("a request with a bad path");
        }
        let hosts = fields.iter().filter(|(name, _)| **name == *b"host").map(|(_, value)| value);
        let mut authorities = authority.iter().chain(hosts);
        let authority = authorities.next().cloned().ok_or("a request without the name of a server")?;
        if authorities.any(|other| *other != authority) || !authority.iter().all(|b| (0x21..0x7f).contains(b)) {
            return Err("a request with a bad name of a server");
        }
        Ok((Request { method, path, authority, fields }, length))
    }
}

impl Response {
    /// The value of a field that comes once; `name` in lower case.
    pub fn field(&self, name: &str) -> Option<&[u8]> {
        only(&self.fields, name)
    }

    pub(super) fn read(mut fields: Vec<Field>) -> Result<(Response, Option<u64>), &'static str> {
        const BAD: &str = "a response without a status";
        let (name, status) = (!fields.is_empty()).then(|| fields.remove(0)).ok_or(BAD)?;
        let status = match *status {
            [a @ b'1'..=b'9', b @ b'0'..=b'9', c @ b'0'..=b'9'] if *name == *b":status" => {
                [a, b, c].iter().fold(0u16, |n, d| n.saturating_mul(10).saturating_add(u16::from(d & 0x0f)))
            }
            _ => return Err(BAD),
        };
        // These have no body, whatever their length says.
        let length = check(&fields)?.filter(|_| status != 204 && status != 304);
        Ok((Response { status, fields }, length))
    }
}

/// Checks the fields after the pseudo-header fields, and gives the length of the
/// body that they tell.
pub(super) fn check(fields: &[Field]) -> Result<Option<u64>, &'static str> {
    let mut length = None;
    for (name, value) in fields {
        if name.is_empty() || !name.iter().all(|b| token(*b) && !b.is_ascii_uppercase()) {
            return Err("a field with a bad name");
        }
        let edge = |b: Option<&u8>| b.is_some_and(|b| *b == b' ' || *b == b'\t');
        if value.iter().any(|b| matches!(b, 0 | b'\r' | b'\n')) || edge(value.first()) || edge(value.last()) {
            return Err("a field with a bad value");
        }
        match &**name {
            b"connection" | b"proxy-connection" | b"keep-alive" | b"transfer-encoding" | b"upgrade" => {
                return Err("a field of HTTP/1.1's connections");
            }
            b"te" if **value != *b"trailers" => return Err("a field of HTTP/1.1's connections"),
            b"content-length" => {
                let digits = !value.is_empty() && value.iter().all(u8::is_ascii_digit);
                let n = digits.then(|| core::str::from_utf8(value).ok()?.parse::<u64>().ok()).flatten();
                if n.is_none() || length.is_some_and(|l| l != n) {
                    return Err("a bad length of the body");
                }
                length = Some(n);
            }
            _ => {}
        }
    }
    Ok(length.flatten())
}

/// Whether the byte may stand in a name (RFC 9110, section 5.6.2).
fn token(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}
