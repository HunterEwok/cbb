// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The processes of the app API (docs/api.md, "Processes"). One is open at a
//! time, the making of a group: the group is whole before the person sees its
//! recovery key, and stays once they kept it or went without
//! ([`Disk::stand`]).
//!
//! Whoever knows the ID of a process sees its recovery key, so the ID is
//! random, and only the state a process ended in goes to every listener.

use std::sync::{Condvar, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_state::{self as state, State};
use cbb_api::v1::{self as api, event::Event as E, response::Result as R};
use cbb_core::bus::group::{self, Recovery};
use cbb_core::bus::node::Signer as _;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::records::{RecordName, Records as _};
use cbb_core::bus::transport::Nowhere;
use cbb_core::bytes::hex;
use cbb_core::sheet;

use super::disk::{Disk, Shared, unsaved};
use super::owner::Safe;
use super::running::parts;
use super::{Cpb, Place, args, bus_error, done, lock, show};
use crate::Answer;
use crate::error;

/// A group that is made and does not stand yet.
struct Begun {
    disk: Disk,
    safe: Safe,
    recovery: Recovery,
}

impl Begun {
    /// Has the group stay. After an error it is begun still.
    fn stand(&mut self, unkept: bool) -> Result<(), api::Error> {
        self.safe.set_unkept(unkept);
        let kept = self.disk.write(RecordName::Owner, true, &self.safe.record()?);
        kept.map_err(|e| unsaved(format!("the keys of the group owner: {e}")))?;
        self.disk.stand()
    }

    fn sheet(&self, place: &dyn Place) -> State {
        let Recovery { seed, mark } = &self.recovery;
        let text = sheet::text(seed).lines().map(str::to_owned).collect();
        let qr = sheet::qr(seed, mark);
        State::ShowRecovery(state::ShowRecovery { text, modules: place.qr_rows(&qr), qr })
    }
}

struct Process {
    id: String,
    version: u64,
    state: State,
    /// None while an answer is carried out, and at the end.
    begun: Option<Begun>,
}

impl Process {
    fn go(&mut self, state: State) {
        self.version += 1;
        self.state = state;
    }

    fn shown(&self) -> api::ProcessState {
        api::ProcessState { process: self.id.clone(), version: self.version, state: Some(self.state.clone()) }
    }

    fn ended(&self) -> bool {
        matches!(self.state, State::Done(_) | State::Failed(_) | State::Closed(_))
    }
}

#[derive(Default)]
pub(super) struct Processes {
    open: Mutex<Option<Process>>,
    news: Condvar,
    /// Held while a group is made.
    making: Mutex<()>,
    /// Held while an answer is carried out: its group is not in `open` then.
    answering: Mutex<()>,
}

impl Processes {
    /// Begins to carry out an answer, or to leave the process there is.
    fn alone(&self) -> Result<MutexGuard<'_, ()>, api::Error> {
        self.answering.try_lock().or_else(|e| match e {
            TryLockError::Poisoned(p) => Ok(p.into_inner()),
            TryLockError::WouldBlock => {
                let m = "CBB is still finishing the last step. Touch the YubiKey if it blinks, then try again.";
                Err(error::refused("process/busy", m))
            }
        })
    }

    /// Drops the process, and the group that was only begun with it.
    pub(super) fn stop(&self) {
        drop(lock(&self.open).take());
        self.news.notify_all();
    }
}

fn random_id() -> Result<String, api::Error> {
    let mut id = [0; 16];
    getrandom::fill(&mut id).map_err(|e| error::bug("engine/random", e.to_string()))?;
    Ok(hex(&id))
}

fn unknown() -> api::Error {
    error::refused("process/unknown", "There is no such process.")
}

/// What a group is made at, by a clock of its own: it runs from its records,
/// which name no time of this clock.
const NOW: u64 = 1;

