// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard of a Wayland session through data-control, which lets a
//! client without a window read and set it. The standard protocol,
//! ext-data-control-v1, and the older wlr-data-control-unstable-v1 have the
//! same requests and events.

use std::collections::HashMap;
use std::os::fd::OwnedFd;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::file_transfer::Transfers;
use super::files::{FILE_TYPES, MAX_LIST, file_paths};
use super::html::html_text;
use super::wayland_paste::{Inject, VIRTUAL_KEYBOARDS};
use super::wl::{Args, Conn, Events, Request};
use super::{
    Changes, Given, Held, IMAGE_TIME, IMAGE_TYPES, Keyboard, READ_TIME, Reads, SECRET_TYPE, TAKES, TEXT_TYPES,
    WRITE_TIME, paste_keys, too_long,
};
use crate::agent::Log;
use crate::agent::connector::{Board, Item, MAX_HTML, MAX_IMAGE, MAX_TEXT, Takes, Target};
use crate::agent::media::Image;
use crate::agent::stop::Stop;
use crate::error::{Context, Error, Result};
use crate::fds;
use crate::mediafile::HTML;

const DATA_CONTROLS: [&str; 2] = ["ext_data_control_manager_v1", "zwlr_data_control_manager_v1"];

// Opcodes, the same in both protocols.
const MANAGER_CREATE_SOURCE: u16 = 0;
const MANAGER_GET_DEVICE: u16 = 1;

const DEVICE_SET_SELECTION: u16 = 0;
const DEVICE_SET_PRIMARY: u16 = 2;
const DEVICE_OFFERED: u16 = 0;
const DEVICE_SELECTION: u16 = 1;
const DEVICE_FINISHED: u16 = 2;
const DEVICE_PRIMARY: u16 = 3;

const SOURCE_OFFER: u16 = 0;
const SOURCE_DESTROY: u16 = 1;
const SOURCE_SEND: u16 = 0;
const SOURCE_CANCELLED: u16 = 1;

const OFFER_RECEIVE: u16 = 0;
const OFFER_DESTROY: u16 = 1;
const OFFER_TYPE: u16 = 0;

/// The objects of a board, by what their events mean.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Device,
    Offer,
    Source,
    /// A source that is destroyed, until the compositor confirms it with
    /// delete_id: a send event may still come for it, and its descriptor must
    /// not stay queued for the next event that takes one.
    Gone,
    /// One whose events say nothing that matters here.
    Silent,
}

struct State {
    /// The types of each live offer.
    offers: HashMap<u32, Vec<String>>,
    /// The clipboard's offer, 0 if empty.
    current: u32,
    /// The clipboard source that this client set, 0 if none, and the primary
    /// selection's.
    own: u32,
    own_primary: u32,
    /// The selection events still to come for our own writes.
    own_pending: u32,
    /// The selection at open was announced; later ones are changes.
    opened: bool,
    /// What each source not yet destroyed gives.
    sources: HashMap<u32, Arc<Given>>,
    held: Held,
    /// The reads of what the latest write put there.
    reads: Reads,
}

impl Default for State {
    fn default() -> State {
        State {
            offers: HashMap::new(),
            current: 0,
            own: 0,
            own_primary: 0,
            own_pending: 0,
            opened: false,
            sources: HashMap::new(),
            held: Held::default(),
            reads: Reads::new(None),
        }
    }
}

/// See the module.
pub struct Wayland {
    pub(super) conn: Arc<Conn<Kind>>,
    pub(super) log: Log,
    manager: u32,
    device: u32,
    pub(super) seat: u32,
    /// The virtual keyboard manager, if the compositor has one.
    pub(super) keyboards: Option<u32>,
    /// A paste's keys on GNOME and KDE, which have no virtual keyboard; None
    /// without a way.
    pub(super) keys: Option<Box<dyn Keyboard>>,
    pub(super) inject: Mutex<Inject>,
    files: Transfers,
    state: Mutex<State>,
    /// Told when a read of the clipboard ends.
    read: Condvar,
    /// Told when a program asks for what this client gives.
    told: Condvar,
    pub(super) changes: Arc<Changes>,
}

