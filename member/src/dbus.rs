// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A minimal D-Bus client (the D-Bus Specification of freedesktop.org): calls
//! with descriptors, and signals, on the session's bus. The agent reaches the
//! desktop's portals through it.
//!
//! What comes is from the other programs of the session: every length is
//! checked before it is used, and no value nests deeper than the
//! specification lets it.

use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::error::{Context, Error, Result};
use crate::fds;

/// The longest message that the specification allows.
const MAX_MESSAGE: usize = 128 << 20;
/// The longest array.
const MAX_ARRAY: usize = 64 << 20;
/// How deep arrays, structs and variants nest together at most.
const MAX_DEPTH: usize = 64;

/// How long the bus has to take a new connection.
const HELLO: Duration = Duration::from_secs(5);

const CALL: u8 = 1;
const RETURN: u8 = 2;
const ERROR: u8 = 3;
const SIGNAL: u8 = 4;

/// A value of the types that the agent uses; the others come as Other.
#[derive(Clone, Debug)]
pub enum Value {
    Bool(bool),
    U32(u32),
    Str(String),
    Path(String),
    Fd(Arc<OwnedFd>),
    Variant(Box<Value>),
    /// The signature of the elements, and the elements.
    Array(String, Vec<Value>),
    Pair(Box<(Value, Value)>),
    Struct(Vec<Value>),
    /// A value of a type without a use here, read over.
    Other,
}

impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Value::Str(s.into())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Value {
        Value::Str(s)
    }
}

impl Value {
    /// An a{sv}, as the portals take options.
    pub fn options(of: impl IntoIterator<Item = (String, Value)>) -> Value {
        let pair = |(k, v)| Value::Pair(Box::new((Value::Str(k), Value::Variant(Box::new(v)))));
        Value::Array("{sv}".into(), of.into_iter().map(pair).collect())
    }

    /// The value of a key in an a{sv}.
    pub fn get(&self, key: &str) -> Option<&Value> {
        let Value::Array(_, pairs) = self else { return None };
        pairs.iter().find_map(|p| match p {
            Value::Pair(kv) => match &**kv {
                (Value::Str(k), v) if k == key => Some(v.inner()),
                _ => None,
            },
            _ => None,
        })
    }

