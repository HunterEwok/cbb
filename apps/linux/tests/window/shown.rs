// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app's window over an engine of the test, and what a person finds and
//! presses in it.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use cbb_desk::engine::Engine;
use cbb_desk::log::Log;
use cbb_desk::model::App;
use cbb_desk::model::logic::Function;
use cbb_desk::settings::Settings;
use cbb_desktop::guard;
use cbb_desktop::shell::stage::Stage;
use cbb_desktop::ui::menu::Line;
use cbb_desktop::ui::{Chord, Key, Kind, Node, live};
use gtk::glib;
use gtk::prelude::*;

use super::fakes::FakeSystem;

/// A part of the window.
#[derive(Clone)]
pub struct Part {
    pub node: Rc<Node>,
    pub widget: gtk::Widget,
    /// The text in it, with all below.
    texts: Vec<String>,
    /// The IDs of what it is in.
    within: Vec<String>,
}

impl Part {
    pub fn can(&self) -> bool {
        self.widget.is_sensitive()
    }

    pub fn text(&self) -> String {
        self.texts.join(" ")
    }

    /// Does what a click on it does.
    pub fn press(&self) {
        let Kind::Push(push) = &self.node.kind else { panic!("{} is no button", self.node.id) };
        (push.does.as_ref().expect("it does something"))();
        cbb_desk::ui::touch();
    }
}

pub struct Shown {
    pub system: Rc<FakeSystem>,
    pub settings: Rc<Settings>,
    pub logged: Rc<RefCell<Vec<String>>>,
    pub app: Rc<App>,
    pub stage: Rc<Stage>,
    pub window: gtk::Window,
}

impl Shown {
    pub fn new(engine: Rc<dyn Engine>, function: Box<dyn Function>, language: &str) -> Shown {
        Shown::with(engine, function, language, |_| {})
    }

    pub fn with(
        engine: Rc<dyn Engine>,
        function: Box<dyn Function>,
        language: &str,
        first: impl FnOnce(&Settings),
    ) -> Shown {
        adw::init().expect("a display: run the tests with xvfb-run");
        let logged: Rc<RefCell<Vec<String>>> = Rc::default();
        let log = Rc::new(Log::new(None));
        let keeps = logged.clone();
        log.also(move |line| keeps.borrow_mut().push(line.to_owned()));
        let settings = Rc::new(Settings::new(None, log.clone()));
        settings.set_language(language);
        settings.set_appearance("light");
        settings.set_error_details(Some(false));
        first(&settings);
        let system = Rc::new(FakeSystem::new());
        let app = App::new(engine, function, system.clone(), settings.clone(), log, guard::spawn());
        let stage = Stage::new(&app, Rc::new(|_| gtk::Label::new(Some("the camera")).upcast()));
        let window = gtk::Window::builder().default_width(1000).default_height(760).child(&stage.root).build();
        window.present();
        Shown { system, settings, logged, app, stage, window }
    }

    /// The window as it is once all that waited was drawn.
    pub async fn now(&self) {
        settle().await;
        self.stage.draw();
        settle().await;
    }

    /// The window once the next frames gave every part its place.
    pub async fn laid(&self) {
        glib::timeout_future(Duration::from_millis(60)).await;
    }

    pub fn all(&self) -> Vec<Part> {
        fn under(live: &live::Live, within: &[String], all: &mut Vec<Part>) -> Vec<String> {
            let node = live.node();
            let at = all.len();
            let part = Part { node: node.clone(), widget: live.widget.clone(), texts: vec![], within: within.to_vec() };
            all.push(part);
            let mut texts = match &node.kind {
                Kind::Label(l) if !l.text.is_empty() => vec![l.text.clone()],
                Kind::Check { text, .. } => vec![text.clone()],
                _ => vec![],
            };
            let within: Vec<String> = within.iter().chain([&node.id]).cloned().collect();
            texts.extend(live.kids.iter().flat_map(|kid| under(kid, &within, all)));
            all[at].texts.clone_from(&texts);
            texts
        }
        let mut all = Vec::new();
        self.stage.with(|live| under(live, &[], &mut all));
        all
    }

    pub fn parts(&self, id: &str) -> Vec<Part> {
        self.all().into_iter().filter(|p| p.node.id == id).collect()
    }

    pub fn the(&self, id: &str) -> Part {
        let mut all = self.parts(id);
        if all.len() > 1 && self.has("question") {
            // The yes of a question has the name of the button that asked it.
            all.retain(|p| p.within.iter().any(|w| w == "question"));
        }
        assert_eq!(all.len(), 1, "{id}. The window:\n{}", self.text());
        all.remove(0)
    }

    pub fn has(&self, id: &str) -> bool {
        !self.parts(id).is_empty()
    }

    /// What a person can press or fill in, but a screen reader has no word for.
    pub fn nameless(&self) -> Vec<String> {
        let all = self.all();
        let nameless = all.iter().filter(|p| {
            let works = matches!(
                p.node.kind,
                Kind::Push(_) | Kind::Field(_) | Kind::Switch { .. } | Kind::Pick { .. } | Kind::Check { .. }
            );
            works && p.node.name.is_empty() && p.texts.iter().all(String::is_empty)
        });
        nameless.map(|p| format!("{} {} has no name", p.widget.type_().name(), p.node.id)).collect()
    }

    /// What the part says, with all in it.
    pub fn text_of(&self, id: &str) -> String {
        self.the(id).text()
    }

