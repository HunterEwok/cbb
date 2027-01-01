// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service as the agent sees it: a control socket that the test
//! drives. Every connection of the agent waits here under the name of its
//! first request until the test takes it, so that the test decides what is
//! answered, and in which order.

use std::collections::VecDeque;
use std::io::BufReader;
use std::net::Shutdown;
#[cfg(unix)]
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

#[cfg(windows)]
use crate::common::UnixListener;
use crate::common::{Msg, UnixStream, read, send};

/// How long a step of the agent may take: only a failing test waits so long.
pub const LIMIT: Duration = Duration::from_secs(30);

/// The connections that wait, and whether new ones are taken.
#[derive(Default)]
struct Waiting {
    conns: Mutex<VecDeque<Conn>>,
    came: Condvar,
}

/// The control socket of a service that the test plays.
pub struct Service {
    pub socket: PathBuf,
    waiting: Arc<Waiting>,
}

impl Service {
    pub fn listen(socket: &Path) -> Service {
        let _ = std::fs::remove_file(socket);
        let listener = UnixListener::bind(socket).unwrap();
        let waiting = Arc::new(Waiting::default());
        let to = waiting.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { return };
                let to = to.clone();
                // Each on its own thread: one that sends nothing holds no other.
                std::thread::spawn(move || {
                    let mut r = BufReader::new(stream.try_clone().unwrap());
                    if let Some(first) = read(&mut r) {
                        to.conns.lock().unwrap().push_back(Conn { first, r, w: stream });
                        to.came.notify_all();
                    }
                });
            }
        });
        Service { socket: socket.into(), waiting }
    }

    /// The next connection whose first request is op.
    pub fn next(&self, op: &str) -> Conn {
        self.next_within(op, LIMIT).unwrap_or_else(|| {
            let conns = self.waiting.conns.lock().unwrap();
            let others: Vec<&Value> = conns.iter().map(|c| &c.first.h).collect();
            panic!("the agent sent no {op}; what waits: {others:?}")
        })
    }

    /// As next, None when none came within limit.
    pub fn next_within(&self, op: &str, limit: Duration) -> Option<Conn> {
        let until = Instant::now() + limit;
        let mut conns = self.waiting.conns.lock().unwrap();
        loop {
            if let Some(at) = conns.iter().position(|c| c.first.s("op") == op) {
                return conns.remove(at);
            }
            let left = until.checked_duration_since(Instant::now())?;
            conns = self.waiting.came.wait_timeout(conns, left).unwrap().0;
        }
    }

    /// The agent's next watch request, answered with the last write seq.
    pub fn watch(&self, seq: u64) -> Conn {
        let mut c = self.next("watch");
        c.ok(json!({}), seq, b"");
        c
    }
}

/// One connection of the agent, with its first request read.
pub struct Conn {
    pub first: Msg,
    r: BufReader<UnixStream>,
    w: UnixStream,
}

impl Conn {
    /// The agent's next message, None once it closed the connection.
    pub fn read(&mut self) -> Option<Msg> {
        assert!(self.ready(LIMIT), "the agent sent nothing for {LIMIT:?}");
        read(&mut self.r)
    }

    /// The agent's next message, None when it sent nothing within limit.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    pub fn read_within(&mut self, limit: Duration) -> Option<Msg> {
        if self.ready(limit) { self.read() } else { None }
    }

    /// Whether the agent sent something, or closed the connection, within
    /// limit.
    fn ready(&mut self, limit: Duration) -> bool {
        use std::io::BufRead as _;
        if !self.waits(limit.max(Duration::from_millis(1))) {
            return true;
        }
        let ready = match self.r.fill_buf() {
            Ok(_) => true,
            Err(e) => !matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut),
        };
        self.waits(LIMIT);
        ready
    }

    /// Has a read wait no longer than limit. False once the agent closed the
    /// connection: then a Mac refuses the limit, and a read waits for nothing.
    fn waits(&self, limit: Duration) -> bool {
        match self.r.get_ref().set_read_timeout(Some(limit)) {
            Ok(()) => true,
            Err(e) if cfg!(target_os = "macos") && e.kind() == std::io::ErrorKind::InvalidInput => false,
            Err(e) => panic!("{e}"),
        }
    }

    /// Writes bytes that are perhaps no message.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    pub fn raw(&mut self, bytes: &[u8]) {
        use std::io::Write as _;
        self.w.write_all(bytes).unwrap();
    }

    /// The agent's next message, which is op.
    pub fn expect(&mut self, op: &str) -> Msg {
        let m = self.read().unwrap_or_else(|| panic!("the agent sent no {op}"));
        assert_eq!(m.s("op"), op, "{:?}", m.h);
        m
    }

    /// Sends the agent the message h.
    pub fn send(&mut self, h: &Value, payload: &[u8]) {
        send(&mut self.w, h, payload);
    }

    /// Answers a request that went well, as its only answer.
    pub fn ok(&mut self, ok: Value, seq: u64, payload: &[u8]) {
        self.answer(json!({"ok": ok, "done": true, "seq": seq}), payload);
    }

    /// Writes an answer's envelope as it is.
    pub fn answer(&mut self, mut h: Value, payload: &[u8]) {
        use std::io::Write as _;
        if !payload.is_empty() {
            h["len"] = json!(payload.len());
        }
        let mut b = serde_json::to_vec(&h).unwrap();
        b.push(b'\n');
        b.extend_from_slice(payload);
        // The agent may have gone meanwhile, which the test then sees.
        let _ = self.w.write_all(&b);
    }

    /// One of several answers: a part, its bytes, or what done ends.
    pub fn more(&mut self, ok: Value, payload: &[u8]) {
        self.answer(json!({"ok": ok}), payload);
    }

    /// Answers paste_media with text and the parts: each with its bytes, a
    /// folder with none.
    pub fn give(&mut self, text: &str, parts: &[(Value, &[u8])]) {
        self.more(json!({"kind": "media"}), text.as_bytes());
        for (part, data) in parts {
            self.more(json!({"part": part}), b"");
            for piece in data.chunks(1 << 20) {
                self.more(json!({}), piece);
            }
        }
        self.ok(json!({}), 0, b"");
    }

    /// The parts that follow a copied_media request: each with its bytes.
    pub fn take(&mut self) -> Vec<(Value, Vec<u8>)> {
        let mut parts: Vec<(Value, Vec<u8>)> = Vec::new();
        loop {
            let m = self.read().expect("the parts end with a done one");
            match m.s("op") {
                "part" if m.done() => return parts,
                "part" => parts.push((m.h["part"].clone(), Vec::new())),
                "data" => parts.last_mut().expect("bytes before a part").1.extend(m.payload),
                op => panic!("{op} among the parts: {:?}", m.h),
            }
        }
    }

    /// Ends the connection, as a service that stops does.
    pub fn close(self) {
        let _ = self.w.shutdown(Shutdown::Both);
    }

    /// Has the agent put a text in and returns its answer.
    pub fn inject(&mut self, h: Value, text: &str) -> Msg {
        let mut req = h;
        req["op"] = json!("inject");
        self.send(&req, text.as_bytes());
        let m = self.expect("injected");
        assert_eq!(m.h["seq"], req["seq"], "{:?}", m.h);
        m
    }

    /// Waits until the agent is done with what was sent: it takes one
    /// request after the other, and answers this one, which it refuses for
    /// want of the user's consent.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    pub fn settled(&mut self) {
        let m = self.inject(json!({"seq": u32::MAX, "method": "paste", "enter": true}), "");
        assert_eq!(m.h["refused"], true, "{:?}", m.h);
    }
}