    /// What a variant holds, or the value itself.
    pub fn inner(&self) -> &Value {
        match self {
            Value::Variant(v) => v.inner(),
            v => v,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self.inner() {
            Value::Str(s) | Value::Path(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_u32(&self) -> Option<u32> {
        match self.inner() {
            Value::U32(n) => Some(*n),
            _ => None,
        }
    }

    fn signature(&self) -> String {
        match self {
            Value::Bool(_) => "b".into(),
            Value::U32(_) => "u".into(),
            Value::Str(_) => "s".into(),
            Value::Path(_) => "o".into(),
            Value::Fd(_) => "h".into(),
            Value::Variant(_) => "v".into(),
            Value::Array(of, _) => format!("a{of}"),
            Value::Pair(kv) => format!("{{{}{}}}", kv.0.signature(), kv.1.signature()),
            Value::Struct(of) => format!("({})", of.iter().map(Value::signature).collect::<String>()),
            Value::Other => String::new(),
        }
    }
}

/// Writes values, little-endian.
#[derive(Default)]
struct Writer {
    out: Vec<u8>,
    fds: Vec<Arc<OwnedFd>>,
}

impl Writer {
    fn align(&mut self, n: usize) {
        self.out.resize(self.out.len().next_multiple_of(n), 0);
    }

    fn u32(&mut self, v: u32) {
        self.align(4);
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn string(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.out.extend_from_slice(s.as_bytes());
        self.out.push(0);
    }

    fn signature(&mut self, s: &str) {
        self.out.push(s.len() as u8);
        self.out.extend_from_slice(s.as_bytes());
        self.out.push(0);
    }

    fn value(&mut self, v: &Value) {
        match v {
            Value::Bool(b) => self.u32(u32::from(*b)),
            Value::U32(n) => self.u32(*n),
            Value::Str(s) | Value::Path(s) => self.string(s),
            Value::Fd(fd) => {
                self.u32(self.fds.len() as u32);
                self.fds.push(Arc::clone(fd));
            }
            Value::Variant(v) => {
                self.signature(&v.signature());
                self.value(v);
            }
            Value::Array(of, all) => {
                self.u32(0);
                let length = self.out.len() - 4;
                self.align(alignment(of.as_bytes().first().copied().unwrap_or_default()));
                let start = self.out.len();
                all.iter().for_each(|v| self.value(v));
                let n = (self.out.len() - start) as u32;
                self.out[length..length + 4].copy_from_slice(&n.to_le_bytes());
            }
            Value::Pair(kv) => {
                self.align(8);
                self.value(&kv.0);
                self.value(&kv.1);
            }
            Value::Struct(all) => {
                self.align(8);
                all.iter().for_each(|v| self.value(v));
            }
            Value::Other => {}
        }
    }
}

/// The alignment of the type that starts with c.
fn alignment(c: u8) -> usize {
    match c {
        b'y' | b'g' | b'v' => 1,
        b'n' | b'q' => 2,
        b'x' | b't' | b'd' | b'(' | b'{' => 8,
        _ => 4,
    }
}

/// Reads values.
struct Parser<'a> {
    b: &'a [u8],
    at: usize,
    big: bool,
    fds: &'a [Arc<OwnedFd>],
}

fn broken() -> Error {
    Error::msg("D-Bus: a message that is not understood")
}

impl<'a> Parser<'a> {
    fn align(&mut self, n: usize) -> Result<()> {
        self.at = self.at.next_multiple_of(n);
        if self.at > self.b.len() { Err(broken()) } else { Ok(()) }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or_else(broken)?;
        let v = self.b.get(self.at..end).ok_or_else(broken)?;
        self.at = end;
        Ok(v)
    }

    fn u32(&mut self) -> Result<u32> {
        self.align(4)?;
        let b: [u8; 4] = self.take(4)?.try_into().map_err(|_| broken())?;
        Ok(if self.big { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) })
    }

    fn string(&mut self) -> Result<String> {
        let n = self.u32()? as usize;
        self.text(n)
    }

    fn signature(&mut self) -> Result<String> {
        let n = self.take(1)?[0];
        self.text(usize::from(n))
    }

    fn text(&mut self, n: usize) -> Result<String> {
        let s = std::str::from_utf8(self.take(n)?).map_err(|_| broken())?;
        if self.take(1)? != [0] {
            return Err(broken());
        }
        Ok(s.into())
    }

    /// The values of a signature.
    fn all(&mut self, mut sig: &str, depth: usize) -> Result<Vec<Value>> {
        let mut out = Vec::new();
        while !sig.is_empty() {
            let (one, rest) = sig.split_at(complete(sig, 0)?);
            out.push(self.value(one, depth)?);
            sig = rest;
        }
        Ok(out)
    }

    /// The value of one complete type.
    fn value(&mut self, sig: &str, depth: usize) -> Result<Value> {
        if depth > MAX_DEPTH {
            return Err(broken());
        }
        let first = sig.bytes().next().ok_or_else(broken)?;
        self.align(alignment(first))?;
        Ok(match first {
            b'b' => Value::Bool(self.u32()? != 0),
            b'u' => Value::U32(self.u32()?),
            b's' => Value::Str(self.string()?),
            b'o' => Value::Path(self.string()?),
            b'h' => {
                let i = self.u32()? as usize;
                Value::Fd(Arc::clone(self.fds.get(i).ok_or_else(broken)?))
            }
            b'v' => {
                let of = self.signature()?;
                if complete(&of, 0)? != of.len() {
                    return Err(broken());
                }
                Value::Variant(Box::new(self.value(&of, depth + 1)?))
            }
            b'a' => {
                let of = &sig[1..];
                let n = self.u32()? as usize;
                if n > MAX_ARRAY {
                    return Err(broken());
                }
                self.align(alignment(of.bytes().next().ok_or_else(broken)?))?;
                let end = self.at.checked_add(n).filter(|e| *e <= self.b.len()).ok_or_else(broken)?;
                let mut all = Vec::new();
                while self.at < end {
                    let v = self.value(of, depth + 1)?;
                    if !matches!(v, Value::Other) {
                        all.push(v);
                    }
                }
                if self.at != end {
                    return Err(broken());
                }
                Value::Array(of.into(), all)
            }
            b'{' => {
                let mut kv = self.all(&sig[1..sig.len() - 1], depth + 1)?.into_iter();
                match (kv.next(), kv.next(), kv.next()) {
                    (Some(k), Some(v), None) => Value::Pair(Box::new((k, v))),
                    _ => return Err(broken()),
                }
            }
            b'(' => Value::Struct(self.all(&sig[1..sig.len() - 1], depth + 1)?),
            b'g' => {
                self.signature()?;
                Value::Other
            }
            b'y' => self.over(1)?,
            b'n' | b'q' => self.over(2)?,
            b'i' => self.over(4)?,
            b'x' | b't' | b'd' => self.over(8)?,
            _ => return Err(broken()),
        })
    }

    fn over(&mut self, n: usize) -> Result<Value> {
        self.take(n).map(|_| Value::Other)
    }
}

/// The length of the first complete type of a signature.
fn complete(sig: &str, depth: usize) -> Result<usize> {
    let b = sig.as_bytes();
    if depth > MAX_DEPTH {
        return Err(broken());
    }
    match b.first() {
        Some(b'a') => Ok(1 + complete(sig.get(1..).ok_or_else(broken)?, depth + 1)?),
        Some(open @ (b'(' | b'{')) => {
            let close = if *open == b'(' { b')' } else { b'}' };
            let mut at = 1;
            while *b.get(at).ok_or_else(broken)? != close {
                at += complete(sig.get(at..).ok_or_else(broken)?, depth + 1)?;
            }
            if at == 1 { Err(broken()) } else { Ok(at + 1) }
        }
        Some(c) if b"ybnqiuxtdhsogv".contains(c) => Ok(1),
        _ => Err(broken()),
    }
}

/// What calls and signals name.
#[derive(Clone, Copy, Debug)]
pub struct Object<'a> {
    pub bus: &'a str,
    pub path: &'a str,
    pub interface: &'a str,
}

const BUS: Object =
    Object { bus: "org.freedesktop.DBus", path: "/org/freedesktop/DBus", interface: "org.freedesktop.DBus" };

/// A message that came.
struct Message {
    kind: u8,
    reply_to: u32,
    sender: String,
    path: String,
    interface: String,
    member: String,
    error: String,
    body: Vec<Value>,
}

/// The name of an error that another program answered with, such as
/// org.freedesktop.DBus.Error.ServiceUnknown.
#[derive(Debug)]
pub struct Refused(pub String);

impl Refused {
    /// Whether it says that there is no such program, object, interface or
    /// method, rather than that something failed this time.
    pub fn none(&self) -> bool {
        let what = self.0.strip_prefix("org.freedesktop.DBus.Error.");
        matches!(what, Some("ServiceUnknown" | "UnknownObject" | "UnknownInterface" | "UnknownMethod"))
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refused {}

#[derive(Default)]
struct Waiting {
    /// The calls without an answer yet, by their serial.
    calls: HashMap<u32, SyncSender<Result<Vec<Value>>>>,
    /// Who listens for the signals of a sender, path, interface and member.
    signals: Vec<(u32, [String; 4], Sender<Vec<Value>>)>,
    ended: bool,
}

/// A connection to a message bus.
pub struct Bus {
    sock: UnixStream,
    /// Held while a message goes out.
    out: Mutex<()>,
    serial: AtomicU32,
    waiting: Arc<Mutex<Waiting>>,
    /// The bus's own name for this connection.
    name: String,
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.close();
    }
}

fn lock(w: &Mutex<Waiting>) -> MutexGuard<'_, Waiting> {
    w.lock().unwrap_or_else(|e| e.into_inner())
}

/// The signals that listen asked for; dropping it ends them.
pub struct Signals<'a> {
    bus: &'a Bus,
    id: u32,
    rule: String,
    came: Receiver<Vec<Value>>,
}

impl Signals<'_> {
    /// The body of the next signal; None after wait, or when the bus is gone.
    pub fn next(&self, wait: Duration) -> Option<Vec<Value>> {
        self.came.recv_timeout(wait).ok()
    }
}

