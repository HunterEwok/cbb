// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A client of the ei protocol (libei's wire protocol,
//! https://gitlab.freedesktop.org/libinput/libei, proto/protocol.xml) that
//! only sends keys: the RemoteDesktop portal of GNOME and KDE hands out a
//! connection to its EIS server, and remote paste presses Shift+Insert and
//! Enter through it (docs/design.md, "Remote paste").
//!
//! The wire format is Wayland's with 64-bit object IDs: a header of the
//! object ID, the message length and the opcode, then arguments padded to 4
//! bytes, in the machine's byte order.

use std::collections::{HashMap, VecDeque};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::error::{Context, Error, Result};
use crate::fds;
use crate::uinput::Key;

/// The interfaces that this client speaks, each in version 1.
const INTERFACES: [&str; 6] = ["ei_connection", "ei_callback", "ei_pingpong", "ei_seat", "ei_device", "ei_keyboard"];

// Opcodes from protocol.xml.
const SHAKE_VERSION: u32 = 0;
const SHAKE_FINISH: u32 = 1;
const SHAKE_CONTEXT: u32 = 2;
const SHAKE_NAME: u32 = 3;
const SHAKE_INTERFACE: u32 = 4;
const SHAKE_VERSION_CAME: u32 = 0;
const SHAKE_CONNECTION: u32 = 2;

const CONNECTION_DISCONNECTED: u32 = 0;
const CONNECTION_SEAT: u32 = 1;
const CONNECTION_PING: u32 = 3;
const PING_DONE: u32 = 0;

const SEAT_BIND: u32 = 1;
const SEAT_CAPABILITY: u32 = 2;
const SEAT_DONE: u32 = 3;
const SEAT_DEVICE: u32 = 4;

const DEVICE_START: u32 = 1;
const DEVICE_STOP: u32 = 2;
const DEVICE_FRAME: u32 = 3;
const DEVICE_INTERFACE: u32 = 5;
const DEVICE_RESUMED: u32 = 7;
const DEVICE_PAUSED: u32 = 8;

const KEYBOARD_KEY: u32 = 1;

/// This client sends input, and takes none.
const SENDER: u32 = 2;

const PAUSED: &str = "ei: the keyboard is paused";

/// The longest message that this client takes: more than any it knows.
const MAX_MESSAGE: usize = 64 << 10;

/// What an object of the server is, as this client knows it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Handshake,
    Connection,
    Seat,
    Device,
}

#[derive(Default)]
struct State {
    /// Why the connection ended, once it did.
    ended: Option<String>,
    serial: u32,
    sequence: u32,
    /// The device with a keyboard that may send now, and its ei_keyboard.
    keyboard: Option<(u64, u64)>,
}

/// A keyboard device of an EIS server.
pub struct Keyboard {
    sock: UnixStream,
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    told: Condvar,
    /// Held while the messages of one press go out.
    out: Mutex<()>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// A message's arguments.
#[derive(Default)]
struct Out(Vec<u8>);

impl Out {
    fn u32(mut self, v: u32) -> Out {
        self.0.extend_from_slice(&v.to_ne_bytes());
        self
    }

    fn u64(mut self, v: u64) -> Out {
        self.0.extend_from_slice(&v.to_ne_bytes());
        self
    }

    fn string(self, s: &str) -> Out {
        let mut o = self.u32(s.len() as u32 + 1);
        o.0.extend_from_slice(s.as_bytes());
        o.0.push(0);
        o.0.resize(o.0.len().next_multiple_of(4), 0);
        o
    }

    fn send(self, sock: &UnixStream, id: u64, op: u32) -> Result<()> {
        let mut m = Vec::with_capacity(16 + self.0.len());
        m.extend_from_slice(&id.to_ne_bytes());
        m.extend_from_slice(&(16 + self.0.len() as u32).to_ne_bytes());
        m.extend_from_slice(&op.to_ne_bytes());
        m.extend_from_slice(&self.0);
        fds::send(sock, &m, &[]).context("ei: cannot send a message")
    }
}

/// An event's arguments, read in order.
struct Args<'a>(&'a [u8]);

