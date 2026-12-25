// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! One device of a group: the bus below ([`crate::bus::node`]), CBB's requests
//! and the current copy above it.
//!
//! A device exchanges once it has the certificate of the host in this
//! session. It says to each device it meets what it is and takes. What a person
//! copies goes to everybody once, at that moment, and what they send to one
//! device to that one alone. Whoever is not there finds it in its mailbox, for
//! as long as the thing lives. The bus confirms nothing: a device that has a
//! thing says so.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use cpb::device::names::{RecordKind, Role, StopReason};
use zeroize::Zeroizing;

use crate::bus::DeviceId;
use crate::bus::away::Away;
use crate::bus::card::Card;
use crate::bus::clip::{Came, Clip, Content, Held, Stamp, Taken, Times};
use crate::bus::command::{Commands, End, Order, Outcome, Paste, Set, Switch, What as Pastes};
use crate::bus::content::{Contents, Fetch, Giving, media_ok};
use crate::bus::error::Error;
use crate::bus::group::Meet;
use crate::bus::group_time::{Clock, GroupTime};
use crate::bus::joining::{self, Link};
use crate::bus::limits::{CLOCK_WAIT_MS, CLOCK_WAITING, COMMAND_MS, SESSION_MS};
use crate::bus::local::{DAY_MS, Local, Number, Time};
use crate::bus::mark::{DeviceKind, KeyPlace, Says};
use crate::bus::memory::Memory;
use crate::bus::message::{
    Carries, Code, Do, Id, MAX_HTML, MAX_TEXT, Mac, Made, Object, PROTOCOLS, Purpose, Request, Takes, Text, Took, code,
    code_of,
};
use crate::bus::node::joining::Shown;
use crate::bus::node::{ExchangeId, Happened, Node, Parts, Peer, RequestHandle, Standing};
use crate::bus::records::{RecordError, RecordName, Stored};
use crate::bus::settings::Settings;
use crate::bus::switch::{self, Off, Switches};
use crate::mailbox::address::Address;
use crate::media::{MAX_MEDIA, Manifest};
use crate::refusal;

mod files;
mod send;
mod state;

use files::{Getting, Lent, Offered, Thing};
use send::{Sending, What};
use state::Meeting;

/// What a record did not take is tried again after this long.
const MAX_AGAIN_MS: u64 = 60_000;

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
    /// They go over its server, since there is no straight way.
    pub relay: bool,
    /// It has a mailbox, where a command may wait for it a moment.
    pub mailbox: bool,
    /// What it says of itself; None until it did.
    pub about: Option<About>,
    /// Whether its exchange is off, as it said last.
    pub off: bool,
    /// It is muted, as it said then, and until when.
    pub muted: Option<Off>,
    /// What it carries out for the others, as it said then.
    pub carries: Carries,
    /// It said that it leaves the group: its keys are erased, and only the
    /// host can take it out of the group.
    pub left: bool,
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
    /// A copy of another device is on the clipboard; of a hidden text that this
    /// device does not take, only that there is one.
    Arrived(Id),
    /// The copy ended: its lifetime is over.
    Ended(Id),
    /// The exchange turned on or off on this device, or it was muted or no
    /// longer: see [`Member::off`] and [`Member::muted`].
    Switch,
    /// Another device tells this one to do something. The app carries it out
    /// and says how it ended: [`Member::ordered`].
    Order {
        /// Who.
        from: DeviceId,
        /// By which the app says how it ended.
        request: RequestHandle,
        /// What. A text in it is whole, and files came before it with their
        /// offer.
        order: Order,
    },
    /// Another device offers images or files. The app asks for them
    /// ([`Member::fetch`]), and says whether they arrived
    /// ([`Member::arrived`]).
    Offer {
        /// Who.
        from: DeviceId,
        /// The offer.
        id: Id,
        /// What they are for.
        purpose: Purpose,
        /// Which ones.
        media: Arc<Manifest>,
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
    /// Something did not work and nobody asked for it, so nobody has its
    /// error yet.
    Problem(Error),
}

/// A thing that came before the clock of its sender was known.
struct Early {
    at: u64,
    request: RequestHandle,
    made: Made,
    thing: Thing,
}

