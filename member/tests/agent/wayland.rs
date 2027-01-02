// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A Wayland compositor for the agent alone: a clipboard that programs
//! without a window may read and set (data-control, the standard protocol or
//! the older one of wlroots), and virtual keyboards that type into a field
//! with the focus. It ends the connection of a client that breaks the
//! protocol, as a real one does, and remembers why.

use std::collections::{HashMap, VecDeque};
use std::io::Write as _;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::fds::{self, Incoming};
use crate::service::LIMIT;
use crate::session::Session;

pub const EXT: &str = "ext_data_control_manager_v1";
pub const WLR: &str = "zwlr_data_control_manager_v1";
pub const KEYS: &str = "zwp_virtual_keyboard_manager_v1";

/// What another program copied: its types with their bytes. A type with no
/// bytes of its own here is asked for and never answered.
pub type Copy = Vec<(String, Option<Vec<u8>>)>;

/// What an object of the agent's connection is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Registry,
    Seat,
    Manager,
    Device,
    Source,
    Offer,
    KeysManager,
    Keyboard,
}

/// What the clipboard, or the primary selection, holds.
#[derive(Clone, Default)]
enum Holds {
    #[default]
    Nothing,
    /// Another program's copy.
    Copy(Copy),
    /// A source of the agent.
    Source(u32),
}

/// A key that the agent pressed: the name that its keymap gives it, and
/// what it pastes, if it is the paste keys.
struct Press {
    name: String,
    shift: bool,
}

/// The way to the agent: its socket, and the events that a thread of their
/// own writes into it, so that an agent that does not read holds up no one.
struct To {
    socket: UnixStream,
    events: Sender<(Vec<u8>, Option<OwnedFd>)>,
}

impl To {
    /// It writes at most piece bytes at a time.
    fn new(socket: UnixStream, piece: usize) -> To {
        let (events, queue) = channel::<(Vec<u8>, Option<OwnedFd>)>();
        let to = socket.try_clone().unwrap();
        std::thread::spawn(move || {
            for (data, fd) in queue {
                let mut fd = fd.as_ref().map(AsRawFd::as_raw_fd);
                for piece in data.chunks(piece) {
                    if fds::send(&to, piece, fd.take().as_slice()).is_err() {
                        return; // the agent is gone
                    }
                }
            }
        });
        To { socket, events }
    }
}

#[derive(Default)]
struct State {
    to: Option<To>,
    objects: HashMap<u32, Kind>,
    /// The types of the agent's sources.
    sources: HashMap<u32, Vec<String>>,
    used: Vec<u32>,
    bound: Vec<String>,
    /// What each offer to the agent holds.
    offers: HashMap<u32, Holds>,
    next_offer: u32,
    device: u32,
    clipboard: Holds,
    primary: Holds,
    /// The keymap of the virtual keyboard: the name of each evdev key.
    keys: HashMap<u32, String>,
    keymaps: Vec<String>,
    shift: bool,
    down: Vec<u32>,
    pressed: VecDeque<Press>,
    /// What the field with the focus holds.
    field: String,
    /// The types that the clipboard offered at each paste into the field.
    pastes: Vec<Vec<String>>,
    /// The descriptors of copies that are never written.
    held: Vec<OwnedFd>,
    broken: Option<String>,
    slow: bool,
    /// How long the field with the focus waits before it takes a paste.
    late: Duration,
    deaf: bool,
    pieces: bool,
}

/// The compositor: its clipboard, and the field with the focus.
#[derive(Clone)]
pub struct Compositor {
    state: Arc<(Mutex<State>, Condvar)>,
}

impl Compositor {
    /// Starts a compositor that offers the protocols, each a name of a
    /// global, for the session, whose WAYLAND_DISPLAY it becomes.
    pub fn start(s: &mut Session, offers: &[&str]) -> Compositor {
        Self::start_as(s, "wayland-7", offers, Holds::Nothing)
    }

    /// As start, with a copy of another program in the clipboard already.
    pub fn start_with(s: &mut Session, offers: &[&str], copy: Copy) -> Compositor {
        Self::start_as(s, "wayland-7", offers, Holds::Copy(copy))
    }

