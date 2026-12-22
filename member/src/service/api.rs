// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app API on the service's sockets (docs/api.md, "The engine in the
//! service"): the engine on the core 0.6 in the service. A connection whose
//! first byte is zero speaks the API's frames, a length of 4 bytes, big
//! endian, and an encoded `Request`, each answered with a frame holding the
//! `Response`; `events.subscribe` turns its connection into a stream of
//! `Event` frames. Each operation runs as the JSON request of the same
//! socket (docs/core-api.md, "The control socket's operations"), through the same
//! gate: on the control socket an operation that changes the group needs
//! the person at the screen to confirm it (confirm.rs), with what
//! `Request.auth` carries. Images and files go between a computer's
//! clipboard and the group through cbb-helper, not through the API.

use std::collections::BTreeMap;
use std::io::{PipeReader, PipeWriter, Read, Write};
use std::sync::Condvar;

use cbb_api::v1::{self as api, event::Event as E, process_state as ps, process_state::State as Ps};
use cbb_api::v1::{request::Op, response::Result as R};
use cbb_core::bytes::{b64, hex};
use cbb_engine::error::{self, Details};
use cbb_engine::v06::{At, convert, core_error, json_answer, put};
use cbb_engine::{Answer, Dispatcher, capability};
use prost::Message as _;
use serde_json::{Value, json};

use super::*;
use cbb_engine::v06::Kind as K;

/// The first byte of an API frame: a frame is at most FRAME_MAX bytes, so
/// its length's first byte is zero, which no JSON header begins with.
pub(super) const FRAME_MARK: u8 = 0;

/// The largest frame: a copy of 1 MiB with room for its message.
const FRAME_MAX: usize = (1 << 20) + (64 << 10);

/// Events that wait for a slow subscriber; more are dropped.
const EVENTS_QUEUE: usize = 256;

/// How long process.next waits at most.
const NEXT_WAIT_MAX: Duration = Duration::from_secs(60);

type Ans<T> = std::result::Result<T, api::Error>;

/// The user at the other end of a connection, whose processes are its
/// own: none when the system does not say.
type Owner = Option<crate::peer::Who>;

/// The API's side of the service: its processes and who gets its events.
#[derive(Default)]
pub(super) struct Api {
    subscribers: Mutex<Vec<(Owner, mpsc::SyncSender<api::Event>)>>,
    procs: Mutex<BTreeMap<String, Arc<Proc>>>,
    /// The app's state (docs/api.md, "The app's state"), one for every
    /// client, from the first that asks for it.
    keeper: std::sync::OnceLock<Arc<cbb_engine::state::Keeper>>,
}

impl Api {
    fn subscribe(&self, owner: Owner) -> mpsc::Receiver<api::Event> {
        let (tx, rx) = mpsc::sync_channel(EVENTS_QUEUE);
        self.subscribers.lock().unwrap().push((owner, tx));
        rx
    }

    /// The process `name` when `owner` opened it; another user's process is
    /// as unknown as one that is not open.
    fn process(&self, name: &str, owner: Owner) -> Ans<Arc<Proc>> {
        let p = self.procs.lock().unwrap().get(name).filter(|p| p.owner == owner).cloned();
        p.ok_or_else(|| error::refused("process/unknown", "That process is not open."))
    }

    fn listened(&self) -> bool {
        !self.subscribers.lock().unwrap().is_empty()
    }

    /// Sends e to every subscriber; a subscriber that left is dropped.
    pub(super) fn emit(&self, e: E) {
        self.emit_to(None, e);
    }

    /// Tells the app's state to look again.
    pub(super) fn poke(&self) {
        if let Some(k) = self.keeper.get() {
            k.poke();
        }
    }

