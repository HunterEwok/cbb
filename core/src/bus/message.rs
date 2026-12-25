// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! CBB's messages between the devices of a group (docs/bus.md): one map in
//! the strict CBOR profile per transfer. Every message starts with the
//! version, the kind, a random ID and, in an answer, the ID of what it
//! answers. The sender is the device the bus names; a message never states
//! its own.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use crate::bytes::sha256;
use crate::cbor::{self, Rule, Value};
use crate::media::{Manifest, Part, is_type};
use crate::names::{files_ok, is_hidden};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::away::Hub;
use crate::bus::carried::{Code, Stands, Why};
use crate::bus::command::{MAX_ACTION, MAX_FOR_MS, MAX_PASTE, MAX_REASON, Order, Paste, Set, Switch, What};
use crate::bus::error::Error;
use crate::bus::group_copy::Edition;
use crate::bus::joining::{MAX_LINK, clean};
use crate::bus::local::Number;
use crate::bus::locks::AdminSecret;
use crate::bus::mark::KeyPlace;
use crate::bus::recognition::Secret;
use crate::bus::settings::Settings;
use crate::secret::Redacted;

/// The version of the messages.
pub const VERSION: u64 = 1;

/// The application protocols of the bus CBB uses, from its range for
/// private use. The bus limits what a device takes by them.
pub mod protocol {
    /// State, settings, notices.
    pub const CONTROL: u16 = 0xF000;
    /// A copy, with its text and the list of its images or files.
    pub const COPY: u16 = 0xF001;
    /// What is too long for the others: a long copy, and ranges of images
    /// and files.
    pub const CONTENT: u16 = 0xF002;
    /// Secrets.
    pub const SECRET: u16 = 0xF003;
    /// Remote pastes and quick actions.
    pub const COMMAND: u16 = 0xF004;
}

/// What a phone or a computer takes of each protocol, in packets of 1,024
/// bytes. A protocol that is not here is refused before it arrives.
pub const LIMITS: [(u16, u32); 5] = [
    (protocol::CONTROL, 256),
    (protocol::COPY, 128),
    (protocol::CONTENT, 3072),
    (protocol::SECRET, 1025),
    (protocol::COMMAND, 1025),
];
/// The longest message that goes as [`protocol::COPY`], in bytes.
const MAX_SHORT: usize = 128 << 10;
/// The longest settings of a group that a message carries, in bytes: the rest
/// of so long a message is its own fields.
pub const MAX_SETTINGS: usize = MAX_SHORT - 32;

/// The longest text of a copy, in bytes.
pub const MAX_TEXT: usize = 1 << 20;
/// The longest text beside images, in bytes.
pub const MAX_ALT_TEXT: usize = 256 << 10;
/// The longest range of an image or a file a device asks for, in bytes.
pub const MAX_RANGE: usize = 1 << 20;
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
        crate::random::fill(&mut id).map_err(|e| crate::bus::error::Error::Random(e.to_string()))?;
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
    /// Commands.
    pub carries: Carries,
}

/// What a device carries out for the others, as its own user set it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Carries {
    /// Remote pastes.
    pub paste: bool,
    /// Quick actions, one of them at least.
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
    /// It gives no copies of its own, for so many seconds more; 0 until
    /// somebody ends it.
    pub muted: Option<u64>,
    /// It is a hub of the group.
    pub hub: Option<Hub>,
    /// Where its key is.
    pub key: KeyPlace,
    /// The copy of the group that it keeps; None for a device that
    /// keeps none.
    pub copy: Option<Edition>,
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
    /// Its text; of images what programs that take none paste, often empty.
    pub text: Zeroizing<String>,
    /// Its images or files; None for a text.
    pub media: Option<Arc<Manifest>>,
}

impl Copy {
    /// The protocol a message of `length` bytes with this copy goes on.
    pub fn protocol(&self, length: usize) -> u16 {
        match () {
            () if self.secret => protocol::SECRET,
            () if length > MAX_SHORT => protocol::CONTENT,
            () => protocol::COPY,
        }
    }
}

impl fmt::Debug for Copy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = f.debug_struct("Copy");
        s.field("id", &self.id).field("number", &self.number).field("source", &self.source);
        s.field("age", &self.age).field("secret", &self.secret).field("text", &Redacted(self.text.len()));
        // The names of files say what the copy is.
        s.field("parts", &self.media.as_ref().map_or(0, |m| m.parts.len())).finish()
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

/// `get`: asks for a range of an image or a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Get {
    /// The SHA-256 of the whole.
    pub sha256: [u8; 32],
    /// Where it begins.
    pub offset: u64,
    /// How long it is.
    pub length: u64,
}

/// `range`: what a `get` asked for.
#[derive(Clone, PartialEq, Eq)]
pub struct Range {
    /// The SHA-256 of the whole.
    pub sha256: [u8; 32],
    /// Where it begins.
    pub offset: u64,
    /// The bytes.
    pub bytes: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Range").field("offset", &self.offset).field("bytes", &Redacted(self.bytes.len())).finish()
    }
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

