// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard of an X11 session, or of XWayland on GNOME: the CLIPBOARD
//! selection, watched with XFixes, and, for writes, PRIMARY too.
//!
//! Reading a selection is a conversation: ask for its targets, then for the
//! text, and take large texts in INCR pieces. Owning one means answering
//! every other program's requests, also in pieces for large texts. All of it
//! runs on one thread that reads the events.

use std::collections::HashMap;
use std::os::fd::AsRawFd;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xfixes::{self, ConnectionExt as _, SelectionEventMask};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask,
    GetPropertyReply, PropMode, Property, PropertyNotifyEvent, SELECTION_NOTIFY_EVENT, SelectionNotifyEvent,
    SelectionRequestEvent, Window, WindowClass,
};
use x11rb::protocol::{Event, screensaver, xtest};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::file_transfer::Transfers;
use super::files::{FILE_TYPES, GNOME_FILES, MAX_LIST, PORTAL_FILES, URI_LIST, file_paths};
use super::html::html_text;
use super::{
    Changes, Given, Held, IMAGE_TYPES, Keyboard, READ_TIME, Reads, SECRET_TYPE, TAKES, TEXT_TYPES, on_wayland,
    paste_keys, too_long,
};
use crate::agent::Log;
use crate::agent::connector::{Board, Item, MAX_HTML, MAX_IMAGE, MAX_TEXT, Takes, Target};
use crate::agent::media::{GIF, Image, JPEG, PNG};
use crate::agent::stop::Stop;
use crate::error::{Context, Error, Result};
use crate::mediafile::HTML;

/// How long an INCR transfer may take before it is dropped, with its copy of
/// the text, which may be a secret: a program that asked and went away never
/// finishes it.
const SEND_TIME: Duration = Duration::from_secs(30);
/// How long a Wayland compositor has to take a write over for its programs.
const TAKE_TIME: Duration = Duration::from_secs(5);

const CURRENT_TIME: u32 = x11rb::CURRENT_TIME;
const NONE: u32 = x11rb::NONE;

/// The property that the clipboard is read through.
const OURS: &str = "CBB_SELECTION";

const ATOMS: [&str; 23] = [
    "CLIPBOARD",
    "PRIMARY",
    "TARGETS",
    "UTF8_STRING",
    "STRING",
    "TEXT",
    "text/plain;charset=utf-8",
    "text/plain",
    "INCR",
    "ATOM",
    "TIMESTAMP",
    SECRET_TYPE,
    OURS,
    "MULTIPLE",
    PNG,
    JPEG,
    GIF,
    HTML,
    URI_LIST,
    GNOME_FILES,
    PORTAL_FILES,
    "_NET_ACTIVE_WINDOW",
    "WM_CLASS",
];

struct State {
    /// What this client owns the selections with.
    given: Option<Arc<Given>>,
    /// Whether it still owns CLIPBOARD.
    owned: bool,
    held: Held,
    /// The selections whose types another program asked for since the last
    /// write.
    asked: Vec<Atom>,
    /// The reads of the latest write's data.
    reads: Reads,
    /// What the event thread has to do.
    work: Vec<Work>,
}

/// What other threads ask of the event thread.
enum Work {
    /// Read what the clipboard holds at open; it is not reported as a change.
    First,
    /// Drop the transfers still running, which hold a copy of an expired text.
    DropSends,
}

/// See the module.
pub struct X11 {
    pub(super) x: RustConnection,
    pub(super) root: Window,
    win: Window,
    atoms: HashMap<&'static str, Atom>,
    /// The largest property that goes in one piece.
    chunk: usize,
    pub(super) log: Log,
    /// Held by the paste under way.
    pub(super) inject: Mutex<()>,
    /// Presses a paste's keys in a Wayland session, whose compositor takes no
    /// keys from XWayland's XTEST; None without a way.
    pub(super) keys: Option<Box<dyn Keyboard>>,
    files: Transfers,
    state: Mutex<State>,
    /// Told when a read of the clipboard ends.
    read: Condvar,
    /// Told when a program got the types or the data of what this client gives.
    told: Condvar,
    changes: Arc<Changes>,
}

/// A request that the X server did not take.
pub(super) fn x11(e: impl std::error::Error + Send + Sync + 'static) -> Error {
    Error::with("x11: the X server did not take a request", e)
}