impl<'a> Args<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let Some((v, rest)) = self.0.split_at_checked(n) else {
            return Err(Error::msg("ei: an event is shorter than its arguments"));
        };
        self.0 = rest;
        Ok(v)
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(self.take(4)?.try_into().map(u32::from_ne_bytes).unwrap_or_default())
    }

    fn u64(&mut self) -> Result<u64> {
        Ok(self.take(8)?.try_into().map(u64::from_ne_bytes).unwrap_or_default())
    }

    fn string(&mut self) -> Result<String> {
        let n = self.u32()? as usize;
        if n == 0 {
            return Ok(String::new());
        }
        let padded = self.take(n.checked_next_multiple_of(4).unwrap_or(usize::MAX))?;
        Ok(String::from_utf8_lossy(&padded[..n - 1]).into_owned())
    }
}

/// The monotonic clock in microseconds.
fn now() -> u64 {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    let nanos = u32::try_from(t.tv_nsec).unwrap_or_default(); // 32 or 64 bits wide, by the system
    t.tv_sec.unsigned_abs() * 1_000_000 + u64::from(nanos / 1000)
}

impl Keyboard {
    /// Takes the EIS server at the other end of fd and waits until it gives a
    /// keyboard, at most wait.
    pub fn on(fd: OwnedFd, name: &str, wait: Duration) -> Result<Keyboard> {
        let sock = UnixStream::from(fd);
        // Fails on a descriptor of any other kind, a TCP socket too.
        sock.local_addr().context("ei: the portal's descriptor is not a Unix socket")?;
        sock.set_nonblocking(false).context("ei: the portal's descriptor cannot wait")?;
        let reading = sock.try_clone().context("ei: cannot read the portal's socket")?;
        let k = Keyboard { sock, shared: Arc::default() };
        let (shared, name) = (Arc::clone(&k.shared), name.to_string());
        std::thread::spawn(move || {
            let why = Reader::new(&reading, &shared).run(&name);
            let mut s = shared.lock();
            s.ended = Some(why.for_log());
            s.keyboard = None;
            shared.told.notify_all();
            let _ = reading.shutdown(std::net::Shutdown::Both);
        });
        let until = Instant::now() + wait;
        let mut s = k.shared.lock();
        while s.keyboard.is_none() && s.ended.is_none() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(Error::msg("ei: the server gave no keyboard"));
            }
            s = k.shared.told.wait_timeout(s, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        if let Some(why) = &s.ended {
            return Err(Error::msg(why.clone()));
        }
        drop(s);
        Ok(k)
    }

    /// Sends the keys in order, each in a frame of its own, and returns once
    /// they are written.
    pub fn press(&self, keys: &[Key]) -> Result<()> {
        let _one = self.shared.out.lock().unwrap_or_else(|e| e.into_inner());
        let (device, keyboard, serial, sequence) = {
            let mut s = self.shared.lock();
            if let Some(why) = &s.ended {
                return Err(Error::msg(why.clone()));
            }
            let Some((device, keyboard)) = s.keyboard else {
                return Err(Error::msg(PAUSED));
            };
            s.sequence += 1;
            (device, keyboard, s.serial, s.sequence)
        };
        Out::default().u32(serial).u32(sequence).send(&self.sock, device, DEVICE_START)?;
        for &(code, press) in keys {
            Out::default().u32(code.into()).u32(press.into()).send(&self.sock, keyboard, KEYBOARD_KEY)?;
            Out::default().u32(serial).u64(now()).send(&self.sock, device, DEVICE_FRAME)?;
        }
        Out::default().u32(serial).send(&self.sock, device, DEVICE_STOP)
    }

    /// Why its keys reach nothing now: the server ended the connection or
    /// paused the keyboard.
    pub fn gone(&self) -> Option<String> {
        let s = self.shared.lock();
        s.ended.clone().or_else(|| s.keyboard.is_none().then(|| PAUSED.into()))
    }

    /// Whether the server ended the connection.
    pub fn ended(&self) -> bool {
        self.shared.lock().ended.is_some()
    }

    pub fn close(&self) {
        let _ = self.sock.shutdown(std::net::Shutdown::Both);
    }
}

impl Drop for Keyboard {
    fn drop(&mut self) {
        self.close();
    }
}

/// The reading side, which keeps what the server told of its objects.
struct Reader<'a> {
    sock: &'a UnixStream,
    shared: &'a Shared,
    kinds: HashMap<u64, Kind>,
    /// The seats, with the mask that binds their keyboard.
    seats: HashMap<u64, u64>,
    /// The ei_keyboard of each device that has one.
    keyboards: HashMap<u64, u64>,
}

