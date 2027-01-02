// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app API on the service's sockets (docs/api.md, "The engine in the
//! service"). A connection whose first byte is zero speaks the API's
//! frames, a length of 4 bytes, big endian, and an encoded `Request`, each
//! answered with a frame holding the `Response`; `events.subscribe` turns
//! its connection into a stream of `Event` frames. An operation that changes
//! something passes the same gate as the JSON request of its kind
//! (docs/core-api.md, "The control socket's operations"): on the control
//! socket one that changes the group needs the person at the screen to
//! confirm it (confirm.rs), with what `Request.auth` carries. The engine
//! answers what is about the group and its clipboard; the rest runs as the
//! JSON request.

use std::io::{Read, Write};

use cbb_api::v1::{self as api, event::Event as E, process_answer::Answer as Answers};
use cbb_api::v1::{request::Op, response::Result as R};
use cbb_core::bytes::{b64, hex};
use cbb_engine::error::{self, Details};
use cbb_engine::json::{At, Kind as K, core_error, json_answer, put, text};
use cbb_engine::{Answer, Dispatcher, Engine};
use prost::Message as _;
use serde_json::{Value, json};

use super::processes::{self, Found};
use super::*;
use crate::control::EngineError;

/// The first byte of an API frame: a frame is at most FRAME_MAX bytes, so
/// its length's first byte is zero, which no JSON header begins with.
pub(super) const FRAME_MARK: u8 = 0;

/// The largest frame: a copy of 1 MiB with room for its message.
const FRAME_MAX: usize = (1 << 20) + (64 << 10);

/// Events that wait for a slow subscriber; more are dropped.
const EVENTS_QUEUE: usize = 256;

type Ans<T> = std::result::Result<T, api::Error>;

/// A program that hears the events.
struct Subscriber {
    /// Its user.
    who: Option<peer::Who>,
    tx: mpsc::SyncSender<api::Event>,
    /// The files on their way that it knows of.
    moving: Vec<api::FilesMoving>,
}

/// The API's side of the service: the app's state and who gets its events.
#[derive(Default)]
pub(super) struct Api {
    subscribers: Mutex<Vec<Subscriber>>,
    /// The app's state (docs/api.md, "The app's state"), one for every
    /// client, from the first that asks for it.
    keeper: std::sync::OnceLock<Arc<cbb_engine::state::Keeper>>,
}

impl Api {
    /// Subscribes a program of `who`, which hears `first` before all else, and can
    /// ask for the files `moving`.
    pub(super) fn subscribe(
        &self,
        who: Option<peer::Who>,
        first: Option<E>,
        moving: Vec<api::FilesMoving>,
    ) -> mpsc::Receiver<api::Event> {
        let (tx, rx) = mpsc::sync_channel(EVENTS_QUEUE);
        // The queue is empty, so it takes the first one.
        first.into_iter().for_each(|e| drop(tx.try_send(api::Event { event: Some(e) })));
        self.subscribers.lock().unwrap().push(Subscriber { who, tx, moving });
        rx
    }

    /// Sends e to every subscriber, and tells the app's state to look again;
    /// a subscriber that left is dropped.
    pub(super) fn emit(&self, e: E) {
        if !matches!(e, E::StateChanged(_) | E::ClipArrived(_) | E::EngineLog(_) | E::Process(_))
            && let Some(k) = self.keeper.get()
        {
            k.poke();
        }
        self.send(e, |_| true);
    }

    /// Sends e to the subscribers of the user `owner` alone.
    pub(super) fn emit_to(&self, owner: Option<peer::Who>, e: E) {
        self.send(e, |who| matches!((owner, who), (Some(a), Some(b)) if peer::same_user(a, b)));
    }

    /// Tells each subscriber which files are on their way, as `of` gives them for its
    /// user. One for whom nothing changed hears nothing: that others send
    /// something is not for it.
    pub(super) fn moving(&self, of: impl Fn(Option<peer::Who>) -> Vec<api::FilesMoving>) {
        self.subscribers.lock().unwrap().retain_mut(|s| {
            let moving = of(s.who);
            if moving == s.moving {
                return true;
            }
            let e = E::ClipFilesMoving(api::ClipFilesMoving { moving: moving.clone() });
            match s.tx.try_send(api::Event { event: Some(e) }) {
                Ok(()) => s.moving = moving,
                Err(mpsc::TrySendError::Full(_)) => {}
                Err(mpsc::TrySendError::Disconnected(_)) => return false,
            }
            true
        });
    }

    fn send(&self, e: E, hears: impl Fn(Option<peer::Who>) -> bool) {
        let ev = api::Event { event: Some(e) };
        self.subscribers.lock().unwrap().retain(|s| {
            !hears(s.who) || !matches!(s.tx.try_send(ev.clone()), Err(mpsc::TrySendError::Disconnected(_)))
        });
    }
}

/// Reads one frame; None when the connection ended before one began.
/// `first` is the frame's first byte when it was read already.
fn read_frame(r: &mut impl Read, first: Option<u8>) -> std::io::Result<Option<Vec<u8>>> {
    let mut len = [0u8; 4];
    match first {
        Some(b) => len[0] = b,
        None => {
            if r.read(&mut len[..1])? == 0 {
                return Ok(None);
            }
        }
    }
    r.read_exact(&mut len[1..])?;
    let n = u32::from_be_bytes(len) as usize;
    if n == 0 || n > FRAME_MAX {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("a frame of {n} bytes")));
    }
    let mut buf = Vec::new();
    r.take(n as u64).read_to_end(&mut buf)?;
    if buf.len() != n {
        return Err(std::io::ErrorKind::UnexpectedEof.into());
    }
    Ok(Some(buf))
}