impl Drop for Signals<'_> {
    fn drop(&mut self) {
        lock(&self.bus.waiting).signals.retain(|(id, _, _)| *id != self.id);
        let _ = self.bus.call(&BUS, "RemoveMatch", &[Value::from(&*self.rule)], HELLO);
    }
}

impl Bus {
    /// Connects to the session's bus: $DBUS_SESSION_BUS_ADDRESS, else the
    /// user's bus in $XDG_RUNTIME_DIR.
    pub fn session() -> Result<Arc<Bus>> {
        let mut why = None;
        for at in addresses() {
            let sock = match &at {
                At::Path(p) => UnixStream::connect(p),
                At::Abstract(name) => {
                    use std::os::linux::net::SocketAddrExt;
                    std::os::unix::net::SocketAddr::from_abstract_name(name).and_then(|a| UnixStream::connect_addr(&a))
                }
            };
            match sock {
                Ok(sock) => return Bus::on(sock),
                Err(e) => why = Some(e),
            }
        }
        const NONE: &str = cbb_core::en!("cannot reach the session's D-Bus");
        Err(why.map_or_else(|| Error::msg(NONE), |e| Error::with(NONE, e)))
    }

    /// Signs in to the bus at the other end of sock.
    fn on(mut sock: UnixStream) -> Result<Arc<Bus>> {
        let refused = || cbb_core::en!("the session's D-Bus did not let CBB in");
        sock.set_read_timeout(Some(HELLO)).context(refused())?;
        sock.set_write_timeout(Some(HELLO)).context(refused())?;
        // SAFETY: getuid only reads the process's user.
        let uid: String = unsafe { libc::getuid() }.to_string().bytes().map(|b| format!("{b:02x}")).collect();
        sock.write_all(format!("\0AUTH EXTERNAL {uid}\r\n").as_bytes()).context(refused())?;
        if !line(&mut sock)?.starts_with("OK ") {
            return Err(Error::msg(refused()));
        }
        sock.write_all(b"NEGOTIATE_UNIX_FD\r\n").context(refused())?;
        if line(&mut sock)? != "AGREE_UNIX_FD" {
            return Err(Error::msg("the session's D-Bus passes no descriptors"));
        }
        sock.write_all(b"BEGIN\r\n").context(refused())?;
        sock.set_read_timeout(None).context(refused())?;
        let waiting = Arc::new(Mutex::new(Waiting::default()));
        let reader = sock.try_clone().context(refused())?;
        let told = Arc::clone(&waiting);
        std::thread::spawn(move || read(&reader, &told));
        let mut bus = Bus { sock, out: Mutex::new(()), serial: AtomicU32::new(1), waiting, name: String::new() };
        let hello = bus.call(&BUS, "Hello", &[], HELLO)?;
        bus.name = hello.first().and_then(Value::as_str).unwrap_or_default().into();
        Ok(Arc::new(bus))
    }

