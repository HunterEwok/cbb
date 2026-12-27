// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! CBB's application protocols between the devices of a group (docs/bus-exchange.md,
//! "Protocols"). All but one are in the form Request and Response of the bus:
//! the body of a request or a notification is one byte that says which one it is,
//! and a map in the strict CBOR profile; the answer is such a map alone, or empty
//! when it says only that the request was done. A field nobody knows is passed
//! over, a request nobody knows is refused. The sender is the device the bus
//! names; a message never states its own, and what must not be done twice the bus
//! gives once.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use cpb_application_protocols::{
    ErrorCode, Form, Notifications, ProtocolDefinition, RequestMode, RequestModes, RequestResponse,
};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::away::Hub;
use crate::bus::card::Card;
use crate::bus::carried::{self, Stands, Why};
use crate::bus::command::{MAX_ACTION, MAX_FOR_MS, MAX_PASTE, Order, Paste, Set, Switch, What};
use crate::bus::error::Error;
use crate::bus::group_copy::{Edition, MAX_COPY};
use crate::bus::group_time::Reading;
use crate::bus::joining::{MAX_LINK, clean};
use crate::bus::limits::{CONTENT, INSIDE, LIST, MESSAGE, SHORT, STATE};
use crate::bus::local::Number;
use crate::bus::locks::AdminSecret;
use crate::bus::mark::KeyPlace;
use crate::bus::recognition::Secret;
use crate::cbor::{self, Rule, Value};
use crate::names::is_hidden;
use crate::refusal;
use crate::release::MAX_SET;
use crate::secret::Redacted;

/// The numbers of the protocols, from the range of the bus for private use.
/// Those from 0xF000 to 0xF004 had another form and are not given again.
pub mod protocol {
    /// What a device says of itself, and its clock.
    pub const STATE: u16 = 0xF010;
    /// A copy for the clipboards of the group.
    pub const COPY: u16 = 0xF011;
    /// The bytes of a content, in transfers of the form that files have over
    /// the bus.
    pub const CONTENT: u16 = 0xF012;
    /// Who gets which content: files, and what is too long for a message.
    pub const OBJECT: u16 = 0xF013;
    /// What one device tells another to do.
    pub const COMMAND: u16 = 0xF014;
    /// What only the host gives.
    pub const HOST: u16 = 0xF015;
    /// Who comes into the group and who leaves it.
    pub const MEMBER: u16 = 0xF016;
}

/// The requests of each protocol, the first byte of their body.
mod which {
    pub const STATE: u8 = 1;
    pub const CLOCK: u8 = 2;
    pub const COPY: u8 = 1;
    pub const GET: u8 = 1;
    pub const OFFER: u8 = 2;
    pub const DONE: u8 = 3;
    pub const TOOK: u8 = 4;
    pub const DO: u8 = 1;
    pub const CODE: u8 = 2;
    pub const LOCAL_SECRET: u8 = 1;
    pub const CODE_STATE: u8 = 2;
    pub const LEAVE: u8 = 3;
}

const fn asks(
    number: u16,
    private_name: &'static str,
    [longest_request, longest_response]: [u32; 2],
    mode: RequestMode,
    notifications: Notifications,
) -> ProtocolDefinition<'static> {
    let modes = RequestModes::All(mode);
    let form = RequestResponse { longest_request, longest_response, modes, notifications };
    ProtocolDefinition { number, private_name, form: Form::RequestResponse(form) }
}

/// What a phone or a computer takes, in packets of the bus: requests and
/// answers. A protocol that is not here gets no answer.
pub const PROTOCOLS: [ProtocolDefinition<'static>; 8] = [
    // What a device is and which protocols it takes, in the words of the bus.
    ProtocolDefinition::device_description(true, Notifications::NotTaken, DESCRIPTION),
    asks(protocol::STATE, "tools.cbb.state", [STATE, STATE], RequestMode::Idempotent, Notifications::NotTaken),
    asks(protocol::COPY, "tools.cbb.copy", [MESSAGE, 1], RequestMode::AtMostOnce, Notifications::NotTaken),
    ProtocolDefinition {
        number: protocol::CONTENT,
        private_name: "tools.cbb.content",
        form: Form::Other { longest_transfer: CONTENT },
    },
    asks(
        protocol::OBJECT,
        "tools.cbb.object",
        [MESSAGE, STATE],
        RequestMode::AtMostOnce,
        Notifications::Every { longest: 1 },
    ),
    asks(protocol::COMMAND, "tools.cbb.command", [MESSAGE, 1], RequestMode::AtMostOnce, Notifications::NotTaken),
    asks(protocol::HOST, "tools.cbb.host", [1, 1], RequestMode::Idempotent, Notifications::NotTaken),
    asks(protocol::MEMBER, "tools.cbb.member", [2, 1], RequestMode::Idempotent, Notifications::NotTaken),
];

/// The protocols here whose requests the bus gives once each: a device
/// remembers them for every other one.
pub const ONCE: usize = 3;
/// The longest description of a device, in packets.
pub const DESCRIPTION: u32 = 2;

pub use code::Code;

/// The answers of a device that did not do what it was asked: the codes of the
/// bus, and those that CBB adds to them.
pub mod code {
    pub use cpb_application_protocols::ErrorCode as Code;

