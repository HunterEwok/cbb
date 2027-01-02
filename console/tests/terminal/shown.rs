// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app over an engine of the test on a terminal of 80 by 24 cells, and
//! what a person finds and presses in it.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use cbb_console::face::Face;
use cbb_console::layout::{Spot, What};
use cbb_console::stage::Stage;
use cbb_console::tasks::Tasks;
use cbb_console::{End, Said, channel};
use cbb_desk::engine::Engine;
use cbb_desk::log::Log;
use cbb_desk::model::App;
use cbb_desk::model::logic::Function;
use cbb_desk::settings::Settings;
use cbb_desk::ui::{Kind, Node, on_touch};
use cbb_desk::views::{Ui, plain};
use cbb_desk::words;
use ratatui_core::backend::TestBackend;
use ratatui_core::buffer::Buffer;
use ratatui_core::terminal::Terminal;
use ratatui_crossterm::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::fakes::FakeSystem;

/// A part of the page.
#[derive(Clone)]
pub struct Part {
    pub node: Rc<Node>,
    texts: Vec<String>,
    within: Vec<String>,
}

impl Part {
    pub fn can(&self) -> bool {
        self.node.enabled
    }
}

pub struct Shown {
    pub system: Rc<FakeSystem>,
    pub settings: Rc<Settings>,
    pub logged: Rc<RefCell<Vec<String>>>,
    pub app: Rc<App>,
    pub stage: RefCell<Stage>,
    terminal: RefCell<Terminal<TestBackend>>,
    /// The last drawing.
    pub cells: RefCell<Buffer>,
    tasks: Rc<Tasks>,
    heard: std::sync::mpsc::Receiver<Said>,
    changed: Rc<Cell<bool>>,
    pub over: Cell<Option<End>>,
}

/// The text in the cells, a wide sign once.
pub fn lines(cells: &Buffer) -> String {
    let line = |row: &[ratatui_core::buffer::Cell]| {
        let (mut line, mut covered) = (String::new(), 0);
        for cell in row {
            if covered > 0 {
                covered -= 1;
                continue;
            }
            line.push_str(cell.symbol());
            covered = unicode_width::UnicodeWidthStr::width(cell.symbol()).saturating_sub(1);
        }
        line.trim_end().to_owned()
    };
    cells.content.chunks(usize::from(cells.area.width)).map(line).collect::<Vec<_>>().join("\n")
}

/// Runs a test that waits for nothing but itself.
pub fn run(test: impl Future<Output = ()>) {
    let mut test = std::pin::pin!(test);
    let over = test.as_mut().poll(&mut Context::from_waker(Waker::noop()));
    assert!(matches!(over, Poll::Ready(())), "the test waits for what does not come");
}

impl Shown {
    pub fn new(engine: Rc<dyn Engine>, function: Box<dyn Function>, language: &str) -> Shown {
        Shown::with(engine, function, language, Face { colors: false, unicode: false }, (80, 24))
    }

    pub fn with(
        engine: Rc<dyn Engine>,
        function: Box<dyn Function>,
        language: &str,
        face: Face,
        (columns, rows): (u16, u16),
    ) -> Shown {
        words::speak(language);
        let logged: Rc<RefCell<Vec<String>>> = Rc::default();
        let log = Rc::new(Log::new(None));
        let keeps = logged.clone();
        log.also(move |line| keeps.borrow_mut().push(line.to_owned()));
        let settings = Rc::new(Settings::new(None, log.clone()));
        settings.set_error_details(Some(false));
        let system = Rc::new(FakeSystem::new());
        system.desktop.set(false);
        system.sign_in.set(None);
        let (says, heard) = channel();
        let tasks = Rc::new(Tasks::new(says));
        let app = App::new(engine, function, system.clone(), settings.clone(), log, tasks.spawn());
        let changed = Rc::new(Cell::new(true));
        let (one, other) = (changed.clone(), changed.clone());
        app.on_changed(move || one.set(true));
        on_touch(Rc::new(move || other.set(true)));
        let stage = RefCell::new(Stage::new(Ui::plain(app.clone()), face));
        let terminal = RefCell::new(Terminal::new(TestBackend::new(columns, rows)).expect("a terminal"));
        let cells = RefCell::default();
        Shown { system, settings, logged, app, stage, terminal, cells, tasks, heard, changed, over: Cell::default() }
    }