impl Wayland {
    /// Connects to the Wayland session and binds data-control.
    pub fn open(log: &Log) -> Result<Arc<dyn Board>> {
        let (conn, events) = Conn::connect()?;
        let board = Wayland::on(&conn, events, log).inspect_err(|_| conn.close())?;
        Ok(board)
    }

    pub(crate) fn on(conn: &Arc<Conn<Kind>>, mut events: Events<Kind>, log: &Log) -> Result<Arc<Wayland>> {
        let registry = events.registry()?;
        let Some(manager) = DATA_CONTROLS.iter().find_map(|name| events.find(name)) else {
            return Err(Error::msg(cbb_core::en!("wayland: the compositor offers no data-control protocol")));
        };
        let Some(seat) = events.find("wl_seat") else {
            return Err(Error::msg("wayland: the compositor has no seat"));
        };
        let manager = events.bind(registry, manager, 2, Kind::Silent)?;
        let seat = events.bind(registry, seat, 1, Kind::Silent)?;
        let keyboards = match events.find(VIRTUAL_KEYBOARDS) {
            Some(g) => Some(events.bind(registry, g, 1, Kind::Silent)?),
            None => None,
        };
        let keys = if keyboards.is_some() { None } else { paste_keys(log) };
        let device = conn.create(manager, MANAGER_GET_DEVICE, Kind::Device, |id| Request::new().uint(id).uint(seat))?;
        let board = Arc::new(Wayland {
            conn: Arc::clone(conn),
            log: Arc::clone(log),
            manager,
            device,
            seat,
            keyboards,
            keys,
            inject: Mutex::default(),
            files: Transfers::new(log),
            state: Mutex::default(),
            read: Condvar::new(),
            told: Condvar::new(),
            changes: Arc::default(),
        });
        // The device announces the current selection right away; it is what
        // the clipboard holds, not a change.
        events.roundtrip(&mut |kind, id, op, a| board.event(kind, id, op, a))?;
        board.lock().opened = true;
        let me = Arc::clone(&board);
        std::thread::spawn(move || {
            let why = loop {
                if let Err(e) = events.next(&mut |kind, id, op, a| me.event(kind, id, op, a)) {
                    break e;
                }
            };
            me.changes.end(why.for_log());
        });
        Ok(board)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn event(self: &Arc<Wayland>, kind: Kind, id: u32, op: u16, a: &mut Args) -> Result<()> {
        match (kind, op) {
            (Kind::Device, DEVICE_OFFERED) => {
                let offer = a.uint()?;
                self.lock().offers.insert(offer, Vec::new());
                self.conn.becomes(offer, Kind::Offer);
            }
            (Kind::Device, DEVICE_SELECTION) => self.selection(a.uint()?),
            // Mouse selections are not sent to the group; let the offer go.
            (Kind::Device, DEVICE_PRIMARY) => self.drop_offer(a.uint()?),
            (Kind::Device, DEVICE_FINISHED) => {
                return Err(Error::msg("wayland: the data-control device was taken away"));
            }
            (Kind::Offer, OFFER_TYPE) => {
                let typ = a.string()?;
                if let Some(types) = self.lock().offers.get_mut(&id) {
                    types.push(typ);
                }
            }
            (Kind::Source, SOURCE_SEND) => {
                let (typ, fd) = (a.string()?, a.fd()?);
                let given = {
                    let mut s = self.lock();
                    if [s.own, s.own_primary].contains(&id) && typ != SECRET_TYPE {
                        s.reads.read();
                        self.told.notify_all();
                    }
                    s.sources.get(&id).cloned()
                };
                if let Some(given) = given {
                    std::thread::spawn(move || give(&given, &typ, &fd));
                }
            }
            (Kind::Source, SOURCE_CANCELLED) => {
                {
                    let mut s = self.lock();
                    if s.own == id {
                        s.own = 0;
                    }
                    if s.own_primary == id {
                        s.own_primary = 0;
                    }
                }
                self.destroy_source(id);
            }
            (Kind::Gone, SOURCE_SEND) => {
                a.string()?;
                drop(a.fd()?);
            }
            _ => {}
        }
        Ok(())
    }

    /// Destroys an offer once. It holds the state while it sends, as receive
    /// does, so that a receive never follows the destroy.
    fn drop_offer(&self, id: u32) {
        let mut s = self.lock();
        if s.offers.remove(&id).is_some() {
            let _ = self.conn.send(id, OFFER_DESTROY, &Request::new());
        }
        drop(s);
        self.conn.forget(id);
    }

    /// Handles a new clipboard selection: it is read in the background, since
    /// its owner may take its time.
    fn selection(self: &Arc<Wayland>, id: u32) {
        let (old, types, own, change) = {
            let mut s = self.lock();
            let old = std::mem::replace(&mut s.current, id);
            // Our writes come back in order, one selection event each. A copy
            // made by another program between them would be taken for ours, and
            // ours for a copy, which the service then sees as an echo.
            let own = id != 0 && s.own_pending > 0;
            if own {
                s.own_pending -= 1;
            } else {
                s.held = if id == 0 { Held::Nothing } else { Held::Reading };
                self.read.notify_all();
            }
            (old, s.offers.get(&id).cloned().unwrap_or_default(), own, s.opened)
        };
        if old != id {
            self.drop_offer(old);
        }
        if id == 0 || own {
            return;
        }
        let me = Arc::clone(self);
        std::thread::spawn(move || {
            let it = me.take(id, &types);
            let mut s = me.lock();
            if s.current != id || !s.held.reading() {
                return; // already replaced
            }
            s.held = Held::of(&it);
            me.read.notify_all();
            match it {
                Ok(Some(it)) if change => me.changes.push(it),
                Ok(_) => {}
                Err(e) => (me.log)(&cbb_core::said!("cbb: reading the clipboard: {}", e.for_log())),
            }
        });
    }

    /// Receives the text of an offer, or its files, as a file manager copies
    /// them, or its image if it has no text; None if it has none of them.
    fn take(&self, id: u32, types: &[String]) -> Result<Option<Item>> {
        let has = |t: &str| types.iter().any(|have| have == t);
        let secret = has(SECRET_TYPE);
        if let Some(t) = FILE_TYPES.into_iter().find(|t| has(t)) {
            let files = file_paths(t, &self.receive(id, t, MAX_LIST, READ_TIME)?);
            if !files.is_empty() {
                return Ok(Some(Item { files, secret, ..Default::default() }));
            }
            // Links, not files: the text, if any.
        }
        let Some(t) = TEXT_TYPES.into_iter().find(|t| has(t)) else {
            let Some(t) = IMAGE_TYPES.into_iter().find(|t| has(t)) else { return Ok(None) };
            let data = self.receive(id, t, MAX_IMAGE, IMAGE_TIME)?;
            if data.is_empty() {
                return Ok(None);
            }
            let image = Image { kind: t.into(), data: Arc::new(data) };
            return Ok(Some(Item { image: Some(image), secret, ..Default::default() }));
        };
        let mut it = Item { text: self.receive(id, t, MAX_TEXT, READ_TIME)?, secret, ..Default::default() };
        if it.text.is_empty() {
            return Ok(None);
        }
        // Formatted text next to the text, as a browser or an office program
        // copies it; without it, or when it cannot be read, the text alone.
        if has(HTML) {
            match self.receive(id, HTML, MAX_HTML, READ_TIME) {
                Ok(html) => it.html = html_text(&html),
                Err(e) => (self.log)(&cbb_core::said!(
                    "cbb: reading the clipboard's formatted text: {}; its text goes alone",
                    e.for_log()
                )),
            }
        }
        Ok(Some(it))
    }

    /// Reads the offer's data of the type typ through a pipe, at most limit
    /// bytes within time; none when the offer is gone.
    fn receive(&self, id: u32, typ: &str, limit: usize, time: Duration) -> Result<Vec<u8>> {
        let broke = || cbb_core::en!("cannot read the clipboard");
        let (from, to) =
            rustix::pipe::pipe_with(rustix::pipe::PipeFlags::CLOEXEC).map_err(std::io::Error::from).context(broke())?;
        {
            // A newer selection may have destroyed the offer meanwhile; a
            // receive for a destroyed offer is a protocol error that ends the
            // connection.
            let s = self.lock();
            if !s.offers.contains_key(&id) {
                return Ok(Vec::new());
            }
            self.conn.send(id, OFFER_RECEIVE, &Request::new().string(typ).fd(&to))?;
        }
        drop(to);
        let data = fds::read_all(&from, limit, time).context(broke())?;
        if data.len() > limit {
            return Err(too_long(limit));
        }
        Ok(data)
    }

    /// Makes a data source that gives given.
    fn source(&self, given: &Arc<Given>) -> Result<u32> {
        let id = self.conn.create(self.manager, MANAGER_CREATE_SOURCE, Kind::Source, |id| Request::new().uint(id))?;
        self.lock().sources.insert(id, Arc::clone(given));
        for t in given.types() {
            self.conn.send(id, SOURCE_OFFER, &Request::new().string(t))?;
        }
        Ok(id)
    }

    /// Destroys a source once, however often it is called: by a newer write,
    /// and by the compositor's cancel.
    fn destroy_source(&self, id: u32) {
        if self.lock().sources.remove(&id).is_some() {
            self.conn.becomes(id, Kind::Gone);
            let _ = self.conn.send(id, SOURCE_DESTROY, &Request::new());
        }
    }
}

/// Writes given's data of the type typ to another program.
fn give(given: &Given, typ: &str, to: &OwnedFd) {
    let text = typ == SECRET_TYPE || TEXT_TYPES.contains(&typ);
    if let Some(data) = given.of(typ) {
        // A program that asked and does not read has itself to blame.
        let _ = fds::write_all(to, data, if text { WRITE_TIME } else { IMAGE_TIME });
    }
}

impl Board for Wayland {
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

