// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard of a Linux or FreeBSD graphical session: Wayland through
//! data-control where the compositor has it, otherwise X11, which GNOME
//! offers through XWayland.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use cbb_core::refusal;
use zeroize::Zeroizing;

use super::Log;
use super::connector::{Board, Gone, How, Item, Takes};
use super::media::{GIF, JPEG, PNG, image_forms};
use super::put_in::paste_through;
use super::stop::Stop;
use crate::error::{Error, Result};
use crate::fail::{Fail, refuse, refuse_as};
use crate::lockcheck;
use crate::mediafile::HTML;

#[cfg(target_os = "linux")]
pub(crate) mod ei;
pub(crate) mod file_transfer;
pub(crate) mod files;
pub(crate) mod html;
#[cfg(target_os = "linux")]
pub(crate) mod portal;
pub(crate) mod system;
pub(crate) mod wayland;
pub(crate) mod wayland_paste;
pub(crate) mod wl;
pub(crate) mod x11;
pub(crate) mod x11_paste;

/// The MIME types and X11 targets of text, the best first.
const TEXT_TYPES: [&str; 5] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "STRING", "TEXT"];

/// The image types the group carries, the best first.
const IMAGE_TYPES: [&str; 3] = [GIF, PNG, JPEG];

/// The type KDE's password managers add to a secret; any value counts.
const SECRET_TYPE: &str = "x-kde-passwordManagerHint";

/// How long a program has to give what it copied.
const READ_TIME: Duration = Duration::from_secs(2);
/// How long a program that asked for a text has to take it.
const WRITE_TIME: Duration = Duration::from_secs(5);
/// The same for an image, which may be large.
const IMAGE_TIME: Duration = Duration::from_secs(30);

/// A pause that lets the programs take a keymap change, and a key, before the
/// next.
const KEY_PAUSE: Duration = Duration::from_millis(3);

/// What every board here takes and gives besides text.
const TAKES: Takes = Takes { images: true, files: true, html: true };

/// Whether the session is Wayland's, so that an X11 connection is XWayland's.
fn on_wayland() -> bool {
    set("WAYLAND_DISPLAY")
}

fn set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty())
}

pub use system::{cache_dir, downloads, login_screen, only, preset};

/// Opens the session's clipboard: Wayland with data-control if the session is
/// Wayland and the compositor has it, otherwise X11, which on GNOME is
/// XWayland. It returns the name of the access it chose.
pub fn open(log: &Log) -> Result<(Arc<dyn Board>, &'static str)> {
    let mut why: Vec<String> = Vec::new();
    if on_wayland() {
        match wayland::Wayland::open(log) {
            Ok(b) => return Ok((b, "Wayland data-control")),
            Err(e) => why.push(e.for_log()),
        }
    }
    if set("DISPLAY") {
        match x11::X11::open(log) {
            Ok(b) if on_wayland() => return Ok((b, "X11 through XWayland")),
            Ok(b) => return Ok((b, "X11")),
            Err(e) => why.push(e.for_log()),
        }
    }
    if why.is_empty() {
        return Err(Error::msg(cbb_core::en!(
            "desktop: no graphical session: neither WAYLAND_DISPLAY nor DISPLAY is set"
        )));
    }
    Err(Error::msg(format!("desktop: {}", why.join("; "))))
}

/// What a board gave to the clipboard, until another program takes it over.
struct Given {
    text: Zeroizing<Vec<u8>>,
    secret: bool,
    /// The data of other types than text, the best type first.
    data: Vec<(String, Arc<Vec<u8>>)>,
}

impl Given {
    /// What an item gives; its files also with the portal's key for them, if
    /// any, and with their paths as text.
    fn new(it: &Item, key: &str) -> Given {
        let mut text = it.text.clone();
        let data = if let Some(image) = &it.image {
            image_forms(image)
        } else if !it.files.is_empty() {
            text = files::paths_text(&it.files);
            files::file_data(&it.files, key).into_iter().map(|(t, d)| (t, Arc::new(d))).collect()
        } else if !it.html.is_empty() {
            vec![(HTML.to_string(), Arc::new(it.html.clone()))]
        } else {
            Vec::new()
        };
        Given { text: text.into(), secret: it.secret, data }
    }

    /// Whether it is offered as text: an image without a text is not.
    fn texts(&self) -> bool {
        self.data.is_empty() || !self.text.is_empty()
    }

    /// The types it is offered as, the best first.
    fn types(&self) -> Vec<&str> {
        let mut types: Vec<&str> = self.data.iter().map(|(t, _)| t.as_str()).collect();
        if self.texts() {
            types.extend(TEXT_TYPES);
        }
        if self.secret {
            types.push(SECRET_TYPE);
        }
        types
    }