/// `group-copy`: the host has a newer copy of the group, which the
/// device asks for by its hash ([`crate::bus::keeping`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyNotice {
    /// Which one it is.
    pub edition: Edition,
    /// Its SHA-256.
    pub sha256: [u8; 32],
    /// Its size in bytes.
    pub size: u64,
}

/// Why a device refused, in a word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The word.
    pub code: String,
    /// More for the log of the device that asked; empty for none.
    pub reason: String,
}

/// What a message says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// It arrived.
    Ok,
    /// It was refused.
    Refused(Refused),
    /// Who a device is; answered with the receiver's own.
    Hello(Box<Hello>),
    /// A copy or a secret; answered with `ok` or `refused`.
    Copy(Copy),
    /// There is a secret; answered with `ok` or `refused`.
    SecretMark(SecretMark),
    /// Asks for a range of content; answered with `range` or `refused`.
    Get(Get),
    /// A range of content, an answer.
    Range(Range),
    /// The secret of the group for its local networks, from the host;
    /// answered with `ok`.
    LocalSecret(LocalSecret),
    /// The settings of the group, from the host; answered with `ok`.
    Settings(Settings),
    /// There is a newer copy of the group, from the host; answered with
    /// `ok` once the device keeps it.
    GroupCopy(CopyNotice),
    /// Turns something off or on; answered with `ok` or `refused`.
    Set(Set),
    /// Asks for a ticket for a command; answered with one, or `refused`.
    Open,
    /// The ticket, an answer.
    Ticket(Id),
    /// A paste or a quick action with its ticket; answered with `ok` once it
    /// is done, or `refused`.
    Order(Id, Order),
    /// The device leaves the group; answered with `ok`.
    Leave,
    /// Asks the host how the code stands that the sender gave it in the `order`
    /// with this ID; answered with `code` or `refused`.
    CodeState(Id),
    /// How it stands, an answer.
    Code(Stands),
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
const GET: u64 = 8;
const RANGE: u64 = 9;
const SETTINGS: u64 = 10;
const SET: u64 = 11;
const OPEN: u64 = 12;
const TICKET: u64 = 13;
const ORDER: u64 = 14;
const LEAVE: u64 = 15;
const GROUP_COPY: u64 = 16;
const CODE_STATE: u64 = 17;
const CODE: u64 = 18;

/// The commands of an `order`.
const PASTE: u64 = 1;
const ACTION: u64 = 2;
const ADMIT: u64 = 3;
/// How a code stands.
const CODE_OPEN: u64 = 1;
const CODE_ASKS: u64 = 2;
const CODE_IN: u64 = 3;
const CODE_REFUSED: u64 = 4;
const CODE_CLOSED: u64 = 5;
/// The reason of an open code: a new device with other digits was there.
const WRONG_DIGITS: &str = "digits";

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

fn a_hash(v: Option<&Value<'_>>, field: &'static str) -> Result<[u8; 32], Malformed> {
    v.and_then(Value::as_bytes).and_then(|b| b.try_into().ok()).ok_or(Malformed::Field(field))
}

/// The item of a copy that is `p`: an image by its type, a file or a folder
/// by its path.
fn item(p: &Part) -> Value<'_> {
    let mut m: Fields<'_> = Vec::with_capacity(4);
    if !p.kind.is_empty() {
        m.push((0, Value::Text(&p.kind)));
    }
    if !p.path.is_empty() {
        m.push((1, Value::Text(&p.path)));
    }
    if p.dir {
        m.push((4, flag(true)));
    } else {
        m.push((2, Value::Uint(u64::try_from(p.size).unwrap_or(0))));
        m.extend(p.sha256.as_deref().map(|h| (3, Value::Bytes(h))));
    }
    Value::Map(m)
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

fn edition_value(e: &Edition) -> Value<'static> {
    Value::Array(vec![Value::Uint(e.epoch.into()), Value::Uint(e.state.into())])
}

