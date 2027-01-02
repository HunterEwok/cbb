// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb's app in a terminal (docs/apps.md, "The console app"): the screens of
//! desk/, which the Linux app draws in a window, as lines of text with keys.
//! For computers and routers without a desktop, and over SSH.

pub mod face;
pub mod layout;
pub mod menu;
pub mod stage;
pub mod system;
pub mod tasks;
mod terminal;
mod words;

use std::cell::Cell;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use cbb_desk::engine::Engine;
use cbb_desk::log::Log;
use cbb_desk::model::App;
use cbb_desk::model::logic::Function;
use cbb_desk::settings::Settings;
use cbb_desk::ui::{on_touch, touch};
use cbb_desk::views::Ui;
use cbb_desk::{t, words as texts};
use ratatui_core::backend::Backend;
use ratatui_core::terminal::Terminal;
use ratatui_crossterm::crossterm::event::{Event, KeyEventKind};

use face::Face;
use stage::{Came, Stage};
use system::Console;
use tasks::Tasks;

pub use cbb_desk::system::PasteConsent;
pub use terminal::{is_there, run};

/// Texts that tell how long ago something was go on with the time.
const MINUTE: Duration = Duration::from_secs(30);
/// How often something that turns goes on. Each step goes over the SSH connection.
const TURN: Duration = Duration::from_millis(250);

/// What `cbb ui` begins with.
pub struct Start {
    /// The service's socket for administrators where the user reaches it, else the one for everybody.
    pub socket: PathBuf,
    /// The language of the command line, so that the two never mix.
    pub language: &'static str,
    /// What the app keeps for the person, and its log.
    pub settings: PathBuf,
    pub log: PathBuf,
    /// The folder that `~` means.
    pub home: PathBuf,
    /// Errors show their details, unless Settings say otherwise.
    pub details: bool,
    /// Who ran it with sudo: what they save is theirs.
    pub owner: Option<(u32, u32)>,
    /// Keeps what the person allows a remote paste in their session, as `cbb paste-receive` does.
    pub allows: fn(PasteConsent) -> Result<(), String>,
    /// How this cbb is run for the same service: the program and its first arguments.
    pub cbb: Vec<OsString>,
    /// It may change what the system allows the service.
    pub root: bool,
}

/// Why it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Left,
    /// The person wants the update: it runs in this terminal, and the app begins anew.
    Updates,
}

/// What comes to the one thread of the app.
pub enum Said {
    /// A task can go on.
    Woke(u64),
    Event(Event),
    Ends(End),
}

/// The app as it runs, without the terminal.
pub struct Session {
    pub app: Rc<App>,
    pub stage: Stage,
    tasks: Rc<Tasks>,
    heard: Receiver<Said>,
    changed: Rc<Cell<bool>>,
}

impl Session {
    pub fn new(
        start: &Start,
        face: Face,
        engine: Rc<dyn Engine>,
        logic: Box<dyn Function>,
        (says, heard): (Sender<Said>, Receiver<Said>),
        copies: impl Fn(&str) + 'static,
    ) -> Session {
        texts::speak(start.language);
        let log = Rc::new(Log::new(Some(start.log.clone())));
        let settings = Rc::new(Settings::new(Some(start.settings.clone()), log.clone()));
        let tasks = Rc::new(Tasks::new(says.clone()));
        let system = Rc::new(Console::new(says, start, Box::new(copies)));
        let app = App::new(engine, logic, system.clone(), settings, log, tasks.spawn());
        system.of(&app);
        app.tell.details_unless_set(start.details);
        app.tell.instead(
            "host/authorize",
            t!("Only the administrator may do this here. Leave with Ctrl+C and open it again with: sudo cbb ui"),
        );
        let changed = Rc::new(Cell::new(true));
        let (one, other) = (changed.clone(), changed.clone());
        app.on_changed(move || one.set(true));
        on_touch(Rc::new(move || other.set(true)));
        let stage = Stage::new(Ui::plain(app.clone()), face);
        Session { app, stage, tasks, heard, changed }
    }

    /// Runs until the person leaves.
    pub fn serve<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<End>
    where
        B::Error: Send + Sync + 'static,
    {
        self.app.start();
        loop {
            self.draw(terminal)?;
            let wait = if self.stage.turns() { TURN } else { MINUTE };
            let first = match self.heard.recv_timeout(wait) {
                Ok(said) => said,
                Err(RecvTimeoutError::Timeout) => {
                    self.stage.tick();
                    touch();
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return Ok(End::Left),
            };
            if let Some(end) = self.take(first).or_else(|| self.rest()) {
                return Ok(end);
            }
        }
    }

    /// Takes what came meanwhile, up to what changes the screen: the next key
    /// is for what this one brought there.
    pub fn rest(&mut self) -> Option<End> {
        while !self.changed.get() {
            let Ok(said) = self.heard.try_recv() else { return None };
            if let Some(end) = self.take(said) {
                return Some(end);
            }
        }
        None
    }

    /// Whether the screen is to be drawn again.
    pub fn changed(&self) -> bool {
        self.changed.get()
    }

    fn take(&mut self, said: Said) -> Option<End> {
        let came = match said {
            Said::Woke(task) => {
                self.tasks.goes_on(task);
                Came::Nothing
            }
            Said::Event(Event::Key(key)) if key.kind != KeyEventKind::Release => self.stage.key(key),
            Said::Event(Event::Paste(text)) => self.stage.paste(&text),
            Said::Event(Event::Resize(..)) => Came::Something,
            Said::Event(_) => Came::Nothing,
            Said::Ends(end) => return Some(end),
        };
        match came {
            Came::Quits => return Some(End::Left),
            Came::Something => self.changed.set(true),
            Came::Nothing => {}
        }
        None
    }

    /// Draws the screen where something on it changed.
    pub fn draw<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()>
    where
        B::Error: Send + Sync + 'static,
    {
        if !self.changed.replace(false) {
            return Ok(());
        }
        let stage = &mut self.stage;
        let drawn = terminal.draw(|frame| {
            if let Some(cursor) = stage.draw(frame.buffer_mut()) {
                frame.set_cursor_position(cursor);
            }
        });
        drawn.map(|_| ()).map_err(io::Error::other)
    }
}

/// A channel for all that comes to the app.
pub fn channel() -> (Sender<Said>, Receiver<Said>) {
    mpsc::channel()
}
