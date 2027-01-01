// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The screen MV of the apps (`screens/`) over the real engine: what a person
//! presses, from the opening to the end, also when the engine starts anew in
//! the middle. The examples of `screens/` have the engine's words written by
//! hand; here they are its own.

use cbb_api::v1::move_screen::Step;
use cbb_api::v1::screen::Content;
use cbb_api::v1::screen_input::{self, Input};
use cbb_api::v1::screen_press::{DeviceChoice, With};
use cbb_engine::Engine;
use cbb_engine::state::{Stateful, Timing};
use cbb_screens::{Screens, names};

use super::*;

/// The app on a device: the screens, and what it shows of MV.
#[derive(Default)]
struct App {
    screens: Screens,
    shown: Option<api::Screen>,
    /// How many of the engine's events the screens have.
    heard: usize,
    /// The engine goes before its next answer arrives.
    loses: bool,
}

impl App {
    /// The app knows the state of now, and the person opens MV.
    fn opens(d: &Device) -> App {
        let mut app = App::default();
        app.knows(d);
        app.takes(d, Input::Open(api::ScreenOpen { screen: names::MV.into(), ..Default::default() }));
        app
    }

    /// Hears the app's state, as the apps do.
    fn knows(&mut self, d: &Device) {
        let engine: Arc<dyn Engine> = d.engine.clone();
        let stateful = Stateful::new(engine, Arc::new(|_| {}), Timing::default());
        let R::State(s) = stateful.call(Op::StateGet(api::StateGet {})).unwrap() else { panic!() };
        self.takes(d, Input::Event(api::Event { event: Some(E::StateChanged(s)) }));
    }

    /// Hands the input on, and the engine all that follows from it.
    fn takes(&mut self, d: &Device, input: Input) {
        let out = self.screens.take(api::ScreenInput { input: Some(input) });
        assert_eq!(out.bug, None);
        self.shown = out.screens.into_iter().next().or(self.shown.take());
        for r in out.requests {
            let result = d.engine.call(r.op.unwrap()).unwrap_or_else(R::Error);
            if std::mem::take(&mut self.loses) {
                return;
            }
            self.hears(d);
            self.takes(d, Input::Answer(api::Response { id: r.id, result: Some(result) }));
        }
    }

    /// What the engine said of its processes meanwhile.
    fn hears(&mut self, d: &Device) {
        let new = d.events.lock().unwrap()[self.heard..].to_vec();
        self.heard += new.len();
        for e in new.into_iter().filter(|e| matches!(e, E::Process(_))) {
            self.takes(d, Input::Event(api::Event { event: Some(e) }));
        }
    }

    fn presses(&mut self, d: &Device, button: &str, with: Option<With>) {
        let shown = self.shown.as_ref().unwrap();
        assert!(shown.buttons.iter().any(|b| b.name == button && b.can), "{button}: {shown:?}");
        let (screen, version) = (names::MV.into(), shown.version);
        self.takes(d, Input::Press(api::ScreenPress { screen, version, button: button.into(), with }));
    }

    /// The engine stops, and the app finds it again as it is then.
    fn restarts(&mut self, d: &mut Device) {
        self.takes(d, Input::EngineGone(screen_input::EngineGone {}));
        let what = self.shown.as_ref().unwrap().wait.unwrap().what();
        assert_eq!(what, api::screen::wait::What::Engine);
        d.restart();
        self.knows(d);
        self.takes(d, Input::EngineBack(screen_input::EngineBack {}));
    }

    fn content(&self) -> &api::MoveScreen {
        match self.shown.as_ref().unwrap().content.as_ref().unwrap() {
            Content::Move(m) => m,
            other => panic!("{other:?}"),
        }
    }

    /// The step of the screen, and why the last one did not work.
    fn at(&self) -> (Step, &str) {
        let shown = self.shown.as_ref().unwrap();
        assert_eq!(shown.wait, None, "{shown:?}");
        (self.content().step(), shown.problem.as_ref().map_or("", |p| &p.code))
    }

    /// The devices of the list by their names, and whether each stays.
    fn devices(&self) -> Vec<(&str, bool)> {
        let rows = self.content().devices.iter();
        let mut rows: Vec<_> = rows.map(|r| (r.device.as_ref().unwrap().name.as_str(), r.stays)).collect();
        rows.sort_unstable();
        rows
    }

    /// From the first step to the new recovery key, which it returns.
    fn gives(&mut self, d: &Device, key: &str) -> String {
        if self.at().0 == Step::KeysInFile {
            self.presses(d, names::mv::KEYS_IN_FILE, None);
        }
        assert_eq!(self.at().0, Step::Key);
        self.presses(d, names::mv::KEY_SHEET, Some(sheet(key)));
        assert_eq!(self.at(), (Step::Devices, ""));
        self.presses(d, names::mv::DEVICES_NEXT, None);
        assert_eq!(self.at(), (Step::NewKey, ""));
        self.content().key.as_ref().unwrap().text.join("\n")
    }
}