    /// It came too late.
    pub const LATE: Code = Code::new(0x8000);
    /// The device does not have the content.
    pub const ABSENT: Code = Code::new(0x8020);
    /// The content is longer than the device takes.
    pub const TOO_LARGE: Code = Code::new(0x8021);
    /// The device has no room for it.
    pub const NO_ROOM: Code = Code::new(0x8022);
    /// The exchange is off on the device.
    pub const OFF: Code = Code::new(0x8023);
    /// The device has a newer one.
    pub const OLDER: Code = Code::new(0x8030);
    /// The clock of the sender is ahead of the group's.
    pub const AHEAD: Code = Code::new(0x8031);
    /// What an admin brought is not the code of a new device.
    pub const NOT_CODE: Code = Code::new(0x8040);
    /// The host knows of no such code. It says so of a code of another admin too.
    pub const UNKNOWN: Code = Code::new(0x8041);
}

/// The longest text of a copy, in bytes.
pub const MAX_TEXT: usize = 1 << 20;
/// The longest formatting of one, in bytes.
pub const MAX_HTML: usize = 1 << 20;
/// The longest name of a system, in bytes.
pub const MAX_OS: usize = 16;
/// The longest version of a system, in bytes.
pub const MAX_OS_VERSION: usize = 32;
/// The most archives of a release that a device names.
pub const MAX_ARCHIVES: usize = 16;
/// The longest form of a device, in bytes.
const MAX_WORD: usize = 64;

/// A random ID, of a copy or an offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(pub [u8; 16]);

impl Id {
    /// A new one.
    pub fn random() -> Result<Id, Error> {
        let mut id = [0; 16];
        crate::random::fill(&mut id).map_err(|e| Error::Random(e.to_string()))?;
        Ok(Id(id))
    }
}

/// What a device takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Takes {
    /// Copies.
    pub copies: bool,
    /// Hidden texts.
    pub hidden: bool,
    /// Files, which it saves by itself.
    pub files: bool,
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

/// The hardware address of a network card.
pub type Mac = [u8; 6];

/// A content that the receiver asks for: its SHA-256, and its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Object {
    /// The SHA-256 of the whole.
    pub sha256: [u8; 32],
    /// Its length in bytes.
    pub length: u64,
}

/// The signed release that a device has whole, and gives to whoever asks. Nothing
/// here is proven: the signatures in the set are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// The numbers of its keys file and of its channel file, by which one is
    /// newer than another.
    pub keys: u64,
    /// See `keys`.
    pub channel: u64,
    /// Its signed files, as a content of at most [`MAX_SET`] bytes.
    pub set: Object,
    /// The SHA-256 of each of its archives that is there, at most
    /// [`MAX_ARCHIVES`].
    pub archives: Vec<[u8; 32]>,
}

/// `state`: what a device says of itself. The answer to it is the state of the
/// other one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// What it takes.
    pub takes: Takes,
    /// The number of the group settings it holds; 0 for none.
    pub settings: u64,
    /// On the host, those settings, for whoever has older ones.
    pub kept: Option<Object>,
    /// It gives no copies of its own, for so many milliseconds more; 0 until
    /// somebody ends it.
    pub muted: Option<u64>,
    /// It is a hub of the group.
    pub hub: Option<Hub>,
    /// Where its key is.
    pub key: KeyPlace,
    /// What it is: "phone", "laptop" and so on, as `Device.form` of the app
    /// API names it.
    pub form: String,
    /// Its system: "linux", "ios" and so on, as `Device.os` of the app API
    /// names it. The one here has passed [`os_ok`].
    pub os: Option<String>,
    /// The version of its system, as a person names it. The one here has
    /// passed [`os_version_ok`].
    pub os_version: Option<String>,
    /// The hardware address of its network card.
    pub mac: Option<Mac>,
    /// Where its mailbox is.
    pub card: Option<Card>,
    /// Which copy of the group it keeps, on the host the present one; None for a
    /// device that keeps none.
    pub copy: Option<Edition>,
    /// On the host, that copy, for whoever keeps an older one.
    pub group: Option<Object>,
    /// The release it has for the others.
    pub release: Option<Release>,
}

/// Whether a device may name this system: 1 to 16 lowercase letters and
/// digits.
pub fn os_ok(os: &str) -> bool {
    (1..=MAX_OS).contains(&os.len()) && os.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// Whether a device may name this version of a system: 1 to 32 bytes, no
/// hidden character.
pub fn os_version_ok(version: &str) -> bool {
    (1..=MAX_OS_VERSION).contains(&version.len()) && !version.chars().any(is_hidden)
}

fn word_ok(word: &str) -> bool {
    word.len() <= MAX_WORD && !word.chars().any(is_hidden)
}

/// When a thing was made: a message says it so that the receiver knows how old
/// the thing is, without comparing any dates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Made {
    /// The age of the thing when the message was made, in milliseconds.
    pub age: u64,
    /// The own clock of the sender at that moment.
    pub clock: u64,
}

/// A text of a copy or a paste: in the message, or to be asked for.
#[derive(Clone, PartialEq, Eq)]
pub enum Text {
    /// It is here.
    Here(Zeroizing<String>),
    /// The sender gives it: `get`.
    Object(Object),
}

impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Text::Here(t) => f.debug_tuple("Here").field(&Redacted(t.len())).finish(),
            // Its hash says which text it is.
            Text::Object(o) => f.debug_tuple("Object").field(&Redacted(o.length.try_into().unwrap_or(0))).finish(),
        }
    }
}

