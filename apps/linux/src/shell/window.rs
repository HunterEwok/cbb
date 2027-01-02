// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The window: closing it leaves the app with its icon in the tray.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use cbb_desk::model::App;
use cbb_desk::t;
use gtk::glib;

use super::camera;
use super::stage::Stage;

const WIDE: i32 = 960;
const TALL: i32 = 640;
const LEAST: (i32, i32) = (480, 440);

thread_local! {
    /// The word of the panel that the person pressed last, without which some
    /// desktops only mark the window instead of bringing it to the front.
    pub static TOKEN: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub struct Window {
    gtk: adw::ApplicationWindow,
    _stage: Rc<Stage>,
    shows: Cell<bool>,
}

impl Window {
    pub fn new(gtk: &adw::Application, app: &Rc<App>) -> Rc<Window> {
        let says = app.clone();
        let camera = camera::view(move |cause| {
            let text = t!("The camera did not start. Paste the text of the QR code instead.");
            says.failed(&super::said(text, cause));
        });
        let stage = Stage::new(app, camera);
        let window = adw::ApplicationWindow::builder()
            .application(gtk)
            .title("CBB")
            .default_width(WIDE)
            .default_height(TALL)
            .width_request(LEAST.0)
            .height_request(LEAST.1)
            .hide_on_close(true)
            .content(&stage.root)
            .build();
        let this = Rc::new(Window { gtk: window.clone(), _stage: stage, shows: Cell::default() });
        let shown = Rc::downgrade(&this);
        window.connect_visible_notify(move |w| {
            if let Some(this) = shown.upgrade() {
                this.shows.set(w.is_visible());
            }
        });
        this
    }

    pub fn gtk(&self) -> &gtk::Window {
        self.gtk.upcast_ref()
    }

    pub fn open(&self) {
        if let Some(token) = TOKEN.take() {
            self.gtk.set_startup_id(&token);
        }
        self.gtk.present();
    }

    pub fn shows(&self) -> bool {
        self.shows.get()
    }

    /// It is in front of the person now.
    pub fn in_use(&self) -> bool {
        self.gtk.is_visible() && self.gtk.is_active()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let window = self.gtk.clone();
        glib::idle_add_local_once(move || window.destroy());
    }
}