    /// Its bytes of a type it is offered as.
    fn of(&self, typ: &str) -> Option<&[u8]> {
        if let Some((_, data)) = self.data.iter().find(|(t, _)| t == typ) {
            return Some(data);
        }
        if typ == SECRET_TYPE && self.secret {
            return Some(b"secret");
        }
        (self.texts() && TEXT_TYPES.contains(&typ)).then_some(&self.text)
    }
}

/// What a board knows of the clipboard.
#[derive(Default)]
enum Held {
    #[default]
    Nothing,
    /// It is still being read.
    Reading,
    /// It cannot be read, or not kept, and why.
    Unread(String),
    Item(Item),
}

impl Held {
    /// What a read of the clipboard gave: none where its program offers
    /// nothing of the kinds that the group carries.
    fn of(read: &Result<Option<Item>>) -> Held {
        match read {
            Ok(Some(it)) => Held::Item(it.clone()),
            Ok(None) => Held::Unread(cbb_core::en!("the clipboard holds no text, image or files").into()),
            Err(e) => Held::Unread(e.for_log()),
        }
    }

    fn reading(&self) -> bool {
        matches!(self, Held::Reading)
    }

    fn get(&self) -> Result<Option<Item>> {
        match self {
            Held::Nothing => Ok(None),
            Held::Item(it) => Ok(Some(it.clone())),
            Held::Unread(why) => Err(Error::msg(why.clone())),
            Held::Reading => Err(Error::msg(cbb_core::en!("the program that holds the clipboard does not give it"))),
        }
    }
}

/// How long what reads each new text by itself has for it: where it is known
/// to be there, and where nothing tells yet or more of its reads may come.
const ITSELF: Duration = Duration::from_millis(1500);
const ITSELF_MAYBE: Duration = Duration::from_millis(500);
/// A read this soon after a write that no paste keys followed is of such a
/// one.
const ITSELF_SOON: Duration = Duration::from_secs(1);
/// How long it must be still: it may read more than one type.
const STILL: Duration = Duration::from_millis(50);
/// The most of its reads that are waited for.
const MOST_OWED: u32 = 3;

/// The reads of a board's latest write.
struct Reads {
    count: u32,
    last: Option<Instant>,
    wrote: Option<Instant>,
    /// Paste keys follow the write.
    keys: bool,
    /// Something reads each write by itself: a clipboard manager, or GNOME's
    /// compositor, whose reads for a program look the same. None until a write
    /// told.
    itself: Option<bool>,
    /// How many such reads may come: one for this write, and one for each just
    /// before it, which then gets this one's text.
    owed: u32,
}

impl Reads {
    fn new(itself: Option<bool>) -> Reads {
        Reads { count: 0, last: None, wrote: None, keys: false, itself, owed: 0 }
    }

    fn write(&mut self) {
        let owed = if self.soon() { (self.owed + 1).min(MOST_OWED) } else { 1 };
        *self = Reads { wrote: Some(Instant::now()), owed, ..Reads::new(self.itself) };
    }

    /// Whether the write is so new that what reads by itself may have yet to.
    fn soon(&self) -> bool {
        self.wrote.is_some_and(|at| at.elapsed() < ITSELF_SOON)
    }

    fn read(&mut self) {
        self.count = self.count.saturating_add(1);
        self.last = Some(Instant::now());
        if !self.keys && self.soon() {
            self.itself = Some(true);
        }
    }

