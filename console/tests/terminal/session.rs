// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app as `cbb ui` runs it, with what a terminal can do in the place of a
//! desktop: files by their paths, links that are said, copies to the clipboard
//! of the terminal.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::Sender;

use cbb_console::face::Face;
use cbb_console::{End, Said, Session, Start, channel};
use cbb_desk::api::{AppState, EngineStatusResult};
use cbb_desk::engine::Failure;
use cbb_screens::Screens;
use ratatui_core::backend::TestBackend;
use ratatui_core::terminal::Terminal;
use ratatui_crossterm::crossterm::event::{Event, KeyCode, KeyEvent};

use super::fakes::{FakeEngine, Folder};
use super::shown::lines;
use super::states::{devices, group};

struct Ran {
    session: RefCell<Session>,
    terminal: RefCell<Terminal<TestBackend>>,
    says: Sender<Said>,
    copied: Rc<RefCell<String>>,
    folder: Folder,
}

impl Ran {
    fn new(state: AppState) -> Ran {
        let folder = Folder::new();
        let start = Start {
            socket: folder.join("no.sock"),
            language: "en",
            settings: folder.join("c/ui.json"),
            log: folder.join("s/ui.log"),
            home: folder.to_path_buf(),
            details: true,
            owner: None,
            allows: |_| Ok(()),
            cbb: vec!["true".into()],
            root: false,
        };
        let copied: Rc<RefCell<String>> = Rc::default();
        let (ends, keeps) = (channel(), copied.clone());
        let says = ends.0.clone();
        let copies = move |text: &str| keeps.borrow_mut().push_str(text);
        let face = Face { colors: true, unicode: true };
        let engine = FakeEngine::new(state);
        let session = Session::new(&start, face, engine, Box::new(Screens::default()), ends, copies);
        session.app.start();
        let terminal = RefCell::new(Terminal::new(TestBackend::new(80, 24)).expect("a terminal"));
        let ran = Ran { session: RefCell::new(session), terminal, says, copied, folder };
        assert_eq!(ran.goes_on(), None);
        ran
    }

    /// Until nothing is left to do.
    fn goes_on(&self) -> Option<End> {
        let mut session = self.session.borrow_mut();
        loop {
            session.draw(&mut self.terminal.borrow_mut()).expect("it is drawn");
            if let Some(end) = session.rest() {
                return Some(end);
            }
            if !session.changed() {
                return None;
            }
        }
    }

    fn key(&self, code: KeyCode) -> Option<End> {
        self.says.send(Said::Event(Event::Key(KeyEvent::from(code)))).expect("the app listens");
        self.goes_on()
    }

    fn go(&self, id: &str) {
        for _ in 0..100 {
            if self.session.borrow().stage.focused().is_some_and(|s| s.id == id && s.enabled) {
                assert_eq!(self.key(KeyCode::Enter), None);
                return;
            }
            self.key(KeyCode::Tab);
        }
        panic!("the keys do not reach {id}:\n{}", self.screen());
    }

    fn types(&self, text: &str) {
        self.says.send(Said::Event(Event::Paste(text.into()))).expect("the app listens");
        self.goes_on();
    }

    fn screen(&self) -> String {
        lines(self.terminal.borrow().backend().buffer())
    }

    fn says(&self, text: &str) {
        assert!(self.screen().contains(text), "'{text}' is not on the screen:\n{}", self.screen());
    }

    /// Runs a wish of the app, and what the person does meanwhile.
    fn asks<T: 'static>(&self, asked: impl Future<Output = T> + 'static, person: impl FnOnce()) -> T {
        let got = Rc::new(RefCell::new(None));
        let puts = got.clone();
        let app = self.session.borrow().app.clone();
        app.go(async move {
            let answer = asked.await;
            puts.replace(Some(answer));
        });
        self.goes_on();
        person();
        got.take().expect("the app has its answer")
    }
}

fn alone() -> AppState {
    AppState { revision: 1, engine: Some(EngineStatusResult::default()), ..AppState::default() }
}

#[test]
fn a_link_is_said_and_a_copy_goes_to_the_terminal() {
    let ran = Ran::new(alone());
    ran.go("settings");
    ran.go("source");
    ran.says("Open this page in a browser:");
    ran.says("https://");
    assert_eq!(ran.key(KeyCode::Esc), None);
    ran.says("Settings");
    ran.session.borrow().app.system.copy_text("text");
    assert_eq!(*ran.copied.borrow(), "\x1b]52;c;dGV4dA==\x07");
    // What the person chose stays for the next time.
    ran.go("errorDetails");
    assert!(
        std::fs::read_to_string(ran.folder.join("c/ui.json")).is_ok_and(|s| s.contains("rror")),
        "{}",
        ran.screen()
    );
}

#[test]
fn files_are_named_by_their_paths() {
    let ran = Ran::new(group(devices([(2, "Phone")])));
    let system = ran.session.borrow().app.system.clone();
    assert!(!system.has_camera() && !system.prints());
    let file = ran.folder.join("a file.txt");
    std::fs::write(&file, "x").expect("the file");
    let sends = |folder: bool, typed: &str| {
        ran.asks(system.pick_files(folder), || {
            ran.types(typed);
            ran.key(KeyCode::Enter);
        })
    };
    assert_eq!(sends(false, "~/a file.txt"), std::slice::from_ref(&file));
    assert_eq!(sends(true, "/a '/b c'"), [Path::new("/a"), Path::new("/b c")]);
    // The question closed, nothing is sent.
    assert!(ran.asks(system.pick_files(false), || _ = ran.key(KeyCode::Esc)).is_empty());
    assert_eq!(ran.asks(system.pick_invitation(), || _ = ran.key(KeyCode::Esc)), None);
    let chosen = ran.asks(system.pick_invitation(), || {
        ran.types("~/a file.txt");
        ran.key(KeyCode::Enter);
    });
    assert_eq!(chosen, Some(file));

    let saves = |typed: &str| {
        ran.asks(system.save_invitation("cbb://invite"), || {
            ran.says("invitation.cbb");
            for _ in 0.."invitation.cbb".len() {
                ran.key(KeyCode::Backspace);
            }
            ran.types(typed);
            ran.key(KeyCode::Enter);
        })
    };
    assert!(saves("~/new.cbb").is_ok());
    assert!(matches!(saves("~/new.cbb"), Err(Failure::Said(why, _)) if why.contains("already")));
    assert!(
        matches!(saves("~/no/new.cbb"), Err(Failure::Said(why, detail)) if why.contains("not saved") && detail.contains("no/new.cbb"))
    );
}

#[test]
fn an_update_ends_the_app_for_a_while() {
    let ran = Ran::new(alone());
    let app = ran.session.borrow().app.clone();
    let system = app.system.clone();
    app.go(async move { _ = system.update().await });
    assert_eq!(ran.goes_on(), Some(End::Updates));
    let ran = Ran::new(alone());
    assert_eq!(ran.key(KeyCode::Char('q')), Some(End::Left));
}

#[test]
fn the_loop_serves_until_the_end() {
    let ran = Ran::new(alone());
    for said in [Said::Event(Event::Resize(80, 24)), Said::Event(Event::FocusLost), Said::Ends(End::Left)] {
        ran.says.send(said).expect("the app listens");
    }
    let end = ran.session.borrow_mut().serve(&mut ran.terminal.borrow_mut());
    assert_eq!(end.expect("it serves"), End::Left);
}
