// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! CR: this device makes a group. The engine's process `create_group` makes
//! the keys and shows the recovery key; the group is there once the person
//! kept that key or goes on without it. Until then leaving makes no group.
//!
//! One request is under way at a time, as on MV. The recovery key goes to the
//! app once and does not stay here.

use cbb_api::v1::create_screen::Step;
use cbb_api::v1::process_answer::Answer;
use cbb_api::v1::process_open::{CreateGroup, Kind};
use cbb_api::v1::process_state::{ShowRecovery, State};
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{self, Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, request::Op};

use crate::mv::{KEYS_IN_FILE, UNKNOWN};
use crate::names::{self, cr as name};
use crate::{Asks as AsksOf, Followed, Known, close, problem, wipe};

/// What the screen asked the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ask {
    /// To make the keys.
    Open,
    /// To make the group: the person is done with the recovery key.
    Answer,
    /// How the process stands.
    Next,
    /// To let go of the process that made the group.
    Close,
}

type Asks = AsksOf<Ask>;

#[derive(Debug)]
pub struct Create {
    /// The name of this device.
    name: String,
    /// The keys may lie in a file.
    in_file: bool,
    step: Step,
    /// The app has the person confirm the step at once.
    now: bool,
    process: Option<Followed>,
    /// What the engine has not answered.
    asked: Option<Ask>,
    waits: Option<What>,
    gone: bool,
    problem: Option<api::Error>,
    /// The recovery key, until the next drawing.
    key: Option<ShowRecovery>,
    version: u64,
    drawn: Option<api::Screen>,
}

impl Create {
    pub fn open(name: String) -> Create {
        Create {
            name,
            in_file: false,
            step: Step::Begin,
            now: true,
            process: None,
            asked: None,
            waits: None,
            gone: false,
            problem: None,
            key: None,
            version: 0,
            drawn: None,
        }
    }

    /// Nothing ends the making once the person has the recovery key.
    pub fn can_cancel(&self) -> bool {
        matches!(self.step, Step::Begin | Step::KeysInFile) && self.asked.is_none()
    }

    /// What ends the process.
    pub fn closes(self) -> Option<Op> {
        self.process.map(|p| close(p.id))
    }

    fn ask(&mut self, ask: Ask, op: Op, waits: What) -> Asks {
        (self.asked, self.waits) = (Some(ask), Some(waits));
        vec![(ask, op)]
    }

    fn begin(&mut self) -> Asks {
        let group = CreateGroup { name: self.name.clone(), keys_in_file: self.in_file, ..Default::default() };
        let open = api::ProcessOpen { kind: Some(Kind::CreateGroup(group)), ..Default::default() };
        self.ask(Ask::Open, Op::ProcessOpen(open), What::Moment)
    }

    pub fn press(&mut self, mut p: api::ScreenPress) -> Asks {
        if !self.buttons().iter().any(|b| b.can && b.name == p.button) {
            wipe::press(&mut p);
            return Vec::new();
        }
        self.problem = None;
        let (answer, waits) = match (p.button.as_str(), p.with) {
            (name::CREATE, _) => return self.begin(),
            (name::KEYS_IN_FILE, _) => {
                self.in_file = true;
                return self.begin();
            }
            (name::KEY_SAVED, _) => (Answer::Saved(true), What::Moment),
            (name::KEY_SKIP, _) => (Answer::Skip(true), What::Moment),
            (name::KEY_CARD, Some(With::Card(c))) => (Answer::Card(c), What::Card),
            _ => return Vec::new(),
        };
        let Some(Followed { id: process, version, .. }) = self.process.clone() else { return Vec::new() };
        let answer = api::ProcessAnswer { process, version, answer: Some(answer) };
        self.ask(Ask::Answer, Op::ProcessAnswer(answer), waits)
    }

    pub fn answer(&mut self, ask: Ask, result: Option<R>, known: &Known) -> Asks {
        if ask == Ask::Close {
            return Vec::new();
        }
        (self.asked, self.waits) = (None, None);
        match (ask, result) {
            (Ask::Open, Some(R::ProcessOpen(o))) => {
                self.process = Some(Followed::new(o.process));
                self.stand(o.state.unwrap_or_default())
            }
            (Ask::Next, Some(R::ProcessState(s))) => self.stand(s),
            (Ask::Open, Some(R::Error(e))) if e.code == KEYS_IN_FILE && !self.in_file => {
                self.step = Step::KeysInFile;
                Vec::new()
            }
            (Ask::Answer, Some(R::Error(e))) if e.code != UNKNOWN => {
                // No group yet: the key is good, and the answer can be given again.
                self.problem = Some(e);
                Vec::new()
            }
            (Ask::Next | Ask::Answer, Some(R::Error(e))) if e.code == UNKNOWN => self.lost(known),
            (Ask::Open | Ask::Next, Some(R::Error(e))) => self.over(e),
            (Ask::Answer, Some(_)) => self.made(),
            _ => self.over(problem("engine/bug", "The engine's answer is not the one asked for.")),
        }
    }