impl Text {
    /// How long it is, in bytes.
    pub fn length(&self) -> u64 {
        match self {
            Text::Here(t) => u64::try_from(t.len()).unwrap_or(u64::MAX),
            Text::Object(o) => o.length,
        }
    }
}

/// `copy`: what somebody copied, for every clipboard of the group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copy {
    /// The copy.
    pub id: Id,
    /// Its place among the copies of the group: the time of the group when it
    /// was made.
    pub stamp: u64,
    /// When it was made.
    pub made: Made,
    /// Its text; None for a hidden one that the receiver does not take.
    pub text: Option<Text>,
    /// The person hid it: no screen shows it, and it goes soon.
    pub hidden: bool,
    /// The same text with its formatting, as `text/html`.
    pub html: Option<Text>,
}

/// `get`: asks for a content, from a packet of it on. [`Given`] is the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Get {
    /// Which one.
    pub object: Object,
    /// How many packets of it the receiver has.
    pub from: u32,
    /// The transfer that brought it before, which ends.
    pub instead: Option<u32>,
}

/// The answer to [`Get`].
#[derive(Clone, PartialEq, Eq)]
pub enum Given {
    /// It comes in the transfer with this number, on [`protocol::CONTENT`]: packet
    /// n holds the bytes from `(from + n - 1) * 1024`.
    In(u32),
    /// It is short: these are its bytes.
    Here(Zeroizing<Vec<u8>>),
}

/// `took`: how far a content came. It is a notification, and a later one says
/// all that an earlier one said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Took {
    /// The number of the transfer.
    pub transfer: u32,
    /// The receiver is done with every packet up to this one.
    pub up_to: u32,
    /// The packets after it that were lost, each row from its first to its last.
    pub lost: Vec<(u32, u32)>,
}

/// The most such rows that a receiver names at once.
pub const ROWS: usize = 32;

/// What files are offered for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// The person sent them to this device, which saves them.
    Files,
    /// To be pasted there: a command names the offer.
    Paste,
}

impl Purpose {
    // 2 is for the copy of the group.
    const ALL: [(Purpose, u64); 2] = [(Purpose::Files, 1), (Purpose::Paste, 3)];

    fn number(self) -> u64 {
        Purpose::ALL.iter().find(|(p, _)| *p == self).map_or(0, |(_, n)| *n)
    }
}

/// The list of the files of an offer, in the form of [`crate::bus::content`].
#[derive(Clone, PartialEq, Eq)]
pub enum List {
    /// It is here.
    Here(Vec<u8>),
    /// The sender gives it: `get`.
    Object(Object),
}

impl fmt::Debug for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The names of files say what they are.
        match self {
            List::Here(l) => f.debug_tuple("Here").field(&Redacted(l.len())).finish(),
            List::Object(o) => f.debug_tuple("Object").field(&o.length).finish(),
        }
    }
}

/// `offer`: files for one device, which asks for them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The offer.
    pub id: Id,
    /// What they are for.
    pub purpose: Purpose,
    /// Which files.
    pub list: List,
    /// When the person sent them.
    pub made: Made,
}

/// How the files of an offer arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrived {
    /// The device has them all.
    Saved,
    /// What came is not what the list says.
    Damaged,
    /// The device could not get or save them.
    Failed,
    /// Files that came before wait there, and there is no room for more.
    NoRoom,
}

impl Arrived {
    const ALL: [(Arrived, u64); 4] =
        [(Arrived::Saved, 1), (Arrived::Damaged, 2), (Arrived::Failed, 3), (Arrived::NoRoom, 4)];

    fn number(self) -> u64 {
        Arrived::ALL.iter().find(|(a, _)| *a == self).map_or(0, |(_, n)| *n)
    }
}

/// `do`: a command. The answer says that it was carried out, or why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Do {
    /// When the person gave it.
    pub made: Made,
    /// What to do.
    pub order: Order,
}

/// `code`: the code of a new device, which an admin brings to the host
/// ([`crate::bus::carried`]). The answer says that the host took it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bring {
    /// By which the admin asks how it stands.
    pub number: Id,
    /// When the admin gave it away.
    pub made: Made,
    /// The code.
    pub code: carried::Code,
    /// What opens the lock of the admin, where it has one.
    pub secret: Option<AdminSecret>,
}

/// `local_secret`: what the host gives a device to be recognized by on a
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

/// What one device asks of another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// See [`State`].
    State(alloc::boxed::Box<State>),
    /// What the clock of the other device says: [`Reading`].
    Clock,
    /// See [`Copy`].
    Copy(Copy),
    /// See [`Get`]; [`Given`] is the answer.
    Get(Get),
    /// See [`Offer`]. The answer says that the device takes them.
    Offer(Offer),
    /// The files of an offer arrived, or did not.
    Done(Id, Arrived),
    /// See [`Do`].
    Do(Do),
    /// See [`Bring`].
    Code(Bring),
    /// How the code with this number stands; [`Stands`] is the answer.
    CodeState(Id),
    /// See [`LocalSecret`].
    LocalSecret(LocalSecret),
    /// The sender leaves the group.
    Leave,
}

/// Why a request does not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Malformed {
    /// The bytes are not in the strict CBOR profile.
    Cbor(Rule),
    /// A field is missing or no value of it.
    Field(&'static str),
    /// A later version asks for something this one does not know.
    Unknown,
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
            Malformed::Unknown => f.write_str("not known here"),
        }
    }
}