    /// The bus's own name for this connection, such as :1.42.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Calls a method and waits at most time for its answer.
    pub fn call(&self, of: &Object, method: &str, args: &[Value], time: Duration) -> Result<Vec<Value>> {
        let (tx, rx) = sync_channel(1);
        let serial = self.serial.fetch_add(1, Ordering::Relaxed);
        {
            let mut w = lock(&self.waiting);
            if w.ended {
                return Err(ended());
            }
            w.calls.insert(serial, tx);
        }
        let (message, held) = encode(serial, of, method, args);
        let sent = {
            let _one = self.out.lock().unwrap_or_else(|e| e.into_inner());
            let held: Vec<_> = held.iter().map(|fd| fd.as_fd()).collect();
            fds::send(&self.sock, &message, &held)
        };
        let answer = match sent {
            Ok(()) => rx.recv_timeout(time),
            Err(e) => {
                lock(&self.waiting).calls.remove(&serial);
                return Err(Error::with("D-Bus: cannot send a call", e));
            }
        };
        answer.unwrap_or_else(|_| {
            let mut w = lock(&self.waiting);
            w.calls.remove(&serial);
            Err(if w.ended { ended() } else { Error::msg(cbb_core::en!("D-Bus: {} did not answer in time", of.bus)) })
        })
    }

