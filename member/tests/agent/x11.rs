// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Other programs on the agent's X server: one that owns the clipboard,
//! one that asks for it as the ICCCM (section 2) has a requestor do, and a
//! window with the focus that takes keys and pastes as a text field does.

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use x11rb::connection::Connection as _;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use crate::service::LIMIT;
use crate::session::{Server, Session, until};

/// The hint of KDE's password managers that a copy is a secret.
pub const SECRET: &str = "x-kde-passwordManagerHint";

/// Starts an X server for the session, whose DISPLAY it becomes.
pub fn start(s: &mut Session) -> Server {
    // -noreset: the server would begin anew when its last client goes.
    let mut c = Command::new("Xvfb");
    c.args(["-displayfd", "1", "-screen", "0", "640x480x24", "-noreset", "-nolisten", "tcp"]).stderr(Stdio::null());
    let (server, number) = Server::start(&mut c);
    s.set("DISPLAY", &format!(":{number}"));
    server
}

/// Starts an X server as the display number, for a session that has it in
/// its DISPLAY already.
pub fn start_on(number: u32) -> Server {
    let mut c = Command::new("Xvfb");
    c.args([&format!(":{number}"), "-displayfd", "1", "-screen", "0", "640x480x24", "-noreset", "-nolisten", "tcp"])
        .stderr(Stdio::null());
    Server::start(&mut c).0
}

/// A program connected to the X server, with one window.
pub struct Client {
    pub x: RustConnection,
    pub win: Window,
    pub root: Window,
}

impl Client {
    pub fn new(s: &Session) -> Client {
        Self::with_class(s, None)
    }