impl Malformed {
    /// The code that the sender gets.
    pub fn code(self) -> ErrorCode {
        if self == Malformed::Unknown { ErrorCode::NOT_SUPPORTED } else { ErrorCode::MALFORMED_REQUEST }
    }
}

type Fields<'a> = Vec<(u16, Value<'a>)>;
type Read<T> = Result<T, Malformed>;

fn flag(on: bool) -> Value<'static> {
    Value::Uint(u64::from(on))
}

fn number(n: u64) -> Value<'static> {
    Value::Uint(n.min(cbor::MAX_INT))
}

fn uint(v: Option<&Value<'_>>, field: &'static str) -> Read<u64> {
    v.and_then(Value::as_uint).ok_or(Malformed::Field(field))
}

fn text(v: Option<&Value<'_>>, ok: fn(&str) -> bool, field: &'static str) -> Read<String> {
    v.and_then(Value::as_text).filter(|t| ok(t)).map(String::from).ok_or(Malformed::Field(field))
}

fn bytes<const N: usize>(v: Option<&Value<'_>>, field: &'static str) -> Read<[u8; N]> {
    v.and_then(Value::as_bytes).and_then(|b| b.try_into().ok()).ok_or(Malformed::Field(field))
}

fn on(v: Option<&Value<'_>>, field: &'static str) -> Read<bool> {
    match v.map(|v| uint(Some(v), field)).transpose()? {
        None | Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(Malformed::Field(field)),
    }
}

impl Object {
    fn write(&self) -> Value<'_> {
        Value::Array([Value::Bytes(&self.sha256), number(self.length)].into())
    }

    fn read(v: &Value<'_>, most: usize, field: &'static str) -> Read<Object> {
        let Some([sha256, length]) = v.as_array() else { return Err(Malformed::Field(field)) };
        let length = uint(Some(length), field)?;
        if length == 0 || length > u64::try_from(most).unwrap_or(u64::MAX) {
            return Err(Malformed::Field(field));
        }
        Ok(Object { sha256: bytes(Some(sha256), field)?, length })
    }
}

/// A text in one of two fields: itself, or what to ask for.
fn read_text(m: &Value<'_>, [here, object]: [u16; 2], most: usize, field: &'static str) -> Read<Option<Text>> {
    match (m.get(here), m.get(object)) {
        (None, None) => Ok(None),
        (Some(v), None) => {
            let t = v.as_text().filter(|t| t.len() <= INSIDE).ok_or(Malformed::Field(field))?;
            Ok(Some(Text::Here(Zeroizing::new(t.into()))))
        }
        (None, Some(v)) => Object::read(v, most, field).map(|o| Some(Text::Object(o))),
        _ => Err(Malformed::Field(field)),
    }
}

fn write_text<'a>(m: &mut Fields<'a>, t: Option<&'a Text>, [here, object]: [u16; 2]) {
    match t {
        None => {}
        Some(Text::Here(t)) => m.push((here, Value::Text(t))),
        Some(Text::Object(o)) => m.push((object, o.write())),
    }
}

fn read_made(m: &Value<'_>, [age, clock]: [u16; 2]) -> Read<Made> {
    Ok(Made { age: uint(m.get(age), "age")?, clock: uint(m.get(clock), "clock")? })
}

fn write_edition(e: Edition) -> Value<'static> {
    Value::Array([Value::Uint(e.epoch.into()), Value::Uint(e.state.into())].into())
}

fn read_edition(v: &Value<'_>, field: &'static str) -> Read<Edition> {
    let Some([epoch, state]) = v.as_array() else { return Err(Malformed::Field(field)) };
    let broken = |_| Malformed::Field(field);
    let epoch = uint(Some(epoch), field)?.try_into().map_err(broken)?;
    Ok(Edition { epoch, state: uint(Some(state), field)?.try_into().map_err(broken)? })
}

impl Release {
    fn write(&self) -> Value<'_> {
        let archives = self.archives.iter().take(MAX_ARCHIVES).map(|a| Value::Bytes(a)).collect();
        Value::Array([number(self.keys), number(self.channel), self.set.write(), Value::Array(archives)].into())
    }

    fn read(v: &Value<'_>) -> Read<Release> {
        const FIELD: &str = "state/release";
        let Some([keys, channel, set, archives]) = v.as_array() else { return Err(Malformed::Field(FIELD)) };
        let archives = archives.as_array().filter(|a| a.len() <= MAX_ARCHIVES).ok_or(Malformed::Field(FIELD))?;
        Ok(Release {
            keys: uint(Some(keys), FIELD)?,
            channel: uint(Some(channel), FIELD)?,
            set: Object::read(set, MAX_SET, FIELD)?,
            archives: archives.iter().map(|a| bytes(Some(a), FIELD)).collect::<Read<_>>()?,
        })
    }
}

