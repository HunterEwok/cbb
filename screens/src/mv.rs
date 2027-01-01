// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! MV: the group moves to this device, or comes back on it. The engine's
//! process `change_root` (docs/bus-owner.md, "Moving the group") has the
//! steps; here is what the person sees and presses at each.
//!
//! One request is under way at a time. After its answer the process is asked
//! how it stands, and only that moves the screen: the events of the engine may
//! come before the answer or after it, and meanwhile they only say what the
//! screen waits for.

use cbb_api::v1::move_screen::{self, Step};
use cbb_api::v1::process_answer::{Answer, LeaveOut};
use cbb_api::v1::process_open::{ChangeRoot, Kind};
use cbb_api::v1::process_state::{Preview, ShowRecovery, State};
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{self, Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, error, request::Op};

use crate::names::{self, mv as name};
use crate::{Asks as AsksOf, Known, wipe};

/// The code of the engine for a device without hardware for the keys.
const KEYS_IN_FILE: &str = "group/keys_in_file";
/// The code of the engine for a process that is gone.
const UNKNOWN: &str = "process/unknown";

/// What the screen asked the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ask {
    /// To begin the process.
    Open,
    /// To take what the person gave.
    Answer,
    /// To take the devices that leave.
    LeaveOut,
    /// How the process stands.
    Next,
}

type Asks = AsksOf<Ask>;

#[derive(Debug)]
pub struct Move {
    /// This device was in no group.
    restores: bool,
    /// The keys may lie in a file.
    in_file: bool,
    step: Step,
    /// The process and the version of its state.
    process: Option<(String, u64)>,
    /// What the engine has not answered.
    asked: Option<Ask>,
    waits: Option<What>,
    gone: bool,
    problem: Option<api::Error>,
    /// The same of the request under way, shown once the process says how it
    /// stands.
    trouble: Option<api::Error>,
    /// The devices of the copy, as the engine listed them.
    list: Preview,
    /// The devices that leave, as the person wants it.
    out: Vec<Vec<u8>>,
    /// The same as the engine has it.
    sent: Vec<Vec<u8>>,
    /// The person chooses among the devices while the engine writes the list.
    choosing: bool,
    /// The version of the screen that showed this list first.
    listed: u64,
    /// The person had the new recovery key.
    had_key: bool,
    /// The engine makes the move, or did when it was heard last.
    moving: bool,
    /// The new recovery key, until the next drawing.
    key: Option<ShowRecovery>,
    version: u64,
    drawn: Option<api::Screen>,
}

pub fn close(process: String) -> Op {
    Op::ProcessClose(api::ProcessClose { process })
}

impl Move {
    pub fn open(known: Known) -> (Move, Asks) {
        let mut mv = Move {
            restores: !known.in_group,
            in_file: false,
            step: Step::Begin,
            process: None,
            asked: None,
            waits: None,
            gone: false,
            problem: None,
            trouble: None,
            list: Preview::default(),
            out: Vec::new(),
            sent: Vec::new(),
            choosing: false,
            listed: 0,
            had_key: false,
            moving: false,
            key: None,
            version: 0,
            drawn: None,
        };
        let asks = mv.begin();
        (mv, asks)
    }

    /// Nothing ends a move that the engine makes.
    pub fn can_cancel(&self) -> bool {
        !self.moving || self.gone
    }

    /// What ends the process.
    pub fn closes(self) -> Option<Op> {
        self.process.map(|(p, _)| close(p))
    }

    fn ask(&mut self, ask: Ask, op: Op, waits: Option<What>) -> Asks {
        self.asked = Some(ask);
        self.waits = waits;
        vec![(ask, op)]
    }

    /// Begins the process.
    fn begin(&mut self) -> Asks {
        (self.step, self.process, self.had_key, self.moving) = (Step::Begin, None, false, false);
        let kind = Kind::ChangeRoot(ChangeRoot { keys_in_file: self.in_file, ..Default::default() });
        let open = api::ProcessOpen { kind: Some(kind), ..Default::default() };
        self.ask(Ask::Open, Op::ProcessOpen(open), Some(What::Moment))
    }