fn read_edition(v: Option<&Value<'_>>, field: &'static str) -> Result<Edition, Malformed> {
    let bad = || Malformed::Field(field);
    let Some([epoch, state]) = v.and_then(Value::as_array) else { return Err(bad()) };
    let short = |v: &Value<'_>| uint(Some(v), field);
    Ok(Edition {
        epoch: short(epoch)?.try_into().map_err(|_| bad())?,
        state: short(state)?.try_into().map_err(|_| bad())?,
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
            Body::Get(_) => GET,
            Body::Range(_) => RANGE,
            Body::LocalSecret(_) => LOCAL_SECRET,
            Body::Settings(_) => SETTINGS,
            Body::GroupCopy(_) => GROUP_COPY,
            Body::Set(_) | Body::Order(_, Order::Set(_)) => SET,
            Body::Open => OPEN,
            Body::Ticket(_) => TICKET,
            Body::Order(..) => ORDER,
            Body::Leave => LEAVE,
            Body::CodeState(_) => CODE_STATE,
            Body::Code(_) => CODE,
        };
        let mut m: Fields<'_> =
            vec![(K_VERSION, Value::Uint(VERSION)), (K_KIND, Value::Uint(kind)), (K_ID, Value::Bytes(&self.id.0))];
        m.extend(self.re.as_ref().map(|r| (K_RE, Value::Bytes(&r.0))));
        let digest;
        let link;
        let settings;
        match &self.body {
            Body::Ok | Body::Unknown | Body::Open | Body::Leave => {}
            Body::Refused(r) => {
                m.push((4, Value::Text(&r.code)));
                m.extend((!r.reason.is_empty()).then_some((5, Value::Text(&r.reason))));
            }
            Body::Hello(h) => {
                link = h.hub.as_ref().map(|h| h.address.link());
                m.extend([(4, Value::Text(&h.version)), (5, Value::Text(&h.form))]);
                m.extend(h.last.as_ref().map(|l| (6, last_value(l))));
                m.extend([(7, Value::Uint(h.number)), (8, Value::Uint(h.settings))]);
                let t = &h.takes;
                let c = &t.carries;
                let takes = [t.copies, t.secrets, c.paste, c.actions];
                m.push((9, Value::Map((0..).zip(takes.map(flag)).collect())));
                m.extend(h.os.as_deref().map(|v| (10, Value::Text(v))));
                m.extend(h.os_version.as_deref().map(|v| (11, Value::Text(v))));
                m.extend(h.mac.as_ref().map(|v| (12, Value::Bytes(v))));
                m.extend(h.muted.map(|s| (13, Value::Uint(s))));
                m.extend(link.as_deref().map(|l| (14, Value::Text(l))));
                m.extend(h.hub.as_ref().map(|h| (15, Value::Bytes(h.entry.as_slice()))));
                m.extend((h.key != KeyPlace::Unknown).then(|| (16, Value::Uint(h.key.number().into()))));
                m.extend(h.copy.as_ref().map(|e| (17, edition_value(e))));
            }
            Body::Copy(c) => {
                digest = sha256(c.text.as_bytes());
                let size = u64::try_from(c.text.len()).unwrap_or(u64::MAX);
                let text = || vec![(0, Value::Text(TEXT)), (2, Value::Uint(size)), (3, Value::Bytes(&digest))];
                let items = match &c.media {
                    Some(media) => media.parts.iter().map(item).collect(),
                    None => vec![Value::Map(text())],
                };
                m.extend([
                    (4, Value::Bytes(&c.id.0)),
                    (5, Value::Uint(c.number)),
                    (6, Value::Bytes(&c.source.0)),
                    (7, Value::Uint(c.age)),
                    (8, Value::Array(items)),
                    (9, Value::Text(&c.text)),
                ]);
            }
            Body::SecretMark(s) => {
                m.extend([(4, Value::Bytes(&s.id.0)), (5, Value::Uint(s.number)), (6, Value::Uint(s.age))]);
            }
            Body::Get(g) => {
                m.extend([(4, Value::Bytes(&g.sha256)), (5, Value::Uint(g.offset)), (6, Value::Uint(g.length))]);
            }
            Body::Range(p) => {
                m.extend([(4, Value::Bytes(&p.sha256)), (5, Value::Uint(p.offset)), (6, Value::Bytes(&p.bytes))]);
            }
            Body::LocalSecret(s) => m.extend([
                (4, Value::Uint(s.number.epoch.into())),
                (5, Value::Uint(s.number.count.into())),
                (6, Value::Bytes(s.secret.as_slice())),
                (7, Value::Bytes(s.return_key.as_slice())),
            ]),
            Body::Settings(s) => {
                settings = s.keep();
                m.push((4, Value::Bytes(&settings)));
            }
            Body::GroupCopy(n) => {
                m.extend([(4, edition_value(&n.edition)), (5, Value::Bytes(&n.sha256)), (6, Value::Uint(n.size))]);
            }
            Body::Set(s) | Body::Order(_, Order::Set(s)) => {
                m.extend([(4, Value::Uint(s.switch.number())), (5, flag(s.on)), (6, Value::Uint(s.for_ms))]);
            }
            Body::Ticket(t) => m.push((4, Value::Bytes(&t.0))),
            Body::Order(t, Order::Action(name)) => {
                m.extend([(4, Value::Bytes(&t.0)), (5, Value::Uint(ACTION)), (6, Value::Text(name))]);
            }
            Body::Order(t, Order::Admit(code, secret)) => {
                m.extend([(4, Value::Bytes(&t.0)), (5, Value::Uint(ADMIT)), (6, Value::Text(&code.0))]);
                m.extend(secret.as_ref().map(|s| (7, Value::Bytes(s.as_bytes()))));
            }
            Body::CodeState(number) => m.push((4, Value::Bytes(&number.0))),
            Body::Code(stands) => m.extend(code_fields(stands)),
            Body::Order(t, Order::Paste(p)) => {
                m.extend([(4, Value::Bytes(&t.0)), (5, Value::Uint(PASTE))]);
                m.push(match &p.what {
                    What::Text(text) => (6, Value::Text(text)),
                    What::Copy(id) => (7, Value::Bytes(&id.0)),
                });
                m.extend([(8, flag(p.secret)), (9, flag(p.typed)), (10, flag(p.enter))]);
            }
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
            REFUSED => Body::Refused(Refused {
                code: text(m.get(4), "refused/code")?,
                reason: optional(m.get(5), |r| r.len() <= MAX_REASON, "refused/reason")?.unwrap_or_default(),
            }),
            HELLO if bytes.len() > MAX_HELLO => return Err(Malformed::Field("hello/length")),
            HELLO => Body::Hello(Box::new(read_hello(&m)?)),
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
            SETTINGS => Body::Settings(read_settings(&m)?),
            GROUP_COPY => Body::GroupCopy(CopyNotice {
                edition: read_edition(m.get(4), "group-copy/edition")?,
                sha256: a_hash(m.get(5), "group-copy/hash")?,
                size: uint(m.get(6), "group-copy/size")?,
            }),
            SET => match Switch::from_number(uint(m.get(4), "set/switch")?) {
                Some(switch) => Body::Set(Set {
                    switch,
                    on: read_flag(&m, 5, "set/on")?,
                    for_ms: m
                        .get(6)
                        .and_then(Value::as_uint)
                        .filter(|ms| *ms <= MAX_FOR_MS)
                        .ok_or(Malformed::Field("set/for"))?,
                }),
                None => Body::Unknown,
            },
            OPEN => Body::Open,
            LEAVE => Body::Leave,
            TICKET => Body::Ticket(an_id(m.get(4), "ticket")?),
            ORDER => match read_order(&m)? {
                Some(order) => Body::Order(an_id(m.get(4), "order/ticket")?, order),
                None => Body::Unknown,
            },
            GET => Body::Get(Get {
                sha256: a_hash(m.get(4), "get/hash")?,
                offset: uint(m.get(5), "get/offset")?,
                length: uint(m.get(6), "get/length")?,
            }),
            RANGE => Body::Range(Range {
                sha256: a_hash(m.get(4), "range/hash")?,
                offset: uint(m.get(5), "range/offset")?,
                bytes: Zeroizing::new(
                    m.get(6).and_then(Value::as_bytes).ok_or(Malformed::Field("range/bytes"))?.to_vec(),
                ),
            }),
            CODE_STATE => Body::CodeState(an_id(m.get(4), "code-state/number")?),
            CODE => read_code(&m)?.map_or(Body::Unknown, Body::Code),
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

fn read_flag(m: &Value<'_>, key: u16, field: &'static str) -> Result<bool, Malformed> {
    match uint(m.get(key), field)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Malformed::Field(field)),
    }
}

/// A command; None for one this device does not know.
fn read_order(m: &Value<'_>) -> Result<Option<Order>, Malformed> {
    Ok(match uint(m.get(5), "order/command")? {
        ACTION => {
            let ok = |n: &str| (1..=MAX_ACTION).contains(&n.len());
            let name = optional(m.get(6), ok, "order/action")?;
            Some(Order::Action(name.ok_or(Malformed::Field("order/action"))?))
        }
        PASTE => {
            let what = match (m.get(6), m.get(7)) {
                (Some(t), None) => {
                    let text = t.as_text().filter(|t| (1..=MAX_PASTE).contains(&t.len()));
                    What::Text(Zeroizing::new(text.ok_or(Malformed::Field("order/text"))?.into()))
                }
                (None, copy) => What::Copy(an_id(copy, "order/copy")?),
                _ => return Err(Malformed::Field("order/what")),
            };
            let on = |key| read_flag(m, key, "order/how");
            Some(Order::Paste(Paste { what, secret: on(8)?, typed: on(9)?, enter: on(10)? }))
        }
        ADMIT => {
            let ok = |c: &str| (1..=MAX_LINK).contains(&c.len());
            let code = m.get(6).and_then(Value::as_text).filter(|c| ok(c));
            let code = Code(Zeroizing::new(code.ok_or(Malformed::Field("order/code"))?.into()));
            let secret = match m.get(7) {
                None => None,
                Some(s) => {
                    Some(s.as_bytes().and_then(AdminSecret::from_bytes).ok_or(Malformed::Field("order/secret"))?)
                }
            };
            Some(Order::Admit(code, secret))
        }
        _ => None,
    })
}

fn code_fields(stands: &Stands) -> Fields<'_> {
    let (number, reason, name, device) = match stands {
        Stands::Open { wrong } => (CODE_OPEN, wrong.then_some(WRONG_DIGITS), None, None),
        Stands::Asks { name } => (CODE_ASKS, None, Some(name), None),
        Stands::In { name, device } => (CODE_IN, None, Some(name), Some(device)),
        Stands::Refused => (CODE_REFUSED, None, None, None),
        Stands::Closed(why) => (CODE_CLOSED, Some(why.word()), None, None),
    };
    let mut m: Fields<'_> = vec![(4, Value::Uint(number))];
    m.extend(reason.map(|r| (5, Value::Text(r))));
    m.extend(name.map(|n| (6, Value::Text(n))));
    m.extend(device.map(|d| (7, Value::Bytes(&d.0))));
    m
}

