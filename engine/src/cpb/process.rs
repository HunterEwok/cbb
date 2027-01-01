// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The processes of the app API (docs/api.md, "Processes"). One is open at a
//! time: the making of a group, which is here, a joining on either side
//! ([`super::joining`]), or a move of the group to this device ([`super::moving`]). A new group is whole before the person sees its
//! recovery key, and stays once they kept it or went without
//! ([`Disk::stand`]).
//!
//! Whoever knows the ID of a process sees its recovery key or its code, so the
//! ID is random. Each state goes to the listener of the engine, the app or the
//! service, which tells it to the programs of one user alone; of a process with a
//! recovery key only the one that it ended in.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_state::{self as state, State};
use cbb_api::v1::{self as api, event::Event as E, response::Result as R};
use cbb_core::bus::error::Error as BusError;
use cbb_core::bus::group::{self, Recovery};
use cbb_core::bus::group_copy::{Edition, Held, Recoveries};
use cbb_core::bus::records::{RecordName, Records as _};
use cbb_core::bus::transport::Nowhere;
use cbb_core::bytes::hex;
use cbb_core::sheet;

use super::chip::{NewOwner, Purpose, Signing, Unmade};
use super::disk::{Disk, Shared, Vault, unwritten};
use super::joining::{LetsIn, New};
use super::moving::Takes;
use super::owner::{Lock, Safe};
use super::running::{Running, parts, says};
use super::{Cpb, Home, Inner, Place, args, bus_error, done, lock, show};
use crate::Answer;
use crate::error;

/// A group that is made and does not stand yet.
pub(super) struct Begun {
    disk: Disk,
    safe: Safe,
    recovery: Recovery,
    /// The first state of the group.
    state: Edition,
    /// Its owner key. One in the chip goes with this value, unless the record of
    /// the group that runs names it.
    owner: NewOwner,
}

impl Begun {
    /// Has the group stay. After an error it is begun still.
    fn stand(&mut self, unkept: bool) -> Result<(), api::Error> {
        self.safe.set_unkept(unkept);
        let kept = self.copy(unkept).map_err(|e| bus_error(&e))?;
        kept.map_or(Ok(()), |held| self.disk.write(RecordName::KeptCopy, false, held.record()))
            .map_err(|e| unwritten("the copy of the group", e))?;
        let kept = self.disk.write(RecordName::Owner, true, &self.safe.record()?);
        kept.map_err(|e| unwritten("the keys of the group owner", e))?;
        self.disk.stand()
    }

    /// The first copy of the group, which says whom the later ones are for.
    fn copy(&mut self, unkept: bool) -> Result<Option<Held>, BusError> {
        let recoveries = Recoveries::new((!unkept).then_some(&*self.recovery.seed));
        let recoveries = recoveries.on_yubikey(self.recovery.place);
        let name = RecordName::GroupCopy;
        let records = self.disk.load().map_err(|error| BusError::Record { name, error })?;
        Held::of_host(&records, self.state, 0, &recoveries)
    }
}

/// Shows a new recovery key for the person to keep.
pub(super) fn sheet(Recovery { seed, mark, .. }: &Recovery, place: &dyn Place) -> State {
    let text = sheet::text(seed).lines().map(str::to_owned).collect();
    let qr = sheet::qr(seed, mark);
    State::ShowRecovery(state::ShowRecovery { text, modules: place.qr_rows(&qr), qr })
}

/// What a process does.
pub(super) enum Doing {
    /// Makes a group; None while an answer is carried out, and at the end.
    Makes(Option<Box<Begun>>),
    /// Lets a device into the group of this host.
    LetsIn(LetsIn),
    /// Takes the code of a device from this admin to the host.
    Carries,
    /// Brings this device into a group; None before it runs, and at the end.
    Joins(Option<New>),
    /// Makes this device the host of its group; None while an answer is
    /// carried out.
    Takes(Option<Box<Takes>>),
}

pub(super) struct Process {
    pub id: String,
    version: u64,
    pub state: State,
    pub doing: Doing,
}

impl Process {
    pub(super) fn new(id: String, state: State, doing: Doing) -> Process {
        Process { id, version: 1, state, doing }
    }

    pub(super) fn go(&mut self, state: State) {
        self.version += 1;
        self.state = state;
    }

    pub(super) fn shown(&self) -> api::ProcessState {
        api::ProcessState { process: self.id.clone(), version: self.version, state: Some(self.state.clone()) }
    }

    pub(super) fn version(&self) -> u64 {
        self.version
    }

    pub(super) fn opened(&self) -> Answer {
        Ok(R::ProcessOpen(api::ProcessOpenResult { process: self.id.clone(), state: Some(self.shown()) }))
    }

