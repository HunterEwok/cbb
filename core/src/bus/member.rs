// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One device of a group: the bus below ([`crate::bus::node`]), CBB's messages
//! and the current copy above it.
//!
//! A device exchanges once it has the certificate of the host in this
//! session. With each device it has a path to it first meets: both say what
//! their clipboards hold, and the copy that wins goes to the other one.
//! After that a copy goes to everybody at the moment of copying. The bus
//! confirms nothing, so what has no answer is sent again, the messages of the
//! bus itself among it.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cpb::device::names::{RecordKind, Role, StopReason};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::away::{Away, Hub};
use crate::bus::carried::{Brought, Carried, Carrying, Code, NOT_ALLOWED, NOT_CODE, UNKNOWN};
use crate::bus::clip::{Clip, Content, Held, Taken, Times};
use crate::bus::command::{Commands, End, Order, Outcome, Set, Switch};
use crate::bus::content::{Contents, Fetch, Given, Item, Sink, Step};
use crate::bus::error::Error;
use crate::bus::group::{Came, Change, Meet};
use crate::bus::group_copy::Edition;
use crate::bus::joining::{self, CODE_S, Link};
use crate::bus::keeping::Keeping;
use crate::bus::known::Known;
use crate::bus::local::{DAY_MS, Local, Number, Present, Time};
use crate::bus::locks::{AdminSecret, Locks};
use crate::bus::mark::{DeviceKind, KeyPlace, Says};
use crate::bus::memory::Memory;
use crate::bus::message::{
    self, Body, Carries, Copy, Get, Hello, Id, LIMITS, Last, LocalSecret, MAX_ALT_TEXT, MAX_RANGE, MAX_SETTINGS,
    MAX_TEXT, Mac, Message, Range, Refused, SecretMark, Takes, protocol,
};
use crate::bus::node::Signer;
use crate::bus::node::joining::Shown;
use crate::bus::node::{Happened, Node, Parts, Peer, Standing};
use crate::bus::records::{RecordError, RecordName, Stored};
use crate::bus::settings::Settings;
use crate::bus::switch::{self, Off, Switches};
use crate::mailbox::address::Address;
use crate::media::Manifest;
use crate::refusal::BUSY as TARGET_BUSY;

/// What has no answer for this long is sent again, and again after twice
/// the time, up to [`MAX_AGAIN_MS`].
const AGAIN_MS: u64 = 5_000;
pub(super) const MAX_AGAIN_MS: u64 = 60_000;
/// A long copy may take this much longer for its way, a second for so many
/// bytes.
const BYTES_A_SECOND: usize = 64 << 10;
/// The answer to one that asks for more content than there is room for.
const BUSY: &str = "busy";
/// The message IDs of a device remembered, with the answers they got.
const MAX_ANSWERS: usize = 1024;
/// Who got the local secret, and what the others are called, is written after
/// this long, in one go.
pub(super) const NOTE_MS: u64 = 10_000;
/// The meetings of a device that wait for its word.
const MAX_ASKED: usize = 4;

/// What a device says of itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct About {
    /// The version of the app.
    pub version: String,
    /// What the device is: "phone", "laptop" and so on.
    pub form: String,
    /// Its system, and the version of it; empty where it names none.
    pub os: String,
    pub os_version: String,
    /// The hardware address of its network card. A computer on Linux names
    /// it, nothing else does.
    pub mac: Option<Mac>,
    /// Where it keeps its key.
    pub key: KeyPlace,
}

impl About {
    /// What the host notes of it.
    pub fn says(&self) -> Says {
        Says { key: self.key, kind: DeviceKind::of(&self.form) }
    }
}

/// Another device, as this one knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Met {
    /// What the bus says of it.
    pub peer: Peer,
    /// Whether messages go to it now.
    pub near: bool,
    /// What it says of itself; None until the first meeting.
    pub about: Option<About>,
    /// Whether its exchange is off, as it said at the last meeting.
    pub off: bool,
    /// It is muted, as it said then, and until when.
    pub muted: Option<Off>,
    /// What it carries out for the others, as it said then.
    pub carries: Carries,
    /// It said that it leaves the group: its keys are erased, and only the
    /// host can take it out of the group.
    pub left: bool,
    /// Whether it has the present copy of the group ([`Member::has_copy`]).
    pub copy: Option<bool>,
}

/// Why this device exchanges nothing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    /// The host did not answer in this session: it is off, or there is no
    /// path to it.
    Host,
    /// The host suspended this device.
    Suspended,
    /// The owner key changed more often than the host keeps while this device
    /// slept: it does not come along, and joins again as a new device.
    Behind,
    /// The device takes no further step in its group.
    Stopped(StopReason),
}

/// What happened, for the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// This device exchanges with the group, or stopped to: see
    /// [`Member::waiting`].
    Standing,
    /// A device came or went, or its name or what it says of itself came.
    Devices,
    /// A copy of another device is on the clipboard; of a secret this device
    /// does not get, only that there is one.
    Arrived(Id),
    /// The copy ended: its lifetime is over, or the group has a younger one
    /// that this device does not get.
    Ended(Id),
    /// The exchange turned on or off on this device, or it was muted or no
    /// longer: see [`Member::off`] and [`Member::muted`].
    Switch,
    /// Another device tells this one to do something. The app carries it out
    /// and says how it ended: [`Member::ordered`].
    Order {
        /// Who.
        from: DeviceId,
        /// The message that waits for the answer.
        id: Id,
        /// What.
        order: Order,
    },
    /// What concerns the way over the internet is other now: see
    /// [`Member::away`].
    Away,
    /// This hub has a new entry, which its server has to take: see
    /// [`Away::entry`].
    Entry,
    /// The settings of the group are others now: see [`Member::settings`].
    Settings,
    /// The group is over for this device for good: it was removed, or the
    /// group is closed. The record that says so was read back, so everything
    /// the device keeps of the group can go (api.md 3.4 of the bus). The host
    /// of a closed group stays in it and never says this.
    Over(StopReason),
    /// A new device joins, this one or another.
    Joining(joining::Step),
    /// How far the code is that the person gives to the host here
    /// ([`Member::carry`]).
    Carried(Carried),
    /// Something did not work and nobody asked for it, so nobody has its
    /// error yet.
    Problem(Error),
}

#[derive(Clone, Debug)]
pub(super) enum Answer {
    Ok,
    Refused(String),
    /// How what it asked for ended.
    Of(Outcome),
    /// A `hello`: another one always has a new ID.
    None,
    /// Not remembered: the same message again gets a new answer.
    Again,
}

struct Pending {
    copy: Id,
    message: Id,
    number: u64,
    /// It won a meeting with this device, so it goes though it is unsent.
    won: bool,
    /// The message on its way in the node.
    token: Option<u64>,
    next: u64,
    wait: u64,
}

struct Asked {
    message: Id,
    mine: Option<Last>,
}

/// The local secret or the settings on their way to a device, on the host.
struct Giving<N> {
    message: Id,
    number: N,
    next: u64,
    wait: u64,
}

#[derive(Default)]
struct Other {
    /// The bus has keys with its session, so it takes messages of this
    /// device.
    session: bool,
    /// The number of that session, or of a later one whose keys are not
    /// made yet.
    boots: u32,
    /// There is a path to it now.
    near: bool,
    /// The device itself is at the end of that path.
    proven: bool,
    /// What it takes; None until it said so in a meeting.
    takes: Option<Takes>,
    /// It is muted, by the clock of this device.
    muted: Option<Off>,
    /// What it says of itself.
    about: Option<About>,
    asked: Vec<Asked>,
    ask_next: Option<u64>,
    ask_wait: u64,
    copy: Option<Pending>,
    /// The secret of this device that it has.
    has: Option<Id>,
    giving: Option<Giving<Number>>,
    /// The number of the group's settings it has, as it said.
    settings: Option<u64>,
    setting: Option<Giving<u64>>,
    /// The copy of the group that it keeps, as it said; None until it
    /// did, and for a device that keeps none.
    copy_kept: Option<Edition>,
    copying: Option<Giving<Edition>>,
    answers: VecDeque<(Id, Answer)>,
    /// It left the group in this session.
    left: bool,
    /// The place of the last `hello` of it that counted.
    said: u32,
    /// On the host, the log says that its word is not what the settings have.
    differs: bool,
}

/// A device that has no images and files to give.
struct Nothing;

impl Contents for Nothing {
    fn read(&mut self, _: &[u8; 32], _: u64, _: usize) -> Result<Option<Zeroizing<Vec<u8>>>, RecordError> {
        Ok(None)
    }
}

/// One device of a group.
pub struct Member<'m> {
    pub(super) node: Node<'m>,
    clip: Clip,
    about: About,
    others: BTreeMap<DeviceId, Other>,
    events: VecDeque<Event>,
    waiting: Option<Waiting>,
    switches: Switches,
    /// What this device takes while its exchange is on.
    takes: Takes,
    commands: Commands,
    /// On an admin, the code of a new device on its way to the host.
    carrying: Option<Carrying>,
    /// On the host, the codes that admins brought.
    pub(super) brought: Brought,
    pub(super) locks: Locks,
    contents: Box<dyn Contents>,
    /// The ranges of content on their way to the others.
    given: Given,
    fetches: Vec<Fetch>,
    local: Local,
    settings: Settings,
    pub(super) keeping: Keeping,
    pub(super) known: Known,
    /// The longest settings that go to the others, in bytes.
    settings_room: usize,
    /// The records of the host that this device has or may have, the one that
    /// goes first at the end.
    hosting: Vec<RecordName>,
    /// On the host, the devices of the group it saw last.
    listed: BTreeSet<DeviceId>,
    /// The last change of the group whose records were not all written.
    pub(super) signed: Option<Change>,
    /// On the host, the settings of the change that the group owner signs, until
    /// the group has it.
    next: Option<Settings>,
    away: Away,
    /// The time of day, and when it was said.
    wall: Option<(u64, u64)>,
    /// When a failed write of the local secret is tried again, and when who
    /// got it is written.
    local_again: Option<u64>,
    /// Why the group is over, until its record is read back, and when to
    /// look.
    ending: Option<(u64, StopReason)>,
    note_at: Option<u64>,
    /// This device leaves the group: it takes and gives nothing more.
    leaving: bool,
}

