// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard for the engine inside the app, by GTK. With the service its
//! helper does this, with the same mark of a secret. Under Wayland a program
//! sees and sets the clipboard only while it has the keyboard, so there the
//! app catches up when the person comes to its window.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::gdk::prelude::*;
use gtk::{gdk, glib};

use super::alone::Item;
use cbb_desk::log::Log;

/// What KDE's Klipper and the password managers mark a secret with.
const SECRET: &str = "x-kde-passwordManagerHint";
const HTML: &str = "text/html";
const IMAGES: [&str; 4] = ["image/gif", "image/png", "image/jpeg", "image/webp"];
/// More is no copy of a person, and waits for no group.
const MOST: usize = 64 << 20;

pub struct Board {
    clipboard: gdk::Clipboard,
    log: Rc<Log>,
    /// What this app wrote last.
    own: RefCell<Option<gdk::ContentProvider>>,
    /// Written while another program had the keyboard: the desktop may not have taken it.
    waits: RefCell<Option<Item>>,
    /// The last item that was read or written here, by which the same one is no new copy.
    seen: Cell<Option<u64>>,
    /// The app's window has the keyboard.
    active: Cell<bool>,
    /// The desktop lets only the program with the keyboard at the clipboard.
    guarded: bool,
}

impl Board {
    pub fn new(display: &gdk::Display, log: Rc<Log>) -> Rc<Board> {
        Rc::new(Board {
            clipboard: display.clipboard(),
            log,
            own: RefCell::default(),
            waits: RefCell::default(),
            seen: Cell::default(),
            active: Cell::default(),
            guarded: display.type_().name().contains("Wayland"),
        })
    }

    /// Says when a person or a program copied something; what this app wrote is not said.
    pub fn on_copied(self: &Rc<Self>, hears: impl Fn() + 'static) {
        let this = Rc::downgrade(self);
        self.clipboard.connect_changed(move |clipboard| {
            if let Some(this) = this.upgrade()
                && (clipboard.content().is_none() || clipboard.content() != *this.own.borrow())
            {
                hears();
            }
        });
    }

    /// The app's window got the keyboard, or lost it.
    pub fn active(&self, now: bool) {
        self.active.set(now);
        if now && let Some(item) = self.waits.take() {
            self.write(&item);
        }
    }

    /// Nothing when there is nothing for the group, or the same as before.
    pub async fn read(&self) -> Option<Item> {
        let item = match self.held().await {
            Ok(item) => item?,
            Err(e) => {
                self.log.write(&format!("the clipboard: {e}"));
                return None;
            }
        };
        let hash = hash(&item);
        if self.seen.replace(Some(hash)) == Some(hash) {
            return None;
        }
        // The person copied something after what waits.
        self.waits.take();
        Some(item)
    }

    async fn held(&self) -> Result<Option<Item>, glib::Error> {
        let formats = self.clipboard.formats();
        let secret = formats.contain_mime_type(SECRET);
        if formats.contains_type(gdk::FileList::static_type()) || formats.contain_mime_type("text/uri-list") {
            // Files go to one device, as the person says.
            return Ok(None);
        }
        if formats.contains_type(glib::Type::STRING) || formats.contain_mime_type("text/plain;charset=utf-8") {
            let text = self.clipboard.read_text_future().await?.unwrap_or_default().replace("\r\n", "\n");
            let html = if !secret && formats.contain_mime_type(HTML) { self.bytes(HTML).await? } else { Vec::new() };
            return Ok(Some(Item { text, html: decoded(&html), secret, ..Item::default() }));
        }
        if let Some(kind) = IMAGES.into_iter().find(|kind| formats.contain_mime_type(kind)) {
            let image = Some((self.bytes(kind).await?, kind.to_owned()));
            return Ok(Some(Item { image, secret, ..Item::default() }));
        }
        if !formats.contains_type(gdk::Texture::static_type()) {
            return Ok(None);
        }
        let Some(texture) = self.clipboard.read_texture_future().await? else { return Ok(None) };
        let image = Some((texture.save_to_png_bytes().to_vec(), "image/png".to_owned()));
        Ok(Some(Item { image, secret, ..Item::default() }))
    }

    async fn bytes(&self, kind: &str) -> Result<Vec<u8>, glib::Error> {
        let (stream, _) = self.clipboard.read_future(&[kind], glib::Priority::DEFAULT).await?;
        let mut all = Vec::new();
        loop {
            let part = stream.read_bytes_future(64 << 10, glib::Priority::DEFAULT).await?;
            if part.is_empty() {
                return Ok(all);
            }
            all.extend_from_slice(&part);
            if all.len() > MOST {
                return Err(glib::Error::new(gtk::gio::IOErrorEnum::MessageTooLarge, "the copy is too large"));
            }
        }
    }

    pub fn write(&self, item: &Item) {
        let mut all = Vec::new();
        if let Some((bytes, kind)) = &item.image {
            all.push(gdk::ContentProvider::for_bytes(kind, &glib::Bytes::from(bytes)));
        }
        if !item.html.is_empty() {
            all.push(gdk::ContentProvider::for_bytes(HTML, &glib::Bytes::from(item.html.as_bytes())));
        }
        if !item.text.is_empty() {
            all.push(gdk::ContentProvider::for_value(&item.text.to_value()));
        }
        if item.secret {
            all.push(gdk::ContentProvider::for_bytes(SECRET, &glib::Bytes::from_static(b"secret")));
        }
        let content = gdk::ContentProvider::new_union(&all);
        self.seen.set(Some(hash(item)));
        self.waits.replace((self.guarded && !self.active.get()).then(|| item.clone()));
        self.own.replace(Some(content.clone()));
        if let Err(e) = self.clipboard.set_content(Some(&content)) {
            self.log.write(&format!("the clipboard did not take a copy: {e}"));
        }
    }

    pub fn clear_if_unchanged(&self) {
        self.waits.take();
        let own = self.own.take();
        if own.is_some() && self.clipboard.content() == own {
            _ = self.clipboard.set_content(gdk::ContentProvider::NONE);
        }
    }
}

fn hash(item: &Item) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    (&item.text, &item.image).hash(&mut hash);
    hash.finish()
}

/// The text of a formatting: some programs give it in UTF-16.
fn decoded(html: &[u8]) -> String {
    let wide = |unit: fn([u8; 2]) -> u16| html[2..].as_chunks().0.iter().map(|b| unit(*b)).collect::<Vec<u16>>();
    match html {
        [0xff, 0xfe, ..] => String::from_utf16_lossy(&wide(u16::from_le_bytes)),
        [0xfe, 0xff, ..] => String::from_utf16_lossy(&wide(u16::from_be_bytes)),
        _ => String::from_utf8_lossy(html).trim_end_matches('\0').to_owned(),
    }
}

#[cfg(test)]
mod tests;
