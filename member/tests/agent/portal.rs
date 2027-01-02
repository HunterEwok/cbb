// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The desktop's portals, as xdg-desktop-portal has them on the session
//! bus: RemoteDesktop, which hands out the compositor's ei server, and
//! FileTransfer, through which Flatpak apps paste files.

use std::io::{Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::bus::{Answer, Bus, Call, Value};
use crate::service::LIMIT;
use crate::session::Session;

const REMOTE: &str = "org.freedesktop.portal.RemoteDesktop";
const TRANSFER: &str = "org.freedesktop.portal.FileTransfer";

/// How the portal behaves.
#[derive(Clone, Default)]
pub struct Ways {
    /// The version of RemoteDesktop; 2 is the first with ei.
    pub version: u32,
    /// The portal says its version only when the test lets it, as one that
    /// the desktop is still starting.
    pub late: bool,
    /// How many times it fails before it says its version.
    pub failures: usize,
    /// The user answers in the dialog only when the test says.
    pub dialog: bool,
    /// What Start ends with: 0 the user's yes, 1 their no, else a failure.
    pub code: u32,
    /// CreateSession answers without a session.
    pub no_session: bool,
    /// ConnectToEIS fails.
    pub no_ei: bool,
    /// The ei server gives no keyboard.
    pub no_keyboard: bool,
}

/// RemoteDesktop, with an ei server for each session.
pub struct Portal {
    shared: Arc<Mutex<Shared>>,
    answer: Sender<()>,
    ready: Sender<()>,
}

#[derive(Default)]
struct Shared {
    /// The dialogs that were shown.
    starts: usize,
    /// The restore token that each session brought.
    restored: Vec<Option<String>>,
    /// The connections to the ei servers.
    servers: Vec<Server>,
    /// The sessions that the agent closed.
    closed: Vec<String>,
}

/// An ei server's side of a connection.
struct Server {
    to: UnixStream,
    /// What the server hears from the agent: each answer to the test's ping,
    /// and the end once the agent hung up.
    heard: Receiver<()>,
}

impl Portal {
    /// Starts the portal on the session's bus; press gets the keys: an
    /// evdev code, and whether it goes down.
    pub fn start(s: &Session, ways: Ways, press: impl Fn(u32, bool) + Send + Sync + 'static) -> Portal {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (answer, answers) = channel();
        let answers = Arc::new(Mutex::new(answers));
        let (ready, readies) = channel();
        let mut p = Serves { ways, press: Arc::new(press), shared: shared.clone(), answers, readies, sessions: 0 };
        Bus::serve(s, "org.freedesktop.portal.Desktop", move |bus, call| p.call(bus, call));
        Portal { shared, answer, ready }
    }

    /// A late portal is there now, and answers what it was asked.
    pub fn ready(&self) {
        self.ready.send(()).unwrap();
    }

    /// The user answers in the dialog.
    pub fn answer(&self) {
        self.answer.send(()).unwrap();
    }

    pub fn starts(&self) -> usize {
        self.shared.lock().unwrap().starts
    }

    /// The restore token that each session brought.
    pub fn restored(&self) -> Vec<Option<String>> {
        self.shared.lock().unwrap().restored.clone()
    }

    /// The compositor ends the latest session, and the agent knows.
    pub fn end_session(&self) {
        let shared = self.shared.lock().unwrap();
        let s = shared.servers.last().unwrap();
        s.to.shutdown(std::net::Shutdown::Write).unwrap();
        // The agent hangs up once it has seen the end.
        assert_eq!(s.heard.recv_timeout(LIMIT), Err(RecvTimeoutError::Disconnected));
    }

    /// The compositor pauses the keyboard of the latest session, as it does
    /// while it takes no keys from programs, and the agent knows.
    pub fn pause(&self) {
        let shared = self.shared.lock().unwrap();
        let s = shared.servers.last().unwrap();
        message(&s.to, DEVICE, 8, &[&8u32.to_ne_bytes()]);
        message(&s.to, CONNECTION, 3, &[&ASKED.to_ne_bytes(), &1u32.to_ne_bytes()]);
        s.heard.recv_timeout(LIMIT).expect("the answer to a ping");
    }

    /// The sessions that the agent closed.
    pub fn closed(&self) -> Vec<String> {
        self.shared.lock().unwrap().closed.clone()
    }
}

type Press = Arc<dyn Fn(u32, bool) + Send + Sync>;

struct Serves {
    ways: Ways,
    press: Press,
    shared: Arc<Mutex<Shared>>,
    answers: Arc<Mutex<Receiver<()>>>,
    readies: Receiver<()>,
    /// How many sessions there were.
    sessions: usize,
}

impl Serves {
    fn call(&mut self, bus: &Bus, c: Call) -> Answer {
        if c.interface == "org.freedesktop.portal.Session" {
            assert_eq!(c.member, "Close");
            self.shared.lock().unwrap().closed.push(c.path);
            return Ok((Vec::new(), Vec::new()));
        }
        assert_eq!(c.path, "/org/freedesktop/portal/desktop");
        if let Some(a) = version(&c, REMOTE, self.ways.version) {
            if std::mem::take(&mut self.ways.late) && self.readies.recv().is_err() {
                return Err("the test is over".into());
            }
            if self.ways.failures > 0 {
                self.ways.failures -= 1;
                return Err("not ready".into());
            }
            return a;
        }
        assert_eq!(c.interface, REMOTE, "a call of {}", c.member);
        let mut shared = self.shared.lock().unwrap();
        if c.member == "CreateSession" {
            self.sessions += 1;
        }
        let session = Value::str(&format!("/org/freedesktop/portal/desktop/session/{}", self.sessions));
        let (options, code, results) = match c.member.as_str() {
            "CreateSession" => {
                assert!(c.args[0].get("session_handle_token").is_some(), "the specification asks for this token");
                let results = if self.ways.no_session { Vec::new() } else { vec![("session_handle", session)] };
                (&c.args[0], 0, results)
            }
            "SelectDevices" => {
                assert_eq!(c.args[0].text(), session.text());
                assert_eq!(c.args[1].get("types"), Some(&Value::Uint(1)), "a keyboard alone");
                assert_eq!(c.args[1].get("persist_mode"), Some(&Value::Uint(2)), "until the user takes it back");
                shared.restored.push(c.args[1].get("restore_token").map(|t| t.text().into()));
                (&c.args[1], 0, Vec::new())
            }
            "Start" => {
                assert_eq!(c.args[0].text(), session.text());
                shared.starts += 1;
                let token = format!("restore-{}", shared.starts);
                let results = vec![("devices", Value::Uint(1)), ("restore_token", Value::str(&token))];
                (&c.args[2], self.ways.code, if self.ways.code == 0 { results } else { Vec::new() })
            }
            "ConnectToEIS" => {
                assert_eq!(c.args[0].text(), session.text());
                if self.ways.no_ei {
                    return Err("no ei here".into());
                }
                let (ours, theirs) = UnixStream::pair().unwrap();
                let (hears, heard) = channel();
                shared.servers.push(Server { to: ours.try_clone().unwrap(), heard });
                let (press, keyboard) = (self.press.clone(), !self.ways.no_keyboard);
                std::thread::spawn(move || ei(ours, keyboard, &press, &hears));
                return Ok((vec![Value::Fd(0)], vec![theirs.into()]));
            }
            m => panic!("a call of {m}"),
        };
        let token = options.get("handle_token").expect("a token for the request").text();
        let sender = c.sender.trim_start_matches(':').replace('.', "_");
        let request = format!("/org/freedesktop/portal/desktop/request/{sender}/{token}");
        let (bus, to, at, results) = (bus.clone(), c.sender.clone(), request.clone(), Value::dict(&results));
        let waits = (self.ways.dialog && c.member == "Start").then(|| self.answers.clone());
        std::thread::spawn(move || {
            if let Some(w) = waits
                && w.lock().unwrap().recv().is_err()
            {
                return; // the test is over
            }
            let args = [Value::Uint(code), results];
            bus.signal(&to, &at, "org.freedesktop.portal.Request", "Response", &args);
        });
        Ok((vec![Value::Path(request)], Vec::new()))
    }
}

/// Answers a call for the property version of interface.
fn version(c: &Call, interface: &str, version: u32) -> Option<Answer> {
    if c.interface != "org.freedesktop.DBus.Properties" {
        return None;
    }
    assert_eq!(c.args[0].text(), interface);
    Some(Ok(match c.member.as_str() {
        "Get" => {
            assert_eq!(c.args[1].text(), "version");
            (vec![Value::Variant(Box::new(Value::Uint(version)))], Vec::new())
        }
        "GetAll" => (vec![Value::dict(&[("version", Value::Uint(version))])], Vec::new()),
        m => panic!("a call of {m}"),
    }))
}

/// The objects of an ei server.
const CONNECTION: u64 = 0xff00_0000_0000_0001;
const SEAT: u64 = CONNECTION + 1;
const DEVICE: u64 = CONNECTION + 2;
const KEYBOARD: u64 = CONNECTION + 3;
const PING: u64 = CONNECTION + 4;
/// The test's own ping.
const ASKED: u64 = CONNECTION + 5;

/// Writes an event of ei into a connection.
fn message(mut to: &UnixStream, id: u64, op: u32, args: &[&[u8]]) {
    let args = args.concat();
    let mut m = id.to_ne_bytes().to_vec();
    m.extend((16 + args.len() as u32).to_ne_bytes());
    m.extend(op.to_ne_bytes());
    m.extend(args);
    let _ = to.write_all(&m); // the agent may be gone
}

/// An ei server (libei, proto/protocol.xml) that gives one client a seat
/// with a keyboard, and hands its keys to press when their frame ends.
fn ei(mut c: UnixStream, keyboard: bool, press: &Press, hears: &Sender<()>) {
    let to = c.try_clone().unwrap();
    let send = |id: u64, op: u32, args: &[&[u8]]| message(&to, id, op, args);
    let text = |s: &str| {
        let mut b = (s.len() as u32 + 1).to_ne_bytes().to_vec();
        b.extend(s.as_bytes());
        b.resize((b.len() + 1).next_multiple_of(4), 0);
        b
    };
    let (one, two) = (1u32.to_ne_bytes(), 2u32.to_ne_bytes());
    let mask = (1u64 << 5).to_ne_bytes();
    let (mut versions, mut frame, mut emulating) = (Vec::new(), Vec::new(), false);
    send(0, 0, &[&one]); // handshake_version
    loop {
        let mut head = [0; 16];
        if c.read_exact(&mut head).is_err() {
            return;
        }
        let id = u64::from_ne_bytes(head[..8].try_into().unwrap());
        let word = |b: &[u8], at: usize| u32::from_ne_bytes(b[at..at + 4].try_into().unwrap());
        let mut body = vec![0; word(&head, 8) as usize - 16];
        if c.read_exact(&mut body).is_err() {
            return;
        }
        match (id, word(&head, 12)) {
            (0, 0) => assert_eq!(body, one, "the version of the handshake"),
            (0, 2) => assert_eq!(body, two, "a client that sends events"),
            (0, 3) => assert_eq!(body, text("CBB"), "the name that the desktop shows"),
            (0, 4) => {
                let n = word(&body, 0) as usize;
                versions.push(String::from_utf8(body[4..4 + n - 1].into()).unwrap());
            }
            (0, 1) => {
                for i in ["ei_connection", "ei_seat", "ei_device", "ei_keyboard"] {
                    assert!(versions.iter().any(|v| v == i), "the client does not speak {i}: {versions:?}");
                }
                send(0, 2, &[&one, &CONNECTION.to_ne_bytes(), &one]); // connection
                send(CONNECTION, 3, &[&PING.to_ne_bytes(), &one]); // a ping, which must be answered
            }
            (PING, 0) => {
                send(CONNECTION, 1, &[&SEAT.to_ne_bytes(), &one]);
                send(SEAT, 1, &[&text("seat0")]);
                send(SEAT, 2, &[&1u64.to_ne_bytes(), &text("ei_pointer")]);
                if keyboard {
                    send(SEAT, 2, &[&mask, &text("ei_keyboard")]);
                }
                send(SEAT, 3, &[]); // done
            }
            (SEAT, 1) => {
                assert_eq!(body, mask, "the client binds the keyboard alone");
                send(SEAT, 4, &[&DEVICE.to_ne_bytes(), &one]);
                send(DEVICE, 1, &[&text("a keyboard")]);
                send(DEVICE, 5, &[&KEYBOARD.to_ne_bytes(), &text("ei_keyboard"), &one]);
                send(DEVICE, 6, &[]); // done
                send(DEVICE, 7, &[&7u32.to_ne_bytes()]); // resumed
            }
            (DEVICE, 1) => {
                assert!(!emulating && word(&body, 0) == 7, "start_emulating with the serial of resumed");
                emulating = true;
            }
            (KEYBOARD, 1) => {
                assert!(emulating, "a key before start_emulating");
                frame.push((word(&body, 0), word(&body, 4) == 1));
            }
            (DEVICE, 3) => {
                // The frame's time is the monotonic clock's in microseconds.
                let (time, now) = (u64::from_ne_bytes(body[4..12].try_into().unwrap()), monotonic());
                let ago = now.checked_sub(Duration::from_micros(time));
                assert!(ago.is_some_and(|d| d < LIMIT), "a frame of {time} at {now:?}");
                frame.drain(..).for_each(|(code, down)| press(code, down));
            }
            (DEVICE, 2) => emulating = false,
            (ASKED, 0) => hears.send(()).unwrap(),
            (id, op) => panic!("request {op} of object {id:#x}"),
        }
    }
}

/// The system's monotonic clock, which every program reads alike.
fn monotonic() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: t is valid for the system to write.
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut t) }, 0);
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// A transfer: its key, and the paths of its files.
pub type Transfer = (String, Vec<String>);