    /// Sends e to the subscribers of `only`'s user, or to every subscriber
    /// for none; a subscriber that left is dropped.
    fn emit_to(&self, only: Option<Owner>, e: E) {
        if !matches!(e, E::StateChanged(_) | E::ClipArrived(_) | E::EngineLog(_) | E::Process(_)) {
            self.poke();
        }
        let ev = api::Event { event: Some(e) };
        self.subscribers.lock().unwrap().retain(|(owner, tx)| {
            if only.is_some_and(|o| o != *owner) {
                return true;
            }
            !matches!(tx.try_send(ev.clone()), Err(mpsc::TrySendError::Disconnected(_)))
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
    /// The user who asks, who owns the processes it opens.
    owner: Owner,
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
            owner: self.owner,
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
    let owner = crate::peer::uid(&out);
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
        let caller = Caller { out: Some(caller_out), admin, accepted, auth, owner };
        let engine = Arc::new(Conn { svc: svc.clone(), caller });
        let d = Dispatcher::new(engine, mode, log.clone());
        let subscribe = matches!(&request, Ok(api::Request { op: Some(Op::EventsSubscribe(_)), .. }));
        // Subscribed before the answer goes, so that no event falls between.
        let events = subscribe.then(|| svc.api.subscribe(owner));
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

/// The service's error as the API's.
fn service_error(e: &Error, kind: K) -> api::Error {
    core_error(&json!({ "message": e.message(), "details": e.details() }), kind)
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

fn wall_ms() -> u64 {
    convert::wall_ms()
}

/// The control requests an API operation runs as one request of the JSON
/// table, which the gate checks: the operation's header and payload.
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
        Op::DevicesArrange(a) => (header("arrange", json!({ "arrange": convert::arrange(a.clone())? }))?, none()),
        Op::GroupDismiss(d) => (header("dismiss", json!({ "value": d.id }))?, none()),
        Op::GroupLeave(l) => (header(control::op::LEAVE, json!({ "force": l.remove_all }))?, none()),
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
        Op::MembersRemove(m) => (header("remove", json!({ "device": dev(&m.device) }))?, none()),
        // With the core 0.6 the name another device is shown by is the one
        // its record carries, which the root or an admin rewrites.
        Op::DevicesDisplayName(d) => {
            if d.name.is_empty() {
                return Err(need("With the core 0.6 a device keeps a name."));
            }
            (header("rename", json!({ "device": dev(&d.device), "name": d.name }))?, none())
        }
        Op::AdminsMake(a) => (header(control::op::MAKE_ADMIN, json!({ "device": dev(&a.device) }))?, none()),
        Op::AdminsTake(a) => (header(control::op::TAKE_ADMIN, json!({ "device": dev(&a.device) }))?, none()),
        Op::AdminsFreeze(a) => (header("freeze", json!({ "device": dev(&a.device) }))?, none()),
        Op::AdminsThaw(a) => (header("thaw", json!({ "device": dev(&a.device) }))?, none()),
        Op::AdminsResolve(_) => (header("resolve", json!({}))?, none()),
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
                    let (kind, text) = match &p.what {
                        Some(What::Text(t)) => (if p.secret { "secret" } else { "text" }, t.clone()),
                        Some(What::Copy(_)) => ("media", String::new()),
                        None => return Err(need("Say what to paste.")),
                    };
                    let args = json!({ "device": d, "method": method, "enter": p.enter, "kind": kind });
                    (header("paste_on", args)?, text.into_bytes())
                }
                C::Attest(_) | C::Relay(_) => return Ok(None),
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
        Op::AwayRelays(r) => {
            if !r.relays.is_empty() && !r.consent {
                return Err(error::refused("away/consent", "Agree to reach a server on the internet first."));
            }
            (header("away", json!({ "name": "relay", "relays": r.relays, "consent": r.consent }))?, none())
        }
        Op::AwayHubs(h) => {
            let hubs: Vec<String> = h.hubs.iter().map(|d| hex(d)).collect();
            (header("hubs", json!({ "hubs": hubs }))?, none())
        }
        Op::AwayServe(a) => {
            // A hub with no address of its own and no forwarder named is
            // reached through the project's forwarder, as cbb global hub and
            // a phone's "Make hub" have it.
            let mut a = a.clone();
            if a.on && a.addrs.is_empty() && a.forwarder.is_empty() && a.forwarder_key.is_empty() && !a.keep {
                a.forwarder = "default".into();
                a.forwarder_key = "default".into();
            }
            let mut args = json!({
                "name": if a.on { "hub" } else { "hub-off" }, "addrs": a.addrs, "port": a.port,
                "forwarder": a.forwarder, "forwarder_key": a.forwarder_key, "obfuscate_on": a.obfuscate_on,
                "obfuscate_off": a.obfuscate_off, "vless_on": a.vless_on, "vless_off": a.vless_off, "keep": a.keep, "consent": a.consent, "force": a.force,
                "forward_only": a.forward_only,
            });
            if !a.device.is_empty() {
                put(&mut args, "device", json!(dev(&a.device)));
            }
            (header("away", args)?, none())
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
        Op::ComputerHubAllow(a) => {
            (header("hub_allow", json!({ "name": a.on.map_or("", |on| if on { "on" } else { "off" }) }))?, none())
        }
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
            Some(api::host_release_offer::What::Entries(b)) => (header("entries", json!({}))?, b.clone()),
            None => return Err(need("Say which file.")),
        },
        Op::HostAdminRegisterKey(k) => {
            (header(crate::confirm::OP_REGISTER, json!({ "name": k.user, "value": b64::encode(&k.key) }))?, none())
        }
        Op::ProcessOpen(o) => {
            use api::process_open::{Kind as Pk, join::Code};
            match o.kind.as_ref().ok_or_else(|| need("Say which process to open."))? {
                // A computer has no camera: a joining device's code is
                // scanned by a phone (D-154).
                Pk::AddDevice(a) if !a.joiner.is_empty() => {
                    return Err(error::unavailable("a window for a joining device's code: a phone scans it"));
                }
                Pk::AddDevice(_) => (header("pair", json!({}))?, none()),
                Pk::Join(j) => {
                    let mut args = json!({});
                    if !j.name.is_empty() {
                        put(&mut args, "name", json!(j.name));
                    }
                    match j.code.as_ref().ok_or_else(|| need("Say the code to join with."))? {
                        Code::Digits(d) => put(&mut args, "code", json!(d)),
                        Code::OwnCode(_) => put(&mut args, "kind", json!(super::on_live::OWN_CODE)),
                        // A pairing window's link (cbb://pair?…) is read
                        // where its digits are (joining::window_of).
                        Code::Qr(q) => put(&mut args, "code", json!(q)),
                        Code::Invite(i) => {
                            if !j.consent {
                                return Err(error::refused(
                                    "away/consent",
                                    "Agree to reach a server on the internet first.",
                                ));
                            }
                            put(&mut args, "invite", json!(i));
                            put(&mut args, "consent", json!(true));
                        }
                    }
                    (header("join", args)?, none())
                }
                Pk::Invite(i) => {
                    let mut args = json!({ "expires": i.expires_s });
                    if !i.hub.is_empty() {
                        put(&mut args, "device", json!(dev(&i.hub)));
                    }
                    (header("invite", args)?, none())
                }
                Pk::CreateGroup(_) => (header(control::op::NEW, json!({}))?, none()),
                // The recovery key comes as the process's answer; the
                // request then is recover with it.
                Pk::ChangeRoot(_) => (header(control::op::RECOVER, json!({}))?, none()),
                // A watch signs through its phone, never a computer's service.
                Pk::AdmitRequest(_) | Pk::WatchSign(_) => return Ok(None),
            }
        }
        _ => return Ok(None),
    }))
}

