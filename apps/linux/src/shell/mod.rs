// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app around the window: one that runs for a user at a time, its icon in
//! the tray, its notifications and what it asks of the system.

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use cbb_desk::engine::Failure;
use cbb_desk::log::Log;
use cbb_desk::model::App;
use cbb_desk::settings::Settings;
use cbb_desk::{clock, words};
use gtk::{gio, glib};

use crate::guard;
use crate::ui::live;

pub mod admin;
pub mod camera;
pub mod desktop;
pub mod notes;
pub mod paper;
#[cfg(feature = "inside")]
pub mod portal;
pub mod renewal;
pub mod sign_in;
pub mod stage;
pub mod tray;
pub mod window;

use desktop::Desktop;
use renewal::Renewal;
use tray::Tray;
use window::Window;

/// The name of the app for the system: of its entry in the menu, its icon and its notifications.
pub const ID: &str = "tools.cbb.App";

/// With the sign-in: no window opens.
pub const QUIET: &str = "--quiet";

/// What the app was started with, the first time or again while it runs.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Start {
    pub quiet: bool,
    /// The cbb:// links to open.
    pub links: Vec<String>,
}

impl Start {
    pub fn of(args: impl IntoIterator<Item = OsString>) -> Start {
        let mut start = Start::default();
        for arg in args.into_iter().filter_map(|a| a.into_string().ok()) {
            match arg.trim() {
                QUIET => start.quiet = true,
                link if link.get(..6).is_some_and(|s| s.eq_ignore_ascii_case("cbb://")) => {
                    start.links.push(link.to_owned())
                }
                _ => {}
            }
        }
        start
    }
}

/// Where the app keeps its choices and its log.
pub fn folders() -> (PathBuf, PathBuf) {
    let state = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).filter(|dir| dir.is_absolute());
    let state = state.unwrap_or_else(|| glib::home_dir().join(".local/state"));
    (glib::user_config_dir().join("cbb/app.json"), state.join("cbb/app.log"))
}

/// The app as it runs.
struct Shell {
    gtk: adw::Application,
    app: Rc<App>,
    desktop: Desktop,
    window: RefCell<Option<Rc<Window>>>,
    tray: RefCell<Option<Tray>>,
    renewal: RefCell<Option<Renewal>>,
}

/// Runs the app to its end. What it gives is the program to go on with, after an update.
pub fn run() -> (glib::ExitCode, Option<renewal::Next>) {
    let gtk = adw::Application::builder().application_id(ID).flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE).build();
    let shell: Rc<RefCell<Option<Rc<Shell>>>> = Rc::default();
    let first = shell.clone();
    gtk.connect_startup(move |gtk| _ = first.replace(Some(Shell::begin(gtk))));
    let came = shell.clone();
    gtk.connect_command_line(move |_, line| {
        if let Some(shell) = came.borrow().clone() {
            shell.came(Start::of(line.arguments().into_iter().skip(1)));
        }
        glib::ExitCode::SUCCESS
    });
    let code = gtk.run();
    let next = shell.take().and_then(|s| s.renewal.borrow().as_ref().and_then(Renewal::next));
    (code, next)
}

impl Shell {
    fn begin(gtk: &adw::Application) -> Rc<Shell> {
        // It lives on with its icon when the window is closed.
        std::mem::forget(gtk.hold());
        clock::write_as(clock::of_locale());
        let (settings, log) = folders();
        let log = Rc::new(Log::new(Some(log)));
        if cfg!(debug_assertions) {
            log.also(|line| eprintln!("{line}"));
        }
        let settings = Rc::new(Settings::new(Some(settings), log.clone()));
        words::speak(words::of_surroundings(&settings.language()));
        gtk::Window::set_default_icon_name(ID);
        let desktop = Desktop::new(gtk.clone(), settings.clone(), log.clone());
        let engine = engine(&desktop, &settings, &log);
        let logic = Box::new(cbb_screens::Screens::default());
        let app = App::new(engine, logic, Rc::new(desktop.clone()), settings, log.clone(), guard::spawn());
        let broken = app.clone();
        guard::on_break(move |why| broken.failed(&guard::failure(why)), log);
        let shell = Rc::new(Shell {
            gtk: gtk.clone(),
            app: app.clone(),
            desktop: desktop.clone(),
            window: RefCell::default(),
            tray: RefCell::default(),
            renewal: RefCell::default(),
        });
        shell.act();
        let opens = shell.clone();
        app.on_window_asked(move || opens.window().open());
        let quits = shell.clone();
        *shell.tray.borrow_mut() = Some(Tray::new(&app, move || quits.end()));
        if !cfg!(feature = "inside") {
            let (ends, looks) = (shell.clone(), shell.clone());
            let used = move || looks.window.borrow().as_ref().map(|w| (w.shows(), w.in_use())).unwrap_or_default();
            *shell.renewal.borrow_mut() = Renewal::new(used, move || ends.end(), app.log.clone());
            let renews = Rc::downgrade(&shell);
            desktop.on_updated(move || {
                if let Some(renewal) = renews.upgrade().as_ref().and_then(|s| s.renewal.borrow().clone()) {
                    renewal.look(true);
                }
            });
        }
        app.start();
        shell
    }

    /// What a notification does when the person presses it.
    fn act(self: &Rc<Self>) {
        let open = gio::SimpleAction::new("open", None);
        let shell = self.clone();
        open.connect_activate(move |_, _| shell.window().open());
        let allow = gio::SimpleAction::new("allow", Some(glib::VariantTy::STRING));
        let app = self.app.clone();
        allow.connect_activate(move |_, why| {
            let Some(why) = why.and_then(glib::Variant::get::<String>) else { return };
            let allows = app.clone();
            app.go(async move { allows.allow(&why).await });
        });
        self.gtk.add_action(&open);
        self.gtk.add_action(&allow);
        let quit = gio::SimpleAction::new("quit", None);
        let shell = self.clone();
        quit.connect_activate(move |_, _| shell.end());
        self.gtk.add_action(&quit);
        // Where no panel shows the icon, nothing else ends the app.
        self.gtk.set_accels_for_action("app.quit", &["<Control>q"]);
    }

    fn window(&self) -> Rc<Window> {
        let there = self.window.borrow().clone();
        there.unwrap_or_else(|| {
            let window = Window::new(&self.gtk, &self.app);
            self.desktop.set_window(window.gtk());
            self.window.replace(Some(window.clone()));
            window
        })
    }

    fn came(&self, start: Start) {
        for link in &start.links {
            self.app.open_link(link);
        }
        if !start.quiet {
            self.window().open();
        }
    }

    fn end(&self) {
        if let Some(tray) = self.tray.take() {
            tray.end();
        }
        self.gtk.quit();
    }
}

/// The app without the engine in it speaks to the service on this computer.
#[cfg(not(feature = "inside"))]
fn engine(_: &Desktop, _: &Rc<Settings>, _: &Rc<Log>) -> Rc<dyn cbb_desk::engine::Engine> {
    use cbb_desk::engine::service::{ServiceEngine, default_socket};
    Rc::new(ServiceEngine::new(default_socket()))
}

#[cfg(feature = "inside")]
use crate::inside::engine;

/// A failure of the system in the words of the app.
pub fn said(text: String, cause: impl std::fmt::Display) -> Failure {
    Failure::Said(text, cause.to_string())
}

/// The window is to be drawn again, for what no state says.
pub fn touch() {
    live::touch();
}

#[cfg(test)]
mod tests;