/// How a code stands; None for what a later version says.
fn read_code(m: &Value<'_>) -> Result<Option<Stands>, Malformed> {
    let reason = m.get(5).and_then(Value::as_text);
    let name = || text(m.get(6), "code/name").map(|n| clean(&n));
    Ok(Some(match uint(m.get(4), "code/state")? {
        CODE_OPEN => Stands::Open { wrong: reason == Some(WRONG_DIGITS) },
        CODE_ASKS => Stands::Asks { name: name()? },
        CODE_IN => {
            let device = m.get(7).and_then(Value::as_bytes).and_then(DeviceId::from_reference);
            Stands::In { name: name()?, device: device.ok_or(Malformed::Field("code/device"))? }
        }
        CODE_REFUSED => Stands::Refused,
        CODE_CLOSED => Stands::Closed(Why::of(reason.unwrap_or_default())),
        _ => return Ok(None),
    }))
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
        takes: Takes { copies: on(0), secrets: on(1), carries: Carries { paste: on(2), actions: on(3) } },
        os: optional(m.get(10), os_ok, "hello/os")?,
        os_version: optional(m.get(11), os_version_ok, "hello/os_version")?,
        mac: m.get(12).map(mac).transpose()?,
        muted: m.get(13).map(|s| uint(Some(s), "hello/muted")).transpose()?,
        hub: match (m.get(14), m.get(15)) {
            (None, None) => None,
            (link, entry) => Some(Hub::read(link, entry).ok_or(Malformed::Field("hello/hub"))?),
        },
        // A place that a later version names is none this one knows.
        key: match m.get(16) {
            None => KeyPlace::Unknown,
            v => u8::try_from(uint(v, "hello/key")?).ok().and_then(KeyPlace::from_number).unwrap_or_default(),
        },
        copy: m.get(17).map(|v| read_edition(Some(v), "hello/copy")).transpose()?,
    })
}

