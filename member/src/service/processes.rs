// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The processes that the programs of this computer began (docs/api.md, "The
//! engine in the service"). The one that began a process goes on with it by the
//! ID it got, `<name>.<the engine's own ID>`. The user's other programs hear the
//! name alone in the events: with it they follow the process, answer what lets
//! nobody in and close it. One that shows or asks for a recovery key has no other
//! followers: they hear only how it ended. No program of another user hears of a
//! process or finds one.

use std::collections::VecDeque;

use cbb_api::v1::{
    self as api,
    event::Event as E,
    process_open::Kind,
    process_state::{Confirm, State},
    request::Op,
    response::Result as R,
};
use cbb_engine::{Engine as _, error};

use super::*;

type Ans<T> = std::result::Result<T, api::Error>;

/// How many processes are kept in mind: the engine has one at a time, and the
/// others have ended.
const KEPT: usize = 16;

/// How long the service waits for the next state at a time.
const NEWS_MS: u32 = 1000;

/// A process that a program began.
struct Begun {
    /// What the events call it.
    name: String,
    /// Its ID in the engine.
    id: String,
    /// Whose programs hear of it: the user of the program that began it, or the one
    /// that the administrator began it for.
    owner: Option<peer::Who>,
    /// The user's other programs may follow it.
    followed: bool,
    /// The last state that the user's programs heard.
    told: Option<api::ProcessState>,
}

impl Begun {
    /// A program of `who` began it. Nobody is the same as one unknown.
    fn is_of(&self, who: Option<peer::Who>) -> bool {
        matches!((self.owner, who), (Some(a), Some(b)) if peer::same_user(a, b))
    }
}

/// A process that a program names.
pub(super) struct Found {
    /// Its ID in the engine.
    pub id: String,
    /// The program has the whole ID.
    pub own: bool,
    /// The question about a new device that it stands at, and its version.
    pub asks: Option<(u64, Confirm)>,
}

#[derive(Default)]
pub(super) struct Processes(Mutex<VecDeque<Begun>>);

/// Whether other programs of the user may follow a process of this kind.
pub(super) fn is_followed(kind: Option<&Kind>) -> bool {
    !matches!(kind, None | Some(Kind::CreateGroup(_) | Kind::ChangeRoot(_)))
}

/// A failure after which the person may try again is no end.
pub(super) fn ended(state: &api::ProcessState) -> bool {
    match &state.state {
        Some(State::Done(_) | State::Closed(_)) => true,
        Some(State::Failed(f)) => !f.retry,
        _ => false,
    }
}

fn unknown() -> api::Error {
    error::refused("process/unknown", "There is no such process.")
}

impl Service {
    /// The process that a program of `who` calls `named`. The whole ID is good in
    /// the hands of any program that the one that began the process gave it to: where
    /// the system confirms nothing, `cbb pair -app` begins it as the administrator for
    /// the window of a user, whose process it is from then on.
    pub(super) fn find_process(&self, named: &str, who: Option<peer::Who>) -> Ans<Found> {
        let (name, id) = named.split_once('.').map_or((named, None), |(name, id)| (name, Some(id)));
        let mut begun = self.processes.0.lock().unwrap();
        let b = begun.iter_mut().find(|b| {
            b.name == name
                && match id {
                    Some(id) => b.id == id,
                    None => b.followed && b.is_of(who),
                }
        });
        let b = b.ok_or_else(unknown)?;
        if id.is_some() && who.is_some() && !b.is_of(who) && b.owner.is_some_and(peer::privileged) {
            b.owner = who;
            b.told.iter().for_each(|t| self.api.emit_to(who, E::Process(t.clone())));
        }
        let asks = b.told.as_ref().and_then(|t| match &t.state {
            Some(State::Confirm(c)) => Some((t.version, c.clone())),
            _ => None,
        });
        Ok(Found { id: b.id.clone(), own: id.is_some(), asks })
    }

    /// Keeps in mind the process `id` that a program of `owner` began, and gives
    /// the ID for that program. The user's other programs hear of it from now on
    /// when it is `followed`.
    pub(super) fn began(self: &Arc<Self>, id: &str, owner: Option<peer::Who>, followed: bool) -> Ans<String> {
        let began = self.keep_in_mind(id, owner, followed);
        if began.is_err() {
            // Nobody has its ID.
            let _ = self.engine().call(Op::ProcessClose(api::ProcessClose { process: id.into() }));
        }
        began
    }

