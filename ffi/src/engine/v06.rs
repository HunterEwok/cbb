// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine inside the app on the core 0.6 (docs/api.md, "Engines"): it
//! answers the API with the phone's member of 0.6 and the pairing, joining
//! and invitation code beside it (src/member.rs, src/window.rs,
//! src/joiner.rs, src/invite.rs, src/found.rs, src/piv.rs), through the
//! same JSON requests the apps send them today, and turns their answers
//! and events into the API's messages. It changes nothing in the core or
//! the member; it goes away with the core 0.6.
//!
//! The member runs while the app's folder holds a group; before that the
//! engine answers `engine.hello` with `in_group` false and opens the
//! processes that join or create a group, and starts the member when one
//! ends in `done`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::bytes::{b64, hex};
use cbb_engine::error::{self, Details};
use cbb_engine::{Answer, Events, Log, capability};
use serde_json::{Value, json};

use super::Host;
use crate::member::Member;

mod convert;
mod process;

/// A field of a JSON object, or null: the core's answers are read without
/// indexing, which the crate forbids.
pub(super) trait At {
    fn at(&self, key: &str) -> &Value;
}

impl At for Value {
    fn at(&self, key: &str) -> &Value {
        self.get(key).unwrap_or(&Value::Null)
    }
}

/// Sets a field of a JSON object; a value that is no object stays as it is.
pub(super) fn put(v: &mut Value, key: &str, val: Value) {
    if let Some(o) = v.as_object_mut() {
        o.insert(key.to_string(), val);
    }
}

use convert::device_ref;

/// Whether a failure of the core 0.6 is a rule's refusal or something that
/// may work when tried again: the core 0.6 says it in words only.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Refused,
    Failed,
}

/// A key the host keeps, which the member's signing callbacks name.
pub(super) struct KeyCtx {
    host: Host,
    key: Vec<u8>,
}

/// The signing callback of the member, the window and the joiner, on the
/// host's: ctx is a KeyCtx.
pub(super) unsafe extern "C" fn sign_with(
    ctx: *mut core::ffi::c_void,
    digest: *const u8,
    sig: *mut u8,
    sig_len: *mut usize,
) -> i32 {
    // SAFETY: ctx is a KeyCtx the engine keeps for the process.
    let k = unsafe { &*(ctx as *const KeyCtx) };
    match k.host.sign {
        // SAFETY: the host's callback reads key_len bytes at key and 32 at
        // digest, and writes at most 72 at sig.
        Some(f) => unsafe { f(k.host.ctx, k.key.as_ptr(), k.key.len(), digest, sig, sig_len) },
        None => -1,
    }
}

/// A key's context, kept for the rest of the process: the member's threads
/// may sign briefly after the engine closes (docs/core-api.md).
fn key_ctx(host: Host, key: &[u8]) -> &'static KeyCtx {
    Box::leak(Box::new(KeyCtx { host, key: key.to_vec() }))
}

pub(super) struct Cfg {
    dir: String,
    name: String,
    os: String,
    os_version: String,
    version: String,
    device_key: Vec<u8>,
    group_key: Vec<u8>,
    host_caps: Vec<String>,
    peers: Vec<String>,
    mdns: bool,
    keys_in_file: bool,
}

pub(super) struct Inner {
    cfg: Cfg,
    host: Host,
    events: Events,
    log: Log,
    device: &'static KeyCtx,
    group: Option<&'static KeyCtx>,
    member: Mutex<Option<Arc<Member>>>,
    procs: process::Procs,
    halted: AtomicBool,
    closed: AtomicBool,
}

