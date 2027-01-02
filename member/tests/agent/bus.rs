// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A session bus of its own (dbus-daemon), and services on it that the
//! test plays: as much of D-Bus as the desktop's portals need.

use std::collections::VecDeque;
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::sync::{Arc, Mutex};

use crate::fds::{self, Incoming};
use crate::session::{Server, Session};

/// Starts the session's bus. The system's own configuration names the folders
/// of the services that the bus starts when somebody calls them, so a desktop
/// portal installed on the computer would answer beside the test's, and call
/// it too. This one names none: only what the test plays is on the bus.
pub fn start(s: &mut Session) -> Server {
    let (at, conf) = (s.dir.join("run/bus"), s.dir.join("bus.conf"));
    let text = format!(
        r#"<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:path={}</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
"#,
        at.display()
    );
    std::fs::write(&conf, text).unwrap();
    let mut daemon = Command::new("dbus-daemon");
    daemon.arg(format!("--config-file={}", conf.display())).args(["--nofork", "--print-address=1"]);
    let (server, address) = Server::start(&mut daemon);
    s.set("DBUS_SESSION_BUS_ADDRESS", &address);
    server
}

/// A value of a message.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Byte(u8),
    Bool(bool),
    Uint(u32),
    Str(String),
    Path(String),
    Signature(String),
    /// The index of a descriptor beside the message.
    Fd(u32),
    /// The signature of the items, and the items.
    Array(String, Vec<Value>),
    /// A struct, or an entry of a dictionary.
    Pair(char, Vec<Value>),
    Variant(Box<Value>),
}

impl Value {
    pub fn str(s: &str) -> Value {
        Value::Str(s.into())
    }

    /// A dictionary of names to variants.
    pub fn dict(of: &[(&str, Value)]) -> Value {
        let entry = |(k, v): &(&str, Value)| Value::Pair('{', vec![Value::str(k), Value::Variant(Box::new(v.clone()))]);
        Value::Array("{sv}".into(), of.iter().map(entry).collect())
    }

    /// The value under name of such a dictionary.
    pub fn get(&self, name: &str) -> Option<&Value> {
        let Value::Array(_, entries) = self else { panic!("{self:?} is no dictionary") };
        entries.iter().find_map(|e| match e {
            Value::Pair('{', kv) if kv[0] == Value::str(name) => match &kv[1] {
                Value::Variant(v) => Some(&**v),
                v => panic!("{v:?} in a dictionary of variants"),
            },
            _ => None,
        })
    }

    pub fn text(&self) -> &str {
        match self {
            Value::Str(s) | Value::Path(s) | Value::Signature(s) => s,
            v => panic!("{v:?} is no text"),
        }
    }

    fn signature(&self) -> String {
        match self {
            Value::Byte(_) => "y".into(),
            Value::Bool(_) => "b".into(),
            Value::Uint(_) => "u".into(),
            Value::Str(_) => "s".into(),
            Value::Path(_) => "o".into(),
            Value::Signature(_) => "g".into(),
            Value::Fd(_) => "h".into(),
            Value::Array(of, _) => format!("a{of}"),
            Value::Pair(open, of) => {
                let of: String = of.iter().map(Value::signature).collect();
                format!("{open}{of}{}", if *open == '(' { ')' } else { '}' })
            }
            Value::Variant(_) => "v".into(),
        }
    }
}

fn pad(b: &mut Vec<u8>, to: usize) {
    b.resize(b.len().next_multiple_of(to), 0);
}

/// Where values that begin with the code are aligned.
fn alignment(code: u8) -> usize {
    match code {
        b'y' | b'g' | b'v' => 1,
        b'(' | b'{' | b't' | b'x' | b'd' => 8,
        _ => 4,
    }
}

