// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app that an update put in the place of this one: it goes on as the new
//! one, at once when the person pressed Update, else when nobody uses the
//! window.

use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use cbb_desk::log::Log;
use gtk::glib;

use super::QUIET;

const EVERY: Duration = Duration::from_secs(600);

/// The program to go on with, and whether its window opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    pub program: PathBuf,
    pub quiet: bool,
}

impl Next {
    /// Takes the place of this process; gives back only a failure.
    pub fn run(&self) -> std::io::Error {
        use std::os::unix::process::CommandExt;
        let mut command = std::process::Command::new(&self.program);
        if self.quiet {
            command.arg(QUIET);
        }
        command.exec()
    }
}

/// What tells one file from another that lies in its place.
type Mark = (u64, u64, i64);

#[derive(Clone)]
pub struct Renewal(Rc<Inside>);

struct Inside {
    program: PathBuf,
    mine: Mark,
    /// Whether the window shows, and whether the person uses it now.
    used: Box<dyn Fn() -> (bool, bool)>,
    end: Box<dyn Fn()>,
    log: Rc<Log>,
    next: RefCell<Option<Next>>,
}

/// The program as it lies there; nothing while an installer moves it.
fn mark(program: &Path) -> Option<Mark> {
    fs::metadata(program).ok().map(|m| (m.ino(), m.len(), m.mtime()))
}

impl Renewal {
    pub fn new(used: impl Fn() -> (bool, bool) + 'static, end: impl Fn() + 'static, log: Rc<Log>) -> Option<Renewal> {
        let renewal = Renewal::of(std::env::current_exe().ok()?, used, end, log)?;
        let looks = Rc::downgrade(&renewal.0);
        glib::timeout_add_local(EVERY, move || match looks.upgrade() {
            Some(inside) => {
                Renewal(inside).look(false);
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        Some(renewal)
    }

    pub fn of(
        program: PathBuf,
        used: impl Fn() -> (bool, bool) + 'static,
        end: impl Fn() + 'static,
        log: Rc<Log>,
    ) -> Option<Renewal> {
        let mine = mark(&program)?;
        let inside = Inside { program, mine, used: Box::new(used), end: Box::new(end), log, next: RefCell::default() };
        Some(Renewal(Rc::new(inside)))
    }

    /// Goes on as the program that lies there now, where it is another one.
    /// With `now` the person pressed Update, and waits for the new app.
    pub fn look(&self, now: bool) {
        let Inside { program, mine, used, end, log, next } = &*self.0;
        let (shows, in_use) = used();
        if mark(program).is_none_or(|there| there == *mine) || (!now && in_use) {
            return;
        }
        log.write("the app was updated: it starts again");
        next.replace(Some(Next { program: program.clone(), quiet: !now && !shows }));
        end();
    }

    pub fn next(&self) -> Option<Next> {
        self.0.next.borrow().clone()
    }
}

#[cfg(test)]
mod tests;