    /// Asks how the process stands; begins one where there is none.
    fn stands(&mut self, waits: Option<What>) -> Asks {
        let Some((process, _)) = self.process.clone() else { return self.begin() };
        self.ask(Ask::Next, Op::ProcessNext(api::ProcessNext { process, version: 0, timeout_ms: 0 }), waits)
    }

    fn give(&mut self, ask: Ask, answer: Answer, waits: Option<What>) -> Asks {
        let Some((process, version)) = self.process.clone() else { return Vec::new() };
        let answer = api::ProcessAnswer { process, version, answer: Some(answer) };
        self.ask(ask, Op::ProcessAnswer(answer), waits)
    }

    fn leave_out(&mut self) -> Asks {
        self.sent.clone_from(&self.out);
        self.choosing = true;
        self.give(Ask::LeaveOut, Answer::LeaveOut(LeaveOut { devices: self.sent.clone() }), None)
    }

    pub fn press(&mut self, mut p: api::ScreenPress) -> Asks {
        if !self.buttons().iter().any(|b| b.can && b.name == p.button) {
            wipe::press(&mut p);
            return Vec::new();
        }
        if matches!(p.button.as_str(), name::DEVICES_NEXT | name::MOVE_AGAIN) && p.version < self.listed {
            self.problem = Some(problem("process/stale", "The list has changed. Look at it again."));
            return Vec::new();
        }
        self.problem = None;
        let given = |with| match with {
            Some(With::Sheet(s)) => Some((Answer::Sheet(s), What::Copy)),
            Some(With::Card(c)) => Some((Answer::Card(c), What::Card)),
            _ => None,
        };
        let (answer, waits) = match (p.button.as_str(), p.with) {
            (name::RETRY, _) => return self.stands(Some(What::Moment)),
            (name::KEYS_IN_FILE, _) => {
                self.in_file = true;
                return self.begin();
            }
            (name::KEY_SHEET | name::KEY_CARD | name::EARLIER_SHEET | name::EARLIER_CARD, with) => match given(with) {
                Some(given) => given,
                None => return Vec::new(),
            },
            (name::DEVICE, Some(With::Device(d))) => return self.choose(d),
            (name::DEVICES_NEXT, _) => (Answer::Confirm(true), What::Moment),
            (name::MOVE_AGAIN, _) => (Answer::Confirm(true), What::Move),
            (name::NEW_KEY_SAVED, _) => (Answer::Saved(true), What::Move),
            (name::NEW_KEY_SKIP, _) => (Answer::Skip(true), What::Move),
            (name::NEW_KEY_CARD, Some(With::Card(c))) => (Answer::Card(c), What::Card),
            _ => return Vec::new(),
        };
        self.moving = self.step == Step::NewKey || waits == What::Move;
        self.give(Ask::Answer, answer, Some(waits))
    }

    /// A device stays, or not. The choices of a quick person go to the engine
    /// together.
    fn choose(&mut self, d: api::screen_press::DeviceChoice) -> Asks {
        let listed = self.list.rows.iter().any(|r| !r.me && r.device.as_ref().is_some_and(|x| x.id == d.device));
        if !listed {
            return Vec::new();
        }
        self.out.retain(|x| *x != d.device);
        if !d.stays {
            self.out.push(d.device);
        }
        if self.asked.is_some() { Vec::new() } else { self.leave_out() }
    }