/// Those of an earlier version come of nobody: a host that has them does not
/// start.
fn read_settings(m: &Value<'_>) -> Result<Settings, Malformed> {
    let bytes = m.get(4).and_then(Value::as_bytes).ok_or(Malformed::Field("settings"))?;
    Settings::restore(bytes).map_err(|e| match e {
        Error::Broken(field) => Malformed::Field(field),
        _ => Malformed::Field("settings/version"),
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

/// A copy of a text, or of images or files; None for one with content of a
/// type this device does not know.
fn read_copy(m: &Value<'_>, secret: bool) -> Result<Option<Copy>, Malformed> {
    let items = m.get(8).and_then(Value::as_array).ok_or(Malformed::Field("copy/items"))?;
    let kind = |i: &Value<'_>| i.get(0).and_then(Value::as_text).map(String::from);
    let inside = m.get(9).and_then(Value::as_text);
    let media = match items {
        [text] if kind(text).as_deref() == Some(TEXT) => {
            let inside = inside.ok_or(Malformed::Field("copy/text"))?;
            if text.get(2).and_then(Value::as_uint) != u64::try_from(inside.len()).ok()
                || text.get(3).and_then(Value::as_bytes) != Some(sha256(inside.as_bytes()).as_slice())
            {
                return Err(Malformed::Field("copy/text/hash"));
            }
            None
        }
        // A secret is a text.
        _ if secret => return Ok(None),
        items if items.iter().filter_map(kind).any(|k| !is_type(&k)) => return Ok(None),
        items => Some(Arc::new(read_media(items)?)),
    };
    let inside = inside.unwrap_or_default();
    if inside.len() > if media.is_some() { MAX_ALT_TEXT } else { MAX_TEXT } {
        return Err(Malformed::Field("copy/text/length"));
    }
    let source = m.get(6).and_then(Value::as_bytes).and_then(DeviceId::from_reference);
    Ok(Some(Copy {
        id: an_id(m.get(4), "copy/id")?,
        number: uint(m.get(5), "copy/number")?,
        source: source.ok_or(Malformed::Field("copy/source"))?,
        age: uint(m.get(7), "copy/age")?,
        secret,
        text: Zeroizing::new(inside.into()),
        media,
    }))
}

/// The images or files a copy lists, as this device may save them.
fn read_media(items: &[Value<'_>]) -> Result<Manifest, Malformed> {
    let part = |i: &Value<'_>| {
        let dir = i.get(4).and_then(Value::as_uint) == Some(1);
        let size = i.get(2).map_or(Ok(0), |n| uint(Some(n), "copy/items/size"))?;
        Ok(Part {
            kind: i.get(0).and_then(Value::as_text).unwrap_or_default().into(),
            path: i.get(1).and_then(Value::as_text).unwrap_or_default().into(),
            dir,
            size: i64::try_from(size).map_err(|_| Malformed::Field("copy/items/size"))?,
            sha256: i.get(3).and_then(Value::as_bytes).map(<[u8]>::to_vec),
        })
    };
    let parts = items.iter().map(part).collect::<Result<Vec<Part>, Malformed>>()?;
    let size = parts.iter().try_fold(0i64, |sum, p| sum.checked_add(p.size));
    let media = Manifest { size: size.ok_or(Malformed::Field("copy/items/size"))?, parts };
    if media_ok(&media) { Ok(media) } else { Err(Malformed::Field("copy/items")) }
}

/// Whether a copy may have these images or files: every other device can
/// save them under their names.
pub fn media_ok(m: &Manifest) -> bool {
    m.validate().is_ok() && (!m.files() || files_ok(m.parts.iter().map(|p| (p.path.as_str(), p.dir))))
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
            takes: Takes { copies: true, secrets: false, carries: Carries { paste: false, actions: true } },
            os: Some("linux".into()),
            os_version: Some("Debian 13".into()),
            mac: Some([2, 0, 0, 0, 0, 1]),
            muted: Some(60),
            hub: Hub::read(Some(&Value::Text("cbb://hub?addr=a%3A1")), Some(&Value::Bytes(&[3; 32]))),
            key: KeyPlace::File,
            copy: Some(Edition { epoch: 3, state: 9 }),
        }
    }

    fn copy(text: &str) -> Copy {
        let text = Zeroizing::new(text.into());
        Copy { id: Id([1; 16]), number: 3, source: DeviceId([2; 32]), age: 0, secret: false, text, media: None }
    }

    /// A copy of a folder with a file and an empty one, with a text so long.
    fn files(text: usize) -> Copy {
        let file = |path: &str, size, sha256| Part { path: path.into(), size, sha256, ..Part::default() };
        let parts = vec![
            Part { path: "Fotos".into(), dir: true, ..Part::default() },
            file("Fotos/Bär.jpg", 70_000, Some(vec![4; 32])),
            file("empty", 0, Some(sha256(b"").to_vec())),
        ];
        Copy { media: Some(Arc::new(Manifest { size: 70_000, parts })), ..copy(&"x".repeat(text)) }
    }

    fn secret(text: &str) -> Copy {
        Copy { secret: true, ..copy(text) }
    }

    fn local_secret() -> LocalSecret {
        let (secret, return_key) = (Zeroizing::new([5; 32]), Zeroizing::new([6; 32]));
        LocalSecret { number: Number { epoch: 2, count: 3 }, secret, return_key }
    }

    fn paste(what: What) -> Order {
        Order::Paste(Paste { what, secret: true, typed: false, enter: true })
    }

    fn admit(code: &str) -> Order {
        Order::Admit(Code(Zeroizing::new(code.into())), None)
    }

    fn message(body: Body) -> Message {
        Message { id: Id([9; 16]), re: None, body }
    }

    #[test]
    fn every_message_reads_back() {
        let mut empty = hello();
        empty.last = None;
        (empty.os, empty.os_version, empty.mac, empty.muted, empty.hub) = (None, None, None, None, None);
        for (re, body) in [
            (Some(Id([1; 16])), Body::Ok),
            (Some(Id([1; 16])), Body::Refused(Refused { code: "older".into(), reason: String::new() })),
            (None, Body::Hello(Box::new(hello()))),
            (Some(Id([1; 16])), Body::Hello(Box::new(empty))),
            (None, Body::Copy(copy("Grüße, 世界"))),
            (None, Body::Copy(copy(""))),
            (None, Body::Copy(copy(&"x".repeat(MAX_TEXT)))),
            (None, Body::Copy(secret("hunter2"))),
            (None, Body::Copy(secret(&"x".repeat(MAX_TEXT)))),
            (None, Body::SecretMark(SecretMark { id: Id([1; 16]), number: 4, age: 2 })),
            (Some(Id([1; 16])), Body::Refused(Refused { code: String::new(), reason: "why".into() })),
            (None, Body::Set(Set { switch: Switch::Mute, on: true, for_ms: MAX_FOR_MS })),
            (None, Body::Open),
            (None, Body::Leave),
            (Some(Id([1; 16])), Body::Ticket(Id([2; 16]))),
            (None, Body::Order(Id([2; 16]), Order::Action("lock".into()))),
            (None, Body::Order(Id([2; 16]), paste(What::Text(Zeroizing::new("x".repeat(MAX_PASTE)))))),
            (None, Body::Order(Id([2; 16]), paste(What::Copy(Id([3; 16]))))),
            (None, Body::Order(Id([2; 16]), admit("cbb://joiner?AA"))),
            (None, Body::Order(Id([2; 16]), admit("12345678"))),
            (None, Body::CodeState(Id([2; 16]))),
            (Some(Id([1; 16])), Body::Code(Stands::Open { wrong: false })),
            (Some(Id([1; 16])), Body::Code(Stands::Open { wrong: true })),
            (Some(Id([1; 16])), Body::Code(Stands::Asks { name: "Grüße".into() })),
            (Some(Id([1; 16])), Body::Code(Stands::In { name: "Phone".into(), device: DeviceId([4; 32]) })),
            (Some(Id([1; 16])), Body::Code(Stands::Refused)),
            (Some(Id([1; 16])), Body::Code(Stands::Closed(Why::Late))),
            (Some(Id([1; 16])), Body::Code(Stands::Closed(Why::Unsaved))),
            (Some(Id([1; 16])), Body::Code(Stands::Closed(Why::Ended))),
            (None, Body::LocalSecret(local_secret())),
            (
                None,
                Body::Settings(
                    Settings { number: 1 << 33, ..Settings::default() }.with_key(DeviceId([3; 32]), KeyPlace::File),
                ),
            ),
            (
                None,
                Body::GroupCopy(CopyNotice {
                    edition: Edition { epoch: u16::MAX, state: u32::MAX },
                    sha256: [6; 32],
                    size: 1 << 20,
                }),
            ),
            (None, Body::Copy(files(MAX_ALT_TEXT))),
            (None, Body::Get(Get { sha256: [4; 32], offset: 1 << 40, length: 7 })),
            (Some(Id([1; 16])), Body::Range(Range { sha256: [4; 32], offset: 7, bytes: Zeroizing::new(vec![5; 9]) })),
        ] {
            let m = Message { id: Id([9; 16]), re, body };
            assert_eq!(Message::decode(&m.encode()), Ok(m));
        }
    }

    /// The code of a new device: a state of a later version is no error, and one
    /// without its device is.
    #[test]
    fn how_a_code_stands_reads_as_far_as_it_is_known() {
        let is_in = message(Body::Code(Stands::In { name: "Phone".into(), device: DeviceId([4; 32]) }));
        assert_eq!(Message::decode(&with(&is_in, 4, Value::Uint(9))).unwrap().body, Body::Unknown);
        assert!(Message::decode(&with(&is_in, 7, Value::Bytes(&[4; 31]))).is_err());
        let closed = message(Body::Code(Stands::Closed(Why::Late)));
        let later = Message::decode(&with(&closed, 5, Value::Text("another"))).unwrap();
        assert_eq!(later.body, Body::Code(Stands::Closed(Why::Ended)));
        let order = message(Body::Order(Id([2; 16]), admit("12345678")));
        for bad in ["", &"x".repeat(MAX_LINK + 1)] {
            assert!(Message::decode(&with(&order, 6, Value::Text(bad))).is_err());
        }
        assert!(!alloc::format!("{order:?}").contains("12345678"), "{order:?}");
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
        let m = message(Body::Hello(Box::new(hello())));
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
            #[serde(default)]
            paste: bool,
            #[serde(default)]
            actions: bool,
            hub: Option<String>,
            #[serde(default)]
            key: u8,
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
            assert_eq!(h.takes.carries, Carries { paste: e.paste, actions: e.actions }, "{}", e.what);
            assert_eq!(h.hub.map(|h| h.address.link()), e.hub, "{}", e.what);
            assert_eq!(h.key.number(), e.key, "{}", e.what);
        }
    }

    #[test]
    fn a_key_place_nobody_knows_is_unknown() {
        let m = message(Body::Hello(Box::new(hello())));
        let read = |v| match Message::decode(&with(&m, 16, v)).map(|m| m.body) {
            Ok(Body::Hello(h)) => Ok(h.key),
            Ok(other) => panic!("{other:?}"),
            Err(e) => Err(e),
        };
        assert_eq!(read(Value::Uint(2)), Ok(KeyPlace::Hardware));
        assert_eq!(read(Value::Uint(3)), Ok(KeyPlace::Unknown));
        assert_eq!(read(Value::Uint(258)), Ok(KeyPlace::Unknown), "no number is cut to one that is known");
        assert_eq!(read(Value::Text("hardware")), Err(Malformed::Field("hello/key")));
    }

    /// The settings go as the bytes of the record, and only as those.
    #[test]
    fn settings_go_as_their_record() {
        use crate::bus::settings::SALT;
        let s = Settings { number: 1 << 33, ..Settings::default() }.with_key(DeviceId([3; 32]), KeyPlace::File);
        let m = message(Body::Settings(s.clone()));
        assert_eq!(with(&m, 4, Value::Bytes(&s.keep())), *m.encode());
        let refused = |v| Message::decode(&with(&m, 4, v)).unwrap_err();
        assert_eq!(refused(Value::Uint(1)), Malformed::Field("settings"));
        assert_eq!(refused(Value::Bytes(&[0xA1, 0, 1])), Malformed::Field("settings/version"));
        let mut other = s.keep();
        // The kind in the mark, before the random bytes.
        let at = other.len() - SALT - 3;
        other[at] = 9;
        assert_eq!(refused(Value::Bytes(&other)), Malformed::Field("settings/marks"));
        let bytes = m.encode().len() - s.keep().len();
        assert!(bytes <= MAX_SHORT - MAX_SETTINGS, "the fields around the longest settings: {bytes}");
        let packets = LIMITS.iter().find(|(p, _)| *p == protocol::CONTROL).unwrap().1;
        assert!(MAX_SHORT <= usize::try_from(packets).unwrap() * 1024);
    }

    #[test]
    fn a_copy_of_other_content_is_not_understood_and_not_misread() {
        let m = message(Body::Copy(copy("x")));
        let of = |kind| Value::Map(vec![(0, Value::Text(kind)), (2, Value::Uint(5)), (3, Value::Bytes(&[4; 32]))]);
        let items = |kinds: &[&'static str]| Value::Array(kinds.iter().map(|k| of(*k)).collect());
        let read = |m: &Message, items| Message::decode(&with(m, 8, items)).map(|m| m.body);
        // A kind of a later version, alone or among others, and a secret one.
        assert_eq!(read(&m, items(&["image/x-later"])), Ok(Body::Unknown));
        assert_eq!(read(&m, items(&["image/png", "image/x-later"])), Ok(Body::Unknown));
        assert_eq!(read(&message(Body::Copy(secret("x"))), items(&["image/png"])), Ok(Body::Unknown));
        let Ok(Body::Copy(c)) = read(&m, items(&["image/png"])) else { panic!("an image is understood") };
        assert_eq!(c.media.map(|m| m.size), Some(5));
    }

    #[test]
    fn a_copy_of_files_that_cannot_be_saved_is_refused() {
        let m = message(Body::Copy(copy("x")));
        let file =
            |path, size, sha| Value::Map(vec![(1, Value::Text(path)), (2, Value::Uint(size)), (3, Value::Bytes(sha))]);
        let hash: &[u8] = &[4; 32];
        let long = message(Body::Copy(files(MAX_ALT_TEXT + 1)));
        assert_eq!(Message::decode(&long.encode()), Err(Malformed::Field("copy/text/length")));
        for (items, field) in [
            (vec![file("a", (1 << 62) + 1, hash)], "copy/items"),
            (vec![file("a", 1 << 62, hash), file("b", 1 << 62, hash)], "copy/items/size"),
            (vec![file("../a", 1, hash)], "copy/items"),
            (vec![file("a", 1, hash), file("A", 1, hash)], "copy/items"),
            (vec![file("a", 1, &[4; 31])], "copy/items"),
            (vec![], "copy/items"),
        ] {
            let got = Message::decode(&with(&m, 8, Value::Array(items)));
            assert_eq!(got, Err(Malformed::Field(field)));
        }
    }

    #[test]
    fn a_copy_goes_on_the_protocol_with_room_for_it() {
        let on = |c: Copy| {
            let length = message(Body::Copy(c.clone())).encode().len();
            let on = c.protocol(length);
            let packets = LIMITS.iter().find(|(p, _)| *p == on).unwrap().1;
            assert!(length <= usize::try_from(packets).unwrap() * 1024);
            on
        };
        assert_eq!(on(copy(&"x".repeat(64 << 10))), protocol::COPY);
        assert_eq!(on(files(0)), protocol::COPY);
        assert_eq!(on(copy(&"x".repeat(MAX_TEXT))), protocol::CONTENT);
        assert_eq!(on(files(MAX_ALT_TEXT)), protocol::CONTENT);
        assert_eq!(on(secret("x")), protocol::SECRET);
    }

    #[test]
    fn a_secret_fits_its_protocol_and_is_never_shown() {
        let longest = message(Body::Copy(secret(&"x".repeat(MAX_TEXT))));
        let packets = LIMITS.iter().find(|(p, _)| *p == protocol::SECRET).unwrap().1;
        assert!(longest.encode().len() <= usize::try_from(packets).unwrap() * 1024);
        let longer = message(Body::Copy(secret(&"x".repeat(MAX_TEXT + 1))));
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
    fn a_command_is_whole_and_its_text_never_shown() {
        let text = |t: &str| message(Body::Order(Id([2; 16]), paste(What::Text(Zeroizing::new(t.into())))));
        let m = text("hunter2");
        assert!(!format!("{m:?}").contains("hunter2"), "{m:?}");
        let packets = LIMITS.iter().find(|(p, _)| *p == protocol::COMMAND).unwrap().1;
        assert!(text(&"x".repeat(MAX_PASTE)).encode().len() <= usize::try_from(packets).unwrap() * 1024);
        let rule = |bytes: &[u8]| Message::decode(bytes).map(|m| m.body);
        for (key, value, field) in [
            (6, Value::Text(""), "order/text"),
            (7, Value::Bytes(&[3; 16]), "order/what"),
            (8, Value::Uint(2), "order/how"),
            (4, Value::Uint(1), "order/ticket"),
        ] {
            assert_eq!(rule(&with(&m, key, value)), Err(Malformed::Field(field)));
        }
        assert_eq!(rule(&text(&"x".repeat(MAX_PASTE + 1)).encode()), Err(Malformed::Field("order/text")));
        assert_eq!(rule(&with(&m, 5, Value::Uint(9))), Ok(Body::Unknown), "a command of a later version");
        let action = message(Body::Order(Id([2; 16]), Order::Action("x".repeat(MAX_ACTION + 1))));
        assert_eq!(rule(&action.encode()), Err(Malformed::Field("order/action")));
        let set = message(Body::Set(Set { switch: Switch::Mute, on: true, for_ms: 0 }));
        assert_eq!(rule(&with(&set, 4, Value::Uint(99))), Ok(Body::Unknown), "a switch of a later version");
        assert_eq!(rule(&with(&set, 6, Value::Uint(MAX_FOR_MS + 1))), Err(Malformed::Field("set/for")));
        assert_eq!(rule(&with(&set, 5, Value::Uint(2))), Err(Malformed::Field("set/on")));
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
        assert_eq!(
            Message::decode(&message(Body::Hello(Box::new(wide))).encode()),
            Err(Malformed::Field("hello/length"))
        );
        assert!(Message::decode(&[]).is_err());
        assert!(Message::decode(&[0x01]).is_err());
    }
}