/// The engine on the core 0.6.
pub struct V06 {
    inner: Arc<Inner>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The answer of a JSON call of the core 0.6, `{"ok"}` or `{"error"}`.
pub(super) fn json_answer(b: &[u8], kind: Kind) -> Result<Value, api::Error> {
    let v: Value = serde_json::from_slice(b).map_err(|e| error::bug("engine/answer", e.to_string()))?;
    if let Some(ok) = v.get("ok") {
        return Ok(ok.clone());
    }
    Err(core_error(v.at("error"), kind))
}

/// An error of the core 0.6, `{message, details}` or a text.
pub(super) fn core_error(e: &Value, kind: Kind) -> api::Error {
    let (message, details) = match e {
        Value::String(s) => (s.clone(), String::new()),
        e => (
            e.at("message").as_str().unwrap_or("The core gave no reason.").to_string(),
            e.at("details").as_str().unwrap_or_default().to_string(),
        ),
    };
    if details.contains("not in this version") || message.contains("not in this version") {
        return error::unavailable(&message).details(details);
    }
    let (code, kind) = match kind {
        Kind::Refused => ("core/refused", api::error::Kind::Refused),
        Kind::Failed => ("core/failed", api::error::Kind::Failed),
    };
    api::Error { code: code.into(), kind: kind as i32, message, details }
}

fn text_of(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn done() -> Answer {
    Ok(R::Done(api::Done {}))
}

impl V06 {
    pub fn open(c: &api::EngineConfig, host: Host) -> Result<V06, api::Error> {
        if c.dir.is_empty() {
            return Err(error::refused("api/args", "The engine needs the app's folder."));
        }
        if c.device_key.len() != 65 {
            return Err(error::refused("api/args", "The engine needs this device's public key."));
        }
        let cfg = Cfg {
            dir: c.dir.clone(),
            name: c.name.clone(),
            os: c.os.clone(),
            os_version: c.os_version.clone(),
            version: c.version.clone(),
            device_key: c.device_key.clone(),
            group_key: c.group_key.clone(),
            host_caps: c.host.clone(),
            peers: c.peers.clone(),
            mdns: !c.no_mdns,
            keys_in_file: c.keys_in_file,
        };
        let inner = Arc::new(Inner {
            device: key_ctx(host, &cfg.device_key),
            group: (!cfg.group_key.is_empty()).then(|| key_ctx(host, &cfg.group_key)),
            cfg,
            host,
            events: host.events(),
            log: host.log(),
            member: Mutex::new(None),
            procs: process::Procs::default(),
            halted: AtomicBool::new(false),
            closed: AtomicBool::new(false),
        });
        if std::path::Path::new(&inner.cfg.dir).join(cbb_member::set::FILE_NAME).exists() {
            inner.start_member()?;
        }
        Ok(V06 { inner })
    }
}

/// The context of the member's callbacks: the device key and the engine.
struct MemberCtx {
    key: KeyCtx,
    engine: Weak<Inner>,
}

/// The member's signing callback: ctx is a MemberCtx.
unsafe extern "C" fn member_sign(
    ctx: *mut core::ffi::c_void,
    digest: *const u8,
    sig: *mut u8,
    sig_len: *mut usize,
) -> i32 {
    // SAFETY: ctx is a MemberCtx the engine keeps for the process; its key
    // is a KeyCtx as sign_with wants.
    unsafe {
        let m = &*(ctx as *const MemberCtx);
        sign_with(&m.key as *const KeyCtx as *mut core::ffi::c_void, digest, sig, sig_len)
    }
}

/// The member's events, delivered on its threads: ctx is a MemberCtx.
unsafe extern "C" fn member_event(ctx: *mut core::ffi::c_void, event: *const u8, len: usize) {
    // SAFETY: ctx is a MemberCtx the engine keeps for the process, event
    // len bytes the member gives for the call.
    let (m, bytes) = unsafe { (&*(ctx as *const MemberCtx), core::slice::from_raw_parts(event, len)) };
    if let Some(inner) = m.engine.upgrade() {
        inner.on_member_event(bytes);
    }
}

impl Inner {
    fn emit(&self, e: api::event::Event) {
        if !self.closed.load(Ordering::Relaxed) {
            (self.events)(api::Event { event: Some(e) });
        }
    }

    fn device_id(&self) -> String {
        hex(&cbb_core::records::Key::es256(self.cfg.device_key.clone()).device_id().0)
    }

    /// Starts the member on the group in the app's folder.
    fn start_member(self: &Arc<Self>) -> Result<(), api::Error> {
        let c = &self.cfg;
        let req = json!({
            "dir": c.dir, "name": c.name, "os": c.os, "os_version": c.os_version, "version": c.version,
            "device": self.device_id(), "public": b64::encode(&c.device_key), "peers": c.peers, "mdns": c.mdns,
        });
        // The member's one context for its signing and its events, kept for
        // the process: its threads may call briefly after it stops.
        let ctx: &'static MemberCtx = Box::leak(Box::new(MemberCtx {
            key: KeyCtx { host: self.host, key: c.device_key.clone() },
            engine: Arc::downgrade(self),
        }));
        let (m, ans) =
            Member::start(req.to_string().as_bytes(), member_sign, member_event, ctx as *const MemberCtx as usize);
        match m {
            Some(m) => {
                *lock(&self.member) = Some(Arc::new(m));
                Ok(())
            }
            None => {
                Err(json_answer(&ans, Kind::Failed).err().unwrap_or_else(|| error::bug("engine/member", "no member")))
            }
        }
    }

    fn member(&self) -> Result<Arc<Member>, api::Error> {
        lock(&self.member).clone().ok_or_else(error::no_group)
    }

    fn in_group(&self) -> bool {
        lock(&self.member).is_some()
    }

    /// A request of cbb_member_call.
    fn op(&self, op: &str, args: Value, kind: Kind) -> Result<Value, api::Error> {
        let m = self.member()?;
        json_answer(&m.call(json!({ "op": op, "args": args }).to_string().as_bytes()), kind)
    }

    /// A signed change or command of cbb_member_manage, with the group key.
    fn manage(&self, action: &str, mut args: Value, kind: Kind) -> Result<Value, api::Error> {
        let m = self.member()?;
        let key = self.group.ok_or_else(error::not_admin)?;
        put(&mut args, "action", json!(action));
        put(&mut args, "public", json!(b64::encode(&key.key)));
        json_answer(&m.manage(args.to_string().as_bytes(), sign_with, key as *const KeyCtx as usize), kind)
    }

    /// A step of cbb_member_manage that signs nothing.
    fn manage_unsigned(&self, action: &str, mut args: Value) -> Result<Value, api::Error> {
        let m = self.member()?;
        put(&mut args, "action", json!(action));
        json_answer(
            &m.manage(args.to_string().as_bytes(), sign_with, self.device as *const KeyCtx as usize),
            Kind::Refused,
        )
    }

    fn group_view(&self) -> Result<Value, api::Error> {
        self.op("group", json!({}), Kind::Failed)
    }

    fn role(&self) -> api::engine_hello_result::Role {
        use api::engine_hello_result::Role;
        match self.group_view() {
            Ok(g) if g.at("root_device").as_str() == g.at("me").at("device").as_str() => Role::Root,
            Ok(g) if g.at("me").at("admin").as_bool() == Some(true) => Role::Admin,
            Ok(_) => Role::Member,
            Err(_) => Role::Unspecified,
        }
    }

    fn on_member_event(self: &Arc<Self>, bytes: &[u8]) {
        use api::event::Event as E;
        let Ok(v) = serde_json::from_slice::<Value>(bytes) else { return };
        match v.at("type").as_str().unwrap_or_default() {
            "log" => (self.log)(v.at("line").as_str().unwrap_or_default()),
            "copy" => self.emit(E::ClipArrived(convert::copy(v.at("copy")))),
            "mute" | "sync" => {
                // The standing as the member keeps it now, asked off the
                // member's thread that tells of it.
                let me = self.clone();
                let by = v.at("by").as_str().map(|s| device_ref(s, ""));
                std::thread::spawn(move || {
                    if let Ok(s) = me.op("muted", json!({}), Kind::Failed) {
                        let mut standing = convert::standing(&s);
                        standing.by = by;
                        me.emit(E::ClipStanding(standing));
                    }
                });
            }
            "state" => {
                let snap = convert::snapshot(v.at("state"));
                let halted = snap.halted;
                self.emit(E::GroupChanged(snap));
                if halted && !self.halted.swap(true, Ordering::Relaxed) {
                    self.emit(E::GroupHalted(api::event::Halted { advice: "group/halted".into() }));
                } else if !halted {
                    self.halted.store(false, Ordering::Relaxed);
                }
            }
            "notice" => self.emit(E::GroupNotice(convert::notice(v.at("notice")))),
            "root_changed" => self.emit(E::GroupRootChanged(api::event::RootChanged {
                from: Some(device_ref(v.at("from").as_str().unwrap_or_default(), "")),
                to: Some(device_ref(v.at("to").as_str().unwrap_or_default(), "")),
                root_generation: v.at("seq").as_u64().unwrap_or_default(),
            })),
            "panic" => {
                let details = v.at("details").as_str().unwrap_or_default();
                self.emit(E::EngineBug(error::bug("engine/panic", details)));
            }
            // "write": the member's choice to write the phone's clipboard;
            // the API's clip_arrived carries the whole copy ("copy").
            _ => {}
        }
    }
}