    /// A failure after which the person may try again is no end.
    pub(super) fn ended(&self) -> bool {
        match &self.state {
            State::Done(_) | State::Closed(_) => true,
            State::Failed(f) => !f.retry,
            _ => false,
        }
    }

    /// What an event tells of the state it is in. One that shows or asks for a
    /// recovery key tells only how it ended.
    fn told(&self) -> Option<api::ProcessState> {
        let with_recovery_key = match self.doing {
            Doing::Makes(_) | Doing::Takes(_) => true,
            Doing::LetsIn(_) | Doing::Carries | Doing::Joins(_) => false,
        };
        (!with_recovery_key || self.ended()).then(|| self.shown())
    }
}

#[derive(Default)]
pub(super) struct Processes {
    open: Mutex<Option<Process>>,
    /// How the last one ended that another took the place of: who followed it
    /// asks once more. `open` is held while this changes.
    replaced: Mutex<Option<api::ProcessState>>,
    news: Condvar,
    /// Held while a group is made, and while a device begins to join one or
    /// ends that.
    pub(super) making: Mutex<()>,
    /// Held while an answer is carried out: its group is not in `open` then.
    answering: Mutex<()>,
}

impl Processes {
    /// Begins to carry out an answer, or to leave the process there is.
    pub(super) fn alone(&self) -> Result<MutexGuard<'_, ()>, api::Error> {
        self.answering.try_lock().or_else(|e| match e {
            TryLockError::Poisoned(p) => Ok(p.into_inner()),
            TryLockError::WouldBlock => {
                let m = "CBB is still finishing the last step. Touch the YubiKey if it blinks, then try again.";
                Err(error::refused("process/busy", m))
            }
        })
    }

    /// Has `p` be the process, in place of the one before.
    pub(super) fn begin(&self, p: Process) {
        let before = lock(&self.open).replace(p);
        self.news.notify_all();
        drop(before);
    }

    /// Takes the process, if there is one and `takes` takes it.
    pub(super) fn take(&self, takes: impl FnOnce(&Process) -> bool) -> Option<Process> {
        let p = lock(&self.open).take_if(|p| takes(p));
        self.news.notify_all();
        p
    }

    /// Takes the process to make place for another, and says how it ended when
    /// it still went on.
    fn make_place(&self) -> (Option<Process>, Option<api::ProcessState>) {
        let mut open = lock(&self.open);
        let mut p = open.take();
        let ended = p.as_mut().filter(|p| !p.ended()).map(|p| {
            p.go(State::Closed(state::Closed { reason: "replaced".into() }));
            p.shown()
        });
        if ended.is_some() {
            lock(&self.replaced).clone_from(&ended);
        }
        self.news.notify_all();
        (p, ended)
    }

    /// Does `f` with the process that `finds` finds, unless it ended. It may run
    /// on the thread of the group, so `f` asks nobody.
    pub(super) fn with<T>(&self, finds: impl FnOnce(&Process) -> bool, f: impl FnOnce(&mut Process) -> T) -> Option<T> {
        let mut open = lock(&self.open);
        let done = open.as_mut().filter(|p| !p.ended() && finds(p)).map(f);
        self.news.notify_all();
        done
    }

    /// Has the process that `finds` finds go to the state that `next` gives, and
    /// says what an event tells of it.
    fn goes(
        &self,
        finds: impl FnOnce(&Process) -> bool,
        next: impl FnOnce(&mut Process) -> Option<State>,
    ) -> Option<api::ProcessState> {
        let told = self.with(finds, |p| {
            let state = next(p)?;
            p.go(state);
            p.told()
        });
        told.flatten()
    }

    /// Does `f` with the process `id`, also when it ended.
    pub(super) fn with_any<T>(&self, id: &str, f: impl FnOnce(&mut Process) -> T) -> Option<T> {
        lock(&self.open).as_mut().filter(|p| p.id == id).map(f)
    }

    /// The thread of the device that joins a group.
    pub(super) fn joins(&self) -> Option<Arc<Running>> {
        let open = lock(&self.open);
        let Doing::Joins(Some(new)) = &open.as_ref()?.doing else { return None };
        Some(new.running.clone())
    }
}

pub(super) fn random_id() -> Result<String, api::Error> {
    let mut id = [0; 16];
    getrandom::fill(&mut id).map_err(|e| error::bug("engine/random", e.to_string()))?;
    Ok(hex(&id))
}

pub(super) fn unknown() -> api::Error {
    error::refused("process/unknown", "There is no such process.")
}

pub(super) fn unfit() -> api::Error {
    error::refused("process/answer", "This step does not take that answer.")
}