/// The files that are offered to Flatpak apps.
#[derive(Clone, Default)]
pub struct Transfers(Arc<Mutex<Vec<Transfer>>>);

impl Transfers {
    /// Starts the FileTransfer portal, which takes no files the first times.
    pub fn start(s: &Session, mut failures: usize) -> Transfers {
        let all = Transfers::default();
        let (live, mut started) = (all.0.clone(), 0);
        Bus::serve(s, "org.freedesktop.portal.Documents", move |_, c| {
            assert_eq!(c.path, "/org/freedesktop/portal/documents");
            if let Some(a) = version(&c, TRANSFER, 1) {
                return a;
            }
            assert_eq!(c.interface, TRANSFER, "a call of {}", c.member);
            let mut live = live.lock().unwrap();
            match c.member.as_str() {
                "StartTransfer" => {
                    assert_ne!(c.args[0].get("writable"), Some(&Value::Bool(true)));
                    assert_eq!(c.args[0].get("autostop"), Some(&Value::Bool(false)), "the files are pasted many times");
                    started += 1;
                    let key = format!("transfer-{started}");
                    live.push((key.clone(), Vec::new()));
                    return Ok((vec![Value::Str(key)], Vec::new()));
                }
                "AddFiles" if failures > 0 => {
                    failures -= 1;
                    return Err("no files here".into());
                }
                "AddFiles" => {
                    let t = live.iter_mut().find(|(k, _)| k == c.args[0].text()).expect("a transfer that goes on");
                    let Value::Array(_, fds) = &c.args[1] else { panic!("{:?}", c.args) };
                    assert_eq!(fds.len(), c.fds.len());
                    t.1.extend(c.fds.iter().map(path));
                }
                "StopTransfer" => {
                    let n = live.len();
                    live.retain(|(k, _)| k != c.args[0].text());
                    assert!(live.len() < n, "a transfer is stopped twice");
                }
                m => panic!("a call of {m}"),
            }
            Ok((Vec::new(), Vec::new()))
        });
        all
    }

    /// The transfers that go on.
    pub fn live(&self) -> Vec<Transfer> {
        self.0.lock().unwrap().clone()
    }
}

/// The path of the file that a descriptor is open on.
fn path(fd: &std::os::fd::OwnedFd) -> String {
    use std::os::fd::AsRawFd as _;
    std::fs::read_link(format!("/proc/self/fd/{}", fd.as_raw_fd())).unwrap().display().to_string()
}