    pub fn answer(&mut self, ask: Ask, result: Option<R>, known: Known) -> Asks {
        self.asked = None;
        let result = match result {
            Some(R::Error(e)) => Err(e),
            other => Ok(other),
        };
        match (ask, result) {
            (Ask::Open, Ok(Some(R::ProcessOpen(o)))) => {
                self.process = Some((o.process, 0));
                self.stand(o.state.unwrap_or_default())
            }
            (Ask::Next, Ok(Some(R::ProcessState(s)))) => self.stand(s),
            (Ask::Open, Err(e)) if e.code == KEYS_IN_FILE && !self.in_file => {
                (self.step, self.waits) = (Step::KeysInFile, None);
                Vec::new()
            }
            (Ask::Next, Err(e)) if e.code == UNKNOWN => self.lost(known),
            // Nobody knows how the process stands: the person tries again.
            (Ask::Open | Ask::Next, Err(e)) => {
                self.trouble = None;
                (self.step, self.waits, self.problem) = (Step::Begin, None, Some(e));
                Vec::new()
            }
            (Ask::Open | Ask::Next, Ok(_)) => {
                let e = problem("engine/bug", "The engine's answer is not the one asked for.");
                (self.step, self.waits, self.problem) = (Step::Begin, None, Some(e));
                Vec::new()
            }
            (Ask::LeaveOut, Ok(_)) if self.out != self.sent => self.leave_out(),
            (Ask::Answer | Ask::LeaveOut, result) => {
                self.trouble = result.err();
                self.stands(self.waits)
            }
        }
    }

    /// The engine has no such process any more, as after a restart.
    fn lost(&mut self, known: Known) -> Asks {
        // The answer before may have said why.
        self.problem = self.trouble.take().filter(|e| e.code != UNKNOWN);
        if self.moving && known.main {
            (self.step, self.process, self.waits, self.problem) = (Step::Done, None, None, None);
            return Vec::new();
        }
        let m = "This was interrupted, and the group did not move. Begin again.";
        self.problem.get_or_insert_with(|| problem("move/interrupted", m));
        self.begin()
    }

    /// The process stands so now.
    fn stand(&mut self, mut s: api::ProcessState) -> Asks {
        if let Some((_, version)) = &mut self.process {
            *version = s.version;
        }
        let waits = self.working(s.state.as_ref());
        if waits.is_some() {
            self.waits = waits;
            return Vec::new();
        }
        (self.waits, self.moving) = (None, false);
        let chose = std::mem::take(&mut self.choosing);
        if let Some(trouble) = self.trouble.take() {
            self.problem = Some(trouble);
        } else if chose && self.out != self.sent && matches!(s.state, Some(State::Preview(_))) {
            // They chose on meanwhile.
            return self.leave_out();
        }
        match s.state.take() {
            Some(State::NeedKey(_)) => (self.step, self.had_key) = (Step::Key, false),
            Some(State::Preview(p)) => {
                let out = |r: &api::process_state::preview::Row| r.outcome == "out";
                let ids = p.rows.iter().filter(|r| out(r)).filter_map(|r| r.device.as_ref().map(|d| d.id.clone()));
                self.out = ids.collect();
                self.sent.clone_from(&self.out);
                if self.step != Step::Devices || changed(&self.list, &p) {
                    self.listed = self.version + 1;
                }
                (self.step, self.list) = (Step::Devices, p);
            }
            Some(State::ShowRecovery(k)) => {
                (self.step, self.had_key, self.key) = (Step::NewKey, true, Some(k));
            }
            Some(State::Done(_)) => (self.step, self.problem) = (Step::Done, None),
            Some(State::Failed(f)) => self.over(f.error.unwrap_or_else(|| problem("engine/bug", "It failed."))),
            Some(State::Closed(c)) => {
                let m = "This was interrupted, and the group did not move. Begin again.";
                self.over(api::Error { details: c.reason, ..problem("move/interrupted", m) });
            }
            _ => self.over(problem("engine/bug", "The engine is at a step that this screen does not know.")),
        }
        Vec::new()
    }

    /// The process is over without the move.
    fn over(&mut self, why: api::Error) {
        (self.step, self.process, self.problem) = (Step::Begin, None, Some(why));
    }

    /// What a process that works is at.
    fn working(&self, state: Option<&State>) -> Option<What> {
        match state {
            Some(State::TouchCard(_)) => Some(What::Card),
            Some(State::Connecting(_)) if self.moving => Some(What::Move),
            Some(State::Connecting(_)) => Some(What::Copy),
            _ => None,
        }
    }