impl State {
    /// The map, as a request has it after its first byte and as the answer.
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let t = &self.takes;
        let takes = [t.copies, t.hidden, t.carries.paste, t.carries.actions, t.files];
        let link = self.hub.as_ref().map(|h| h.address.link());
        let card = self.card.as_ref().map(Card::encode);
        let mut m: Fields<'_> =
            Vec::from([(0, Value::Map((0..).zip(takes.map(flag)).collect())), (1, number(self.settings))]);
        m.extend(self.kept.as_ref().map(|o| (2, o.write())));
        m.extend(self.muted.map(|ms| (3, number(ms))));
        if let (Some(link), Some(hub)) = (&link, &self.hub) {
            m.push((4, Value::Array([Value::Text(link), Value::Bytes(hub.entry.as_slice())].into())));
        }
        m.extend((self.key != KeyPlace::Unknown).then(|| (5, Value::Uint(self.key.number().into()))));
        m.push((6, Value::Text(&self.form)));
        m.extend(self.os.as_deref().map(|v| (7, Value::Text(v))));
        m.extend(self.os_version.as_deref().map(|v| (8, Value::Text(v))));
        m.extend(self.mac.as_ref().map(|v| (9, Value::Bytes(v))));
        m.extend(card.as_ref().map(|c| (10, Value::Bytes(c))));
        m.extend(self.copy.map(|e| (11, write_edition(e))));
        m.extend(self.group.as_ref().map(|o| (12, o.write())));
        m.extend(self.release.as_ref().map(|r| (13, r.write())));
        Zeroizing::new(Value::Map(m).encode())
    }

    /// Reads that map.
    pub fn decode(b: &[u8]) -> Read<State> {
        State::read(&map(b)?)
    }

    fn read(m: &Value<'_>) -> Read<State> {
        let takes = m.get(0).filter(|t| t.as_map().is_some()).ok_or(Malformed::Field("state/takes"))?;
        let on = |key| takes.get(key).and_then(Value::as_uint) == Some(1);
        let optional = |key, ok, field| m.get(key).map(|v| text(Some(v), ok, field)).transpose();
        let hub = |v: &Value<'_>| match v.as_array() {
            Some([link, entry]) => Hub::read(Some(link), Some(entry)).ok_or(Malformed::Field("state/hub")),
            _ => Err(Malformed::Field("state/hub")),
        };
        // A place that a later version names is none this one knows.
        let place = |v| Read::Ok(u8::try_from(uint(Some(v), "state/key")?).ok().and_then(KeyPlace::from_number));
        let card = |v: &Value<'_>| v.as_bytes().and_then(Card::read).ok_or(Malformed::Field("state/card"));
        Ok(State {
            takes: Takes {
                copies: on(0),
                hidden: on(1),
                files: on(4),
                carries: Carries { paste: on(2), actions: on(3) },
            },
            settings: uint(m.get(1), "state/settings")?,
            kept: m.get(2).map(|v| Object::read(v, usize::MAX, "state/kept")).transpose()?,
            muted: m.get(3).map(|v| uint(Some(v), "state/muted")).transpose()?.map(|ms| ms.min(MAX_FOR_MS)),
            hub: m.get(4).map(hub).transpose()?,
            key: m.get(5).map(place).transpose()?.flatten().unwrap_or_default(),
            form: text(m.get(6), word_ok, "state/form")?,
            os: optional(7, os_ok, "state/os")?,
            os_version: optional(8, os_version_ok, "state/os_version")?,
            mac: m.get(9).map(|v| bytes(Some(v), "state/mac")).transpose()?,
            card: m.get(10).map(card).transpose()?,
            copy: m.get(11).map(|v| read_edition(v, "state/copy")).transpose()?,
            group: m.get(12).map(|v| Object::read(v, MAX_COPY, "state/group")).transpose()?,
            release: m.get(13).map(Release::read).transpose()?,
        })
    }
}

impl Reading {
    /// The answer to `clock`.
    pub fn encode(&self) -> Vec<u8> {
        let mut m = Vec::from([(0, number(self.clock)), (1, number(self.group)), (2, number(self.error))]);
        m.extend((!self.sure).then(|| (3, flag(true))));
        Value::Map(m).encode()
    }

    /// Reads that answer.
    pub fn decode(b: &[u8]) -> Read<Reading> {
        let m = map(b)?;
        Ok(Reading {
            clock: uint(m.get(0), "clock/clock")?,
            group: uint(m.get(1), "clock/group")?,
            error: uint(m.get(2), "clock/error")?,
            sure: !on(m.get(3), "clock/unsure")?,
        })
    }
}

impl Given {
    /// The body of the answer.
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let field = match self {
            Given::In(transfer) => (0, Value::Uint((*transfer).into())),
            Given::Here(bytes) => (1, Value::Bytes(bytes)),
        };
        Zeroizing::new(Value::Map([field].into()).encode())
    }

    /// Reads that body.
    pub fn decode(b: &[u8]) -> Read<Given> {
        let m = map(b)?;
        match m.get(1) {
            Some(v) => {
                let bytes = v.as_bytes().filter(|b| (1..=SHORT).contains(&b.len()));
                Ok(Given::Here(Zeroizing::new(bytes.ok_or(Malformed::Field("get/bytes"))?.to_vec())))
            }
            None => packet(m.get(0), "get/transfer").map(Given::In),
        }
    }
}

/// How a code stands, by its number in the answer.
const OPEN: u64 = 1;
const ASKS: u64 = 2;
const IN: u64 = 3;
const REFUSED: u64 = 4;
const CLOSED: u64 = 5;