#[derive(Default)]
struct Other {
    /// The bus has keys with its session, so it takes messages of this
    /// device.
    session: bool,
    /// The number of that session, or of a later one whose keys are not
    /// made yet.
    boots: u32,
    /// There is a straight path to it now.
    near: bool,
    /// The device itself is at the end of that path.
    proven: bool,
    /// There is none, and its server passes on what is for it now.
    relay: bool,
    /// What it takes; None until it said so.
    takes: Option<Takes>,
    /// It is muted, by the clock of this device.
    muted: Option<Off>,
    /// What it says of itself.
    about: Option<About>,
    /// Where its mailbox is, as it says.
    card: Option<Card>,
    /// This device says to it what it is.
    meeting: Option<Meeting>,
    /// In which of its exchanges it said its state last.
    said: Option<ExchangeId>,
    /// The version of its app, and when it is asked for.
    version: String,
    version_next: u64,
    /// What its clock said, and when it is asked again.
    clock: Option<Clock>,
    clock_next: u64,
    /// What came before that.
    early: Vec<Early>,
    /// When it is given the local secret again.
    secret_next: u64,
    /// It left the group in this session.
    left: bool,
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
    /// The most bytes of files that it takes at once: over a straight way, and
    /// over a server.
    most_files: (u64, u64),
    commands: Commands,
    /// What goes to the others now.
    sendings: Vec<Sending>,
    /// Who the current copy goes to, or went.
    given: BTreeSet<DeviceId>,
    /// Its text and its formatting, when no message holds them.
    long_copy: [Option<Object>; 2],
    /// The copy is longer than the only way to a device takes: how long, and
    /// the most there.
    too_long: Option<(usize, usize)>,
    contents: Box<dyn Contents>,
    /// The long texts, and the files, that others may ask for.
    lent: Vec<Lent>,
    offers: Vec<Offered>,
    /// The contents that others asked for and get now.
    givings: Vec<Giving>,
    /// What this device asks for, and the things it is for.
    fetches: Vec<Fetch>,
    getting: Vec<Getting>,
    number: u64,
    local: Local,
    settings: Settings,
    /// The settings as the host gives them.
    settings_bytes: Zeroizing<Vec<u8>>,
    /// The time of the group.
    time: GroupTime,
    /// When to look again for the devices that only a server reaches, while the
    /// mailbox is open.
    look_over: Option<u64>,
    /// The records of the host that this device has or may have, the one that
    /// goes first at the end.
    hosting: Vec<RecordName>,
    /// On the host, the devices of the group it saw last.
    listed: BTreeSet<DeviceId>,
    /// The device that the last change of the group is about whose records
    /// were not all written.
    pub(super) signed: Option<DeviceId>,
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
    /// Who waits for the others to know it.
    leaves: Vec<(DeviceId, End)>,
}

