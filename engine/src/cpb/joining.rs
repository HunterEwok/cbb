// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The processes `join` and `add_device` (docs/bus-joining.md): the new device
//! and the host that lets it in, as their screens see them. What the two say to
//! each other is the core's ([`cbb_core::bus::joining`]).
//!
//! A device that joins runs already, but it is in no group for anybody who asks
//! until the core says that it has all it needs. Then its records stay
//! ([`Begins::stand`]) and the same thread goes on as that of its group. A
//! joining that ends before leaves nothing.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use cbb_api::v1::process_open::{AddDevice, Invite, Join, join::Code};
use cbb_api::v1::process_state::{self as state, ShowCode, State};
use cbb_api::v1::{self as api, response::Result as R};
use cbb_core::bus::DeviceId;
use cbb_core::bus::group::Came;
use cbb_core::bus::joining::{CODE_S, INVITE_MAX_S, INVITE_S, Invite as Invitation, Link, Over, Step};
use cbb_core::bus::mark::Says;
use cbb_core::bus::member::{Event, Member};
use cbb_core::bus::node::Signer;
use cbb_core::names::device_ok;
use zeroize::Zeroizing;

use super::away::agreed;
use super::carried::over as request_over;
use super::content::Shelf;
use super::disk::{Begins, Disk};
use super::lan::Lan;
use super::process::{Doing, Process, random_id, unfit, unknown};
use super::running::{Joins, Running};
use super::{Cpb, Inner, args, bus_error, done, lock, show};
use crate::Answer;
use crate::error;

/// What the host does with a new device.
#[derive(Default)]
pub(super) struct LetsIn {
    /// The core lets a device in for this process: what happens at the door is
    /// about it. Without that the person has given no code yet.
    begun: bool,
    /// The device that waits for the person, and its name.
    asks: Option<(DeviceId, String)>,
    /// It is in the group: it gets what it needs, also without a screen.
    admitted: bool,
    /// An admin brought its code, so the request does not go with the screen.
    of_admin: bool,
    /// It comes with an invitation.
    invited: bool,
    /// The app carries the connection to it, and the person gave the code of this
    /// very device.
    watch: Option<DeviceId>,
}

impl LetsIn {
    /// Whether the person said yes with the code already. Only to the device that
    /// has the key which the code names: anybody may take its name.
    fn agreed(&self, asks: DeviceId) -> bool {
        self.watch == Some(asks)
    }

    /// The answer to a request that an admin brought.
    pub fn of_admin(device: DeviceId, name: String) -> LetsIn {
        LetsIn { begun: true, asks: Some((device, name)), of_admin: true, ..LetsIn::default() }
    }
}

/// This invitation serves nobody any more: the server says so.
fn invite_over() -> api::Error {
    error::failed("join/invite_over", "This invitation is no longer valid. Ask for a new one.")
}

/// Its time passed, by the clock of this device.
fn invite_late() -> api::Error {
    error::failed("join/invite_late", "The time of this invitation is over. Ask for a new one.")
}

/// Asks the person about a new device, whose code the admin `by` brought, which
/// may add devices alone after a yes (`then_alone`).
pub(super) fn question(
    name: &str,
    says: Says,
    by: Option<api::DeviceRef>,
    then_alone: bool,
    fingerprint: String,
) -> State {
    let (key, kind) = (show::key(says.key) as i32, show::kind(says.kind) as i32);
    let (name, accepted_by) = (name.into(), by);
    State::Confirm(state::Confirm { name, key, kind, accepted_by, then_alone, fingerprint, agreed: false })
}

pub(super) fn wrong_digits() -> api::Error {
    let m = "These are not the digits of the new device. Show new digits on it, and type them here.";
    error::failed("join/wrong_digits", m)
}

/// A device that joins.
pub(super) struct New {
    pub running: Arc<Running>,
    /// Has its records stay.
    begins: Begins,
    shelf: Shelf,
    early: Arc<Early>,
    /// It has an invitation.
    invited: bool,
}

/// What happened in the group before the device stood in it, in order; None
/// from then on.
struct Early(Mutex<Option<Vec<Event>>>);

/// The person said no to who came: the one that the invitation was for needs another
/// one, since this one is used.
fn invite_refused() -> api::Error {
    let m = "The device was not let in, and the invitation is no longer valid. Make a new one.";
    error::failed("join/invite_refused", m)
}