    /// The engine has no such process any more, as after a restart: the key
    /// that the person has is that of the group only if it was made before.
    fn lost(&mut self, known: &Known) -> Asks {
        self.process = None;
        if known.main {
            return self.made();
        }
        let m = "This was interrupted, and no group was made. Destroy the recovery key, and begin again.";
        self.over(problem("create/interrupted", m))
    }

    fn made(&mut self) -> Asks {
        (self.step, self.problem) = (Step::Done, None);
        self.process.take().map(|p| (Ask::Close, close(p.id))).into_iter().collect()
    }

    fn over(&mut self, why: api::Error) -> Asks {
        (self.step, self.problem) = (Step::Over, Some(why));
        self.process.take().map(|p| (Ask::Close, close(p.id))).into_iter().collect()
    }

    /// The process stands so now.
    fn stand(&mut self, mut s: api::ProcessState) -> Asks {
        if self.process.as_mut().is_some_and(|p| !p.stands_at(s.version)) {
            wipe::state(&mut s);
            return self.stands();
        }
        match s.state {
            Some(State::ShowRecovery(k)) => {
                // The person has it already when the screen comes back to it.
                if self.step == Step::Key {
                    wipe::recovery(k);
                } else {
                    (self.step, self.key) = (Step::Key, Some(k));
                }
                Vec::new()
            }
            Some(State::TouchCard(_)) => {
                self.waits = Some(What::Card);
                Vec::new()
            }
            Some(State::Done(_)) => self.made(),
            Some(State::Failed(f)) => self.over(f.error.unwrap_or_else(|| problem("engine/bug", "It failed."))),
            _ => self.over(problem("engine/bug", "The engine is at a step that this screen does not know.")),
        }
    }

    /// While a request is under way its answer says all; else the process goes
    /// on by itself only after the engine was out of reach.
    pub fn event(&mut self, mut s: api::ProcessState) -> Asks {
        let newer = self.process.as_mut().is_some_and(|p| p.goes_on(&s));
        if newer && !self.gone && self.asked.is_none() && self.waits.is_some() {
            self.waits = None;
            return self.stand(s);
        }
        wipe::state(&mut s);
        Vec::new()
    }

    pub fn gone(&mut self) -> Asks {
        if !matches!(self.step, Step::Done | Step::Over) {
            (self.gone, self.asked, self.waits) = (true, None, Some(What::Engine));
        }
        Vec::new()
    }

    pub fn back(&mut self) -> Asks {
        if !std::mem::take(&mut self.gone) {
            return Vec::new();
        }
        self.waits = None;
        self.stands()
    }

    /// Asks how the process stands.
    fn stands(&mut self) -> Asks {
        let Some(Followed { id: process, .. }) = self.process.clone() else { return Vec::new() };
        self.ask(Ask::Next, Op::ProcessNext(api::ProcessNext { process, version: 0, timeout_ms: 0 }), What::Moment)
    }

    fn buttons(&self) -> Vec<Button> {
        let can = self.asked.is_none() && self.waits.is_none();
        let one = |name: &str| Button { name: name.into(), can, confirm: false };
        let confirmed = |name: &str| Button { confirm: true, ..one(name) };
        let cancel = Button { can: self.can_cancel(), ..one(name::CANCEL) };
        match self.step {
            Step::Begin => vec![confirmed(name::CREATE), cancel],
            Step::KeysInFile => vec![confirmed(name::KEYS_IN_FILE), cancel],
            Step::Key => vec![one(name::KEY_SAVED), one(name::KEY_CARD), one(name::KEY_SKIP)],
            Step::Unspecified | Step::Done | Step::Over => Vec::new(),
        }
    }

    /// The screen, when it is another one than the app has.
    pub fn shown(&mut self) -> Option<api::Screen> {
        let mut screen = api::Screen {
            name: names::CR.into(),
            version: self.version,
            buttons: self.buttons(),
            problem: self.problem.clone(),
            wait: self.waits.map(|w| screen::Wait { what: w as i32 }),
            now: String::new(),
            content: Some(Content::Create(api::CreateScreen { step: self.step as i32, key: None })),
        };
        let now = std::mem::take(&mut self.now);
        if !now && self.key.is_none() && self.drawn.as_ref() == Some(&screen) {
            return None;
        }
        self.version += 1;
        screen.version = self.version;
        self.drawn = Some(screen.clone());
        if now {
            screen.now = name::CREATE.into();
        }
        if let (Some(Content::Create(c)), Some(key)) = (&mut screen.content, self.key.take()) {
            c.key = Some(key);
        }
        Some(screen)
    }
}