    /// Waits until what reads by itself did so; told tells of each read.
    fn wait<S>(mut state: MutexGuard<'_, S>, told: &Condvar, of: fn(&mut S) -> &mut Reads) {
        let (from, most) = (
            Instant::now(),
            match of(&mut state).itself {
                Some(true) => ITSELF,
                None => ITSELF_MAYBE,
                Some(false) => Duration::ZERO,
            },
        );
        loop {
            let now = of(&mut state);
            let mut left = most.saturating_sub(from.elapsed());
            if let Some(last) = now.last {
                let still = if now.count >= now.owed { STILL } else { ITSELF_MAYBE };
                left = left.min(still.saturating_sub(last.elapsed()));
            }
            if left.is_zero() {
                now.itself = Some(now.count > 0);
                return;
            }
            state = told.wait_timeout(state, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

fn too_long(limit: usize) -> Error {
    Error::msg(cbb_core::en!("the clipboard holds more than {} bytes", limit))
}

/// The clipboard's changes that the connector has yet to take.
#[derive(Default)]
struct Changes {
    queue: Mutex<Queue>,
    told: Condvar,
}

#[derive(Default)]
struct Queue {
    items: VecDeque<Item>,
    /// Why no more come: the display connection ended.
    gone: Option<String>,
}

/// The most changes that wait: of more, the oldest go.
const MAX_CHANGES: usize = 4;

impl Changes {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn push(&self, it: Item) {
        let mut q = self.lock();
        if q.items.len() == MAX_CHANGES {
            q.items.pop_front();
        }
        q.items.push_back(it);
        self.told.notify_all();
    }

    fn end(&self, why: String) {
        self.lock().gone.get_or_insert(why);
        self.told.notify_all();
    }

    /// Why the display connection ended, if it did.
    fn gone(&self) -> Option<Error> {
        self.lock().gone.clone().map(Gone::error)
    }

    /// Waits for the next change; None when stop came.
    fn next(self: &Arc<Changes>, stop: &Stop) -> Result<Option<Item>> {
        let me = Arc::clone(self);
        let _wakes = stop.on_stop(move || {
            let _q = me.lock(); // so that the waiting side is waiting, or has yet to look
            me.told.notify_all();
        });
        let mut q = self.lock();
        loop {
            if stop.stopped() {
                return Ok(None);
            }
            if let Some(it) = q.items.pop_front() {
                return Ok(Some(it));
            }
            if let Some(why) = &q.gone {
                return Err(Gone::error(why.clone()));
            }
            q = self.told.wait(q).unwrap_or_else(|e| e.into_inner());
        }
    }
}

/// Presses a paste's keys where the board's own way cannot: the RemoteDesktop
/// portal, or the uinput helper.
trait Keyboard: Send + Sync {
    /// Whether the session has it.
    fn there(&self) -> bool {
        true
    }
    /// Stops once it is there, where that may take a while.
    fn found(&self) -> Option<Stop> {
        None
    }
    /// Returns once the keys can be pressed, or why not.
    fn ready(&self) -> Result<(), Fail>;
    /// Presses Shift+Insert, under the service's grant of the paste.
    fn paste(&self, grant: &str) -> Result<(), Fail>;
    /// Presses Enter.
    fn enter(&self, grant: &str) -> Result<(), Fail>;
    fn close(&self) {}
}

/// The way to press a paste's keys where the session offers no protocol for
/// it: the uinput helper when the user installed it, since they chose it and
/// it asks nothing on the screen, else the RemoteDesktop portal, which may
/// come later than the clipboard.
#[cfg(target_os = "linux")]
fn paste_keys(log: &Log) -> Option<Box<dyn Keyboard>> {
    if crate::uinput::socket().exists() {
        return Some(Box::new(KeysHelper));
    }
    Some(Box::new(portal::Portal::open(log)))
}

/// FreeBSD has neither the uinput helper nor the portal, so remote paste works
/// where X11's XTEST or Wayland's virtual keyboard does.
#[cfg(target_os = "freebsd")]
fn paste_keys(_: &Log) -> Option<Box<dyn Keyboard>> {
    None
}

/// The uinput helper (uinput.rs), which presses the keys for the user of the
/// active session under the grant of the paste.
#[cfg(target_os = "linux")]
struct KeysHelper;

#[cfg(target_os = "linux")]
impl Keyboard for KeysHelper {
    fn ready(&self) -> Result<(), Fail> {
        Ok(())
    }

    fn paste(&self, grant: &str) -> Result<(), Fail> {
        crate::uinput::ask(&crate::uinput::socket(), "paste", grant)
    }

    fn enter(&self, grant: &str) -> Result<(), Fail> {
        crate::uinput::ask(&crate::uinput::socket(), "enter", grant)
    }
}

/// Refuses for why, the reason the session takes no paste now: locked, which
/// the sender says in its language, unless nothing tells whether the session
/// is locked, which no word of the catalogue names.
fn refuse_locked(why: Option<String>) -> Result<(), Fail> {
    match why {
        None => Ok(()),
        Some(why) if why == lockcheck::UNKNOWN => refuse(why),
        Some(why) => refuse_as(refusal::LOCKED, why),
    }
}

/// Pastes through the clipboard and kb, on GNOME and KDE and where the user
/// installed the uinput helper.
fn keys_inject(kb: &dyn Keyboard, b: &dyn Board, text: &str, how: &How, log: &Log) -> Result<(), Fail> {
    match how.method.as_str() {
        "paste" => {}
        "type" => {
            return refuse("on this desktop remote paste pastes but does not type key by key; send it as a paste");
        }
        other => return refuse(format!("this desktop pastes, not {other:?}")),
    }
    refuse_locked(lockcheck::reason(how.no_lock_check))?;
    kb.ready()?;
    paste_through(b, text.as_bytes(), how.secret, &|| kb.paste(&how.grant), &|| None, log)?;
    if how.enter { kb.enter(&how.grant) } else { Ok(()) }
}

/// Pastes images or files through the clipboard and kb: write puts them in,
/// kb presses Shift+Insert, then Enter if how says so.
fn keys_inject_media(
    kb: &dyn Keyboard,
    b: &dyn Board,
    write: &mut dyn FnMut() -> Result<()>,
    how: &How,
) -> Result<(), Fail> {
    refuse_locked(lockcheck::reason(how.no_lock_check))?;
    kb.ready()?;
    write()?;
    b.settled()?;
    kb.paste(&how.grant)?;
    if how.enter { kb.enter(&how.grant) } else { Ok(()) }
}
