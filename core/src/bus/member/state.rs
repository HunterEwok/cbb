// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the devices of a group know of each other (docs/bus-exchange.md, "The state of
//! a device"): each says what it is and takes when it meets another one
//! and whenever that changes; they agree on the time of the group; and the host
//! gives the settings and the secret of the local networks.

use alloc::format;
use alloc::vec::Vec;

use cpb::device::names::Role;

use super::files::Thing;
use super::send::{Fate, Sending, What};
use super::{About, Event, Member, NOTE_MS, Waiting};
use crate::bus::DeviceId;
use crate::bus::away::Away;
use crate::bus::card::Card;
use crate::bus::content::object;
use crate::bus::error::Error;
use crate::bus::group_time::{Clock, Host, Reading};
use crate::bus::limits::{
    CLOCK_WAIT_MS, RELAY_LOOK_MS, SILENT_MOST_MS, SILENT_TRIES, STATE_AGAIN_MS, STATE_MOST_MS, room_again,
};
use crate::bus::local::{Number, Time};
use crate::bus::mark::{DeviceKind, KeyPlace, Says};
use crate::bus::message::{self, LocalSecret, Object, Request, State, Takes};
use crate::bus::node::{Answer, ExchangeId, Way};
use crate::bus::records::RecordName;
use crate::bus::settings::Settings;
use crate::bus::switch::Off;
use crate::gather;
use crate::mailbox::address::Address;
use crate::mailbox::tiers::Tier;

/// What the host gave that did not go into a record is asked for again after
/// this long, and so is a clock that did not answer.
const AGAIN_MS: u64 = 60_000;
/// The same for a clock that something waits for.
const AGAIN_SOON_MS: u64 = 1_000;

/// This device says its state to another one, until that one answers.
pub(super) struct Meeting {
    /// When it goes, or goes again, and the wait after that.
    next: u64,
    wait: u64,
    tries: u32,
    /// How long it waited for the bus last.
    paused: u64,
    exchange: Option<ExchangeId>,
    /// The other device said its own state since: that may be a later one than
    /// what it answers.
    overtaken: bool,
}

impl Meeting {
    pub fn new(now: u64) -> Meeting {
        Meeting { next: now, wait: STATE_AGAIN_MS, tries: 0, paused: 0, exchange: None, overtaken: false }
    }

    pub fn due(&self) -> u64 {
        self.next
    }
}

