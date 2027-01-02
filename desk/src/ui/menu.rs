// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The lines of a menu.

use std::rc::Rc;

use super::node::Act;

/// A line of a menu.
#[derive(Clone, Default)]
pub struct Line {
    /// Empty for a line between groups.
    pub text: String,
    pub does: Option<Act>,
    /// It has a mark before it or a place for one.
    pub on: Option<bool>,
    /// Its name for the tests.
    pub id: String,
    pub lines: Vec<Line>,
}

/// A line that does something.
pub fn line(text: impl Into<String>, does: impl Fn() + 'static) -> Line {
    Line { text: text.into(), does: Some(Rc::new(does)), ..Default::default() }
}

/// A line that only says something.
pub fn says(text: impl Into<String>) -> Line {
    Line { text: text.into(), ..Default::default() }
}

/// A line between groups.
pub fn between() -> Line {
    Line::default()
}

impl Line {
    pub fn id(self, id: impl Into<String>) -> Line {
        Line { id: id.into(), ..self }
    }

    pub fn on(self, on: bool) -> Line {
        Line { on: Some(on), ..self }
    }

    /// More lines behind it.
    pub fn lines(self, lines: Vec<Line>) -> Line {
        Line { lines, ..self }
    }
}
