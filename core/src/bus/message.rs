// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! CBB's messages between the devices of a group (docs/bus.md): one map in
//! the strict CBOR profile per transfer. Every message starts with the
//! version, the kind, a random ID and, in an answer, the ID of what it
//! answers. The sender is the device the bus names; a message never states
//! its own.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use crate::bytes::sha256;
use crate::cbor::{self, Rule, Value};
use crate::names::is_hidden;
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::local::Number;
use crate::bus::recognition::Secret;
use crate::secret::Redacted;

/// The version of the messages.
pub const VERSION: u64 = 1;

/// The application protocols of the bus CBB uses, from its range for
/// private use. The bus limits what a device takes by them.
pub mod protocol {
    /// State, settings, notices.
    pub const CONTROL: u16 = 0xF000;
    /// The announcement of a copy, with a small text inside.
    pub const COPY: u16 = 0xF001;
    /// Secrets.
    pub const SECRET: u16 = 0xF003;
}

/// What a phone or a computer takes of each protocol, in packets of 1,024
/// bytes. A protocol that is not here is refused before it arrives.
pub const LIMITS: [(u16, u32); 3] = [(protocol::CONTROL, 256), (protocol::COPY, 128), (protocol::SECRET, 1025)];

/// The longest text inside `copy`, in bytes.
pub const MAX_TEXT: usize = 64 << 10;
/// The longest secret, in bytes: it is in its message whole.
pub const MAX_SECRET: usize = 1 << 20;
/// The longest `hello`, in bytes.
pub const MAX_HELLO: usize = 4 << 10;
/// The longest name of a system in a `hello`, in bytes.
pub const MAX_OS: usize = 16;
/// The longest version of a system in a `hello`, in bytes.
pub const MAX_OS_VERSION: usize = 32;
/// The type of a text.
pub const TEXT: &str = "text/plain;charset=utf-8";

/// A random ID, of a message or of a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(pub [u8; 16]);

impl Id {
    /// A new one.
    pub fn random() -> Result<Id, crate::bus::error::Error> {
        let mut id = [0; 16];
        getrandom::fill(&mut id).map_err(|e| crate::bus::error::Error::Random(e.to_string()))?;
        Ok(Id(id))
    }
}

/// What a device says of its last copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It lives and may be offered.
    Live,
    /// A secret: it lives and is never offered.
    Secret,
    /// Its lifetime ended.
    Gone,
    /// It reached nobody.
    Unsent,
}

impl State {
    const ALL: [State; 4] = [State::Live, State::Secret, State::Gone, State::Unsent];

    fn number(self) -> u64 {
        match self {
            State::Live => 0,
            State::Secret => 1,
            State::Gone => 2,
            State::Unsent => 3,
        }
    }
}

/// The last copy of a device, as its `hello` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Last {
    /// The copy.
    pub id: Id,
    /// Its age in seconds when the message was made.
    pub age: u64,
    /// Its state.
    pub state: State,
    /// The group's copy the device had when it made this one.
    pub after: Option<Id>,
}

/// What a device takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Takes {
    /// Copies.
    pub copies: bool,
    /// Secrets.
    pub secrets: bool,
    /// Remote paste.
    pub paste: bool,
    /// Quick actions.
    pub actions: bool,
}

/// `hello`: what a device is and what its clipboard holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hello {
    /// The version of its app.
    pub version: String,
    /// What it is: "phone", "laptop" and so on, as `Device.form` of the app
    /// API names it.
    pub form: String,
    /// Its last copy.
    pub last: Option<Last>,
    /// The number up to which nothing more of it comes to this receiver.
    pub number: u64,
    /// The number of the group settings it holds; 0 for none.
    pub settings: u64,
    /// What it takes.
    pub takes: Takes,
    /// Its system: "linux", "ios" and so on, as `Device.os` of the app API
    /// names it. The one here has passed [`os_ok`].
    pub os: Option<String>,
    /// The version of its system, as a person names it. The one here has
    /// passed [`os_version_ok`].
    pub os_version: Option<String>,
    /// The hardware address of its network card.
    pub mac: Option<Mac>,
}