    /// Lets all that waits go on, and draws what came of it.
    pub fn draw(&self) {
        for _ in 0..1000 {
            while let Ok(said) = self.heard.try_recv() {
                match said {
                    Said::Woke(task) => self.tasks.goes_on(task),
                    Said::Ends(end) => self.over.set(Some(end)),
                    Said::Event(_) => unreachable!("the keys come by themselves"),
                }
            }
            if !self.changed.replace(false) {
                return;
            }
            let mut stage = self.stage.borrow_mut();
            let mut terminal = self.terminal.borrow_mut();
            let drawn = terminal.draw(|frame| {
                if let Some(cursor) = stage.draw(frame.buffer_mut()) {
                    frame.set_cursor_position(cursor);
                }
            });
            // The focus is kept by this: two that are one to it would take an Enter from each other.
            let spots = stage.spots();
            for (i, one) in spots.iter().enumerate().filter(|(_, s)| !s.id.is_empty()) {
                let same = spots[i + 1..].iter().find(|s| s.is(&one.id, &one.path));
                assert!(same.is_none(), "{} is there twice: {} {}", one.id, one.path, same.map_or("", |s| &s.path));
            }
            // The test terminal keeps what was under the second half of a wide sign, a real one does not.
            self.cells.replace(drawn.expect("the cells are drawn").buffer.clone());
        }
        panic!("the screen never comes to rest:\n{}", self.screen());
    }

    pub async fn now(&self) {
        self.changed.set(true);
        self.draw();
    }

    /// The lines of the terminal.
    pub fn screen(&self) -> String {
        lines(&self.cells.borrow())
    }

    /// Every part of the page, with the card of the chosen device beside the list.
    pub fn all(&self) -> Vec<Part> {
        fn under(node: &Rc<Node>, within: &[String], all: &mut Vec<Part>) -> Vec<String> {
            let at = all.len();
            all.push(Part { node: node.clone(), texts: vec![], within: within.to_vec() });
            let within: Vec<String> = within.iter().chain([&node.id]).cloned().collect();
            let texts = match &node.kind {
                Kind::Label(l) => vec![l.text.clone()],
                Kind::Check { text, .. } => vec![text.clone()],
                Kind::Panel(p) => p.kids.iter().flat_map(|kid| under(kid, &within, all)).collect(),
                Kind::Push(p) => under(&p.kid, &within, all),
                Kind::Scroll(kid) => under(kid, &within, all),
                _ => vec![],
            };
            all[at].texts = texts.iter().filter(|t| !t.is_empty()).cloned().collect();
            texts
        }
        let mut all = Vec::new();
        for page in plain::pages(&self.stage.borrow().ui, true) {
            under(&Rc::new(page), &[], &mut all);
        }
        all
    }

    pub fn parts(&self, id: &str) -> Vec<Part> {
        self.all().into_iter().filter(|p| p.node.id == id).collect()
    }

    pub fn the(&self, id: &str) -> Part {
        let mut all = self.parts(id);
        if all.len() > 1 {
            all.retain(|p| p.within.iter().any(|w| w == "question"));
        }
        assert_eq!(all.len(), 1, "{id}. The screen:\n{}", self.screen());
        all.remove(0)
    }

    pub fn has(&self, id: &str) -> bool {
        !self.parts(id).is_empty()
    }

    /// What the keys do not reach though it is on the page, and what has no word.
    pub fn nameless(&self) -> Vec<String> {
        let mut wrong = Vec::new();
        for part in self.all() {
            let works = matches!(
                part.node.kind,
                Kind::Push(_) | Kind::Field(_) | Kind::Switch { .. } | Kind::Pick { .. } | Kind::Check { .. }
            );
            if works && part.node.name.is_empty() && part.texts.is_empty() {
                wrong.push(format!("{} has no name", part.node.id));
            }
        }
        // The page as it is drawn, the card apart from the list.
        let ui = self.stage.borrow().ui.clone();
        let before = ui.card.get();
        let mut there = Vec::new();
        for card in [!before, before] {
            ui.card.set(card);
            self.changed.set(true);
            self.draw();
            there.extend(self.stage.borrow().spots().iter().map(|s| s.id.clone()));
        }
        let covered = self.app.sheets().len();
        for part in self.all().iter().skip_while(|p| covered > 0 && !p.node.key.starts_with("sheet")) {
            if matches!(
                part.node.kind,
                Kind::Push(_) | Kind::Field(_) | Kind::Switch { .. } | Kind::Pick { .. } | Kind::Check { .. }
            ) && !there.contains(&part.node.id)
            {
                wrong.push(format!("no key reaches {}", part.node.id));
            }
        }
        wrong
    }