impl<'m> Member<'m> {
    /// Starts the device from its records. It exchanges nothing before the
    /// host answers.
    pub fn start(
        time: Time,
        memory: &'m mut Memory,
        mut parts: Parts,
        about: About,
        times: Times,
    ) -> Result<Member<'m>, Error> {
        let records = parts.records.load();
        let records = records.map_err(|error| Error::Record { name: RecordName::Copies, error })?;
        let now = time.now;
        let of = |name| records.iter().find(|(n, _)| *n == name).map(|(_, kept)| kept.as_slice());
        // Records of an earlier CBB say so here, before the bus reads its own.
        let settings = of(RecordName::Settings).map_or(Ok(Settings::default()), Settings::restore)?;
        let local = Local::restore(of(RecordName::Local), of(RecordName::Devices))?;
        parts.transport.recognizes(&local.shared());
        let node = Node::start(now, memory, parts, &records, &LIMITS)?;
        let mut member = Member::around(node, local, about, times)?;
        if let Some(kept) = of(RecordName::Copies) {
            member.clip.restore(now, kept)?;
        }
        member.away = of(RecordName::Away).map_or(Ok(Away::default()), Away::restore)?;
        member.settings = settings;
        member.next = of(RecordName::NextSettings).map(Settings::restore).transpose()?;
        if member.settings.number > 0 {
            member.clip.lifetimes(member.settings.copy_ms, member.settings.secret_ms);
        }
        member.known = of(RecordName::Known).map_or(Ok(Known::default()), Known::restore)?;
        member.keeping = Keeping::restore(&records)?;
        member.locks = Locks::restore(&records)?;
        member.hosting = [RecordName::GroupCopy, RecordName::NextSettings, RecordName::Locks, RecordName::Owner].into();
        member.hosting.retain(|name| of(*name).is_some() || member.node.standing().role == Role::Host);
        member.switches = of(RecordName::Switch).map_or(Ok(Switches::default()), switch::read)?;
        member.begin(time)?;
        Ok(member)
    }

    /// A device of no group begins to join one: `link` is what it scanned, or
    /// None when it shows a code and digits of its own, with the addresses
    /// `addrs` it listens at. The records of `parts` are those of a device that
    /// was never in a group, and of no use before [`joining::Step::In`]: whatever ends
    /// the joining before, a power cut among it, the caller drops them.
    pub fn join(
        time: Time,
        memory: &'m mut Memory,
        parts: Parts,
        about: About,
        times: Times,
        name: &str,
        meet: Meet<'_>,
    ) -> Result<(Member<'m>, Shown), Error> {
        let (link, addrs) = match meet {
            Meet::Show(addrs) => (None, addrs),
            Meet::Link(line) => (Some(Link::read(line)?), Vec::new()),
        };
        let mut node = Node::fresh(memory, parts, &LIMITS)?;
        let shown = node.join(time.now, link, name, about.says(), addrs)?;
        let mut member = Member::around(node, Local::restore(None, None)?, about, times)?;
        member.begin(time)?;
        Ok((member, shown))
    }

    /// Takes the first steps of a device that has what it keeps.
    fn begin(&mut self, time: Time) -> Result<(), Error> {
        let now = time.now;
        if let Some(wall) = time.wall {
            self.time_of_day(now, wall);
        }
        // Those there is a path to have what the start sent.
        for p in self.node.reached() {
            let o = self.others.entry(p.device).or_default();
            (o.near, o.proven) = (true, p.proven);
            o.meet(now);
        }
        self.drive(now)?;
        Ok(())
    }

    fn around(node: Node<'m>, mut local: Local, about: About, times: Times) -> Result<Member<'m>, Error> {
        local.moved_ms = times.moved;
        let me = node.standing().me.ok_or(Error::Broken("device/key"))?;
        let listed = node.hosted().map(|h| h.devices.iter().copied().collect()).unwrap_or_default();
        Ok(Member {
            keeping: Keeping::default(),
            known: Known::default(),
            node,
            clip: Clip::new(me, times),
            about,
            others: BTreeMap::new(),
            events: VecDeque::new(),
            waiting: Some(Waiting::Host),
            switches: Switches::default(),
            takes: Takes { copies: true, secrets: true, carries: Carries::default() },
            commands: Commands::default(),
            carrying: None,
            brought: Brought::default(),
            locks: Locks::default(),
            contents: Box::new(Nothing),
            given: Given::default(),
            fetches: Vec::new(),
            local,
            settings: Settings::default(),
            settings_room: MAX_SETTINGS,
            hosting: Vec::new(),
            listed,
            signed: None,
            next: None,
            away: Away::default(),
            wall: None,
            local_again: None,
            ending: None,
            note_at: None,
            leaving: false,
        })
    }

    /// What the bus says of this device.
    pub fn standing(&self) -> Standing {
        self.node.standing()
    }

    /// Why this device exchanges nothing now; None when it does.
    pub fn waiting(&self) -> Option<Waiting> {
        self.waiting
    }

    /// The other devices met since the start and those this one remembers; on
    /// the host all of the group: the person removes one that is lost there.
    pub fn devices(&self) -> Vec<Met> {
        let met = |peer: Peer| {
            let o = self.others.get(&peer.id);
            Met {
                near: o.is_some_and(|o| o.talks() && o.proven),
                about: o.and_then(|o| o.about.clone()),
                off: o.and_then(|o| o.takes).is_some_and(|t| !t.copies),
                muted: o.and_then(|o| o.muted),
                carries: o.and_then(|o| o.takes).map(|t| t.carries).unwrap_or_default(),
                left: o.is_some_and(|o| o.left),
                copy: self.has_copy(peer.id),
                peer,
            }
        };
        let mut peers = self.node.peers();
        if let Some(hosted) = self.node.hosted() {
            let me = self.node.standing().me;
            let met: BTreeSet<DeviceId> = peers.iter().map(|p| p.id).collect();
            for (id, name) in hosted.devices.iter().zip(&hosted.names) {
                if Some(*id) != me && !met.contains(id) {
                    peers.push(Peer { id: *id, name: name.clone(), host: false, heard: None, boots: 0, copied: false });
                }
            }
        }
        self.with_known(peers).into_iter().map(met).collect()
    }

    /// The copy on the clipboard, or what is left of it.
    pub fn current(&self) -> Option<&Held> {
        self.clip.held()
    }

    /// The copy while it lives, a secret this device only knows of among
    /// them.
    pub fn shown(&self, now: u64) -> Option<&Held> {
        self.clip.held().filter(|h| h.text.is_some() || self.clip.is_hidden(now))
    }

    /// Whether the copy of this device reached nobody and waits for the
    /// group.
    pub fn unsent(&self, now: u64) -> bool {
        self.clip.unsent(now)
    }

    /// On the host, the devices of the group and how many of them have the
    /// present secret for the local networks.
    pub fn local_given(&self) -> Option<(usize, usize)> {
        self.local.given()
    }

    /// What this device says of itself.
    pub fn about(&self) -> &About {
        &self.about
    }

    /// The settings of the group, as this device has them.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The person changed how long a copy and a secret live in the group, in
    /// milliseconds; None keeps one, 0 is the default. Only the host may; `owner`
    /// signs, as for each change of the settings.
    pub fn set_lifetimes(
        &mut self,
        now: u64,
        owner: Box<dyn Signer>,
        copy: Option<u64>,
        secret: Option<u64>,
    ) -> Result<(), Error> {
        self.set(now, owner, |s| s.with_lifetimes(copy, secret))
    }

    /// The person made another device of the group an admin, or took that
    /// back. Only the host may.
    pub fn set_admin(&mut self, now: u64, owner: Box<dyn Signer>, device: DeviceId, on: bool) -> Result<(), Error> {
        if !self.node.has(device) || self.node.standing().me == Some(device) {
            return Err(Error::Rule { code: "devices/unknown", message: "There is no such device in the group." });
        }
        self.set(now, owner, |s| s.with_admin(device, on))
    }

    /// The person let another device of the group keep a copy of it, or took
    /// that back: the device erases its copy then. Only the host may.
    pub fn set_copy(&mut self, now: u64, owner: Box<dyn Signer>, device: DeviceId, on: bool) -> Result<(), Error> {
        if !self.node.has(device) || self.node.standing().me == Some(device) {
            return Err(Error::Rule { code: "devices/unknown", message: "There is no such device in the group." });
        }
        self.set(now, owner, |s| s.with_copy(device, on))
    }

    /// The person let the admins bring devices alone, or took that back
    /// ([`crate::bus::locks`]). Only the host may.
    pub fn set_alone(&mut self, now: u64, owner: Box<dyn Signer>, on: bool) -> Result<(), Error> {
        self.set(now, owner, |s| Ok(s.with_alone(on)))
    }

    /// Has the group owner sign the settings the person made here; every device
    /// gets them. An error leaves them as they were, but for
    /// [`Error::Unfinished`], as at [`Member::remove`].
    fn set(
        &mut self,
        now: u64,
        owner: Box<dyn Signer>,
        to: impl FnOnce(&Settings) -> Result<Settings, Error>,
    ) -> Result<(), Error> {
        self.node.check_host()?;
        let to = to(&self.settings)?;
        self.sign_settings(now, owner, to)
    }

    /// The settings `to` as the group owner signs them with the change `what`,
    /// and with what the host heard of the devices since the last one.
    pub(super) fn next_settings(&mut self, to: &Settings, what: &Change) -> Result<Settings, Error> {
        let hosted = self.node.hosted().ok_or(Error::Broken("group/state"))?;
        let (epoch, mut devices) = (hosted.state.0, hosted.devices.clone());
        let me = self.node.standing().me.ok_or(Error::Broken("device/key"))?;
        match what {
            Change::Device(new) => devices.push(*new),
            Change::Removal(gone) => devices.retain(|d| !gone.contains(d)),
            Change::Settings(_) => {}
        }
        let mut to = to.clone();
        for d in &devices {
            let key = self.says_now(*d).key;
            if key != to.says(*d).key && *d != me {
                self.node.log(&format!("the key of {d:?} is in a file from now on"));
            }
            to = to.with_key(*d, key);
        }
        to.next(epoch, &devices, me, self.about.says())
    }

    /// What `device` said of itself, as this device knows it: as the group owner
    /// signed it last, and on the host whether its key lies in a file since. The
    /// others hear that with the next change that is signed.
    pub fn says_now(&self, device: DeviceId) -> Says {
        let noted = self.settings.says(device);
        let standing = self.node.standing();
        if standing.role != Role::Host {
            return noted;
        }
        if standing.me == Some(device) {
            return self.about.says();
        }
        let says = self.others.get(&device).and_then(|o| o.about.as_ref()).map(|a| a.key);
        Says { key: says.filter(|k| *k == KeyPlace::File).unwrap_or(noted.key), ..noted }
    }

    pub(super) fn next(&self) -> Option<&Settings> {
        self.next.as_ref()
    }

    /// Writes the settings of the change that is to be signed, before it is:
    /// after a power cut the group has either. None: it was not signed.
    pub(super) fn write_next(&mut self, next: Option<Settings>) -> Result<(), Error> {
        let name = RecordName::NextSettings;
        let records = self.node.records();
        match &next {
            Some(s) => records.write(name, false, &s.keep()),
            None => records.delete(name),
        }
        .map_err(|error| Error::Record { name, error })?;
        self.next = next;
        Ok(())
    }

    /// The next settings are the settings once the group has the change they
    /// belong to.
    pub(super) fn settle(&mut self) -> Result<(), Error> {
        let hash = self.node.settings_hash();
        let Some(next) = self.next.as_ref().filter(|next| next.hash() == hash).cloned() else { return Ok(()) };
        self.apply(next)?;
        self.write_next(None)
    }

    fn apply(&mut self, s: Settings) -> Result<(), Error> {
        let name = RecordName::Settings;
        self.node.records().write(name, false, &s.keep()).map_err(|error| Error::Record { name, error })?;
        if s.length() > self.settings_room {
            let length = s.length();
            self.node.log(&format!("the settings may have {length} bytes, too many for a message: nobody gets them"));
        }
        self.clip.lifetimes(s.copy_ms, s.secret_ms);
        self.settings = s;
        self.forget_copies();
        self.events.push_back(Event::Settings);
        Ok(())
    }

    /// Whether the settings of the group have room for the marks of one more
    /// device, so that settings that no message carries never come to be.
    pub(super) fn check_room(&mut self) -> Result<(), Error> {
        let devices = self.node.hosted().map_or(0, |h| h.devices.len());
        let length = Settings::longest(devices.saturating_add(1));
        if length <= self.settings_room {
            return Ok(());
        }
        self.node.log(&format!(
            "no room for another device: the settings of {devices} and one more may have {length} bytes, at most {}",
            self.settings_room
        ));
        let message = "The settings of the group have no room for another device.";
        Err(Error::Rule { code: "group/settings_full", message })
    }

    /// Settings of more than so many bytes go to nobody. For a test, which has
    /// no group of thousands.
    #[doc(hidden)]
    pub fn set_settings_room(&mut self, bytes: usize) {
        self.settings_room = bytes;
    }

    /// The host heard `device` say what it is. That its key is in a file counts
    /// ([`Member::says_now`]); nothing else does, as nothing proves it.
    fn compare(&mut self, device: DeviceId, says: Says) {
        let noted = self.settings.says(device);
        if self.node.standing().role != Role::Host || !self.node.has(device) {
            return;
        }
        let key = says.key != KeyPlace::Unknown && says.key != noted.key;
        let kind = says.kind != DeviceKind::Unknown && says.kind != noted.kind;
        let first = self.others.get_mut(&device).is_some_and(|o| !core::mem::replace(&mut o.differs, key || kind));
        if first && (key || kind) {
            self.node.log(&format!("{device:?} says {says:?} of itself, the settings have {noted:?}"));
        }
    }

    /// The number of the secret this device is recognized by on a local
    /// network; None before the host gave it one.
    pub fn local_number(&self) -> Option<Number> {
        self.local.number()
    }

    /// The time of day when this device met the host of its group last,
    /// to the day, and how many days ago that was.
    pub fn met(&self, now: u64) -> Option<(u64, u64)> {
        let (wall, met) = self.wall_at(now).zip(self.local.met())?;
        Some((met, wall.saturating_sub(met) / DAY_MS))
    }

    pub(super) fn wall_at(&self, now: u64) -> Option<u64> {
        self.wall.map(|(at, wall)| wall.saturating_add(now.saturating_sub(at)))
    }

    /// Whether the exchange is off on this device, and until when.
    pub fn off(&self) -> Option<Off> {
        self.switches.off
    }

    /// Whether this device is muted, and until when: it gives none of its own
    /// copies, and takes those of the others.
    pub fn muted(&self) -> Option<Off> {
        self.switches.muted
    }

    /// Says what time it is, in milliseconds since 1970; before each
    /// [`Member::drive`], since somebody may have set the clock. An exchange
    /// that was off at the start ends by the clock of the group from then on.
    pub fn time_of_day(&mut self, now: u64, wall: u64) {
        self.wall = Some((now, wall));
        let Switches { off, muted } = &mut self.switches;
        [off, muted].into_iter().flatten().for_each(|o| o.look(now, wall));
    }

    /// Turns the exchange of this device off, or on with None. Off, it says
    /// so to every device it meets, and what is copied here stays here, also
    /// afterwards; on again, it meets everybody anew. The error of the record
    /// leaves it as it was.
    pub fn turn(&mut self, now: u64, off: Option<Off>) -> Result<(), Error> {
        self.switch(now, Switches { off, ..self.switches })?;
        self.drive(now)?;
        Ok(())
    }

    /// Mutes this device, or ends that with None. What is copied here while
    /// it is muted stays here, also afterwards. The error of the record
    /// leaves it as it was.
    pub fn mute(&mut self, now: u64, muted: Option<Off>) -> Result<(), Error> {
        self.switch(now, Switches { muted, ..self.switches })?;
        self.drive(now)?;
        Ok(())
    }

    fn switch(&mut self, now: u64, to: Switches) -> Result<(), Error> {
        let name = RecordName::Switch;
        let kept = switch::keep(to);
        self.node.records().write(name, false, &kept).map_err(|error| Error::Record { name, error })?;
        self.switched(now, to);
        Ok(())
    }

    /// Whether this device takes secrets; it does unless told not to. One
    /// that does not hears that there is one.
    pub fn takes_secrets(&mut self, now: u64, takes: bool) {
        self.takes(now, Takes { secrets: takes, ..self.takes });
    }

    /// What this device keeps of the way over the internet.
    pub fn away(&self) -> &Away {
        &self.away
    }

    /// The person turns the way over the internet on or off here. Off, this
    /// device is no hub either.
    pub fn internet(&mut self, now: u64, on: bool) -> Result<(), Error> {
        let mut away = self.away.clone();
        away.turn(on)?;
        self.keep_away(away)?;
        if on || self.away.entry().is_none() { Ok(()) } else { self.serve(now, false) }
    }

    /// This device serves the group as a hub from now on, or does not. Its
    /// server has to take the entry ([`Event::Entry`]).
    pub fn serve(&mut self, now: u64, on: bool) -> Result<(), Error> {
        let said = self.away.says().is_some();
        self.away.serve(on, self.node.standing().group)?;
        self.events.push_back(if on { Event::Entry } else { Event::Away });
        if said {
            self.others.values_mut().for_each(|o| o.meet(now));
        }
        Ok(())
    }

    /// The server of this hub is at `address` and takes the entry with the
    /// hash `entry`: the others hear of it. An older entry says nothing.
    pub fn serving(&mut self, now: u64, address: Address, entry: [u8; 32]) {
        if self.away.serving(address, entry) {
            self.events.push_back(Event::Away);
            self.others.values_mut().for_each(|o| o.meet(now));
        }
    }

    fn keep_away(&mut self, away: Away) -> Result<(), Error> {
        let name = RecordName::Away;
        self.node.records().write(name, true, &away.keep()).map_err(|error| Error::Record { name, error })?;
        let same = away.on() == self.away.on() && away.hubs().eq(self.away.hubs());
        self.away = away;
        if !same {
            self.events.push_back(Event::Away);
        }
        Ok(())
    }

    /// Another device turns the way over the internet off here.
    fn internet_came(&mut self, now: u64, from: DeviceId) -> Answer {
        self.node.log(&format!("{from:?} turns the way over the internet off"));
        match self.internet(now, false) {
            Ok(()) => Answer::Ok,
            Err(e) => {
                let reason = format!("{e}");
                self.problem(e);
                Answer::Of(Outcome::Refused { word: String::new(), reason })
            }
        }
    }

    /// A hub makes a new entry for each state of the group, and a hub that
    /// says nothing any more is forgotten.
    fn hubs(&mut self, now: u64) {
        match self.away.group(self.node.standing().group) {
            Ok(false) => {}
            Ok(true) => self.events.push_back(Event::Entry),
            Err(e) => self.problem(e),
        }
        let Some(wall) = self.wall_at(now).filter(|_| self.away.hubs().next().is_some()) else { return };
        let mut away = self.away.clone();
        if away.forget_old(wall)
            && let Err(e) = self.keep_away(away)
        {
            self.problem(e);
        }
    }

    /// `from` says that it is a hub, or that it is none.
    fn hub_came(&mut self, now: u64, from: DeviceId, hub: Option<Hub>) {
        let wall = self.wall_at(now);
        let mut away = self.away.clone();
        let new = match hub {
            Some(hub) => away.heard(from, hub, wall),
            None => away.forget(from),
        };
        if new && let Err(e) = self.keep_away(away) {
            // It says so again at the next meeting.
            self.problem(e);
        }
    }

    /// What this device carries out for the others; nothing unless told to.
    /// They hear it, so that they offer their person no more than that.
    pub fn carries_out(&mut self, now: u64, carries: Carries) {
        self.takes(now, Takes { carries, ..self.takes });
    }

    fn takes(&mut self, now: u64, takes: Takes) {
        if self.takes != takes {
            self.takes = takes;
            self.others.values_mut().for_each(|o| o.meet(now));
        }
    }

    fn switched(&mut self, now: u64, to: Switches) {
        let was = core::mem::replace(&mut self.switches, to);
        let changed = was.off.is_some() != to.off.is_some() || was.muted != to.muted;
        self.events.push_back(Event::Switch);
        if to.muted.is_some() {
            // What nobody has yet goes to nobody.
            self.clip.stays();
        }
        if changed {
            for o in self.others.values_mut() {
                o.meet(now);
            }
        }
    }

    /// The end of a while that the exchange was off or the device muted.
    fn turn_on_when_due(&mut self, now: u64) {
        let on = |o: Option<Off>| o.filter(|o| !o.over(now));
        let to = Switches { off: on(self.switches.off), muted: on(self.switches.muted) };
        if to != self.switches
            && let Err(e) = self.switch(now, to)
        {
            // Its end is in the record: the next start turns it on.
            self.problem(e);
            self.switched(now, to);
        }
    }

    /// Tells `to` to do `order`; `end` hears the outcome, after 30 seconds at
    /// the latest.
    pub fn command(&mut self, now: u64, to: DeviceId, order: Order, end: End) -> Result<(), Error> {
        self.commands.send(now, to, order, end)?;
        self.drive(now)?;
        Ok(())
    }

    /// This device leaves the group: it says so to every device that messages
    /// go to now, and takes and gives nothing more. `end` is asked for each
    /// of them; what it gives hears that the device knows it. The app then
    /// ends the member and erases its records.
    pub fn leave(&mut self, now: u64, mut end: impl FnMut(DeviceId) -> End) -> Result<(), Error> {
        for d in self.talks() {
            self.commands.leave(now, d, end(d))?;
        }
        self.leaving = true;
        self.drive(now)?;
        Ok(())
    }

    /// How what `from` asked for in the message `id` ended:
    /// [`Event::Order`].
    pub fn ordered(&mut self, from: DeviceId, id: Id, outcome: Outcome) -> Result<(), Error> {
        let Some(on) = self.commands.done(from, id) else { return Ok(()) };
        let answer = Answer::Of(outcome);
        let kept = self.others.get_mut(&from).and_then(|o| o.answers.iter_mut().find(|(i, _)| *i == id));
        if let Some((_, kept)) = kept {
            // The same message again gets it too.
            kept.clone_from(&answer);
        }
        self.answer(from, on, id, &answer)
    }

    /// Another device turns something off or on here.
    fn set_came(&mut self, now: u64, from: DeviceId, id: Id, s: Set) -> Answer {
        let end = |ms: u64| Off {
            until: (ms > 0).then(|| now.saturating_add(ms)),
            // Without the time of day the end is lost at a start.
            wall: self.wall_at(now).filter(|_| ms > 0).map_or(0, |w| w.saturating_add(ms)),
            by: Some(from),
        };
        let off = |on: bool| on.then(|| end(s.for_ms));
        let to = match s.switch {
            Switch::Mute => Switches { muted: off(s.on), ..self.switches },
            Switch::Exchange => Switches { off: off(!s.on), ..self.switches },
            Switch::Internet if !s.on => return self.internet_came(now, from),
            Switch::Paste | Switch::Actions | Switch::Internet | Switch::Hub => {
                return self.order_came(from, id, protocol::CONTROL, Order::Set(s));
            }
        };
        self.node.log(&format!("{from:?} turns {:?} {}", s.switch, if s.on { "on" } else { "off" }));
        match self.switch(now, to) {
            Ok(()) => Answer::Ok,
            Err(e) => {
                let reason = format!("{e}");
                self.problem(e);
                Answer::Of(Outcome::Refused { word: String::new(), reason })
            }
        }
    }

    /// The person of this admin gives the host the code of a new device, which
    /// they scanned or typed here and agreed to give. The host asks its own
    /// person about the device; how it goes says [`Event::Carried`]. One code at
    /// a time: another one goes only once the host has none of this device.
    /// `secret` goes with it when the host may take the device in without its
    /// person.
    pub fn carry(&mut self, now: u64, code: &Came<'_>, secret: Option<AdminSecret>) -> Result<(), Error> {
        let code = Code::of(code)?;
        let standing = self.node.standing();
        if standing.role != Role::Member || !standing.me.is_some_and(|me| self.settings.is_admin(me)) {
            return Err(Error::Rule {
                code: "rights/not_admin",
                message: "Only the main device and admins can do this.",
            });
        }
        if self.carrying.as_ref().is_some_and(|c| c.is_out(now)) {
            let message = "The main device still has the code you sent before.";
            return Err(Error::Rule { code: "join/carrying", message });
        }
        let carrying = Carrying::new(now, code, secret.filter(|_| self.is_trusted()));
        self.events.push_back(Event::Carried(carrying.stands().clone()));
        self.carrying = Some(carrying);
        self.drive(now)?;
        Ok(())
    }

    /// The code that this admin gave to the host and that is not over; the
    /// person looks at it again, or no longer. Without a look nobody asks the
    /// host, and a code that did not go out yet is gone.
    pub fn watch_carried(&mut self, now: u64, on: bool) -> Result<Option<Carried>, Error> {
        self.carrying.take_if(|c| !c.watch(now, on));
        let stands = self.carrying.as_ref().map(|c| c.stands().clone());
        self.drive(now)?;
        Ok(stands)
    }

    /// The number of the code this admin gave to the host. For a test.
    #[doc(hidden)]
    pub fn carried_number(&self) -> Option<(DeviceId, Id)> {
        self.carrying.as_ref().and_then(Carrying::given)
    }

    /// Asks `to` for the code `number`, whoever brought it, as an admin with a
    /// changed program may. For a test.
    #[doc(hidden)]
    pub fn asks_for_code(&mut self, now: u64, to: DeviceId, number: Id) {
        self.carrying = Some(Carrying::of_number(now, to, number));
    }

    /// The host of the group, for the others.
    fn the_host(&self) -> Option<DeviceId> {
        self.node.peers().into_iter().find(|p| p.host).map(|p| p.id)
    }

    fn carry_due(&mut self, now: u64) -> Result<bool, Error> {
        if self.carrying.is_none() {
            return Ok(false);
        }
        let (host, talks) = (self.the_host(), self.talks());
        let Some(c) = &mut self.carrying else { return Ok(false) };
        let (new, message) = c.due(now, host, |d| talks.contains(&d))?;
        if new {
            self.events.push_back(Event::Carried(c.stands().clone()));
        }
        let sends = message.is_some();
        if let Some((to, on, m)) = message {
            self.node.send(to, on, m.encode());
        }
        Ok(sends)
    }

    fn carry_heard(&mut self, now: u64, from: DeviceId, re: Id, body: &Body) {
        if let Some(c) = &mut self.carrying
            && c.answered(now, from, re, body)
        {
            self.events.push_back(Event::Carried(c.stands().clone()));
        }
    }

    /// Whether this device is the host and `from` an admin now, by its own
    /// settings.
    pub(super) fn may_bring(&self, from: DeviceId) -> bool {
        self.node.standing().role == Role::Host && self.node.has(from) && self.settings.is_admin(from)
    }

    /// An admin brings the code of a new device, with a ticket that was good.
    fn code_came(&mut self, now: u64, from: DeviceId, number: Id, code: &Code, secret: Option<AdminSecret>) -> Answer {
        if !self.may_bring(from) {
            self.node.log(&format!("{from:?} brings a code and is no admin"));
            return Answer::Refused(NOT_ALLOWED.into());
        }
        if !self.brought.has_room(from, self.node.lets_or_joins()) {
            return Answer::Refused(TARGET_BUSY.into());
        }
        let took = self.check_room().and_then(|()| self.let_in(now, CODE_S, code.came(), Some(from)));
        match took {
            Ok(()) => {
                let secret = secret.filter(|_| self.trusts(from));
                self.brought.takes(now, from, number, code, secret);
                self.node.log(&format!("{from:?} brings the code of a new device"));
                Answer::Ok
            }
            Err(Error::Rule { code, .. }) if code.starts_with("join/") => {
                self.node.log(&format!("{from:?} brings what is no code: {code}"));
                Answer::Refused(NOT_CODE.into())
            }
            Err(e) => {
                let reason = e.code();
                self.problem(e);
                Answer::Of(Outcome::Refused { word: String::new(), reason })
            }
        }
    }

    /// Ends a code whose time is up, or whose admin is none any more: a device
    /// that waits for the person because of it is refused.
    fn watch_brought(&mut self, now: u64) -> Result<(), Error> {
        let Some(by) = self.brought.by() else { return Ok(()) };
        let gone = !self.may_bring(by);
        if gone {
            self.node.log(&format!("{by:?} is no admin now: the code it brought is over"));
            self.brought.forget(by);
        }
        if gone || self.brought.tick(now) {
            self.node.close_door(now)?;
            self.events.push_back(Event::Joining(joining::Step::Over(joining::Over::Late)));
        }
        Ok(())
    }

    /// Another device asks for something the app carries out.
    fn order_came(&mut self, from: DeviceId, id: Id, on: u16, order: Order) -> Answer {
        if !self.commands.take(from, id, on) {
            return Answer::Refused(TARGET_BUSY.into());
        }
        self.events.push_back(Event::Order { from, id, order });
        Answer::None
    }

    /// What this device says of its copy: nothing while the exchange is off.
    fn mine(&self, now: u64) -> Option<Last> {
        self.clip.last(now).filter(|_| self.off().is_none())
    }

    /// The next thing that happened.
    pub fn event(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    /// The person copied `text` here. It is on this device's clipboard at
    /// once and goes to every device met; one that is away gets it at the
    /// next meeting, by the rule. The error of a record leaves everything
    /// as it was: a number goes out only once it is on the disk.
    pub fn copy(&mut self, now: u64, text: Zeroizing<String>) -> Result<Id, Error> {
        self.copied(now, Content { text, secret: false, media: None })
    }

    /// The person copied the secret `text` here. It goes to the devices that
    /// take secrets, from this one alone; the others hear that there is one.
    pub fn secret(&mut self, now: u64, text: Zeroizing<String>) -> Result<Id, Error> {
        self.copied(now, Content { text, secret: true, media: None })
    }

    /// The person copied the images or files `media` here, with `text` for
    /// programs that take no images. The others get the list, and ask for
    /// the content when they want it: it has to be among what
    /// [`Member::gives`] reads from.
    pub fn media(&mut self, now: u64, text: Zeroizing<String>, media: Arc<Manifest>) -> Result<Id, Error> {
        if !message::media_ok(&media) {
            return Err(Error::Unsaved);
        }
        self.copied(now, Content { text, secret: false, media: Some(media) })
    }

    /// Where the images and files are that this device gives to others.
    pub fn gives(&mut self, contents: Box<dyn Contents>) {
        self.contents = contents;
    }

    /// Asks for `items` of a copy made on `source`: that device first, then
    /// any other. They go into `sink`, one after another.
    pub fn fetch(&mut self, now: u64, source: DeviceId, items: Vec<Item>, sink: Box<dyn Sink>) {
        self.fetches.push(Fetch::new(now, source, items, sink));
    }

    fn copied(&mut self, now: u64, c: Content) -> Result<Id, Error> {
        let limit = if c.media.is_some() { MAX_ALT_TEXT } else { MAX_TEXT };
        if c.text.len() > limit {
            return Err(Error::TooLong { length: c.text.len(), limit });
        }
        let id = Id::random()?;
        let number = self.number()?;
        self.clip.copy(now, id, c);
        if self.off().is_some() || self.muted().is_some() {
            self.clip.stays();
        }
        self.keep();
        let stays = self.off().is_some() || self.muted().is_some();
        let gives = |o: &Other| !stays && o.talks();
        let near: Vec<DeviceId> = self.others.iter().filter(|(_, o)| gives(o)).map(|(d, _)| *d).collect();
        for d in near {
            self.give(now, d, id, number, false)?;
        }
        self.drive(now)?;
        Ok(id)
    }

    /// The next number for a copy, on the disk.
    fn number(&mut self) -> Result<u64, Error> {
        let number = self.clip.take_number();
        let kept = self.clip.kept();
        let name = RecordName::Copies;
        match self.node.records().write(name, false, &kept) {
            Ok(()) => Ok(number),
            Err(error) => {
                self.clip.untake_number();
                Err(Error::Record { name, error })
            }
        }
    }

    /// Writes what the device keeps of the copies. Without it a copy could
    /// come back after the next start, no more, so the exchange goes on and
    /// the error goes to the app.
    fn keep(&mut self) {
        let kept = self.clip.kept();
        let name = RecordName::Copies;
        if let Err(error) = self.node.records().write(name, false, &kept) {
            self.problem(Error::Record { name, error });
        }
    }

    pub(super) fn problem(&mut self, e: Error) {
        self.node.log(&format!("{e}"));
        self.events.push_back(Event::Problem(e));
    }

    /// The copy `copy` goes to `to`, if it takes copies.
    fn give(&mut self, now: u64, to: DeviceId, copy: Id, number: u64, won: bool) -> Result<(), Error> {
        let message = Id::random()?;
        if let Some(o) = self.others.get_mut(&to).filter(|o| o.takes.is_some_and(|t| t.copies)) {
            o.copy = Some(Pending { copy, message, number, won, token: None, next: now, wait: AGAIN_MS });
        }
        Ok(())
    }

    /// Takes what came and does what is due. Returns when to call again at
    /// the latest.
    pub fn drive(&mut self, now: u64) -> Result<Option<u64>, Error> {
        loop {
            let bus = self.node.drive(now)?;
            if let Some(e) = self.node.record_error() {
                // The node has said it in the log.
                self.events.push_back(Event::Problem(e));
            }
            let mut moved = false;
            while let Some(h) = self.node.happened() {
                moved = true;
                self.happened(now, h)?;
            }
            self.look(now);
            self.turn_on_when_due(now);
            self.local_secret(now);
            self.renew_copy(now);
            self.note_placed(now);
            self.write_known(now);
            self.is_in();
            self.hubs(now);
            self.end(now);
            if self.clip.tick(now)
                && let Some(h) = self.clip.held()
            {
                self.events.push_back(Event::Ended(h.id));
            }
            moved |= self.due(now)?;
            moved |= self.fetch_due(now)?;
            moved |= self.fetch_copy(now)?;
            self.watch_brought(now)?;
            self.tidy_locks(now);
            moved |= self.carry_due(now)?;
            let talks = self.talks();
            while let Some((to, on, m)) = self.commands.due(now, |d| talks.contains(&d)) {
                self.node.send(to, on, m.encode());
                moved = true;
            }
            if !moved {
                return Ok(self.deadline(now, bus));
            }
        }
    }

    /// A joining is done once the new device is recognized on the local network.
    fn is_in(&mut self) {
        let standing = self.node.standing();
        let device = if self.node.is_new() {
            standing.me.filter(|_| standing.role == Role::Member && self.local.number().is_some())
        } else {
            self.node.waits_for().filter(|d| self.node.has(*d) && self.local.for_device(*d).is_none())
        };
        if let Some(d) = device {
            self.node.joined(d);
            self.events.push_back(Event::Devices);
        }
    }

    /// The records of this device, as they are now: for the move of the group
    /// to it ([`crate::bus::moving`]).
    pub fn kept(&mut self) -> Result<Vec<Stored>, Error> {
        let name = RecordName::GroupCopy;
        self.node.records().load().map_err(|error| Error::Record { name, error })
    }

    /// Reads back why the group is over, and says it once it is there.
    fn end(&mut self, now: u64) {
        let Some((_, reason)) = self.ending.take_if(|(at, _)| *at <= now) else { return };
        let kind = if reason == StopReason::Removed { RecordKind::Removed } else { RecordKind::GroupClosure };
        let name = RecordName::Bus { kind: kind.value(), index: 0 };
        let kept = self.node.records().load();
        let error = match kept.map(|all| all.iter().any(|(n, _)| *n == name)) {
            Ok(true) => return self.events.push_back(Event::Over(reason)),
            Ok(false) => RecordError { code: 0, doing: "read back" },
            Err(e) => e,
        };
        self.ending = Some((now.saturating_add(MAX_AGAIN_MS), reason));
        self.problem(Error::Record { name, error });
    }

    /// The devices messages go to now.
    pub(super) fn talks(&self) -> Vec<DeviceId> {
        let exchanges = self.waiting.is_none();
        self.others.iter().filter(|(_, o)| exchanges && o.talks()).map(|(d, _)| *d).collect()
    }

    fn deadline(&self, now: u64, bus: Option<u64>) -> Option<u64> {
        let stopped = matches!(self.waiting, Some(Waiting::Stopped(_)));
        let talking = self.waiting.is_none();
        let over = self.over() || self.leaving;
        let others = self.others.values().filter(|o| !over && o.near && !o.left);
        let copy = |o: &Other| o.copy.as_ref().filter(|_| talking && o.session).map(|c| c.next);
        let giving = |o: &Other| o.giving.as_ref().filter(|_| talking && o.session).map(|g| g.next);
        let setting = |o: &Other| o.setting.as_ref().filter(|_| talking && o.session).map(|g| g.next);
        let copying = |o: &Other| o.copying.as_ref().filter(|_| talking && o.session).map(|g| g.next);
        let others = others.flat_map(|o| [o.ask_next, copy(o), giving(o), setting(o), copying(o)]).flatten();
        // A copy that turns unsent changes what is due.
        let unsent = self.clip.unsent_at().filter(|t| *t > now);
        let ends = [self.switches.off, self.switches.muted].map(|o| o.and_then(|o| o.until));
        let talks = self.talks();
        let commands = self.commands.deadline(|d| talks.contains(&d));
        let carried = self.carrying.as_ref().and_then(|c| c.deadline(self.the_host(), |d| talks.contains(&d)));
        // After a failure nothing of it is done before it is tried again.
        let local = self.local_again.or_else(|| self.local.deadline().into_iter().chain(self.note_at).min());
        let local = local.filter(|_| !stopped);
        let fetches = self.fetches.iter().filter_map(Fetch::due);
        let ending = self.ending.map(|(at, _)| at);
        others
            .chain(ending)
            .chain(fetches)
            .chain(self.keeping.due().filter(|_| !over))
            .chain(self.known.due().filter(|_| !over))
            .chain(bus)
            .chain(self.clip.deadline())
            .chain(unsent)
            .chain(ends.into_iter().flatten())
            .chain(commands)
            .chain(carried)
            .chain(self.brought.deadline())
            .chain(self.locks.due())
            .chain(local)
            .min()
    }

    /// Keeps the secret for the local networks as the group and the time
    /// ask: the host makes a new one when a device left.
    fn local_secret(&mut self, now: u64) {
        if self.local_again.is_some_and(|t| t > now) || matches!(self.waiting, Some(Waiting::Stopped(_))) {
            return;
        }
        self.local_again = None;
        let wall = self.wall_at(now);
        match self.keep_local(Time { now, wall }) {
            Ok(false) => {}
            Ok(true) => self.node.recognizes(&self.local.shared()),
            Err(e) => {
                self.local_again = Some(now.saturating_add(MAX_AGAIN_MS));
                self.problem(e);
            }
        }
    }

    fn keep_local(&mut self, t: Time) -> Result<bool, Error> {
        let standing = self.node.standing();
        let mut changed = false;
        if standing.role == Role::Host {
            self.settle()?;
            let hosted = self.node.hosted().filter(|h| self.local.state() != Some(h.state)).cloned();
            if let Some(h) = hosted {
                let me = standing.me.ok_or(Error::Broken("device/key"))?;
                let others: Vec<DeviceId> = h.devices.into_iter().filter(|d| *d != me).collect();
                changed = self.local.hosts(t, me, h.state, &others, self.node.records())?;
                if changed {
                    let n = self.local.number().unwrap_or_default();
                    self.node.log(&format!("the local secret {}.{} is for {} devices", n.epoch, n.count, others.len()));
                }
            }
        } else if standing.role == Role::Member {
            self.hands_over()?;
            self.local.serves(self.node.records())?;
        }
        changed |= self.local.tick(t, self.node.records())?;
        // Only the host brings a device along: two that a move left behind meet
        // each other every day.
        let host = self.node.peers().into_iter().find(|p| p.host).and_then(|p| self.others.get(&p.id));
        let meets = host.is_some_and(|o| o.near && o.proven);
        self.local.meets(t, meets, self.node.records())?;
        if self.note_at.is_some_and(|at| at <= t.now) {
            self.note_at = None;
            self.local.note(self.node.records())?;
        }
        Ok(changed)
    }

    /// Another device is the host now: what this one kept as the host goes, the
    /// keys of the group owner first.
    fn hands_over(&mut self) -> Result<(), Error> {
        while let Some(name) = self.hosting.last().copied() {
            self.node.records().delete(name).map_err(|error| Error::Record { name, error })?;
            self.hosting.pop();
            self.node.log(&format!("this device is the host no longer: the {name} is gone"));
        }
        Ok(())
    }

    /// Looks who is there: a path that came is a meeting, one that went
    /// takes what was on its way with it. What the bus sent while there was
    /// no path goes first.
    fn look(&mut self, now: u64) {
        let standing = self.node.standing();
        let waiting = match self.waiting {
            Some(Waiting::Stopped(r)) => Some(Waiting::Stopped(r)),
            // The group ended. The bus on its host goes on, only to tell the
            // others.
            _ if standing.role == Role::HostAfterClosure => Some(Waiting::Stopped(StopReason::GroupClosed)),
            // The session it is in still takes messages until it ends, and then
            // the host lets the device into no other.
            _ if standing.behind => Some(Waiting::Behind),
            _ if !standing.ready => Some(Waiting::Host),
            _ if standing.suspended => Some(Waiting::Suspended),
            _ => None,
        };
        if waiting != self.waiting {
            self.waiting = waiting;
            self.events.push_back(Event::Standing);
        }
        let mut reached = BTreeMap::new();
        reached.extend(self.node.reached().iter().map(|p| (p.device, p.proven)));
        for d in reached.keys() {
            self.others.entry(*d).or_default();
        }
        for p in self.node.peers() {
            let o = self.others.entry(p.id).or_default();
            if o.boots != p.boots {
                // It began again: the keys made with it are gone.
                o.boots = p.boots;
                o.left = false;
                o.session = false;
                o.has = None;
                o.meet(now);
            }
        }
        for (d, o) in &mut self.others {
            let near = reached.contains_key(d);
            let proven = reached.get(d).is_some_and(|p| *p);
            if (near, proven) == (o.near, o.proven) {
                continue;
            }
            o.proven = proven;
            if o.session {
                self.events.push_back(Event::Devices);
            }
            // The connection it proved broke off and left another one, on which
            // nobody proved anything: what was on its way is gone as well.
            if near == o.near && proven {
                continue;
            }
            o.near = near;
            o.meet(now);
            if near {
                self.node.repeat(*d);
            }
        }
    }

    /// The host forgets the devices that were removed and ends the connections
    /// to them, once each: the bus tells such a device so when it says its
    /// session again, which it does once it is connected anew.
    fn end_removed(&mut self) {
        let Some(hosted) = self.node.hosted() else { return };
        let before = core::mem::replace(&mut self.listed, hosted.devices.iter().copied().collect());
        for device in before.difference(&self.listed) {
            self.node.log(&format!("{device:?} is no longer in the group"));
            self.others.remove(device);
            self.node.end(*device);
        }
    }

    fn happened(&mut self, now: u64, h: Happened) -> Result<(), Error> {
        if matches!(h, Happened::Group) {
            self.end_removed();
            self.events.push_back(Event::Devices);
        }
        match h {
            // Before the certificate nobody takes a word of this device, so
            // every meeting starts now.
            Happened::Ready | Happened::Group | Happened::Suspended(_) => {
                for o in self.others.values_mut() {
                    // The messages of a new state of the group count anew.
                    if matches!(h, Happened::Group) {
                        o.said = 0;
                    }
                    o.meet(now);
                }
            }
            Happened::Began => {
                for o in self.others.values_mut() {
                    o.session = false;
                    o.meet(now);
                }
            }
            Happened::Session(d) => {
                let boots = self.node.peers().iter().find(|p| p.id == d).map(|p| p.boots);
                let o = self.others.entry(d).or_default();
                o.session = true;
                o.said = 0;
                o.left &= boots.is_none_or(|b| b == o.boots);
                o.boots = boots.unwrap_or(o.boots);
                o.meet(now);
                if let Some(c) = &mut self.carrying {
                    c.met(now, d);
                }
                self.events.push_back(Event::Devices);
            }
            // The keys this device had with it are gone there.
            Happened::Later(d) => {
                if let Some(o) = self.others.get_mut(&d).filter(|o| o.near && o.ask_next.is_none()) {
                    o.meet(now);
                }
            }
            Happened::Joining(step) => {
                self.brought.went(now, &step);
                self.events.push_back(Event::Joining(step));
            }
            Happened::Name(d, _) => {
                self.know(now, d);
                self.events.push_back(Event::Devices);
            }
            Happened::Copied(d, copied) => {
                self.know_copied(now, d, copied);
                self.events.push_back(Event::Devices);
            }
            Happened::Stopped(reason) => {
                self.waiting = Some(Waiting::Stopped(reason));
                self.node.turn_off();
                self.events.push_back(Event::Standing);
                if matches!(reason, StopReason::Removed | StopReason::GroupClosed) {
                    self.ending = Some((now, reason));
                }
            }
            Happened::Unsent(token, _) => {
                // The node has said why in the log. The transfer ended with
                // the group state or the session, which starts a meeting;
                // else the copy goes again when it is due.
                for c in self.others.values_mut().filter_map(|o| o.copy.as_mut()) {
                    if c.token == Some(token) {
                        c.token = None;
                    }
                }
            }
            Happened::Message { from, protocol, place, bytes } => match Message::decode(&bytes) {
                Ok(m) => self.message(now, from, protocol, place, m)?,
                Err(rule) => self.node.log(&format!("a message of {from:?} breaks {rule}")),
            },
        }
        Ok(())
    }

    fn answer(&mut self, to: DeviceId, protocol: u16, re: Id, answer: &Answer) -> Result<(), Error> {
        let body = match answer {
            Answer::Ok => Body::Ok,
            Answer::Refused(code) => Body::Refused(Refused { code: code.clone(), reason: String::new() }),
            Answer::Of(outcome) => outcome.body(),
            Answer::None | Answer::Again => return Ok(()),
        };
        let m = Message { id: Id::random()?, re: Some(re), body };
        self.node.send(to, protocol, m.encode());
        Ok(())
    }

    fn message(&mut self, now: u64, from: DeviceId, on: u16, place: u32, m: Message) -> Result<(), Error> {
        if self.leaving && !matches!(m.body, Body::Ok | Body::Refused(_)) {
            return Ok(());
        }
        let o = self.others.entry(from).or_default();
        // The same message again: it gets the answer it got.
        if let Some((_, answer)) = o.answers.iter().find(|(id, _)| *id == m.id) {
            let answer = answer.clone();
            return self.answer(from, on, m.id, &answer);
        }
        let answer = match (m.body, m.re) {
            (Body::Hello(h), re) => {
                self.hello(now, from, place, m.id, re, *h)?;
                Answer::None
            }
            (Body::Copy(c), None) if c.secret != (on == protocol::SECRET) => Answer::Refused("protocol".into()),
            (Body::Get(g), None) => {
                let answer = self.range(from, m.id, g)?;
                self.answer(from, on, m.id, &answer)?;
                Answer::Again
            }
            (Body::Range(r), Some(re)) => {
                if !self.copy_came(now, from, re, Some(&r))? {
                    self.fetched(re, |f| f.came(now, from, re, r));
                }
                Answer::Again
            }
            (Body::Copy(c), None) if c.secret && !self.takes.secrets => Answer::Refused("off".into()),
            (Body::Copy(c), None) => self.came(now, from, c.id, |clip| clip.take(now, from, c)),
            (Body::SecretMark(m), None) => self.came(now, from, m.id, |clip| clip.mark(now, from, m)),
            (Body::Ok, Some(re)) => {
                if let Some(c) = o.copy.take_if(|c| c.message == re) {
                    o.has = o.takes.is_some_and(|t| t.secrets).then_some(c.copy);
                    self.clip.shared(c.copy);
                }
                if let Some(g) = o.giving.take_if(|g| g.message == re)
                    && self.local.has(from, g.number)
                {
                    self.note_at.get_or_insert(now.saturating_add(NOTE_MS));
                }
                if let Some(g) = o.setting.take_if(|g| g.message == re) {
                    o.settings = Some(g.number);
                }
                if let Some(g) = o.copying.take_if(|g| g.message == re) {
                    o.copy_kept = Some(g.number);
                    self.know(now, from);
                    self.events.push_back(Event::Devices);
                }
                self.commands.answered(from, re, None);
                self.carry_heard(now, from, re, &Body::Ok);
                Answer::None
            }
            (Body::Refused(r), Some(re)) => {
                if o.copy.take_if(|c| c.message == re).is_some() {
                    // The word comes from outside: only a known one is said.
                    let word =
                        Some(r.code.as_str()).filter(|w| w.len() <= 16 && w.bytes().all(|b| b.is_ascii_lowercase()));
                    self.node.log(&format!("{from:?} refused a copy: {}", word.unwrap_or("?")));
                }
                self.commands.answered(from, re, Some(&r));
                self.carry_heard(now, from, re, &Body::Refused(r.clone()));
                // One that is busy is asked again.
                if r.code != BUSY && !self.copy_came(now, from, re, None)? {
                    self.fetched(re, |f| {
                        f.refused(now, from);
                        Ok(())
                    });
                }
                Answer::None
            }
            (Body::LocalSecret(_) | Body::Settings(_) | Body::GroupCopy(_), None) if !self.is_host(from) => {
                self.node.log(&format!("what only the host gives came of {from:?}: not taken"));
                Answer::Refused("host".into())
            }
            (Body::LocalSecret(s), None) => self.local_came(now, &s),
            (Body::Settings(s), None) => self.settings_came(s),
            (Body::GroupCopy(n), None) => self.copy_told(now, from, m.id, &n),
            (Body::Set(s), None) => self.set_came(now, from, m.id, s),
            (Body::Leave, None) if self.is_host(from) => Answer::Refused("host".into()),
            (Body::Leave, None) => {
                if let Some(o) = self.others.get_mut(&from) {
                    o.left = true;
                    o.meet(now);
                }
                self.hub_came(now, from, None);
                self.node.log(&format!("{from:?} left the group"));
                self.events.push_back(Event::Devices);
                Answer::Ok
            }
            (Body::Code(stands), Some(re)) => {
                self.carry_heard(now, from, re, &Body::Code(stands));
                Answer::Again
            }
            (Body::CodeState(number), None) => {
                let body = match self.brought.stands(from, number) {
                    _ if !self.may_bring(from) => Err(NOT_ALLOWED),
                    Some(stands) => Ok(stands.clone()),
                    None => Err(UNKNOWN),
                };
                let body = body.map_or_else(
                    |code| Body::Refused(Refused { code: code.into(), reason: String::new() }),
                    Body::Code,
                );
                self.node.send(from, on, Message { id: Id::random()?, re: Some(m.id), body }.encode());
                Answer::Again
            }
            (Body::Open | Body::Order(..), None) if on != protocol::COMMAND => Answer::Refused("protocol".into()),
            (Body::Open, None) => {
                let ticket = self.commands.ticket(now, from)?;
                let m = Message { id: Id::random()?, re: Some(m.id), body: Body::Ticket(ticket) };
                self.node.send(from, on, m.encode());
                Answer::Again
            }
            (Body::Order(ticket, Order::Admit(code, secret)), None) if self.commands.punch(now, from, ticket) => {
                self.code_came(now, from, m.id, &code, secret)
            }
            (Body::Order(ticket, order), None) if self.commands.punch(now, from, ticket) => {
                self.order_came(from, m.id, on, order)
            }
            // It was under way for too long, or this device began again.
            (Body::Order(..), None) => Answer::Refused(TARGET_BUSY.into()),
            (Body::Ticket(ticket), Some(re)) => {
                let order = match self.commands.ticket_came(from, re, ticket)? {
                    None => self.carrying.as_mut().map_or(Ok(None), |c| c.ticket_came(now, from, re, ticket))?,
                    order => order,
                };
                if let Some(m) = order {
                    self.node.send(from, on, m.encode());
                }
                Answer::None
            }
            // An answer nobody waits for says nothing.
            (_, Some(_)) => Answer::None,
            (Body::Ok | Body::Refused(_) | Body::Range(_) | Body::Ticket(_) | Body::Code(_), None) => Answer::None,
            (Body::Unknown, None) => Answer::Refused("unsupported".into()),
        };
        self.answer(from, on, m.id, &answer)?;
        if let Some(o) = self.others.get_mut(&from).filter(|_| !matches!(answer, Answer::Again)) {
            if o.answers.len() >= MAX_ANSWERS {
                o.answers.pop_front();
            }
            o.answers.push_back((m.id, answer));
        }
        Ok(())
    }

    /// `to` asks for a range of an image or a file.
    fn range(&mut self, to: DeviceId, re: Id, g: Get) -> Result<Answer, Error> {
        let refused = |word: &str| Ok(Answer::Refused(word.into()));
        let length = usize::try_from(g.length).ok().filter(|l| (1..=MAX_RANGE).contains(l));
        let Some(length) = length else { return refused("length") };
        let copy = self.keeping.range(&g, length);
        if self.off().is_some() && copy.is_none() {
            return refused("off");
        }
        if !self.given.room(to, length, |token| self.node.waits(token)) {
            return refused(BUSY);
        }
        let read = copy.map_or_else(|| self.contents.read(&g.sha256, g.offset, length), |bytes| Ok(Some(bytes)));
        let bytes = match read {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return refused("absent"),
            Err(e) => {
                self.problem(Error::Keep(e));
                return refused("failed");
            }
        };
        let body = Body::Range(Range { sha256: g.sha256, offset: g.offset, bytes });
        let m = Message { id: Id::random()?, re: Some(re), body };
        let token = self.node.send(to, protocol::CONTENT, m.encode());
        self.given.went(to, token, length);
        Ok(Answer::Again)
    }

    /// Does `f` with the fetch that sent the message `re`.
    fn fetched(&mut self, re: Id, f: impl FnOnce(&mut Fetch) -> Result<(), Error>) {
        let Some(at) = self.fetches.iter().position(|f| f.asked(re)) else { return };
        if let Some(fetch) = self.fetches.get_mut(at)
            && let Err(e) = f(fetch)
        {
            self.fetches.swap_remove(at).end(Err(e));
        }
    }

    /// Asks for the content that is due. True when it gave the node
    /// something.
    fn fetch_due(&mut self, now: u64) -> Result<bool, Error> {
        let talking = self.waiting.is_none();
        let may = |o: &Other| talking && o.talks() && o.takes.is_some_and(|t| t.copies);
        let near: Vec<DeviceId> = self.others.iter().filter(|(_, o)| may(o)).map(|(d, _)| *d).collect();
        let mut moved = false;
        let mut at = 0;
        while let Some(f) = self.fetches.get_mut(at) {
            f.hears(|d| self.node.coming(d, protocol::CONTENT));
            match f.step(now, &near)? {
                Step::Ask(to, gets) => {
                    moved = true;
                    for (id, get) in gets {
                        let m = Message { id, re: None, body: Body::Get(get) };
                        self.node.send(to, protocol::CONTENT, m.encode());
                    }
                }
                Step::Wait => {}
                Step::Over(result) => {
                    self.fetches.swap_remove(at).end(result);
                    continue;
                }
            }
            at = at.saturating_add(1);
        }
        Ok(moved)
    }

    fn is_host(&self, device: DeviceId) -> bool {
        self.node.peers().iter().any(|p| p.id == device && p.host)
    }

    /// Whether its settings are those that the group owner signed with the group
    /// state of this device.
    fn has_signed(&self) -> bool {
        self.settings.hash() == self.node.settings_hash()
    }

    /// The host gave the settings of the group. Only those that the group owner
    /// signed with the group state of this device count: one that has another
    /// state by now, or not yet, hears of them again.
    fn settings_came(&mut self, s: Settings) -> Answer {
        if s.hash() != self.node.settings_hash() {
            self.node.log("the settings that came are not of this group state");
            return Answer::Refused(BUSY.into());
        }
        if s.number <= self.settings.number && self.has_signed() {
            return if s == self.settings { Answer::Ok } else { Answer::Refused("older".into()) };
        }
        match self.apply(s) {
            Ok(()) => Answer::Ok,
            Err(e) => {
                // Without an answer the host sends them again.
                self.problem(e);
                Answer::None
            }
        }
    }

    /// The host gave the secret for the local networks.
    fn local_came(&mut self, now: u64, s: &LocalSecret) -> Answer {
        let wall = self.wall_at(now);
        match self.local.take(Time { now, wall }, s, self.node.records()) {
            Ok(true) => {
                self.node.recognizes(&self.local.shared());
                Answer::Ok
            }
            Ok(false) => Answer::Refused("older".into()),
            Err(e) => {
                // Without an answer the host sends it again.
                self.problem(e);
                Answer::None
            }
        }
    }

    fn came(&mut self, now: u64, from: DeviceId, id: Id, take: impl FnOnce(&mut Clip) -> Taken) -> Answer {
        if self.off().is_some() {
            return Answer::Refused("off".into());
        }
        let taken = take(&mut self.clip);
        self.keep();
        match taken {
            Taken::New { met } => {
                self.events.push_back(Event::Arrived(id));
                for (d, o) in &mut self.others {
                    // Whatever this device was giving is no longer current.
                    o.copy = None;
                    // The copy came by a meeting, so the others may not have
                    // it: they meet again.
                    if met && *d != from {
                        o.meet(now);
                    }
                }
                Answer::Ok
            }
            Taken::Have => Answer::Ok,
            Taken::Refused(why) => {
                self.node.log(&format!("a copy of {from:?} is not taken: {}", why.word()));
                Answer::Refused(why.word().into())
            }
        }
    }

    /// `hello` came: a device asks to meet, or answers this one.
    fn hello(
        &mut self,
        now: u64,
        from: DeviceId,
        place: u32,
        message: Id,
        re: Option<Id>,
        h: Hello,
    ) -> Result<(), Error> {
        self.clip.said(from, h.number);
        let wall = self.wall_at(now);
        let mine = match re {
            // The answer says that this device needs nothing of the bus again,
            // and a certificate that was lost comes only from its host.
            None if !self.node.standing().ready => return Ok(()),
            None => {
                let mine = self.mine(now);
                self.say_hello(now, from, Some(message), mine)?;
                mine
            }
            Some(re) => {
                let Some(o) = self.others.get_mut(&from) else { return Ok(()) };
                let Some(at) = o.asked.iter().position(|a| a.message == re) else { return Ok(()) };
                let mine = o.asked.swap_remove(at).mine;
                o.asked.clear();
                o.ask_next = None;
                self.node.settled(&from);
                mine
            }
        };
        let mut says = Says::default();
        if let Some(o) = self.others.get_mut(&from) {
            // On the way a later one overtook it, and what that said holds.
            if place < o.said {
                return Ok(());
            }
            o.said = place;
            let ends = |ms: u64| Off {
                until: (ms > 0).then(|| now.saturating_add(ms)),
                wall: wall.filter(|_| ms > 0).map_or(0, |w| w.saturating_add(ms)),
                by: None,
            };
            let muted = h.muted.map(|s| ends(s.saturating_mul(1_000)));
            let end = |o: Option<Off>| o.map(|o| o.until.unwrap_or(0));
            let same = end(o.muted).zip(end(muted)).is_some_and(|(a, b)| a.abs_diff(b) < 5_000);
            let other = |t: Takes| (t.copies, t.carries) != (h.takes.copies, h.takes.carries);
            let switched = o.takes.is_some_and(other) || (o.muted.is_some() || muted.is_some()) && !same;
            o.muted = muted;
            o.takes = Some(h.takes);
            o.settings = Some(h.settings);
            o.copy_kept = h.copy;
            let about = Some(About {
                version: h.version,
                form: h.form,
                os: h.os.unwrap_or_default(),
                os_version: h.os_version.unwrap_or_default(),
                mac: h.mac,
                key: h.key,
            });
            says = about.as_ref().map(About::says).unwrap_or_default();
            if o.about != about || switched {
                o.about = about;
                self.events.push_back(Event::Devices);
            }
        }
        self.know(now, from);
        self.compare(from, says);
        self.hub_came(now, from, h.hub);
        // The clipboard of a device whose exchange is off is its own.
        if self.off().is_some() || !h.takes.copies {
            return Ok(());
        }
        let meeting = self.clip.meeting(from, mine, h.last);
        let had = self.clip.held().map(|h| h.id);
        let offers = self.clip.met(now, &meeting);
        let has = self.clip.held().map(|h| h.id);
        if has != had {
            // The group's copy is one this device does not get here. The
            // others may not know of it: they meet again.
            self.events.extend(had.map(Event::Ended));
            for (_, o) in self.others.iter_mut().filter(|(d, _)| **d != from) {
                o.meet(now);
            }
        }
        let Some(copy) = has.filter(|_| offers) else { return Ok(()) };
        let secret = self.clip.held().is_some_and(|h| h.secret);
        let given = |o: &Other| (secret && o.has == Some(copy)) || o.copy.as_ref().is_some_and(|c| c.copy == copy);
        if self.others.get(&from).is_some_and(given) {
            return Ok(());
        }
        // A copy passed on gets a number of its own: the other device may
        // have heard of the last one already.
        match self.number() {
            Ok(number) => self.give(now, from, copy, number, true),
            Err(e) => {
                self.problem(e);
                Ok(())
            }
        }
    }

    fn say_hello(&mut self, now: u64, to: DeviceId, re: Option<Id>, mine: Option<Last>) -> Result<(), Error> {
        let id = Id::random()?;
        let left = |o: Off| o.until.map_or(0, |t| t.saturating_sub(now).div_ceil(1_000));
        let muted = self.muted().map(left);
        let o = self.others.entry(to).or_default();
        // A copy on its way to it comes still, so its number is not said yet.
        let number = o.copy.as_ref().map_or(self.clip.number(), |c| c.number.saturating_sub(1));
        if re.is_none() {
            if o.asked.len() >= MAX_ASKED {
                o.asked.remove(0);
            }
            o.asked.push(Asked { message: id, mine });
        }
        let hello = Hello {
            version: self.about.version.clone(),
            form: self.about.form.clone(),
            last: mine,
            number,
            // Those of an earlier group state, or of nobody, are older than any.
            settings: if self.has_signed() { self.settings.number } else { 0 },
            copy: self.says_copy(),
            takes: Takes {
                copies: self.off().is_none(),
                secrets: self.off().is_none() && self.takes.secrets,
                carries: self.takes.carries,
            },
            // What another device would refuse is not said.
            os: Some(self.about.os.clone()).filter(|v| message::os_ok(v)),
            os_version: Some(self.about.os_version.clone()).filter(|v| message::os_version_ok(v)),
            mac: self.about.mac,
            muted,
            hub: self.away.says().cloned(),
            key: self.about.key,
        };
        let m = Message { id, re, body: Body::Hello(Box::new(hello)) };
        self.node.send(to, protocol::CONTROL, m.encode());
        Ok(())
    }

    /// Whether this device has nothing more to say. The host of a closed
    /// group repeats to the others that it is closed.
    fn over(&self) -> bool {
        let stopped = matches!(self.waiting, Some(Waiting::Stopped(_)));
        stopped && self.node.standing().role != Role::HostAfterClosure
    }

    /// Sends what is due to the devices there is a path to. True when it
    /// gave the node something.
    fn due(&mut self, now: u64) -> Result<bool, Error> {
        if self.leaving || self.over() {
            return Ok(false);
        }
        let talking = self.waiting.is_none();
        let mut moved = false;
        let unsent = self.clip.unsent(now);
        let near: Vec<DeviceId> = self.others.iter().filter(|(_, o)| o.near && !o.left).map(|(d, _)| *d).collect();
        for d in near {
            let Some(o) = self.others.get_mut(&d) else { continue };
            // An unsent copy is not sent by itself: a meeting decides on it.
            if unsent && o.copy.as_ref().is_some_and(|c| !c.won) {
                o.meet(now);
            }
            let talking = talking && o.session;
            if o.ask_next.is_some_and(|t| t <= now) {
                let again = o.ask_wait > AGAIN_MS;
                o.ask_next = Some(now.saturating_add(o.ask_wait));
                o.ask_wait = longer(o.ask_wait);
                if again {
                    // No answer: it may miss a message of the bus.
                    self.node.repeat(d);
                }
                if talking {
                    let mine = self.mine(now);
                    self.say_hello(now, d, None, mine)?;
                    moved = true;
                }
            }
            moved |= talking && self.give_local(now, d)?;
            moved |= talking && self.give_settings(now, d)?;
            moved |= talking && self.give_copy(now, d)?;
            moved |= talking && self.send_copy(now, d);
        }
        Ok(moved)
    }

    /// The host gives `to` the secret for the local networks when it does not
    /// have the present one.
    fn give_local(&mut self, now: u64, to: DeviceId) -> Result<bool, Error> {
        let Some(o) = self.others.get_mut(&to) else { return Ok(false) };
        let Some(secret) = self.local.for_device(to) else {
            o.giving = None;
            return Ok(false);
        };
        let Some(message) = Giving::due(&mut o.giving, now, secret.number)? else { return Ok(false) };
        let m = Message { id: message, re: None, body: Body::LocalSecret(secret) };
        self.node.send(to, protocol::CONTROL, m.encode());
        Ok(true)
    }

    /// The host gives `to` the settings of the group when it said that it has
    /// older ones.
    fn give_settings(&mut self, now: u64, to: DeviceId) -> Result<bool, Error> {
        let number = self.settings.number;
        let host = self.node.standing().role == Role::Host;
        let signed = host && self.has_signed();
        let Some(o) = self.others.get_mut(&to) else { return Ok(false) };
        // Those of a change that is not in force yet go to nobody.
        if !host || !signed || o.settings.is_none_or(|has| has >= number) || self.settings.length() > self.settings_room
        {
            o.setting = None;
            return Ok(false);
        }
        let Some(message) = Giving::due(&mut o.setting, now, number)? else { return Ok(false) };
        let m = Message { id: message, re: None, body: Body::Settings(self.settings.clone()) };
        self.node.send(to, protocol::CONTROL, m.encode());
        Ok(true)
    }

    /// Whether `device` said in this meeting what it has.
    pub(super) fn has_met(&self, device: DeviceId) -> bool {
        self.others.get(&device).is_some_and(|o| o.settings.is_some())
    }

    /// The present local secret, for one who takes the group over.
    pub fn present_secret(&self) -> Option<Present> {
        self.local.present()
    }

    /// The copy of the group that `device` keeps, as it said.
    pub(super) fn copy_of(&self, device: DeviceId) -> Option<Edition> {
        self.others.get(&device).and_then(|o| o.copy_kept)
    }

    /// The devices that may keep no copy any more have none, as far as this one
    /// knows: the next word of theirs says it again.
    fn forget_copies(&mut self) {
        let settings = &self.settings;
        let off = self.others.iter_mut().filter(|(d, _)| !settings.lets_keep(**d));
        off.for_each(|(_, o)| (o.copy_kept, o.copying) = (None, None));
        self.known.forget_copies(settings);
    }

    pub(super) fn gives_no_copy(&mut self, to: DeviceId) {
        self.others.get_mut(&to).into_iter().for_each(|o| o.copying = None);
    }

    /// The ID of the message that tells `to` of the copy `edition`, when
    /// one is due.
    pub(super) fn copy_due(&mut self, now: u64, to: DeviceId, edition: Edition) -> Result<Option<Id>, Error> {
        self.others.get_mut(&to).map_or(Ok(None), |o| Giving::due(&mut o.copying, now, edition))
    }

    pub(super) fn push(&mut self, e: Event) {
        self.events.push_back(e);
    }

    /// Sends the copy that goes to `to` when it is due, with its true age.
    fn send_copy(&mut self, now: u64, to: DeviceId) -> bool {
        let Some(o) = self.others.get_mut(&to) else { return false };
        let Some(c) = o.copy.as_mut().filter(|c| c.next <= now) else { return false };
        // A newer copy took its place, or its time is over.
        let held = self.clip.held().filter(|h| h.id == c.copy);
        let Some((h, text)) = held.and_then(|h| h.text.as_ref().map(|text| (h, text))) else {
            o.copy = None;
            return false;
        };
        let (id, number, age, source, secret) = (h.id, c.number, h.age(now) / 1000, h.source, h.secret);
        let body = if secret && !o.takes.is_some_and(|t| t.secrets) {
            Body::SecretMark(SecretMark { id, number, age })
        } else {
            Body::Copy(Copy { id, number, source, age, secret, text: text.clone(), media: h.media.clone() })
        };
        let m = Message { id: c.message, re: None, body };
        let bytes = m.encode();
        let long = bytes.len() / BYTES_A_SECOND;
        let on = if let Body::Copy(c) = &m.body { c.protocol(bytes.len()) } else { protocol::COPY };
        c.token = Some(self.node.send(to, on, bytes));
        let way = u64::try_from(long).unwrap_or(0).saturating_mul(1_000);
        c.next = now.saturating_add(c.wait).saturating_add(way);
        c.wait = longer(c.wait);
        true
    }
}

fn longer(wait: u64) -> u64 {
    wait.saturating_mul(2).clamp(AGAIN_MS, MAX_AGAIN_MS)
}

impl<N: PartialEq> Giving<N> {
    /// The ID of the message that gives what has the `number`, when one is
    /// due. Each has an ID of its own: the answer to an earlier one says that
    /// the device had the earlier thing.
    fn due(giving: &mut Option<Giving<N>>, now: u64, number: N) -> Result<Option<Id>, Error> {
        let wait = match giving {
            Some(g) if g.number == number && g.next > now => return Ok(None),
            Some(g) if g.number == number => longer(g.wait),
            _ => AGAIN_MS,
        };
        let message = Id::random()?;
        *giving = Some(Giving { message, number, next: now.saturating_add(wait), wait });
        Ok(Some(message))
    }
}

impl Other {
    /// Whether messages go to it now.
    fn talks(&self) -> bool {
        self.session && self.near && !self.left
    }

    /// A meeting starts anew: what was on its way is decided by it.
    fn meet(&mut self, now: u64) {
        self.asked.clear();
        self.copy = None;
        self.giving = None;
        self.settings = None;
        self.setting = None;
        self.copy_kept = None;
        self.copying = None;
        self.ask_next = Some(now);
        self.ask_wait = AGAIN_MS;
    }
}