    /// Listens for a signal of an object, from the program alone that has the
    /// object's name on the bus now: any other can send one that looks the
    /// same.
    pub fn listen(&self, of: &Object, member: &str) -> Result<Signals<'_>> {
        self.listen_for(of, member, "")
    }

    /// Listens for the programs that take the name on the bus, or give it up:
    /// each signal's body is the name, its owner before and its owner now, which
    /// is empty where there is none.
    pub fn owners(&self, name: &str) -> Result<Signals<'_>> {
        self.listen_for(&BUS, "NameOwnerChanged", &format!(",arg0='{name}'"))
    }

    fn listen_for(&self, of: &Object, member: &str, more: &str) -> Result<Signals<'_>> {
        let owner = self.call(&BUS, "GetNameOwner", &[Value::from(of.bus)], HELLO)?;
        let sender = owner.first().and_then(Value::as_str).ok_or_else(broken)?.to_string();
        let rule = format!(
            "type='signal',sender='{sender}',path='{}',interface='{}',member='{member}'{more}",
            of.path, of.interface
        );
        let (tx, came) = channel();
        let id = self.serial.fetch_add(1, Ordering::Relaxed);
        let what = [sender, of.path.to_string(), of.interface.to_string(), member.to_string()];
        lock(&self.waiting).signals.push((id, what, tx));
        let s = Signals { bus: self, id, rule, came };
        self.call(&BUS, "AddMatch", &[Value::from(&*s.rule)], HELLO)?;
        Ok(s)
    }

    /// Whether the connection ended.
    pub fn ended(&self) -> bool {
        lock(&self.waiting).ended
    }

    /// Ends the connection, and everything that waits on it.
    pub fn close(&self) {
        let _ = self.sock.shutdown(std::net::Shutdown::Both);
    }
}

fn ended() -> Error {
    Error::msg("D-Bus: the connection ended")
}

/// Where a bus listens.
enum At {
    Path(std::path::PathBuf),
    Abstract(Vec<u8>),
}

fn addresses() -> Vec<At> {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty());
    if let Some(all) = set("DBUS_SESSION_BUS_ADDRESS") {
        return all.to_string_lossy().split(';').filter_map(address).collect();
    }
    set("XDG_RUNTIME_DIR").map(|d| At::Path(std::path::Path::new(&d).join("bus"))).into_iter().collect()
}

/// An address such as unix:path=/run/user/1000/bus,guid=...
fn address(a: &str) -> Option<At> {
    use std::os::unix::ffi::OsStringExt;
    a.strip_prefix("unix:")?.split(',').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        let v = unescape(v)?;
        match k {
            "path" => Some(At::Path(std::ffi::OsString::from_vec(v).into())),
            "abstract" => Some(At::Abstract(v)),
            _ => None,
        }
    })
}

/// The bytes of an address's value, whose others than letters and a few signs
/// are written as %XX.
fn unescape(v: &str) -> Option<Vec<u8>> {
    let mut parts = v.split('%');
    let mut out = parts.next()?.as_bytes().to_vec();
    for p in parts {
        out.push(u8::from_str_radix(p.get(..2)?, 16).ok()?);
        out.extend_from_slice(&p.as_bytes()[2..]);
    }
    Some(out)
}

/// A line of the bus's sign-in, without its end. It is read byte by byte:
/// what follows it belongs to the messages.
fn line(sock: &mut UnixStream) -> Result<String> {
    let mut out = Vec::new();
    let mut b = [0];
    while !out.ends_with(b"\r\n") {
        sock.read_exact(&mut b).context(cbb_core::en!("the session's D-Bus did not answer"))?;
        out.push(b[0]);
        if out.len() > 4096 {
            return Err(broken());
        }
    }
    out.truncate(out.len() - 2);
    String::from_utf8(out).map_err(|_| broken())
}

/// A call, with the descriptors that go beside it.
fn encode(serial: u32, of: &Object, method: &str, args: &[Value]) -> (Vec<u8>, Vec<Arc<OwnedFd>>) {
    let mut body = Writer::default();
    args.iter().for_each(|v| body.value(v));
    let mut w = Writer { out: vec![b'l', CALL, 0, 1], fds: Vec::new() };
    w.u32(body.out.len() as u32);
    w.u32(serial);
    w.u32(0); // the length of the fields
    let start = w.out.len();
    let mut field = |code: u8, sig: &str, put: &dyn Fn(&mut Writer)| {
        w.align(8);
        w.out.push(code);
        w.signature(sig);
        put(&mut w);
    };
    field(1, "o", &|w| w.string(of.path));
    field(2, "s", &|w| w.string(of.interface));
    field(3, "s", &|w| w.string(method));
    field(6, "s", &|w| w.string(of.bus));
    if !args.is_empty() {
        let sig: String = args.iter().map(Value::signature).collect();
        field(8, "g", &|w| w.signature(&sig));
    }
    if !body.fds.is_empty() {
        field(9, "u", &|w| w.u32(body.fds.len() as u32));
    }
    let n = (w.out.len() - start) as u32;
    w.out[start - 4..start].copy_from_slice(&n.to_le_bytes());
    w.align(8);
    w.out.extend_from_slice(&body.out);
    (w.out, body.fds)
}