fn refused() -> State {
    State::Closed(state::Closed { reason: "refused".into() })
}

/// Whether it is an invitation, whatever is wrong with it.
fn is_invite(line: &str) -> bool {
    !matches!(read_invite(line), Err(e) if e.code == "join/not_invite")
}

/// Reads the text of an invitation, all of it secret.
pub fn read_invite(line: &str) -> Result<Invitation, api::Error> {
    Invitation::read(line, show::wall_ms()).map_err(|e| match bus_error(&e) {
        e if e.code == "join/invite_late" => invite_late(),
        e => e,
    })
}

fn failed(e: api::Error, retry: bool) -> State {
    State::Failed(state::Failed { error: Some(e), retry })
}

fn late(seconds: u32) -> u64 {
    show::wall_ms().saturating_add(u64::from(seconds).saturating_mul(1000))
}

/// No new device reaches this one. The interfaces `strange` are on networks,
/// but on none of the group's.
fn no_network(strange: &[String]) -> api::Error {
    if strange.is_empty() {
        let m =
            "This device is on no local network where others reach it. Connect it to the network of the other device.";
        return error::refused("join/no_network", m);
    }
    let m = "This network is none of the group's, so a new device cannot find this one here.";
    api::Error { details: strange.join(", "), ..error::refused("join/strange_network", m) }
}

/// Why the digits of this new device are of no use, for its person.
fn digits_error(over: Option<Over>) -> api::Error {
    match over {
        None => error::failed("join/digits_wrong", "Other digits were typed on the main device. Show new digits here."),
        Some(Over::Late) => error::failed("join/digits_late", "These digits are over. Show new digits here."),
        Some(_) => error::failed("join/digits_tried", "Wrong digits were typed too often. Show new digits here."),
    }
}

impl Cpb {
    /// What a process of `kind` in place of the process `id` does while it has
    /// no code: `id` does the same. One that ended keeps no place: who
    /// goes on after it begins anew.
    pub(super) fn again(&self, id: &str, kind: &api::process_open::Kind) -> Result<Doing, api::Error> {
        let doing = self.inner.processes.with(
            |p| p.id == id,
            |p| match (&p.doing, kind) {
                (Doing::LetsIn(_), api::process_open::Kind::AddDevice(_)) => Some(Doing::LetsIn(LetsIn::default())),
                (Doing::Carries, api::process_open::Kind::AddDevice(_)) => Some(Doing::Carries),
                (Doing::Joins(_), api::process_open::Kind::Join(_)) => Some(Doing::Joins(None)),
                _ => None,
            },
        );
        doing.flatten().ok_or_else(unknown)
    }

    /// The person may give another code: `e` says why this one began nothing.
    pub(super) fn not_begun(&self, e: api::Error, doing: Doing) -> Answer {
        let p = Process::new(random_id()?, failed(e, true), doing);
        let opened = p.opened();
        self.inner.processes.begin(p);
        opened
    }

    /// This device, which is in no group, joins one.
    pub(super) fn join(&self, j: Join) -> Answer {
        let s = &self.inner;
        let name = if j.name.is_empty() { s.setup.name.clone() } else { j.name };
        if !device_ok(&name) {
            return Err(error::refused("devices/name", "A device cannot have this name."));
        }
        let (mut invited, mut carried) = (false, false);
        let link = match j.code {
            // An invitation is one however it came, also from a camera.
            Some(Code::Qr(line)) if !is_invite(&line) => Some(Zeroizing::new(line)),
            Some(Code::OwnCode(own)) => {
                carried = own.carried;
                None
            }
            Some(Code::Qr(line) | Code::Invite(line)) => {
                let line = Zeroizing::new(line);
                read_invite(&line)?;
                agreed(j.consent)?;
                invited = true;
                Some(line)
            }
            Some(Code::Digits(_)) => {
                let m = "Type the digits of the new device on the main device of the group.";
                return Err(error::refused("join/host_digits", m));
            }
            None => return Err(args("Say how to join.")),
        };
        let _held = lock(&s.processes.making);
        {
            let _alone = s.processes.alone()?;
            s.end_process();
        }
        if s.in_group() {
            return Err(error::refused("group/already", "This device is already in a group."));
        }
        let home = s.place.home()?;
        let disk = Disk::create(&home.dir, &*home.vault)?;
        // Its steps may come before the answer to this call.
        let first = match &link {
            Some(_) => State::Connecting(state::Connecting::default()),
            None => State::Starting(state::Starting {}),
        };
        let id = random_id()?;
        s.processes.begin(Process::new(id.clone(), first, Doing::Joins(None)));
        let begun = s.begin_joining(&id, disk, name, link, (invited, carried)).and_then(|()| s.open());
        if let Err(e) = begun {
            match s.processes.take(|p| p.id == id).map(|p| p.doing) {
                Some(Doing::Joins(Some(new))) => s.stop_joining(new),
                _ => s.leave_door(),
            }
            return Err(e);
        }
        s.processes.with_any(&id, |p| p.opened()).ok_or_else(unknown)?
    }