impl cbb_engine::Engine for Conn {
    fn hello(&self, _: &api::EngineHello) -> api::EngineHelloResult {
        let svc = &self.svc;
        let mut caps: Vec<String> = [
            capability::PASTE_RECEIVE,
            capability::TV_REMOTE,
            capability::ACTIONS_RUN,
            capability::RELAY_SERVE,
            capability::GROUP_CREATE,
            capability::GROUP_ADMINS,
        ]
        .map(String::from)
        .to_vec();
        if cfg!(target_os = "linux") {
            caps.push(capability::KEYBOARD_BLUETOOTH.into());
        }
        if crate::confirm::supported() {
            caps.push(capability::ADMIN_CONFIRM.into());
        }
        let in_group = svc.live().is_some();
        let role = if in_group { self.role().unwrap_or(api::engine_hello_result::Role::Member) as i32 } else { 0 };
        api::EngineHelloResult {
            core: "0.6".into(),
            place: "service".into(),
            version: VERSION.into(),
            core_version: cbb_core::api::VERSION.into(),
            capabilities: caps,
            in_group,
            role,
            ..Default::default()
        }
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
            Op::EventsSubscribe(_) => done(),
            Op::EngineStatus(_) => self.status(),
            Op::SettingsGet(_) => self.settings(None, None),
            Op::SettingsSet(s) => self.settings(s.max_copy, s.max_copy_away),
            Op::ClipCurrent(_) => self.current(),
            Op::ClipStanding(_) => Ok(R::Standing(convert::standing(&self.read("muted", json!({}))?))),
            Op::DevicesList(l) => {
                let a = self.read("devices", json!({}))?;
                let devices =
                    convert::devices(a.at("devices")).into_iter().filter(|d| l.offline || d.online || d.self_);
                Ok(R::DevicesList(api::DevicesListResult { devices: devices.collect() }))
            }
            Op::DevicesView(_) => Ok(R::DevicesView(convert::view(self.read("view", json!({}))?.at("view")))),
            Op::DevicesWhy(_) => {
                Ok(R::DevicesWhy(api::DevicesWhyResult { why: convert::whys(self.status_json()?.at("why")) }))
            }
            Op::GroupSnapshot(_) => Ok(R::GroupSnapshot(self.snapshot()?)),
            Op::GroupNotices(_) => {
                let s = self.status_json()?;
                let notices = s.at("notices").as_array().map(|n| n.iter().map(convert::notice).collect());
                Ok(R::GroupNotices(api::GroupNoticesResult { notices: notices.unwrap_or_default() }))
            }
            // The service shows no change of the main device to acknowledge:
            // a computer learns it from the group's records.
            Op::GroupRootChangeSeen(_) => done(),
            Op::ActionsList(_) => self.actions(&self.status_json()?),
            Op::AwayStatus(_) => Ok(R::Away(self.away(&self.status_json()?))),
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
            Op::HostReleaseHeld(h) => {
                let m = self
                    .message(header(if h.entries { "entries_get" } else { "release_held" }, json!({}))?, Vec::new())?;
                ok_of(&m)?;
                Ok(R::HostReleaseHeld(api::HostReleaseHeldResult { file: m.payload }))
            }
            Op::HostReleaseWanted(_) => {
                let m = self.message(header("release_want", json!({}))?, Vec::new())?;
                ok_of(&m)?;
                let names: Vec<String> = serde_json::from_slice(&m.payload).unwrap_or_default();
                Ok(R::HostReleaseWanted(api::HostReleaseWantedResult { names }))
            }
            Op::HostReleaseUpdateWay(_) => {
                let m = self.message(header("update_way", json!({}))?, Vec::new())?;
                ok_of(&m)?;
                Ok(R::HostReleaseUpdateWay(api::HostReleaseUpdateWayResult { settings: m.payload }))
            }
            Op::HostReleaseNamed(n) => {
                let req = json!({ "abi": 1, "op": "release_named", "args": { "channel": b64::encode(&n.channel) } });
                let a = json_answer(&cbb_core::api::call(req.to_string().as_bytes()), K::Refused)?;
                Ok(R::HostReleaseNamed(api::HostReleaseNamedResult { release: convert::text(a.at("release")) }))
            }
            Op::ProcessOpen(o) => self.open(o),
            Op::ProcessAnswer(a) => self.answer(a),
            Op::ProcessNext(n) => next(&self.svc, n, self.caller.owner),
            Op::ProcessReadInvite(r) => Ok(R::ProcessReadInvite(cbb_engine::v06::read_invite(&r)?)),
            Op::ProcessClose(c) => {
                let mut procs = self.svc.api.procs.lock().unwrap();
                if procs.get(&c.process).is_some_and(|p| p.owner == self.caller.owner)
                    && let Some(p) = procs.remove(&c.process)
                {
                    p.close();
                }
                done()
            }
            Op::GroupLeave(l) if !l.remove_all && self.root_with_others().is_some() => {
                let names = self.root_with_others().unwrap_or_default();
                Err(error::root_leaves(&names))
            }
            op => {
                let Some((h, payload)) = request_of(&op)? else {
                    return Err(error::unavailable("this operation in the service with the core 0.6"));
                };
                let kind = if matches!(op, Op::CommandSend(_) | Op::AwayServe(_) | Op::AwaySet(_)) {
                    K::Failed
                } else {
                    K::Refused
                };
                let a = match self.run(h, payload, kind) {
                    // The target refused: an answer with the catalogue's
                    // word, as the phones' engine gives it.
                    Err(e) if e.code.starts_with("command/") => {
                        let Op::CommandSend(c) = &op else { return Err(e) };
                        let why = e.code.trim_start_matches("command/");
                        return Ok(R::CommandSend(api::CommandSendResult {
                            device: Some(convert::device_ref(&hex(&c.device), "")),
                            status: api::CommandStatus::RefusedByTarget as i32,
                            reason: e.details,
                            why: if why == "refused" { String::new() } else { why.to_string() },
                        }));
                    }
                    r => r?,
                };
                self.answer_of(op, &a)
            }
        }
    }
}

impl Conn {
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
    fn message(&self, mut h: Header, payload: Vec<u8>) -> Ans<Message> {
        self.gate(&mut h, &payload)?;
        if let Err(detail) = self.svc.ready(&h.op) {
            return Err(core_error(&json!({ "message": BROKEN_LIVE, "details": detail }), K::Failed));
        }
        let op = h.op.clone();
        self.svc.request(&Message::new(h, payload)).map_err(|e| {
            (self.svc.log)(&cbb_core::said!("cbb: api: {op}: {}", e.for_log()));
            // A device that refused a command with a word of the catalogue:
            // the app says what to turn on there.
            match e.find::<crate::commands::Refuse>() {
                Some(r) if !r.0.is_empty() => error::command_refused(r.0, e.message()),
                _ => service_error(&e, K::Refused),
            }
        })
    }