impl Member<'_> {
    /// What this device is changed: it says so to everybody.
    pub(in crate::bus) fn meet_all(&mut self, now: u64) {
        let all: Vec<DeviceId> = self.others.keys().copied().collect();
        all.into_iter().for_each(|d| self.meet(now, d));
    }

    /// This device says to `to` what it is, from the beginning.
    pub(in crate::bus) fn meet(&mut self, now: u64, to: DeviceId) {
        let Some(o) = self.others.get_mut(&to) else { return };
        if let Some(x) = o.meeting.replace(Meeting::new(now)).and_then(|m| m.exchange) {
            self.node.stop(now, x);
        }
    }

    /// Says to each device what is due. True when something went out.
    pub(super) fn meet_due(&mut self, now: u64) -> Result<bool, Error> {
        let due =
            |o: &super::Other| (o.near || o.relay) && !o.left && o.meeting.as_ref().is_some_and(|m| m.next <= now);
        let all: Vec<DeviceId> = self.others.iter().filter(|(_, o)| due(o)).map(|(d, _)| *d).collect();
        let talking = self.waiting.is_none();
        let mut moved = false;
        for d in all {
            let Some(o) = self.others.get_mut(&d) else { continue };
            let session = o.session;
            let Some(m) = o.meeting.as_mut() else { continue };
            let again = m.wait > STATE_AGAIN_MS;
            m.next = now.saturating_add(m.wait);
            m.tries = m.tries.saturating_add(1);
            let most = if m.tries < SILENT_TRIES { STATE_MOST_MS } else { SILENT_MOST_MS };
            m.wait = m.wait.saturating_mul(2).min(most);
            let exchange = m.exchange;
            if again {
                // No answer: it may miss a message of the bus.
                self.node.repeat(d);
            }
            if !session || !talking {
                continue;
            }
            moved = true;
            if let Some(x) = exchange {
                match self.node.again(now, d, x, Way::Now) {
                    Ok(_) => continue,
                    Err(e) if e.may_pass() => {
                        self.meet_soon(now, d);
                        continue;
                    }
                    Err(Error::Protocols { .. }) => {}
                    Err(e) => return Err(e),
                }
            }
            let request = Request::State(self.state(now).into());
            let on = (request.protocol(), request.answer());
            let asked = match self.node.ask(now, d, on, &request.encode(), Way::Now) {
                Ok((x, _)) => Some(x),
                Err(e) if e.may_pass() => {
                    self.meet_soon(now, d);
                    None
                }
                Err(e @ Error::Protocols { .. }) => {
                    self.problem(e);
                    None
                }
                Err(e) => return Err(e),
            };
            if let Some(m) = self.others.get_mut(&d).and_then(|o| o.meeting.as_mut()) {
                (m.exchange, m.overtaken) = (asked, false);
            }
        }
        Ok(moved)
    }

    /// The bus did not take the state for `to`: right after a change of the group
    /// the two do not have each other's line yet. It goes in a moment, as if it had
    /// not been tried, and later at the usual times.
    fn meet_soon(&mut self, now: u64, to: DeviceId) {
        let Some(m) = self.others.get_mut(&to).and_then(|o| o.meeting.as_mut()) else { return };
        m.paused = room_again(m.paused);
        if m.paused < STATE_AGAIN_MS {
            (m.next, m.wait) = (now.saturating_add(m.paused), STATE_AGAIN_MS);
        }
    }

    /// What this device says of itself now.
    pub(super) fn state(&self, now: u64) -> State {
        let on = self.off().is_none();
        let host = self.node.standing().role == Role::Host;
        State {
            takes: Takes { copies: on, hidden: on && self.takes.hidden, files: on && self.takes.files, ..self.takes },
            // Those of an earlier group state, or of nobody, are older than any.
            settings: if self.has_signed() { self.settings.number } else { 0 },
            kept: self.settings_object().filter(|_| host),
            muted: self.muted().map(|o| o.until.map_or(0, |t| t.saturating_sub(now).max(1))),
            key: self.about.key,
            form: self.about.form.clone(),
            // What another device would refuse is not said.
            os: Some(self.about.os.clone()).filter(|v| message::os_ok(v)),
            os_version: Some(self.about.os_version.clone()).filter(|v| message::os_version_ok(v)),
            mac: self.about.mac,
            card: self.away.says().cloned(),
            copy: self.says_copy(),
            group: self.copy_object(),
            release: self.release.clone(),
        }
    }

    /// The answer to what this device said of itself. True when it was one.
    pub(super) fn met_by(&mut self, now: u64, from: DeviceId, x: ExchangeId, answer: &Answer) -> Result<bool, Error> {
        let Some(o) = self.others.get_mut(&from) else { return Ok(false) };
        if o.meeting.as_ref().is_none_or(|m| m.exchange != Some(x)) {
            return Ok(false);
        }
        let Answer::Body(body) = answer else {
            // It has no certificate yet: it is asked again when that is due.
            o.meeting.iter_mut().for_each(|m| m.exchange = None);
            return Ok(true);
        };
        match State::decode(body) {
            Ok(s) => {
                let overtaken = o.meeting.take().is_some_and(|m| m.overtaken);
                self.node.settled(&from);
                if !overtaken {
                    self.heard(now, from, s);
                }
            }
            Err(rule) => {
                o.meeting.iter_mut().for_each(|m| m.exchange = None);
                self.node.log(&format!("the state of {from:?} breaks {rule}"));
            }
        }
        Ok(true)
    }

    /// `from` asks for the state of this device in `exchange`, and says its own.
    /// One that a later one overtook on its way says nothing.
    pub(super) fn says(&mut self, now: u64, from: DeviceId, exchange: ExchangeId, s: State) {
        let o = self.others.entry(from).or_default();
        if o.said.is_some_and(|last| exchange < last) {
            return;
        }
        o.said = Some(exchange);
        if let Some(m) = &mut o.meeting {
            m.overtaken = true;
            if m.wait > STATE_MOST_MS {
                // It was silent for long, and is there now.
                (m.next, m.wait, m.tries) = (now, STATE_AGAIN_MS, 0);
            }
        }
        self.heard(now, from, s);
    }

    /// `from` said what it is.
    fn heard(&mut self, now: u64, from: DeviceId, s: State) {
        let wall = self.wall_at(now);
        let o = self.others.entry(from).or_default();
        let muted = s.muted.map(|ms| Off {
            until: (ms > 0).then(|| now.saturating_add(ms)),
            wall: wall.filter(|_| ms > 0).map_or(0, |w| w.saturating_add(ms)),
            by: None,
        });
        let end = |o: Option<Off>| o.map(|o| o.until.unwrap_or(0));
        let same = end(o.muted).zip(end(muted)).is_some_and(|(a, b)| a.abs_diff(b) < 5_000);
        let switched = o.takes != Some(s.takes) || (o.muted.is_some() || muted.is_some()) && !same;
        let first = !core::mem::replace(&mut o.hears, true) || o.takes.is_none();
        let copy = core::mem::replace(&mut o.copy_kept, s.copy) != s.copy;
        (o.muted, o.takes) = (muted, Some(s.takes));
        let about = Some(About {
            version: o.version.clone(),
            form: s.form,
            os: s.os.unwrap_or_default(),
            os_version: s.os_version.unwrap_or_default(),
            mac: s.mac,
            key: s.key,
        });
        let says = about.as_ref().map(About::says).unwrap_or_default();
        if o.about != about || switched || copy {
            o.about = about;
            self.events.push_back(Event::Devices);
        }
        let card = core::mem::replace(&mut o.card, s.card.clone());
        if first {
            self.wake(now, from);
        }
        if first || card != s.card {
            self.know_cards();
        }
        self.know(now, from);
        self.compare(from, says);
        self.release_said(from, s.release);
        let newer = s.settings > self.settings.number || s.settings > 0 && !self.has_signed();
        if let Some(kept) = s.kept.filter(|_| newer && self.is_host(from)) {
            self.want_settings(now, from, s.settings, kept);
        }
        if let Some((edition, object)) = s.copy.zip(s.group).filter(|_| self.is_host(from)) {
            self.want_copy(now, from, edition, object);
        }
    }

    /// What `device` said of its mailbox in this session; None before it said a word.
    pub(in crate::bus) fn said_card(&self, device: DeviceId) -> Option<Option<&Card>> {
        self.others.get(&device).filter(|o| o.hears).map(|o| o.card.as_ref())
    }

    /// The mailboxes of the others, for the bus: as the host has them, and as
    /// each device says itself, which is newer: now, or before the last start. One that
    /// says now that it uses no server has none, whoever else names it: its server may
    /// still count it as connected.
    pub(super) fn know_cards(&mut self) {
        let me = self.node.standing().me;
        let mut cards = gather::map(self.settings.cards.iter().cloned());
        let before = self.known.cards().filter(|(d, _)| self.settings.mark(*d).is_some());
        let now = self.others.iter().filter_map(|(d, o)| Some((*d, o.card.as_ref()?)));
        for (d, said) in before.chain(now) {
            if cards.get(&d).is_none_or(|k| k.number < said.number) {
                cards.insert(d, said.clone());
            }
        }
        cards.retain(|d, _| Some(*d) != me && self.said_card(*d) != Some(None));
        let server = (self.settings.number > 0).then(|| (self.settings.server(), self.settings.changes));
        self.node.cards(cards, server);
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

    /// The settings `s` hold from now on. The error of the record leaves them as
    /// they were.
    pub(super) fn apply(&mut self, now: u64, s: Settings) -> Result<(), Error> {
        let name = RecordName::Settings;
        let kept = s.keep();
        self.node.records().write(name, true, &kept).map_err(|error| Error::Record { name, error })?;
        self.clip.lifetimes(s.copy_ms, s.hidden_ms);
        self.settings = s;
        self.settings_bytes = kept;
        self.know_cards();
        self.forget_copies();
        self.other_server(now);
        self.events.push_back(Event::Settings);
        // The others hear from the host that there are new ones, and the host
        // hears who has them.
        if self.node.standing().role == Role::Host {
            self.meet_all(now);
        } else {
            let hosts: Vec<DeviceId> = self.node.peers().iter().filter(|p| p.host).map(|p| p.id).collect();
            hosts.into_iter().for_each(|d| self.meet(now, d));
        }
        Ok(())
    }

    /// What the others ask the host for to get the settings; None while there
    /// are none. Those of a change that is not in force yet go to nobody.
    fn settings_object(&self) -> Option<Object> {
        (self.settings.number > 0 && self.has_signed()).then(|| object(&self.settings_bytes))
    }

    /// The settings, if they are this content, on the host.
    pub(super) fn settings_as(&self, o: &Object) -> Option<&[u8]> {
        let host = self.node.standing().role == Role::Host;
        self.settings_object().filter(|kept| host && kept == o).map(|_| self.settings_bytes.as_slice())
    }

    fn want_settings(&mut self, now: u64, from: DeviceId, number: u64, kept: Object) {
        let known = |t: &Thing| matches!(t, Thing::Settings(n, _) if *n >= number);
        if usize::try_from(kept.length).is_ok_and(|l| l <= crate::bus::settings::LONGEST) && !self.gets(known) {
            self.get_all(now, from, None, Thing::Settings(number, Some(kept)), 0);
        }
    }

    /// The host gave its settings. Only those that the group owner signed with the
    /// group state of this device count: one that has another state by now, or not
    /// yet, asks again.
    pub(super) fn settings_came(&mut self, now: u64, from: DeviceId, bytes: &[u8]) {
        let taken = Settings::restore(bytes).and_then(|s| {
            if !self.is_host(from) || s.number <= self.settings.number && self.has_signed() {
                return Ok(true);
            }
            let signed = s.hash() == self.node.settings_hash();
            if signed { self.apply(now, s).map(|()| true) } else { Ok(false) }
        });
        match taken {
            Ok(true) => {}
            Ok(false) => {
                self.node.log("the settings that came are not of this group state");
                self.host_again(now, from);
            }
            Err(e) => {
                self.problem(e);
                self.host_again(now, from);
            }
        }
    }

    /// The host is asked again in a while: what it gave is not here.
    pub(in crate::bus) fn host_again(&mut self, now: u64, host: DeviceId) {
        let Some(o) = self.others.get_mut(&host) else { return };
        let Some(m) = &mut o.meeting else {
            o.meeting = Some(Meeting::new(now.saturating_add(AGAIN_MS)));
            return;
        };
        // The answer on its way counts for nothing after what the host said
        // itself, so the question goes anew.
        if core::mem::take(&mut m.overtaken)
            && let Some(x) = m.exchange.take()
        {
            self.node.stop(now, x);
        }
    }

    /// What this device answers about its clock.
    pub(super) fn reading(&self, now: u64) -> Reading {
        let wall = self.wall_at(now).unwrap_or(0);
        Reading { clock: now, group: self.time.at(wall), error: self.time.error(wall), sure: self.time.sure() }
    }

    /// The answer about the clock of `from`, which was asked first at `asked`.
    pub(super) fn clock_came(&mut self, now: u64, from: DeviceId, asked: u64, fate: &Fate) {
        let read = match fate {
            Fate::Answer(Answer::Body(b)) => Reading::decode(b).ok(),
            _ => None,
        };
        let me = self.node.standing().me;
        let host = match () {
            () if self.node.standing().role == Role::Host => Host::Me,
            () if self.is_host(from) => Host::From,
            () => Host::Neither,
        };
        let Some(o) = self.others.get_mut(&from) else { return };
        let Some(r) = read else {
            o.clock_next = now.saturating_add(if o.early.is_empty() { AGAIN_MS } else { AGAIN_SOON_MS });
            return;
        };
        let clock = Clock::new(asked, r.clock);
        o.clock = Some(clock);
        o.clock_next = clock.due();
        let way = now.saturating_sub(asked);
        if let Some((me, wall)) = me.zip(self.wall_at(now))
            && let Some(time) = self.time.compare(wall, (me, from), &r, way, host)
        {
            self.time = time;
            self.keep();
            let ahead = time.ahead();
            self.node
                .log(&format!("the time of the group is {ahead} ms ahead of this device's, by {from:?} in {way} ms"));
        }
        self.clock_known(now, from);
    }

    /// The answer what `from` is: the version of its app. It is asked once in each
    /// of its sessions, since it starts again to have another one.
    pub(super) fn version_came(&mut self, now: u64, from: DeviceId, fate: &Fate) {
        let Some(o) = self.others.get_mut(&from) else { return };
        let Fate::Answer(Answer::Version(version)) = fate else {
            o.version_next = now.saturating_add(AGAIN_MS);
            return;
        };
        o.version_next = u64::MAX;
        if o.version != *version {
            o.version.clone_from(version);
            if let Some(about) = &mut o.about {
                about.version.clone_from(version);
                self.events.push_back(Event::Devices);
            }
        }
    }

    /// Asks the clocks and the versions that are due, and gives the local secret to
    /// whoever has none.
    pub(super) fn ask_around(&mut self, now: u64) {
        if self.waiting.is_some() {
            return;
        }
        let talks = self.others.iter().filter(|(_, o)| o.talks() && o.hears);
        let due = |o: &super::Other| [o.clock_next, o.secret_next, o.version_next].map(|at| at <= now);
        let all: Vec<(DeviceId, [bool; 3])> = talks.map(|(d, o)| (*d, due(o))).collect();
        for (d, [clock, secret, version]) in all {
            if version && !self.sends(d, |w| *w == What::Version) {
                self.send(now, d, What::Version);
            }
            if clock && !self.sends(d, |w| *w == What::Clock) {
                self.send(now, d, What::Clock);
            }
            let given = self.local.for_device(d).filter(|_| secret).map(|s| s.number);
            if let Some(number) = given.filter(|_| !self.sends(d, |w| matches!(w, What::Secret(_)))) {
                self.send(now, d, What::Secret(number));
            }
        }
    }

    /// The way to `d` is another one, or `d` began again: what this device asked
    /// it before gets no answer any more, and what it does not know yet it asks at
    /// once.
    pub(in crate::bus) fn ask_anew(&mut self, now: u64, d: DeviceId) {
        let old = |s: &mut Sending| {
            s.to == d && s.exchange.is_some() && matches!(s.what, What::Clock | What::Version | What::Secret(_))
        };
        let old: Vec<Sending> = self.sendings.extract_if(.., old).collect();
        let Some(o) = self.others.get_mut(&d) else { return };
        o.secret_next = o.secret_next.min(now);
        if o.version_next < u64::MAX {
            o.version_next = now;
        }
        if o.clock.is_none() || old.iter().any(|s| s.what == What::Clock) {
            o.clock_next = now;
        }
        old.into_iter().filter_map(|s| s.exchange).for_each(|x| self.node.stop(now, x));
    }

    /// When [`Member::ask_around`] has something to do.
    pub(super) fn around_due(&self) -> Option<u64> {
        if self.waiting.is_some() {
            return None;
        }
        let of = |(d, o): (&DeviceId, &super::Other)| {
            let secret = self.local.for_device(*d).map(|_| o.secret_next);
            let version = (!self.sends(*d, |w| *w == What::Version)).then_some(o.version_next);
            let clock = (!self.sends(*d, |w| *w == What::Clock)).then_some(o.clock_next);
            let secret = secret.filter(|_| !self.sends(*d, |w| matches!(w, What::Secret(_))));
            clock.into_iter().chain(secret).chain(version).min()
        };
        self.others.iter().filter(|(_, o)| o.talks() && o.hears).filter_map(of).min()
    }

    /// What became of the local secret that went to `to`.
    pub(super) fn secret_came(&mut self, now: u64, to: DeviceId, number: Number, fate: &Fate) {
        if matches!(fate, Fate::Answer(Answer::Body(_))) {
            if self.local.has(to, number) {
                self.note_at.get_or_insert(now.saturating_add(NOTE_MS));
            }
        } else if *fate != Fate::Gone
            && let Some(o) = self.others.get_mut(&to)
        {
            o.secret_next = now.saturating_add(AGAIN_MS);
        }
    }

    /// The host gave the secret for the local networks.
    pub(super) fn local_came(&mut self, now: u64, s: &LocalSecret) -> Result<bool, Error> {
        let wall = self.wall_at(now);
        let taken = self.local.take(Time { now, wall }, s, self.node.records())?;
        if taken {
            self.node.recognizes(&self.local.shared());
        }
        Ok(taken)
    }

    /// The mailbox of this device is open, or is no longer.
    pub(super) fn mailbox(&mut self, now: u64, at: Option<(Address, Tier)>) {
        self.events.push_back(Event::Away);
        let Some((address, tier)) = at else {
            self.look_over = None;
            return;
        };
        let mut away = self.away.clone();
        if away.opened(&address, &tier) {
            if let Err(e) = self.keep_away(away) {
                self.problem(e);
            }
            self.node.mailbox(self.away.card().cloned());
            self.meet_all(now);
        }
        self.look_over = Some(now);
        // The server can be asked now for those that are woken.
        self.sendings.iter_mut().filter(|s| s.call.is_some()).for_each(|s| s.next = now);
    }

    /// Looks for the devices that only a server reaches.
    pub(super) fn look_over_servers(&mut self, now: u64) -> Result<(), Error> {
        if self.look_over.is_some_and(|at| at <= now) {
            self.look_over = Some(now.saturating_add(RELAY_LOOK_MS));
            self.node.look_over_servers(now)?;
        }
        Ok(())
    }

    /// A thing of `from` that waits for its clock came too early at `at`.
    pub(super) fn waited(at: u64, now: u64) -> bool {
        at.saturating_add(CLOCK_WAIT_MS) <= now
    }

    /// The server of the group, as the settings name it, is that of the mailbox;
    /// nothing before the host gave any settings. True when it is another one now.
    pub(super) fn moves_server(&mut self) -> Result<bool, Error> {
        if self.settings.number == 0 { Ok(false) } else { self.away.at(&self.settings.server(), self.settings.changes) }
    }

    /// New settings may name another server: this device opens its mailbox there,
    /// and says where it is once it is open. What still lies in the one before is
    /// lost.
    fn other_server(&mut self, now: u64) {
        let was = self.away.clone();
        match self.moves_server() {
            Ok(false) => return,
            Ok(true) => {}
            Err(e) => return self.problem(e),
        }
        let moved = core::mem::replace(&mut self.away, was);
        // Without the record the next start finds the server in the settings.
        self.note_away(moved);
        self.look_over = None;
        self.node.mailbox(self.away.card().cloned());
        self.meet_all(now);
    }

    /// The same for what goes on without its record too.
    pub(super) fn note_away(&mut self, away: Away) {
        if let Err(e) = self.keep_away(away.clone()) {
            self.problem(e);
            self.away = away;
            self.events.push_back(Event::Away);
        }
    }

    pub(in crate::bus) fn keep_away(&mut self, away: Away) -> Result<(), Error> {
        let name = RecordName::Away;
        self.node.records().write(name, true, &away.keep()).map_err(|error| Error::Record { name, error })?;
        let of =
            |a: &Away| (a.mailbox().map(|(at, secret)| (at.clone(), secret)), a.door().cloned(), a.left().to_vec());
        let same = of(&away) == of(&self.away);
        self.away = away;
        if !same {
            self.events.push_back(Event::Away);
        }
        Ok(())
    }

    /// Whether this device exchanges with nobody any more.
    pub(super) fn over(&self) -> bool {
        matches!(self.waiting, Some(Waiting::Stopped(_))) && self.node.standing().role != Role::HostAfterClosure
    }
}