/// Hands on the messages that come until the connection ends, then ends
/// everything that waits.
fn read(sock: &UnixStream, waiting: &Mutex<Waiting>) {
    let (mut buf, mut fds) = (Vec::new(), VecDeque::new());
    while let Ok(m) = receive(sock, &mut buf, &mut fds) {
        let mut w = lock(waiting);
        match m.kind {
            RETURN | ERROR => {
                let Some(told) = w.calls.remove(&m.reply_to) else { continue };
                let answer = if m.kind == RETURN {
                    Ok(m.body)
                } else {
                    let why = m.body.first().and_then(Value::as_str).unwrap_or(&m.error).to_string();
                    Err(Error::with(why, Refused(m.error)))
                };
                let _ = told.try_send(answer);
            }
            SIGNAL => {
                let what = [m.sender, m.path, m.interface, m.member];
                for (_, _, told) in w.signals.iter().filter(|(_, of, _)| *of == what) {
                    let _ = told.send(m.body.clone());
                }
            }
            _ => {}
        }
    }
    let _ = sock.shutdown(std::net::Shutdown::Both);
    let mut w = lock(waiting);
    w.ended = true;
    w.calls.clear();
    w.signals.clear();
}

/// Reads the next message.
fn receive(sock: &UnixStream, buf: &mut Vec<u8>, came: &mut VecDeque<OwnedFd>) -> Result<Message> {
    let mut want = 16;
    loop {
        if buf.len() >= want {
            if want == 16 {
                want = length(buf)?;
                continue;
            }
            break;
        }
        let mut more = vec![0; 16 << 10];
        let n = fds::receive(sock, &mut more, came).context("D-Bus: the connection broke")?;
        if n == 0 {
            return Err(ended());
        }
        buf.extend_from_slice(&more[..n]);
    }
    let whole: Vec<u8> = buf.drain(..want).collect();
    parse(&whole, came)
}

/// The length of the message that starts with b, 16 bytes at least.
fn length(b: &[u8]) -> Result<usize> {
    let mut p = Parser { b, at: 4, big: b[0] == b'B', fds: &[] };
    let body = p.u32()? as usize;
    p.u32()?;
    let fields = p.u32()? as usize;
    if fields > MAX_ARRAY || body > MAX_MESSAGE {
        return Err(broken());
    }
    let all = (16 + fields).next_multiple_of(8) + body;
    if all > MAX_MESSAGE { Err(broken()) } else { Ok(all) }
}

fn parse(b: &[u8], came: &mut VecDeque<OwnedFd>) -> Result<Message> {
    let mut p = Parser { b, at: 12, big: b[0] == b'B', fds: &[] };
    let mut m = Message {
        kind: b[1],
        reply_to: 0,
        sender: String::new(),
        path: String::new(),
        interface: String::new(),
        member: String::new(),
        error: String::new(),
        body: Vec::new(),
    };
    let (mut sig, mut count) = (String::new(), 0);
    let fields = p.u32()? as usize;
    let end = 16 + fields;
    while p.at < end {
        p.align(8)?;
        let code = p.take(1)?[0];
        let of = p.signature()?;
        if code == 8 && of == "g" {
            sig = p.signature()?;
            continue;
        }
        if complete(&of, 0)? != of.len() {
            return Err(broken());
        }
        match (code, p.value(&of, 1)?) {
            (1, Value::Path(s)) => m.path = s,
            (2, Value::Str(s)) => m.interface = s,
            (3, Value::Str(s)) => m.member = s,
            (4, Value::Str(s)) => m.error = s,
            (5, Value::U32(n)) => m.reply_to = n,
            (7, Value::Str(s)) => m.sender = s,
            (9, Value::U32(n)) => count = n as usize,
            _ => {}
        }
    }
    p.align(8)?;
    if count > came.len() {
        return Err(broken());
    }
    let held: Vec<Arc<OwnedFd>> = came.drain(..count).map(Arc::new).collect();
    let mut body = Parser { b: &b[p.at..], at: 0, big: p.big, fds: &held };
    m.body = body.all(&sig, 0)?;
    Ok(m)
}