/// The hardware address of a network card.
pub type Mac = [u8; 6];

/// Whether a `hello` may name this system: 1 to 16 lowercase letters and
/// digits.
pub fn os_ok(os: &str) -> bool {
    (1..=MAX_OS).contains(&os.len()) && os.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// Whether a `hello` may name this version of a system: 1 to 32 bytes, no
/// hidden character.
pub fn os_version_ok(version: &str) -> bool {
    (1..=MAX_OS_VERSION).contains(&version.len()) && !version.chars().any(is_hidden)
}

/// `copy` or `secret`: a copy given to a device.
#[derive(Clone, PartialEq, Eq)]
pub struct Copy {
    /// The copy.
    pub id: Id,
    /// The sender's number of it.
    pub number: u64,
    /// The device it was copied on.
    pub source: DeviceId,
    /// Its age in seconds when the message was made.
    pub age: u64,
    /// Whether it is a secret, which only its source gives.
    pub secret: bool,
    /// Its text.
    pub text: Zeroizing<String>,
}

impl fmt::Debug for Copy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = f.debug_struct("Copy");
        s.field("id", &self.id).field("number", &self.number).field("source", &self.source);
        s.field("age", &self.age).field("secret", &self.secret).field("text", &Redacted(self.text.len())).finish()
    }
}

/// `secret-mark`: a secret is the current copy, for a device that takes
/// none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretMark {
    /// The copy.
    pub id: Id,
    /// The sender's number of it.
    pub number: u64,
    /// Its age in seconds when the message was made.
    pub age: u64,
}

/// `local-secret`: what the host gives a device to be recognized by on a
/// local network ([`crate::bus::local`]).
#[derive(Clone, PartialEq, Eq)]
pub struct LocalSecret {
    /// Its number.
    pub number: Number,
    /// The secret of the group.
    pub secret: Secret,
    /// The return key of the receiver.
    pub return_key: Secret,
}

impl fmt::Debug for LocalSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalSecret").field("number", &self.number).field("secret", &Redacted(32)).finish()
    }
}

/// Why a device refused, in a word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The word.
    pub code: String,
}

/// What a message says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// It arrived.
    Ok,
    /// It was refused.
    Refused(Refused),
    /// Who a device is; answered with the receiver's own.
    Hello(Hello),
    /// A copy or a secret; answered with `ok` or `refused`.
    Copy(Copy),
    /// There is a secret; answered with `ok` or `refused`.
    SecretMark(SecretMark),
    /// The secret of the group for its local networks, from the host;
    /// answered with `ok`.
    LocalSecret(LocalSecret),
    /// A kind or a version this device does not know. Only read, never
    /// written.
    Unknown,
}

/// One message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Its ID.
    pub id: Id,
    /// The message it answers.
    pub re: Option<Id>,
    /// What it says.
    pub body: Body,
}

const K_VERSION: u16 = 0;
const K_KIND: u16 = 1;
const K_ID: u16 = 2;
const K_RE: u16 = 3;

const OK: u64 = 1;
const REFUSED: u64 = 2;
const HELLO: u64 = 3;
const COPY: u64 = 4;
const LOCAL_SECRET: u64 = 5;
const SECRET: u64 = 6;
const SECRET_MARK: u64 = 7;

/// The rule a message breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Malformed {
    /// A rule of the CBOR profile.
    Cbor(Rule),
    /// A field that is missing or not what it has to be.
    Field(&'static str),
}

impl From<Rule> for Malformed {
    fn from(r: Rule) -> Malformed {
        Malformed::Cbor(r)
    }
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Malformed::Cbor(r) => write!(f, "{r}"),
            Malformed::Field(name) => f.write_str(name),
        }
    }
}

type Fields<'a> = Vec<(u16, Value<'a>)>;

