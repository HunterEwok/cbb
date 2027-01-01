// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! LV: this device leaves the group, or ends it for every device as its main
//! one (docs/bus-group.md). The engine decides what this device may do: when it
//! refuses, the screen asks the next question.

use cbb_api::v1::leave_screen::Step;
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{self, Button, Content, wait::What};
use cbb_api::v1::{self as api, request::Op};

use crate::names::{self, lv as name};
use crate::{Asks as AsksOf, Known};

/// The code of the engine for a main device with others in the group; the
/// details name them, one a line.
const OTHERS: &str = "group/root_leaves";
/// The code of the engine for a key for closing that is gone for good.
const KEY_LOST: &str = "records/key_lost";

/// The code of the app when the engine did not answer.
const UNREACHABLE: &str = "host/unreachable";

/// What the screen asked the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ask {
    Leave,
    /// How the group stands, after the engine was out of reach.
    State,
}

type Asks = AsksOf<Ask>;

#[derive(Debug)]
pub struct Leave {
    step: Step,
    others: Vec<String>,
    closed: bool,
    recovery: bool,
    /// The person said yes, and nobody knows what came of it.
    pressed: bool,
    /// What the engine has not answered.
    asked: Option<Ask>,
    waits: Option<What>,
    gone: bool,
    problem: Option<api::Error>,
    version: u64,
    drawn: Option<api::Screen>,
}

impl Leave {
    pub fn open(known: &Known) -> Leave {
        let mut screen = Leave {
            step: Step::Leave,
            others: Vec::new(),
            closed: false,
            recovery: false,
            pressed: false,
            asked: None,
            waits: None,
            gone: false,
            problem: None,
            version: 0,
            drawn: None,
        };
        screen.asks(known);
        screen
    }

    /// The question that the state of the group leads to.
    fn asks(&mut self, known: &Known) {
        self.others.clone_from(&known.others);
        (self.closed, self.recovery) = (known.closed, known.recovery);
        self.step = match known {
            // Without a yes the engine says itself that there is no group.
            k if !k.in_group && self.pressed => Step::Left,
            k if k.main && !k.closed && !k.others.is_empty() => Step::Close,
            _ => Step::Leave,
        };
    }

    pub fn press(&mut self, p: &api::ScreenPress) -> Asks {
        if !self.buttons().iter().any(|b| b.can && b.name == p.button) {
            return Vec::new();
        }
        self.problem = None;
        let (close, without_closing) = (self.step == Step::Close, self.step == Step::Behind);
        (self.asked, self.pressed) = (Some(Ask::Leave), true);
        self.waits = Some(if close { What::Closes } else { What::Leaves });
        vec![(Ask::Leave, Op::GroupLeave(api::GroupLeave { close, without_closing }))]
    }

    pub fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        (self.asked, self.waits) = (None, None);
        // Where the engine did not say what came of the yes, its state does.
        let unheard = matches!(&result, Some(R::Error(e)) if ask == Ask::State || e.code == UNREACHABLE);
        match (ask, result) {
            (Ask::Leave, Some(R::GroupLeave(l))) => self.step = if l.closed { Step::Closed } else { Step::Left },
            (Ask::State, Some(R::State(s))) => {
                let closed = self.step == Step::Close;
                self.asks(&Known::of(&s));
                // It was closed before the engine went.
                if closed && self.closed {
                    self.step = Step::Closed;
                }
            }
            (_, Some(R::Error(e))) => match e.code.as_str() {
                OTHERS if self.step != Step::Close => {
                    self.others = e.details.lines().map(String::from).collect();
                    self.step = Step::Close;
                }
                KEY_LOST if self.step == Step::Close => self.step = Step::Behind,
                _ => self.problem = Some(e),
            },
            _ => self.problem = Some(crate::problem("engine/bug", "The engine's answer is not the one asked for.")),
        }
        self.pressed = self.pressed && unheard;
        Vec::new()
    }

    pub fn gone(&mut self) -> Asks {
        if !matches!(self.step, Step::Left | Step::Closed) {
            (self.gone, self.asked, self.waits) = (true, None, Some(What::Engine));
        }
        Vec::new()
    }

    pub fn back(&mut self) -> Asks {
        if !std::mem::take(&mut self.gone) {
            return Vec::new();
        }
        (self.asked, self.waits, self.problem) = (Some(Ask::State), Some(What::Moment), None);
        vec![(Ask::State, Op::StateGet(api::StateGet {}))]
    }

    fn buttons(&self) -> Vec<Button> {
        let can = self.asked.is_none() && self.waits.is_none();
        let one = |name: &str, confirm| vec![Button { name: name.into(), can, confirm }];
        match self.step {
            Step::Leave => one(name::LEAVE, false),
            Step::Close => one(name::CLOSE, true),
            Step::Behind => one(name::LEAVE_OPEN, true),
            Step::Unspecified | Step::Left | Step::Closed => Vec::new(),
        }
    }

    /// The screen, when it is another one than the app has.
    pub fn shown(&mut self) -> Option<api::Screen> {
        let named = matches!(self.step, Step::Close | Step::Behind);
        let content = api::LeaveScreen {
            step: self.step as i32,
            others: if named { self.others.clone() } else { Vec::new() },
            closed: self.step == Step::Leave && self.closed,
            recovery: self.step == Step::Behind && self.recovery,
        };
        let mut screen = api::Screen {
            name: names::LV.into(),
            version: self.version,
            buttons: self.buttons(),
            problem: self.problem.clone(),
            wait: self.waits.map(|w| screen::Wait { what: w as i32 }),
            now: String::new(),
            content: Some(Content::Leave(content)),
        };
        if self.drawn.as_ref() == Some(&screen) {
            return None;
        }
        self.version += 1;
        screen.version = self.version;
        self.drawn = Some(screen.clone());
        Some(screen)
    }
}
