// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way from the service to the owner key in a Mac's Secure Enclave
//! (docs/bus-owner.md, "An owner key born in the chip"). Only Swift has an open
//! way to such keys, and only a program in the person's session can ask them for
//! a finger. So `cbb agent`, which runs there, connects to the service's control
//! socket with the request [`OWNER_KEY`], and the service sends its asks down that
//! connection (service/chip.rs). The agent hands them to [`PROGRAM`], which it
//! starts when one comes, and passes the answers back.
//!
//! Both ways carry the frames of the program (apps/macos/OwnerKey): four bytes of
//! length, the most significant first, and JSON.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::control::{self, Header, Message, op::OWNER_KEY};
use crate::error::{Context, Error, Result};
use crate::sys::UnixStream;

/// The program that asks the chip, beside cbb.
pub const PROGRAM: &str = "cbb-owner-key";

/// The largest frame.
const MOST: usize = 128 << 10;
/// How often a request goes to the program. It ends by itself 30 seconds after a
/// confirmation, and one that comes at that moment was not carried out.
const TRIES: u32 = 2;
/// How long the agent waits before it connects again.
const AGAIN: Duration = Duration::from_secs(5);

type Log = Arc<dyn Fn(&str) + Send + Sync>;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Do {
    #[default]
    Make,
    Sign,
    Cancel,
}

/// What a signature is for, which the person reads.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum For {
    Create,
    Move,
    Change,
}

/// A request. The service says what a signature is for, and the agent makes the
/// `reason` of it, in the language of the session. Bytes are Base64.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Ask {
    pub id: u64,
    #[serde(rename = "do")]
    pub what: Do,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bytes: String,
    #[serde(rename = "for", skip_serializing_if = "Option::is_none")]
    pub purpose: Option<For>,
    /// What the change is, as cbb's command line puts it; empty when nobody says.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub action: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
    pub ask_again: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Done,
    Declined,
    Lost,
    Unsupported,
    #[default]
    Failed,
}

/// The answer to one request, by its `id`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Answer {
    pub id: u64,
    pub outcome: Outcome,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub public_key: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub signature: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
}

/// Why something failed, in the system's words.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Cause {
    pub r#type: String,
    pub code: i64,
    pub message: String,
}

impl std::fmt::Display for Cause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}: {}", self.r#type, self.code, self.message)
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The next frame; None at the end.
pub fn read<T: serde::de::DeserializeOwned>(r: &mut impl Read) -> std::io::Result<Option<T>> {
    let bad = |why: String| std::io::Error::new(std::io::ErrorKind::InvalidData, why);
    let mut len = [0; 4];
    if r.read(&mut len[..1])? == 0 {
        return Ok(None);
    }
    r.read_exact(&mut len[1..])?;
    let n = u32::from_be_bytes(len) as usize;
    if n > MOST {
        return Err(bad(format!("a frame of {n} bytes")));
    }
    let mut body = vec![0; n];
    r.read_exact(&mut body)?;
    serde_json::from_slice(&body).map(Some).map_err(|e| bad(e.to_string()))
}

pub fn write<T: Serialize>(w: &mut impl Write, frame: &T) -> std::io::Result<()> {
    let body = serde_json::to_vec(frame).map_err(std::io::Error::other)?;
    let len = u32::try_from(body.len()).ok().filter(|n| *n as usize <= MOST);
    let len = len.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "a frame too large"))?;
    w.write_all(&[&len.to_be_bytes(), body.as_slice()].concat())?;
    w.flush()
}

/// Where the program is, if it is beside this one.
pub fn beside() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.with_file_name(PROGRAM);
    path.is_file().then_some(path)
}

/// What the person reads after "cbb-owner-key is trying to".
fn reason(ask: &Ask) -> String {
    let text = match ask.purpose {
        Some(For::Create) => tr!("make a CBB group on this Mac"),
        Some(For::Move) => tr!("make this Mac the main device of your CBB group"),
        _ => tr!("change your CBB group"),
    };
    if ask.action.is_empty() { text.to_owned() } else { format!("{text}\n\n{}", ask.action) }
}

/// Serves the service at `socket` as long as this process runs. The service
/// refuses it where it needs no owner key of a chip.
pub fn serve(socket: &Path, log: &Log) {
    let Some(program) = beside() else { return };
    let mut said = String::new();
    loop {
        let end = connect(socket).and_then(|conn| link(conn, &program, log));
        let why = end.err().map(|e| e.for_log()).unwrap_or_default();
        if why != said && !why.is_empty() {
            log(&cbb_core::said!("cbb: the owner key in the security chip: {}", why));
        }
        said = why;
        std::thread::sleep(AGAIN);
    }
}

fn connect(socket: &Path) -> Result<UnixStream> {
    let mut conn = UnixStream::connect(socket).context(cbb_core::en!("cannot reach the service"))?;
    control::write(&mut conn, &Message::new(Header { op: OWNER_KEY.into(), ..Default::default() }, Vec::new()))?;
    Ok(conn)
}

