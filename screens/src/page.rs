// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the screens have in common that stand on the state of the engine: a
//! press leads to one request, and the state says what came of it.

use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{Button, Content, Wait, wait::What};
use cbb_api::v1::{self as api, request::Op};

use crate::{Asks as AsksOf, Known, problem};

/// The button that led to a request; [`QUIET`] for what the person does not see.
pub type Ask = &'static str;
pub type Asks = AsksOf<Ask>;

/// The screen asks by itself, and nothing on it depends on the answer.
pub const QUIET: Ask = "";

pub trait Page: std::fmt::Debug {
    fn buttons(&self) -> Vec<Button>;
    /// A press of a button that can be pressed.
    fn press(&mut self, p: api::ScreenPress) -> Asks;
    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks;
    /// The engine told how the group stands now.
    fn state(&mut self, known: &Known) -> Asks;
    /// The engine is out of reach, or there again.
    fn gone(&mut self, gone: bool);
    /// The screen, when it is another one than the app has.
    fn shown(&mut self) -> Option<api::Screen>;
}

/// What a screen waits for, and what the app has of it.
#[derive(Debug, Default)]
pub struct Base {
    /// What the engine has not answered.
    pub asked: Option<Ask>,
    pub gone: bool,
    pub problem: Option<api::Error>,
    version: u64,
    drawn: Option<api::Screen>,
}

impl Base {
    /// The person may press something that asks the engine.
    pub fn free(&self) -> bool {
        self.asked.is_none() && !self.gone
    }

    pub fn ask(&mut self, ask: Ask, op: Op) -> Asks {
        (self.asked, self.problem) = (Some(ask), None);
        vec![(ask, op)]
    }

    /// Takes the answer to `ask` and says whether it is a yes.
    pub fn answered(&mut self, ask: Ask, result: Option<&R>) -> bool {
        if ask == QUIET {
            return false;
        }
        self.asked = None;
        self.problem = match result {
            Some(R::Error(e)) => Some(e.clone()),
            Some(_) => None,
            None => Some(problem("engine/bug", "The engine's answer has no result.")),
        };
        self.problem.is_none()
    }

    pub fn went(&mut self, gone: bool) {
        self.gone = gone;
        if gone {
            self.asked = None;
        }
    }

    /// The screen with what is common to all; `waits` is what an answer stands for.
    pub fn show(&mut self, name: &str, buttons: Vec<Button>, waits: What, content: Content) -> Option<api::Screen> {
        let wait = if self.gone { Some(What::Engine) } else { self.asked.map(|_| waits) };
        let mut screen = api::Screen {
            name: name.into(),
            version: self.version,
            buttons,
            problem: self.problem.clone(),
            wait: wait.map(|w| Wait { what: w as i32 }),
            now: String::new(),
            content: Some(content),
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

pub fn button(name: &str, can: bool, confirm: bool) -> Button {
    Button { name: name.into(), can, confirm }
}

/// The name of a device in the notices of the engine.
pub fn hex(id: &[u8]) -> String {
    id.iter().map(|b| format!("{b:02x}")).collect()
}