impl cbb_engine::Engine for V06 {
    fn hello(&self, _: &api::EngineHello) -> api::EngineHelloResult {
        let s = &self.inner;
        let in_group = s.in_group();
        let mut caps: Vec<String> =
            [capability::MEDIA_SEND, capability::MEDIA_RECEIVE, capability::GROUP_ADMINS, capability::QR_READ]
                .map(String::from)
                .to_vec();
        if !s.cfg.group_key.is_empty() {
            caps.push(capability::GROUP_CREATE.into());
        }
        for c in &s.cfg.host_caps {
            if matches!(c.as_str(), "push" | "attest" | "recovery.card" | "presence") && !caps.contains(c) {
                caps.push(c.clone());
            }
        }
        api::EngineHelloResult {
            core: "0.6".into(),
            place: "inapp".into(),
            version: if s.cfg.version.is_empty() {
                option_env!("CBB_VERSION").unwrap_or("dev").into()
            } else {
                s.cfg.version.clone()
            },
            core_version: cbb_core::api::VERSION.into(),
            capabilities: caps,
            in_group,
            role: if in_group { s.role() as i32 } else { 0 },
            ..Default::default()
        }
    }

    fn call(&self, op: Op) -> Answer {
        let s = &self.inner;
        if s.closed.load(Ordering::Relaxed) {
            return Err(error::refused("engine/closed", "The engine stopped."));
        }
        match op {
            Op::EngineStatus(_) => self.status(),
            Op::EventsSubscribe(_) => done(),
            Op::SettingsGet(_) | Op::SettingsSet(_) => {
                Err(error::unavailable("settings: on a phone the app keeps them"))
            }
            op @ (Op::ClipSend(_)
            | Op::ClipSendMedia(_)
            | Op::ClipCurrent(_)
            | Op::ClipMedia(_)
            | Op::ClipButton(_)
            | Op::ClipOpened(_)
            | Op::ClipTook(_)
            | Op::ClipSync(_)
            | Op::ClipStanding(_)) => self.clip(op),
            op @ (Op::DevicesList(_)
            | Op::DevicesView(_)
            | Op::DevicesArrange(_)
            | Op::DevicesRenameSelf(_)
            | Op::DevicesWhy(_)
            | Op::DevicesAddWatch(_)) => self.devices(op),
            op @ (Op::GroupSnapshot(_)
            | Op::GroupNotices(_)
            | Op::GroupDismiss(_)
            | Op::GroupRootChangeSeen(_)
            | Op::GroupLeave(_)
            | Op::GroupLifetimes(_)
            | Op::GroupKeyLevel(_)
            | Op::MembersRemove(_)
            | Op::AdminsMake(_)
            | Op::AdminsFreeze(_)
            | Op::AdminsThaw(_)) => self.group(op),
            Op::CommandSend(c) => self.command(c),
            op @ (Op::AwayStatus(_) | Op::AwaySet(_) | Op::AwayRelays(_) | Op::AwayHubs(_) | Op::AwayServe(_)) => {
                self.away(op)
            }
            Op::ProcessOpen(o) => process::open(s, o),
            Op::ProcessAnswer(a) => process::answer(s, a),
            Op::ProcessNext(n) => process::next(s, n),
            Op::ProcessClose(c) => process::close(s, c),
            op => self.host(op),
        }
    }