    pub fn event(&mut self, mut s: api::ProcessState) -> Asks {
        let newer = self.process.as_ref().is_some_and(|(p, version)| *p == s.process && s.version > *version);
        match self.asked {
            _ if !newer || self.gone => wipe::state(&mut s),
            None => return self.stand(s),
            Some(Ask::Answer) => {
                if let Some(waits) = self.working(s.state.as_ref()) {
                    self.waits = Some(waits);
                }
                wipe::state(&mut s);
            }
            Some(_) => wipe::state(&mut s),
        }
        Vec::new()
    }

    pub fn gone(&mut self) -> Asks {
        (self.gone, self.asked, self.choosing, self.waits) = (true, None, false, Some(What::Engine));
        Vec::new()
    }

    pub fn back(&mut self) -> Asks {
        if !self.gone {
            return Vec::new();
        }
        self.gone = false;
        if matches!(self.step, Step::Done | Step::KeysInFile) {
            self.waits = None;
            return Vec::new();
        }
        self.stands(Some(What::Moment))
    }

    fn buttons(&self) -> Vec<Button> {
        let idle = self.asked.is_none() && self.waits.is_none();
        let choosing = idle || self.choosing;
        let one = |name: &str| Button { name: name.into(), can: idle, confirm: false };
        let confirmed = |name: &str| Button { confirm: true, ..one(name) };
        let mut buttons = match self.step {
            Step::Unspecified | Step::Begin => vec![one(name::RETRY)],
            Step::KeysInFile => vec![one(name::KEYS_IN_FILE)],
            Step::Key => vec![one(name::KEY_SHEET), one(name::KEY_CARD)],
            Step::Devices => {
                let next = if self.had_key { confirmed(name::MOVE_AGAIN) } else { one(name::DEVICES_NEXT) };
                let device = Button { can: choosing, ..one(name::DEVICE) };
                vec![device, next, one(name::EARLIER_SHEET), one(name::EARLIER_CARD)]
            }
            Step::NewKey => {
                vec![confirmed(name::NEW_KEY_SAVED), confirmed(name::NEW_KEY_CARD), confirmed(name::NEW_KEY_SKIP)]
            }
            Step::Done => return Vec::new(),
        };
        buttons.push(Button { can: self.can_cancel(), ..one(name::CANCEL) });
        buttons
    }

    /// The screen, when it is another one than the app has.
    pub fn shown(&mut self) -> Option<api::Screen> {
        let list = self.step == Step::Devices;
        let row = |r: &api::process_state::preview::Row| move_screen::Row {
            stays: r.me || !r.device.as_ref().is_some_and(|d| self.out.contains(&d.id)),
            device: r.device.clone(),
            me: r.me,
            main: r.main,
        };
        let content = api::MoveScreen {
            step: self.step as i32,
            restores: self.restores,
            devices: if list { self.list.rows.iter().map(row).collect() } else { Vec::new() },
            made_ms: if list { self.list.made_ms } else { 0 },
            from: if list { self.list.from.clone() } else { String::new() },
            older: list && self.list.older,
            alone: list && self.list.alone,
            again: list && self.list.again,
            kept: list && self.had_key,
            key: None,
        };
        let mut screen = api::Screen {
            name: names::MV.into(),
            version: self.version,
            buttons: self.buttons(),
            problem: self.problem.clone(),
            wait: self.waits.map(|w| screen::Wait { what: w as i32 }),
            content: Some(Content::Move(content)),
        };
        if self.key.is_none() && self.drawn.as_ref() == Some(&screen) {
            return None;
        }
        self.version += 1;
        screen.version = self.version;
        self.drawn = Some(screen.clone());
        if let (Some(Content::Move(m)), Some(key)) = (&mut screen.content, self.key.take()) {
            m.key = Some(key);
        }
        Some(screen)
    }
}

/// Whether the list has other devices, or other devices leave, than the person
/// saw.
fn changed(was: &Preview, now: &Preview) -> bool {
    was.rows != now.rows
}

fn problem(code: &str, message: &str) -> api::Error {
    let kind = if code == "engine/bug" { error::Kind::Bug } else { error::Kind::Refused };
    api::Error { code: code.into(), kind: kind as i32, message: message.into(), details: String::new() }
}
