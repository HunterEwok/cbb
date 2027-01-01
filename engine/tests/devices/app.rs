// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app on a device, with the shared logic of its screens (`screens/`) over
//! the real engine: what a person presses, and what they see then. The examples
//! of `screens/` have the engine's words written by hand; here they are its own.

use cbb_api::v1::screen::{Content, wait::What};
use cbb_api::v1::screen_input::{self, Input};
use cbb_api::v1::screen_press::With;
use cbb_engine::state::{Stateful, Timing};
use cbb_screens::Screens;

use super::*;

/// The screens, and what the app shows of the one that is open.
#[derive(Default)]
pub struct App {
    screens: Screens,
    pub shown: Option<api::Screen>,
    /// How many of the engine's events the screens have.
    heard: usize,
    /// The engine goes before its next answer arrives.
    pub loses: bool,
    /// How a process stands comes late: after what the engine says meanwhile.
    pub slow: bool,
    late: Vec<Input>,
    /// It brings watches in, which nobody is asked about.
    watches: bool,
}

impl App {
    /// The app knows the state of now, and the person opens a screen.
    pub fn opens(d: &Device, open: api::ScreenOpen) -> App {
        let mut app = App { watches: open.carries, ..App::default() };
        app.knows(d);
        app.takes(d, Input::Open(open));
        app
    }

    /// The person leaves the screen.
    pub fn closes(&mut self, d: &Device) {
        let screen = self.shown.take().unwrap().name;
        self.takes(d, Input::Close(api::ScreenClose { screen }));
    }

    /// Hears the app's state, as the apps do.
    pub fn knows(&mut self, d: &Device) {
        let engine: Arc<dyn Engine> = d.engine.clone();
        let stateful = Stateful::new(engine, Arc::new(|_| {}), Timing::default());
        let R::State(s) = stateful.call(Op::StateGet(api::StateGet {})).unwrap() else { panic!() };
        self.takes(d, Input::Event(api::Event { event: Some(E::StateChanged(s)) }));
    }

    /// Hands the input on, and the engine all that follows from it.
    pub fn takes(&mut self, d: &Device, input: Input) {
        let out = self.screens.take(api::ScreenInput { input: Some(input) });
        assert_eq!(out.bug, None);
        self.shown = out.screens.into_iter().next().or(self.shown.take());
        if let Some(api::Screen { now, content: Some(Content::Joining(j)), .. }) = &self.shown {
            let asks = j.step() == api::joining_screen::Step::Asks && !self.watches;
            assert!(!asks || now.is_empty(), "the person decides, not the app: {:?}", self.shown);
        }
        for r in out.requests {
            let op = r.op.unwrap();
            let late = self.slow && matches!(op, Op::ProcessNext(_));
            let result = d.engine.call(op).unwrap_or_else(R::Error);
            if std::mem::take(&mut self.loses) {
                return;
            }
            let answer = Input::Answer(api::Response { id: r.id, result: Some(result) });
            if late {
                self.late.push(answer);
                continue;
            }
            self.hears(d);
            self.takes(d, answer);
        }
    }

    /// What was late arrives.
    pub fn arrives(&mut self, d: &Device) {
        self.slow = false;
        for answer in std::mem::take(&mut self.late) {
            self.takes(d, answer);
        }
    }

    /// What the engine said of its processes meanwhile.
    pub fn hears(&mut self, d: &Device) {
        let new = d.events.lock().unwrap()[self.heard..].to_vec();
        self.heard += new.len();
        for e in new.into_iter().filter(|e| matches!(e, E::Process(_))) {
            self.takes(d, Input::Event(api::Event { event: Some(e) }));
        }
    }

    /// Hears the engine until the screen is as `f` wants it.
    pub fn sees(&mut self, d: &Device, what: &str, f: impl Fn(&App) -> bool) {
        let end = Instant::now() + LONG;
        loop {
            self.hears(d);
            if f(self) {
                return;
            }
            let lines = d.lines.lock().unwrap().clone();
            assert!(Instant::now() < end, "{}: never {what}: {:?}\n{lines:#?}", d.name, self.shown);
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn presses(&mut self, d: &Device, button: &str, with: Option<With>) {
        let shown = self.shown.as_ref().unwrap();
        assert!(shown.buttons.iter().any(|b| b.name == button && b.can), "{button}: {shown:?}");
        let (screen, version) = (shown.name.clone(), shown.version);
        self.takes(d, Input::Press(api::ScreenPress { screen, version, button: button.into(), with }));
    }

    /// The engine stops, and the app finds it again as it is then.
    pub fn restarts(&mut self, d: &mut Device) {
        self.takes(d, Input::EngineGone(screen_input::EngineGone {}));
        assert_eq!(self.waits(), Some(What::Engine));
        d.restart();
        self.knows(d);
        self.takes(d, Input::EngineBack(screen_input::EngineBack {}));
    }

    pub fn content_of(&self) -> &Content {
        self.shown.as_ref().unwrap().content.as_ref().unwrap()
    }

    pub fn waits(&self) -> Option<What> {
        self.shown.as_ref().unwrap().wait.map(|w| w.what())
    }

    /// Why the last step did not work, once the screen waits for nothing.
    pub fn problem(&self) -> &str {
        let shown = self.shown.as_ref().unwrap();
        assert_eq!(shown.wait, None, "{shown:?}");
        shown.problem.as_ref().map_or("", |p| &p.code)
    }

    /// What a screen of AD, IN, JN or JI shows.
    pub fn joining(&self) -> &api::JoiningScreen {
        match self.content_of() {
            Content::Joining(j) => j,
            other => panic!("{other:?}"),
        }
    }
}