fn write_frame(w: &mut impl Write, b: &[u8]) -> std::io::Result<()> {
    let n = u32::try_from(b.len()).ok().filter(|&n| n as usize <= FRAME_MAX);
    let n = n.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "a frame too large"))?;
    w.write_all(&n.to_be_bytes())?;
    w.write_all(b)?;
    w.flush()
}

/// Who sent the request on a connection: what the gate checks.
struct Caller {
    /// The connection, which confirming checks; none for the service's own
    /// reads.
    out: Option<UnixStream>,
    admin: bool,
    accepted: u64,
    auth: String,
}

impl Caller {
    /// The same caller for the reverse of an action it cancels, which may
    /// go after its request was answered.
    fn clone_for_reverse(&self) -> Caller {
        Caller {
            out: self.out.as_ref().and_then(|o| o.try_clone().ok()),
            admin: self.admin,
            accepted: self.accepted,
            auth: self.auth.clone(),
        }
    }
}

/// Serves the API on a connection whose first byte, FRAME_MARK, was read.
pub(super) fn serve(svc: &Arc<Service>, conn: UnixStream, out: UnixStream, admin: bool, accepted: u64) {
    serve_checked(svc, conn, out, admin, accepted, crate::clients::check)
}

/// Serves a connection whose program `check` takes; any other gets one
/// answer, `api/client`, and the connection closes.
fn serve_checked(
    svc: &Arc<Service>,
    mut conn: UnixStream,
    mut out: UnixStream,
    admin: bool,
    accepted: u64,
    check: impl Fn(&UnixStream) -> Result<(), String>,
) {
    let mut first = Some(FRAME_MARK);
    let log: cbb_engine::Log = {
        let l = svc.log.clone();
        Arc::new(move |s: &str| l(&format!("cbb: api: {s}")))
    };
    if let Err(why) = check(&out) {
        let id = match read_frame(&mut conn, first.take()) {
            Ok(Some(f)) => api::Request::decode(f.as_slice()).map(|r| r.id).unwrap_or(0),
            _ => return,
        };
        let err = cbb_engine::error::refused("api/client", "Only CBB's own programs may talk to the service.")
            .details(why.clone());
        log(&cbb_core::said!("request {id}: api/client (REFUSED): {}\n  details: {why}", err.message));
        let answer = api::Response { id, result: Some(R::Error(err)) };
        let _ = write_frame(&mut out, &answer.encode_to_vec());
        return;
    }
    let mode = cbb_engine::error_mode(api::ErrorMode::Unspecified);
    loop {
        let frame = match read_frame(&mut conn, first.take()) {
            Ok(Some(f)) => f,
            Ok(None) => return,
            Err(e) => {
                (svc.log)(&cbb_core::said!("cbb: api: a frame that does not read: {e}"));
                return;
            }
        };
        let Ok(caller_out) = out.try_clone() else { return };
        let request = api::Request::decode(frame.as_slice());
        let auth = request.as_ref().map(|r| r.auth.clone()).unwrap_or_default();
        let caller = Caller { out: Some(caller_out), admin, accepted, auth };
        let engine = Arc::new(Conn { svc: svc.clone(), caller });
        let d = Dispatcher::new(engine, mode, log.clone());
        let subscribe = matches!(&request, Ok(api::Request { op: Some(Op::EventsSubscribe(_)), .. }));
        // Subscribed before the answer goes, so that no event falls between.
        let events = subscribe.then(|| svc.subscribe(peer::uid(&out)));
        let answer = match request {
            Ok(r) => d.call(r),
            Err(_) => match api::Response::decode(d.call_bytes(&frame).as_slice()) {
                Ok(a) => a,
                Err(_) => return,
            },
        };
        let done = matches!(answer.result, Some(R::Done(_)));
        if write_frame(&mut out, &answer.encode_to_vec()).is_err() {
            return;
        }
        if let Some(rx) = events.filter(|_| done) {
            stream_events(conn, out, rx);
            return;
        }
    }
}

