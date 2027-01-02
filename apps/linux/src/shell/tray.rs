// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The icon of the app in the desktop's panel, by the StatusNotifierItem of
//! KDE and freedesktop.org. What the menu says and does is in
//! `cbb_desk::model::tray`; the panel speaks to a thread of its own, which
//! hands each press to the window's. In a GNOME without an extension for it
//! nothing shows the icon, and the app goes on without. So it does where the
//! panel does not answer: only that thread waits for it.

use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::rc::{Rc, Weak};
use std::sync::mpsc;
use std::time::Duration;

use cbb_desk::model::App;
use cbb_desk::model::tray::{self, Face, Line};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use ksni::blocking::TrayMethods;
use ksni::menu::{CheckmarkItem, StandardItem, SubMenu};
use ksni::{Icon, MenuItem, ToolTip};

use super::ID;
use crate::guard::guard;

/// How long the panel has to take the icon before the log says that it does
/// not answer.
const ANSWER: Duration = Duration::from_secs(10);
/// How long the app waits at its end for the icon to go.
const GO: Duration = Duration::from_secs(1);

/// What the panel asks for, without anything of the window's thread.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    face: Face,
    /// The glyph is for a light panel.
    light: bool,
    state: String,
    menu: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    text: String,
    on: Option<bool>,
    enabled: bool,
    lines: Vec<Entry>,
}

/// What the person did to the icon.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Did {
    Open,
    /// The line of the menu, by its place in each level.
    Press(Vec<usize>),
}

struct Item {
    shown: Shown,
    icon: Icon,
    /// Hands it to the window's thread, with the word of the panel for it.
    tells: Box<dyn Fn(Did, Option<String>) + Send + Sync>,
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        ID.to_owned()
    }

    fn title(&self) -> String {
        "CBB".to_owned()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![self.icon.clone()]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip { title: "CBB".to_owned(), description: self.shown.state.clone(), ..ToolTip::default() }
    }

    fn activate(&mut self, _: i32, _: i32) {
        (self.tells)(Did::Open, ksni::current_xdg_activation_token());
    }

    fn menu(&self) -> Vec<MenuItem<Item>> {
        entries(&self.shown.menu, &[])
    }

    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        // A panel may come later, as one that starts again.
        true
    }
}

fn entries(all: &[Entry], above: &[usize]) -> Vec<MenuItem<Item>> {
    let one = |(i, entry): (usize, &Entry)| {
        let at = [above, &[i]].concat();
        // An underscore marks the letter of a shortcut there.
        let (label, enabled) = (entry.text.replace('_', "__"), entry.enabled);
        if entry.text.is_empty() {
            return MenuItem::Separator;
        }
        if !entry.lines.is_empty() {
            return SubMenu { label, enabled, submenu: entries(&entry.lines, &at), ..Default::default() }.into();
        }
        let press = move |item: &mut Item| (item.tells)(Did::Press(at.clone()), ksni::current_xdg_activation_token());
        match entry.on {
            Some(checked) => {
                CheckmarkItem { label, enabled, checked, activate: Box::new(press), ..Default::default() }.into()
            }
            None => StandardItem { label, enabled, activate: Box::new(press), ..Default::default() }.into(),
        }
    };
    all.iter().enumerate().map(one).collect()
}

fn entry(line: &Line) -> Entry {
    Entry {
        text: line.text.clone(),
        on: line.on,
        enabled: line.enabled && (line.does.is_some() || !line.lines.is_empty()),
        lines: line.lines.iter().map(entry).collect(),
    }
}

thread_local! {
    /// The icon that the panel's thread speaks of.
    static HERE: RefCell<Weak<Inside>> = const { RefCell::new(Weak::new()) };
}

/// The thread that speaks with the panel.
struct Panel {
    /// What the icon shows next. The thread takes the icon away and ends once
    /// this is gone.
    shows: mpsc::Sender<(Icon, Shown)>,
    /// Gone when the thread is.
    ended: mpsc::Receiver<Infallible>,
}