    /// Runs a request that changes something: its `ok`, with a refusal of
    /// the service as `kind`.
    fn run(&self, h: Header, payload: Vec<u8>, kind: K) -> Ans<Value> {
        let m = self.message(h, payload).map_err(|e| {
            if kind == K::Failed && e.code == "core/refused" {
                api::Error { code: "core/failed".into(), kind: api::error::Kind::Failed as i32, ..e }
            } else {
                e
            }
        })?;
        ok_of(&m)
    }

    /// Runs a request that only reads.
    fn read(&self, op: &str, args: Value) -> Ans<Value> {
        let m = self.message(header(op, args)?, Vec::new()).map_err(|e| api::Error {
            code: if e.code == "core/refused" { "core/failed".into() } else { e.code },
            kind: if e.kind == api::error::Kind::Refused as i32 { api::error::Kind::Failed as i32 } else { e.kind },
            ..e
        })?;
        ok_of(&m)
    }

    fn status_json(&self) -> Ans<Value> {
        Ok(self.read("status", json!({}))?.at("status").clone())
    }

    /// This device's role, from the group's devices.
    fn role(&self) -> Option<api::engine_hello_result::Role> {
        use api::engine_hello_result::Role;
        let a = self.read("devices", json!({})).ok()?;
        let me = a.at("devices").as_array()?.iter().find(|d| d.at("self").as_bool() == Some(true))?.clone();
        Some(if me.at("root").as_bool() == Some(true) {
            Role::Root
        } else if me.at("admin").as_bool() == Some(true) {
            Role::Admin
        } else {
            Role::Member
        })
    }

    fn standing(s: &Value) -> api::Standing {
        let until = |v: &Value| v.as_i64().map_or(0, |ms| ms.max(0).unsigned_abs());
        api::Standing {
            sync_off: s.at("mode").as_str() == Some("own"),
            sync_off_until_ms: until(s.at("sync_until_ms")),
            muted: s.at("muted").as_bool().unwrap_or(false),
            muted_until_ms: until(s.at("muted_until_ms")),
            by: None,
        }
    }

    fn status(&self) -> Answer {
        let s = self.status_json()?;
        let me = convert::device_ref(&convert::text(s.at("device")), &self.svc.name);
        let in_group = !convert::text(s.at("group")).is_empty();
        Ok(R::EngineStatus(api::EngineStatusResult {
            device: Some(me),
            role: if in_group { self.role().map_or(0, |r| r as i32) } else { 0 },
            group: convert::text(s.at("group")),
            standing: Some(Self::standing(&s)),
            away_on: !s.at("away").is_null(),
            why: convert::whys(s.at("why")),
            update: convert::text(s.at("update")),
            update_command: convert::text(s.at("update_command")),
            bug: s.at("bug").as_bool().unwrap_or(false),
            paste: s.at("paste").as_object().map(|_| {
                let p = s.at("paste");
                let on = |k: &str| p.at(k).as_bool().unwrap_or(false);
                api::ComputerPasteReceive {
                    on: on("on"),
                    enter: on("enter"),
                    console: on("console"),
                    no_lock_check: on("no_lock_check"),
                }
            }),
            hub_allow: s.at("hub_allow").as_bool().unwrap_or(false),
        }))
    }

    /// The group as the snapshot gives it: from the status and the devices.
    fn snapshot(&self) -> Ans<api::GroupSnapshotResult> {
        use api::engine_hello_result::Role;
        use api::group_snapshot_result::Stop;
        let s = self.status_json()?;
        if convert::text(s.at("group")).is_empty() {
            return Ok(api::GroupSnapshotResult::default());
        }
        let devices = self.read("devices", json!({}))?;
        let list = devices.at("devices").as_array().cloned().unwrap_or_default();
        let root = list.iter().find(|d| d.at("root").as_bool() == Some(true));
        let level = match s.at("key_level").as_str() {
            Some("proven") => api::KeyLevel::KeyProven,
            Some("hardware") => api::KeyLevel::KeyHardware,
            _ => api::KeyLevel::Unspecified,
        };
        let ttl = |v: &Value, default: u64| v.as_u64().filter(|&ms| ms > 0).unwrap_or(default);
        Ok(api::GroupSnapshotResult {
            group: convert::text(s.at("group")),
            root: root.map(|r| convert::device_ref(&convert::text(r.at("id")), &convert::text(r.at("name")))),
            role: self.role().unwrap_or(Role::Member) as i32,
            frozen: s.at("frozen").as_bool().unwrap_or(false),
            stop: match s.at("stop").as_str() {
                Some("secrets") => Stop::Secrets,
                Some("full") => Stop::Full,
                _ => Stop::None,
            } as i32,
            update_needed: !convert::text(s.at("update")).is_empty(),
            copy_ttl_ms: ttl(s.at("ttl_ms"), 300_000),
            secret_ttl_ms: ttl(s.at("secret_ttl_ms"), 60_000),
            key_level: level as i32,
            change_arriving: s
                .at("notices")
                .as_array()
                .is_some_and(|n| n.iter().any(|n| n.at("kind").as_str() == Some("change_arriving"))),
            conflicts: conflicts(s.at("conflicts"), &list),
            ..Default::default()
        })
    }

    fn settings(&self, max_copy: Option<u64>, max_copy_away: Option<u64>) -> Answer {
        for (name, v) in [("max-copy", max_copy), ("max-copy-away", max_copy_away)] {
            if let Some(n) = v {
                self.run(header("config", json!({ "name": name, "value": n.to_string() }))?, Vec::new(), K::Refused)?;
            }
        }
        let a = self.read("config", json!({}))?;
        let m = a.at("status").at("media");
        let n = |v: &Value| v.as_i64().map_or(0, |n| n.max(0).unsigned_abs());
        Ok(R::Settings(api::Settings { max_copy: n(m.at("max_copy")), max_copy_away: n(m.at("max_copy_away")) }))
    }

