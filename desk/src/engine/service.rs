// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine in the `cbb` service (docs/api.md, "The engine in the
//! service"): one connection of the control socket a request, and one for
//! the events. Files go as JSON requests, since the service opens no file
//! that a program names. Each call waits on a thread of its own, so the
//! window never does.

use std::io::{ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use prost::Message;

use super::{Away, Engine, Failure, Says, patience, reads, request, sender};
use crate::Later;
use crate::api::{self, Request, Response, error::Kind, request::Op, response::Result as R};

/// The largest frame that the service sends (docs/api.md, "Limits").
const MOST: usize = 64 << 20;

/// Where the service on this computer listens (docs/protocol.md, section 8).
pub fn default_socket() -> PathBuf {
    match std::env::var_os("CBB_SOCKET").filter(|s| !s.is_empty()) {
        Some(set) => set.into(),
        None if cfg!(target_os = "linux") && !Path::new("/etc/openwrt_release").exists() => {
            "/run/cbb/control.sock".into()
        }
        None => "/var/run/cbb/control.sock".into(),
    }
}

pub struct ServiceEngine {
    inside: Arc<Inside>,
}

struct Inside {
    socket: PathBuf,
    /// The longest pause between two tries to reach the service.
    pause: Duration,
    last: AtomicU32,
    /// The connection of the events, which the end closes.
    events: Mutex<Events>,
    ends: Condvar,
}

#[derive(Default)]
struct Events {
    over: bool,
    stream: Option<UnixStream>,
}

impl ServiceEngine {
    pub fn new(socket: PathBuf) -> ServiceEngine {
        ServiceEngine::pausing(socket, Duration::from_secs(30))
    }

    /// One that waits no longer than `pause` between two tries to reach the service.
    pub fn pausing(socket: PathBuf, pause: Duration) -> ServiceEngine {
        let inside = Inside { socket, pause, last: AtomicU32::new(0), events: Mutex::default(), ends: Condvar::new() };
        ServiceEngine { inside: Arc::new(inside) }
    }
}

impl Engine for ServiceEngine {
    fn call(&self, request: Request) -> Later<Result<Response, Failure>> {
        let (tell, told) = futures_channel::oneshot::channel();
        let inside = self.inside.clone();
        std::thread::spawn(move || {
            // Nobody waits where the window closed meanwhile.
            let _ = tell.send(inside.call(request));
        });
        Box::pin(
            async move { told.await.unwrap_or_else(|_| Err(Failure::other_answer("the thread of the call ended"))) },
        )
    }

    fn start(&self, says: Box<dyn Fn(Says) + Send + Sync>) {
        let inside = self.inside.clone();
        std::thread::spawn(move || inside.listen(&says));
    }
}

impl Drop for ServiceEngine {
    fn drop(&mut self) {
        let mut events = self.inside.events.lock().unwrap_or_else(PoisonError::into_inner);
        events.over = true;
        if let Some(stream) = &events.stream {
            let _ = stream.shutdown(Shutdown::Both);
        }
        self.inside.ends.notify_all();
    }
}

impl Inside {
    fn call(&self, mut r: Request) -> Result<Response, Failure> {
        let op = match r.op.take() {
            Some(Op::ClipSendMedia(files)) => {
                sender::send(connect(&self.socket)?, &files)?;
                return Ok(Response {
                    result: Some(R::ClipSendMedia(api::ClipSendMediaResult::default())),
                    ..Default::default()
                });
            }
            Some(op) => op,
            None => return Err(Failure::other_answer("a request without an operation")),
        };
        let only_reads = reads(&op);
        r.op = Some(op);
        if !only_reads {
            r.auth = self.confirm(&r)?;
        }
        match self.exchange(r) {
            // The question of the security chip or of polkit, which the service asks.
            Err(Failure::Engine(e)) if e.code == "owner/declined" => Err(Failure::Cancelled),
            other => other,
        }
    }

    /// What goes into `Request.auth`, so that the service can ask the person
    /// (`host.admin.confirm`): here the process, which polkit asks about.
    fn confirm(&self, r: &Request) -> Result<String, Failure> {
        let confirm = api::HostAdminConfirm { request: r.encode_to_vec() };
        let answer = self.exchange(request(Op::HostAdminConfirm(confirm)))?;
        let Some(R::HostAdminConfirm(how)) = answer.result else {
            return Err(Failure::other_answer("host.admin.confirm"));
        };
        match how.answer.as_str() {
            "none" | "kept" => Ok(String::new()),
            "process" => started().map_err(|e| {
                Failure::new(
                    "host/authorize",
                    Kind::Failed,
                    "The process of the app is unknown.",
                    format!("/proc/self/stat: {e}"),
                )
            }),
            other => {
                let details = format!("the service asks for a way of confirming that this system has not: {other}");
                Err(Failure::new(
                    "host/authorize",
                    Kind::Failed,
                    "This computer cannot ask the person to confirm it.",
                    details,
                ))
            }
        }
    }

    /// One request and its answer.
    fn exchange(&self, mut r: Request) -> Result<Response, Failure> {
        r.api = cbb_api::API;
        r.id = u64::from(self.last.fetch_add(1, Relaxed)) + 1;
        let most = r.op.as_ref().and_then(patience);
        let mut stream = connect(&self.socket)?;
        let went = stream.set_read_timeout(most).and_then(|()| stream.set_write_timeout(most)).and_then(|()| {
            write_frame(&mut stream, &r.encode_to_vec())?;
            read_frame(&mut stream)
        });
        answer(went.map_err(broken)?)
    }

    /// The events, on a connection that begins again after the service went:
    /// after a second, and less often while it stays away.
    fn listen(&self, says: &(dyn Fn(Says) + Send + Sync)) {
        let first = Duration::from_secs(1).min(self.pause);
        let mut pause = first;
        loop {
            let why = self.hear(says, || pause = first);
            let events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
            if events.over {
                return;
            }
            drop(events);
            says(Says::Gone(why));
            let events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
            let (events, _) =
                self.ends.wait_timeout_while(events, pause, |e| !e.over).unwrap_or_else(PoisonError::into_inner);
            if events.over {
                return;
            }
            pause = (pause * 2).min(self.pause);
        }
    }

    /// Hands on the events of one connection, and says why it ended; nothing
    /// when the service closed it.
    fn hear(&self, says: &(dyn Fn(Says) + Send + Sync), mut began: impl FnMut()) -> Option<Failure> {
        let mut stream = match connect(&self.socket) {
            Ok(stream) => stream,
            Err(e) => return Some(e),
        };
        {
            let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
            if events.over {
                return None;
            }
            events.stream = stream.try_clone().ok();
        }
        let r = Request {
            id: u64::from(self.last.fetch_add(1, Relaxed)) + 1,
            ..request(Op::EventsSubscribe(api::EventsSubscribe::default()))
        };
        let first = write_frame(&mut stream, &r.encode_to_vec()).and_then(|()| read_frame(&mut stream));
        if let Err(e) = first.map_err(broken).and_then(answer) {
            return Some(e);
        }
        began();
        says(Says::Back);
        loop {
            match read_frame(&mut stream) {
                Ok(None) => return None,
                Ok(Some(frame)) => match api::Event::decode(&frame[..]) {
                    Ok(event) => says(Says::Came(Box::new(event))),
                    Err(e) => return Some(Failure::Away(Away::Broken, format!("an event that does not read: {e}"))),
                },
                Err(e) => return Some(broken(e)),
            }
        }
    }
}

fn broken(e: std::io::Error) -> Failure {
    let why = match e.kind() {
        ErrorKind::WouldBlock | ErrorKind::TimedOut => "no answer in time".to_owned(),
        _ => e.to_string(),
    };
    Failure::Away(Away::Broken, why)
}

fn answer(frame: Option<Vec<u8>>) -> Result<Response, Failure> {
    let Some(frame) = frame else {
        return Err(Failure::Away(Away::Broken, "the service closed the connection".into()));
    };
    let answer = Response::decode(&frame[..])
        .map_err(|e| Failure::Away(Away::Broken, format!("an answer that does not read: {e}")))?;
    match answer.result {
        Some(R::Error(e)) => Err(Failure::Engine(e)),
        _ => Ok(answer),
    }
}

fn connect(socket: &Path) -> Result<UnixStream, Failure> {
    UnixStream::connect(socket).map_err(|e| away(socket, &e))
}

fn away(socket: &Path, e: &std::io::Error) -> Failure {
    let why = if e.kind() == ErrorKind::PermissionDenied { Away::Denied } else { Away::NotRunning };
    Failure::Away(why, format!("{}: {e}", socket.display()))
}

fn write_frame(to: &mut impl Write, bytes: &[u8]) -> std::io::Result<()> {
    let length =
        u32::try_from(bytes.len()).map_err(|_| std::io::Error::new(ErrorKind::InvalidInput, "a request too large"))?;
    let mut frame = Vec::with_capacity(bytes.len() + 4);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(bytes);
    to.write_all(&frame)
}

/// One frame; nothing when the connection ended before one began.
fn read_frame(from: &mut impl Read) -> std::io::Result<Option<Vec<u8>>> {
    let mut length = [0; 4];
    loop {
        match from.read(&mut length[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    from.read_exact(&mut length[1..])?;
    let length = u32::from_be_bytes(length) as usize;
    if length == 0 || length > MOST {
        return Err(std::io::Error::new(ErrorKind::InvalidData, format!("a frame of {length} bytes")));
    }
    let mut frame = Vec::new();
    from.take(length as u64).read_to_end(&mut frame)?;
    if frame.len() == length { Ok(Some(frame)) } else { Err(ErrorKind::UnexpectedEof.into()) }
}

/// When this process started, in the clock's ticks after the boot: with the
/// number of the process it names one process for good.
fn started() -> std::io::Result<String> {
    let stat = std::fs::read_to_string("/proc/self/stat")?;
    // The name of the program, in brackets, may hold anything.
    let fields = stat.rsplit_once(')').map_or("", |(_, after)| after);
    fields
        .split_whitespace()
        .nth(19)
        .map(str::to_owned)
        .ok_or_else(|| std::io::Error::new(ErrorKind::InvalidData, "no start time"))
}

#[cfg(test)]
pub(super) mod tests;