impl<'a> Reader<'a> {
    fn new(sock: &'a UnixStream, shared: &'a Shared) -> Reader<'a> {
        let kinds = HashMap::from([(0, Kind::Handshake)]);
        Reader { sock, shared, kinds, seats: HashMap::new(), keyboards: HashMap::new() }
    }

    /// Handles the server's events until the connection ends, and returns why.
    fn run(&mut self, name: &str) -> Error {
        let (mut buf, mut more) = (Vec::new(), vec![0; 4096]);
        loop {
            while let Some(header) = buf.first_chunk::<16>() {
                let mut h = Args(header);
                let (Ok(id), Ok(size), Ok(op)) = (h.u64(), h.u32(), h.u32()) else { break };
                let size = size as usize;
                if !(16..=MAX_MESSAGE).contains(&size) {
                    return Error::msg("ei: bad message length");
                }
                if buf.len() < size {
                    break;
                }
                let m: Vec<u8> = buf.drain(..size).collect();
                if let Err(e) = self.event(id, op, &mut Args(&m[16..]), name) {
                    return e;
                }
            }
            // Keymaps and the like, which this client does not use, go at once.
            match fds::receive(self.sock, &mut more, &mut VecDeque::new()) {
                Ok(0) => return Error::msg("ei: the server closed the connection"),
                Ok(n) => buf.extend_from_slice(&more[..n]),
                Err(e) => return Error::with("ei: the connection ended", e),
            }
        }
    }

    fn event(&mut self, id: u64, op: u32, a: &mut Args, name: &str) -> Result<()> {
        let Some(kind) = self.kinds.get(&id) else { return Ok(()) };
        match (*kind, op) {
            (Kind::Handshake, SHAKE_VERSION_CAME) => {
                a.u32()?;
                Out::default().u32(1).send(self.sock, 0, SHAKE_VERSION)?;
                Out::default().u32(SENDER).send(self.sock, 0, SHAKE_CONTEXT)?;
                Out::default().string(name).send(self.sock, 0, SHAKE_NAME)?;
                for i in INTERFACES {
                    Out::default().string(i).u32(1).send(self.sock, 0, SHAKE_INTERFACE)?;
                }
                Out::default().send(self.sock, 0, SHAKE_FINISH)?;
            }
            (Kind::Handshake, SHAKE_CONNECTION) => {
                self.shared.lock().serial = a.u32()?;
                self.kinds.insert(a.u64()?, Kind::Connection);
            }
            (Kind::Connection, CONNECTION_DISCONNECTED) => {
                a.u32()?;
                let (reason, why) = (a.u32()?, a.string()?);
                return Err(Error::msg(format!("ei: the server disconnected (reason {}): {}", reason, why)));
            }
            (Kind::Connection, CONNECTION_SEAT) => {
                self.kinds.insert(a.u64()?, Kind::Seat);
            }
            (Kind::Connection, CONNECTION_PING) => {
                let ping = a.u64()?;
                Out::default().u64(0).send(self.sock, ping, PING_DONE)?;
            }
            (Kind::Seat, SEAT_CAPABILITY) => {
                let mask = a.u64()?;
                if a.string()? == "ei_keyboard" {
                    self.seats.insert(id, mask);
                }
            }
            (Kind::Seat, SEAT_DONE) => {
                if let Some(mask) = self.seats.get(&id) {
                    Out::default().u64(*mask).send(self.sock, id, SEAT_BIND)?;
                }
            }
            (Kind::Seat, SEAT_DEVICE) => {
                self.kinds.insert(a.u64()?, Kind::Device);
            }
            (Kind::Device, DEVICE_INTERFACE) => {
                let object = a.u64()?;
                if a.string()? == "ei_keyboard" {
                    self.keyboards.insert(id, object);
                }
            }
            (Kind::Device, DEVICE_RESUMED) => {
                let mut s = self.shared.lock();
                s.serial = a.u32()?;
                if let (None, Some(k)) = (s.keyboard, self.keyboards.get(&id)) {
                    s.keyboard = Some((id, *k));
                    self.shared.told.notify_all();
                }
            }
            (Kind::Device, DEVICE_PAUSED) => {
                let mut s = self.shared.lock();
                s.serial = a.u32()?;
                s.keyboard.take_if(|(device, _)| *device == id);
            }
            _ => {}
        }
        Ok(())
    }
}