impl Panel {
    fn start(item: Item) -> Panel {
        let ((shows, next), (ends, ended)) = (mpsc::channel(), mpsc::channel());
        std::thread::spawn(move || {
            let _ends = ends;
            speak(item, &next);
        });
        Panel { shows, ended }
    }
}

/// Shows the icon, and what it changes to, until the app ends. Each step may
/// wait for the panel for as long as it likes.
fn speak(item: Item, next: &mpsc::Receiver<(Icon, Shown)>) {
    let sandboxed = std::path::Path::new("/.flatpak-info").exists();
    let handle = match item.assume_sni_available(true).disable_dbus_name(sandboxed).spawn() {
        Ok(handle) => handle,
        Err(e) => {
            let why = e.to_string();
            return here(move |inside| inside.answered(Some(&why)));
        }
    };
    here(|inside| inside.answered(None));
    while let Ok(mut now) = next.recv() {
        while let Ok(later) = next.try_recv() {
            now = later;
        }
        handle.update(move |item| (item.icon, item.shown) = now);
    }
    handle.shutdown().wait();
}

/// Does something with the icon on the window's thread.
fn here(does: impl FnOnce(&Inside) + Send + 'static) {
    glib::MainContext::default().invoke(move || {
        if let Some(inside) = HERE.with_borrow(Weak::upgrade) {
            guard(|| does(&inside));
        }
    });
}

pub struct Tray(Rc<Inside>);

struct Inside {
    app: Rc<App>,
    quits: Rc<dyn Fn()>,
    panel: RefCell<Option<Panel>>,
    /// The panel took the icon, or cannot.
    answered: Cell<bool>,
    /// The lines that the panel shows, whose closures stay on this thread.
    lines: RefCell<Vec<Line>>,
    shown: RefCell<Option<Shown>>,
    asked: Cell<bool>,
    light: Cell<bool>,
}

impl Tray {
    pub fn new(app: &Rc<App>, quits: impl Fn() + 'static) -> Tray {
        let inside = Rc::new(Inside {
            app: app.clone(),
            quits: Rc::new(quits),
            panel: RefCell::default(),
            answered: Cell::default(),
            lines: RefCell::default(),
            shown: RefCell::default(),
            asked: Cell::default(),
            light: Cell::default(),
        });
        HERE.set(Rc::downgrade(&inside));
        inside.begin();
        let waits = Rc::downgrade(&inside);
        glib::timeout_add_local_once(ANSWER, move || {
            if let Some(inside) = waits.upgrade().filter(|inside| !inside.answered.get()) {
                inside.app.log.write("no icon in the panel: it does not answer; the icon comes once it does");
            }
        });
        let asks = Rc::downgrade(&inside);
        app.on_changed(move || {
            if let Some(inside) = asks.upgrade() {
                inside.ask();
            }
        });
        let light = Rc::downgrade(&inside);
        glib::spawn_future_local(async move {
            if prefers_light().await
                && let Some(inside) = light.upgrade()
            {
                inside.light.set(true);
                inside.ask();
            }
        });
        Tray(inside)
    }

    pub fn end(self) {
        let Some(Panel { shows, ended }) = self.0.panel.take() else { return };
        drop(shows);
        // Without an answer there is no icon to take away.
        if self.0.answered.get() && ended.recv_timeout(GO) == Err(mpsc::RecvTimeoutError::Timeout) {
            self.0.app.log.write("the icon is left in the panel: it does not answer");
        }
    }
}

impl Inside {
    fn begin(&self) {
        let tells = |did: Did, token: Option<String>| here(move |inside| inside.did(&did, token.as_deref()));
        let shown = self.see();
        let item = Item { icon: icon(shown.face, shown.light), shown, tells: Box::new(tells) };
        self.panel.replace(Some(Panel::start(item)));
    }