    /// The person has this new device show other digits.
    pub(super) fn show_digits(&self, process: &str) -> Answer {
        let s = &self.inner;
        let _alone = s.processes.alone()?;
        let find = |p: &Process| p.id == process;
        let running = s.processes.with(find, |p| match (&p.doing, &p.state) {
            (Doing::Joins(Some(new)), State::ShowCode(_)) => Ok(new.running.clone()),
            _ => Err(unfit()),
        });
        let (me, id) = (s.clone(), process.to_owned());
        let shown = running.ok_or_else(unknown)??.ask(move |m, now| {
            let digits = m.show_digits(now)?;
            me.shows(&id, |c| {
                c.digits = digits.to_string();
                (c.expires_ms, c.digits_error) = (late(CODE_S), None);
            });
            Ok(())
        });
        shown?.map_err(|e| bus_error(&e))?;
        done()
    }

    /// What a person has in hand, before the device joins by it.
    pub(super) fn read_invite(&self, invite: String) -> Answer {
        read_invite(&Zeroizing::new(invite))?;
        Ok(R::ProcessReadInvite(api::ProcessReadInviteResult {}))
    }

    /// This host invites a device that is on another network. Without the server
    /// nobody could come, so that opens the door first.
    pub(super) fn invite(&self, i: Invite) -> Answer {
        let s = &self.inner;
        let _held = lock(&s.processes.making);
        {
            let _alone = s.processes.alone()?;
            s.end_process();
        }
        let seconds = if i.expires_s == 0 { INVITE_S } else { i.expires_s.min(INVITE_MAX_S) };
        let secret = s.ask(|m, now, _| m.open_door(now))?.map_err(|e| bus_error(&e))?;
        let tier = s.mail.opens(secret);
        let (me, id) = (s.clone(), random_id()?);
        s.ask(move |m, now, _| {
            let made = tier.and_then(|tier| m.invite(now, seconds, &tier).map_err(|e| bus_error(&e)));
            let line = match made {
                Ok(line) => line,
                Err(e) => {
                    // The door goes, whatever became of it.
                    let closed = m.stop_joining(now);
                    closed.iter().for_each(|()| (me.setup.log)("the invitation came to nothing"));
                    return Err(e);
                }
            };
            *lock(&me.request) = None;
            let shown = ShowCode {
                modules: me.place.qr_rows(&line),
                invite: line.to_string(),
                expires_ms: late(seconds),
                ..Default::default()
            };
            let lets = LetsIn { begun: true, invited: true, ..LetsIn::default() };
            let p = Process::new(id, State::ShowCode(shown), Doing::LetsIn(lets));
            let opened = p.opened();
            me.processes.begin(p);
            opened
        })?
    }

    /// This host lets a new device in.
    pub(super) fn add_device(&self, a: AddDevice) -> Answer {
        let s = &self.inner;
        let _held = lock(&s.processes.making);
        {
            let _alone = s.processes.alone()?;
            s.end_process();
        }
        let seconds = if a.expires_s == 0 { CODE_S } else { a.expires_s.min(CODE_S) };
        let (link, digits) = (Zeroizing::new(a.joiner), Zeroizing::new(a.digits));
        let own = link.is_empty() && digits.is_empty();
        let watch = Link::watch(&link);
        if watch.is_some() && !a.carries {
            let m = "Only the phone that this watch is paired with adds it, when that phone is the main device.";
            return Err(error::refused("join/watch", m));
        }
        let (addrs, strange) = if own { (s.reached(&a.addrs)?, s.place.strange()) } else { Default::default() };
        let (me, id) = (s.clone(), random_id()?);
        // Begun on the thread of the group, so before the first step.
        s.ask(move |m, now, _| {
            let state = if own {
                m.make_code(now, seconds, addrs).map(|line| {
                    let (qr, modules) = (line.to_string(), me.place.qr_rows(&line));
                    State::ShowCode(ShowCode { qr, modules, expires_ms: late(seconds), strange, ..Default::default() })
                })
            } else {
                let came = if link.is_empty() { Came::Digits(&digits) } else { Came::Link(&link) };
                m.take_code(now, seconds, came)
                    .map(|()| State::Connecting(state::Connecting { carried: watch.is_some(), ..Default::default() }))
            };
            // It takes the place of a code that an admin brought.
            let state = state.map_err(|e| bus_error(&e))?;
            *lock(&me.request) = None;
            let p = Process::new(id, state, Doing::LetsIn(LetsIn { begun: true, watch, ..LetsIn::default() }));
            let opened = p.opened();
            me.processes.begin(p);
            opened
        })?
    }

