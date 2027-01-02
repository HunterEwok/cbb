// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Draws the window's inside: the views give what it should be now, and the
//! widgets follow.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use cbb_desk::look::Theme;
use cbb_desk::model::App;
use cbb_desk::words;
use gtk::{gdk, glib};

use crate::guard::guard;
use crate::ui::Skin;
use crate::ui::live::{self, Live, patch};
use crate::views::{Camera, Ui, main};

pub struct Stage {
    pub ui: Rc<Ui>,
    /// What the window holds.
    pub root: adw::Bin,
    live: RefCell<Option<Live>>,
    asked: Cell<bool>,
    /// The theme, whether it is dark, and the language that the window is drawn in.
    look: RefCell<Option<(String, bool, &'static str)>>,
    sheets: Cell<usize>,
    /// What had the focus before the first sheet opened.
    before: RefCell<glib::WeakRef<gtk::Widget>>,
    css: gtk::CssProvider,
}

impl Stage {
    pub fn new(app: &Rc<App>, camera: Camera) -> Rc<Stage> {
        let stage = Rc::new(Stage {
            ui: Ui::new(app.clone(), camera),
            root: adw::Bin::new(),
            live: RefCell::default(),
            asked: Cell::default(),
            look: RefCell::default(),
            sheets: Cell::default(),
            before: RefCell::default(),
            css: gtk::CssProvider::new(),
        });
        if let Some(display) = gdk::Display::default() {
            let over = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
            gtk::style_context_add_provider_for_display(&display, &stage.css, over);
        }
        let asks = Rc::downgrade(&stage);
        let ask: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(stage) = asks.upgrade() {
                stage.ask();
            }
        });
        live::on_touch(ask.clone());
        let changed = ask.clone();
        app.on_changed(move || changed());
        let dark = ask.clone();
        adw::StyleManager::default().connect_dark_notify(move |_| dark());
        // What says how long something lasts goes on by itself.
        let clock = Rc::downgrade(&stage);
        glib::timeout_add_local(Duration::from_secs(15), move || match clock.upgrade() {
            Some(stage) => {
                stage.ask();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        let keys = gtk::EventControllerKey::new();
        let pressed = Rc::downgrade(&stage);
        keys.connect_key_pressed(move |_, key, _, held| {
            let Some(stage) = pressed.upgrade() else { return glib::Propagation::Proceed };
            let mut took = false;
            guard(|| took = main::pressed(&stage.ui, live::chord(key, held)));
            took.into()
        });
        stage.root.add_controller(keys);
        stage.draw();
        stage
    }

    fn ask(self: &Rc<Self>) {
        if !self.asked.replace(true) {
            let stage = self.clone();
            glib::idle_add_local_once(move || {
                stage.asked.set(false);
                guard(|| stage.draw());
            });
        }
    }

    /// Draws the window as it should be now.
    pub fn draw(&self) {
        let app = &self.ui.app;
        words::speak(words::of_surroundings(&app.settings.language()));
        self.dress();
        let sheets = app.sheets().len();
        if sheets > 0 && self.sheets.get() == 0 {
            let focused = self.root.root().and_then(|r| r.focus());
            self.before.replace(focused.map(|w| w.downgrade()).unwrap_or_default());
        }
        self.ui.forget();
        let live = patch(self.live.take(), Rc::new(main::view(&self.ui)));
        if self.root.child().as_ref() != Some(&live.widget) {
            self.root.set_child(Some(&live.widget));
        }
        self.live.replace(Some(live));
        if let Some(wants) = live::wants_focus() {
            wants.grab_focus();
        } else if sheets == 0 && self.sheets.get() > 0 {
            // The focus goes back to what opened the sheets.
            let back = self.before.take();
            glib::idle_add_local_once(move || {
                if let Some(back) = back.upgrade() {
                    back.grab_focus();
                }
            });
        }
        self.sheets.set(sheets);
    }

    fn dress(&self) {
        let settings = &self.ui.app.settings;
        let style = adw::StyleManager::default();
        let wishes = match settings.appearance().as_str() {
            "dark" => adw::ColorScheme::ForceDark,
            "light" => adw::ColorScheme::ForceLight,
            _ => adw::ColorScheme::Default,
        };
        if style.color_scheme() != wishes {
            style.set_color_scheme(wishes);
        }
        let look = (settings.theme(), style.is_dark(), words::language());
        if self.look.borrow().as_ref() == Some(&look) {
            return;
        }
        let skin = Skin::new(Theme::named(&look.0), look.1).wear();
        self.css.load_from_string(&skin.css());
        gtk::Widget::set_default_direction(if words::right_to_left() {
            gtk::TextDirection::Rtl
        } else {
            gtk::TextDirection::Ltr
        });
        self.look.replace(Some(look));
        // Every widget is made anew: some take their direction and their looks only once.
        self.live.take();
        self.root.set_child(gtk::Widget::NONE);
    }

    /// What is on the window, for the tests.
    pub fn with<R>(&self, sees: impl FnOnce(&Live) -> R) -> Option<R> {
        self.live.borrow().as_ref().map(sees)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_remove_provider_for_display(&display, &self.css);
        }
    }
}