    /// The group's current text, as this computer's clipboard holds it.
    fn current(&self) -> Answer {
        let m = match self.message(header("paste", json!({}))?, Vec::new()) {
            Ok(m) => m,
            Err(e) if e.message.contains("empty") => return Ok(R::ClipCurrent(api::ClipCurrentResult { copy: None })),
            Err(e) => return Err(e),
        };
        ok_of(&m)?;
        let kind = match m.header.kind.as_str() {
            "secret" => api::CopyKind::Secret,
            "media" => api::CopyKind::Media,
            _ => api::CopyKind::Text,
        };
        let copy = api::Copy {
            kind: kind as i32,
            text: String::from_utf8_lossy(&m.payload).into_owned(),
            ..Default::default()
        };
        Ok(R::ClipCurrent(api::ClipCurrentResult { copy: Some(copy) }))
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

    fn away(&self, s: &Value) -> api::Away {
        convert::away(&json!({ "away": s.at("away") }))
    }

    /// The other devices' names when this device is the group's root and
    /// the group has others, which its leave removes (`leave::others_of_root`).
    fn root_with_others(&self) -> Option<Vec<String>> {
        let live = self.svc.live()?;
        let st = live.mesh.state();
        let names: Vec<String> =
            crate::leave::others_of_root(&st, &live.mesh.device()).iter().map(|d| d.name.clone()).collect();
        (!names.is_empty()).then_some(names)
    }

    /// The answer of an operation that ran as one request of the table.
    fn answer_of(&self, op: Op, a: &Value) -> Answer {
        let named = |a: &Value| convert::device_ref("", &convert::text(a.at("name")));
        Ok(match op {
            Op::ClipSend(c) => {
                let s = self.status_json()?;
                let snap_ttl = |k: &str, d: u64| s.at(k).as_u64().filter(|&n| n > 0).unwrap_or(d);
                let copy = api::Copy {
                    origin: Some(convert::device_ref(&convert::text(s.at("device")), &self.svc.name)),
                    kind: if c.secret { api::CopyKind::Secret } else { api::CopyKind::Text } as i32,
                    text: c.text,
                    ttl_ms: if c.secret { snap_ttl("secret_ttl_ms", 60_000) } else { snap_ttl("ttl_ms", 300_000) },
                    ..Default::default()
                };
                R::ClipSend(api::ClipSendResult { copy: Some(copy) })
            }
            Op::ClipSync(_) => {
                let standing = convert::standing(a);
                self.svc.api.emit(E::ClipStanding(standing.clone()));
                R::Standing(standing)
            }
            Op::DevicesArrange(_) => R::DevicesView(convert::view(a.at("view"))),
            Op::DevicesDisplayName(_) => {
                R::DevicesDisplayName(api::DevicesDisplayNameResult { previous: convert::text(a.at("name")) })
            }
            Op::GroupLifetimes(_) => {
                let g = self.snapshot()?;
                R::GroupLifetimes(api::GroupLifetimesResult { copy_ms: g.copy_ttl_ms, secret_ms: g.secret_ttl_ms })
            }
            Op::GroupKeyLevel(_) => R::GroupKeyLevel(api::GroupKeyLevelResult {}),
            Op::MembersRemove(_) => R::MembersRemove(api::MembersRemoveResult { device: Some(named(a)) }),
            Op::AdminsMake(_) => R::AdminsMake(api::AdminsMakeResult { device: Some(named(a)) }),
            Op::AdminsTake(_) => R::AdminsTake(api::AdminsTakeResult { device: Some(named(a)) }),
            Op::AdminsFreeze(_) | Op::AdminsThaw(_) => {
                R::AdminsFreeze(api::AdminsFreezeResult { device: Some(named(a)) })
            }
            Op::AdminsResolve(_) => R::AdminsResolve(api::AdminsResolveResult {
                devices: convert::text(a.at("name"))
                    .split(',')
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .map(|n| convert::device_ref("", n))
                    .collect(),
            }),
            Op::CommandSend(c) => R::CommandSend(api::CommandSendResult {
                device: Some(convert::device_ref(&hex(&c.device), "")),
                status: api::CommandStatus::Done as i32,
                reason: String::new(),
                why: String::new(),
            }),
            Op::ActionsSet(_) | Op::ActionsRemove(_) => self.actions(a.at("status"))?,
            Op::AwaySet(_) | Op::AwayServe(_) => R::Away(self.away(&self.status_json()?)),
            Op::AwayRelays(r) => R::AwayRelays(api::AwayRelaysResult {
                relays: a.at("relays").as_array().map(|l| l.iter().map(convert::text).collect()).unwrap_or(r.relays),
            }),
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
            Op::ComputerHubAllow(_) => R::ComputerHubAllow(api::ComputerHubAllowResult {
                on: a.at("status").at("hub_allow").as_bool().unwrap_or(false),
            }),
            Op::ComputerKeyboard(_) => {
                let k = a.at("status").at("keyboard");
                let on = |key: &str| k.at(key).as_bool().unwrap_or(false);
                R::ComputerKeyboard(api::ComputerKeyboardResult {
                    on: on("on"),
                    paired: on("paired"),
                    connected: on("connected"),
                    settings: Some(api::computer_keyboard::Settings {
                        layout: convert::text(k.at("layout")),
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
                            name: convert::text(t.at("name")),
                            kind: convert::text(t.at("kind")),
                            host: convert::text(t.at("host")),
                            pastes: t.at("pastes").as_bool().unwrap_or(false),
                            pairing: t.at("pairing").as_bool().unwrap_or(false),
                        })
                        .collect(),
                })
            }
            Op::GroupLeave(_) => {
                let names =
                    |k: &str| a.at(k).as_array().map(|l| l.iter().map(convert::text).collect()).unwrap_or_default();
                R::GroupLeave(api::GroupLeaveResult { removed: names("leave"), reached: names("reached") })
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
        let (mut h, payload) = match request_of(&op)? {
            Some(r) => r,
            None => {
                return Ok(R::HostAdminConfirm(api::HostAdminConfirmResult {
                    answer: "none".into(),
                    ..Default::default()
                }));
            }
        };
        // The gate takes an admin's mute of its own device, by a user at
        // the screen, without the system's prompt.
        let own = self.caller.out.as_ref().is_some_and(|out| self.svc.own_device_op(out, &h));
        if self.caller.admin || own || !control::needs_admin(&h) {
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

    /// Opens a process: the gate first, with the request it runs.
    fn open(&self, o: api::ProcessOpen) -> Answer {
        let op = Op::ProcessOpen(o);
        let Some((mut h, payload)) = request_of(&op)? else {
            return Err(error::unavailable("join requests: they come with the cpb core"));
        };
        let Op::ProcessOpen(o) = op else { unreachable!() };
        self.gate(&mut h, &payload)?;
        if let Err(detail) = self.svc.ready(&h.op) {
            return Err(core_error(&json!({ "message": BROKEN_LIVE, "details": detail }), K::Failed));
        }
        use api::process_open::Kind as Pk;
        let (name, st) = match o.kind {
            Some(Pk::CreateGroup(_)) => {
                let m = self.svc.request(&Message::new(h, payload)).map_err(|e| service_error(&e, K::Refused))?;
                let a = ok_of(&m)?;
                let sheet: Value = serde_json::from_slice(&m.payload).unwrap_or_default();
                let lines = convert::text(sheet.at("sheet")).lines().map(str::to_string).collect();
                let device = convert::device_ref(&convert::text(a.at("status").at("device")), &self.svc.name);
                let group = convert::text(a.at("status").at("group"));
                let state = Ps::ShowRecovery(ps::ShowRecovery {
                    text: lines,
                    qr: convert::text(sheet.at("qr")),
                    modules: Vec::new(),
                });
                add(&self.svc, self.caller.owner, state, Waits::Saved, Work::Created { device, group }, None)
            }
            Some(Pk::ChangeRoot(_)) => add(
                &self.svc,
                self.caller.owner,
                Ps::NeedKey(ps::NeedKey {}),
                Waits::Key,
                Work::LeaveOut(Vec::new()),
                None,
            ),
            _ => {
                let first = match h.op.as_str() {
                    "join" if h.invite.trim().starts_with("cbb://join") => Ps::Starting(ps::Starting {}),
                    "join" => Ps::Connecting(ps::Connecting { name: String::new(), browse: None }),
                    _ => Ps::Starting(ps::Starting {}),
                };
                start_stream(&self.svc, self.caller.owner, first, Message::new(h, payload))
            }
        };
        Ok(R::ProcessOpen(api::ProcessOpenResult { process: name, state: Some(st) }))
    }

    fn answer(&self, a: api::ProcessAnswer) -> Answer {
        use api::process_answer::{Answer as A, sheet::Sheet};
        let p = self.svc.api.process(&a.process, self.caller.owner)?;
        let answer = a.answer.ok_or_else(|| error::refused("api/args", "Say the answer."))?;
        let waits = p.slot.lock().unwrap().waits;
        match (waits, answer) {
            (Waits::Confirm, A::Confirm(yes)) => {
                let device = {
                    let slot = p.slot.lock().unwrap();
                    if a.version != slot.version {
                        return Err(error::refused(
                            "process/stale",
                            "The question this answers has changed: answer the one shown now.",
                        ));
                    }
                    match &slot.work {
                        Work::Asking(d) => d.clone(),
                        _ => String::new(),
                    }
                };
                let line = json!({ "op": "answer", "args": { "consent": yes, "device": device } }).to_string();
                let mut input = p.input.lock().unwrap();
                let w = input
                    .as_mut()
                    .ok_or_else(|| error::refused("process/answer", "This process takes no answer now."))?;
                writeln!(w, "{line}").map_err(|e| {
                    error::failed("process/answer", "The answer did not reach the process.").details(e.to_string())
                })?;
                p.set(&self.svc, Ps::Connecting(ps::Connecting { name: String::new(), browse: None }), Waits::Nothing);
            }
            (Waits::Saved, A::Saved(true) | A::Skip(true)) => {
                let (device, group) = match &p.slot.lock().unwrap().work {
                    Work::Created { device, group } => (device.clone(), group.clone()),
                    _ => (api::DeviceRef::default(), String::new()),
                };
                p.set(
                    &self.svc,
                    Ps::Done(ps::Done { device: Some(device), group, ..Default::default() }),
                    Waits::Nothing,
                );
            }
            // Before the key: the devices that leave the group with the
            // change, replacing the earlier list.
            (Waits::Key, A::LeaveOut(l)) => {
                let mut slot = p.slot.lock().unwrap();
                if !matches!(slot.work, Work::LeaveOut(_)) {
                    return Err(error::refused("process/answer", "This process does not take that answer now."));
                }
                slot.work = Work::LeaveOut(l.devices.iter().map(|d| hex(d)).collect());
            }
            (Waits::Key, key @ (A::Sheet(_) | A::Card(_))) => {
                let leave = match &p.slot.lock().unwrap().work {
                    Work::LeaveOut(l) => l.clone(),
                    _ => Vec::new(),
                };
                let (mut h, payload) = match key {
                    A::Sheet(s) => match s.sheet {
                        Some(Sheet::Text(t) | Sheet::Qr(t)) => {
                            (header(control::op::RECOVER, json!({ "leave": leave }))?, t.into_bytes())
                        }
                        None => return Err(error::refused("api/args", "Give the recovery sheet.")),
                    },
                    A::Card(c) => (
                        header(control::op::RECOVER, json!({ "name": "yubikey", "leave": leave }))?,
                        c.pin.into_bytes(),
                    ),
                    _ => unreachable!(),
                };
                self.gate(&mut h, &payload)?;
                p.set(&self.svc, Ps::TouchCard(ps::TouchCard {}), Waits::Nothing);
                let state = match self
                    .svc
                    .request(&Message::new(h, payload))
                    .map_err(|e| service_error(&e, K::Refused))
                    .and_then(|m| ok_of(&m))
                {
                    Ok(_) => Ps::Done(ps::Done::default()),
                    Err(e) => failed(e, true),
                };
                let retry = matches!(&state, Ps::Failed(_));
                p.set(&self.svc, state, if retry { Waits::Key } else { Waits::Nothing });
            }
            _ => return Err(error::refused("process/answer", "This process does not take that answer now.")),
        }
        done()
    }
}

/// The status's conflicts, whose devices it names, as the API's: a name
/// one device of the group has gets its id.
fn conflicts(c: &Value, devices: &[Value]) -> Vec<api::group_snapshot_result::Conflict> {
    let id_of = |name: &str| {
        let mut same = devices.iter().filter(|d| d.at("name").as_str() == Some(name));
        match (same.next(), same.next()) {
            (Some(d), None) => convert::text(d.at("id")),
            _ => String::new(),
        }
    };
    c.as_array()
        .map(|list| {
            list.iter()
                .map(|c| api::group_snapshot_result::Conflict {
                    kind: convert::text(c.at("kind")),
                    devices: c
                        .at("devices")
                        .as_array()
                        .map(|d| {
                            d.iter()
                                .map(|n| {
                                    let name = n.as_str().unwrap_or_default();
                                    convert::device_ref(&id_of(name), name)
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// An action of the status (`control::Action`) as the API's.
fn action(a: &Value) -> api::ActionInfo {
    let name = convert::text(a.at("name"));
    let command: Vec<String> =
        a.at("command").as_array().map(|c| c.iter().map(convert::text).collect()).unwrap_or_default();
    api::ActionInfo {
        id: name.clone(),
        preset: command.is_empty(),
        name,
        on: a.at("on").as_bool().unwrap_or(false),
        by: a
            .at("by")
            .as_array()
            .map(|b| b.iter().map(|d| convert::id_bytes(d.as_str().unwrap_or_default())).collect())
            .unwrap_or_default(),
        any_device: a.at("any_key").as_bool().unwrap_or(false),
        command: command.join(" "),
    }
}

/// What a process's state waits for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Waits {
    Nothing,
    Confirm,
    Saved,
    Key,
}

enum Work {
    Nothing,
    /// An invitation asks about a device: its ID, which the answer names.
    Asking(String),
    /// A change of the main device: the devices (IDs) to leave out.
    LeaveOut(Vec<String>),
    Created {
        device: api::DeviceRef,
        group: String,
    },
}

struct Slot {
    version: u64,
    state: Ps,
    waits: Waits,
    work: Work,
}

impl Slot {
    fn ended(&self) -> bool {
        matches!(self.state, Ps::Done(_) | Ps::Closed(_)) || matches!(&self.state, Ps::Failed(f) if !f.retry)
    }
}

/// A process: its state, and the pipe to its stream's request.
struct Proc {
    name: String,
    /// The user who opened it, the only one who sees and steers it.
    owner: Owner,
    slot: Mutex<Slot>,
    changed: Condvar,
    input: Mutex<Option<PipeWriter>>,
}

impl Proc {
    /// Moves the process to state and tells the subscribers.
    fn set(&self, svc: &Service, state: Ps, waits: Waits) {
        let ev = {
            let mut slot = self.slot.lock().unwrap();
            if slot.ended() {
                return;
            }
            slot.version = slot.version.saturating_add(1);
            slot.state = state;
            slot.waits = waits;
            api::ProcessState { process: self.name.clone(), version: slot.version, state: Some(slot.state.clone()) }
        };
        self.changed.notify_all();
        svc.api.emit_to(Some(self.owner), E::Process(ev));
    }

    /// Lets go of the process: its stream's request sees the end of its
    /// input, as when cbb's client hangs up.
    fn close(&self) {
        self.input.lock().unwrap().take();
        let mut slot = self.slot.lock().unwrap();
        if !slot.ended() {
            slot.version = slot.version.saturating_add(1);
            slot.state = Ps::Closed(ps::Closed::default());
        }
        self.changed.notify_all();
    }

    fn state(&self) -> api::ProcessState {
        let slot = self.slot.lock().unwrap();
        api::ProcessState { process: self.name.clone(), version: slot.version, state: Some(slot.state.clone()) }
    }
}

fn failed(e: api::Error, retry: bool) -> Ps {
    Ps::Failed(ps::Failed { error: Some(e), retry })
}

/// A process's name: 128 random bits, which nobody guesses.
fn process_name() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("the system has no randomness");
    b.iter().fold(String::from("p"), |mut s, x| {
        s.push_str(&format!("{x:02x}"));
        s
    })
}

fn add(
    svc: &Service,
    owner: Owner,
    state: Ps,
    waits: Waits,
    work: Work,
    input: Option<PipeWriter>,
) -> (String, api::ProcessState) {
    let name = process_name();
    let p = Arc::new(Proc {
        name: name.clone(),
        owner,
        slot: Mutex::new(Slot { version: 1, state, waits, work }),
        changed: Condvar::new(),
        input: Mutex::new(input),
    });
    let st = p.state();
    svc.api.procs.lock().unwrap().insert(name.clone(), p);
    (name, st)
}

/// Runs a streaming request (pair, join, invite) on pipes, as its socket
/// would, and follows its answers as the process's states.
fn start_stream(svc: &Arc<Service>, owner: Owner, first: Ps, m: Message) -> (String, api::ProcessState) {
    let pipes = std::io::pipe().and_then(|a| std::io::pipe().map(|b| (a, b)));
    let ((req_r, req_w), (ans_r, mut ans_w)) = match pipes {
        Ok(p) => p,
        Err(e) => {
            let e = error::failed("process/start", "The process could not start.").details(e.to_string());
            return add(svc, owner, failed(e, false), Waits::Nothing, Work::Nothing, None);
        }
    };
    let (name, st) = add(svc, owner, first, Waits::Nothing, Work::Nothing, Some(req_w));
    {
        let svc = svc.clone();
        std::thread::spawn(move || {
            let op = m.header.op.clone();
            let r = control::Reader::new(req_r);
            let res = match op.as_str() {
                "pair" => svc.started(|| svc.live()).and_then(|live| svc.live_pair_window(&live, r, &mut ans_w)),
                "invite" => svc.started(|| svc.live()).and_then(|live| svc.live_invite(&live, &m, r, &mut ans_w)),
                _ => svc.live_join_read(&m, r, &mut ans_w),
            };
            if let Err(e) = res {
                (svc.log)(&cbb_core::said!("cbb: api: {op}: {}", e.for_log()));
                let _ = control::write(&mut ans_w, &control::failure(&e));
            }
        });
    }
    let p = svc.api.procs.lock().unwrap().get(&name).cloned();
    if let Some(p) = p {
        let svc = svc.clone();
        std::thread::spawn(move || follow(&svc, &p, ans_r));
    }
    (name, st)
}

/// Turns the answers of a streaming request into the process's states.
fn follow(svc: &Service, p: &Proc, ans: PipeReader) {
    let mut r = control::Reader::new(ans);
    loop {
        let m = match r.read() {
            Ok(Some(m)) => m,
            _ => {
                let e = error::failed("process/ended", "The process ended without an answer.");
                p.set(svc, failed(e, false), Waits::Nothing);
                return;
            }
        };
        let h = &m.header;
        if !h.error.is_empty() {
            let details = if h.details.is_empty() { &h.detail } else { &h.details };
            let e = core_error(&json!({ "message": h.error, "details": details }), K::Failed);
            p.set(svc, failed(e, false), Waits::Nothing);
            return;
        }
        if h.done {
            p.set(
                svc,
                Ps::Done(ps::Done { device: Some(convert::device_ref("", &h.name)), ..Default::default() }),
                Waits::Nothing,
            );
            return;
        }
        if let Some(j) = &h.joining {
            let confirm = ps::Confirm {
                name: j.name.clone(),
                os: j.os.clone(),
                fingerprint: j.fingerprint.clone(),
                accepted_by: None,
            };
            p.slot.lock().unwrap().work = Work::Asking(j.id.clone());
            p.set(svc, Ps::Confirm(confirm), Waits::Confirm);
        } else if h.refused {
            let e = core_error(&json!({ "message": "A device did not pair.", "details": h.detail }), K::Failed);
            p.set(svc, failed(e, true), Waits::Nothing);
        } else if !h.fingerprint.is_empty() {
            p.set(svc, Ps::ShowFingerprint(ps::ShowFingerprint { fingerprint: h.fingerprint.clone() }), Waits::Nothing);
        } else if h.kind == super::on_live::OWN_CODE && !h.invite.is_empty() {
            // This computer's own code (D-154), for a phone to scan.
            let expires_ms =
                wall_ms().saturating_add(u64::try_from(crate::joining::OWN_CODE_WAIT.as_millis()).unwrap_or(u64::MAX));
            p.set(
                svc,
                Ps::ShowCode(ps::ShowCode { qr: h.invite.clone(), expires_ms, ..Default::default() }),
                Waits::Nothing,
            );
        } else if !h.code.is_empty() || !h.invite.is_empty() {
            let expires_ms = wall_ms().saturating_add(u64::try_from(h.expires).unwrap_or(0).saturating_mul(1000));
            let code = if h.code.is_empty() {
                ps::ShowCode { invite: h.invite.clone(), expires_ms, ..Default::default() }
            } else {
                ps::ShowCode { qr: h.invite.clone(), digits: h.code.clone(), expires_ms, ..Default::default() }
            };
            p.set(svc, Ps::ShowCode(code), Waits::Nothing);
        }
    }
}

/// process.next: waits for a state newer than `version`.
fn next(svc: &Service, n: api::ProcessNext, owner: Owner) -> Answer {
    let p = svc.api.process(&n.process, owner)?;
    let wait = Duration::from_millis(u64::from(n.timeout_ms)).min(NEXT_WAIT_MAX);
    let until = Instant::now() + wait;
    let mut slot = p.slot.lock().unwrap();
    while slot.version <= n.version {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        slot = p.changed.wait_timeout(slot, left).unwrap().0;
    }
    drop(slot);
    Ok(R::ProcessState(p.state()))
}

impl Service {
    /// A copy from the group for the API's subscribers.
    pub(super) fn api_arrived(&self, w: &crate::live::Write) {
        if !self.api.listened() {
            return;
        }
        let media: Vec<api::MediaPart> = w
            .media
            .as_ref()
            .map(|m| {
                m.parts
                    .iter()
                    .map(|p| api::MediaPart {
                        r#type: p.kind.clone(),
                        path: p.path.clone(),
                        dir: p.dir,
                        size: u64::try_from(p.size).unwrap_or(0),
                        ..Default::default()
                    })
                    .collect()
            })
            .unwrap_or_default();
        let kind = if media.iter().any(|p| !p.path.is_empty()) {
            api::CopyKind::Files
        } else if w.media.is_some() {
            api::CopyKind::Media
        } else if w.kind == Kind::Secret {
            api::CopyKind::Secret
        } else {
            api::CopyKind::Text
        };
        self.api.emit(E::ClipArrived(api::Copy {
            id: w.id.to_vec(),
            origin: Some(convert::device_ref(&crate::roster::id_text(&w.from), "")),
            kind: kind as i32,
            text: w.text.clone(),
            media,
            ttl_ms: w.ttl.map_or(0, |t| u64::try_from(t.as_millis()).unwrap_or(u64::MAX)),
            ..Default::default()
        }));
    }

    /// The keeper of the app's state: it reads as the service itself and
    /// sends its revisions to every subscriber.
    pub(super) fn keeper(self: &Arc<Self>) -> Arc<cbb_engine::state::Keeper> {
        self.api
            .keeper
            .get_or_init(|| {
                let (reader, sender) = (Arc::downgrade(self), Arc::downgrade(self));
                let read: cbb_engine::state::Read = Arc::new(move |op| {
                    let svc = reader.upgrade().ok_or_else(|| error::unavailable("a service that stopped"))?;
                    let c = Conn {
                        svc,
                        caller: Caller { out: None, admin: true, accepted: 0, auth: String::new(), owner: None },
                    };
                    c.answer_op(op)
                });
                let publish: cbb_engine::Events = Arc::new(move |e: api::Event| {
                    if let (Some(svc), Some(e)) = (sender.upgrade(), e.event) {
                        svc.api.emit(e);
                    }
                });
                cbb_engine::state::Keeper::new(read, publish, cbb_engine::state::Timing::default())
            })
            .clone()
    }

    /// The group's records changed: the new snapshot for the subscribers,
    /// made off the records' lock.
    pub(super) fn api_records_changed(self: &Arc<Self>) {
        self.api.poke();
        if !self.api.listened() {
            return;
        }
        let svc = self.clone();
        std::thread::spawn(move || {
            let c = Conn {
                svc: svc.clone(),
                caller: Caller { out: None, admin: true, accepted: 0, auth: String::new(), owner: None },
            };
            if let Ok(g) = c.snapshot() {
                svc.api.emit(E::GroupChanged(g));
            }
        });
    }
}

#[cfg(all(test, unix))]
mod tests;