    fn close(&self) {
        let s = &self.inner;
        if s.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        s.procs.close_all();
        if let Some(m) = lock(&s.member).take() {
            m.stop();
        }
    }
}

impl V06 {
    fn status(&self) -> Answer {
        let s = &self.inner;
        if !s.in_group() {
            let me = device_ref(&s.device_id(), &s.cfg.name);
            return Ok(R::EngineStatus(api::EngineStatusResult { device: Some(me), ..Default::default() }));
        }
        let g = s.group_view()?;
        let standing = convert::standing(&s.op("muted", json!({}), Kind::Failed)?);
        let away = s.op("away_status", json!({}), Kind::Failed)?;
        let why = s.op("why", json!({}), Kind::Failed)?;
        Ok(R::EngineStatus(api::EngineStatusResult {
            device: Some(device_ref(g.at("me").at("device").as_str().unwrap_or_default(), &s.cfg.name)),
            role: s.role() as i32,
            group: g.at("group").as_str().unwrap_or_default().into(),
            standing: Some(standing),
            away_on: !away.at("away").is_null(),
            why: convert::whys(why.at("why")),
        }))
    }

    fn clip(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::ClipSend(c) => {
                let kind = if c.secret { "secret" } else { "text" };
                s.op("copy", json!({ "text": c.text, "kind": kind }), Kind::Refused)?;
                // The member of 0.6 names no ID for a text it sent, and its
                // current copy is the group's from others: the answer is the
                // copy as sent.
                let view = s.group_view()?;
                let g = convert::snapshot(&view);
                let me = text_of(view.at("me").at("device"));
                let copy = api::Copy {
                    origin: Some(device_ref(&me, &s.cfg.name)),
                    kind: if c.secret { api::CopyKind::Secret } else { api::CopyKind::Text } as i32,
                    text: c.text,
                    ttl_ms: if c.secret { g.secret_ttl_ms } else { g.copy_ttl_ms },
                    ..Default::default()
                };
                R::ClipSend(api::ClipSendResult { copy: Some(copy) })
            }
            Op::ClipSendMedia(m) => {
                let parts: Vec<Value> = m
                    .parts
                    .iter()
                    .map(|p| {
                        let mut v = json!({ "type": p.r#type, "path": p.path, "dir": p.dir });
                        if !p.data.is_empty() {
                            put(&mut v, "data", json!(b64::encode(&p.data)));
                        } else if !p.file.is_empty() {
                            put(&mut v, "file", json!(p.file));
                        }
                        v
                    })
                    .collect();
                let a = s.op("copy_media", json!({ "text": m.text, "parts": parts }), Kind::Refused)?;
                R::ClipSendMedia(api::ClipSendMediaResult { copy: Some(convert::copy(a.at("copy"))) })
            }
            Op::ClipCurrent(_) => {
                let a = s.op("current", json!({}), Kind::Failed)?;
                R::ClipCurrent(api::ClipCurrentResult {
                    copy: (!a.at("copy").is_null()).then(|| convert::copy(a.at("copy"))),
                })
            }
            Op::ClipMedia(m) => {
                let max = if m.max == 0 { u64::MAX >> 1 } else { m.max };
                let a = s.op("fetch", json!({ "id": hex(&m.copy), "max": max, "out": m.into }), Kind::Failed)?;
                R::ClipMedia(api::ClipMediaResult { parts: convert::parts(a.at("parts")) })
            }
            Op::ClipButton(b) => {
                R::ClipButton(convert::swap(&s.op("swap", json!({ "board": b.board }), Kind::Failed)?))
            }
            Op::ClipOpened(o) => R::ClipButton(convert::swap(&s.op(
                "opened",
                json!({ "board": o.board, "changed": o.changed }),
                Kind::Failed,
            )?)),
            Op::ClipTook(t) => {
                s.op("took", json!({ "id": hex(&t.copy) }), Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::ClipSync(c) => {
                let mut args = json!({ "on": c.on });
                if !c.on && c.for_ms > 0 {
                    put(&mut args, "for_ms", json!(c.for_ms));
                }
                let standing = convert::standing(&s.op("sync", args, Kind::Refused)?);
                s.emit(api::event::Event::ClipStanding(standing.clone()));
                R::Standing(standing)
            }
            Op::ClipStanding(_) => R::Standing(convert::standing(&s.op("muted", json!({}), Kind::Failed)?)),
            _ => return Err(error::bug("engine/route", "not a clipboard operation")),
        })
    }

    fn devices(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::DevicesList(l) => {
                let a = s.op("devices", json!({}), Kind::Failed)?;
                let devices =
                    convert::devices(a.at("devices")).into_iter().filter(|d| l.offline || d.online || d.self_);
                R::DevicesList(api::DevicesListResult { devices: devices.collect() })
            }
            Op::DevicesView(_) => R::DevicesView(convert::view(s.op("view", json!({}), Kind::Failed)?.at("view"))),
            Op::DevicesArrange(a) => {
                let arrange = convert::arrange(a)?;
                R::DevicesView(convert::view(s.op("arrange", json!({ "arrange": arrange }), Kind::Refused)?.at("view")))
            }
            Op::DevicesRenameSelf(r) => {
                let me = s.group_view()?.at("me").at("device").as_str().unwrap_or_default().to_string();
                let a = s.manage("rename", json!({ "device": me, "name": r.name }), Kind::Refused)?;
                R::DevicesRenameSelf(api::DevicesRenameSelfResult {
                    previous: a.at("name").as_str().unwrap_or_default().into(),
                })
            }
            Op::DevicesWhy(_) => R::DevicesWhy(api::DevicesWhyResult {
                why: convert::whys(s.op("why", json!({}), Kind::Failed)?.at("why")),
            }),
            Op::DevicesAddWatch(w) => {
                let a = s.manage(
                    "add_watch",
                    json!({ "key": b64::encode(&w.key), "name": w.name, "os": w.os }),
                    Kind::Refused,
                )?;
                R::DevicesAddWatch(api::DevicesAddWatchResult { device: Some(convert::named(&a)) })
            }
            _ => return Err(error::bug("engine/route", "not a devices operation")),
        })
    }

