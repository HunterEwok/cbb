// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The control socket's messages (docs/protocol.md, section 8) as plain
//! JSON, on every system.

use std::io::{BufRead, BufReader, Read, Write};
#[cfg(unix)]
pub use std::os::unix::net::UnixStream;

use serde_json::{Value, json};
#[cfg(windows)]
pub use uds::{UnixListener, UnixStream};

// The sockets that cbb itself uses there, which std does not have.
#[cfg(windows)]
#[path = "../../src/sys/uds_windows.rs"]
#[allow(dead_code, reason = "the tests use a part of it")]
mod uds;

/// One message on a control socket: its header and payload.
#[derive(Debug, Clone)]
pub struct Msg {
    pub h: Value,
    pub payload: Vec<u8>,
}

impl Msg {
    pub fn error(&self) -> &str {
        self.h["error"].as_str().unwrap_or("")
    }
    pub fn s(&self, k: &str) -> &str {
        self.h[k].as_str().unwrap_or("")
    }
    pub fn done(&self) -> bool {
        self.h["done"].as_bool().unwrap_or(false)
    }
}

/// Writes one request: the test's flat header in the envelope
/// `{"op", "args", "len", "seq"}`, a newline, the payload.
pub fn send(conn: &mut UnixStream, h: &Value, payload: &[u8]) {
    let mut args = h.as_object().cloned().unwrap_or_default();
    let mut req = serde_json::Map::new();
    if let Some(op) = args.remove("op") {
        req.insert("op".into(), op);
    }
    if let Some(seq) = args.remove("seq") {
        req.insert("seq".into(), seq);
    }
    if !payload.is_empty() {
        req.insert("len".into(), json!(payload.len()));
    }
    req.insert("args".into(), Value::Object(args));
    let mut buf = serde_json::to_vec(&Value::Object(req)).unwrap();
    buf.push(b'\n');
    buf.extend_from_slice(payload);
    conn.write_all(&buf).unwrap();
}

/// The fields an answer carries beside its `ok`.
const ANSWER_FIELDS: [&str; 7] = ["error", "detail", "details", "why", "done", "len", "seq"];

/// The flat header of a message on the wire, checking its envelope: an
/// answer is `{"ok": {...}}` or `{"error", "detail"}` with only the fields
/// beside them, and comes out with op reply; a watcher's message is
/// `{"op", "args"}`.
fn flatten(v: Value) -> Value {
    let Value::Object(mut outer) = v.clone() else { panic!("a header that is not an object: {v}") };
    let mut flat = match outer.remove("op") {
        Some(op) => {
            let mut f = match outer.remove("args") {
                Some(Value::Object(m)) => m,
                None => serde_json::Map::new(),
                Some(a) => panic!("args that are not an object: {a} in {v}"),
            };
            f.insert("op".into(), op);
            f
        }
        None => {
            let ok = outer.remove("ok");
            assert!(ok.is_some() != outer.contains_key("error"), "an answer must have either ok or error: {v}");
            let mut f = match ok {
                Some(Value::Object(m)) => m,
                None => serde_json::Map::new(),
                Some(o) => panic!("ok that is not an object: {o} in {v}"),
            };
            f.insert("op".into(), json!("reply"));
            f
        }
    };
    for (k, val) in outer {
        assert!(ANSWER_FIELDS.contains(&k.as_str()), "a field {k:?} outside the envelope's body: {v}");
        flat.insert(k, val);
    }
    Value::Object(flat)
}

/// Reads one message, None at the end of the stream.
pub fn read(r: &mut BufReader<UnixStream>) -> Option<Msg> {
    let mut line = Vec::new();
    match r.read_until(b'\n', &mut line) {
        Ok(0) | Err(_) => return None,
        Ok(_) => {}
    }
    let h: Value = serde_json::from_slice(&line).unwrap_or_else(|e| {
        panic!("the service sent a header that is not JSON ({e}): {:?}", String::from_utf8_lossy(&line))
    });
    let h = flatten(h);
    let n = h["len"].as_u64().unwrap_or(0) as usize;
    let mut payload = vec![0; n];
    r.read_exact(&mut payload).expect("the payload the header promised");
    Some(Msg { h, payload })
}