    /// Sets the clipboard and the primary selection, so that Ctrl+V works in
    /// applications and Shift+Insert and the middle button in terminals.
    fn write(&self, it: &Item) -> Result<()> {
        let given = Arc::new(Given::new(it, &self.files.start(&it.files)));
        let source = self.source(&given)?;
        let old = {
            let mut s = self.lock();
            s.own_pending += 1;
            s.reads.write();
            std::mem::replace(&mut s.own, source)
        };
        let set = self.conn.send(self.device, DEVICE_SET_SELECTION, &Request::new().uint(source));
        if let Err(e) = set {
            self.lock().own_pending -= 1;
            return Err(e);
        }
        if let Ok(primary) = self.source(&given) {
            self.lock().own_primary = primary;
            let _ = self.conn.send(self.device, DEVICE_SET_PRIMARY, &Request::new().uint(primary));
        }
        self.lock().held = Held::Item(it.clone());
        self.read.notify_all();
        self.destroy_source(old);
        Ok(())
    }

    /// The compositor handles a connection's requests in their order.
    fn settled(&self) -> Result<()> {
        self.lock().reads.keys = true;
        self.sync()
    }

    /// Empties the clipboard if it still holds our last write, and the primary
    /// selection if it still holds ours.
    fn clear_if_unchanged(&self) -> Result<()> {
        let (own, primary) = {
            let s = self.lock();
            (s.own, s.own_primary)
        };
        if own != 0 {
            self.conn.send(self.device, DEVICE_SET_SELECTION, &Request::new().uint(0))?;
        }
        if primary != 0 {
            let _ = self.conn.send(self.device, DEVICE_SET_PRIMARY, &Request::new().uint(0));
        }
        Ok(())
    }

    fn holds(&self, text: &[u8]) -> bool {
        let s = self.lock();
        s.own != 0 && matches!(&s.held, Held::Item(it) if it.text == text)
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

    /// The desktop, when the compositor has virtual keyboards, or the session
    /// the uinput helper or the RemoteDesktop portal (GNOME, KDE).
    fn target(&self) -> Option<&dyn Target> {
        (self.keyboards.is_some() || self.keys.as_ref().is_some_and(|k| k.there())).then_some(self)
    }

    fn target_found(&self) -> Option<Stop> {
        self.keys.as_ref()?.found()
    }

    fn close(&self) {
        if let Some(k) = &self.keys {
            k.close();
        }
        self.files.stop();
        self.conn.close();
    }
}