    /// The person decides about the device that asks.
    pub(super) fn decide(&self, process: &str, version: u64, yes: bool) -> Answer {
        let s = &self.inner;
        let _alone = s.processes.alone()?;
        let asks = s.processes.with(
            |p| p.id == process,
            |p| {
                let (Doing::LetsIn(l), State::Confirm(_)) = (&p.doing, &p.state) else { return Err(unfit()) };
                if p.version() != version {
                    let m = "The question this answers has changed: answer the one shown now.";
                    return Err(error::refused("process/stale", m));
                }
                l.asks.clone().map(|asks| (asks, l.invited)).ok_or_else(unfit)
            },
        );
        let ((device, name), invited) = asks.ok_or_else(unknown)??;
        if !yes {
            s.ask(|m, now, _| m.refuse(now))?.map_err(|e| bus_error(&e))?;
            *lock(&s.request) = None;
            s.end(process, if invited { failed(invite_refused(), false) } else { refused() });
            return done();
        }
        let mut hand = s.hand()?;
        let inner = hand.inner.take();
        let (me, id, told) = (s.clone(), process.to_owned(), name.clone());
        let locks = inner.is_some();
        // Whose code it is, with what may open the lock of that one.
        let brought = Arc::new(Mutex::new(None));
        let (of, put) = (s.clone(), brought.clone());
        let begins = move |m: &mut Member<'_>, now: u64, owner: Box<dyn Signer>| {
            let by =
                lock(&of.request).as_mut().filter(|r| locks && r.device == device).map(|r| (r.admin, r.secret.take()));
            *lock(&put) = by.and_then(|(admin, s)| Some((admin, s.or_else(|| m.take_secret(admin))?)));
            m.admit(now, owner, device, &name)
        };
        let brought = s.signed(hand, begins, move |_, _, done| {
            let brought = lock(&brought).take();
            if let Err(e) = done {
                // The person may try again.
                if let (Some((_, s)), Some(r)) = (brought, &mut *lock(&me.request)) {
                    r.secret = Some(s);
                }
                return Err(e);
            }
            *lock(&me.request) = None;
            me.tells(
                |p| p.id == id,
                |p| {
                    let mut carried = false;
                    if let Doing::LetsIn(l) = &mut p.doing {
                        (l.asks, l.admitted) = (None, true);
                        carried = l.watch.is_some();
                    }
                    Some(State::Connecting(state::Connecting { name: told, carried }))
                },
            );
            Ok(brought)
        })?;
        if let (Some(inner), Some((admin, secret))) = (inner, brought) {
            s.locks(&inner, admin, &secret);
        }
        done()
    }
}

impl Inner {
    /// Where a new device reaches this one: where the app says, or the place.
    fn reached(&self, addrs: &[String]) -> Result<Vec<SocketAddr>, api::Error> {
        let lan = self.lan()?;
        let ips = addrs.iter().filter_map(|a| a.parse::<IpAddr>().ok());
        let port = lan.port();
        let mut at: Vec<SocketAddr> = ips.filter_map(|ip| port.map(|p| SocketAddr::new(ip, p))).collect();
        if at.is_empty() {
            at = self.place.reached(&lan);
        }
        if at.is_empty() { Err(no_network(&self.place.strange())) } else { Ok(at) }
    }