    pub fn text(&self) -> String {
        self.all().first().map(|p| p.texts.join("\n")).unwrap_or_default()
    }

    /// Presses a button, a switch or a mark as a help program does.
    pub async fn press(&self, id: &str) {
        let part = self.the(id);
        assert!(part.can(), "{id} cannot be pressed");
        match part.widget.downcast_ref::<gtk::Button>() {
            // Activated, a button acts only after it was seen to go down.
            Some(button) => button.emit_clicked(),
            None => assert!(part.widget.activate(), "{id} is nothing to press"),
        }
        self.now().await;
    }

    pub async fn types(&self, id: &str, text: &str) {
        let field = self.the(id).widget.downcast::<gtk::Entry>().expect("a field");
        field.set_text(text);
        self.now().await;
    }

    /// Waits for what an engine on its own threads does, and draws it.
    /// A busy computer takes its time; only what never comes waits to the end.
    pub async fn until(&self, so: impl Fn() -> bool, what: &str) {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            self.now().await;
            if so() {
                return;
            }
            let log = self.logged.borrow().join("\n");
            assert!(Instant::now() < end, "{what} did not come. The window:\n{}\nThe log:\n{log}", self.text());
            glib::timeout_future(Duration::from_millis(5)).await;
        }
    }

    pub async fn comes(&self, id: &str) {
        self.until(|| self.has(id), id).await;
    }

    pub async fn says(&self, text: &str) {
        self.until(|| self.text().contains(text), &format!("'{text}'")).await;
    }

    /// Presses a button once it is there and can be pressed.
    pub async fn go(&self, id: &str) {
        assert_eq!(self.nameless().join("\n"), "");
        self.until(|| self.has(id) && self.the(id).can(), id).await;
        self.press(id).await;
    }

    /// The one question over the window.
    pub async fn yes(&self, id: &str) {
        self.comes("question").await;
        self.go(id).await;
    }

    /// The part of this ID whose name begins so, as a tile's with the name of its device.
    pub fn named(&self, id: &str, name: &str) -> Part {
        let mut all = self.parts(id);
        all.retain(|p| p.node.name.starts_with(name));
        assert_eq!(all.len(), 1, "{id} {name}");
        all.remove(0)
    }

    /// Chooses a line of a menu by its text, and then one of the lines under it.
    pub async fn choose(&self, part: &Part, texts: &[&str]) {
        let mut lines = menu(part);
        let mut line = Line::default();
        for text in texts {
            let there: Vec<String> = lines.iter().map(|l| l.text.clone()).collect();
            line = lines.into_iter().find(|l| l.text == *text).unwrap_or_else(|| panic!("no '{text}' among {there:?}"));
            lines = line.lines.clone();
        }
        (line.does.unwrap_or_else(|| panic!("{texts:?} cannot be chosen")))();
        self.now().await;
    }

    /// Chooses in a drop-down list.
    pub async fn pick(&self, id: &str, text: &str) {
        let part = self.the(id);
        let Kind::Pick { choices, .. } = &part.node.kind else { panic!("{id} is no list") };
        let at = choices.iter().position(|c| c.1 == text).unwrap_or_else(|| panic!("no {text} among {choices:?}"));
        part.widget.downcast_ref::<gtk::DropDown>().expect("a drop-down").set_selected(at as u32);
        self.now().await;
    }

    /// What a drop-down list stands at.
    pub fn picked(&self, id: &str) -> String {
        match &self.the(id).node.kind {
            Kind::Pick { choices, chosen, .. } => {
                choices.iter().find(|c| c.0 == *chosen).map(|c| c.1.clone()).unwrap_or_default()
            }
            _ => panic!("{id} is no list"),
        }
    }

    /// Presses a key where the part is.
    pub async fn key(&self, part: &Part, key: Key, alt: bool) -> bool {
        let took = part.node.keys.as_ref().is_some_and(|takes| takes(Chord { key, ctrl: false, alt }));
        self.now().await;
        took
    }

    /// Writes the window to a file of the folder that `CBB_PICTURES` names.
    pub async fn picture(&self, name: &str) {
        let Some(folder) = std::env::var_os("CBB_PICTURES").filter(|f| !f.is_empty()) else { return };
        self.laid().await;
        let snapshot = gtk::Snapshot::new();
        let (width, height) = (f64::from(self.window.width()), f64::from(self.window.height()));
        gtk::WidgetPaintable::new(Some(&self.window)).snapshot(&snapshot, width, height);
        let node = snapshot.to_node().expect("the window is drawn");
        let texture = self.window.renderer().expect("a renderer").render_texture(node, None);
        texture.save_to_png(std::path::Path::new(&folder).join(format!("{name}.png"))).expect("the picture is written");
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        self.window.destroy();
    }
}

/// What a click on the part with the other button offers, or a click on a button with a menu.
pub fn menu(part: &Part) -> Vec<Line> {
    let opens = match (&part.node.menu, &part.node.kind) {
        (Some(opens), _) => opens.clone(),
        (None, Kind::Push(push)) => push.opens.clone().expect("a menu"),
        _ => panic!("{} has no menu", part.node.id),
    };
    opens()
}

/// Lets the loop do all that waits.
async fn settle() {
    for _ in 0..2 {
        glib::timeout_future_with_priority(glib::Priority::LOW, Duration::ZERO).await;
    }
}