fn write(b: &mut Vec<u8>, v: &Value) {
    let uint = |b: &mut Vec<u8>, n: u32| {
        pad(b, 4);
        b.extend(n.to_le_bytes());
    };
    match v {
        Value::Byte(n) => b.push(*n),
        Value::Bool(n) => uint(b, u32::from(*n)),
        Value::Uint(n) | Value::Fd(n) => uint(b, *n),
        Value::Str(s) | Value::Path(s) => {
            uint(b, s.len() as u32);
            b.extend(s.as_bytes());
            b.push(0);
        }
        Value::Signature(s) => {
            b.push(s.len() as u8);
            b.extend(s.as_bytes());
            b.push(0);
        }
        Value::Array(of, items) => {
            uint(b, 0);
            let size = b.len() - 4;
            pad(b, alignment(of.as_bytes()[0]));
            let start = b.len();
            items.iter().for_each(|i| write(b, i));
            let n = (b.len() - start) as u32;
            b[size..size + 4].copy_from_slice(&n.to_le_bytes());
        }
        Value::Pair(_, of) => {
            pad(b, 8);
            of.iter().for_each(|i| write(b, i));
        }
        Value::Variant(v) => {
            write(b, &Value::Signature(v.signature()));
            write(b, v);
        }
    }
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn align(&mut self, to: usize) {
        self.at = self.at.next_multiple_of(to);
    }

    fn take(&mut self, n: usize) -> &[u8] {
        self.at += n;
        &self.b[self.at - n..self.at]
    }

    fn uint(&mut self) -> u32 {
        self.align(4);
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }

    fn text(&mut self, n: usize) -> String {
        let s = String::from_utf8(self.take(n).to_vec()).unwrap();
        assert_eq!(self.take(1), [0]);
        s
    }

    /// Reads the value that the signature begins with, and takes its type
    /// off the signature.
    fn value(&mut self, sig: &mut &str) -> Value {
        let code = sig.as_bytes()[0];
        *sig = &sig[1..];
        match code {
            b'y' => Value::Byte(self.take(1)[0]),
            b'b' => Value::Bool(self.uint() == 1),
            b'u' | b'i' => Value::Uint(self.uint()),
            b'h' => Value::Fd(self.uint()),
            b's' | b'o' => {
                let n = self.uint() as usize;
                let s = self.text(n);
                if code == b's' { Value::Str(s) } else { Value::Path(s) }
            }
            b'g' => {
                let n = self.take(1)[0].into();
                Value::Signature(self.text(n))
            }
            b'v' => {
                let Value::Signature(s) = self.value(&mut "g") else { unreachable!() };
                Value::Variant(Box::new(self.value(&mut s.as_str())))
            }
            b'(' | b'{' => {
                self.align(8);
                let mut of = Vec::new();
                while !sig.starts_with([')', '}']) {
                    of.push(self.value(sig));
                }
                *sig = &sig[1..];
                Value::Pair(code.into(), of)
            }
            b'a' => {
                let of = &sig[..one(sig)];
                *sig = &sig[of.len()..];
                let n = self.uint() as usize;
                self.align(alignment(of.as_bytes()[0]));
                let end = self.at + n;
                let mut items = Vec::new();
                while self.at < end {
                    items.push(self.value(&mut &*of));
                }
                Value::Array(of.into(), items)
            }
            c => panic!("a value of the type {:?}", char::from(c)),
        }
    }
}

/// How long the first complete type of a signature is.
fn one(sig: &str) -> usize {
    match sig.as_bytes()[0] {
        b'a' => 1 + one(&sig[1..]),
        b'(' | b'{' => {
            let mut n = 1;
            while !sig[n..].starts_with([')', '}']) {
                n += one(&sig[n..]);
            }
            n + 1
        }
        _ => 1,
    }
}

/// A call of a method of a service, with the descriptors beside it.
pub struct Call {
    pub path: String,
    pub interface: String,
    pub member: String,
    pub sender: String,
    pub args: Vec<Value>,
    pub fds: Vec<OwnedFd>,
    serial: u32,
}

/// What a service answers: values with their descriptors, or an error's text.
pub type Answer = Result<(Vec<Value>, Vec<OwnedFd>), String>;

const CALL: u8 = 1;
const RETURN: u8 = 2;
const ERROR: u8 = 3;
const SIGNAL: u8 = 4;

/// A connection to the session's bus, under a name of its own.
#[derive(Clone)]
pub struct Bus(Arc<Mutex<(UnixStream, u32)>>);

impl Bus {
    /// Takes name on the session's bus, and answers the calls to it with
    /// answer, which also gets the connection, to emit signals.
    pub fn serve(s: &Session, name: &str, mut answer: impl FnMut(&Bus, Call) -> Answer + Send + 'static) -> Bus {
        let stream = UnixStream::connect(s.dir.join("run/bus")).unwrap();
        let mut r = Incoming::new(stream.try_clone().unwrap());
        // SAFETY: getuid only reads and always succeeds.
        let uid: String = unsafe { libc::getuid() }.to_string().bytes().map(|b| format!("{b:02x}")).collect();
        for (say, hear) in [(format!("\0AUTH EXTERNAL {uid}\r\n"), "OK "), ("NEGOTIATE_UNIX_FD\r\n".into(), "AGREE_")] {
            fds::send(&stream, say.as_bytes(), &[]).unwrap();
            let line = String::from_utf8(r.until(b'\n').unwrap()).unwrap();
            assert!(line.starts_with(hear), "the bus answered {line:?}");
        }
        fds::send(&stream, b"BEGIN\r\n", &[]).unwrap();
        let bus = Bus(Arc::new(Mutex::new((stream, 0))));
        let own = |member: &str, args: &[Value]| {
            bus.send(
                CALL,
                &[
                    (1, Value::Path("/org/freedesktop/DBus".into())),
                    (2, Value::str("org.freedesktop.DBus")),
                    (3, Value::str(member)),
                    (6, Value::str("org.freedesktop.DBus")),
                ],
                args,
                &[],
            );
        };
        own("Hello", &[]);
        own("RequestName", &[Value::str(name), Value::Uint(4)]);
        // Once the name is taken, which answers the second call, serve.
        let mut early = VecDeque::new();
        loop {
            let m = read(&mut r).expect("the bus goes on");
            match (m.typ, m.reply) {
                (RETURN, 2) => {
                    assert_eq!(m.call.args, [Value::Uint(1)], "the name {name} is taken");
                    break;
                }
                (ERROR, _) => panic!("the bus says {:?}", m.call.args),
                (CALL, _) => early.push_back(m),
                _ => {}
            }
        }
        let to = bus.clone();
        std::thread::spawn(move || {
            while let Some(mut m) = early.pop_front().or_else(|| read(&mut r)) {
                if m.typ != CALL {
                    continue;
                }
                let (serial, sender) = (m.call.serial, m.call.sender.clone());
                m.call.fds = r.fds.drain(..m.fds.min(r.fds.len())).collect();
                let head = [(5, Value::Uint(serial)), (6, Value::str(&sender))];
                match answer(&to, m.call) {
                    Ok((values, fds)) => to.send(RETURN, &head, &values, &fds),
                    Err(why) => {
                        let [a, b] = head;
                        let name = Value::str("org.freedesktop.DBus.Error.Failed");
                        to.send(ERROR, &[(4, name), a, b], &[Value::Str(why)], &[]);
                    }
                }
            }
        });
        bus
    }