    /// Runs the device that joins from `disk`, for the process `id`.
    fn begin_joining(
        self: &Arc<Self>,
        id: &str,
        disk: Disk,
        name: String,
        link: Option<Zeroizing<String>>,
        (invited, carried): (bool, bool),
    ) -> Result<(), api::Error> {
        let begins = disk.begins();
        let mut start = self.place.start(disk)?;
        start.parts.mail = self.mail.carrier(start.door.waker());
        let lan = start.lan.clone().ok_or_else(|| error::bug("engine/lan", "no way over the local network"))?;
        *lock(&self.lan) = Some(lan.clone());
        self.place.runs(true);
        self.exchanges(true);
        let shows = link.is_none() && !carried;
        let addrs = if shows { self.place.reached(&lan) } else { Vec::new() };
        if shows && addrs.is_empty() {
            return Err(no_network(&[]));
        }

        let early = Arc::new(Early(Mutex::new(Some(Vec::new()))));
        let (engine, of, kept) = (Arc::downgrade(self), id.to_owned(), early.clone());
        let told = move |m: &Member<'_>, now: u64, e: Event| {
            if let Some(inner) = engine.upgrade() {
                inner.joins(m, now, e, (&of, invited), &kept);
            }
        };
        let (engine, of, kept) = (Arc::downgrade(self), id.to_owned(), early.clone());
        let broke = move |e: &api::Error| {
            let Some(inner) = engine.upgrade() else { return };
            if lock(&kept.0).is_none() {
                return inner.broke(e);
            }
            (inner.setup.log)(&cbb_core::said!("the joining stopped: {}: {} ({})", e.code, e.message, e.details));
            inner.settle(of.clone(), Some(e.clone()));
        };
        let shelf = Shelf::new(start.content.clone());
        let joins = Joins { name, link, addrs };
        let (told, broke) = (Box::new(told), Box::new(broke));
        let begun =
            Running::begin(start, Some(joins), self.setup.about.clone(), shelf.clone(), self.looks(), told, broke);
        let (running, shown) = begun?;
        let mut new = Some(New { running: Arc::new(running), begins, shelf, early, invited });
        let modules = shown.as_ref().map(|c| self.place.qr_rows(&c.link)).unwrap_or_default();
        self.processes.with_any(id, |p| {
            p.doing = Doing::Joins(new.take());
            // It may be further already.
            if let (Some(c), State::Starting(_)) = (shown, &p.state) {
                p.state = State::ShowCode(ShowCode {
                    qr: c.link.to_string(),
                    digits: c.digits.to_string(),
                    modules,
                    expires_ms: late(CODE_S),
                    ..Default::default()
                });
            }
        });
        if let Some(new) = new {
            // The engine closed meanwhile.
            self.stop_joining(new);
            return Err(error::closed());
        }
        Ok(())
    }

    /// Changes what this new device shows.
    fn shows(&self, id: &str, f: impl FnOnce(&mut ShowCode)) {
        self.tells(
            |p| p.id == id,
            |p| {
                let State::ShowCode(c) = &p.state else { return None };
                let mut c = c.clone();
                f(&mut c);
                Some(State::ShowCode(c))
            },
        );
    }

    /// Something happened on a device that joins, or on one that joined. It runs
    /// on the device's thread.
    fn joins(self: &Arc<Self>, m: &Member<'_>, now: u64, e: Event, (id, invited): (&str, bool), early: &Early) {
        // Its mailbox is how the host answers.
        if invited && matches!(e, Event::Away) {
            self.away_came(m);
        }
        let step = match e {
            Event::Joining(step) => step,
            // The person has no other word of it.
            e @ Event::Problem(_) => return self.told(m, now, e),
            e => {
                let mut kept = lock(&early.0);
                let Some(events) = &mut *kept else {
                    drop(kept);
                    return self.told(m, now, e);
                };
                return events.push(e);
            }
        };
        let end = match step {
            Step::Asks { .. } => return,
            Step::Wrong => return self.shows(id, |c| c.digits_error = Some(digits_error(None))),
            Step::Digits(over) => {
                return self.shows(id, |c| {
                    c.digits.clear();
                    (c.expires_ms, c.digits_error) = (0, Some(digits_error(Some(over))));
                });
            }
            Step::Waits => {
                let me = m.standing().me.filter(|_| invited);
                let waits = me.map_or_else(
                    || State::SentToRoot(state::SentToRoot::default()),
                    |me| State::ShowFingerprint(state::ShowFingerprint { fingerprint: me.fingerprint() }),
                );
                return self.tells(|p| p.id == id, |_| Some(waits));
            }
            Step::In(_) => None,
            Step::Refused => {
                Some(error::refused("join/refused", "The person at the main device did not let this device in."))
            }
            // The server answers, or that it does not is why nobody came.
            Step::Over(Over::Late) if invited => Some(self.mail.link().error.unwrap_or_else(invite_late)),
            Step::Over(Over::Closed) => Some(invite_over()),
            Step::Over(Over::Used) => {
                let m = "Another device used this invitation first. Tell the person who invited you, and ask for a new one.";
                Some(error::failed("join/invite_used", m))
            }
            // Whatever became of the code, this device hears nothing of it.
            Step::Over(Over::Late) => {
                let m = "The main device did not answer. Show a new code on it, then try again.";
                Some(error::failed("join/no_answer", m))
            }
            Step::Over(_) => {
                let m = "The main device is out of reach. Add this device once more.";
                Some(error::failed("join/lost", m))
            }
        };
        self.settle(id.to_owned(), end);
    }

    /// The mailbox has news. A device with an invitation that never reached the server
    /// says why: its person may try again, as nobody used the invitation yet.
    pub(super) fn no_server(self: &Arc<Self>) {
        let link = self.mail.link();
        let Some(e) = link.error.filter(|_| link.never) else { return };
        let id = self.processes.with(|p| matches!(&p.doing, Doing::Joins(Some(new)) if new.invited), |p| p.id.clone());
        id.into_iter().for_each(|id| self.settle(id, Some(e.clone())));
    }

    /// Ends the joining of this device: it is in the group, or it failed by
    /// `error`. The device's thread cannot wait for its own end, so another one
    /// does this.
    fn settle(self: &Arc<Self>, id: String, error: Option<api::Error>) {
        let (me, of) = (self.clone(), id.clone());
        let settles = std::thread::Builder::new().name("cbb-joined".into());
        if let Err(e) = settles.spawn(move || me.settled(&of, error)) {
            (self.setup.log)(&cbb_core::said!("the joining does not end: {}", e));
            self.end(&id, failed(error::bug("engine/thread", e.to_string()), false));
        }
    }

    fn settled(self: &Arc<Self>, id: &str, error: Option<api::Error>) {
        let _held = lock(&self.processes.making);
        let erasing = lock(&self.erasing);
        let new = self.processes.with_any(id, |p| match &mut p.doing {
            Doing::Joins(new) => new.take(),
            _ => None,
        });
        // The person closed it meanwhile, or the engine is closed.
        let Some(new) = new.flatten() else { return };
        let stands = || {
            // Before the record says that it is in, so that a loss of power leaves no
            // device in a group without it.
            self.place.joined();
            new.begins.stand()
        };
        if let Err(e) = error.map_or_else(stands, Err) {
            self.stop_new(new);
            drop(erasing);
            (self.setup.log)(&cbb_core::said!("this device did not join: {}: {} ({})", e.code, e.message, e.details));
            return self.end(id, failed(e, false));
        }
        let New { running, shelf, early, .. } = new;
        *lock(&self.shelf) = Some(shelf);
        *lock(&self.group) = Some(running.clone());
        drop(erasing);
        let me = self.clone();
        let told = self.ask(move |m, now, _| {
            // What comes from now on goes the usual way, after these.
            let events = lock(&early.0).take();
            events.into_iter().flatten().for_each(|e| me.told(m, now, e));
        });
        if told.is_err()
            && let Some(e) = running.broken()
        {
            self.broke(&e);
        }
        self.greet();
        // Err: the state of the process says it.
        let _ = self.came_in(id, "this device joined a group");
    }

    /// Ends a joining that goes on.
    pub(super) fn stop_joining(self: &Arc<Self>, new: New) {
        let _erasing = lock(&self.erasing);
        self.stop_new(new);
    }

    /// Stops the device that joins: its records go with it.
    fn stop_new(&self, new: New) {
        self.way(Lan::close);
        new.running.stop();
        drop(new);
        self.leave_door();
    }

    /// Forgets what the place has for a joining that ended.
    fn leave_door(&self) {
        self.way(Lan::close);
        // Nobody puts anything where nobody looks.
        self.mail.over();
        // Why the last group was over is said still.
        if let Err(e) = self.place.forget_group(self.place.over()) {
            (self.setup.log)(&cbb_core::said!("what a joining left stays: {}: {}", e.code, e.details));
        }
        *lock(&self.lan) = None;
        self.exchanges(false);
    }

    /// The host closes the door, unless the device is in the group: that one
    /// gets what it needs.
    pub(super) fn stop_letting_in(self: &Arc<Self>, l: &LetsIn) {
        if l.admitted || l.of_admin || !l.begun {
            return;
        }
        // Err: the group stopped, and says why.
        if let Ok(Err(e)) = self.ask(|m, now, _| m.stop_joining(now)) {
            let e = bus_error(&e);
            (self.setup.log)(&cbb_core::said!("the door stays open: {}: {} ({})", e.code, e.message, e.details));
        }
    }

    /// The joining of another device got to `step`. It runs on the group's
    /// thread.
    pub(super) fn lets_in(self: &Arc<Self>, m: &Member<'_>, step: Step) {
        if let Step::Asks { device, name, says, by: Some(by) } = step {
            return self.brought(m, device, name, says, by);
        }
        if matches!(step, Step::Over(_) | Step::In(_)) {
            *lock(&self.request) = None;
        }
        let state = |l: &mut LetsIn, was: &State| match step {
            Step::Asks { device, name, says, by: _ } => {
                let fingerprint = if l.invited { device.fingerprint() } else { String::new() };
                let mut asks = question(&name, says, None, false, fingerprint);
                if let State::Confirm(c) = &mut asks {
                    c.agreed = l.agreed(device);
                }
                l.asks = Some((device, name));
                Some(asks)
            }
            // None of the new devices nearby took them. Other digits begin anew.
            Step::Wrong if matches!(was, State::Connecting(_)) => Some(failed(wrong_digits(), true)),
            Step::Over(over) => {
                let e = match over {
                    Over::Late if l.of_admin => request_over(),
                    Over::Late => error::failed("join/late", "No device joined in time. Add the device again."),
                    Over::Unsaved => error::failed(
                        "join/not_saved",
                        "This device could not save the request of the new one. Check its disk, then add the device again.",
                    ),
                    Over::Tried => error::failed("join/tried", "The code was wrong too often. Add the device again."),
                    Over::Lost => {
                        let m =
                            "The device is in the group, but it did not get all it needs. Remove it, and add it again.";
                        error::failed("join/unfinished", m)
                    }
                    Over::Ended => error::group_closed(),
                    Over::Closed | Over::Used => {
                        let m = "The invitation is no longer valid: this device does not use its server any more. Make a new one.";
                        error::failed("join/invite_ended", m)
                    }
                };
                Some(failed(e, false))
            }
            Step::In(id) => {
                let names = self.names(m);
                let (device, group) = (Some(names.device(id)), show::group(m, &names));
                Some(State::Done(state::Done { device, group, ..Default::default() }))
            }
            Step::Wrong | Step::Waits | Step::Digits(_) | Step::Refused => None,
        };
        self.tells(
            |p| matches!(&p.doing, Doing::LetsIn(l) if l.begun),
            |p| {
                let Doing::LetsIn(l) = &mut p.doing else { return None };
                state(l, &p.state)
            },
        );
    }

    /// The group stopped by `e` or is closed, so nobody comes into it.
    pub(super) fn lets_nobody_in(&self, e: &api::Error) {
        *lock(&self.request) = None;
        let adds = |p: &Process| matches!(p.doing, Doing::LetsIn(_) | Doing::Carries);
        let id = self.processes.with(adds, |p| p.id.clone());
        id.into_iter().for_each(|id| self.end(&id, failed(e.clone(), false)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A question about the device `key` that calls itself `name`.
    fn asks(l: &mut LetsIn, key: u8, name: &str) -> bool {
        let device = DeviceId([key; 32]);
        l.asks = Some((device, name.into()));
        l.agreed(device)
    }

    /// The yes that the person gave with the code of their watch is for its key. A
    /// device that only has its name is asked about, and so is every one that came
    /// by another code.
    #[test]
    fn a_yes_is_for_the_watch_of_the_code_alone() {
        let mut watch = LetsIn { begun: true, watch: Some(DeviceId([7; 32])), ..LetsIn::default() };
        assert!(asks(&mut watch, 7, "Apple Watch") && asks(&mut watch, 7, "another name"));
        assert!(!asks(&mut watch, 8, "Apple Watch"));
        let mut other = LetsIn { begun: true, ..LetsIn::default() };
        assert!(!asks(&mut other, 7, "Apple Watch"));
        assert!(!LetsIn::of_admin(DeviceId([7; 32]), "Apple Watch".into()).agreed(DeviceId([7; 32])));
    }
}