fn flag(on: bool) -> Value<'static> {
    Value::Uint(u64::from(on))
}

fn uint(v: Option<&Value<'_>>, field: &'static str) -> Result<u64, Malformed> {
    v.and_then(Value::as_uint).ok_or(Malformed::Field(field))
}

fn text(v: Option<&Value<'_>>, field: &'static str) -> Result<String, Malformed> {
    v.and_then(Value::as_text).map(String::from).ok_or(Malformed::Field(field))
}

fn id(v: &Value<'_>, field: &'static str) -> Result<Id, Malformed> {
    v.as_bytes().and_then(|b| b.try_into().ok()).map(Id).ok_or(Malformed::Field(field))
}

fn an_id(v: Option<&Value<'_>>, field: &'static str) -> Result<Id, Malformed> {
    v.ok_or(Malformed::Field(field)).and_then(|v| id(v, field))
}

fn last_value(l: &Last) -> Value<'_> {
    let mut m: Fields<'_> =
        vec![(0, Value::Bytes(&l.id.0)), (1, Value::Uint(l.age)), (2, Value::Uint(l.state.number()))];
    m.extend(l.after.as_ref().map(|a| (3, Value::Bytes(&a.0))));
    Value::Map(m)
}

fn read_last(v: &Value<'_>) -> Result<Last, Malformed> {
    let state = uint(v.get(2), "hello/last/state")?;
    Ok(Last {
        id: an_id(v.get(0), "hello/last/id")?,
        age: uint(v.get(1), "hello/last/age")?,
        state: State::ALL.into_iter().find(|s| s.number() == state).ok_or(Malformed::Field("hello/last/state"))?,
        after: v.get(3).map(|a| id(a, "hello/last/after")).transpose()?,
    })
}