    fn group(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::GroupSnapshot(_) => {
                if !s.in_group() {
                    return Ok(R::GroupSnapshot(api::GroupSnapshotResult::default()));
                }
                R::GroupSnapshot(convert::snapshot(&s.group_view()?))
            }
            Op::GroupNotices(_) => {
                let a = s.op("notices", json!({}), Kind::Failed)?;
                let notices =
                    a.at("notices").as_array().map(|n| n.iter().map(convert::notice).collect()).unwrap_or_default();
                R::GroupNotices(api::GroupNoticesResult { notices })
            }
            Op::GroupDismiss(d) => {
                s.op("dismiss", json!({ "id": d.id }), Kind::Refused)?;
                R::Done(api::Done {})
            }
            Op::GroupRootChangeSeen(_) => {
                s.op("root_change_seen", json!({}), Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::GroupLeave(_) => return self.leave(),
            Op::GroupLifetimes(l) => {
                let mut args = json!({});
                if let Some(ms) = l.copy_ms {
                    put(&mut args, "ttl_ms", json!(ms));
                }
                if let Some(ms) = l.secret_ms {
                    put(&mut args, "secret_ttl_ms", json!(ms));
                }
                let a = s.manage("ttl", args, Kind::Refused)?;
                let g = convert::snapshot(&s.group_view()?);
                let copy_ms = a.at("ttl_ms").as_u64().unwrap_or(g.copy_ttl_ms);
                let secret_ms = a.at("secret_ttl_ms").as_u64().unwrap_or(g.secret_ttl_ms);
                R::GroupLifetimes(api::GroupLifetimesResult { copy_ms, secret_ms })
            }
            Op::GroupKeyLevel(k) => {
                let level = match api::KeyLevel::try_from(k.level) {
                    Ok(api::KeyLevel::KeyProven) => "proven",
                    Ok(api::KeyLevel::KeyHardware) => "hardware",
                    Ok(api::KeyLevel::KeyFiles) => "files",
                    _ => return Err(error::refused("api/args", "Say which key level.")),
                };
                let a = s.manage("key_level", json!({ "level": level }), Kind::Refused)?;
                let below = a
                    .at("below")
                    .as_array()
                    .map(|b| b.iter().map(|n| device_ref("", n.as_str().unwrap_or_default())).collect());
                R::GroupKeyLevel(api::GroupKeyLevelResult { below: below.unwrap_or_default() })
            }
            Op::MembersRemove(m) => R::MembersRemove(api::MembersRemoveResult {
                device: Some(convert::named(&s.manage(
                    "remove",
                    json!({ "device": hex(&m.device) }),
                    Kind::Refused,
                )?)),
            }),
            Op::AdminsMake(a) => R::AdminsMake(api::AdminsMakeResult {
                device: Some(convert::named(&s.manage(
                    "make_admin",
                    json!({ "device": hex(&a.device), "allow_file_key": a.allow_file_key }),
                    Kind::Refused,
                )?)),
            }),
            Op::AdminsFreeze(a) => R::AdminsFreeze(api::AdminsFreezeResult {
                device: Some(convert::named(&s.manage(
                    "freeze",
                    json!({ "device": hex(&a.device) }),
                    Kind::Refused,
                )?)),
            }),
            Op::AdminsThaw(a) => R::AdminsFreeze(api::AdminsFreezeResult {
                device: Some(convert::named(&s.manage("thaw", json!({ "device": hex(&a.device) }), Kind::Refused)?)),
            }),
            _ => return Err(error::bug("engine/route", "not a group operation")),
        })
    }

