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

mod process;

use cbb_engine::v06::convert::{self, device_ref};
pub(super) use cbb_engine::v06::{At, Kind, core_error, json_answer, put};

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
    /// The key this device signs the group's changes with: the config's,
    /// or the one host.group_key named since.
    group: Mutex<Option<&'static KeyCtx>>,
    member: Mutex<Option<Arc<Member>>>,
    procs: process::Procs,
    /// The bug reports (docs/api.md, "Bug reports"), in the app's folder.
    bugs: cbb_member::bugs::Bugs,
    halted: AtomicBool,
    closed: AtomicBool,
    /// The devices the app reaches now over a link of its own (host.near).
    near: Mutex<Vec<Vec<u8>>>,
    /// What tells the app's state to look again (docs/api.md, "The app's
    /// state").
    poke: Mutex<Option<cbb_engine::state::Poke>>,
}

/// The engine on the core 0.6.
pub struct V06 {
    inner: Arc<Inner>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A device the group does not show online but the app's own link reaches
/// now (host.near): online and near ("Online" in docs/api.md).
fn with_near(mut d: api::Device, near: &[Vec<u8>]) -> api::Device {
    if !d.online && !d.self_ && near.contains(&d.id) {
        d.online = true;
        d.near = true;
    }
    d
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
        // Without a key the engine runs no group: it answers the host
        // operations that keep no state (push, releases, QR codes) and the
        // bug reports, as an extension or a background service opens one on
        // a folder of its own.
        let has_group = std::path::Path::new(&c.dir).join(cbb_member::set::FILE_NAME).exists();
        if c.device_key.len() != 65 && (has_group || !c.device_key.is_empty()) {
            return Err(error::refused("api/args", "The engine needs this device's public key."));
        }
        // The key the app keeps in its key store wraps the folder's local
        // key before anything reads it.
        if !c.folder_key.is_empty() {
            let Ok(key) = <[u8; 32]>::try_from(c.folder_key.as_slice()) else {
                return Err(error::refused("api/args", "The folder's key is 32 bytes."));
            };
            cbb_member::set::wrap_local(std::path::Path::new(&c.dir), key);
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
            group: Mutex::new((!cfg.group_key.is_empty()).then(|| key_ctx(host, &cfg.group_key))),
            cfg,
            host,
            events: host.events(),
            log: host.log(),
            member: Mutex::new(None),
            procs: process::Procs::default(),
            bugs: cbb_member::bugs::Bugs::in_app(std::path::Path::new(&c.dir)),
            halted: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            near: Mutex::new(Vec::new()),
            poke: Mutex::new(None),
        });
        if has_group {
            inner.start_member()?;
        }
        // A report the person allowed always goes now, one the core would
        // not make again stops waiting.
        inner.bugs.start(&inner.device_names(), &*inner.log);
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

    /// The names of the group's devices, which a bug report replaces.
    fn device_names(&self) -> Vec<String> {
        if !self.in_group() {
            return Vec::new();
        }
        let devices = self.op("devices", json!({}), Kind::Failed).map(|a| convert::devices(a.at("devices")));
        devices.unwrap_or_default().into_iter().map(|d| d.name).filter(|n| !n.is_empty()).collect()
    }