impl Stands {
    /// The answer to the question how a code stands.
    pub fn encode(&self) -> Vec<u8> {
        let (state, wrong, name, device, why) = match self {
            Stands::Open { wrong } => (OPEN, *wrong, None, None, None),
            Stands::Asks { name } => (ASKS, false, Some(name), None, None),
            Stands::In { name, device } => (IN, false, Some(name), Some(device), None),
            Stands::Refused => (REFUSED, false, None, None, None),
            Stands::Closed(why) => (CLOSED, false, None, None, Some(why.number())),
        };
        let mut m = Vec::from([(0, Value::Uint(state))]);
        m.extend(wrong.then(|| (1, flag(true))));
        m.extend(name.map(|n| (2, Value::Text(n))));
        m.extend(device.map(|d| (3, Value::Bytes(&d.0))));
        m.extend(why.map(|w| (4, Value::Uint(w))));
        Value::Map(m).encode()
    }

    /// Reads that answer.
    pub fn decode(b: &[u8]) -> Read<Stands> {
        let m = map(b)?;
        let name = || text(m.get(2), |_| true, "code/name").map(|n| clean(&n));
        Ok(match uint(m.get(0), "code/state")? {
            OPEN => Stands::Open { wrong: on(m.get(1), "code/wrong")? },
            ASKS => Stands::Asks { name: name()? },
            IN => {
                let device = m.get(3).and_then(Value::as_bytes).and_then(DeviceId::from_reference);
                Stands::In { name: name()?, device: device.ok_or(Malformed::Field("code/device"))? }
            }
            REFUSED => Stands::Refused,
            CLOSED => Stands::Closed(Why::of(uint(m.get(4), "code/why")?)),
            _ => return Err(Malformed::Unknown),
        })
    }
}

fn packet(v: Option<&Value<'_>>, field: &'static str) -> Read<u32> {
    uint(v, field)?.try_into().map_err(|_| Malformed::Field(field))
}

impl Took {
    /// The body of the notification.
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let row = |(first, last): &(u32, u32)| {
            Value::Array([Value::Uint((*first).into()), Value::Uint((*last).into())].into())
        };
        let mut m = Vec::from([(0, Value::Uint(self.transfer.into())), (1, Value::Uint(self.up_to.into()))]);
        m.extend((!self.lost.is_empty()).then(|| (2, Value::Array(self.lost.iter().map(row).collect()))));
        framed(which::TOOK, &Value::Map(m).encode())
    }

    /// Reads that body.
    pub fn decode(body: &[u8]) -> Read<Took> {
        let Some((&which::TOOK, rest)) = body.split_first() else { return Err(Malformed::Unknown) };
        let m = map(rest)?;
        let row = |v: &Value<'_>| {
            let Some([first, last]) = v.as_array() else { return Err(Malformed::Field("took/lost")) };
            let row = (packet(Some(first), "took/lost")?, packet(Some(last), "took/lost")?);
            if (1..=row.1).contains(&row.0) { Ok(row) } else { Err(Malformed::Field("took/lost")) }
        };
        let rows = match m.get(2) {
            Some(v) => v.as_array().filter(|r| r.len() <= ROWS).ok_or(Malformed::Field("took/lost"))?,
            None => &[],
        };
        Ok(Took {
            transfer: packet(m.get(0), "took/transfer")?,
            up_to: packet(m.get(1), "took/up_to")?,
            lost: rows.iter().map(row).collect::<Read<_>>()?,
        })
    }
}

fn map(b: &[u8]) -> Read<Value<'_>> {
    let m = cbor::decode(b)?;
    if m.as_map().is_none() { Err(Malformed::Field("map")) } else { Ok(m) }
}

impl Request {
    /// Its protocol.
    pub fn protocol(&self) -> u16 {
        match self {
            Request::State(_) | Request::Clock => protocol::STATE,
            Request::Copy(_) => protocol::COPY,
            Request::Get(_) | Request::Offer(_) | Request::Done(..) => protocol::OBJECT,
            Request::Do(_) | Request::Code(_) => protocol::COMMAND,
            Request::LocalSecret(_) => protocol::HOST,
            Request::CodeState(_) | Request::Leave => protocol::MEMBER,
        }
    }

    /// The longest answer that it may get, in packets.
    pub fn answer(&self) -> u32 {
        match self {
            Request::State(_) | Request::Get(_) => STATE,
            _ => 1,
        }
    }