    /// Leaves the group: the member stops and the group's files go, as the
    /// apps of 0.6 do it themselves; the main device leaves only alone.
    fn leave(&self) -> Answer {
        let s = &self.inner;
        let g = s.group_view()?;
        let others = g.at("devices").as_array().map_or(0, |d| d.len().saturating_sub(1));
        if g.at("root_device").as_str() == g.at("me").at("device").as_str() && others > 0 {
            return Err(error::refused(
                "group/root_leaves",
                "The main device cannot leave while other devices are in the group.",
            ));
        }
        if let Some(m) = lock(&s.member).take() {
            m.stop();
        }
        let dir = std::path::Path::new(&s.cfg.dir);
        let entries = std::fs::read_dir(dir)
            .map_err(|e| error::failed("engine/leave", "Cannot clear the group's files.").details(e.to_string()))?;
        for e in entries.flatten() {
            let p = e.path();
            let r = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
            r.map_err(|err| {
                error::failed("engine/leave", "Cannot clear the group's files.")
                    .details(format!("{}: {err}", p.display()))
            })?;
        }
        done()
    }

    fn command(&self, c: api::CommandSend) -> Answer {
        use api::command_send::{Command as C, paste::What};
        let s = &self.inner;
        let device = json!(hex(&c.device));
        let (action, args) = match c.command.ok_or_else(|| error::refused("api/args", "Say which command to send."))? {
            C::Mute(m) => ("mute", json!({ "device": device, "for_ms": m.for_ms })),
            C::Unmute(_) => ("unmute", json!({ "device": device })),
            C::SyncOff(_) => ("sync_off", json!({ "device": device })),
            C::SyncOn(_) => ("sync_on", json!({ "device": device })),
            C::PasteOff(_) => ("paste_off", json!({ "device": device })),
            C::ActionsOff(_) => ("actions_off", json!({ "device": device })),
            C::AwayOff(_) => ("away_off", json!({ "device": device })),
            C::Paste(p) => {
                let method = if p.r#type { "type" } else { "paste" };
                let (kind, text) = match p.what {
                    Some(What::Text(t)) => (if p.secret { "secret" } else { "text" }, t),
                    Some(What::Copy(_)) => ("media", String::new()),
                    None => return Err(error::refused("api/args", "Say what to paste.")),
                };
                ("paste", json!({ "device": device, "text": text, "method": method, "enter": p.enter, "kind": kind }))
            }
            C::Action(_) | C::Attest(_) | C::Relay(_) => {
                return Err(error::unavailable("this command from a phone with the core 0.6"));
            }
        };
        let a = s.manage(action, args, Kind::Failed)?;
        let status = match a.at("status").as_str() {
            Some("done") => api::CommandStatus::Done,
            Some("refused") => api::CommandStatus::RefusedByTarget,
            Some("failed") => api::CommandStatus::FailedToReach,
            _ => api::CommandStatus::Unknown,
        };
        Ok(R::CommandSend(api::CommandSendResult {
            device: Some(convert::named(&a)),
            status: status as i32,
            reason: a.at("reason").as_str().unwrap_or_default().into(),
        }))
    }