impl Inner {
    /// Has the process that `finds` finds go to the state that `next` gives, and
    /// tells the app.
    pub(super) fn tells(&self, finds: impl FnOnce(&Process) -> bool, next: impl FnOnce(&mut Process) -> Option<State>) {
        let told = self.processes.goes(finds, next);
        told.into_iter().for_each(|s| self.emit(E::Process(s)));
    }

    /// Ends the process there is, and what is only begun with it, as another one
    /// begins: who follows it hears so. Whoever calls holds `making`, unless the
    /// engine closes.
    pub(super) fn end_process(self: &Arc<Self>) {
        let (before, ended) = self.processes.make_place();
        before.into_iter().for_each(|p| self.let_go(p));
        ended.into_iter().for_each(|s| self.emit(E::Process(s)));
    }

    /// Ends what `p` does; a group that is only begun goes.
    fn let_go(self: &Arc<Self>, p: Process) {
        match p.doing {
            Doing::Makes(begun) => drop(begun),
            Doing::LetsIn(l) => self.stop_letting_in(&l),
            Doing::Takes(takes) => drop(takes),
            Doing::Carries => self.looks_away(),
            Doing::Joins(new) => new.into_iter().for_each(|n| self.stop_joining(n)),
        }
    }
}

/// What a group is made at, by a clock of its own: it runs from its records,
/// which name no time of this clock.
pub(super) const NOW: u64 = 1;

impl Cpb {
    /// Makes a group with this device as its host, called `name` in it.
    pub(super) fn create(&self, c: api::process_open::CreateGroup) -> Answer {
        let s = &self.inner;
        let _held = lock(&s.processes.making);
        // The one who left the screen of another begins again.
        {
            let _alone = s.processes.alone()?;
            s.end_process();
        }
        if s.in_group() {
            return Err(error::refused("group/already", "This device is already in a group."));
        }
        let (home, vault) = (s.place.home()?, s.owner_vault(c.keys_in_file)?);
        let name = if c.name.is_empty() { &s.setup.name } else { &c.name };
        let begun = match s.makes(&home, &*vault, name, s.new_owner(c.owner_key_sealed)?) {
            Err(Unmade::ChipCannot(why)) => {
                s.without_chip(&why);
                s.makes(&home, &*vault, name, NewOwner::sealed()?)
            }
            made => made,
        };
        let begun = begun.map_err(api::Error::from)?;
        let p = Process::new(random_id()?, sheet(&begun.recovery, &*s.place), Doing::Makes(Some(Box::new(begun))));
        let opened = p.opened();
        s.processes.begin(p);
        // An engine that closed meanwhile takes the group with it.
        s.open().inspect_err(|_| s.end_process())?;
        opened
    }

    /// What the person says to the process.
    pub(super) fn answer(&self, a: api::ProcessAnswer) -> Answer {
        let answer = a.answer.ok_or_else(|| args("Give the answer."))?;
        let takes = |p: &mut Process| matches!(p.doing, Doing::Takes(_));
        if self.inner.processes.with_any(&a.process, takes) == Some(true) {
            return self.takes(&a.process, a.version, &answer);
        }
        match answer {
            A::Confirm(yes) => self.decide(&a.process, a.version, yes),
            A::Digits(true) => self.show_digits(&a.process),
            answer => self.keep(&a.process, &answer),
        }
    }

    /// What the person did with the recovery key.
    fn keep(&self, process: &str, answer: &A) -> Answer {
        let s = &self.inner;
        let find = |p: &&mut Process| p.id == process;
        let _alone = s.processes.alone()?;
        let mut begun = {
            let mut open = lock(&s.processes.open);
            let p = open.as_mut().filter(find).filter(|p| !p.ended()).ok_or_else(unknown)?;
            let fits = matches!(answer, A::Saved(true) | A::Skip(true) | A::Card(_));
            let Doing::Makes(kept) = &mut p.doing else { return Err(unfit()) };
            let begun = kept.take_if(|_| fits).ok_or_else(unfit)?;
            if matches!(answer, A::Card(_)) {
                p.go(State::TouchCard(state::TouchCard {}));
                s.processes.news.notify_all();
            }
            begun
        };
        let sealed = if let A::Card(card) = answer { s.place.seal(card, &begun.recovery).map(Some) } else { Ok(None) };
        let (disk, owner) = {
            let mut open = lock(&s.processes.open);
            // The person closed it meanwhile, so the group is gone.
            let p = open.as_mut().filter(find).ok_or_else(unknown)?;
            if let Err(e) = sealed.and_then(|place| {
                begun.recovery.place = place;
                begun.stand(matches!(answer, A::Skip(_)))
            }) {
                p.go(sheet(&begun.recovery, &*s.place));
                p.doing = Doing::Makes(Some(begun));
                s.processes.news.notify_all();
                return Err(e);
            }
            (begun.disk, begun.owner)
        };
        s.run(s.place.start(disk));
        drop(owner);
        s.open().inspect_err(|_| s.stop())?;
        s.place.runs(true);
        self.inner.came_in(process, "this device made a group")?;
        done()
    }
}