impl<'m> Member<'m> {
    /// Starts the device from its records. It exchanges nothing before the
    /// host answers.
    pub fn start(
        time: Time,
        memory: &'m mut Memory<'m>,
        mut parts: Parts,
        about: About,
        times: Times,
    ) -> Result<Member<'m>, Error> {
        let records = parts.records.load();
        let records = records.map_err(|error| Error::Record { name: RecordName::Copies, error })?;
        let now = time.now;
        let of = |name| records.iter().find(|(n, _)| *n == name).map(|(_, kept)| kept.as_slice());
        let local = Local::restore(of(RecordName::Local), of(RecordName::Devices))?;
        parts.transport.recognizes(&local.shared());
        memory.says(&about.version);
        let node = Node::start(now, memory, parts, &records, &PROTOCOLS)?;
        let mut member = Member::around(node, local, about, times)?;
        if let Some(kept) = of(RecordName::Copies) {
            member.time = member.clip.restore(kept)?;
        }
        member.away = of(RecordName::Away).map_or(Ok(Away::default()), Away::restore)?;
        member.settings = of(RecordName::Settings).map_or(Ok(Settings::default()), Settings::restore)?;
        if member.settings.number > 0 {
            member.clip.lifetimes(member.settings.copy_ms, member.settings.hidden_ms);
            member.settings_bytes = member.settings.keep();
        }
        member.node.mailbox(member.away.card().cloned());
        member.know_cards();
        member.hosting = [RecordName::GroupCopy, RecordName::Owner].into();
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
        memory: &'m mut Memory<'m>,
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
        memory.says(&about.version);
        let mut node = Node::fresh(memory, parts, &PROTOCOLS)?;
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
            self.meet(now, p.device);
        }
        self.drive(now)?;
        Ok(())
    }

    fn around(node: Node<'m>, local: Local, about: About, times: Times) -> Result<Member<'m>, Error> {
        let me = node.standing().me.ok_or(Error::Broken("device/key"))?;
        let listed = node.hosted().map(|h| h.devices.iter().copied().collect()).unwrap_or_default();
        Ok(Member {
            node,
            clip: Clip::new(me, times)?,
            about,
            others: BTreeMap::new(),
            events: VecDeque::new(),
            waiting: Some(Waiting::Host),
            switches: Switches::default(),
            takes: Takes { copies: true, hidden: true, files: false, carries: Carries::default() },
            most_files: (MAX_MEDIA.unsigned_abs(), MAX_MEDIA.unsigned_abs()),
            commands: Commands::default(),
            contents: Box::new(Nothing),
            sendings: Vec::new(),
            given: BTreeSet::new(),
            long_copy: [None, None],
            too_long: None,
            lent: Vec::new(),
            offers: Vec::new(),
            givings: Vec::new(),
            fetches: Vec::new(),
            getting: Vec::new(),
            number: 0,
            settings_bytes: Zeroizing::default(),
            time: GroupTime::default(),
            look_over: None,
            local,
            settings: Settings::default(),
            hosting: Vec::new(),
            listed,
            signed: None,
            away: Away::default(),
            wall: None,
            local_again: None,
            ending: None,
            note_at: None,
            leaving: false,
            leaves: Vec::new(),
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

    /// The other devices met since the start, and on the host those it did not
    /// meet as well: the person removes one that is lost there.
    pub fn devices(&self) -> Vec<Met> {
        let met = |peer: Peer| {
            let o = self.others.get(&peer.id);
            Met {
                near: o.is_some_and(|o| o.talks() && (o.proven || o.relay)),
                relay: o.is_some_and(|o| o.relay),
                mailbox: o.is_some_and(|o| o.session && !o.left) && self.node.card(peer.id).is_some(),
                about: o.and_then(|o| o.about.clone()),
                off: o.and_then(|o| o.takes).is_some_and(|t| !t.copies),
                muted: o.and_then(|o| o.muted),
                carries: o.and_then(|o| o.takes).map(|t| t.carries).unwrap_or_default(),
                left: o.is_some_and(|o| o.left),
                peer,
            }
        };
        let mut peers = self.node.peers();
        if let Some(hosted) = self.node.hosted() {
            let me = self.node.standing().me;
            let met: BTreeSet<DeviceId> = peers.iter().map(|p| p.id).collect();
            for (id, name) in hosted.devices.iter().zip(&hosted.names) {
                if Some(*id) != me && !met.contains(id) {
                    peers.push(Peer { id: *id, name: name.clone(), host: false, heard: None, boots: 0 });
                }
            }
        }
        peers.into_iter().map(met).collect()
    }

    /// The copy on the clipboard, or what is left of it.
    pub fn current(&self) -> Option<&Held> {
        self.clip.held()
    }

    /// The copy while it lives, a hidden text this device only knows of among
    /// them.
    pub fn shown(&self, now: u64) -> Option<&Held> {
        self.clip.held().filter(|h| h.text.is_some() || self.clip.is_only_known(now))
    }

    /// Whether the copy made here reached nobody. It goes to nobody any more:
    /// the person copies it again.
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

    /// Whether `text` is one of the hidden texts that were here lately, so that
    /// whoever finds it on the clipboard knows what it is.
    pub fn was_hidden(&self, text: &str) -> bool {
        self.clip.was_hidden(text)
    }

    /// The person changed how long a copy and a hidden text live in the group, in
    /// milliseconds; None keeps one, 0 is the default. Only the host may.
    pub fn set_lifetimes(&mut self, now: u64, copy: Option<u64>, hidden: Option<u64>) -> Result<(), Error> {
        self.set(now, self.settings.with_lifetimes(copy, hidden)?)
    }

    /// The person made another device of the group an admin, or took that
    /// back. Only the host may.
    pub fn set_admin(&mut self, now: u64, device: DeviceId, on: bool) -> Result<(), Error> {
        if !self.node.has(device) || self.node.standing().me == Some(device) {
            return Err(Error::Rule { code: "devices/unknown", message: "There is no such device in the group." });
        }
        self.set(now, self.settings.with_admin(device, on)?)
    }

    /// Takes the settings the person made here, and gives them to every
    /// device. The error of the record leaves them as they were.
    fn set(&mut self, now: u64, to: Settings) -> Result<(), Error> {
        if self.node.standing().role != Role::Host {
            return Err(Error::Rule { code: "rights/not_root", message: "Only the main device can do this." });
        }
        self.change(now, to)?;
        self.drive(now)?;
        Ok(())
    }

    /// Notes what `device`, which the person admits now, said of itself at the
    /// door, before the change of the group is signed: a power cut then loses
    /// none of it. Gives the settings of before.
    pub(super) fn note(&mut self, now: u64, device: DeviceId) -> Result<Settings, Error> {
        let before = self.settings.clone();
        let says = self.node.said_by(device);
        let number = before.number.saturating_add(1);
        self.apply(now, Settings { number, ..before.with_says(device, says) })?;
        Ok(before)
    }

    /// Takes back what [`Member::note`] did, for a device that is not in the
    /// group after all. Nobody got those settings yet.
    pub(super) fn forget(&mut self, now: u64, before: Settings) {
        if let Err(e) = self.apply(now, before) {
            self.problem(e);
        }
    }

    /// The number of the secret this device is recognized by on a local
    /// network; None before the host gave it one.
    pub fn local_number(&self) -> Option<Number> {
        self.local.number()
    }

    /// The time of day when this device met another one of its group last,
    /// to the day, and how many days ago that was.
    pub fn met(&self, now: u64) -> Option<(u64, u64)> {
        let (wall, met) = self.wall_at(now).zip(self.local.met())?;
        Some((met, wall.saturating_sub(met) / DAY_MS))
    }

    fn wall_at(&self, now: u64) -> Option<u64> {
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
        if let Some(was) = self.wall_at(now) {
            // Somebody set the clock, which changes nothing for the group.
            let by = i64::try_from(wall.abs_diff(was)).unwrap_or(i64::MAX);
            self.time.date_set(if wall >= was { by } else { by.saturating_neg() });
        }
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

    /// Whether this device takes hidden texts; it does unless told not to. One
    /// that does not hears that there is one.
    pub fn takes_hidden(&mut self, now: u64, takes: bool) {
        self.takes(now, Takes { hidden: takes, ..self.takes });
    }

    /// Whether this device saves files that others send; it does not unless told
    /// to.
    pub fn takes_files(&mut self, now: u64, takes: bool) {
        self.takes(now, Takes { files: takes, ..self.takes });
    }

    /// The most bytes of images or files that this device takes at once: over a
    /// straight way, and over a server.
    pub fn most_files(&mut self, straight: u64, server: u64) {
        self.most_files = (straight, server);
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
        self.node.mailbox(self.away.card().cloned());
        self.own_card(now)?;
        self.meet_all(now);
        if on || self.away.entry().is_none() { Ok(()) } else { self.serve(now, false) }
    }

    /// This device serves the group as a hub from now on, or does not. Its
    /// server has to take the entry ([`Event::Entry`]).
    pub fn serve(&mut self, now: u64, on: bool) -> Result<(), Error> {
        let said = self.away.says().is_some();
        self.away.serve(on, self.node.standing().group)?;
        self.events.push_back(if on { Event::Entry } else { Event::Away });
        if said {
            self.meet_all(now);
        }
        Ok(())
    }

    /// The server of this hub is at `address` and takes the entry with the
    /// hash `entry`: the others hear of it. An older entry says nothing.
    pub fn serving(&mut self, now: u64, address: Address, entry: [u8; 32]) {
        if self.away.serving(address, entry) {
            self.events.push_back(Event::Away);
            self.meet_all(now);
        }
    }

    /// Another device turns the way over the internet off here.
    fn internet_came(&mut self, now: u64, from: DeviceId) -> Outcome {
        self.node.log(&format!("{from:?} turns the way over the internet off"));
        match self.internet(now, false) {
            Ok(()) => Outcome::Done,
            Err(e) => {
                let reason = format!("{e}");
                self.problem(e);
                Outcome::Refused { word: String::new(), reason }
            }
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
            self.meet_all(now);
        }
    }

    fn switched(&mut self, now: u64, to: Switches) {
        let was = core::mem::replace(&mut self.switches, to);
        let changed = was.off.is_some() != to.off.is_some() || was.muted != to.muted;
        self.events.push_back(Event::Switch);
        if to.muted.is_some() || to.off.is_some() {
            // What nobody has yet goes to nobody.
            self.clip.stays();
        }
        if changed {
            self.meet_all(now);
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
    pub fn command(&mut self, now: u64, to: DeviceId, mut order: Order, end: End) -> Result<(), Error> {
        if let Order::Paste(Paste { what: Pastes::Text(text), .. }) = &mut order
            && let Text::Here(t) = text
            && let Some(o) = self.long(now, Some(to), t, 0)
        {
            *text = Text::Object(o);
        }
        self.send_do(now, to, order, end);
        self.drive(now)?;
        Ok(())
    }

    /// This device leaves the group: it says so to every device that a message
    /// or a unit reaches now, and takes and gives nothing more. `end` is asked
    /// for each of them; what it gives hears that the device knows it, or finds
    /// it in its mailbox. The app then ends the member and erases its records.
    pub fn leave(&mut self, now: u64, mut end: impl FnMut(DeviceId) -> End) -> Result<(), Error> {
        let hears = |d: &DeviceId, o: &Other| o.talks() || (o.session && !o.left && self.node.card(*d).is_some());
        let all: Vec<DeviceId> = self.others.iter().filter(|(d, o)| hears(d, o)).map(|(d, _)| *d).collect();
        self.sendings.clear();
        for d in all {
            self.leaves.push((d, end(d)));
            self.send(now, d, What::Leave);
        }
        self.leaving = true;
        self.drive(now)?;
        Ok(())
    }

    /// How the command `request` of another device ended: [`Event::Order`].
    pub fn ordered(&mut self, now: u64, request: RequestHandle, outcome: &Outcome) -> Result<(), Error> {
        self.ended(now, request, outcome);
        self.drive(now)?;
        Ok(())
    }

    /// The answer to a command says how it ended.
    fn ended(&mut self, now: u64, request: RequestHandle, outcome: &Outcome) {
        if !self.commands.done(request) {
            return;
        }
        match outcome.code() {
            None => self.node.reply(now, request, &[]),
            Some((code, reason)) => self.node.fail(now, request, code, reason),
        }
    }

    /// The app did not say how a command ended in all the time that the other
    /// device waits.
    fn commands_late(&mut self, now: u64) {
        while let Some(r) = self.commands.late(now) {
            self.node.fail(now, r, Code::OUTCOME_UNKNOWN, "nothing says how it ended");
        }
    }

    /// Another device turns something off or on here.
    /// None for what the app does.
    fn set_came(&mut self, now: u64, from: DeviceId, s: Set) -> Option<Outcome> {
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
            Switch::Internet if !s.on => return Some(self.internet_came(now, from)),
            Switch::Paste | Switch::Actions | Switch::Internet | Switch::Hub => return None,
        };
        self.node.log(&format!("{from:?} turns {:?} {}", s.switch, if s.on { "on" } else { "off" }));
        Some(match self.switch(now, to) {
            Ok(()) => Outcome::Done,
            Err(e) => {
                let reason = format!("{e}");
                self.problem(e);
                Outcome::Refused { word: String::new(), reason }
            }
        })
    }

    /// The next thing that happened.
    pub fn event(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    /// The person copied `c` here. It is on this device's clipboard at once, and
    /// a text goes to every device of the group, once: whoever is not there finds
    /// it in its mailbox, or does not get it. Images and files stay here until
    /// the person sends them to a device ([`Member::send_files`]).
    ///
    /// [`Error::OverLimit`] says that the copy is here and went nowhere: the only
    /// way to the others is over a server that does not take so much.
    pub fn copy(&mut self, now: u64, c: Content) -> Result<Id, Error> {
        if c.media.as_ref().is_some_and(|m| !media_ok(m)) {
            return Err(Error::Unsaved);
        }
        if c.text.len() > MAX_TEXT {
            return Err(Error::TooLong { length: c.text.len(), limit: MAX_TEXT });
        }
        let html = c.html.filter(|h| !h.is_empty() && h.len() <= MAX_HTML);
        let id = Id::random()?;
        let group = self.time.at(self.wall_at(now).unwrap_or(0));
        self.clip.copy(now, group, id, Content { html, ..c });
        if self.off().is_some() || self.muted().is_some() {
            self.clip.stays();
        }
        self.keep();
        self.given.clear();
        self.long_copy = [None, None];
        self.too_long = None;
        let texts = self.clip.held().filter(|h| !h.stays()).map(|h| (h.text.clone(), h.html.clone()));
        if let Some((Some(text), html)) = texts {
            self.long_copy[0] = self.long(now, None, &text, 0);
            let beside = if self.long_copy[0].is_some() { 0 } else { text.len() };
            self.long_copy[1] = html.and_then(|h| self.long(now, None, &h, beside));
        }
        self.drive(now)?;
        match self.too_long {
            Some((length, limit)) if self.clip.unsent(now) => Err(Error::OverLimit { length, limit }),
            _ => Ok(id),
        }
    }

    /// The copy made here goes to the devices that did not get it yet, also to
    /// one that this device meets a moment later.
    fn give(&mut self, now: u64) {
        let held = self.clip.held().filter(|h| !h.stays() && h.text.is_some() && h.here(now) < SESSION_MS);
        let me = self.node.standing().me;
        let Some(id) = held.filter(|h| Some(h.source) == me).map(|h| h.id) else { return };
        let takes = |o: &Other| !o.left && o.takes.is_none_or(|t| t.copies);
        let to = self.others.iter().filter(|(d, o)| takes(o) && !self.given.contains(d)).map(|(d, _)| *d);
        for d in to.collect::<Vec<_>>() {
            self.given.insert(d);
            self.send(now, d, What::Copy(id));
        }
    }

    /// Where the images and files are that this device gives to others.
    pub fn gives(&mut self, contents: Box<dyn Contents>) {
        self.contents = contents;
    }

    /// Writes what the device keeps of the copies. Without it a copy could
    /// come back after the next start, no more, so the exchange goes on and
    /// the error goes to the app.
    fn keep(&mut self) {
        let kept = self.clip.kept(&self.time);
        let name = RecordName::Copies;
        if let Err(error) = self.node.records().write(name, false, &kept) {
            self.problem(Error::Record { name, error });
        }
    }

    pub(super) fn problem(&mut self, e: Error) {
        self.node.log(&format!("{e}"));
        self.events.push_back(Event::Problem(e));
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
            while let Some(d) = self.node.data() {
                moved = true;
                self.data_came(now, d);
            }
            self.look(now)?;
            self.look_over_servers(now)?;
            self.turn_on_when_due(now);
            self.local_secret(now);
            self.is_in();
            self.hubs(now);
            self.end(now);
            self.commands_late(now);
            self.too_early(now);
            if self.clip.tick(now)
                && let Some(h) = self.clip.held()
            {
                self.events.push_back(Event::Ended(h.id));
            }
            if !self.leaving && !self.over() {
                self.give(now);
                self.ask_around(now);
                moved |= self.meet_due(now)?;
                moved |= self.files_due(now)?;
            }
            moved |= self.send_due(now)?;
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

    fn deadline(&self, now: u64, bus: Option<u64>) -> Option<u64> {
        let stopped = matches!(self.waiting, Some(Waiting::Stopped(_)));
        let quiet = self.over() || self.leaving;
        let others = self.others.values().filter(|o| !quiet && (o.near || o.relay) && !o.left);
        let meetings = others.filter_map(|o| o.meeting.as_ref().map(Meeting::due));
        let early = self.others.values().flat_map(|o| &o.early).map(|e| e.at.saturating_add(CLOCK_WAIT_MS));
        let unsent = self.clip.unsent_at().filter(|t| *t > now);
        let ends = [self.switches.off, self.switches.muted].map(|o| o.and_then(|o| o.until));
        // After a failure nothing of it is done before it is tried again.
        let local = self.local_again.or_else(|| self.local.deadline().into_iter().chain(self.note_at).min());
        let local = local.filter(|_| !stopped);
        let ending = self.ending.map(|(at, _)| at);
        let busy = [self.around_due(), self.files_next(), self.look_over].into_iter().flatten().filter(|_| !quiet);
        meetings
            .chain(early)
            .chain(ending)
            .chain(busy)
            .chain(bus)
            .chain(self.sendings_due())
            .chain(self.clip.deadline())
            .chain(unsent)
            .chain(ends.into_iter().flatten())
            .chain(self.commands.deadline())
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
            let hosted = self.node.hosted().filter(|h| self.local.state() != Some(h.state)).cloned();
            if let Some(h) = hosted {
                let me = standing.me.ok_or(Error::Broken("device/key"))?;
                if let Some(s) = self.settings.hosted(h.state.0, &h.devices, me, self.about.says()) {
                    self.apply(t.now, s)?;
                }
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
        let meets = self.others.values().any(|o| o.near && o.proven);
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

    /// Looks who is there: a path that came is a meeting, and what the bus sent
    /// while there was none goes first.
    fn look(&mut self, now: u64) -> Result<(), Error> {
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
        let mut meets = BTreeSet::new();
        for p in self.node.peers() {
            let o = self.others.entry(p.id).or_default();
            if o.boots != p.boots {
                // It began again: the keys made with it are gone.
                o.begins(p.boots);
                meets.insert(p.id);
            }
        }
        let mut ways = BTreeSet::new();
        for (d, o) in &mut self.others {
            let near = reached.contains_key(d);
            let proven = reached.get(d).is_some_and(|p| *p);
            let relay = !near && self.node.over_server(*d);
            if (near, proven, relay) == (o.near, o.proven, o.relay) {
                continue;
            }
            if o.session {
                self.events.push_back(Event::Devices);
            }
            let same = (near, relay) == (o.near, o.relay);
            (o.near, o.proven, o.relay) = (near, proven, relay);
            if !same {
                ways.insert(*d);
            }
        }
        for d in meets.union(&ways) {
            self.meet(now, *d);
            self.wake(now, *d);
        }
        for d in ways {
            if self.others.get(&d).is_some_and(|o| o.near || o.relay) {
                self.node.repeat(d);
            }
        }
        Ok(())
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
                self.meet_all(now);
                let all: Vec<DeviceId> = self.others.keys().copied().collect();
                all.into_iter().for_each(|d| self.wake(now, d));
            }
            Happened::Began => {
                self.others.values_mut().for_each(|o| {
                    o.session = false;
                    o.clock = None;
                });
                self.meet_all(now);
            }
            Happened::Session(d) => {
                let boots = self.node.peers().iter().find(|p| p.id == d).map(|p| p.boots);
                let o = self.others.entry(d).or_default();
                let left = o.left && boots.is_none_or(|b| b == o.boots);
                o.begins(boots.unwrap_or(o.boots));
                (o.session, o.left) = (true, left);
                self.meet(now, d);
                self.wake(now, d);
                self.events.push_back(Event::Devices);
            }
            // The keys this device had with it are gone there.
            Happened::Later(d) => {
                if self.others.get(&d).is_some_and(|o| (o.near || o.relay) && o.meeting.is_none()) {
                    self.meet(now, d);
                }
            }
            Happened::Joining(step) => self.events.push_back(Event::Joining(step)),
            Happened::Name(..) => self.events.push_back(Event::Devices),
            Happened::Stopped(reason) => {
                self.waiting = Some(Waiting::Stopped(reason));
                self.node.turn_off();
                self.events.push_back(Event::Standing);
                if matches!(reason, StopReason::Removed | StopReason::GroupClosed) {
                    self.ending = Some((now, reason));
                }
            }
            Happened::Request { from, request, exchange, protocol, body } => {
                self.request_came(now, from, (request, exchange), protocol, &body);
            }
            Happened::Notice { from, body } => match Took::decode(&body) {
                Ok(t) => self.took(now, from, &t),
                Err(rule) => self.node.log(&format!("a notification of {from:?} breaks {rule}")),
            },
            Happened::ContentOver { with, transfer, mine } => self.content_over(with, transfer, mine),
            Happened::Answered { from, exchange, answer } => {
                // An answer nobody waits for says nothing.
                let _ = self.met_by(now, from, exchange, &answer)?
                    || self.answered(now, exchange, &answer)
                    || self.given_came(now, exchange, &answer);
            }
            Happened::Posted(token, how) => self.posted(now, token, how),
            Happened::Mailbox(at) => self.mailbox(now, at)?,
        }
        Ok(())
    }

    fn is_host(&self, device: DeviceId) -> bool {
        self.node.peers().iter().any(|p| p.id == device && p.host)
    }

    /// `from` asks for something.
    fn request_came(
        &mut self,
        now: u64,
        from: DeviceId,
        (request, exchange): (RequestHandle, ExchangeId),
        on: u16,
        body: &[u8],
    ) {
        let asked = match Request::decode(on, body) {
            Ok(asked) => asked,
            Err(rule) => {
                self.node.log(&format!("a request of {from:?} on {on:#06x} breaks {rule}"));
                return self.node.fail(now, request, rule.code(), &format!("{rule}"));
            }
        };
        if self.leaving {
            return self.node.fail(now, request, Code::NOT_ALLOWED, "the device leaves the group");
        }
        self.others.entry(from).or_default();
        match asked {
            Request::State(s) => {
                self.says(now, from, exchange, *s);
                // The answer says that this device needs nothing of the bus
                // again, and a certificate that was lost comes only from its
                // host.
                if self.node.standing().ready {
                    let state = self.state(now).encode();
                    self.node.reply(now, request, &state);
                } else {
                    self.node.fail(now, request, Code::BUSY, "no certificate of the host yet");
                }
            }
            Request::Clock => {
                let reading = self.reading(now).encode();
                self.node.reply(now, request, &reading);
            }
            Request::Copy(_) if self.off().is_some() => {
                self.node.fail(now, request, code::OFF, "the exchange is off");
            }
            Request::Offer(o) if o.purpose == Purpose::Files && self.off().is_some() => {
                self.node.fail(now, request, code::OFF, "the exchange is off");
            }
            Request::Offer(o) if o.purpose == Purpose::Files && !self.takes.files => {
                self.node.fail(now, request, code_of(refusal::NO_FILES), "the device saves no files");
            }
            Request::Copy(c) => self.aged(now, from, request, c.made, Thing::Copy(c)),
            Request::Offer(o) => self.aged(now, from, request, o.made, Thing::Offer(o)),
            Request::Do(d) => self.aged(now, from, request, d.made, Thing::Do(d)),
            Request::Get(g) => self.get(now, from, request, &g),
            Request::Done(id, how) => {
                self.arrived_there(now, from, id, how);
                self.done(now, Some(request));
            }
            Request::LocalSecret(_) if !self.is_host(from) => {
                self.node.log(&format!("what only the host gives came of {from:?}: not taken"));
                self.node.fail(now, request, Code::NOT_ALLOWED, "only the host gives it");
            }
            Request::LocalSecret(s) => match self.local_came(now, &s) {
                Ok(true) => self.done(now, Some(request)),
                Ok(false) => self.node.fail(now, request, code::OLDER, "the device has a newer one"),
                Err(e) => {
                    self.problem(e);
                    self.node.fail(now, request, Code::EXECUTION_FAILED, "the record was not written");
                }
            },
            Request::Leave if self.is_host(from) => {
                self.node.fail(now, request, Code::NOT_ALLOWED, "the host does not leave its group");
            }
            Request::Leave => {
                self.node.log(&format!("{from:?} left the group"));
                self.done(now, Some(request));
                if let Some(o) = self.others.get_mut(&from) {
                    o.left = true;
                }
                self.hub_came(now, from, None);
                self.events.push_back(Event::Devices);
            }
        }
    }

    /// `thing`, which was `made` so long ago, is done once this device knows how
    /// long it was on its way.
    fn aged(&mut self, now: u64, from: DeviceId, request: RequestHandle, made: Made, thing: Thing) {
        let Some(o) = self.others.get_mut(&from) else { return };
        match o.clock {
            Some(clock) => {
                let age = made.age.saturating_add(clock.way(now, made.clock));
                self.came(now, from, request, thing, age);
            }
            None if o.early.len() < CLOCK_WAITING => {
                o.early.push(Early { at: now, request, made, thing });
                o.clock_next = o.clock_next.min(now);
            }
            None => self.node.fail(now, request, Code::BUSY, "too much came before the clock was known"),
        }
    }

    /// The clock of `from` is known: what waited for it is done.
    pub(super) fn clock_known(&mut self, now: u64, from: DeviceId) {
        let early = self.others.get_mut(&from).map(|o| core::mem::take(&mut o.early)).unwrap_or_default();
        early.into_iter().for_each(|e| self.aged(now, from, e.request, e.made, e.thing));
    }

    /// Gives up what waited for a clock too long.
    fn too_early(&mut self, now: u64) {
        let mut late = Vec::new();
        for (d, o) in &mut self.others {
            late.extend(o.early.extract_if(.., |e| Member::waited(e.at, now)).map(|e| (*d, e.request)));
        }
        for (d, request) in late {
            self.node.log(&format!("a thing of {d:?} is dropped: its clock did not answer, so its age is not known"));
            self.node.fail(now, request, code::LATE, "the clock of the sender did not answer");
        }
    }

    /// `thing` of `from`, which is `age` old, is here, maybe without the contents
    /// it names.
    fn came(&mut self, now: u64, from: DeviceId, request: RequestHandle, thing: Thing, age: u64) {
        if matches!(thing, Thing::Do(_)) {
            if age > COMMAND_MS {
                self.node.log(&format!("a command of {from:?} is {age} ms old: not begun"));
                return self.node.fail(now, request, code::LATE, "it was under way for too long");
            }
            if !self.commands.begin(now, request) {
                return self.node.fail(now, request, Code::BUSY, "too many commands at once");
            }
        }
        self.get_all(now, from, Some(request), thing, age);
    }

    /// `thing` of `from`, which is `age` old, is here with all its contents.
    fn is_here(&mut self, now: u64, from: DeviceId, request: Option<RequestHandle>, thing: Thing, age: u64) {
        match thing {
            Thing::Copy(c) => self.copy_came(now, from, request, c, age),
            Thing::Offer(o) => {
                let taken = self.offer_came(from, o);
                let Some(r) = request else { return };
                match taken {
                    Ok(()) => self.node.reply(now, r, &[]),
                    Err((code, cause)) => self.node.fail(now, r, code, cause),
                }
            }
            Thing::Do(Do { order, .. }) => {
                let Some(request) = request else { return };
                let done = if let Order::Set(s) = &order { self.set_came(now, from, *s) } else { None };
                match done {
                    Some(outcome) => self.ended(now, request, &outcome),
                    None => self.events.push_back(Event::Order { from, request, order }),
                }
            }
            Thing::Settings(..) => {}
        }
    }

    fn copy_came(
        &mut self,
        now: u64,
        from: DeviceId,
        request: Option<RequestHandle>,
        c: crate::bus::message::Copy,
        age: u64,
    ) {
        let whole = |t: Option<Text>| match t {
            Some(Text::Here(t)) => Some(t),
            _ => None,
        };
        let stamp = Stamp { time: c.stamp, id: c.id };
        let came = Came { stamp, source: from, age, hidden: c.hidden, text: whole(c.text), html: whole(c.html) };
        let group = self.wall_at(now).filter(|_| self.time.sure()).map(|wall| self.time.at(wall));
        let taken = if self.off().is_some() { Taken::Refused(code::OFF) } else { self.clip.take(now, group, came) };
        match taken {
            Taken::New => {
                self.keep();
                self.events.push_back(Event::Arrived(c.id));
                self.done(now, request);
            }
            Taken::Known => {
                if self.clip.held().is_none_or(|h| h.id != c.id) {
                    self.node.log(&format!("a copy of {from:?} is older than the one here"));
                }
                self.done(now, request);
            }
            Taken::Refused(why) => {
                self.node.log(&format!("a copy of {from:?} is not taken: {why:?}"));
                if let Some(r) = request {
                    self.node.fail(now, r, why, "the copy is not taken");
                }
            }
        }
    }
}

impl Other {
    /// Whether messages go to it now.
    fn talks(&self) -> bool {
        self.session && (self.near || self.relay) && !self.left
    }

    /// It has a new session, or this device has: what it said before counts no
    /// more, but for what it is.
    fn begins(&mut self, boots: u32) {
        self.boots = boots;
        (self.session, self.left) = (false, false);
        (self.clock, self.clock_next, self.version_next, self.secret_next) = (None, 0, 0, 0);
    }
}