    /// Its body. It holds the text of a copy, so it erases itself.
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let mut m: Fields<'_> = Vec::new();
        let first = match self {
            Request::State(s) => return framed(which::STATE, &s.encode()),
            Request::Clock => which::CLOCK,
            Request::Copy(c) => {
                m.extend([(0, Value::Bytes(&c.id.0)), (1, number(c.stamp)), (2, number(c.made.age))]);
                write_text(&mut m, c.text.as_ref(), [3, 4]);
                m.push((5, number(c.made.clock)));
                m.extend(c.hidden.then(|| (6, flag(true))));
                write_text(&mut m, c.html.as_ref(), [7, 8]);
                which::COPY
            }
            Request::Get(g) => {
                m.extend([(0, g.object.write()), (1, Value::Uint(g.from.into()))]);
                m.extend(g.instead.map(|n| (2, Value::Uint(n.into()))));
                which::GET
            }
            Request::Offer(o) => {
                m.extend([(0, Value::Bytes(&o.id.0)), (1, number(o.purpose.number()))]);
                m.push(match &o.list {
                    List::Here(l) => (2, Value::Bytes(l)),
                    List::Object(o) => (3, o.write()),
                });
                m.extend([(4, number(o.made.age)), (5, number(o.made.clock))]);
                which::OFFER
            }
            Request::Done(id, how) => {
                m.extend([(0, Value::Bytes(&id.0)), (1, number(how.number()))]);
                which::DONE
            }
            Request::Do(d) => {
                m.extend([(0, number(d.made.age)), (1, number(d.made.clock))]);
                write_order(&mut m, &d.order);
                which::DO
            }
            Request::Code(b) => {
                m.extend([(0, number(b.made.age)), (1, number(b.made.clock)), (2, Value::Bytes(&b.number.0))]);
                m.push((3, Value::Text(&b.code.0)));
                m.extend(b.secret.as_ref().map(|s| (4, Value::Bytes(s.as_bytes()))));
                which::CODE
            }
            Request::CodeState(id) => {
                m.push((0, Value::Bytes(&id.0)));
                which::CODE_STATE
            }
            Request::LocalSecret(s) => {
                m.extend([
                    (0, Value::Uint(s.number.epoch.into())),
                    (1, Value::Uint(s.number.count.into())),
                    (2, Value::Bytes(s.secret.as_slice())),
                    (3, Value::Bytes(s.return_key.as_slice())),
                ]);
                which::LOCAL_SECRET
            }
            Request::Leave => which::LEAVE,
        };
        framed(first, &Zeroizing::new(Value::Map(m).encode()))
    }

    /// Reads the body of a request on `protocol`.
    pub fn decode(on_protocol: u16, body: &[u8]) -> Read<Request> {
        let (first, rest) = body.split_first().ok_or(Malformed::Field("request"))?;
        let m = map(rest)?;
        Ok(match (on_protocol, *first) {
            (protocol::STATE, which::STATE) => Request::State(State::read(&m)?.into()),
            (protocol::STATE, which::CLOCK) => Request::Clock,
            (protocol::COPY, which::COPY) => Request::Copy(read_copy(&m)?),
            (protocol::OBJECT, which::GET) => Request::Get(Get {
                object: Object::read(m.get(0).ok_or(Malformed::Field("get/object"))?, usize::MAX, "get/object")?,
                from: packet(m.get(1), "get/from")?,
                instead: m.get(2).map(|v| packet(Some(v), "get/instead")).transpose()?,
            }),
            (protocol::OBJECT, which::OFFER) => Request::Offer(read_offer(&m)?),
            (protocol::OBJECT, which::DONE) => {
                let how = uint(m.get(1), "done/how")?;
                let how = Arrived::ALL.iter().find(|(_, n)| *n == how).ok_or(Malformed::Field("done/how"))?;
                Request::Done(Id(bytes(m.get(0), "done/id")?), how.0)
            }
            (protocol::COMMAND, which::DO) => Request::Do(Do { made: read_made(&m, [0, 1])?, order: read_order(&m)? }),
            (protocol::COMMAND, which::CODE) => Request::Code(read_code(&m)?),
            (protocol::MEMBER, which::CODE_STATE) => Request::CodeState(Id(bytes(m.get(0), "code/number")?)),
            (protocol::HOST, which::LOCAL_SECRET) => {
                let part = |key, field| uint(m.get(key), field);
                Request::LocalSecret(LocalSecret {
                    number: Number {
                        epoch: part(0, "local/epoch")?.try_into().map_err(|_| Malformed::Field("local/epoch"))?,
                        count: part(1, "local/count")?.try_into().map_err(|_| Malformed::Field("local/count"))?,
                    },
                    secret: Zeroizing::new(bytes(m.get(2), "local/secret")?),
                    return_key: Zeroizing::new(bytes(m.get(3), "local/return_key")?),
                })
            }
            (protocol::MEMBER, which::LEAVE) => Request::Leave,
            _ => return Err(Malformed::Unknown),
        })
    }
}

fn framed(first: u8, map: &[u8]) -> Zeroizing<Vec<u8>> {
    let mut b = Zeroizing::new(Vec::with_capacity(map.len().saturating_add(1)));
    b.push(first);
    b.extend_from_slice(map);
    b
}

fn read_copy(m: &Value<'_>) -> Read<Copy> {
    let c = Copy {
        id: Id(bytes(m.get(0), "copy/id")?),
        stamp: uint(m.get(1), "copy/stamp")?,
        made: read_made(m, [2, 5])?,
        text: read_text(m, [3, 4], MAX_TEXT, "copy/text")?,
        hidden: on(m.get(6), "copy/hidden")?,
        html: read_text(m, [7, 8], MAX_HTML, "copy/html")?,
    };
    // A copy without its text says that there is a hidden one, and a hidden one
    // has no formatting.
    let whole = if c.hidden { c.html.is_none() } else { c.text.is_some() };
    if whole { Ok(c) } else { Err(Malformed::Field("copy/text")) }
}

fn read_offer(m: &Value<'_>) -> Read<Offer> {
    let purpose = uint(m.get(1), "offer/purpose")?;
    let purpose = Purpose::ALL.iter().find(|(_, n)| *n == purpose).ok_or(Malformed::Unknown)?.0;
    let list = match (m.get(2), m.get(3)) {
        (Some(v), None) => {
            let list = v.as_bytes().filter(|l| (1..=INSIDE).contains(&l.len()));
            List::Here(list.ok_or(Malformed::Field("offer/list"))?.to_vec())
        }
        (None, Some(v)) => List::Object(Object::read(v, LIST, "offer/list")?),
        _ => return Err(Malformed::Field("offer/list")),
    };
    Ok(Offer { id: Id(bytes(m.get(0), "offer/id")?), purpose, list, made: read_made(m, [4, 5])? })
}