    /// Emits a signal to one program.
    pub fn signal(&self, to: &str, path: &str, interface: &str, member: &str, args: &[Value]) {
        let head =
            [(1, Value::Path(path.into())), (2, Value::str(interface)), (3, Value::str(member)), (6, Value::str(to))];
        self.send(SIGNAL, &head, args, &[]);
    }

    fn send(&self, typ: u8, head: &[(u8, Value)], args: &[Value], fds: &[OwnedFd]) {
        let mut body = Vec::new();
        args.iter().for_each(|a| write(&mut body, a));
        let mut fields: Vec<(u8, Value)> = head.to_vec();
        if !args.is_empty() {
            fields.push((8, Value::Signature(args.iter().map(Value::signature).collect())));
        }
        if !fds.is_empty() {
            fields.push((9, Value::Uint(fds.len() as u32)));
        }
        let fields =
            fields.into_iter().map(|(n, v)| Value::Pair('(', vec![Value::Byte(n), Value::Variant(Box::new(v))]));
        let mut out = self.0.lock().unwrap();
        out.1 += 1;
        let mut m = vec![b'l', typ, 0, 1];
        m.extend((body.len() as u32).to_le_bytes());
        m.extend(out.1.to_le_bytes());
        write(&mut m, &Value::Array("(yv)".into(), fields.collect()));
        pad(&mut m, 8);
        m.extend(body);
        let fds: Vec<_> = fds.iter().map(|f| f.as_raw_fd()).collect();
        // The bus may be gone at the end of a test.
        let _ = fds::send(&out.0, &m, &fds);
    }
}

struct Message {
    typ: u8,
    /// The serial that it answers.
    reply: u32,
    fds: usize,
    call: Call,
}

/// Reads a message; None once the bus is gone.
fn read(r: &mut Incoming) -> Option<Message> {
    let mut b = r.take(16)?;
    assert_eq!(b[0], b'l', "a message in the other byte order");
    let word = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize;
    let (body, head) = (word(&b, 4), word(&b, 12).next_multiple_of(8));
    b.extend(r.take(head)?);
    let body = r.take(body)?;
    let call = Call {
        path: String::new(),
        interface: String::new(),
        member: String::new(),
        sender: String::new(),
        args: Vec::new(),
        fds: Vec::new(),
        serial: word(&b, 8) as u32,
    };
    let mut m = Message { typ: b[1], reply: 0, fds: 0, call };
    let mut sig = String::new();
    let Value::Array(_, fields) = (Reader { b: &b, at: 12 }).value(&mut "a(yv)") else { unreachable!() };
    for f in fields {
        let Value::Pair(_, f) = f else { unreachable!() };
        let (Value::Byte(n), Value::Variant(v)) = (&f[0], &f[1]) else { unreachable!() };
        match (n, &**v) {
            (1, v) => m.call.path = v.text().into(),
            (2, v) => m.call.interface = v.text().into(),
            (3, v) => m.call.member = v.text().into(),
            (5, Value::Uint(n)) => m.reply = *n,
            (7, v) => m.call.sender = v.text().into(),
            (8, v) => sig = v.text().into(),
            (9, Value::Uint(n)) => m.fds = *n as usize,
            _ => {}
        }
    }
    let (mut values, mut sig) = (Reader { b: &body, at: 0 }, sig.as_str());
    while !sig.is_empty() {
        m.call.args.push(values.value(&mut sig));
    }
    Some(m)
}