impl Message {
    /// Its bytes. They hold the text of a copy, so they erase themselves.
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let kind = match &self.body {
            Body::Ok | Body::Unknown => OK,
            Body::Refused(_) => REFUSED,
            Body::Hello(_) => HELLO,
            Body::Copy(c) if c.secret => SECRET,
            Body::Copy(_) => COPY,
            Body::SecretMark(_) => SECRET_MARK,
            Body::LocalSecret(_) => LOCAL_SECRET,
        };
        let mut m: Fields<'_> =
            vec![(K_VERSION, Value::Uint(VERSION)), (K_KIND, Value::Uint(kind)), (K_ID, Value::Bytes(&self.id.0))];
        m.extend(self.re.as_ref().map(|r| (K_RE, Value::Bytes(&r.0))));
        let digest;
        match &self.body {
            Body::Ok | Body::Unknown => {}
            Body::Refused(r) => m.push((4, Value::Text(&r.code))),
            Body::Hello(h) => {
                m.extend([(4, Value::Text(&h.version)), (5, Value::Text(&h.form))]);
                m.extend(h.last.as_ref().map(|l| (6, last_value(l))));
                m.extend([(7, Value::Uint(h.number)), (8, Value::Uint(h.settings))]);
                let t = &h.takes;
                m.push((
                    9,
                    Value::Map(vec![
                        (0, flag(t.copies)),
                        (1, flag(t.secrets)),
                        (2, flag(t.paste)),
                        (3, flag(t.actions)),
                    ]),
                ));
                m.extend(h.os.as_deref().map(|v| (10, Value::Text(v))));
                m.extend(h.os_version.as_deref().map(|v| (11, Value::Text(v))));
                m.extend(h.mac.as_ref().map(|v| (12, Value::Bytes(v))));
            }
            Body::Copy(c) => {
                digest = sha256(c.text.as_bytes());
                let size = u64::try_from(c.text.len()).unwrap_or(u64::MAX);
                m.extend([
                    (4, Value::Bytes(&c.id.0)),
                    (5, Value::Uint(c.number)),
                    (6, Value::Bytes(&c.source.0)),
                    (7, Value::Uint(c.age)),
                    (
                        8,
                        Value::Array(vec![Value::Map(vec![
                            (0, Value::Text(TEXT)),
                            (2, Value::Uint(size)),
                            (3, Value::Bytes(&digest)),
                        ])]),
                    ),
                    (9, Value::Text(&c.text)),
                ]);
            }
            Body::SecretMark(s) => {
                m.extend([(4, Value::Bytes(&s.id.0)), (5, Value::Uint(s.number)), (6, Value::Uint(s.age))]);
            }
            Body::LocalSecret(s) => m.extend([
                (4, Value::Uint(s.number.epoch.into())),
                (5, Value::Uint(s.number.count.into())),
                (6, Value::Bytes(s.secret.as_slice())),
                (7, Value::Bytes(s.return_key.as_slice())),
            ]),
        }
        Zeroizing::new(Value::Map(m).encode())
    }

    /// Reads a message. A field nobody knows is passed over; a kind or a
    /// version nobody knows is [`Body::Unknown`].
    pub fn decode(bytes: &[u8]) -> Result<Message, Malformed> {
        let m = cbor::decode(bytes)?;
        if m.as_map().is_none() {
            return Err(Malformed::Field("message/map"));
        }
        let version = uint(m.get(K_VERSION), "message/version")?;
        let kind = uint(m.get(K_KIND), "message/kind")?;
        let message = an_id(m.get(K_ID), "message/id")?;
        let re = m.get(K_RE).map(|r| id(r, "message/re")).transpose()?;
        let body = match kind {
            _ if version != VERSION => Body::Unknown,
            OK => Body::Ok,
            REFUSED => Body::Refused(Refused { code: text(m.get(4), "refused/code")? }),
            HELLO if bytes.len() > MAX_HELLO => return Err(Malformed::Field("hello/length")),
            HELLO => Body::Hello(read_hello(&m)?),
            COPY | SECRET => match read_copy(&m, kind == SECRET)? {
                Some(c) => Body::Copy(c),
                None => Body::Unknown,
            },
            SECRET_MARK => Body::SecretMark(SecretMark {
                id: an_id(m.get(4), "secret-mark/id")?,
                number: uint(m.get(5), "secret-mark/number")?,
                age: uint(m.get(6), "secret-mark/age")?,
            }),
            LOCAL_SECRET => Body::LocalSecret(read_local_secret(&m)?),
            _ => Body::Unknown,
        };
        Ok(Message { id: message, re, body })
    }
}

/// A text that may be absent, and passes `ok` when it is there.
fn optional(v: Option<&Value<'_>>, ok: fn(&str) -> bool, field: &'static str) -> Result<Option<String>, Malformed> {
    let read = |v: &Value<'_>| v.as_text().filter(|t| ok(t)).map(String::from).ok_or(Malformed::Field(field));
    v.map(read).transpose()
}

fn read_hello(m: &Value<'_>) -> Result<Hello, Malformed> {
    let takes = m.get(9).filter(|t| t.as_map().is_some()).ok_or(Malformed::Field("hello/takes"))?;
    let on = |key| takes.get(key).and_then(Value::as_uint) == Some(1);
    let mac = |v: &Value<'_>| v.as_bytes().and_then(|b| b.try_into().ok()).ok_or(Malformed::Field("hello/mac"));
    Ok(Hello {
        version: text(m.get(4), "hello/version")?,
        form: text(m.get(5), "hello/form")?,
        last: m.get(6).map(read_last).transpose()?,
        number: uint(m.get(7), "hello/number")?,
        settings: uint(m.get(8), "hello/settings")?,
        takes: Takes { copies: on(0), secrets: on(1), paste: on(2), actions: on(3) },
        os: optional(m.get(10), os_ok, "hello/os")?,
        os_version: optional(m.get(11), os_version_ok, "hello/os_version")?,
        mac: m.get(12).map(mac).transpose()?,
    })
}