    fn keep_in_mind(self: &Arc<Self>, id: &str, owner: Option<peer::Who>, followed: bool) -> Ans<String> {
        let mut name = [0; 16];
        getrandom::fill(&mut name).map_err(|e| error::bug("engine/random", e.to_string()))?;
        let name = cbb_core::bytes::hex(&name);
        {
            let mut begun = self.processes.0.lock().unwrap();
            begun.push_back(Begun { name: name.clone(), id: id.into(), owner, followed, told: None });
            let over = begun.len().saturating_sub(KEPT);
            begun.drain(..over);
        }
        if followed {
            let (me, id) = (Arc::downgrade(self), id.to_owned());
            let follows = std::thread::Builder::new().name("cbb-process".into());
            follows.spawn(move || follow(&me, &id)).map_err(|e| error::bug("engine/thread", e.to_string()))?;
        }
        Ok(format!("{name}.{id}"))
    }

    /// Carries out the request `m` of the JSON table with `f`, which knows the
    /// processes by the engine's own IDs. There only the program that began a
    /// process goes on with it.
    pub(super) fn with_process(
        self: &Arc<Self>,
        m: &mut Message,
        who: impl FnOnce() -> Option<peer::Who>,
        f: impl FnOnce(&Message) -> Result<Message>,
    ) -> Result<Message> {
        use control::op::{NEW, PROCESS, RECOVER, RECOVERY_KEY};
        let op = m.header.op.as_str();
        let goes_on = matches!(op, PROCESS | RECOVERY_KEY);
        let followed = matches!(op, PROCESS | "pair" | "join" | "invite");
        if !goes_on && !followed && !matches!(op, NEW | RECOVER) {
            return f(m);
        }
        let (who, named) = (who(), m.header.code.clone());
        if goes_on {
            let found = self.find_process(&named, who);
            let found = found.and_then(|f| if f.own { Ok(f) } else { Err(unknown()) });
            m.header.code = found.map_err(group::error)?.id;
        }
        let mut answer = f(m)?;
        let id = &mut answer.header.code;
        if goes_on && *id == m.header.code {
            *id = named;
        } else if !id.is_empty() {
            *id = self.began(id, who, followed).map_err(group::error)?;
        }
        Ok(answer)
    }

    /// Tells the programs of the user who began it where the process stands, each
    /// state once. The engine's thread runs this too, so it asks the engine
    /// nothing.
    pub(super) fn tell_process(&self, state: &api::ProcessState) {
        let mut begun = self.processes.0.lock().unwrap();
        let Some(b) = begun.iter_mut().find(|b| b.id == state.process) else { return };
        let news = b.told.as_ref().is_none_or(|t| t.version < state.version);
        if !news || !(b.followed || ended(state)) {
            return;
        }
        let state = api::ProcessState { process: b.name.clone(), ..state.clone() };
        b.told = Some(state.clone());
        self.api.emit_to(b.owner, E::Process(state));
    }

    /// Subscribes a program of `who` to the events. It hears first where the
    /// process stands that another program of the user has open.
    pub(super) fn subscribe(&self, who: Option<peer::Who>) -> mpsc::Receiver<api::Event> {
        let begun = self.processes.0.lock().unwrap();
        let open = begun.iter().rev().filter(|b| b.followed && b.is_of(who)).find_map(|b| b.told.as_ref());
        let moving = self.sendings.heard_by(who, &self.engine().moving());
        self.api.subscribe(who, open.filter(|t| !ended(t)).map(|t| E::Process(t.clone())), moving)
    }

    /// Where the process `id` of the engine stands now.
    pub(super) fn stands_at(&self, id: &str) -> Ans<api::ProcessState> {
        let next = api::ProcessNext { process: id.into(), ..Default::default() };
        match self.engine().call(Op::ProcessNext(next))? {
            R::ProcessState(s) => {
                self.tell_process(&s);
                Ok(s)
            }
            _ => Err(error::bug("engine/answer", "process.next")),
        }
    }
}

/// Tells every state of the process `id` until it ends or the engine has it no
/// more. How one ends that is closed the engine says itself (`Service::heard`).
fn follow(me: &std::sync::Weak<Service>, id: &str) {
    let mut version = 0;
    while let Some(svc) = me.upgrade() {
        let next = api::ProcessNext { process: id.into(), version, timeout_ms: NEWS_MS };
        let Ok(R::ProcessState(s)) = svc.engine().call(Op::ProcessNext(next)) else { return };
        svc.tell_process(&s);
        if ended(&s) {
            return;
        }
        version = s.version;
    }
}

#[cfg(all(test, unix))]
mod tests;