    /// As new, with a WM_CLASS: the instance's name and the class.
    pub fn with_class(s: &Session, class: Option<(&str, &str)>) -> Client {
        let display = s.display();
        let (x, screen) = x11rb::connect(Some(&display)).unwrap();
        let screen = x.setup().roots[screen].clone();
        let win = x.generate_id().unwrap();
        let mask = EventMask::PROPERTY_CHANGE | EventMask::KEY_PRESS | EventMask::STRUCTURE_NOTIFY;
        x.create_window(
            screen.root_depth,
            win,
            screen.root,
            0,
            0,
            100,
            100,
            0,
            WindowClass::INPUT_OUTPUT,
            screen.root_visual,
            &CreateWindowAux::new().event_mask(mask),
        )
        .unwrap()
        .check()
        .unwrap();
        if let Some((name, class)) = class {
            let text = format!("{name}\0{class}\0");
            x.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, text.as_bytes()).unwrap();
        }
        Client { x, win, root: screen.root }
    }

    pub fn atom(&self, name: &str) -> Atom {
        self.x.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom
    }

    pub fn name(&self, atom: Atom) -> String {
        String::from_utf8(self.x.get_atom_name(atom).unwrap().reply().unwrap().name).unwrap()
    }

    /// Who owns the selection, 0 for nobody.
    pub fn owner(&self, selection: &str) -> Window {
        self.x.get_selection_owner(self.atom(selection)).unwrap().reply().unwrap().owner
    }

    /// Asks the owner of selection for target, into the property prop, or as
    /// an obsolete client, which names none. It returns where the value went,
    /// its type and its bytes; None when the owner refused.
    pub fn convert(&self, selection: &str, target: &str, prop: Option<&str>) -> Option<(String, String, Vec<u8>)> {
        let into = prop.map_or(0, |p| self.atom(p));
        let (sel, want) = (self.atom(selection), self.atom(target));
        self.x.convert_selection(self.win, sel, want, into, x11rb::CURRENT_TIME).unwrap();
        self.x.flush().unwrap();
        let n = self.wait(&format!("an answer about {target}"), |e| match e {
            Event::SelectionNotify(n) if n.selection == sel && n.target == want => Some(n),
            _ => None,
        });
        if n.property == 0 {
            return None;
        }
        let (mut typ, mut data) = self.take(n.property);
        if typ == self.atom("INCR") {
            data.clear();
            loop {
                self.wait("the next piece of a large copy", |e| match e {
                    Event::PropertyNotify(p) if p.atom == n.property && p.state == Property::NEW_VALUE => Some(()),
                    _ => None,
                });
                let (t, piece) = self.take(n.property);
                typ = t;
                if piece.is_empty() {
                    break;
                }
                data.extend(piece);
            }
        }
        Some((self.name(n.property), self.name(typ), data))
    }

    /// What the selection holds as target, None when it does not have it.
    pub fn get(&self, selection: &str, target: &str) -> Option<Vec<u8>> {
        self.convert(selection, target, Some("A_PROPERTY")).map(|(_, _, data)| data)
    }

    /// The types that the selection's owner offers; none without an owner.
    pub fn targets(&self, selection: &str) -> Vec<String> {
        let Some((_, typ, data)) = self.convert(selection, "TARGETS", Some("A_PROPERTY")) else { return Vec::new() };
        assert_eq!(typ, "ATOM");
        data.as_chunks().0.iter().map(|c| self.name(u32::from_ne_bytes(*c))).collect()
    }

    /// Reads a property and deletes it, which asks for the next piece.
    fn take(&self, prop: Atom) -> (Atom, Vec<u8>) {
        let p = self.x.get_property(true, self.win, prop, AtomEnum::ANY, 0, 1 << 24).unwrap().reply().unwrap();
        (p.type_, p.value)
    }

    fn wait<T>(&self, what: &str, mut is: impl FnMut(Event) -> Option<T>) -> T {
        let end = Instant::now() + LIMIT;
        loop {
            while let Some(e) = self.x.poll_for_event().unwrap() {
                if let Some(v) = is(e) {
                    return v;
                }
            }
            assert!(Instant::now() < end, "no {what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Starts or ends the X server's screen saver.
    pub fn screen_saver(&self, on: bool) {
        let mode = if on { ScreenSaver::ACTIVE } else { ScreenSaver::RESET };
        self.x.force_screen_saver(mode).unwrap().check().unwrap();
    }

    /// Waits until CLIPBOARD holds text, as the agent writes it.
    pub fn holds(&self, text: &str) {
        until(&format!("the clipboard holds {:?}", text.chars().take(40).collect::<String>()), || {
            (self.owner("CLIPBOARD") != 0 && self.get("CLIPBOARD", "UTF8_STRING").as_deref() == Some(text.as_bytes()))
                .then_some(())
        });
    }

    /// Waits until nobody owns the clipboard.
    pub fn holds_nothing(&self) {
        until("nobody owns the clipboard", || (self.owner("CLIPBOARD") == 0).then_some(()));
    }
}

/// How a program owns the clipboard.
#[derive(Default, Clone)]
pub struct Offer {
    /// What it offers, each type with its bytes, in its order.
    pub types: Vec<(String, Vec<u8>)>,
    /// The types it lists but does not give, by refusing them.
    pub refuses: Vec<String>,
    /// The types it lists but never answers about.
    pub ignores: Vec<String>,
    /// It gives a type that it does not list.
    pub unlisted: Vec<(String, Vec<u8>)>,
    /// The bytes of each piece of an INCR transfer, at most 128 KiB; 0 gives
    /// everything in one.
    pub pieces: usize,
}

impl Offer {
    pub fn of(types: &[(&str, &[u8])]) -> Offer {
        Offer { types: types.iter().map(|(t, d)| ((*t).into(), d.to_vec())).collect(), ..Offer::default() }
    }

    pub fn text(text: &str) -> Offer {
        Offer::of(&[("UTF8_STRING", text.as_bytes())])
    }

    /// Owns the session's clipboard until another program does. What it was
    /// asked for comes out of the returned end, and "lost" when it lost it.
    pub fn own(self, s: &Session) -> Receiver<String> {
        let (to, from) = channel();
        let c = Client::new(s);
        let sel = c.atom("CLIPBOARD");
        c.x.set_selection_owner(c.win, sel, x11rb::CURRENT_TIME).unwrap().check().unwrap();
        std::thread::spawn(move || self.serve(&c, &to));
        from
    }

    fn serve(self, c: &Client, asked: &Sender<String>) {
        // What is left of each INCR transfer.
        let mut sends: HashMap<(Window, Atom), (Atom, Vec<u8>)> = HashMap::new();
        while let Ok(e) = c.x.wait_for_event() {
            match e {
                Event::SelectionRequest(r) => {
                    let name = c.name(r.target);
                    let _ = asked.send(name.clone());
                    if self.ignores.contains(&name) {
                        continue;
                    }
                    let data = self.types.iter().chain(&self.unlisted).find(|(t, _)| *t == name).map(|(_, d)| d);
                    let mut property = r.property;
                    if name == "TARGETS" {
                        let listed = self.types.iter().map(|(t, _)| t).chain(&self.refuses).chain(&self.ignores);
                        let mut atoms: Vec<Atom> = listed.map(|t| c.atom(t)).collect();
                        atoms.insert(0, c.atom("TARGETS"));
                        c.x.change_property32(PropMode::REPLACE, r.requestor, property, AtomEnum::ATOM, &atoms)
                            .unwrap();
                    } else if let Some(d) = data.filter(|d| self.pieces > 0 && d.len() > self.pieces) {
                        let mask = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
                        c.x.change_window_attributes(r.requestor, &mask).unwrap();
                        sends.insert((r.requestor, property), (r.target, d.clone()));
                        let size = [d.len() as u32];
                        c.x.change_property32(PropMode::REPLACE, r.requestor, property, c.atom("INCR"), &size).unwrap();
                    } else if let Some(d) = data {
                        put(c, r.requestor, property, r.target, d);
                    } else {
                        property = 0;
                    }
                    let n = SelectionNotifyEvent {
                        response_type: SELECTION_NOTIFY_EVENT,
                        sequence: 0,
                        time: r.time,
                        requestor: r.requestor,
                        selection: r.selection,
                        target: r.target,
                        property,
                    };
                    c.x.send_event(false, r.requestor, EventMask::NO_EVENT, n).unwrap();
                }
                Event::PropertyNotify(p) if p.state == Property::DELETE => {
                    let at = (p.window, p.atom);
                    let Some((typ, left)) = sends.get_mut(&at) else { continue };
                    let n = left.len().min(self.pieces);
                    let piece: Vec<u8> = left.drain(..n).collect();
                    let typ = *typ;
                    put(c, p.window, p.atom, typ, &piece);
                    if piece.is_empty() {
                        sends.remove(&at);
                    }
                }
                Event::SelectionClear(_) => {
                    let _ = asked.send("lost".into());
                }
                _ => {}
            }
            c.x.flush().unwrap();
        }
    }
}

/// Sets a property of bytes, in several requests when they are large.
fn put(c: &Client, win: Window, prop: Atom, typ: Atom, data: &[u8]) {
    let mut mode = PropMode::REPLACE;
    let mut pieces = data.chunks(1 << 17).peekable();
    if pieces.peek().is_none() {
        c.x.change_property8(mode, win, prop, typ, &[]).unwrap();
    }
    for piece in pieces {
        c.x.change_property8(mode, win, prop, typ, piece).unwrap();
        mode = PropMode::APPEND;
    }
}

/// A window with the focus: it writes down the text that is typed into it
/// and pasted with Shift+Insert, as a terminal and a text field take both.
pub struct Field {
    got: Arc<Mutex<String>>,
    /// The types that the clipboard offered at each paste.
    pub pastes: Arc<Mutex<Vec<Vec<String>>>>,
}

impl Field {
    pub fn new(s: &Session) -> Field {
        Self::of(s, ("field", "Field"), "CLIPBOARD")
    }

    /// A window of a busy program: it asks at once what the clipboard
    /// offers, and for the text itself only after a while.
    pub fn slow(s: &Session, after: Duration) -> Field {
        Self::open(s, ("field", "Field"), "CLIPBOARD", after)
    }

    /// The window of the program class, which pastes from selection.
    pub fn of(s: &Session, class: (&str, &str), selection: &str) -> Field {
        Self::open(s, class, selection, Duration::ZERO)
    }

    fn open(s: &Session, class: (&str, &str), selection: &str, after: Duration) -> Field {
        let c = Client::with_class(s, Some(class));
        c.x.map_window(c.win).unwrap();
        c.x.flush().unwrap();
        c.wait("the window on the screen", |e| matches!(e, Event::MapNotify(_)).then_some(()));
        c.x.set_input_focus(InputFocus::POINTER_ROOT, c.win, x11rb::CURRENT_TIME).unwrap().check().unwrap();
        // As a window manager says which window is active.
        let active = c.atom("_NET_ACTIVE_WINDOW");
        c.x.change_property32(PropMode::REPLACE, c.root, active, AtomEnum::WINDOW, &[c.win]).unwrap().check().unwrap();
        let f = Field { got: Arc::default(), pastes: Arc::default() };
        let (got, pastes, selection) = (f.got.clone(), f.pastes.clone(), selection.to_string());
        std::thread::spawn(move || {
            while let Ok(e) = c.x.wait_for_event() {
                let Event::KeyPress(k) = e else { continue };
                let text = match keysym(&c, k.detail) {
                    0xff63 if k.state.contains(KeyButMask::SHIFT) => {
                        let targets = c.targets(&selection);
                        std::thread::sleep(after);
                        let text = c.get(&selection, "UTF8_STRING").unwrap_or_default();
                        pastes.lock().unwrap().push(targets);
                        String::from_utf8(text).unwrap()
                    }
                    0xff0d => "\n".into(),
                    0xff09 => "\t".into(),
                    0xffe1 => continue, // Shift itself
                    s @ 0x20..=0xff => char::from_u32(s).unwrap().into(),
                    s if s > 0x100_0000 => char::from_u32(s - 0x100_0000).unwrap().into(),
                    s => format!("<{s:#x}>"),
                };
                got.lock().unwrap().push_str(&text);
            }
        });
        f
    }

    pub fn text(&self) -> String {
        self.got.lock().unwrap().clone()
    }

    /// Waits until the field holds want, and no other text.
    pub fn holds(&self, want: &str) {
        let end = Instant::now() + LIMIT;
        while self.text() != want {
            assert!(Instant::now() < end, "the field holds {:?}, not {want:?}", self.text());
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// The keysym in the first column of a key now.
fn keysym(c: &Client, code: u8) -> u32 {
    c.x.get_keyboard_mapping(code, 1).unwrap().reply().unwrap().keysyms[0]
}

/// The keycodes of the session's X server and their keysyms.
pub fn keyboard(s: &Session) -> Vec<u32> {
    let c = Client::new(s);
    let setup = c.x.setup();
    let (min, max) = (setup.min_keycode, setup.max_keycode);
    c.x.get_keyboard_mapping(min, max - min + 1).unwrap().reply().unwrap().keysyms
}

/// A keyboard that reaches the X server another way than the agent's own
/// keys, as a compositor's does XWayland.
pub struct Keys(Client);

impl Keys {
    pub fn new(s: &Session) -> Keys {
        Keys(Client::new(s))
    }

    /// Presses the key with the evdev code, or lets it go.
    pub fn key(&self, code: u32, down: bool) {
        use x11rb::protocol::xtest::ConnectionExt as _;
        let typ = if down { KEY_PRESS_EVENT } else { KEY_RELEASE_EVENT };
        let code = u8::try_from(code + 8).unwrap(); // X11's are 8 above evdev's
        self.0.x.xtest_fake_input(typ, code, 0, self.0.root, 0, 0, 0).unwrap().check().unwrap();
    }
}

/// Plays a compositor that carries X11's selections over to Wayland: each
/// time one gets an owner it asks the owner for its types, as mutter does
/// (src/x11/meta-x11-selection.c). It keeps a copy of the text too, for when
/// the owner goes (src/core/meta-clipboard-manager.c), which it reads after a
/// while: on a busy computer that is after the paste keys.
pub fn bridge(s: &Session, reads: Duration) {
    use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};
    // One connection hears of the owners, the other asks them.
    let (hears, asks) = (Client::new(s), Client::new(s));
    hears.x.xfixes_query_version(5, 0).unwrap().reply().unwrap();
    for selection in ["CLIPBOARD", "PRIMARY"] {
        let of = hears.atom(selection);
        hears.x.xfixes_select_selection_input(hears.root, of, SelectionEventMask::SET_SELECTION_OWNER).unwrap();
    }
    hears.x.sync().unwrap();
    let copies = Client::new(s);
    let (tells, owned) = channel();
    std::thread::spawn(move || {
        for () in owned {
            std::thread::sleep(reads);
            copies.get("CLIPBOARD", "text/plain;charset=utf-8");
        }
    });
    std::thread::spawn(move || {
        // Until the X server ends.
        while let Ok(e) = hears.x.wait_for_event() {
            if let Event::XfixesSelectionNotify(n) = e
                && n.owner != 0
            {
                let selection = hears.name(n.selection);
                if asks.targets(&selection).contains(&"text/plain;charset=utf-8".into()) && selection == "CLIPBOARD" {
                    tells.send(()).unwrap();
                }
            }
        }
    });
}