    fn away(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::AwayStatus(_) => R::Away(convert::away(&s.op("away_status", json!({}), Kind::Failed)?)),
            Op::AwaySet(a) => {
                if a.on && !a.consent {
                    return Err(error::refused("away/consent", "Agree to reach a server outside home first."));
                }
                R::Away(convert::away(&s.op("away", json!({ "on": a.on }), Kind::Failed)?))
            }
            Op::AwayRelays(r) => {
                if !r.relays.is_empty() && !r.consent {
                    return Err(error::refused("away/consent", "Agree to reach a server outside home first."));
                }
                let a = s.manage("relay", json!({ "relays": r.relays }), Kind::Refused)?;
                let relays = a.at("relays").as_array().map(|r| r.iter().map(convert::text).collect());
                R::AwayRelays(api::AwayRelaysResult { relays: relays.unwrap_or_default() })
            }
            Op::AwayHubs(h) => {
                let hubs: Vec<String> = h.hubs.iter().map(|d| hex(d)).collect();
                s.manage("hubs", json!({ "hubs": hubs }), Kind::Refused)?;
                R::Done(api::Done {})
            }
            Op::AwayServe(a) => {
                if !a.on {
                    return Err(error::unavailable("ending another device's hub from a phone with the core 0.6"));
                }
                let mut args = json!({ "device": hex(&a.device) });
                if !a.forwarder.is_empty() {
                    put(&mut args, "forwarder", json!(a.forwarder));
                    put(&mut args, "key", json!(a.forwarder_key));
                }
                let r = s.manage("hub", args, Kind::Failed)?;
                if r.at("status").as_str() != Some("done") {
                    let reason = r.at("reason").as_str().unwrap_or_default();
                    return Err(error::failed("commands/not_done", "The device did not become a hub.").details(reason));
                }
                R::Done(api::Done {})
            }
            _ => return Err(error::bug("engine/route", "not an away operation")),
        })
    }

    fn host(&self, op: Op) -> Answer {
        let s = &self.inner;
        let core = |req: Value| json_answer(&cbb_core::api::call(req.to_string().as_bytes()), Kind::Refused);
        Ok(match op {
            Op::HostFound(f) => {
                let mut args = json!({ "key": f.key, "addrs": f.addrs });
                if !f.device.is_empty() {
                    put(&mut args, "device", json!(hex(&f.device)));
                }
                s.op("found", args, Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::HostLost(l) => {
                s.op("lost", json!({ "key": l.key }), Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::HostListen(l) => {
                let a = s.op("listen", json!({ "port": l.port }), Kind::Failed)?;
                R::HostListen(api::HostListenResult { port: a.at("port").as_u64().unwrap_or_default() as u32 })
            }
            Op::HostUnlisten(_) => {
                s.op("unlisten", json!({}), Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::HostPause(_) => {
                s.op("pause", json!({}), Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::HostResume(_) => {
                s.op("resume", json!({}), Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::HostWait(w) => {
                let a = s.op("wait", json!({ "timeout_ms": w.timeout_ms }), Kind::Failed)?;
                R::HostWait(api::HostWaitResult { connected: a.at("connected").as_bool().unwrap_or(false) })
            }
            Op::HostNewDeviceKey(_) => {
                let a = core(json!({ "abi": 1, "op": "new_device_key" }))?;
                R::HostNewDeviceKey(api::HostNewDeviceKeyResult {
                    pkcs8: convert::b64_field(a.at("pkcs8")),
                    public: convert::b64_field(a.at("public")),
                })
            }
            Op::HostSignDigest(d) => {
                let a = core(json!({ "abi": 1, "op": "sign_digest", "args": {
                    "pkcs8": b64::encode(&d.pkcs8), "digest": b64::encode(&d.digest) } }))?;
                R::HostSignDigest(api::HostSignDigestResult { sig: convert::b64_field(a.at("sig")) })
            }
            Op::HostQrRead(q) => {
                let a = json_answer(
                    &crate::qr::read(&q.gray, q.width as usize, q.height as usize, q.stride as usize),
                    Kind::Refused,
                )?;
                let texts = a.at("texts").as_array().map(|t| t.iter().map(convert::text).collect());
                R::HostQrRead(api::HostQrReadResult { texts: texts.unwrap_or_default() })
            }
            Op::HostCard(c) => R::HostCard(process::card(s, c)?),
            Op::HostAttestEvidence(e) => {
                let list: Vec<Value> = e
                    .evidence
                    .iter()
                    .map(|b| {
                        serde_json::from_slice(b)
                            .map_err(|_| error::refused("api/args", "An attestation does not decode."))
                    })
                    .collect::<Result<_, _>>()?;
                s.op("evidence", json!({ "evidence": list }), Kind::Refused)?;
                R::Done(api::Done {})
            }
            Op::HostAttestStatus(a) => {
                let file = |b: &[u8]| -> Result<Value, api::Error> {
                    serde_json::from_slice(b)
                        .map_err(|_| error::refused("api/args", "A revocation file does not decode."))
                };
                let r = s.op(
                    "attest_status",
                    json!({ "keys": file(&a.keys)?, "status": file(&a.status)? }),
                    Kind::Refused,
                )?;
                R::HostAttestStatus(api::HostAttestStatusResult {
                    revoked: r.at("revoked").as_u64().unwrap_or_default() as u32,
                    pending: r.at("pending").as_u64().unwrap_or_default() as u32,
                })
            }
            Op::HostAttestVerify(_) => {
                let r = s.manage("attest", json!({}), Kind::Refused)?;
                R::HostAttestVerify(api::HostAttestVerifyResult {
                    recorded: r.at("recorded").as_u64().unwrap_or_default() as u32,
                    pending: r.at("pending").as_u64().unwrap_or_default() as u32,
                })
            }
            Op::HostPeriod(_) => {
                let r = s.manage("period", json!({}), Kind::Refused)?;
                R::HostPeriod(api::HostPeriodResult {
                    due: r.at("period_due").as_bool().unwrap_or(false),
                    overdue: r.at("period_overdue").as_bool().unwrap_or(false),
                })
            }
            Op::HostPushFace(_) => {
                let r = s.op("push_face", json!({}), Kind::Failed)?;
                R::HostPushFace(api::HostPushFaceResult { face: convert::b64_field(r.at("face")) })
            }
            Op::HostPushSend(p) => {
                let frame = (!p.frame.is_empty()).then(|| b64::encode(&p.frame));
                s.op("push", json!({ "frame": frame }), Kind::Refused)?;
                R::Done(api::Done {})
            }
            Op::HostPushRenewals(_) => {
                let r = s.op("push_renewals", json!({}), Kind::Failed)?;
                let renewals = r.at("renewals").as_array().map(|list| {
                    list.iter()
                        .map(|x| api::host_push_renewals_result::Renewal {
                            slot: convert::b64_field(x.at("slot")),
                            ahead: x.at("ahead").as_bool().unwrap_or(false),
                        })
                        .collect()
                });
                R::HostPushRenewals(api::HostPushRenewalsResult { renewals: renewals.unwrap_or_default() })
            }
            Op::HostReleaseNamed(n) => {
                let a =
                    core(json!({ "abi": 1, "op": "release_named", "args": { "channel": b64::encode(&n.channel) } }))?;
                R::HostReleaseNamed(api::HostReleaseNamedResult { release: convert::text(a.at("release")) })
            }
            _ => return Err(error::unavailable("this operation in the app with the core 0.6")),
        })
    }
}

#[cfg(test)]
mod tests;