/// Sends the events to a subscriber until it hangs up.
fn stream_events(conn: UnixStream, mut out: UnixStream, rx: mpsc::Receiver<api::Event>) {
    let hung = Arc::new(AtomicBool::new(false));
    {
        let hung = hung.clone();
        let mut conn = conn;
        let _ = conn.set_read_timeout(None);
        std::thread::spawn(move || {
            let mut buf = [0u8; 256];
            while matches!(conn.read(&mut buf), Ok(n) if n > 0) {}
            hung.store(true, Ordering::SeqCst);
        });
    }
    while !hung.load(Ordering::SeqCst) && !STOP.load(Ordering::SeqCst) {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(e) => {
                if write_frame(&mut out, &e.encode_to_vec()).is_err() {
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// The engine of one connection: the service, and who asks.
struct Conn {
    svc: Arc<Service>,
    caller: Caller,
}

/// A request of the JSON table: its op and args (docs/core-api.md).
fn header(op: &str, args: Value) -> Ans<Header> {
    let mut fields = match args {
        Value::Object(m) => m,
        _ => serde_json::Map::new(),
    };
    fields.insert("op".into(), json!(op));
    serde_json::from_value(Value::Object(fields)).map_err(|e| error::bug("engine/request", e.to_string()))
}

/// The service's error as the API's: the engine's own keeps its code, and
/// what came of the system's question has one of its own, since the app says
/// nothing of a question that the person closed.
fn service_error(e: &Error, kind: K) -> api::Error {
    match e.find::<EngineError>() {
        Some(e) => e.0.clone(),
        None if e.message() == crate::confirm::CANCELLED => {
            error::refused("owner/declined", "The person did not confirm it.").details(e.details())
        }
        None if e.message() == crate::confirm::UNAVAILABLE => {
            error::refused("host/authorize", "This computer cannot ask the person to confirm it.").details(e.details())
        }
        None => core_error(&json!({ "message": e.message(), "details": e.details() }), kind),
    }
}

/// An answer's header as the JSON table's `ok`.
fn ok_of(m: &Message) -> Ans<Value> {
    if !m.header.error.is_empty() {
        let details = if m.header.details.is_empty() { &m.header.detail } else { &m.header.details };
        return Err(core_error(&json!({ "message": m.header.error, "details": details }), K::Failed));
    }
    serde_json::to_value(&m.header).map_err(|e| error::bug("engine/answer", e.to_string()))
}

fn done() -> Answer {
    Ok(R::Done(api::Done {}))
}

/// Whether the engine answers `op`, about the group or its clipboard, to
/// anybody of the socket's group: it changes nothing for the group.
fn is_open(op: &Op) -> bool {
    matches!(
        op,
        Op::EventsSubscribe(_)
            | Op::ClipCurrent(_)
            | Op::ClipButton(_)
            | Op::ClipOpened(_)
            | Op::ClipTook(_)
            | Op::ClipStanding(_)
            | Op::ClipFiles(_)
            | Op::ClipFilesTook(_)
            | Op::DevicesList(_)
            | Op::DevicesView(_)
            | Op::DevicesWhy(_)
            | Op::GroupSnapshot(_)
            | Op::GroupNotices(_)
            | Op::GroupRootChangeSeen(_)
            | Op::AwayStatus(_)
            | Op::ProcessReadInvite(_)
    )
}

/// Whether the engine answers `op` once it passed the gate; the others run
/// as requests of the JSON table.
fn is_engines(op: &Op) -> bool {
    matches!(
        op,
        Op::ClipSync(_)
            | Op::DevicesArrange(_)
            | Op::DevicesDisplayName(_)
            | Op::GroupDismiss(_)
            | Op::GroupLeave(_)
            | Op::GroupLifetimes(_)
            | Op::GroupKeyLevel(_)
            | Op::RecoveryErase(_)
            | Op::MembersRemove(_)
            | Op::AdminsMake(_)
            | Op::AdminsTake(_)
            | Op::MembersKeepCopy(_)
            | Op::AdminsAlone(_)
            | Op::AdminsAskAgain(_)
            | Op::CommandSend(_)
            | Op::AwaySet(_)
            | Op::AwayServer(_)
            | Op::NetworkHome(_)
    )
}

/// The request of the JSON table that an operation is: the gate asks about
/// it, and what is this computer's own runs as it. None for an operation the
/// service does not take, or one that is open (`is_open`).
fn request_of(op: &Op) -> Ans<Option<(Header, Vec<u8>)>> {
    use api::command_send::{Command as C, paste::What};
    let dev = |d: &[u8]| hex(d);
    let need = |m: &str| error::refused("api/args", m);
    let none = Vec::new;
    Ok(Some(match op {
        Op::ClipSend(c) => {
            (header("copy", json!({ "kind": if c.secret { "secret" } else { "text" } }))?, c.text.clone().into_bytes())
        }
        Op::ClipSync(c) => {
            let mut args = json!({ "on": c.on });
            if !c.on && c.for_ms > 0 {
                put(&mut args, "for_ms", json!(c.for_ms));
            }
            (header("sync", args)?, none())
        }
        Op::DevicesArrange(_) => (header("arrange", json!({}))?, none()),
        Op::GroupDismiss(d) => (header("dismiss", json!({ "value": d.id }))?, none()),
        Op::RecoveryErase(e) => {
            let card = e.card.clone().unwrap_or_default();
            (header(control::op::RECOVERY_ERASE, json!({ "value": e.id }))?, card.pin.into_bytes())
        }
        Op::GroupLeave(l) => {
            (header(control::op::LEAVE, json!({ "close": l.close, "without_closing": l.without_closing }))?, none())
        }
        Op::GroupLifetimes(l) => {
            let ms = |v: Option<u64>| v.map_or_else(|| "-".to_string(), |ms| format!("{ms}ms"));
            (header("ttl", json!({ "value": format!("{} {}", ms(l.copy_ms), ms(l.secret_ms)) }))?, none())
        }
        Op::GroupKeyLevel(k) => {
            let level = match api::KeyLevel::try_from(k.level) {
                Ok(api::KeyLevel::KeyProven) => "proven",
                Ok(api::KeyLevel::KeyHardware) => "hardware",
                _ => return Err(need("Say whether the group requires attestation.")),
            };
            (header(control::op::KEY_LEVEL, json!({ "value": level }))?, none())
        }
        Op::MembersRemove(m) => {
            let others: Vec<_> = m.others.iter().map(|d| dev(d)).collect();
            (header("remove", json!({ "device": dev(&m.device), "leave": others }))?, none())
        }
        Op::DevicesDisplayName(d) => (header("rename", json!({ "device": dev(&d.device), "name": d.name }))?, none()),
        Op::AdminsMake(a) => (header(control::op::MAKE_ADMIN, json!({ "device": dev(&a.device) }))?, none()),
        Op::AdminsTake(a) => (header(control::op::TAKE_ADMIN, json!({ "device": dev(&a.device) }))?, none()),
        Op::AdminsAlone(a) => (header(control::op::ADMINS_ALONE, json!({ "on": a.on }))?, none()),
        Op::AdminsAskAgain(a) => (header(control::op::ASK_AGAIN, json!({ "device": dev(&a.device) }))?, none()),
        Op::MembersKeepCopy(k) => {
            (header(control::op::GROUP_COPY, json!({ "device": dev(&k.device), "on": k.on }))?, none())
        }
        Op::CommandSend(c) => {
            let d = dev(&c.device);
            match c.command.as_ref().ok_or_else(|| need("Say which command to send."))? {
                C::Mute(m) => (header("mute", json!({ "device": d, "for_ms": m.for_ms }))?, none()),
                C::Unmute(_) => (header("unmute", json!({ "device": d }))?, none()),
                C::SyncOff(_) => (header("sync", json!({ "device": d, "on": false }))?, none()),
                C::SyncOn(_) => (header("sync", json!({ "device": d, "on": true }))?, none()),
                C::PasteOff(_) => (header("paste_receive", json!({ "name": "off", "device": d }))?, none()),
                C::ActionsOff(_) => (header("actions_off", json!({ "device": d }))?, none()),
                C::AwayOff(_) => (header("away", json!({ "name": "off", "device": d }))?, none()),
                C::Action(a) => (header("action_on", json!({ "name": a.id, "device": d }))?, none()),
                C::Paste(p) => {
                    let method = if p.r#type { "type" } else { "paste" };
                    let (kind, copy, text) = match &p.what {
                        Some(What::Text(t)) => (if p.secret { "secret" } else { "text" }, String::new(), t.clone()),
                        Some(What::Copy(id)) => ("media", hex(id), String::new()),
                        None => return Err(need("Say what to paste.")),
                    };
                    let args = json!({ "device": d, "method": method, "enter": p.enter, "kind": kind, "value": copy });
                    (header("paste_on", args)?, text.into_bytes())
                }
                C::Attest(_) => return Ok(None),
            }
        }
        Op::ActionsSet(s) => {
            let a = s.action.as_ref().ok_or_else(|| need("Say which action."))?;
            let by: Vec<String> = a.by.iter().map(|d| hex(d)).collect();
            let action = json!({ "name": if a.id.is_empty() { &a.name } else { &a.id }, "on": a.on, "by": by,
                "any_key": a.any_device, "command": if a.command.is_empty() { Vec::new() } else { vec![a.command.clone()] } });
            (header("action_set", json!({ "actions": [action] }))?, none())
        }
        Op::ActionsRemove(r) => (header("action_remove", json!({ "name": r.id }))?, none()),
        Op::AwaySet(a) => {
            if a.on && !a.consent {
                return Err(error::refused("away/consent", "Agree to reach a server on the internet first."));
            }
            (header("away", json!({ "name": if a.on { "on" } else { "off" }, "consent": a.consent }))?, none())
        }
        Op::AwayServer(s) => {
            if !s.consent {
                return Err(error::refused("away/consent", "Agree to reach a server on the internet first."));
            }
            (header("away", json!({ "name": "server", "link": s.link, "consent": s.consent }))?, none())
        }
        Op::NetworkHome(_) => (header("network", json!({}))?, none()),
        Op::ComputerPasteReceive(p) => (
            header(
                "paste_receive",
                json!({ "name": if p.on { "on" } else { "off" }, "enter": p.enter, "console": p.console,
                    "no_lock_check": p.no_lock_check }),
            )?,
            none(),
        ),
        Op::ComputerKeyboard(k) => {
            use api::computer_keyboard::Op as Kb;
            match k.op.as_ref().ok_or_else(|| need("Say what the keyboard does."))? {
                Kb::Status(_) => (header("keyboard", json!({}))?, none()),
                Kb::On(s) => (
                    header(
                        "keyboard",
                        json!({ "name": "on", "keyboard": { "layout": s.layout, "rate": s.rate, "pastes": s.pastes } }),
                    )?,
                    none(),
                ),
                Kb::Off(_) => (header("keyboard", json!({ "name": "off" }))?, none()),
                Kb::Pair(_) => (header("keyboard", json!({ "name": "pair" }))?, none()),
                Kb::Type(t) => (header("keyboard", json!({ "name": "type" }))?, t.clone().into_bytes()),
            }
        }
        Op::ComputerTv(t) => {
            use api::computer_tv::Op as Tv;
            match t.op.as_ref().ok_or_else(|| need("Say what to do with the TV."))? {
                Tv::List(_) => (header("remote", json!({}))?, none()),
                Tv::Add(a) => (
                    header(
                        "remote",
                        json!({ "name": "add", "address": a.address, "value": if a.kind == "roku" { "roku" } else { "" },
                            "new_name": a.name, "consent": a.consent }),
                    )?,
                    none(),
                ),
                Tv::Code(c) => (header("remote", json!({ "name": "code", "code": c }))?, none()),
                Tv::Cancel(_) => (header("remote", json!({ "name": "cancel" }))?, none()),
                Tv::Remove(n) => (header("remote", json!({ "name": "remove", "value": n }))?, none()),
                Tv::Pastes(p) => (header("remote", json!({ "name": "pastes", "value": p.name, "on": p.on }))?, none()),
                Tv::Type(ty) => {
                    (header("remote", json!({ "name": "type", "value": ty.name }))?, ty.text.clone().into_bytes())
                }
            }
        }
        Op::HostReleaseOffer(o) => match &o.what {
            Some(api::host_release_offer::What::Release(b)) => (header("release", json!({}))?, b.clone()),
            None => return Err(need("Say which file.")),
        },
        Op::HostAdminRegisterKey(k) => {
            (header(crate::confirm::OP_REGISTER, json!({ "name": k.user, "value": b64::encode(&k.key) }))?, none())
        }
        Op::ProcessOpen(o) => {
            use api::process_open::{Kind as Pk, join::Code};
            match o.kind.as_ref().ok_or_else(|| need("Say which process to open."))? {
                Pk::AddDevice(_) => (header("pair", json!({}))?, none()),
                Pk::Join(j) => {
                    if matches!(j.code, Some(Code::Invite(_))) && !j.consent {
                        return Err(error::refused("away/consent", "Agree to reach a server on the internet first."));
                    }
                    (header("join", json!({}))?, none())
                }
                Pk::Invite(i) => (header("invite", json!({ "expires": i.expires_s }))?, none()),
                Pk::CreateGroup(c) => (
                    header(control::op::NEW, json!({ "consent": c.keys_in_file, "sealed": c.owner_key_sealed }))?,
                    none(),
                ),
                Pk::ChangeRoot(c) => (
                    header(control::op::RECOVER, json!({ "consent": c.keys_in_file, "sealed": c.owner_key_sealed }))?,
                    none(),
                ),
                Pk::AdmitRequest(a) => (header("pair", json!({ "code": a.request }))?, none()),
            }
        }
        _ => return Ok(None),
    }))
}

impl Engine for Conn {
    fn hello(&self, h: &api::EngineHello) -> api::EngineHelloResult {
        self.svc.engine().hello(h)
    }

    fn call(&self, op: Op) -> Answer {
        let keeper = self.svc.keeper();
        if let Op::IntentCancel(c) = &op {
            // The reverse goes as this caller, through the gate.
            let me = Arc::new(Conn { svc: self.svc.clone(), caller: self.caller.clone_for_reverse() });
            return keeper.cancel(&c.id, Arc::new(move |op| me.answer_op(op)));
        }
        if let Some(answer) = keeper.answer(&op) {
            return answer;
        }
        keeper.run(op, |op| self.answer_op(op))
    }
}

impl Conn {
    /// Answers an operation other than those of the app's state.
    fn answer_op(&self, op: Op) -> Answer {
        match op {
            Op::EngineStatus(_) => self.status(),
            Op::SettingsGet(_) => self.settings(None, None),
            Op::SettingsSet(s) => self.settings(s.max_copy, s.max_copy_away),
            // The text goes into this computer's clipboard too.
            Op::ClipSend(c) => {
                let kind = if c.secret { Kind::Secret } else { Kind::Text };
                Ok(R::ClipSend(api::ClipSendResult { copy: self.svc.send(c.text, kind, Via::Copy)? }))
            }
            Op::ProcessOpen(o) => self.open_process(o),
            Op::ProcessAnswer(a) => self.answer_process(a),
            Op::ProcessNext(n) => self.next_of_process(n),
            Op::ProcessClose(c) => self.close_process(&c.process),
            Op::ClipFiles(_) => match self.svc.engine().call(op)? {
                R::ClipFiles(mut f) => {
                    f.moving = self.svc.sendings.heard_by(self.who(), &f.moving);
                    Ok(R::ClipFiles(f))
                }
                _ => Err(error::bug("engine/answer", "clip.files")),
            },
            op if is_open(&op) => self.svc.engine().call(op),
            Op::ActionsList(_) => self.actions(&self.status_json()?),
            Op::HostAdminConfirm(c) => self.confirm(&c.request),
            Op::EngineBug(_) => self.bug(),
            Op::EngineBugReport(r) => {
                let e = r.error.unwrap_or_default();
                let svc = &self.svc;
                svc.bugs
                    .report(json!({
                        "kind": r.kind, "name": e.code, "message": e.message, "details": e.details,
                        "app": if r.app.is_empty() { "cbb".to_string() } else { r.app },
                        "version": super::VERSION, "build": r.build, "os": std::env::consts::OS,
                        "model": r.model, "arch": r.arch, "log": cbb_core::bug::recent(), "names": r.names,
                    }))
                    .map_err(|e| service_error(&e, K::Failed))?;
                // A report the person allowed always goes now, one the core
                // would not make again stops waiting.
                svc.bugs.start(&svc.device_names(), &*svc.log);
                self.bug()
            }
            Op::EngineBugAnswer(a) => {
                let svc = &self.svc;
                if a.allow {
                    svc.bugs.allow(a.always, &svc.device_names()).map_err(|e| service_error(&e, K::Failed))?;
                } else {
                    svc.bugs.cancel();
                }
                done()
            }
            Op::HostReleaseHeld(_) => {
                let m = self.message(header("release_held", json!({}))?, Vec::new(), K::Failed)?;
                ok_of(&m)?;
                Ok(R::HostReleaseHeld(api::HostReleaseHeldResult { file: m.payload }))
            }
            Op::HostReleaseWanted(_) => {
                let m = self.message(header("release_want", json!({}))?, Vec::new(), K::Failed)?;
                ok_of(&m)?;
                let names: Option<Vec<String>> = serde_json::from_slice(&m.payload).unwrap_or_default();
                Ok(R::HostReleaseWanted(api::HostReleaseWantedResult { names: names.unwrap_or_default() }))
            }
            Op::HostReleaseNamed(n) => {
                let req = json!({ "abi": 1, "op": "release_named", "args": { "channel": b64::encode(&n.channel) } });
                let a = json_answer(&cbb_core::api::call(req.to_string().as_bytes()), K::Refused)?;
                Ok(R::HostReleaseNamed(api::HostReleaseNamedResult { release: text(a.at("release")) }))
            }
            op => {
                let Some((mut h, payload)) = request_of(&op)? else {
                    return Err(error::unavailable("this is for the phones' apps"));
                };
                if is_engines(&op) {
                    self.gate(&mut h, &payload)?;
                    return self.during(&h, || self.svc.engine().call(op));
                }
                let a = self.run(h, payload)?;
                self.answer_of(op, &a)
            }
        }
    }
}

/// The processes, which the engine calls otherwise than the programs here do
/// (processes.rs).
impl Conn {
    fn who(&self) -> Option<peer::Who> {
        self.caller.out.as_ref().and_then(peer::uid)
    }

    fn find_process(&self, named: &str) -> Ans<Found> {
        self.svc.find_process(named, self.who())
    }

    /// What the person confirms before this program may do `op` with a process:
    /// a new one, and what lets a device in or gives a code when another program
    /// began the process. Who began it was confirmed as it did.
    fn confirms(&self, op: &Op) -> Ans<Option<(Header, Vec<u8>)>> {
        match op {
            Op::ProcessOpen(o) if !o.replaces.is_empty() && self.find_process(&o.replaces)?.own => Ok(None),
            Op::ProcessAnswer(a) => {
                let found = self.find_process(&a.process)?;
                if found.own || matches!(a.answer, None | Some(Answers::Confirm(false) | Answers::Digits(_))) {
                    return Ok(None);
                }
                // The person confirms the device that the program saw.
                let (_, asks) = found.asks.filter(|(version, _)| *version == a.version).ok_or_else(|| {
                    let m = "The question this answers has changed: answer the one shown now.";
                    error::refused("process/stale", m)
                })?;
                Ok(Some((header("pair", json!({ "name": asks.name }))?, Vec::new())))
            }
            op => request_of(op),
        }
    }

    fn open_process(&self, mut o: api::ProcessOpen) -> Answer {
        let replaces = (!o.replaces.is_empty()).then(|| self.find_process(&o.replaces)).transpose()?;
        let op = Op::ProcessOpen(o.clone());
        if let Some((mut h, payload)) = self.confirms(&op)? {
            self.gate(&mut h, &payload)?;
        }
        let Some((h, _)) = request_of(&op)? else { return Err(error::bug("engine/request", "process.open")) };
        o.replaces = replaces.map(|r| r.id).unwrap_or_default();
        let followed = processes::is_followed(o.kind.as_ref());
        let R::ProcessOpen(mut p) = self.during(&h, || self.svc.engine().call(Op::ProcessOpen(o)))? else {
            return Err(error::bug("engine/answer", "process.open"));
        };
        let named = self.svc.began(&p.process, self.who(), followed)?;
        p.state.iter_mut().for_each(|s| s.process.clone_from(&named));
        p.process = named;
        Ok(R::ProcessOpen(p))
    }

    fn answer_process(&self, mut a: api::ProcessAnswer) -> Answer {
        let found = self.find_process(&a.process)?;
        let confirmed = self.confirms(&Op::ProcessAnswer(a.clone()))?;
        // The answer that lets a new device in is a change of the group.
        let h = match confirmed {
            Some((mut h, payload)) => {
                self.gate(&mut h, &payload)?;
                h
            }
            None => header(control::op::PROCESS, json!({}))?,
        };
        self.svc.followed.asked(&found.id);
        a.process = found.id;
        self.during(&h, || self.svc.engine().call(Op::ProcessAnswer(a)))
    }

    fn next_of_process(&self, mut n: api::ProcessNext) -> Answer {
        let named = std::mem::take(&mut n.process);
        n.process = self.find_process(&named)?.id;
        self.svc.followed.asked(&n.process);
        let R::ProcessState(mut s) = self.svc.engine().call(Op::ProcessNext(n))? else {
            return Err(error::bug("engine/answer", "process.next"));
        };
        self.svc.tell_process(&s);
        s.process = named;
        Ok(R::ProcessState(s))
    }

    /// Closes the process. One that ended stays for the program that began it,
    /// which may not have heard how.
    fn close_process(&self, named: &str) -> Answer {
        let found = self.find_process(named)?;
        if !found.own && processes::ended(&self.svc.stands_at(&found.id)?) {
            return done();
        }
        self.svc.engine().call(Op::ProcessClose(api::ProcessClose { process: found.id }))
    }

    /// Runs `f`, which carries out `h`: a chip that signs it says so to the person.
    fn during<T>(&self, h: &Header, f: impl FnOnce() -> T) -> T {
        #[cfg(unix)]
        return super::chip::during(h, f);
        #[cfg(not(unix))]
        {
            let _ = h;
            f()
        }
    }

    /// The gate (Service::gate) for h, with the request's auth.
    fn gate(&self, h: &mut Header, payload: &[u8]) -> Ans<()> {
        let c = &self.caller;
        if c.admin || !control::needs_admin(h) {
            return Ok(());
        }
        let out = c.out.as_ref().ok_or_else(|| error::bug("engine/gate", "a request with no connection"))?;
        h.auth = c.auth.clone();
        let res = self.svc.gate(out, h, payload, c.admin, c.accepted);
        h.auth.clear();
        res.map_err(|e| service_error(&e, K::Refused))
    }

    /// Runs one request of the JSON table after the gate: its answer, or why
    /// not.
    fn message(&self, mut h: Header, payload: Vec<u8>, kind: K) -> Ans<Message> {
        self.gate(&mut h, &payload)?;
        let op = h.op.clone();
        self.during(&h.clone(), || self.svc.request(&Message::new(h, payload))).map_err(|e| {
            (self.svc.log)(&cbb_core::said!("cbb: api: {op}: {}", e.for_log()));
            service_error(&e, kind)
        })
    }

    /// Runs a request that changes something: its `ok`.
    fn run(&self, h: Header, payload: Vec<u8>) -> Ans<Value> {
        ok_of(&self.message(h, payload, K::Refused)?)
    }

    /// Runs a request that only reads.
    fn read(&self, op: &str) -> Ans<Value> {
        ok_of(&self.message(header(op, json!({}))?, Vec::new(), K::Failed)?)
    }

    fn status_json(&self) -> Ans<Value> {
        Ok(self.read("status")?.at("status").clone())
    }

    /// The engine's status, and what this computer has besides.
    fn status(&self) -> Answer {
        let R::EngineStatus(e) = self.svc.engine().call(Op::EngineStatus(api::EngineStatus {}))? else {
            return Err(error::bug("engine/answer", "engine.status"));
        };
        let s = self.svc.status().map_err(|e| service_error(&e, K::Failed))?;
        Ok(R::EngineStatus(api::EngineStatusResult {
            update: s.update,
            update_command: s.update_command,
            paste: s.paste.map(|p| api::ComputerPasteReceive {
                on: p.on,
                enter: p.enter,
                console: p.console,
                no_lock_check: p.no_lock_check,
            }),
            ..e
        }))
    }

    fn settings(&self, max_copy: Option<u64>, max_copy_away: Option<u64>) -> Answer {
        for (name, v) in [("max-copy", max_copy), ("max-copy-away", max_copy_away)] {
            if let Some(n) = v {
                self.run(header("config", json!({ "name": name, "value": n.to_string() }))?, Vec::new())?;
            }
        }
        let a = self.read("config")?;
        let m = a.at("status").at("media");
        let n = |v: &Value| v.as_i64().map_or(0, |n| n.max(0).unsigned_abs());
        Ok(R::Settings(api::Settings { max_copy: n(m.at("max_copy")), max_copy_away: n(m.at("max_copy_away")) }))
    }

    fn actions(&self, s: &Value) -> Answer {
        let actions = s.at("actions").as_array().cloned().unwrap_or_default();
        Ok(R::ActionsList(api::ActionsListResult { actions: actions.iter().map(action).collect() }))
    }

    /// The bug report that waits (docs/api.md, "Bug reports").
    fn bug(&self) -> Answer {
        let svc = &self.svc;
        Ok(R::EngineBug(svc.bugs.answer(&svc.device_names()).map_err(|e| service_error(&e, K::Failed))?))
    }

    /// The answer of an operation that ran as one request of the table.
    fn answer_of(&self, op: Op, a: &Value) -> Answer {
        Ok(match op {
            Op::ActionsSet(_) | Op::ActionsRemove(_) => self.actions(a.at("status"))?,
            Op::ComputerPasteReceive(_) => {
                let p = a.at("status").at("paste");
                let on = |k: &str| p.at(k).as_bool().unwrap_or(false);
                R::ComputerPasteReceive(api::ComputerPasteReceiveResult {
                    state: Some(api::ComputerPasteReceive {
                        on: on("on"),
                        enter: on("enter"),
                        console: on("console"),
                        no_lock_check: on("no_lock_check"),
                    }),
                })
            }
            Op::ComputerKeyboard(_) => {
                let k = a.at("status").at("keyboard");
                let on = |key: &str| k.at(key).as_bool().unwrap_or(false);
                R::ComputerKeyboard(api::ComputerKeyboardResult {
                    on: on("on"),
                    paired: on("paired"),
                    connected: on("connected"),
                    settings: Some(api::computer_keyboard::Settings {
                        layout: text(k.at("layout")),
                        rate: k.at("rate").as_u64().unwrap_or_default() as u32,
                        pastes: on("pastes"),
                    }),
                })
            }
            Op::ComputerTv(_) => {
                let tvs = a.at("status").at("tvs").as_array().cloned().unwrap_or_default();
                R::ComputerTv(api::ComputerTvResult {
                    tvs: tvs
                        .iter()
                        .map(|t| api::computer_tv_result::Tv {
                            name: text(t.at("name")),
                            kind: text(t.at("kind")),
                            host: text(t.at("host")),
                            pastes: t.at("pastes").as_bool().unwrap_or(false),
                            pairing: t.at("pairing").as_bool().unwrap_or(false),
                        })
                        .collect(),
                })
            }
            _ => R::Done(api::Done {}),
        })
    }

    /// How the person confirms the admin request `request` on this
    /// connection.
    fn confirm(&self, request: &[u8]) -> Answer {
        let r = api::Request::decode(request).map_err(|e| {
            error::refused("api/decode", "The request to confirm could not be read.").details(e.to_string())
        })?;
        let mut op = r.op.ok_or_else(|| error::refused("api/args", "Say which request to confirm."))?;
        // A cancel is confirmed as the reverse it sends.
        if let Op::IntentCancel(c) = &op
            && let Some(reverse) = self.svc.keeper().reverse_of(&c.id)
        {
            op = reverse;
        }
        let (mut h, payload) = match self.confirms(&op)? {
            Some(r) => r,
            None => {
                return Ok(R::HostAdminConfirm(api::HostAdminConfirmResult {
                    answer: "none".into(),
                    ..Default::default()
                }));
            }
        };
        // A chip asks for its signature itself.
        #[cfg(unix)]
        let chip = self.svc.chip_confirms(&h);
        #[cfg(not(unix))]
        let chip = false;
        if self.caller.admin || !control::needs_admin(&h) || chip {
            return Ok(R::HostAdminConfirm(api::HostAdminConfirmResult {
                answer: "none".into(),
                ..Default::default()
            }));
        }
        h.auth.clear();
        let answer = if cfg!(target_os = "macos") {
            let right = crate::confirm::system_right(&h.op);
            let prompt =
                if right == crate::confirm::right(&h.op) { crate::confirm::prompt_for(&h) } else { String::new() };
            api::HostAdminConfirmResult {
                answer: "authorize".into(),
                right,
                prompt,
                action: crate::confirm::action(&h),
                ..Default::default()
            }
        } else if cfg!(target_os = "linux") {
            api::HostAdminConfirmResult {
                answer: "process".into(),
                action: crate::confirm::action(&h),
                ..Default::default()
            }
        } else {
            let out =
                self.caller.out.as_ref().ok_or_else(|| error::bug("engine/gate", "a request with no connection"))?;
            let a = crate::confirm::answer(out, &crate::confirm::challenge_request(&h, &payload))
                .map_err(|e| service_error(&e, K::Refused))?;
            ok_of(&a)?;
            let challenge = b64::decode_str(&a.header.value).unwrap_or_default();
            api::HostAdminConfirmResult {
                answer: a.header.name.clone(),
                message: if challenge.is_empty() {
                    Vec::new()
                } else {
                    crate::confirm::hello_message(&h, &payload, &challenge)
                },
                challenge,
                action: crate::confirm::action(&h),
                ..Default::default()
            }
        };
        Ok(R::HostAdminConfirm(answer))
    }
}

/// An action of the status (`control::Action`) as the API's.
fn action(a: &Value) -> api::ActionInfo {
    let name = text(a.at("name"));
    let command: Vec<String> = a.at("command").as_array().map(|c| c.iter().map(text).collect()).unwrap_or_default();
    api::ActionInfo {
        id: name.clone(),
        preset: command.is_empty(),
        name,
        on: a.at("on").as_bool().unwrap_or(false),
        by: a
            .at("by")
            .as_array()
            .map(|b| {
                b.iter().map(|d| crate::releases::unhex(d.as_str().unwrap_or_default()).unwrap_or_default()).collect()
            })
            .unwrap_or_default(),
        any_device: a.at("any_key").as_bool().unwrap_or(false),
        command: command.join(" "),
    }
}

impl Service {
    /// The keeper of the app's state: it reads as the service itself and
    /// sends its revisions to every subscriber.
    pub(super) fn keeper(self: &Arc<Self>) -> Arc<cbb_engine::state::Keeper> {
        self.api
            .keeper
            .get_or_init(|| {
                let (reader, sender) = (Arc::downgrade(self), Arc::downgrade(self));
                let read: cbb_engine::state::Read = Arc::new(move |op| {
                    let svc = reader.upgrade().ok_or_else(|| error::unavailable("a service that stopped"))?;
                    let c = Conn { svc, caller: Caller { out: None, admin: true, accepted: 0, auth: String::new() } };
                    c.answer_op(op)
                });
                let publish: cbb_engine::Events = Arc::new(move |e: api::Event| {
                    if let (Some(svc), Some(e)) = (sender.upgrade(), e.event) {
                        svc.api.emit(e);
                    }
                });
                let keeper = cbb_engine::state::Keeper::new(read, publish, cbb_engine::state::Timing::default());
                let look = Arc::downgrade(&keeper);
                self.engine().watch(Arc::new(move || {
                    if let Some(k) = look.upgrade() {
                        k.poke();
                    }
                }));
                keeper
            })
            .clone()
    }
}

#[cfg(all(test, unix))]
pub(super) mod tests;