impl Inner {
    /// Makes a group in memory, with `owner` as its owner key.
    fn makes(self: &Arc<Self>, home: &Home, vault: &dyn Vault, name: &str, owner: NewOwner) -> Result<Begun, Unmade> {
        let Signing { signer, why } = owner.begins(self, Purpose::Create)?;
        let disk = Disk::create(&home.dir, &*home.vault)?;
        let says = says(&disk, &self.setup.about.form);
        let disk = Shared::new(disk);
        let around = parts(Box::new(disk.clone()), Box::new(Nowhere), self.setup.log.clone());
        let made = group::create(NOW, around, signer, name, says).map_err(|e| why.unmade(&e))?;
        Ok(Begun {
            disk: disk.alone().ok_or_else(|| error::bug("group/disk", "the records are still in use"))?,
            safe: owner.close(Lock::new(vault)?, &made.closure)?,
            recovery: made.recovery,
            state: made.state.into(),
            owner,
        })
    }

    /// The group this device came into runs: the process ends with that, and
    /// everybody hears it.
    pub(super) fn came_in(self: &Arc<Self>, process: &str, line: &str) -> Result<(), api::Error> {
        let s = self;
        let me = s.clone();
        let known = s.ask(move |m, _, names| (names.me(), show::group(m, names), me.snapshot(m)));
        let end = match &known {
            Ok((me, group, _)) => {
                State::Done(state::Done { device: Some(me.clone()), group: group.clone(), ..Default::default() })
            }
            Err(e) => State::Failed(state::Failed { error: Some(e.clone()), retry: false }),
        };
        s.end(process, end);
        s.poke();
        s.count();
        let (_, _, snapshot) = known?;
        (s.setup.log)(line);
        s.emit(E::GroupChanged(snapshot));
        Ok(())
    }

    /// The process with this ID ends in `state`, which everybody hears.
    pub(super) fn end(&self, id: &str, state: State) {
        self.tells(|p| p.id == id, |_| Some(state));
    }
}

impl Cpb {
    /// The state of the process, once it is newer than the one the asker has
    /// or the time is up.
    pub(super) fn next(&self, n: &api::ProcessNext) -> Answer {
        let s = &self.inner;
        let until = Instant::now() + Duration::from_millis(n.timeout_ms.into());
        let mut open = lock(&s.processes.open);
        loop {
            let Some(p) = open.as_ref().filter(|p| p.id == n.process) else {
                let replaced = lock(&s.processes.replaced).clone().filter(|p| p.process == n.process);
                return replaced.map(R::ProcessState).ok_or_else(unknown);
            };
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
        let is = |p: &Process| p.id == id;
        if !lock(&s.processes.open).as_ref().is_some_and(is) {
            return Err(unknown());
        }
        // An answer that waits for the person at the chip waits no longer.
        if s.processes.alone().is_err() {
            s.unasks();
        }
        // The next process begins once this one is gone for good.
        let _held = lock(&s.processes.making);
        let mut p = s.processes.take(is).ok_or_else(unknown)?;
        if !p.ended() {
            p.go(State::Closed(state::Closed { reason: "closed".into() }));
            s.emit(E::Process(p.shown()));
        }
        s.let_go(p);
        done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_never_tells_a_recovery_key() {
        let steps = [
            (State::ShowRecovery(state::ShowRecovery { qr: "the key".into(), ..Default::default() }), false),
            (State::Failed(state::Failed { retry: true, ..Default::default() }), false),
            (State::Done(state::Done::default()), true),
        ];
        for doing in [Doing::Makes(None), Doing::Takes(None)] {
            let processes = Processes::default();
            processes.begin(Process::new("p".into(), State::Starting(state::Starting {}), doing));
            for (step, tells) in steps.clone() {
                let told = processes.goes(|_| true, |_| Some(step.clone()));
                assert_eq!(told.and_then(|s| s.state), tells.then_some(step));
            }
        }
        let processes = Processes::default();
        processes.begin(Process::new("p".into(), State::Starting(state::Starting {}), Doing::Carries));
        for (step, _) in steps {
            assert_eq!(processes.goes(|_| true, |_| Some(step.clone())).unwrap().state, Some(step));
        }
    }
}