impl X11 {
    /// Connects to the X server in $DISPLAY.
    pub fn open(log: &Log) -> Result<Arc<dyn Board>> {
        let (x, screen) = x11rb::connect(None).context(cbb_core::en!("x11: cannot connect to the X server"))?;
        // A server without XFixes cannot tell when the clipboard changes. One
        // without the two others only takes no remote paste, or shows no
        // screen saver.
        let has = |name| x.extension_information(name).ok().flatten().is_some();
        if !has(xfixes::X11_EXTENSION_NAME) {
            return Err(Error::msg(cbb_core::en!("x11: the server has no XFixes")));
        }
        x.prefetch_extension_information(xtest::X11_EXTENSION_NAME).map_err(x11)?;
        x.prefetch_extension_information(screensaver::X11_EXTENSION_NAME).map_err(x11)?;
        x.xfixes_query_version(5, 0).map_err(x11)?.reply().map_err(x11)?;
        let (root, depth, visual) = {
            let s = x.setup().roots.get(screen).ok_or_else(|| Error::msg("x11: no screen"))?;
            (s.root, s.root_depth, s.root_visual)
        };
        let win = x.generate_id().map_err(x11)?;
        let events = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        x.create_window(depth, win, root, -10, -10, 1, 1, 0, WindowClass::INPUT_OUTPUT, visual, &events)
            .map_err(x11)?
            .check()
            .map_err(x11)?;
        let mut atoms = HashMap::new();
        for name in ATOMS {
            let a = x.intern_atom(false, name.as_bytes()).map_err(x11)?.reply().map_err(x11)?;
            atoms.insert(name, a.atom);
        }
        let owner = SelectionEventMask::SET_SELECTION_OWNER
            | SelectionEventMask::SELECTION_WINDOW_DESTROY
            | SelectionEventMask::SELECTION_CLIENT_CLOSE;
        x.xfixes_select_selection_input(win, atoms["CLIPBOARD"], owner).map_err(x11)?.check().map_err(x11)?;
        // Leave room for the request's header in each piece.
        let chunk = (usize::from(x.setup().maximum_request_length) * 4).saturating_sub(64).min(64 << 10);
        let board = Arc::new(X11 {
            x,
            root,
            win,
            atoms,
            chunk,
            log: Arc::clone(log),
            inject: Mutex::default(),
            keys: if on_wayland() { paste_keys(log) } else { None },
            files: Transfers::new(log),
            state: Mutex::new(State {
                given: None,
                owned: false,
                held: Held::Reading,
                asked: Vec::new(),
                // GNOME's compositor reads each text (meta-clipboard-manager.c).
                reads: Reads::new(on_wayland().then_some(true)),
                work: Vec::new(),
            }),
            read: Condvar::new(),
            told: Condvar::new(),
            changes: Arc::default(),
        });
        let me = Arc::clone(&board);
        std::thread::spawn(move || {
            let why = Events { b: &me, read: None, again: false, sends: HashMap::new() }.run();
            me.changes.end(why);
        });
        board.ask(Work::First)?;
        Ok(board)
    }

    pub(super) fn atom(&self, name: &str) -> Atom {
        self.atoms.get(name).copied().unwrap_or(NONE)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Gives the event thread work, and wakes it with an event that this
    /// client sends to itself.
    fn ask(&self, work: Work) -> Result<()> {
        self.lock().work.push(work);
        let wake = ClientMessageEvent::new(32, self.win, self.atom(OURS), [0u32; 5]);
        self.x.send_event(false, self.win, EventMask::NO_EVENT, wake).map_err(x11)?;
        self.x.flush().map_err(x11)
    }
}

/// How far a read of CLIPBOARD is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Targets,
    Data,
    /// The pieces follow as property changes.
    Pieces,
}

/// What a read asks for after the targets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum What {
    Text,
    Html,
    Image(&'static str),
    Files(&'static str),
}

/// A read of CLIPBOARD in progress.
struct Reading {
    stage: Stage,
    what: What,
    secret: bool,
    /// The text target to read when a list of files holds none.
    text: Option<Atom>,
    /// The owner offers formatted text, read after the text.
    html: bool,
    /// The text, while the formatted text is read.
    plain: Vec<u8>,
    /// The clipboard at open: what it holds, not a change.
    first: bool,
    data: Vec<u8>,
    started: Instant,
}

impl Reading {
    /// The most bytes it takes.
    fn limit(&self) -> usize {
        match self.what {
            What::Text => MAX_TEXT,
            What::Html => MAX_HTML,
            What::Image(_) => MAX_IMAGE,
            What::Files(_) => MAX_LIST,
        }
    }
}

/// An INCR transfer to another program.
struct Sending {
    given: Arc<Given>,
    /// The type it gives, and how much of it went.
    name: &'static str,
    at: usize,
    typ: Atom,
    started: Instant,
}

/// The event thread's own state.
struct Events<'a> {
    b: &'a X11,
    read: Option<Reading>,
    /// The owner changed during the read: read again when it is done.
    again: bool,
    sends: HashMap<(Window, Atom), Sending>,
}

