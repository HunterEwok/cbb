// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What stands over the window and takes its keys. The last one is on top.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::api::{EngineBugResult, ScreenOpen, process_state::ShowRecovery, screen_open::Camera};
use crate::{names, qr, t};

/// A sheet from its opening to its end: a copy is the same sheet.
#[derive(Clone)]
pub struct Sheet {
    /// Tells it from every other one.
    pub number: u64,
    pub kind: Rc<Kind>,
}

pub enum Kind {
    Join(Join),
    /// What this device allows once it joins, before the way that the person chose (JN3).
    JoinNotice(Join),
    /// CR: this device makes a group.
    Create,
    /// MV: the group moves here, or comes back here.
    Move,
    /// SV, with the link of a server that the system opened.
    Server(String),
    Why,
    Copies,
    Settings,
    /// The report of what broke in the engine, before it goes (docs/core-api.md, "Bug reports").
    Bug(EngineBugResult),
    Question(Question),
}

/// A device joins: AD, IN, JN or JI, opened by a button, a link or a notice.
#[derive(Debug, Clone, Default)]
pub struct Join {
    pub screen: &'static str,
    pub camera: bool,
    /// The code of a link.
    pub code: Option<String>,
    /// The new device that a notice names.
    pub request: String,
}

impl Join {
    /// The button that takes the code.
    pub fn code_button(&self) -> &'static str {
        match self.screen {
            names::AD => names::ad::CODE,
            names::JI => names::ji::CODE,
            _ => names::jn::CODE,
        }
    }
}

impl Kind {
    /// The screen of the shared logic that lives as long as the sheet; none for some.
    pub fn opens(&self) -> Option<ScreenOpen> {
        let of = |screen: &str| ScreenOpen { screen: screen.to_owned(), ..Default::default() };
        Some(match self {
            Kind::Join(j) => {
                let camera = if j.camera { Camera::There } else { Camera::Unspecified };
                ScreenOpen { request: j.request.clone(), camera: camera as i32, ..of(j.screen) }
            }
            Kind::Create => of(names::CR),
            Kind::Move => of(names::MV),
            Kind::Server(link) => ScreenOpen { link: link.clone(), ..of(names::SV) },
            Kind::Why => of(names::WH),
            Kind::Copies => of(names::GC),
            Kind::JoinNotice(_) | Kind::Settings | Kind::Bug(_) | Kind::Question(_) => return None,
        })
    }
}

type Does = RefCell<Option<Box<dyn FnOnce(String)>>>;

/// A question with one yes, and maybe a line to type.
pub struct Question {
    /// The name of the button that says yes.
    pub id: String,
    pub title: String,
    pub text: String,
    pub yes: String,
    /// The word of the other button; empty for a message with one button.
    pub no: String,
    /// What it does takes something away.
    pub danger: bool,
    pub line: Option<Line>,
    does: Does,
    declined: Does,
}

/// What the person types for a question.
pub struct Line {
    /// Names the field.
    pub label: String,
    /// What stands in it.
    pub first: String,
    /// It shows as dots.
    pub secret: bool,
    /// Whether the person may say yes to it.
    pub fits: Box<dyn Fn(&str) -> bool>,
}

impl Question {
    /// A question whose yes runs `does` with what the person typed.
    pub fn new(id: &str, title: String, yes: String, does: impl FnOnce(String) + 'static) -> Question {
        Question {
            id: id.to_owned(),
            title,
            text: String::new(),
            yes,
            no: t!("Cancel"),
            danger: false,
            line: None,
            does: RefCell::new(Some(Box::new(does))),
            declined: RefCell::new(None),
        }
    }

    pub fn text(self, text: String) -> Question {
        Question { text, ..self }
    }

    /// What its yes does takes something away.
    pub fn danger(self) -> Question {
        Question { danger: true, ..self }
    }

    /// A message with one button.
    pub fn only_yes(self) -> Question {
        Question { no: String::new(), ..self }
    }

    /// Its no goes back to where the person was.
    pub fn or_back(self) -> Question {
        Question { no: t!("Back"), ..self }
    }

    pub fn line(self, line: Line) -> Question {
        Question { line: Some(line), ..self }
    }

    /// Runs when the person said no.
    pub fn or_else(self, declined: impl FnOnce(String) + 'static) -> Question {
        Question { declined: RefCell::new(Some(Box::new(declined))), ..self }
    }

    pub(super) fn answer(&self, typed: String) {
        let does = self.does.borrow_mut().take();
        if let Some(does) = does {
            does(typed);
        }
    }

    pub(super) fn decline(&self) {
        let declined = self.declined.borrow_mut().take();
        if let Some(declined) = declined {
            declined(String::new());
        }
    }
}

/// The recovery key of a group that is made or moves here. It is shown once,
/// until the person is done with it.
pub struct NewKey {
    pub lines: Vec<String>,
    /// The rows of its QR code, of 1 and 0.
    pub modules: Vec<String>,
    /// The group moves here with it.
    pub moves: bool,
    /// It is on a YubiKey too.
    pub on_card: Cell<bool>,
}

impl NewKey {
    /// The service gives the text of the QR code alone.
    pub fn new(key: &ShowRecovery, moves: bool) -> NewKey {
        let modules = if key.qr.is_empty() { Vec::new() } else { qr::make(&key.qr) };
        NewKey { lines: key.text.clone(), modules, moves, on_card: Cell::new(false) }
    }
}