    /// Files a break's report (docs/api.md, "Bug reports"), as this app.
    fn file_bug(&self, r: api::EngineBugReport) {
        let c = &self.cfg;
        let e = r.error.unwrap_or_default();
        let input = json!({
            "kind": r.kind, "name": e.code, "message": e.message, "details": e.details,
            "app": if r.app.is_empty() { c.os.clone() } else { r.app }, "version": c.version, "build": r.build,
            "os": c.os, "os_version": c.os_version, "model": r.model, "arch": r.arch, "log": cbb_core::bug::recent(), "names": r.names,
        });
        match self.bugs.report(input) {
            Ok(()) => self.bugs.start(&self.device_names(), &*self.log),
            Err(err) => (self.log)(&cbb_core::said!("engine: a bug report not kept: {}", err.for_log())),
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

    fn group_key(&self) -> Option<&'static KeyCtx> {
        *lock(&self.group)
    }

    /// Stops the member and starts it again on the group it keeps, as
    /// after a panic; nothing once the engine closed.
    fn restart_member(self: &Arc<Self>) {
        let old = lock(&self.member).take();
        if let Some(m) = old {
            m.stop();
        }
        if self.closed.load(Ordering::SeqCst) {
            return;
        }
        if let Err(e) = self.start_member() {
            (self.log)(&cbb_core::said!("engine: the member did not start again: {}: {}", e.code, e.details));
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

    /// A signed change or command of cbb_member_manage, with the group key,
    /// or with the watch's key when this thread runs a watch's operation
    /// (process watch_sign).
    fn manage(&self, action: &str, mut args: Value, kind: Kind) -> Result<Value, api::Error> {
        let m = self.member()?;
        if let Some(watch) = process::watch_key() {
            put(&mut args, "action", json!(action));
            put(&mut args, "public", json!(b64::encode(&cbb_core::identity::ExternalKey::public(&*watch))));
            return json_answer(&m.manage_by(args.to_string().as_bytes(), &*watch), kind).map_err(group_refused);
        }
        let key = self.group_key().ok_or_else(error::not_admin)?;
        put(&mut args, "action", json!(action));
        put(&mut args, "public", json!(b64::encode(&key.key)));
        json_answer(&m.manage(args.to_string().as_bytes(), sign_with, key as *const KeyCtx as usize), kind)
            .map_err(group_refused)
    }

    /// Offers the group's root the admin key the app handed over, when
    /// this phone may be an admin and is none (D-141): the proof is signed
    /// once a key, which needs the key unlocked then. Nothing without a
    /// key or a running member.
    pub(super) fn offer_admin(&self) -> Result<(), api::Error> {
        let (Some(key), Ok(m)) = (self.group_key(), self.member()) else { return Ok(()) };
        let args = json!({ "action": "offer_admin", "public": b64::encode(&key.key) });
        let ans = json_answer(
            &m.manage(args.to_string().as_bytes(), sign_with, key as *const KeyCtx as usize),
            Kind::Refused,
        );
        match ans {
            Ok(_) => Ok(()),
            Err(e) if e.message.contains(crate::member::live::ADMIN_TAKEN_BACK) => {
                Err(error::refused("admin/taken_back", "The group's root took this admin key back."))
            }
            Err(e) if e.message.contains("did not sign") => Err(api::Error {
                code: "admin/locked".into(),
                message: "The admin key signs its offer only once the person unlocks it.".into(),
                ..e
            }),
            Err(e) => Err(api::Error { code: "admin/not_offered".into(), ..e }),
        }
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

    fn poke(&self) {
        let poke = lock(&self.poke).clone();
        if let Some(p) = poke {
            p();
        }
    }

    fn on_member_event(self: &Arc<Self>, bytes: &[u8]) {
        use api::event::Event as E;
        let Ok(v) = serde_json::from_slice::<Value>(bytes) else { return };
        let kind = v.at("type").as_str().unwrap_or_default();
        if !matches!(kind, "log" | "copy" | "write") {
            self.poke();
        }
        match kind {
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
                // The app files it (engine.bug_report): the engine runs in the
                // app's process, so its break is the app's.
                self.emit(E::EngineBug(error::bug("engine/panic", details)));
                // The member that broke starts again, off the thread that
                // tells of it.
                let me = self.clone();
                std::thread::spawn(move || me.restart_member());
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
        if s.group_key().is_some() {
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
            Op::EngineBug(_) => Ok(R::EngineBug(s.bugs.answer(&s.device_names()).map_err(bug_error)?)),
            Op::EngineBugAnswer(a) => {
                if a.allow {
                    s.bugs.allow(a.always, &s.device_names()).map_err(bug_error)?;
                } else {
                    s.bugs.cancel();
                }
                done()
            }
            Op::EngineBugReport(r) => {
                s.file_bug(r);
                Ok(R::EngineBug(s.bugs.answer(&s.device_names()).map_err(bug_error)?))
            }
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
            | Op::DevicesDisplayName(_)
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
            | Op::AdminsTake(_)
            | Op::AdminsFreeze(_)
            | Op::AdminsThaw(_)
            | Op::AdminsResolve(_)) => self.group(op),
            Op::CommandSend(c) => self.command(c),
            op @ (Op::AwayStatus(_) | Op::AwaySet(_) | Op::AwayRelays(_) | Op::AwayHubs(_) | Op::AwayServe(_)) => {
                self.away(op)
            }
            Op::ProcessOpen(o) => process::open(s, o),
            Op::ProcessAnswer(a) => process::answer(s, a),
            Op::ProcessNext(n) => process::next(s, n),
            Op::ProcessClose(c) => process::close(s, c),
            Op::ProcessReadInvite(r) => Ok(R::ProcessReadInvite(cbb_engine::v06::read_invite(&r)?)),
            op => self.host(op),
        }
    }

    fn watch(&self, poke: cbb_engine::state::Poke) {
        *lock(&self.inner.poke) = Some(poke);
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
            return Ok(R::EngineStatus(api::EngineStatusResult {
                device: Some(me),
                bug: s.bugs.waiting(),
                ..Default::default()
            }));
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
            // Its store updates the app.
            update: String::new(),
            update_command: String::new(),
            bug: s.bugs.waiting(),
            // A phone receives no paste and is never a hub.
            paste: None,
            hub_allow: false,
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
                let near = lock(&s.near).clone();
                let devices = convert::devices(a.at("devices"))
                    .into_iter()
                    .map(|d| with_near(d, &near))
                    .filter(|d| l.offline || d.online || d.self_);
                R::DevicesList(api::DevicesListResult { devices: devices.collect() })
            }
            Op::DevicesView(_) => R::DevicesView(convert::view(s.op("view", json!({}), Kind::Failed)?.at("view"))),
            Op::DevicesArrange(a) => {
                let arrange = convert::arrange(a)?;
                R::DevicesView(convert::view(s.op("arrange", json!({ "arrange": arrange }), Kind::Refused)?.at("view")))
            }
            // With the core 0.6 the name another device is shown by is the
            // one its record carries, which the root or an admin rewrites.
            Op::DevicesDisplayName(d) => {
                if d.name.is_empty() {
                    return Err(error::refused("api/args", "With the core 0.6 a device keeps a name."));
                }
                let a = s.manage("rename", json!({ "device": hex(&d.device), "name": d.name }), Kind::Refused)?;
                R::DevicesDisplayName(api::DevicesDisplayNameResult {
                    previous: a.at("name").as_str().unwrap_or_default().into(),
                })
            }
            Op::DevicesWhy(_) => R::DevicesWhy(api::DevicesWhyResult {
                why: convert::whys(s.op("why", json!({}), Kind::Failed)?.at("why")),
            }),
            // A watch's new key, after the root took its admin key back,
            // is kept as its offer: nothing is signed (D-144).
            Op::DevicesAddWatch(w) if !w.watch.is_empty() => {
                let a =
                    s.manage_unsigned("watch_key", json!({ "key": b64::encode(&w.key), "device": hex(&w.watch) }))?;
                R::DevicesAddWatch(api::DevicesAddWatchResult { device: Some(convert::named(&a)) })
            }
            Op::DevicesAddWatch(w) => {
                let a = s.manage(
                    "add_watch",
                    json!({ "key": b64::encode(&w.key), "name": w.name, "os": w.os, "member": b64::encode(&w.member) }),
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
            Op::GroupLeave(l) => return self.leave(&l),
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
                    _ => return Err(error::refused("api/args", "Say whether the group requires attestation.")),
                };
                s.manage("key_level", json!({ "level": level }), Kind::Refused)?;
                R::GroupKeyLevel(api::GroupKeyLevelResult {})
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
                    json!({ "device": hex(&a.device) }),
                    Kind::Refused,
                )?)),
            }),
            Op::AdminsTake(a) => R::AdminsTake(api::AdminsTakeResult {
                device: Some(convert::named(&s.manage(
                    "take_admin",
                    json!({ "device": hex(&a.device) }),
                    Kind::Refused,
                )?)),
            }),
            Op::AdminsResolve(_) => {
                let a = s.manage("resolve", json!({}), Kind::Refused)?;
                let names = a.at("names").as_array().cloned().unwrap_or_default();
                R::AdminsResolve(api::AdminsResolveResult {
                    devices: names.iter().map(|n| device_ref("", n.as_str().unwrap_or_default())).collect(),
                })
            }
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
    /// apps of 0.6 do it themselves. The main device leaves alone, or with
    /// remove_all by removing every other device first (the member's rule,
    /// `leave::others_of_root`), signed with its root key.
    fn leave(&self, l: &api::GroupLeave) -> Answer {
        let s = &self.inner;
        let check = s.manage_unsigned("leave", json!({}))?;
        let others: Vec<String> =
            check.at("others").as_array().map(|a| a.iter().map(convert::text).collect()).unwrap_or_default();
        let mut result = api::GroupLeaveResult::default();
        if !others.is_empty() {
            if !l.remove_all {
                return Err(error::root_leaves(&others));
            }
            let a = s.manage("leave", json!({ "force": true, "wait_ms": l.wait_ms }), Kind::Refused)?;
            let names = |k: &str| a.at(k).as_array().map(|v| v.iter().map(convert::text).collect()).unwrap_or_default();
            result = api::GroupLeaveResult { removed: names("removed"), reached: names("reached") };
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
        Ok(R::GroupLeave(result))
    }

    fn command(&self, c: api::CommandSend) -> Answer {
        use api::command_send::{Command as C, paste::What};
        let s = &self.inner;
        let device = json!(hex(&c.device));
        // An admin phone mutes itself in its own member, with no command.
        if hex(&c.device) == s.device_id()
            && let Some(C::Mute(_) | C::Unmute(_)) = &c.command
        {
            s.group_key().ok_or_else(error::not_admin)?;
            let until = match &c.command {
                Some(C::Mute(m)) if m.for_ms > 0 => json!(convert::wall_ms().saturating_add(m.for_ms)),
                Some(C::Mute(_)) => json!(0),
                _ => Value::Null,
            };
            s.op("set_mute", json!({ "until_ms": until }), Kind::Refused)?;
            let standing = convert::standing(&s.op("muted", json!({}), Kind::Failed)?);
            s.emit(api::event::Event::ClipStanding(standing));
            return Ok(R::CommandSend(api::CommandSendResult {
                device: Some(device_ref(&s.device_id(), &s.cfg.name)),
                status: api::CommandStatus::Done as i32,
                reason: String::new(),
                why: String::new(),
            }));
        }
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
            C::Action(a) => ("action", json!({ "device": device, "name": a.id })),
            C::Attest(_) | C::Relay(_) => {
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
            why: a.at("why").as_str().filter(|w| cbb_core::wire::why::ALL.contains(w)).unwrap_or_default().into(),
        }))
    }

    fn away(&self, op: Op) -> Answer {
        let s = &self.inner;
        Ok(match op {
            Op::AwayStatus(_) => R::Away(convert::away(&s.op("away_status", json!({}), Kind::Failed)?)),
            Op::AwaySet(a) => {
                if a.on && !a.consent {
                    return Err(error::refused("away/consent", "Agree to reach a server on the internet first."));
                }
                R::Away(convert::away(&s.op("away", json!({ "on": a.on }), Kind::Failed)?))
            }
            Op::AwayRelays(r) => {
                if !r.relays.is_empty() && !r.consent {
                    return Err(error::refused("away/consent", "Agree to reach a server on the internet first."));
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
                    // The hub command off; the app warned first when the
                    // group has no other hub (the Mac app does the same).
                    let r = s.manage("hub_off", json!({ "device": hex(&a.device) }), Kind::Failed)?;
                    if r.at("status").as_str() != Some("done") {
                        let reason = r.at("reason").as_str().unwrap_or_default();
                        let why = r.at("why").as_str().filter(|w| cbb_core::wire::why::ALL.contains(w));
                        if let (Some("refused"), Some(why)) = (r.at("status").as_str(), why) {
                            return Err(error::command_refused(why, reason));
                        }
                        return Err(error::failed("commands/not_done", "The device is still a hub.").details(reason));
                    }
                    return Ok(R::Done(api::Done {}));
                }
                // The hub's address goes in the command, and the hub listens
                // on its port; the address's port is the one it serves on.
                let mut args = json!({ "device": hex(&a.device), "addrs": a.addrs });
                if !a.forwarder.is_empty() {
                    put(&mut args, "forwarder", json!(a.forwarder));
                    put(&mut args, "key", json!(a.forwarder_key));
                }
                let r = s.manage("hub", args, Kind::Failed)?;
                if r.at("status").as_str() != Some("done") {
                    let reason = r.at("reason").as_str().unwrap_or_default();
                    // A refusal with the catalogue's word, as the computers'
                    // service gives it: the app says what to turn on there.
                    let why = r.at("why").as_str().filter(|w| cbb_core::wire::why::ALL.contains(w));
                    if let (Some("refused"), Some(why)) = (r.at("status").as_str(), why) {
                        return Err(error::command_refused(why, reason));
                    }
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
            Op::HostPause(_) => {
                s.op("pause", json!({}), Kind::Failed)?;
                R::Done(api::Done {})
            }
            Op::HostNear(n) => {
                let changed = {
                    let mut near = lock(&s.near);
                    let changed = *near != n.devices;
                    *near = n.devices;
                    changed
                };
                // The screens read the list again, as when a device
                // connects or goes.
                if changed
                    && s.in_group()
                    && let Ok(R::GroupSnapshot(snap)) = self.group(Op::GroupSnapshot(api::GroupSnapshot {}))
                {
                    s.emit(api::event::Event::GroupChanged(snap));
                }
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
            Op::HostGroupKey(k) => {
                if !k.key.is_empty() && k.key.len() != 65 {
                    return Err(error::refused("api/args", "A group key is a 65-byte point."));
                }
                *lock(&s.group) = (!k.key.is_empty()).then(|| key_ctx(s.host, &k.key));
                if k.offer && !k.key.is_empty() {
                    s.offer_admin()?;
                }
                R::Done(api::Done {})
            }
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
            Op::HostPushOpening(_) => {
                use api::host_push_open::{Origin, Sealing};
                let r = s.op("push_opening", json!({}), Kind::Failed)?;
                let list = |k: &str| r.at(k).as_array().cloned().unwrap_or_default();
                R::HostPushOpening(api::HostPushOpeningResult {
                    sealing: list("sealing")
                        .iter()
                        .map(|x| Sealing {
                            epoch: x.at("epoch").as_u64().unwrap_or_default(),
                            secret: convert::b64_field(x.at("secret")),
                        })
                        .collect(),
                    origins: list("origins")
                        .iter()
                        .map(|x| Origin {
                            key: convert::b64_field(x.at("key")),
                            rights: x.at("rights").as_u64().unwrap_or_default(),
                            frozen: x.at("frozen").as_bool().unwrap_or(false),
                        })
                        .collect(),
                    window_ms: r.at("window_ms").as_u64().unwrap_or_default(),
                    halted: r.at("halted").as_bool().unwrap_or(true),
                    too_old: r.at("too_old").as_bool().unwrap_or(false),
                })
            }
            Op::HostPushKey(_) => {
                let a = core(json!({ "abi": 1, "op": "push_key" }))?;
                R::HostPushKey(api::HostPushKeyResult {
                    key: convert::b64_field(a.at("key")),
                    send_key: convert::b64_field(a.at("send_key")),
                    slot: convert::b64_field(a.at("slot")),
                })
            }
            Op::HostPushLimits(l) => {
                let a = core(json!({ "abi": 1, "op": "push_limits", "args": { "env": l.env } }))?;
                let n = |k: &str| a.at(k).as_u64().unwrap_or_default() as u32;
                R::HostPushLimits(api::HostPushLimitsResult {
                    known: a.at("known").as_bool().unwrap_or(false),
                    body: n("body"),
                    token: n("token"),
                    kinds: n("kinds"),
                })
            }
            Op::HostPushRegistration(r) => R::HostPushRegistration(push_registration(&core, r)?),
            Op::HostPushOpen(o) => R::HostPushOpen(push_open(&core, o)?),
            Op::HostBugOutbox(_) => {
                let posts = s.bugs.outbox().map_err(bug_error)?;
                R::HostBugOutbox(api::HostBugOutboxResult {
                    posts: posts
                        .into_iter()
                        .map(|(fingerprint, version, url, body)| api::host_bug_outbox_result::Post {
                            fingerprint,
                            version,
                            url,
                            body: body.into_bytes(),
                        })
                        .collect(),
                })
            }
            Op::HostBugSent(b) => {
                s.bugs.sent(&b.fingerprint, b.ok, &b.fixed_in).map_err(|e| {
                    error::refused("bug/unknown", "No report with this fingerprint waits.").details(e.for_log())
                })?;
                R::Done(api::Done {})
            }
            Op::HostReleaseCheck(c) => R::HostReleaseCheck(release_check(&core, c)?),
            _ => return Err(error::unavailable("this operation in the app with the core 0.6")),
        })
    }
}

/// The core's JSON for bytes that hold JSON, null when empty.
fn json_bytes(b: &[u8], what: &str) -> Result<Value, api::Error> {
    if b.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(b)
        .map_err(|e| error::refused("api/args", &format!("The {what} does not decode.")).details(e.to_string()))
}

/// A bug report's file that could not be read or written.
fn bug_error(e: cbb_member::error::Error) -> api::Error {
    error::failed("bug/files", "The bug report could not be kept.").details(e.for_log())
}

fn push_registration(
    core: &impl Fn(Value) -> Result<Value, api::Error>,
    r: api::HostPushRegistration,
) -> Result<api::HostPushRegistrationResult, api::Error> {
    use api::host_push_registration::Target;
    let opt = |b: &[u8]| (!b.is_empty()).then(|| b64::encode(b));
    let mut args = json!({
        "now_ms": r.now_ms, "restart": r.restart, "kinds": r.kinds,
        "key": opt(&r.key), "send_key": opt(&r.send_key), "slot": opt(&r.slot),
        "face": opt(&r.face), "challenge": opt(&r.challenge),
    });
    if r.highest_seq != 0 {
        put(&mut args, "highest_seq", json!(r.highest_seq));
    }
    if r.env != 0 {
        put(&mut args, "env", json!(r.env));
    }
    match r.target {
        Some(Target::Token(t)) => put(&mut args, "token", json!(b64::encode(&t))),
        Some(Target::Unifiedpush(u)) => put(
            &mut args,
            "unifiedpush",
            json!({ "url": u.url, "p256dh": b64::encode(&u.p256dh), "auth": b64::encode(&u.auth) }),
        ),
        None => {}
    }
    let a = core(json!({ "abi": 1, "op": "push_registration", "args": args }))?;
    Ok(api::HostPushRegistrationResult {
        frame: convert::b64_field(a.at("frame")),
        seq: a.at("seq").as_u64().unwrap_or_default(),
        highest: a.at("highest").as_u64().unwrap_or_default(),
        key_hint: convert::b64_field(a.at("key_hint")),
    })
}

fn push_open(
    core: &impl Fn(Value) -> Result<Value, api::Error>,
    o: api::HostPushOpen,
) -> Result<api::HostPushOpenResult, api::Error> {
    use api::host_push_open_result::{Kind, PushCopy, PushEvent, PushWaits};
    let keys: Vec<Value> = o.keys.iter().map(|k| json!({ "key": b64::encode(&k.key), "seq": k.seq })).collect();
    let origins: Vec<Value> = o
        .origins
        .iter()
        .map(|x| json!({ "key": b64::encode(&x.key), "rights": x.rights, "frozen": x.frozen }))
        .collect();
    let sealing: Vec<Value> =
        o.sealing.iter().map(|x| json!({ "epoch": x.epoch, "secret": b64::encode(&x.secret) })).collect();
    let a = core(json!({ "abi": 1, "op": "push_open", "args": {
        "keys": keys, "body": b64::encode(&o.body), "me": b64::encode(&o.me), "origins": origins, "sealing": sealing,
        "too_old": o.too_old, "halted": o.halted, "hints_only": o.hints_only, "now_ms": o.now_ms, "window_ms": o.window_ms } }))?;
    let id = || convert::b64_field(a.at("id"));
    let origin = || convert::b64_field(a.at("origin"));
    let kind = match a.at("kind").as_str().unwrap_or("hint") {
        "copy" => Kind::Copy(PushCopy {
            id: id(),
            origin: origin(),
            r#type: convert::text(a.at("type")),
            secret: a.at("secret").as_bool().unwrap_or(false),
            ttl_ms: a.at("ttl_ms").as_u64().unwrap_or_default(),
            text: convert::text(a.at("text")),
        }),
        "waits" => Kind::Waits(PushWaits { id: id(), origin: origin() }),
        "event" => Kind::Event(PushEvent {
            id: id(),
            event: a.at("event").as_u64().unwrap_or_default(),
            device: convert::b64_field(a.at("device")),
            time_ms: a.at("time_ms").as_u64().unwrap_or_default(),
        }),
        _ => Kind::Hint(true),
    };
    Ok(api::HostPushOpenResult { key_index: a.at("key_index").as_u64().unwrap_or_default() as u32, kind: Some(kind) })
}

fn release_check(
    core: &impl Fn(Value) -> Result<Value, api::Error>,
    c: api::HostReleaseCheck,
) -> Result<api::HostReleaseCheckResult, api::Error> {
    use api::host_release_check::What;
    let mut args = json!({ "now_ms": c.now_ms, "name": c.name });
    let seen = json_bytes(&c.seen, "seen state")?;
    if !seen.is_null() {
        put(&mut args, "seen", seen);
    }
    if !c.keys.is_empty() {
        put(&mut args, "keys", json!(b64::encode(&c.keys)));
    }
    if !c.channel.is_empty() {
        put(&mut args, "channel", json!(b64::encode(&c.channel)));
    }
    if !c.roots.is_empty() {
        let roots: Vec<Value> = c
            .roots
            .iter()
            .map(|r| json!({ "alg": r.alg, "key": b64::encode(&r.key), "name": r.name, "use": r.r#use }))
            .collect();
        put(&mut args, "roots", json!(roots));
    }
    let op = match c.what {
        Some(What::Release(r)) => {
            put(&mut args, "release", json!(b64::encode(&r)));
            "release_check"
        }
        Some(What::Status(st)) => {
            put(&mut args, "status", json!(b64::encode(&st)));
            "release_check_status"
        }
        // Without keys.json, the signed entry points as members pass them.
        Some(What::Entries(e)) => {
            put(&mut args, if c.keys.is_empty() { "set" } else { "entries" }, json!(b64::encode(&e)));
            "release_check_entries"
        }
        None => return Err(error::refused("api/args", "The check names no file.")),
    };
    let a = core(json!({ "abi": 1, "op": op, "args": args }))?;
    Ok(api::HostReleaseCheckResult {
        value: a.at("value").to_string().into_bytes(),
        seen: a.at("seen").to_string().into_bytes(),
    })
}

#[cfg(test)]
mod tests;

/// A change of the group that the group's rules refused on this device (an
/// admin action the records do not allow now): `group/refused`, so that
/// the apps say so instead of what a refused pairing means; the core's
/// words stay in the message and details.
fn group_refused(e: api::Error) -> api::Error {
    if e.code == "core/refused" { api::Error { code: "group/refused".into(), ..e } } else { e }
}