/// Passes the asks of `conn` to the program and its answers back, until the
/// service hangs up.
fn link(conn: UnixStream, program: &Path, log: &Log) -> Result<()> {
    let mut asks = conn.try_clone().context(cbb_core::en!("cannot reach the service"))?;
    let link = Arc::new(Link {
        program: program.to_path_buf(),
        log: log.clone(),
        answers: Mutex::new(conn),
        state: Mutex::default(),
    });
    let end = loop {
        match read::<Ask>(&mut asks) {
            Ok(Some(ask)) => link.pass(ask),
            Ok(None) => break Ok(()),
            Err(e) => break Err(Error::with("the connection to the service broke", e)),
        }
    };
    link.close();
    end
}

struct Link {
    program: PathBuf,
    log: Log,
    answers: Mutex<UnixStream>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    running: Option<Running>,
    /// Which start of the program it is.
    start: u64,
    /// What waits for an answer, and how often it went to the program.
    waits: BTreeMap<u64, (Ask, u32)>,
    closed: bool,
}

struct Running {
    child: Child,
    stdin: ChildStdin,
}

impl Link {
    fn pass(self: &Arc<Self>, mut ask: Ask) {
        let mut state = lock(&self.state);
        if ask.what == Do::Cancel {
            if state.waits.contains_key(&ask.id) {
                state.send(&ask);
            }
            return;
        }
        if ask.what == Do::Sign {
            ask.reason = reason(&ask);
        }
        (ask.purpose, ask.action) = (None, String::new());
        state.waits.insert(ask.id, (ask.clone(), 1));
        if state.running.is_none() {
            self.start(&mut state);
        }
        state.send(&ask);
    }

    fn start(self: &Arc<Self>, state: &mut State) {
        let started = crate::helper::trusted(&self.program).and_then(|path| {
            let mut child = Command::new(&path)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
                .context(cbb_core::en!("cannot start {}", path.display()))?;
            match (child.stdin.take(), child.stdout.take()) {
                (Some(stdin), Some(stdout)) => Ok((Running { child, stdin }, stdout)),
                _ => Err(Error::msg(cbb_core::en!("{} started without its pipes", PROGRAM))),
            }
        });
        match started {
            Ok((running, stdout)) => {
                state.start += 1;
                state.running = Some(running);
                let (me, start) = (self.clone(), state.start);
                std::thread::spawn(move || me.hear(start, stdout));
            }
            Err(e) => {
                let why = e.for_log();
                for (id, _) in std::mem::take(&mut state.waits) {
                    self.fail(id, &why);
                }
            }
        }
    }

    /// Passes the answers on until the program ends. What it left goes to the next
    /// start of it.
    fn hear(self: &Arc<Self>, start: u64, mut stdout: ChildStdout) {
        let broke = loop {
            match read::<Answer>(&mut stdout) {
                Ok(Some(answer)) => {
                    if lock(&self.state).waits.remove(&answer.id).is_some() {
                        self.answer(&answer);
                    }
                }
                Ok(None) => break None,
                Err(e) => break Some(e.to_string()),
            }
        };
        let mut state = lock(&self.state);
        if state.closed || state.start != start {
            return;
        }
        let ended = state.running.take().map(|r| r.end());
        let why = broke.or(ended).unwrap_or_default();
        let left = std::mem::take(&mut state.waits);
        if left.is_empty() {
            return;
        }
        (self.log)(&cbb_core::said!("cbb: {PROGRAM} ended before it answered ({})", why));
        for (id, (ask, tries)) in left {
            if tries >= TRIES {
                self.fail(id, &why);
            } else {
                state.waits.insert(id, (ask, tries + 1));
            }
        }
        if !state.waits.is_empty() {
            self.start(&mut state);
            let again: Vec<Ask> = state.waits.values().map(|(ask, _)| ask.clone()).collect();
            again.iter().for_each(|ask| state.send(ask));
        }
    }

    fn fail(&self, id: u64, why: &str) {
        let cause = Cause { r#type: PROGRAM.into(), code: 0, message: why.into() };
        self.answer(&Answer { id, cause: Some(cause), ..Answer::default() });
    }

    /// A service that is gone needs no answer.
    fn answer(&self, answer: &Answer) {
        let _ = write(&mut *lock(&self.answers), answer);
    }

    /// The service is gone: the program ends, and takes its question away.
    fn close(&self) {
        let mut state = lock(&self.state);
        state.closed = true;
        let running = state.running.take();
        drop(state);
        running.map(Running::end);
    }
}

impl State {
    /// One that ended meanwhile gets it with its next start ([`Link::hear`]).
    fn send(&mut self, ask: &Ask) {
        if let Some(r) = &mut self.running {
            let _ = write(&mut r.stdin, ask);
        }
    }
}

impl Running {
    /// The end of its input tells the program to end. How it did.
    fn end(self) -> String {
        let Running { mut child, stdin } = self;
        drop(stdin);
        child.wait().map_or_else(|e| e.to_string(), |s| s.to_string())
    }
}

#[cfg(test)]
pub(crate) mod tests;