fn sheet(key: &str) -> With {
    With::Sheet(Sheet { sheet: Some(answer::sheet::Sheet::Text(key.into())) })
}

#[test]
fn a_member_moves_the_group_by_the_screen() {
    let (host, one, key) = two("screen");
    let tab = Device::new("screen", "iPad");
    joins(&host, &tab);
    finds(&one, &[(&records(&host), 7, "Mac")]);
    let mut app = App::opens(&one);
    assert!(!app.content().restores);
    assert_eq!(app.at(), (Step::KeysInFile, ""));
    app.presses(&one, names::mv::KEYS_IN_FILE, None);
    app.presses(&one, names::mv::KEY_SHEET, Some(sheet("no key")));
    assert_eq!(app.at(), (Step::Key, "recovery/sheet"));
    app.presses(&one, names::mv::KEY_SHEET, Some(sheet(&key)));
    assert_eq!(app.at(), (Step::Devices, ""));
    assert_eq!(app.devices(), [("Mac", true), ("Pixel", true), ("iPad", true)]);
    let out = With::Device(DeviceChoice { device: me(&tab), stays: false });
    app.presses(&one, names::mv::DEVICE, Some(out));
    assert_eq!(app.devices(), [("Mac", true), ("Pixel", true), ("iPad", false)]);
    app.presses(&one, names::mv::DEVICES_NEXT, None);
    assert_eq!(app.at(), (Step::NewKey, ""));
    let new = app.content().key.as_ref().unwrap().text.join("\n");
    assert_ne!(new, key);
    member(&one);

    // The person does not confirm it, and then does.
    one.person.says(Some(Unopened::Declined));
    app.presses(&one, names::mv::NEW_KEY_SAVED, None);
    assert_eq!(app.at(), (Step::Devices, "owner/declined"));
    one.person.says(None);
    app.presses(&one, names::mv::MOVE_AGAIN, None);
    assert_eq!(app.at(), (Step::Done, ""));
    assert_eq!((one.hello().role(), group(&one)), (Role::Root, vec!["Mac".to_owned(), "Pixel".to_owned()]));

    // The key that the screen showed is the group's.
    let back = Device::new("screen", "Watch");
    finds(&back, &[(&records(&one), 8, "Pixel")]);
    let (process, _, _) = shown(&back, &new);
    back.close(&process);
}

#[test]
fn a_device_in_no_group_restores_it_by_the_screen() {
    let (host, one, key) = two("screen-new");
    let copy = records(&host);
    host.engine.close();
    one.engine.close();
    let new = Device::new("screen-new", "iPad");
    finds(&new, &[(&copy, 7, "Mac")]);
    let mut app = App::opens(&new);
    assert!(app.content().restores);
    app.gives(&new, &key);
    app.presses(&new, names::mv::NEW_KEY_SKIP, None);
    assert_eq!(app.at(), (Step::Done, ""));
    assert_eq!((new.hello().role(), group(&new).len()), (Role::Root, 3));
}

/// The engine starts anew at each step. Nothing moved by then, so the person
/// reads that and begins again with the same key.
#[test]
fn the_engine_starts_anew_before_the_move() {
    let (_host, mut one, key) = two("screen-anew");
    let mut app = App::opens(&one);
    app.presses(&one, names::mv::KEYS_IN_FILE, None);
    app.presses(&one, names::mv::KEY_SHEET, Some(sheet(&key)));
    app.restarts(&mut one);
    assert_eq!(app.at(), (Step::Key, "move/interrupted"));
    member(&one);
    let first = app.gives(&one, &key);
    app.restarts(&mut one);
    assert_eq!(app.at(), (Step::Key, "move/interrupted"));
    member(&one);

    // The power goes as the move is written.
    let second = app.gives(&one, &key);
    assert_ne!(first, second);
    faults::at(0, How::Dies);
    app.loses = true;
    app.presses(&one, names::mv::NEW_KEY_SAVED, None);
    assert!(!faults::off(), "it was written");
    app.restarts(&mut one);
    assert_eq!(app.at(), (Step::Key, "move/interrupted"));
    member(&one);
    app.gives(&one, &key);
    app.presses(&one, names::mv::NEW_KEY_SAVED, None);
    assert_eq!(app.at(), (Step::Done, ""));
    assert_eq!(one.hello().role(), Role::Root);
}

/// The group moved, and the engine stopped before it could say so: the screen
/// is at its end, and asks for no key that is used.
#[test]
fn the_engine_starts_anew_after_the_move() {
    let (_host, mut one, key) = two("screen-after");
    let mut app = App::opens(&one);
    app.gives(&one, &key);
    app.loses = true;
    app.presses(&one, names::mv::NEW_KEY_SAVED, None);
    assert_eq!(app.content().step(), Step::NewKey);
    app.restarts(&mut one);
    assert_eq!(app.at(), (Step::Done, ""));
    assert_eq!(one.hello().role(), Role::Root);
}