impl Cpb {
    /// Makes a group with this device as its host, called `name` in it.
    pub(super) fn create(&self, c: api::process_open::CreateGroup) -> Answer {
        let s = &self.inner;
        let _held = lock(&s.processes.making);
        // The one who left the screen of another begins again.
        {
            let _alone = s.processes.alone()?;
            s.processes.stop();
        }
        if s.in_group() {
            return Err(error::refused("group/already", "This device is already in a group."));
        }
        let home = s.place.home()?;
        let name = if c.name.is_empty() { &s.setup.name } else { &c.name };
        let owner = OwnerKey::random().map_err(|e| bus_error(&e))?;
        let signs =
            OwnerKey::of(owner.private(), owner.public_key()).ok_or_else(|| error::bug("group/owner", "a key"))?;
        let disk = Shared::new(Disk::create(&home.dir, &*home.vault)?);
        let around = parts(Box::new(disk.clone()), Box::new(Nowhere), s.setup.log.clone());
        let made = group::create(NOW, around, Box::new(signs), name).map_err(|e| bus_error(&e))?;
        let begun = Begun {
            disk: disk.alone().ok_or_else(|| error::bug("group/disk", "the records are still in use"))?,
            safe: Safe::new(&*home.owner, owner.private(), owner.public_key(), &made.closure)?,
            recovery: made.recovery,
        };
        let id = random_id()?;
        let p = Process { id, version: 1, state: begun.sheet(&*s.place), begun: Some(begun) };
        let opened = api::ProcessOpenResult { process: p.id.clone(), state: Some(p.shown()) };
        *lock(&s.processes.open) = Some(p);
        // An engine that closed meanwhile takes the group with it.
        s.open().inspect_err(|_| s.processes.stop())?;
        Ok(R::ProcessOpen(opened))
    }

    /// What the person did with the recovery key.
    pub(super) fn answer(&self, a: api::ProcessAnswer) -> Answer {
        let s = &self.inner;
        let answer = a.answer.ok_or_else(|| args("Give the answer."))?;
        let find = |p: &&mut Process| p.id == a.process;
        let _alone = s.processes.alone()?;
        let mut begun = {
            let mut open = lock(&s.processes.open);
            let p = open.as_mut().filter(find).filter(|p| !p.ended()).ok_or_else(unknown)?;
            let fits = matches!(answer, A::Saved(true) | A::Skip(true) | A::Card(_));
            let begun = p.begun.take_if(|_| fits);
            let begun = begun.ok_or_else(|| error::refused("process/answer", "This step does not take that answer."));
            let begun = begun?;
            if matches!(answer, A::Card(_)) {
                p.go(State::TouchCard(state::TouchCard {}));
                s.processes.news.notify_all();
            }
            begun
        };
        let sealed = if let A::Card(card) = &answer { s.place.seal(card, &begun.recovery) } else { Ok(()) };
        let disk = {
            let mut open = lock(&s.processes.open);
            // The person closed it meanwhile, so the group is gone.
            let p = open.as_mut().filter(find).ok_or_else(unknown)?;
            if let Err(e) = sealed.and_then(|()| begun.stand(matches!(answer, A::Skip(_)))) {
                p.go(begun.sheet(&*s.place));
                p.begun = Some(begun);
                s.processes.news.notify_all();
                return Err(e);
            }
            begun.disk
        };
        s.run(s.place.start(disk));
        s.open().inspect_err(|_| s.stop())?;
        s.place.runs();
        let known = s.ask(|m, _, names| (names.me(), show::group(m, names), show::snapshot(m, names)));
        let end = match &known {
            Ok((me, group, _)) => {
                State::Done(state::Done { device: Some(me.clone()), group: group.clone(), ..Default::default() })
            }
            Err(e) => State::Failed(state::Failed { error: Some(e.clone()), retry: false }),
        };
        let ended = lock(&s.processes.open).as_mut().filter(find).map(|p| {
            p.go(end);
            p.shown()
        });
        s.processes.news.notify_all();
        if let Some(state) = ended {
            s.emit(E::Process(state));
        }
        s.poke();
        s.count();
        let (_, _, snapshot) = known?;
        (s.setup.log)("this device made a group");
        s.emit(E::GroupChanged(snapshot));
        done()
    }

    /// The state of the process, once it is newer than the one the asker has
    /// or the time is up.
    pub(super) fn next(&self, n: &api::ProcessNext) -> Answer {
        let s = &self.inner;
        let until = Instant::now() + Duration::from_millis(n.timeout_ms.into());
        let mut open = lock(&s.processes.open);
        loop {
            let p = open.as_ref().filter(|p| p.id == n.process).ok_or_else(unknown)?;
            let left = until.saturating_duration_since(Instant::now());
            if p.version > n.version || left.is_zero() {
                return Ok(R::ProcessState(p.shown()));
            }
            let waited = s.processes.news.wait_timeout(open, left);
            open = waited.unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
    }

    /// Lets go of the process: a group that is only begun goes with it.
    pub(super) fn end(&self, id: &str) -> Answer {
        let s = &self.inner;
        let p = lock(&s.processes.open).take_if(|p| p.id == id);
        let mut p = p.ok_or_else(unknown)?;
        if !p.ended() {
            p.go(State::Closed(state::Closed { reason: "closed".into() }));
            s.emit(E::Process(p.shown()));
        }
        s.processes.news.notify_all();
        done()
    }
}