    /// The panel took the icon, or cannot, and why.
    fn answered(&self, why: Option<&str>) {
        self.answered.set(true);
        if let Some(why) = why {
            self.app.log.write(&format!("no icon in the panel: {why}"));
        }
    }

    /// What the icon is to show now, with its lines kept for the presses.
    fn see(&self) -> Shown {
        let quits = self.quits.clone();
        let lines = tray::menu(&self.app, move || quits());
        let shown = Shown {
            face: tray::face(&self.app),
            light: self.light.get(),
            state: tray::state(&self.app),
            menu: lines.iter().map(entry).collect(),
        };
        self.lines.replace(lines);
        self.shown.replace(Some(shown.clone()));
        shown
    }

    fn ask(self: &Rc<Self>) {
        if !self.asked.replace(true) {
            let inside = self.clone();
            glib::idle_add_local_once(move || {
                inside.asked.set(false);
                guard(|| inside.draw());
            });
        }
    }

    fn draw(&self) {
        let before = self.shown.take();
        let shown = self.see();
        if before.as_ref() != Some(&shown)
            && let Some(panel) = &*self.panel.borrow()
        {
            // The thread is gone where the panel cannot take the icon.
            let _ = panel.shows.send((icon(shown.face, shown.light), shown));
        }
    }

    fn did(&self, did: &Did, token: Option<&str>) {
        if let Some(token) = token {
            // What opens a window next opens it in front.
            super::window::TOKEN.set(Some(token.to_owned()));
        }
        match did {
            Did::Open => self.app.ask_window(),
            Did::Press(at) => {
                let does = find(&self.lines.borrow(), at);
                if let Some(does) = does {
                    does();
                }
            }
        }
    }
}

fn find(lines: &[Line], at: &[usize]) -> Option<Rc<dyn Fn()>> {
    let (first, rest) = at.split_first()?;
    let line = lines.get(*first)?;
    if rest.is_empty() { line.does.clone() } else { find(&line.lines, rest) }
}

const BLACK: [&[u8]; 3] = [
    include_bytes!("../../tray/tray-black.png"),
    include_bytes!("../../tray/tray-group-black.png"),
    include_bytes!("../../tray/tray-online-black.png"),
];
const WHITE: [&[u8]; 3] = [
    include_bytes!("../../tray/tray-white.png"),
    include_bytes!("../../tray/tray-group-white.png"),
    include_bytes!("../../tray/tray-online-white.png"),
];

/// The glyph in the colour that the panel's ground wants.
fn icon(face: Face, light: bool) -> Icon {
    let at = match face {
        Face::Alone => 0,
        Face::Group => 1,
        Face::Online => 2,
    };
    let bytes = glib::Bytes::from_static(if light { BLACK[at] } else { WHITE[at] });
    let texture = gdk::Texture::from_bytes(&bytes).expect("the app's own picture reads");
    let mut pixels = gdk::TextureDownloader::new(&texture);
    // The bytes of a pixel in the order of the protocol: alpha, red, green, blue.
    pixels.set_format(gdk::MemoryFormat::A8r8g8b8);
    let (data, stride) = pixels.download_bytes();
    let (width, height) = (texture.width(), texture.height());
    let data = data.chunks(stride).flat_map(|row| &row[..width as usize * 4]).copied().collect();
    Icon { width, height, data }
}

/// Whether the person chose a light look, as the desktop's portal says. Most
/// panels are dark, GNOME's always, so no answer means dark.
async fn prefers_light() -> bool {
    let Ok(bus) = gio::bus_get_future(gio::BusType::Session).await else { return false };
    let asks = bus.call_future(
        Some("org.freedesktop.portal.Desktop"),
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
        "ReadOne",
        Some(&("org.freedesktop.appearance", "color-scheme").to_variant()),
        None,
        gio::DBusCallFlags::NONE,
        2000,
    );
    let Ok(answer) = asks.await else { return false };
    answer.try_child_value(0).and_then(|v| v.as_variant()).and_then(|v| v.get::<u32>()) == Some(2)
}

#[cfg(test)]
mod tests;