    /// Writes the lines of the terminal to a file of the folder that `CBB_PICTURES` names.
    pub async fn picture(&self, name: &str) {
        let Some(folder) = std::env::var_os("CBB_PICTURES").filter(|f| !f.is_empty()) else { return };
        let ui = self.stage.borrow().ui.clone();
        let card = name.starts_with("dc-");
        if ui.card.replace(card) != card {
            self.now().await;
        }
        std::fs::write(Path::new(&folder).join(format!("{name}.txt")), self.screen()).expect("the picture is written");
    }

    // MARK: What a person does

    pub fn key(&self, code: KeyCode) {
        self.key_with(code, KeyModifiers::NONE);
    }

    pub fn key_with(&self, code: KeyCode, held: KeyModifiers) {
        let came = self.stage.borrow_mut().key(KeyEvent::new(code, held));
        match came {
            cbb_console::stage::Came::Nothing => {}
            cbb_console::stage::Came::Something => self.changed.set(true),
            cbb_console::stage::Came::Quits => self.over.set(Some(End::Left)),
        }
        self.draw();
    }

    pub fn paste(&self, text: &str) {
        let came = self.stage.borrow_mut().paste(text);
        self.changed.set(came != cbb_console::stage::Came::Nothing);
        self.draw();
    }

    /// What the focus is on.
    pub fn at(&self) -> String {
        self.stage.borrow().focused().map(|s| s.id.clone()).unwrap_or_default()
    }

    /// Goes to a part with the keys alone, as a person does.
    pub fn go(&self, id: &str) {
        self.go_where(id, |s| s.id == id);
    }

    /// The same for the part of this ID whose name begins so, as a device's.
    pub fn go_named(&self, id: &str, name: &str) {
        self.go_where(name, |s| s.id == id && s.name.starts_with(name));
    }

    fn go_where(&self, what: &str, is: impl Fn(&Spot) -> bool) {
        for _ in 0..200 {
            let there = self.stage.borrow().focused().is_some_and(|s| is(s) && s.enabled);
            if there {
                assert!(
                    self.stage.borrow().focused().is_some_and(|s| s.seen),
                    "{what} is out of sight:\n{}",
                    self.screen()
                );
                return;
            }
            self.key(KeyCode::Tab);
        }
        panic!("the keys do not reach {what}:\n{}", self.screen());
    }

    pub fn press(&self, id: &str) {
        self.go(id);
        self.key(KeyCode::Enter);
    }

    pub fn types(&self, text: &str) {
        for c in text.chars() {
            self.key(KeyCode::Char(c));
        }
    }

    /// What stands in the focused field.
    pub fn typed(&self) -> String {
        match self.stage.borrow().focused().map(|s| &s.what) {
            Some(What::Types { text, .. }) => text.clone(),
            _ => panic!("no field is in focus:\n{}", self.screen()),
        }
    }

    /// Chooses lines of the open menu by their texts.
    pub fn choose(&self, texts: &[&str]) {
        for text in texts {
            let lines: Vec<String> = {
                let stage = self.stage.borrow();
                let menu = stage.menu().unwrap_or_else(|| panic!("no menu is open:\n{}", self.screen()));
                let can = menu.lines().iter().filter(|l| l.does.is_some() || !l.lines.is_empty());
                can.map(|l| l.text.clone()).collect()
            };
            let at = lines.iter().position(|l| l == text).unwrap_or_else(|| panic!("no '{text}' among {lines:?}"));
            self.key(KeyCode::Home);
            for _ in 0..at {
                self.key(KeyCode::Down);
            }
            self.key(KeyCode::Enter);
        }
    }

    pub fn says(&self, text: &str) {
        assert!(self.screen().contains(text), "'{text}' is not on the screen:\n{}", self.screen());
    }
}
