// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The code of a new device over an admin (docs/bus-joining.md, "An admin
//! carries the code"), as the screens see it: `add_device` on the admin, which
//! follows the code to the main device, and `admit_request` on that one, where
//! nobody opened a screen when the code came.

use std::sync::Arc;

use cbb_api::v1::process_open::{AddDevice, AdmitRequest};
use cbb_api::v1::process_state::{self as state, State, carried::Stage};
use cbb_api::v1::{self as api, engine_hello_result::Role, event::Event as E};
use cbb_core::bus::DeviceId;
use cbb_core::bus::carried::{Carried, NotTaken, Stands, Why};
use cbb_core::bus::group::Came;
use cbb_core::bus::locks::AdminSecret;
use cbb_core::bus::mark::Says;
use cbb_core::bus::member::Member;
use zeroize::Zeroizing;

use super::joining::{LetsIn, question};
use super::process::{Doing, Process, random_id};
use super::show::{self, Names};
use super::{Cpb, Inner, bus_error, lock};
use crate::Answer;
use crate::error;

/// On the main device, a new device whose code an admin brought: it waits for
/// the person, who has no screen of it yet.
pub(super) struct Request {
    /// For [`AdmitRequest`]. It lets nobody in by itself.
    id: String,
    pub(super) device: DeviceId,
    pub(super) name: String,
    says: Says,
    pub(super) by: api::DeviceRef,
    pub(super) admin: DeviceId,
    /// The person's yes gives the admin a lock.
    then_alone: bool,
    /// The secret of the admin, when its lock did not open by it: the person who
    /// lets the device in gives the admin another lock.
    pub(super) secret: Option<AdminSecret>,
}

impl Request {
    /// Its notice. Every program that listens sees it, so the code is not here.
    pub fn notice(&self) -> api::Notice {
        let args = [("request", &self.id), ("name", &self.name), ("by", &self.by.name)];
        api::Notice {
            id: format!("asks/{}", self.id),
            kind: "asks_to_join".into(),
            args: args.map(|(k, v)| (k.to_owned(), v.clone())).into(),
            dismissable: false,
        }
    }
}

fn failed(e: api::Error) -> State {
    // The person may give another code, or this one once more.
    State::Failed(state::Failed { error: Some(e), retry: true })
}

/// The device is no admin any more: no other code helps.
fn no_admin() -> State {
    State::Failed(state::Failed { error: Some(error::not_admin()), retry: false })
}

/// How far the code is, for the person at the admin.
fn shown(m: &Member<'_>, names: &Names, c: Carried) -> State {
    let main = m.devices().into_iter().find(|d| d.peer.host).map(|d| names.device(d.peer.id));
    let on =
        |stage: Stage, name: String| State::Carried(state::Carried { main: main.clone(), stage: stage as i32, name });
    let e = match c {
        Carried::Waits => return on(Stage::Waits, String::new()),
        Carried::Goes | Carried::Stands(Stands::Open { wrong: false }) => return on(Stage::Looks, String::new()),
        Carried::Stands(Stands::Asks { name }) => return on(Stage::Asks, name),
        Carried::Stands(Stands::In { name, device }) => {
            let device = Some(api::DeviceRef { id: device.0.to_vec(), name });
            return State::Done(state::Done {
                device,
                group: show::group(m, names),
                admitted_by: main,
                ..Default::default()
            });
        }
        Carried::Stands(Stands::Open { wrong: true }) => super::joining::wrong_digits(),
        Carried::Stands(Stands::Refused) => {
            error::refused("join/main_refused", "The person at the main device did not let the new device in.")
        }
        // The same for whatever the main device met on the way.
        Carried::Stands(Stands::Closed(Why::Late)) => error::failed(
            "join/main_late",
            "The new device was not added in time. Check that it is on the same network as the main device, then add it again.",
        ),
        Carried::Stands(Stands::Closed(Why::Unsaved)) => error::failed(
            "join/main_not_saved",
            "The main device could not save the request. Check its disk, then add the device again.",
        ),
        Carried::Stands(Stands::Closed(Why::Ended)) => {
            error::refused("join/main_ended", "The request was closed on the main device. Add the device again.")
        }
        Carried::Forgotten => error::failed(
            "join/main_restarted",
            "CBB on the main device started again. Look there whether the device was added.",
        ),
        Carried::NotTaken(NotTaken::NotAllowed) => return no_admin(),
        Carried::NotTaken(why) => not_taken(why),
    };
    failed(e)
}

fn not_taken(why: NotTaken) -> api::Error {
    let lost = |reason: String| {
        let m = "The main device did not take the code. Add the device again.";
        api::Error { details: reason, ..error::failed("join/main_failed", m) }
    };
    match why {
        NotTaken::NotAllowed => error::not_admin(),
        NotTaken::Busy => error::refused(
            "join/main_busy",
            "Another device is being added on the main device. Finish that there, then try again.",
        ),
        NotTaken::NoCommand => {
            error::refused("join/main_old", "Update CBB on the main device to add devices from this one.")
        }
        NotTaken::NotCode => error::refused("join/not_code", "This is not a code of CBB."),
        NotTaken::Away => error::failed(
            "join/main_away",
            "The main device was out of reach. Open CBB on it, then add the device again.",
        ),
        NotTaken::Lost => lost("no answer to the code came, and the main device knows of none".into()),
        NotTaken::Failed(reason) => lost(format!("the main device says: {reason}")),
    }
}