    fn start_as(s: &mut Session, name: &str, offers: &[&str], clipboard: Holds) -> Compositor {
        let socket = s.dir.join("run").join(name);
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).unwrap();
        s.set("WAYLAND_DISPLAY", name);
        let state = State { clipboard, next_offer: 0xff00_0000, ..State::default() };
        let state = Arc::new((Mutex::new(state), Condvar::new()));
        let globals: Vec<String> = ["wl_compositor", "wl_seat"].iter().chain(offers).map(|g| (*g).into()).collect();
        let shared = state.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { return };
                // One client at a time: the agent, or the one after it.
                serve(&shared, stream, &globals);
            }
        });
        let shared = state.clone();
        std::thread::spawn(move || field(&shared));
        Compositor { state }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.0.lock().unwrap()
    }

    /// Waits until the state is as is says.
    fn wait<T>(&self, what: &str, mut is: impl FnMut(&State) -> Option<T>) -> T {
        let end = Instant::now() + LIMIT;
        let mut st = self.lock();
        loop {
            assert!(st.broken.is_none(), "the agent broke the protocol: {}", st.broken.as_ref().unwrap());
            if let Some(v) = is(&st) {
                return v;
            }
            let left = end.checked_duration_since(Instant::now());
            let left = left.unwrap_or_else(|| panic!("timed out: {what}; the field holds {:?}", st.field));
            st = self.state.1.wait_timeout(st, left.min(Duration::from_millis(100))).unwrap().0;
        }
    }

    /// Another program copies.
    pub fn copy(&self, types: &[(&str, &[u8])]) {
        self.set(types.iter().map(|(t, d)| ((*t).into(), Some(d.to_vec()))).collect());
    }

    /// Another program copies; a type without bytes is never answered.
    pub fn set(&self, copy: Copy) {
        let mut st = self.lock();
        st.select(Holds::Copy(copy), false);
        st.ok();
    }

    /// The person selects something with the mouse.
    pub fn mouse(&self, text: &str) {
        let mut st = self.lock();
        st.select(Holds::Copy(vec![("text/plain;charset=utf-8".into(), Some(text.into()))]), true);
        st.ok();
    }

    /// The types on the clipboard.
    pub fn types(&self) -> Vec<String> {
        let st = self.lock();
        st.ok();
        st.types(&st.clipboard)
    }

    /// What the clipboard, or the primary selection, holds as typ.
    pub fn get(&self, primary: bool, typ: &str) -> Option<Vec<u8>> {
        let st = self.lock();
        st.ok();
        let from = st.give(if primary { &st.primary } else { &st.clipboard }, typ)?;
        drop(st); // the agent writes it while the compositor goes on
        Some(from.read())
    }

    /// Waits until the clipboard holds text, as the agent writes it.
    pub fn holds(&self, text: &str) {
        let end = Instant::now() + LIMIT;
        while !self.types().iter().any(|t| t == "text/plain;charset=utf-8")
            || self.get(false, "text/plain;charset=utf-8").as_deref() != Some(text.as_bytes())
        {
            assert!(Instant::now() < end, "timed out: the clipboard holds {text:?}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Waits until the clipboard offers typ, and returns what it is.
    pub fn offered(&self, typ: &str) -> Vec<u8> {
        self.wait(&format!("the clipboard offers {typ}"), |st| {
            st.types(&st.clipboard).contains(&typ.to_string()).then_some(())
        });
        self.get(false, typ).unwrap()
    }

    /// Waits until the clipboard is empty.
    pub fn holds_nothing(&self) {
        self.wait("nothing on the clipboard", |st| matches!(st.clipboard, Holds::Nothing).then_some(()));
    }

    /// A key that reaches the compositor another way than the agent's
    /// virtual keyboard: its evdev code, and whether it goes down.
    pub fn key(&self, code: u32, down: bool) {
        let mut st = self.lock();
        let name = match code {
            28 => "Return",
            42 => {
                st.shift = down;
                return;
            }
            110 => "Insert",
            _ => panic!("the key {code}"),
        };
        if down {
            let press = Press { name: name.into(), shift: st.shift };
            st.pressed.push_back(press);
            self.state.1.notify_all();
        }
    }

    /// Waits until the field with the focus holds want, and no other text.
    pub fn field_holds(&self, want: &str) {
        self.wait(&format!("the field holds {want:?}"), |st| (st.field == want).then_some(()));
    }

    /// The types that the clipboard offered at each paste into the field.
    pub fn pastes(&self) -> Vec<Vec<String>> {
        self.lock().pastes.clone()
    }

    /// The keymaps that the agent's keyboard was given, in their order.
    pub fn keymaps(&self) -> Vec<String> {
        self.lock().keymaps.clone()
    }

    /// Checks that the agent kept the protocol, and holds no key down.
    pub fn check(&self) {
        self.wait("one live source of the agent for each selection", |st| (st.sources.len() <= 2).then_some(()));
        self.wait("the agent lets the old offers go", |st| (st.offers.len() <= 2).then_some(()));
        let st = self.lock();
        st.ok();
        assert!(st.down.is_empty() && !st.shift, "keys that the agent holds down: {:?}", st.down);
    }

    /// From now on each request waits a little, as on a busy computer, while
    /// keys that come another way do not.
    pub fn slow(&self) {
        self.lock().slow = true;
    }

    /// From now on the program with the focus asks for what it pastes only
    /// after a while, as a busy one does.
    pub fn late(&self, after: Duration) {
        self.lock().late = after;
    }

    /// A clipboard manager, as KDE's Klipper, reads each text that the agent
    /// puts there, by itself and after a while: on a busy computer that is
    /// after the paste keys.
    pub fn manager(&self, after: Duration) {
        let c = self.clone();
        std::thread::spawn(move || {
            let mut last = 0;
            let mut st = c.lock();
            loop {
                let Holds::Source(id) = st.clipboard else {
                    st = c.state.1.wait(st).unwrap();
                    continue;
                };
                if id == last {
                    st = c.state.1.wait(st).unwrap();
                    continue;
                }
                last = id;
                drop(st);
                std::thread::sleep(after);
                let _ = c.get(false, "text/plain;charset=utf-8");
                st = c.lock();
            }
        });
    }

    /// Sends the events to the next client in pieces, which end anywhere.
    pub fn in_pieces(&self) {
        self.lock().pieces = true;
    }

    /// Answers nothing until it is deaf no more, and then the requests that
    /// came meanwhile too, as a compositor that hangs for a while does.
    pub fn deaf(&self, deaf: bool) {
        self.lock().deaf = deaf;
        self.state.1.notify_all();
    }

    /// The data-control protocols that the agent uses.
    pub fn bound(&self) -> Vec<String> {
        self.lock().bound.clone()
    }

    /// How many sources the agent has.
    pub fn sources(&self) -> usize {
        self.lock().sources.len()
    }

    /// Takes the clipboard's device away, as a compositor does when the
    /// seat goes.
    pub fn take_the_device(&self) {
        self.wait("the agent has a device", |st| (st.device != 0).then_some(()));
        let st = self.lock();
        st.event(st.device, 2, &Body::default(), None);
    }

    /// Ends the agent's connection, as a compositor that stops does.
    pub fn stop(&self) {
        if let Some(to) = self.lock().to.take() {
            let _ = to.socket.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// Where the bytes of a copy come from.
enum From {
    Here(Vec<u8>),
    Agent(UnixStream),
}

impl From {
    fn read(self) -> Vec<u8> {
        match self {
            From::Here(d) => d,
            From::Agent(s) => fds::read_all(s, LIMIT).expect("the agent writes what it offers"),
        }
    }
}

/// The body of an event.
#[derive(Default)]
struct Body(Vec<u8>);

impl Body {
    fn uint(mut self, v: u32) -> Body {
        self.0.extend(v.to_ne_bytes());
        self
    }

    fn string(self, s: &str) -> Body {
        let mut b = self.uint(s.len() as u32 + 1);
        b.0.extend(s.as_bytes());
        b.0.push(0);
        while !b.0.len().is_multiple_of(4) {
            b.0.push(0);
        }
        b
    }
}

/// The arguments of a request.
struct Args {
    data: Vec<u8>,
    at: usize,
}

impl Args {
    fn uint(&mut self) -> Result<u32, String> {
        let b = self.data.get(self.at..self.at + 4).ok_or("a request that is too short")?;
        self.at += 4;
        Ok(u32::from_ne_bytes(b.try_into().unwrap()))
    }

    fn string(&mut self) -> Result<String, String> {
        let n = self.uint()? as usize;
        let b = self.data.get(self.at..self.at + n).ok_or("a string that is too short")?;
        self.at += n.next_multiple_of(4);
        let b = b.strip_suffix(b"\0").ok_or("a string without its end")?;
        String::from_utf8(b.into()).map_err(|_| "a string that is not UTF-8".into())
    }
}

impl State {
    fn ok(&self) {
        assert!(self.broken.is_none(), "the agent broke the protocol: {}", self.broken.as_ref().unwrap());
    }

    fn event(&self, id: u32, op: u16, body: &Body, fd: Option<OwnedFd>) {
        let Some(to) = &self.to else { return };
        let mut m = id.to_ne_bytes().to_vec();
        m.extend((((8 + body.0.len()) as u32) << 16 | u32::from(op)).to_ne_bytes());
        m.extend(&body.0);
        // A client that is gone hears nothing more.
        let _ = to.events.send((m, fd));
    }

    fn types(&self, h: &Holds) -> Vec<String> {
        match h {
            Holds::Nothing => Vec::new(),
            Holds::Copy(c) => c.iter().map(|(t, _)| t.clone()).collect(),
            Holds::Source(id) => self.sources.get(id).cloned().unwrap_or_default(),
        }
    }

    /// What a program that pastes typ gets, None when it is not offered.
    fn give(&self, h: &Holds, typ: &str) -> Option<From> {
        if !self.types(h).iter().any(|t| t == typ) {
            return None;
        }
        match h {
            Holds::Nothing => None,
            Holds::Copy(c) => c.iter().find(|(t, _)| t == typ).and_then(|(_, d)| d.clone()).map(From::Here),
            Holds::Source(id) => {
                let (ours, theirs) = UnixStream::pair().unwrap();
                self.event(*id, 0, &Body::default().string(typ), Some(theirs.into()));
                Some(From::Agent(ours))
            }
        }
    }

    /// Puts h into a selection: the source before it is cancelled, and the
    /// agent hears of the new one.
    fn select(&mut self, h: Holds, primary: bool) {
        let old = std::mem::replace(if primary { &mut self.primary } else { &mut self.clipboard }, h);
        if let Holds::Source(id) = old
            && self.sources.contains_key(&id)
        {
            self.event(id, 1, &Body::default(), None);
        }
        self.announce(primary);
    }

    fn announce(&mut self, primary: bool) {
        if self.device == 0 {
            return;
        }
        let h = if primary { self.primary.clone() } else { self.clipboard.clone() };
        let mut id = 0;
        if !matches!(h, Holds::Nothing) {
            id = self.next_offer;
            self.next_offer += 1;
            self.event(self.device, 0, &Body::default().uint(id), None);
            for t in self.types(&h) {
                self.event(id, 0, &Body::default().string(&t), None);
            }
            self.objects.insert(id, Kind::Offer);
            self.offers.insert(id, h);
        }
        self.event(self.device, if primary { 3 } else { 1 }, &Body::default().uint(id), None);
    }

    /// Empties the selections that the agent, which is gone, owned.
    fn forget_the_agents(&mut self) {
        for h in [&mut self.clipboard, &mut self.primary] {
            if matches!(h, Holds::Source(_)) {
                *h = Holds::Nothing;
            }
        }
    }

    /// Destroys an object of the client.
    fn destroy(&mut self, id: u32) {
        self.objects.remove(&id);
        if id < 0xff00_0000 {
            self.event(1, 1, &Body::default().uint(id), None);
        }
    }

    fn create(&mut self, id: u32, kind: Kind) -> Result<(), String> {
        match self.objects.insert(id, kind) {
            None => Ok(()),
            Some(k) => Err(format!("a new {kind:?} under the ID of a {k:?}")),
        }
    }

    fn expects(&self, id: u32, kind: Kind) -> Result<(), String> {
        match self.objects.get(&id) {
            Some(k) if *k == kind => Ok(()),
            k => Err(format!("object {id} is {k:?}, not a {kind:?}")),
        }
    }

    /// Carries out one request.
    fn request(
        &mut self,
        globals: &[String],
        id: u32,
        op: u16,
        mut a: Args,
        fds: &mut VecDeque<OwnedFd>,
    ) -> Result<(), String> {
        if id == 1 {
            let new = a.uint()?;
            match op {
                0 => {
                    self.event(new, 0, &Body::default().uint(0), None);
                    self.event(1, 1, &Body::default().uint(new), None);
                }
                1 => {
                    self.create(new, Kind::Registry)?;
                    for (i, g) in globals.iter().enumerate() {
                        self.event(new, 0, &Body::default().uint(i as u32).string(g).uint(1), None);
                    }
                }
                _ => return Err(format!("request {op} of wl_display")),
            }
            return Ok(());
        }
        let kind = *self.objects.get(&id).ok_or_else(|| format!("request {op} of object {id}, which is gone"))?;
        match (kind, op) {
            (Kind::Registry, 0) => {
                let (name, iface, version, new) = (a.uint()?, a.string()?, a.uint()?, a.uint()?);
                let global = globals.get(name as usize).ok_or("a global that is not there")?;
                if *global != iface || version != 1 {
                    return Err(format!("{iface} version {version} bound to {global} version 1"));
                }
                let kind = match iface.as_str() {
                    "wl_seat" => Kind::Seat,
                    EXT | WLR => {
                        self.bound.push(iface);
                        Kind::Manager
                    }
                    KEYS => Kind::KeysManager,
                    _ => return Err(format!("the agent needs no {iface}")),
                };
                self.create(new, kind)
            }
            (Kind::Manager, 0) => {
                let new = a.uint()?;
                self.sources.insert(new, Vec::new());
                self.create(new, Kind::Source)
            }
            (Kind::Manager, 1) => {
                let (new, seat) = (a.uint()?, a.uint()?);
                self.expects(seat, Kind::Seat)?;
                self.create(new, Kind::Device)?;
                self.device = new;
                self.announce(false);
                self.announce(true);
                Ok(())
            }
            (Kind::Device, 0 | 2) => {
                let source = a.uint()?;
                if source == 0 {
                    self.select(Holds::Nothing, op == 2);
                    return Ok(());
                }
                self.expects(source, Kind::Source)?;
                if self.used.contains(&source) {
                    return Err("a source that is used twice".into());
                }
                self.used.push(source);
                self.select(Holds::Source(source), op == 2);
                Ok(())
            }
            (Kind::Source, 0) => {
                if self.used.contains(&id) {
                    return Err("a type for a source that is in use".into());
                }
                let typ = a.string()?;
                self.sources.get_mut(&id).unwrap().push(typ);
                Ok(())
            }
            (Kind::Source, 1) => {
                self.sources.remove(&id);
                self.used.retain(|u| *u != id);
                self.destroy(id);
                // A selection whose source goes is empty.
                for primary in [false, true] {
                    let h = if primary { &self.primary } else { &self.clipboard };
                    if matches!(h, Holds::Source(s) if *s == id) {
                        *(if primary { &mut self.primary } else { &mut self.clipboard }) = Holds::Nothing;
                        self.announce(primary);
                    }
                }
                Ok(())
            }
            (Kind::Offer, 0) => {
                let typ = a.string()?;
                let fd = fds.pop_front().ok_or("a receive without a descriptor")?;
                let h = self.offers.get(&id).cloned().unwrap_or_default();
                if !self.types(&h).contains(&typ) {
                    return Ok(()); // as a real compositor: the pipe just closes
                }
                match h {
                    Holds::Nothing => {}
                    Holds::Source(s) => {
                        self.event(s, 0, &Body::default().string(&typ), Some(fd));
                    }
                    Holds::Copy(c) => match c.into_iter().find(|(t, _)| *t == typ).and_then(|(_, d)| d) {
                        None => self.held.push(fd),
                        Some(data) => {
                            std::thread::spawn(move || {
                                // The agent may close it before the end.
                                let _ = std::fs::File::from(fd).write_all(&data);
                            });
                        }
                    },
                }
                Ok(())
            }
            (Kind::Offer, 1) => {
                self.offers.remove(&id);
                self.destroy(id);
                Ok(())
            }
            (Kind::KeysManager, 0) => {
                let (seat, new) = (a.uint()?, a.uint()?);
                self.expects(seat, Kind::Seat)?;
                self.create(new, Kind::Keyboard)
            }
            (Kind::Keyboard, 0) => {
                let (format, size) = (a.uint()?, a.uint()? as usize);
                let fd = fds.pop_front().ok_or("a keymap without a descriptor")?;
                if format != 1 {
                    return Err(format!("a keymap of the format {format}"));
                }
                let text = keymap_text(&std::fs::File::from(fd), size)?;
                self.keys = keymap(&text)?;
                self.keymaps.push(text);
                Ok(())
            }
            (Kind::Keyboard, 1) => {
                let (_, key, down) = (a.uint()?, a.uint()?, a.uint()?);
                let name = self.keys.get(&key).ok_or_else(|| format!("key {key}, which the keymap does not have"))?;
                if down == 1 {
                    let press = Press { name: name.clone(), shift: self.shift };
                    self.down.push(key);
                    self.pressed.push_back(press);
                } else {
                    self.down.retain(|k| *k != key);
                }
                Ok(())
            }
            (Kind::Keyboard, 2) => {
                self.shift = a.uint()? & 1 != 0;
                Ok(())
            }
            _ => Err(format!("request {op} of a {kind:?}")),
        }
    }
}

/// Reads the keymap of size bytes, which ends with a NUL, as a compositor
/// maps it: from the start of the file, wherever the agent's place in it is.
fn keymap_text(f: &std::fs::File, size: usize) -> Result<String, String> {
    use std::os::unix::fs::FileExt as _;
    let mut b = vec![0; size];
    f.read_exact_at(&mut b, 0).map_err(|e| format!("a keymap that is not {size} bytes: {e}"))?;
    if b.pop() != Some(0) {
        return Err("a keymap without its end".into());
    }
    String::from_utf8(b).map_err(|e| e.to_string())
}

/// The keys of a keymap by their evdev codes, 8 below the keymap's.
fn keymap(text: &str) -> Result<HashMap<u32, String>, String> {
    let mut codes = HashMap::new();
    let mut keys = HashMap::new();
    for l in text.lines().map(str::trim) {
        if let Some((name, code)) = l.strip_suffix(';').and_then(|l| l.split_once(" = ")) {
            let code: u32 = code.parse().map_err(|_| format!("a keymap's line {l:?}"))?;
            if name.starts_with('<') && codes.insert(name.to_string(), code).is_some() {
                return Err(format!("{name} twice"));
            }
            if code > 255 && name != "maximum" {
                return Err(format!("{name} is keycode {code}, more than X11 programs know"));
            }
        } else if let Some(l) = l.strip_prefix("key ") {
            let (name, sym) = l.split_once(" {[ ").ok_or_else(|| format!("a key {l:?}"))?;
            let sym = sym.strip_suffix(" ]};").ok_or_else(|| format!("a key {l:?}"))?;
            let code = codes.get(name).ok_or_else(|| format!("a key {name} without a code"))?;
            keys.insert(code - 8, sym.to_string());
        }
    }
    if keys.is_empty() { Err(format!("a keymap without keys: {text:?}")) } else { Ok(keys) }
}

/// Serves one client until it goes or breaks the protocol.
fn serve(shared: &(Mutex<State>, Condvar), stream: UnixStream, globals: &[String]) {
    {
        // A new connection has no objects; the clipboard stays, except for
        // what the client before it owned.
        let mut st = shared.0.lock().unwrap();
        st.forget_the_agents();
        st.objects.clear();
        st.sources.clear();
        st.used.clear();
        st.offers.clear();
        st.device = 0;
        let piece = if st.pieces { 3 } else { usize::MAX };
        st.to = Some(To::new(stream.try_clone().unwrap(), piece));
    }
    let mut r = Incoming::new(stream);
    while let Some(head) = r.take(8) {
        let id = u32::from_ne_bytes(head[..4].try_into().unwrap());
        let word = u32::from_ne_bytes(head[4..].try_into().unwrap());
        let Some(data) = r.take((word >> 16) as usize - 8) else { break };
        if shared.0.lock().unwrap().slow {
            std::thread::sleep(Duration::from_millis(20));
        }
        let st = shared.0.lock().unwrap();
        let mut st = shared.1.wait_while(st, |st| st.deaf).unwrap();
        let done = st.request(globals, id, word as u16, Args { data, at: 0 }, &mut r.fds);
        shared.1.notify_all();
        if let Err(why) = done {
            st.event(1, 0, &Body::default().uint(id).uint(0).string(&why), None);
            st.broken = Some(why);
            break;
        }
    }
    let mut st = shared.0.lock().unwrap();
    st.to = None;
    st.device = 0;
    st.forget_the_agents();
    shared.1.notify_all();
}

/// The field with the focus: it writes down what is typed, and with
/// Shift+Insert what the clipboard holds.
fn field(shared: &(Mutex<State>, Condvar)) {
    let mut st = shared.0.lock().unwrap();
    loop {
        let Some(p) = st.pressed.pop_front() else {
            st = shared.1.wait(st).unwrap();
            continue;
        };
        let text = match p.name.as_str() {
            "Insert" if p.shift => {
                let late = st.late;
                drop(st);
                std::thread::sleep(late);
                st = shared.0.lock().unwrap();
                let types = st.types(&st.clipboard);
                let from = st.give(&st.clipboard, "text/plain;charset=utf-8");
                drop(st);
                let text = from.map(From::read).unwrap_or_default();
                st = shared.0.lock().unwrap();
                st.pastes.push(types);
                String::from_utf8(text).unwrap()
            }
            "Return" => "\n".into(),
            "Tab" => "\t".into(),
            name => name
                .strip_prefix('U')
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .and_then(char::from_u32)
                .map_or_else(|| format!("<{name}>"), String::from),
        };
        st.field.push_str(&text);
        shared.1.notify_all();
    }
}