fn read_local_secret(m: &Value<'_>) -> Result<LocalSecret, Malformed> {
    let secret = |v: Option<&Value<'_>>, field| {
        let bytes = v.and_then(Value::as_bytes).and_then(|b| b.try_into().ok());
        bytes.map(Zeroizing::new).ok_or(Malformed::Field(field))
    };
    let epoch = uint(m.get(4), "local/epoch")?;
    let count = uint(m.get(5), "local/count")?;
    Ok(LocalSecret {
        number: Number {
            epoch: epoch.try_into().map_err(|_| Malformed::Field("local/epoch"))?,
            count: count.try_into().map_err(|_| Malformed::Field("local/count"))?,
        },
        secret: secret(m.get(6), "local/secret")?,
        return_key: secret(m.get(7), "local/return_key")?,
    })
}

/// A copy of one text; None for one that lists other content, which this
/// device cannot fetch.
fn read_copy(m: &Value<'_>, secret: bool) -> Result<Option<Copy>, Malformed> {
    let items = m.get(8).and_then(Value::as_array).ok_or(Malformed::Field("copy/items"))?;
    let [item] = items else { return Ok(None) };
    if item.get(0).and_then(Value::as_text) != Some(TEXT) {
        return Ok(None);
    }
    let Some(inside) = m.get(9) else { return Ok(None) };
    let inside = inside.as_text().ok_or(Malformed::Field("copy/text"))?;
    if inside.len() > if secret { MAX_SECRET } else { MAX_TEXT } {
        return Err(Malformed::Field("copy/text/length"));
    }
    if item.get(2).and_then(Value::as_uint) != u64::try_from(inside.len()).ok()
        || item.get(3).and_then(Value::as_bytes) != Some(sha256(inside.as_bytes()).as_slice())
    {
        return Err(Malformed::Field("copy/text/hash"));
    }
    let source = m.get(6).and_then(Value::as_bytes).and_then(DeviceId::from_reference);
    Ok(Some(Copy {
        id: an_id(m.get(4), "copy/id")?,
        number: uint(m.get(5), "copy/number")?,
        source: source.ok_or(Malformed::Field("copy/source"))?,
        age: uint(m.get(7), "copy/age")?,
        secret,
        text: Zeroizing::new(inside.into()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello() -> Hello {
        Hello {
            version: "0.7.0".into(),
            form: "phone".into(),
            last: Some(Last { id: Id([7; 16]), age: 12, state: State::Unsent, after: Some(Id([8; 16])) }),
            number: 40,
            settings: 0,
            takes: Takes { copies: true, ..Takes::default() },
            os: Some("linux".into()),
            os_version: Some("Debian 13".into()),
            mac: Some([2, 0, 0, 0, 0, 1]),
        }
    }

    fn copy(text: &str) -> Copy {
        let text = Zeroizing::new(text.into());
        Copy { id: Id([1; 16]), number: 3, source: DeviceId([2; 32]), age: 0, secret: false, text }
    }

    fn secret(text: &str) -> Copy {
        Copy { secret: true, ..copy(text) }
    }

    fn local_secret() -> LocalSecret {
        let (secret, return_key) = (Zeroizing::new([5; 32]), Zeroizing::new([6; 32]));
        LocalSecret { number: Number { epoch: 2, count: 3 }, secret, return_key }
    }

    fn message(body: Body) -> Message {
        Message { id: Id([9; 16]), re: None, body }
    }

    #[test]
    fn every_message_reads_back() {
        let mut empty = hello();
        empty.last = None;
        (empty.os, empty.os_version, empty.mac) = (None, None, None);
        for (re, body) in [
            (Some(Id([1; 16])), Body::Ok),
            (Some(Id([1; 16])), Body::Refused(Refused { code: "older".into() })),
            (None, Body::Hello(hello())),
            (Some(Id([1; 16])), Body::Hello(empty)),
            (None, Body::Copy(copy("Grüße, 世界"))),
            (None, Body::Copy(copy(""))),
            (None, Body::Copy(copy(&"x".repeat(MAX_TEXT)))),
            (None, Body::Copy(secret("hunter2"))),
            (None, Body::Copy(secret(&"x".repeat(MAX_SECRET)))),
            (None, Body::SecretMark(SecretMark { id: Id([1; 16]), number: 4, age: 2 })),
            (None, Body::LocalSecret(local_secret())),
        ] {
            let m = Message { id: Id([9; 16]), re, body };
            assert_eq!(Message::decode(&m.encode()), Ok(m));
        }
    }

    #[test]
    fn the_bytes_of_a_message_stay_the_same() {
        // The map of 4 entries: v 1, kind ok, id, re.
        let ok = Message { id: Id([0xAA; 16]), re: Some(Id([0xBB; 16])), body: Body::Ok };
        let mut want = vec![0xA4, 0x00, 0x01, 0x01, 0x01, 0x02, 0x50];
        want.extend([0xAA; 16]);
        want.extend([0x03, 0x50]);
        want.extend([0xBB; 16]);
        assert_eq!(*ok.encode(), want);
    }

    /// A message has one encoding: another one of the same fields is no
    /// message, so that no two readers can take it differently.
    #[test]
    fn a_message_in_another_encoding_is_refused() {
        let id = |out: &mut Vec<u8>| {
            out.extend([0x02, 0x50]);
            out.extend([0xAA; 16]);
        };
        let whole = |head: &[u8], tail: &[u8]| {
            let mut m = head.to_vec();
            id(&mut m);
            m.extend(tail);
            m
        };
        let good = whole(&[0xA3, 0x00, 0x01, 0x01, 0x01], &[]);
        assert_eq!(Message::decode(&good).unwrap().body, Body::Ok);
        let mut unsorted = vec![0xA3];
        id(&mut unsorted);
        unsorted.extend([0x00, 0x01, 0x01, 0x01]);
        for (what, m) in [
            ("a number in more bytes than it needs", whole(&[0xA3, 0x00, 0x18, 0x01, 0x01, 0x01], &[])),
            ("a key in more bytes than it needs", whole(&[0xA3, 0x18, 0x00, 0x01, 0x01, 0x01], &[])),
            ("the count in more bytes than it needs", whole(&[0xB8, 0x03, 0x00, 0x01, 0x01, 0x01], &[])),
            ("a map without its count", whole(&[0xBF, 0x00, 0x01, 0x01, 0x01], &[0xFF])),
            ("a key twice", whole(&[0xA4, 0x00, 0x01, 0x01, 0x01, 0x01, 0x03], &[])),
            ("a byte after the end", whole(&[0xA3, 0x00, 0x01, 0x01, 0x01], &[0x00])),
            ("keys out of order", unsorted),
        ] {
            assert!(Message::decode(&m).is_err(), "{what}");
        }
    }

    /// The message with its field `key` replaced or added.
    fn with(m: &Message, key: u16, v: Value<'_>) -> Vec<u8> {
        let bytes = m.encode();
        let Value::Map(mut fields) = cbor::decode(&bytes).unwrap() else { panic!("a map") };
        fields.retain(|(k, _)| *k != key);
        fields.push((key, v));
        Value::Map(fields).encode()
    }

    #[test]
    fn unknown_fields_are_passed_over_and_unknown_kinds_named() {
        let m = message(Body::Hello(hello()));
        assert_eq!(Message::decode(&with(&m, 900, Value::Uint(1))), Ok(m.clone()));
        assert_eq!(Message::decode(&with(&m, K_KIND, Value::Uint(900))).unwrap().body, Body::Unknown);
        assert_eq!(Message::decode(&with(&m, K_VERSION, Value::Uint(2))).unwrap().body, Body::Unknown);
    }

    /// The system, its version and the network card's address in a `hello`,
    /// from the examples every reader of the messages shares.
    #[test]
    fn a_hello_names_its_system_or_is_refused() {
        #[derive(serde::Deserialize)]
        struct Example {
            what: String,
            message: String,
            os: Option<String>,
            os_version: Option<String>,
            mac: Option<String>,
            refused: Option<String>,
        }
        let examples: Vec<Example> =
            serde_json::from_str(include_str!("../../../testdata/bus/hello.json")).expect("the examples");
        for e in examples {
            let bytes: Vec<u8> = (0..e.message.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&e.message[i..i + 2], 16).unwrap())
                .collect();
            let m = match (Message::decode(&bytes), &e.refused) {
                (Ok(m), None) => m,
                (Err(rule), Some(want)) => {
                    assert_eq!(rule.to_string(), *want, "{}", e.what);
                    continue;
                }
                (got, _) => panic!("{}: {got:?}", e.what),
            };
            assert_eq!(*m.encode(), bytes, "{}", e.what);
            let Body::Hello(h) = m.body else { panic!("{}: a hello", e.what) };
            let mac = h.mac.map(|m| m.map(|b| crate::bytes::hex(&[b])).join(":"));
            assert_eq!((h.os, h.os_version, mac), (e.os, e.os_version, e.mac), "{}", e.what);
        }
    }

    #[test]
    fn a_copy_of_other_content_is_not_understood_and_not_misread() {
        let m = message(Body::Copy(copy("x")));
        let image = Value::Array(vec![Value::Map(vec![(0, Value::Text("image/png"))])]);
        assert_eq!(Message::decode(&with(&m, 8, image)).unwrap().body, Body::Unknown);
    }

    #[test]
    fn a_secret_fits_its_protocol_and_is_never_shown() {
        let longest = message(Body::Copy(secret(&"x".repeat(MAX_SECRET))));
        let packets = LIMITS.iter().find(|(p, _)| *p == protocol::SECRET).unwrap().1;
        assert!(longest.encode().len() <= usize::try_from(packets).unwrap() * 1024);
        let longer = message(Body::Copy(secret(&"x".repeat(MAX_SECRET + 1))));
        assert_eq!(Message::decode(&longer.encode()), Err(Malformed::Field("copy/text/length")));
        for m in [message(Body::Copy(secret("hunter2"))), message(Body::Copy(copy("hunter2")))] {
            assert!(!format!("{m:?}").contains("hunter2"), "{m:?}");
        }
    }

    #[test]
    fn a_local_secret_is_whole_and_never_shown() {
        let m = message(Body::LocalSecret(local_secret()));
        for (key, value, rule) in [
            (4, Value::Uint(1 << 16), "local/epoch"),
            (5, Value::Uint(1 << 32), "local/count"),
            (6, Value::Bytes(&[5; 31]), "local/secret"),
            (6, Value::Text("x"), "local/secret"),
            (7, Value::Bytes(&[6; 33]), "local/return_key"),
        ] {
            assert_eq!(Message::decode(&with(&m, key, value)), Err(Malformed::Field(rule)));
        }
        let shown = format!("{m:?}");
        assert!(!shown.contains("5, 5") && !shown.contains("6, 6"), "{shown}");
    }

    #[test]
    fn broken_messages_are_refused() {
        let m = message(Body::Copy(copy("x")));
        for (key, value, rule) in [
            (9, Value::Text("y"), "copy/text/hash"),
            (4, Value::Bytes(&[1; 15]), "copy/id"),
            (6, Value::Bytes(&[1; 31]), "copy/source"),
            (K_ID, Value::Uint(1), "message/id"),
        ] {
            assert_eq!(Message::decode(&with(&m, key, value)), Err(Malformed::Field(rule)));
        }
        let long = "x".repeat(MAX_TEXT + 1);
        assert_eq!(
            Message::decode(&message(Body::Copy(copy(&long))).encode()),
            Err(Malformed::Field("copy/text/length"))
        );
        let mut wide = hello();
        wide.version = "x".repeat(MAX_HELLO);
        assert_eq!(Message::decode(&message(Body::Hello(wide)).encode()), Err(Malformed::Field("hello/length")));
        assert!(Message::decode(&[]).is_err());
        assert!(Message::decode(&[0x01]).is_err());
    }
}