impl Cpb {
    /// This admin gives the main device the code of a new one, or waits for the
    /// person to have it.
    pub(super) fn carry(&self, a: AddDevice) -> Answer {
        let s = &self.inner;
        let _held = lock(&s.processes.making);
        {
            let _alone = s.processes.alone()?;
            s.end_process();
        }
        let (link, digits) = (Zeroizing::new(a.joiner), Zeroizing::new(a.digits));
        let fresh = link.is_empty() && digits.is_empty();
        let secret = if fresh { None } else { s.own_secret()? };
        let (me, id) = (s.clone(), random_id()?);
        // Begun on the thread of the group, so before what happens next.
        s.ask(move |m, now, names| {
            let came = if link.is_empty() { Came::Digits(&digits) } else { Came::Link(&link) };
            let carried = if fresh {
                // One that is over shows in the group, or on the new device.
                m.watch_carried(now, true).map(|c| c.filter(|c| !c.is_over()))
            } else {
                m.carry(now, &came, secret).map(|()| Some(Carried::Waits)).inspect_err(|_| {
                    // The one before goes on, and the person may see how.
                    let _ = m.watch_carried(now, true);
                })
            };
            let state = carried.map_err(|e| bus_error(&e))?;
            let state = state.map_or(State::NeedCode(state::NeedCode {}), |c| shown(m, names, c));
            let p = Process::new(id, state, Doing::Carries);
            let opened = p.opened();
            me.processes.begin(p);
            opened
        })?
    }

    /// The person at the main device looks at a new one whose code an admin
    /// brought.
    pub(super) fn admit_request(&self, a: &AdmitRequest) -> Answer {
        let s = &self.inner;
        let _held = lock(&s.processes.making);
        {
            let _alone = s.processes.alone()?;
            s.end_process();
        }
        let id = random_id()?;
        let request = lock(&s.request);
        let r = request.as_ref().filter(|r| r.id == a.request).ok_or_else(over)?;
        let asks = question(&r.name, r.says, Some(r.by.clone()), r.then_alone, String::new());
        let p = Process::new(id, asks, Doing::LetsIn(LetsIn::of_admin(r.device, r.name.clone())));
        let opened = p.opened();
        // While the request is held: its end finds the process.
        s.processes.begin(p);
        opened
    }
}

/// Nobody waits any more for the answer to this request.
pub(super) fn over() -> api::Error {
    error::refused("join/request_over", "This request is over. Add the device again.")
}

impl Inner {
    /// The code this admin gave stands otherwise. It runs on the group's thread.
    pub(super) fn carried(&self, m: &Member<'_>, c: Carried) {
        let state = shown(m, &self.names(m), c);
        self.tells(|p| matches!(p.doing, Doing::Carries), |_| Some(state));
    }

    /// The process of a device that is no admin any more ends: it asks the person
    /// for no code that nobody would take.
    pub(super) fn rights(&self, m: &Member<'_>) {
        if show::role(m) == Role::Member {
            self.tells(|p| matches!(p.doing, Doing::Carries) && !p.ended(), |_| Some(no_admin()));
        }
    }

    /// The person at this admin closed the screen: nobody asks how the code
    /// stands, and one that did not go out is gone.
    pub(super) fn looks_away(self: &Arc<Self>) {
        // Err: the group stopped, and says why.
        if let Ok(Err(e)) = self.ask(|m, now, _| m.watch_carried(now, false)) {
            let e = bus_error(&e);
            (self.setup.log)(&cbb_core::said!("the code goes on: {}: {} ({})", e.code, e.message, e.details));
        }
    }

    /// The new device whose code `admin` brought asks to come in: by the lock of
    /// that admin, or else the person of this main device decides. It runs on the
    /// group's thread.
    pub(super) fn brought(
        self: &Arc<Self>,
        m: &Member<'_>,
        device: DeviceId,
        name: String,
        says: Says,
        admin: DeviceId,
    ) {
        let by = self.names(m).device(admin);
        let id = match random_id() {
            Ok(id) => id,
            Err(e) => {
                (self.setup.log)(&cbb_core::said!("nobody can answer {}: {} ({})", name, e.message, e.details));
                return self.emit(E::EngineBug(e));
            }
        };
        let opens = self.safe().is_ok_and(|s| s.opens_for_admins());
        let then_alone = opens && m.gives_lock(admin);
        let request = Request { id, device, name, says, by, admin, then_alone, secret: None };
        match m.lock_of(admin).filter(|_| opens) {
            Some(lock) => self.unlocks(request, lock.clone()),
            None => self.asks(request),
        }
    }

    /// The person of this main device decides about `request`.
    pub(super) fn asks(&self, request: Request) {
        self.emit(E::GroupNotice(request.notice()));
        *lock(&self.request) = Some(request);
    }
}