fn read_code(m: &Value<'_>) -> Read<Bring> {
    let code = m.get(3).and_then(Value::as_text).filter(|c| (1..=MAX_LINK).contains(&c.len()));
    let secret = |v: &Value<'_>| v.as_bytes().and_then(AdminSecret::from_bytes).ok_or(Malformed::Field("code/secret"));
    Ok(Bring {
        number: Id(bytes(m.get(2), "code/number")?),
        made: read_made(m, [0, 1])?,
        code: carried::Code(Zeroizing::new(code.ok_or(Malformed::Field("code/code"))?.into())),
        secret: m.get(4).map(secret).transpose()?,
    })
}

const PASTE: u64 = 1;
const ACTION: u64 = 2;
const SWITCH: u64 = 3;

fn write_order<'a>(m: &mut Fields<'a>, order: &'a Order) {
    match order {
        Order::Paste(p) => {
            m.push((3, Value::Uint(PASTE)));
            match &p.what {
                What::Text(Text::Here(t)) => m.push((4, Value::Text(t))),
                What::Text(Text::Object(o)) => m.push((5, o.write())),
                What::Offer(id) => m.push((6, Value::Bytes(&id.0))),
            }
            let how = [(7, p.hidden), (8, p.typed), (9, p.enter)];
            m.extend(how.into_iter().filter(|(_, on)| *on).map(|(key, _)| (key, flag(true))));
        }
        Order::Action(name) => m.extend([(3, Value::Uint(ACTION)), (4, Value::Text(name))]),
        Order::Set(s) => {
            m.extend([(3, Value::Uint(SWITCH)), (4, number(s.switch.number())), (5, flag(s.on))]);
            m.push((6, number(s.for_ms)));
        }
    }
}

fn read_order(m: &Value<'_>) -> Read<Order> {
    Ok(match uint(m.get(3), "do/what")? {
        PASTE => {
            let what = match (read_text(m, [4, 5], MAX_PASTE, "do/text")?, m.get(6)) {
                (Some(t), None) => What::Text(t),
                (None, offer @ Some(_)) => What::Offer(Id(bytes(offer, "do/offer")?)),
                _ => return Err(Malformed::Field("do/paste")),
            };
            let how = |key| on(m.get(key), "do/how");
            Order::Paste(Paste { what, hidden: how(7)?, typed: how(8)?, enter: how(9)? })
        }
        ACTION => Order::Action(text(m.get(4), |n| (1..=MAX_ACTION).contains(&n.len()), "do/action")?),
        SWITCH => {
            let for_ms = uint(m.get(6), "do/for")?;
            if for_ms > MAX_FOR_MS {
                return Err(Malformed::Field("do/for"));
            }
            let switch = Switch::from_number(uint(m.get(4), "do/switch")?).ok_or(Malformed::Unknown)?;
            Order::Set(Set { switch, on: on(m.get(5), "do/on")?, for_ms })
        }
        _ => return Err(Malformed::Unknown),
    })
}

/// The codes of the words with which a device refuses a command
/// ([`crate::refusal`]).
const WORDS: [(&str, ErrorCode); 22] = [
    (refusal::LATE, code::LATE),
    (refusal::PASTE_OFF, ErrorCode::new(0x8001)),
    (refusal::ENTER_OFF, ErrorCode::new(0x8002)),
    (refusal::CONSOLE_OFF, ErrorCode::new(0x8003)),
    (refusal::APP_CLOSED, ErrorCode::new(0x8004)),
    (refusal::NO_TARGET, ErrorCode::new(0x8005)),
    (refusal::LOCKED, ErrorCode::new(0x8006)),
    (refusal::TOO_MANY, ErrorCode::new(0x8008)),
    (refusal::COPY_MISSING, ErrorCode::new(0x8009)),
    (refusal::ACTION_OFF, ErrorCode::new(0x800A)),
    (refusal::ACTION_MISSING, ErrorCode::new(0x800B)),
    (refusal::ACTION_NOT_FOR_YOU, ErrorCode::new(0x800C)),
    (refusal::ACTION_KEY_IN_FILE, ErrorCode::new(0x800D)),
    (refusal::HUB_OFF, ErrorCode::new(0x800E)),
    (refusal::NOT_A_HUB, ErrorCode::new(0x800F)),
    (refusal::NO_USER, ErrorCode::new(0x8010)),
    (refusal::NO_FILES, ErrorCode::new(0x8011)),
    (refusal::TOO_LARGE, code::TOO_LARGE),
    (refusal::NO_ROOM, code::NO_ROOM),
    (refusal::SYNC_OFF, code::OFF),
    (refusal::BUSY, ErrorCode::BUSY),
    (refusal::NO_COMMAND, ErrorCode::NOT_SUPPORTED),
];

/// The code of a word; the one of anything that went wrong for another.
pub fn code_of(word: &str) -> ErrorCode {
    WORDS.iter().find(|(w, _)| *w == word).map_or(ErrorCode::EXECUTION_FAILED, |(_, c)| *c)
}

/// The word of a code; empty for one that has none.
pub fn word_of(code: ErrorCode) -> &'static str {
    WORDS.iter().find(|(_, c)| *c == code).map_or("", |(w, _)| w)
}

#[cfg(test)]
mod tests;