impl Events<'_> {
    /// Handles the events until the connection ends, and returns why.
    fn run(mut self) -> String {
        loop {
            let done = match self.b.x.wait_for_event() {
                Ok(Event::Error(e)) => {
                    (self.b.log)(&cbb_core::said!("cbb: X11 error: {:?}", e));
                    continue;
                }
                Ok(e) => self.event(e).and_then(|()| self.b.x.flush().map_err(x11)),
                Err(e) => Err(x11(e)),
            };
            if let Err(e) = done {
                return cbb_core::en!("the connection to the X server closed: {}", e.for_log());
            }
        }
    }

    fn event(&mut self, e: Event) -> Result<()> {
        match e {
            Event::ClientMessage(_) => {
                let work = std::mem::take(&mut self.b.lock().work);
                for w in work {
                    match w {
                        // An owner change can come before this does: its read
                        // tells what the clipboard holds, and is a change.
                        Work::First if self.read.is_none() => self.first()?,
                        Work::First => {}
                        Work::DropSends => self.sends.clear(),
                    }
                }
                Ok(())
            }
            Event::XfixesSelectionNotify(e) => self.owner_changed(&e),
            Event::SelectionNotify(e) => self.converted(&e),
            Event::PropertyNotify(e) => self.property(&e),
            Event::SelectionRequest(e) => self.serve(&e),
            Event::SelectionClear(e) => {
                if e.selection == self.b.atom("CLIPBOARD") {
                    self.b.lock().owned = false;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Starts a read when another program takes the clipboard.
    fn owner_changed(&mut self, e: &xfixes::SelectionNotifyEvent) -> Result<()> {
        if e.owner == self.b.win {
            return Ok(()); // our own write
        }
        if e.owner == NONE {
            self.b.lock().held = Held::Nothing;
            self.b.read.notify_all();
            return Ok(());
        }
        if self.read.as_ref().is_some_and(|r| r.started.elapsed() < READ_TIME) {
            self.again = true;
            return Ok(());
        }
        self.start(false)
    }

    /// Reads what the clipboard holds at open, if anything.
    fn first(&mut self) -> Result<()> {
        let owner = self.b.x.get_selection_owner(self.b.atom("CLIPBOARD")).map_err(x11)?.reply().map_err(x11)?;
        if owner.owner != NONE {
            return self.start(true);
        }
        self.b.lock().held = Held::Nothing;
        self.b.read.notify_all();
        Ok(())
    }

    fn start(&mut self, first: bool) -> Result<()> {
        self.b.lock().held = Held::Reading;
        self.read = Some(Reading {
            stage: Stage::Targets,
            what: What::Text,
            secret: false,
            text: None,
            html: false,
            plain: Vec::new(),
            first,
            data: Vec::new(),
            started: Instant::now(),
        });
        self.convert(self.b.atom("TARGETS"))
    }

    /// Asks the clipboard's owner for a target.
    fn convert(&self, target: Atom) -> Result<()> {
        let b = self.b;
        b.x.convert_selection(b.win, b.atom("CLIPBOARD"), target, b.atom(OURS), CURRENT_TIME).map_err(x11)?;
        Ok(())
    }

    /// Ends a read, reports its item, and starts the next one if the owner
    /// changed meanwhile.
    fn finish(&mut self, it: Result<Option<Item>>) -> Result<()> {
        let first = self.read.take().is_some_and(|r| r.first);
        let mut s = self.b.lock();
        // A read that ends while this client owns CLIPBOARD was answered by
        // itself, or its text was replaced by a write: it is no copy.
        if !s.owned {
            s.held = Held::of(&it);
            self.b.read.notify_all();
            match it {
                Ok(Some(it)) if !first => self.b.changes.push(it),
                Ok(_) => {}
                Err(e) => (self.b.log)(&cbb_core::said!("cbb: reading the clipboard: {}", e.for_log())),
            }
        }
        drop(s);
        if std::mem::take(&mut self.again) { self.start(false) } else { Ok(()) }
    }

    /// Ends a read that failed by why, or whose owner refused it if None: with
    /// the text alone when it was the formatted text that failed, else with
    /// nothing.
    fn fail(&mut self, why: Option<Error>) -> Result<()> {
        let (text, secret) = self.read.as_mut().map(|r| (std::mem::take(&mut r.plain), r.secret)).unwrap_or_default();
        if text.is_empty() {
            return self.finish(why.map_or(Ok(None), Err));
        }
        (self.b.log)(&cbb_core::said!(
            "cbb: reading the clipboard's formatted text: {}; its text goes alone",
            why.map_or("its program does not give it".into(), |e| e.for_log())
        ));
        self.finish(Ok(Some(Item { text, secret, ..Default::default() })))
    }

    /// Takes the property that the owner put its answer into; None when it has
    /// more than limit bytes.
    fn take(&self, property: Atom, limit: usize) -> Result<Option<GetPropertyReply>> {
        let words = u32::try_from(limit.div_ceil(4)).unwrap_or(u32::MAX);
        let got = self.b.x.get_property(true, self.b.win, property, AtomEnum::ANY, 0, words).map_err(x11)?;
        Ok(got.reply().ok().filter(|p| p.bytes_after == 0))
    }

    /// Handles the answer to a conversion of CLIPBOARD.
    fn converted(&mut self, e: &SelectionNotifyEvent) -> Result<()> {
        let Some(r) = self.read.as_ref().filter(|_| e.selection == self.b.atom("CLIPBOARD")) else {
            return Ok(());
        };
        if e.property == NONE {
            return self.fail(None); // the owner refused
        }
        let (stage, limit) = (r.stage, r.limit());
        let Some(p) = self.take(e.property, limit)? else { return self.fail(Some(too_long(limit))) };
        match stage {
            Stage::Targets => {
                let targets: Vec<Atom> = p.value32().map(Iterator::collect).unwrap_or_default();
                self.choose(&targets)
            }
            Stage::Data if p.type_ == self.b.atom("INCR") => {
                if let Some(r) = &mut self.read {
                    r.stage = Stage::Pieces;
                }
                Ok(())
            }
            Stage::Data => self.finished(p.value),
            Stage::Pieces => Ok(()),
        }
    }

    /// Chooses what to read of the targets that the owner offers.
    fn choose(&mut self, targets: &[Atom]) -> Result<()> {
        let b = self.b;
        let Some(r) = &mut self.read else { return Ok(()) };
        let offered = |names: &[&'static str]| names.iter().copied().find(|t| targets.contains(&b.atom(t)));
        r.secret = offered(&[SECRET_TYPE]).is_some();
        r.html = offered(&[HTML]).is_some();
        r.text = offered(&TEXT_TYPES).map(|t| b.atom(t));
        r.stage = Stage::Data;
        // Files win over the text of their paths that file managers add. An
        // image counts without a text only: a copy in an image editor, or a
        // screenshot; a spreadsheet offers a picture of the cells too.
        let target = if let Some(t) = offered(&FILE_TYPES) {
            r.what = What::Files(t);
            b.atom(t)
        } else if let Some(text) = r.text {
            text
        } else if let Some(t) = offered(&IMAGE_TYPES) {
            r.what = What::Image(t);
            b.atom(t)
        } else {
            // An owner that lists no text target may still convert to
            // UTF8_STRING, as many old programs do.
            b.atom("UTF8_STRING")
        };
        self.convert(target)
    }

    /// Ends a read with the bytes read, or reads the text instead of a list of
    /// files that names no file here, or the formatted text after the text.
    fn finished(&mut self, data: Vec<u8>) -> Result<()> {
        let Some(r) = &mut self.read else { return Ok(()) };
        let secret = r.secret;
        let it = match r.what {
            What::Files(t) => {
                let files = file_paths(t, &data);
                if let (true, Some(text)) = (files.is_empty(), r.text) {
                    (r.what, r.stage, r.data) = (What::Text, Stage::Data, Vec::new());
                    return self.convert(text);
                }
                Item { files, secret, ..Default::default() }
            }
            What::Image(_) if data.is_empty() => Item::default(),
            What::Image(t) => {
                let image = Image { kind: t.into(), data: Arc::new(data) };
                Item { image: Some(image), secret, ..Default::default() }
            }
            What::Text if r.html && !data.is_empty() => {
                (r.what, r.stage, r.data, r.plain) = (What::Html, Stage::Data, Vec::new(), data);
                return self.convert(self.b.atom(HTML));
            }
            What::Text => Item { text: data, secret, ..Default::default() },
            What::Html => {
                let text = std::mem::take(&mut r.plain);
                Item { text, html: html_text(&data), secret, ..Default::default() }
            }
        };
        let empty = it.text.is_empty() && it.files.is_empty() && it.image.is_none();
        self.finish(Ok((!empty).then_some(it)))
    }

    /// Handles property changes: the pieces of a read on our window, and the
    /// requests for the next piece of a transfer.
    fn property(&mut self, e: &PropertyNotifyEvent) -> Result<()> {
        if e.window == self.b.win && e.atom == self.b.atom(OURS) && e.state == Property::NEW_VALUE {
            let Some(r) = self.read.as_ref().filter(|r| r.stage == Stage::Pieces) else { return Ok(()) };
            let limit = r.limit();
            let Some(p) = self.take(e.atom, limit)? else { return self.fail(Some(too_long(limit))) };
            let Some(r) = &mut self.read else { return Ok(()) };
            if p.value.is_empty() {
                let data = std::mem::take(&mut r.data);
                return self.finished(data);
            }
            r.data.extend_from_slice(&p.value);
            return if r.data.len() > limit { self.fail(Some(too_long(limit))) } else { Ok(()) };
        }
        if e.state != Property::DELETE {
            return Ok(());
        }
        let Some(s) = self.sends.get_mut(&(e.window, e.atom)) else { return Ok(()) };
        let rest = &s.given.of(s.name).unwrap_or_default()[s.at..];
        let piece = &rest[..rest.len().min(self.b.chunk)];
        self.b.x.change_property8(PropMode::REPLACE, e.window, e.atom, s.typ, piece).map_err(x11)?;
        s.at += piece.len();
        if piece.is_empty() {
            self.sends.remove(&(e.window, e.atom)); // the empty piece ends the transfer
        }
        Ok(())
    }

    /// Answers another program's request for a selection that we own.
    fn serve(&mut self, e: &SelectionRequestEvent) -> Result<()> {
        // An obsolete client names no property.
        let property = if e.property == NONE { e.target } else { e.property };
        let given = self.b.lock().given.clone();
        let done = match &given {
            Some(given) => self.answer(e, property, given)?,
            None => false,
        };
        let told = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: e.time,
            requestor: e.requestor,
            selection: e.selection,
            target: e.target,
            property: if done { property } else { NONE },
        };
        self.b.x.send_event(false, e.requestor, EventMask::NO_EVENT, told).map_err(x11)?;
        if !done || e.target == self.b.atom(SECRET_TYPE) {
            return Ok(());
        }
        self.b.x.flush().map_err(x11)?;
        let mut s = self.b.lock();
        // Not of a write before the last.
        if !given.is_some_and(|g| s.given.as_ref().is_some_and(|now| Arc::ptr_eq(&g, now))) {
            return Ok(());
        }
        if e.target == self.b.atom("TARGETS") {
            s.asked.push(e.selection);
        } else {
            s.reads.read();
        }
        self.b.told.notify_all();
        Ok(())
    }

    /// Puts what e asks for into its property; false for a target that given is
    /// not offered as.
    fn answer(&mut self, e: &SelectionRequestEvent, property: Atom, given: &Arc<Given>) -> Result<bool> {
        let b = self.b;
        let types = given.types();
        if e.target == b.atom("TARGETS") {
            let targets: Vec<Atom> = ["TARGETS", "TIMESTAMP"].into_iter().chain(types).map(|t| b.atom(t)).collect();
            b.x.change_property32(PropMode::REPLACE, e.requestor, property, b.atom("ATOM"), &targets).map_err(x11)?;
            return Ok(true);
        }
        let Some(name) = ATOMS.into_iter().find(|t| types.contains(t) && b.atom(t) == e.target) else {
            return Ok(false);
        };
        let Some(data) = given.of(name) else { return Ok(false) };
        let typ = if matches!(name, "TEXT" | SECRET_TYPE) { b.atom("UTF8_STRING") } else { e.target };
        if data.len() <= b.chunk {
            b.x.change_property8(PropMode::REPLACE, e.requestor, property, typ, data).map_err(x11)?;
            return Ok(true);
        }
        // INCR: announce the size, then send a piece each time the other
        // program deletes the property.
        self.sends.retain(|_, s| s.started.elapsed() < SEND_TIME);
        let events = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        b.x.change_window_attributes(e.requestor, &events).map_err(x11)?;
        let sending = Sending { given: Arc::clone(given), name, at: 0, typ, started: Instant::now() };
        self.sends.insert((e.requestor, property), sending);
        let size = [u32::try_from(data.len()).unwrap_or(u32::MAX)];
        b.x.change_property32(PropMode::REPLACE, e.requestor, property, b.atom("INCR"), &size).map_err(x11)?;
        Ok(true)
    }
}

impl Board for X11 {
    fn current(&self) -> Result<Option<Item>> {
        // What the clipboard holds may still be reading; give it a moment.
        let until = Instant::now() + READ_TIME;
        let mut s = self.lock();
        while s.held.reading() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            s = self.read.wait_timeout(s, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        s.held.get()
    }

    fn next(&self, stop: &Stop) -> Result<Option<Item>> {
        self.changes.next(stop)
    }

    /// Owns CLIPBOARD and PRIMARY with the item.
    fn write(&self, it: &Item) -> Result<()> {
        let given = Arc::new(Given::new(it, &self.files.start(&it.files)));
        {
            let mut s = self.lock();
            s.given = Some(given);
            s.owned = true;
            s.asked.clear();
            s.reads.write();
            s.held = Held::Item(it.clone());
            self.read.notify_all();
        }
        for name in ["CLIPBOARD", "PRIMARY"] {
            let set = self.x.set_selection_owner(self.win, self.atom(name), CURRENT_TIME);
            set.map_err(x11)?.check().map_err(x11)?;
        }
        Ok(())
    }

    /// The X server answered the write, so each X11 program gets it now. A
    /// Wayland compositor hears of it as one more X11 program, and gives it to
    /// the Wayland programs once it asked for the types of both selections.
    fn settled(&self) -> Result<()> {
        self.lock().reads.keys = true;
        if !on_wayland() {
            return Ok(());
        }
        let both = [self.atom("CLIPBOARD"), self.atom("PRIMARY")];
        let missing = |s: &mut State| !both.iter().all(|a| s.asked.contains(a));
        let (_s, over) =
            self.told.wait_timeout_while(self.lock(), TAKE_TIME, missing).unwrap_or_else(|e| e.into_inner());
        if over.timed_out() {
            return Err(Error::msg(cbb_core::en!("the compositor did not answer")));
        }
        Ok(())
    }

    /// Gives up the selections if we still own CLIPBOARD.
    fn clear_if_unchanged(&self) -> Result<()> {
        {
            let mut s = self.lock();
            if !std::mem::take(&mut s.owned) {
                return Ok(());
            }
            s.given = None;
            s.held = Held::Nothing;
        }
        for name in ["CLIPBOARD", "PRIMARY"] {
            let owner = self.x.get_selection_owner(self.atom(name)).map_err(x11)?.reply();
            if owner.is_ok_and(|o| o.owner == self.win) {
                self.x.set_selection_owner(NONE, self.atom(name), CURRENT_TIME).map_err(x11)?;
            }
        }
        self.ask(Work::DropSends)
    }

    fn holds(&self, text: &[u8]) -> bool {
        let s = self.lock();
        s.owned && s.given.as_ref().is_some_and(|g| *g.text == text)
    }

    fn reads(&self) -> Option<u32> {
        Some(self.lock().reads.count)
    }

    fn read_by_itself(&self) {
        Reads::wait(self.lock(), &self.told, |s| &mut s.reads);
    }

    fn takes(&self) -> Takes {
        TAKES
    }

    /// The desktop: XTEST in an X11 session. In a Wayland session XWayland's
    /// keys reach only X11 programs, so the keys go through the uinput helper
    /// or the RemoteDesktop portal there, as on GNOME.
    fn target(&self) -> Option<&dyn Target> {
        (!on_wayland() || self.keys.as_ref().is_some_and(|k| k.there())).then_some(self)
    }

    fn target_found(&self) -> Option<Stop> {
        self.keys.as_ref()?.found()
    }

    fn close(&self) {
        if let Some(k) = &self.keys {
            k.close();
        }
        self.files.stop();
        let _ = self.x.flush();
        // SAFETY: shutdown only ends the connection of the socket, which the
        // event thread then hears.
        unsafe { libc::shutdown(self.x.stream().as_raw_fd(), libc::SHUT_RDWR) };
    }
}
