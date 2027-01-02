// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The fake engine (docs/api.md, "The fake engine"): a group held in memory,
//! scripted by a scenario, for the apps' tests, previews and screenshots.
//! It speaks the same API through the same dispatcher and ffi functions as
//! the real engines, so an app runs on it unchanged. It keeps the rules a
//! screen depends on (who may do what, what an answer a process takes), and
//! nothing leaves the process.
//!
//! Scenarios: `no_group` (a new device: join or create a group), `member`
//! (a phone in a group a Mac holds), `root` (a phone holding the group, with
//! an admin Mac). A process takes its scripted steps on `process.next`, or by
//! itself every `step_ms`; a step that needs the person waits for
//! `process.answer`. A process that ended keeps its last state until
//! `process.close`.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::Duration;

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::{self as api, event, process_state::State as Ps, request::Op, response::Result as R};

use crate::error::{self, Details};
use cbb_core::mailbox::address::Address;
use cbb_core::refusal;

use crate::{Answer, Engine, Events, capability};

/// The fake clock: every time the fake answers is measured from here.
pub const NOW_MS: u64 = 1_800_000_000_000;

const COPY_TTL_MS: u64 = 300_000;
const SECRET_TTL_MS: u64 = 60_000;
const GROUP: &str = "7f3a 91c2 0b44 e8d1";
const FINGERPRINT: &str = "31415 92653 58979 32384 62643 38327";
/// The digits that a new device shows.
const DIGITS: &str = "12345678";
/// The request of a new device whose code an admin brought.
const REQUEST: &str = "fake";

fn id(n: u8) -> Vec<u8> {
    vec![n; 16]
}

#[derive(Clone)]
struct Dev {
    id: Vec<u8>,
    name: String,
    kind: api::DeviceKind,
    os: String,
    online: bool,
    root: bool,
    admin: bool,
    /// Its owner took it off the devices that keep a copy of the group.
    no_copy: bool,
    /// What this admin brings comes in without a question.
    adds_alone: bool,
    /// Its person turned remote paste off there.
    paste_off: bool,
    rights: api::Rights,
    display_name: String,
}

impl Dev {
    fn new(n: u8, name: &str, kind: api::DeviceKind, os: &str) -> Dev {
        Dev {
            id: id(n),
            name: name.into(),
            kind,
            os: os.into(),
            online: true,
            root: false,
            admin: false,
            no_copy: false,
            adds_alone: false,
            paste_off: false,
            rights: api::Rights { read: true, publish: true, secrets: true },
            display_name: String::new(),
        }
    }

    /// Whether it is of a kind that keeps a copy of the group: a phone or a
    /// computer, which alone take files too.
    fn keeps_copy(&self) -> bool {
        matches!(self.kind, api::DeviceKind::Computer | api::DeviceKind::Phone)
    }

    fn r(&self) -> api::DeviceRef {
        api::DeviceRef { id: self.id.clone(), name: self.name.clone() }
    }
}

/// One step of a process: the state, and whether it waits for the person.
struct Step {
    state: Ps,
    waits: bool,
}

struct Process {
    kind: Kind,
    version: u64,
    state: Ps,
    waits: bool,
    script: VecDeque<Step>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    AddDevice,
    Join,
    Invite,
    CreateGroup,
    ChangeRoot,
}

fn why_closed() -> api::Why {
    api::Why { code: "group_closed".into(), level: api::why::Level::Stop as i32, ..Default::default() }
}

struct State {
    in_group: bool,
    /// The person closed the group on this device, its main one.
    closed: bool,
    /// This device's system lost the keys of the group owner.
    key_lost: bool,
    me: usize,
    devices: Vec<Dev>,
    current: Option<api::Copy>,
    /// The files that wait here for the person.
    files: Vec<api::Files>,
    /// Those on their way to another device.
    moving: Vec<api::FilesMoving>,
    /// This device took the current copy into its clipboard.
    taken: bool,
    standing: api::Standing,
    copy_ttl_ms: u64,
    secret_ttl_ms: u64,
    admins_alone: bool,
    root_generation: u64,
    away: bool,
    /// The group's own server, unless it uses the project's.
    server: Option<Address>,
    settings: api::Settings,
    processes: BTreeMap<String, Process>,
    /// The devices that leave with the change of the main device.
    left_out: Vec<Vec<u8>>,
    next_process: u64,
    next_copy: u8,
    /// The place of the last copy.
    place: u64,
    next_device: u8,
    /// The bug report that waits for the person's answer.
    bug: Option<api::EngineBugResult>,
    /// The devices the app's own link reaches now (host.near).
    near: Vec<Vec<u8>>,
    /// A rename changes the device's own name, as on the core 0.6.
    renames_name: bool,
}

impl State {
    fn me(&self) -> &Dev {
        &self.devices[self.me]
    }

    fn role(&self) -> Role {
        match self.me() {
            _ if !self.in_group => Role::Unspecified,
            d if d.root => Role::Root,
            d if d.admin => Role::Admin,
            _ => Role::Member,
        }
    }

    fn in_group(&self) -> Result<(), api::Error> {
        if self.in_group { Ok(()) } else { Err(error::no_group()) }
    }

    /// A group that goes on.
    fn open(&self) -> Result<(), api::Error> {
        self.in_group()?;
        if self.closed { Err(error::group_closed()) } else { Ok(()) }
    }

    /// The keys of the group owner, which close the group and remove a device.
    fn owner_key(&self) -> Result<(), api::Error> {
        if self.key_lost {
            return Err(error::refused("records/key_lost", "This device's security chip does not have the key."));
        }
        Ok(())
    }

    fn root(&self) -> Result<(), api::Error> {
        self.open()?;
        if self.me().root { Ok(()) } else { Err(error::not_root()) }
    }

    fn admin(&self) -> Result<(), api::Error> {
        self.open()?;
        let me = self.me();
        if me.root || me.admin { Ok(()) } else { Err(error::not_admin()) }
    }

    /// Another device of the group, by its ID.
    fn other(&self, device: &[u8]) -> Result<usize, api::Error> {
        let i = self
            .devices
            .iter()
            .position(|d| d.id == device)
            .ok_or_else(|| error::refused("devices/unknown", "There is no such device in the group."))?;
        if i == self.me {
            return Err(error::refused("devices/self", "This device cannot do this to itself."));
        }
        Ok(i)
    }

    fn device(&self, d: &Dev) -> api::Device {
        // Offline in the group but reached by the app's own link: online
        // and near, as the engine on the core says.
        let near = !d.online && d.id != self.me().id && self.near.contains(&d.id);
        api::Device {
            id: d.id.clone(),
            name: d.name.clone(),
            display_name: d.display_name.clone(),
            kind: d.kind as i32,
            os: d.os.clone(),
            form: if d.kind == api::DeviceKind::Computer { "laptop" } else { "phone" }.into(),
            online: d.online || near,
            near,
            last_seen_ms: if d.online { NOW_MS } else { NOW_MS - 3_600_000 },
            root: d.root,
            admin: d.admin,
            rights: Some(d.rights),
            key: api::KeyLevel::KeyHardware as i32,
            self_: d.id == self.me().id,
            actions: self.actions(d),
            adds_alone: d.adds_alone,
            ..Default::default()
        }
    }

    /// What this device may do to d, by the rules the real engine's list
    /// carries (`roster::actions` of the member).
    fn actions(&self, d: &Dev) -> Vec<String> {
        let me = self.me();
        if self.closed {
            return Vec::new();
        }
        let (root, admin) = (me.root, me.root || me.admin);
        let this = d.id == me.id;
        let mut out: Vec<&str> = Vec::new();
        if admin {
            out.push("rename");
        }
        if !this && admin && !d.root {
            out.push("remove");
        }
        if root && !this && !d.root {
            out.push(if d.admin { "take_admin" } else { "make_admin" });
            if d.keeps_copy() {
                out.push(if d.no_copy { "keep_copy" } else { "drop_copy" });
            }
            if d.adds_alone {
                out.push("ask_again");
            }
        }
        // Any device does these to another one that hears it now.
        if !this && d.online {
            out.push("mute");
            if d.kind == api::DeviceKind::Computer {
                out.extend((!d.paste_off).then_some("paste"));
                out.push("actions");
            }
            if d.keeps_copy() {
                out.push("send_files");
            }
        }
        out.into_iter().map(str::to_string).collect()
    }

    fn snapshot(&self) -> api::GroupSnapshotResult {
        let root = self.devices.iter().find(|d| d.root).map(Dev::r);
        api::GroupSnapshotResult {
            group: if self.in_group { GROUP.into() } else { String::new() },
            root,
            root_generation: self.root_generation,
            role: self.role() as i32,
            rights: Some(self.me().rights),
            halted: self.closed,
            copy_ttl_ms: self.copy_ttl_ms,
            secret_ttl_ms: self.secret_ttl_ms,
            admins_alone: self.admins_alone,
            key_level: api::KeyLevel::KeyHardware as i32,
            ..Default::default()
        }
    }

    fn copy(&mut self, kind: api::CopyKind, text: String, media: Vec<api::MediaPart>) -> api::Copy {
        self.next_copy = self.next_copy.wrapping_add(1);
        self.place += 1;
        let ttl_ms = if kind == api::CopyKind::Secret { self.secret_ttl_ms } else { self.copy_ttl_ms };
        let copy = api::Copy {
            id: vec![self.next_copy; 32],
            origin: Some(self.me().r()),
            kind: kind as i32,
            text,
            media,
            ttl_ms,
            place: self.place,
            ..Default::default()
        };
        self.current = Some(copy.clone());
        // This device's own copy is in its clipboard already.
        self.taken = true;
        copy
    }
}

fn scenario(name: &str, my_name: &str, my_os: &str) -> Result<State, api::Error> {
    let kind =
        if matches!(my_os, "macos" | "windows" | "linux") { api::DeviceKind::Computer } else { api::DeviceKind::Phone };
    let mut me = Dev::new(1, if my_name.is_empty() { "This device" } else { my_name }, kind, my_os);
    let mut mac = Dev::new(2, "Mac", api::DeviceKind::Computer, "macos");
    let mut office = Dev::new(3, "Office PC", api::DeviceKind::Computer, "windows");
    office.online = false;
    let (in_group, devices) = match name {
        "no_group" => (false, vec![me]),
        "member" | "admin" => {
            me.admin = name == "admin";
            mac.root = true;
            mac.paste_off = true;
            (true, vec![me, mac, office])
        }
        "root" | "root_key_lost" => {
            me.root = true;
            mac.admin = true;
            (true, vec![me, mac, office])
        }
        other => {
            return Err(error::refused("engine/scenario", "The fake engine has no such scenario.")
                .details(format!("scenario {other:?}; known: no_group, member, admin, root, root_key_lost")));
        }
    };
    let current = in_group.then(|| api::Copy {
        id: vec![0xc0; 32],
        origin: Some(devices[1].r()),
        age_ms: 90_000,
        kind: api::CopyKind::Text as i32,
        text: "Hello from the Mac".into(),
        ttl_ms: COPY_TTL_MS,
        place: 1,
        ..Default::default()
    });
    let part = |kind: &str, path: &str, size| api::MediaPart {
        r#type: kind.into(),
        path: path.into(),
        size,
        ..Default::default()
    };
    let files = (name == "member").then(|| api::Files {
        id: vec![0xf1; 16],
        origin: Some(devices[1].r()),
        parts: vec![part("", "Trip/beach.jpg", 2_400_000), part("", "Trip/plan.pdf", 180_000)],
        time_ms: NOW_MS - 300_000,
    });
    Ok(State {
        in_group,
        closed: false,
        key_lost: name == "root_key_lost",
        me: 0,
        devices,
        current,
        files: files.into_iter().collect(),
        moving: Vec::new(),
        taken: false,
        standing: api::Standing::default(),
        copy_ttl_ms: COPY_TTL_MS,
        secret_ttl_ms: SECRET_TTL_MS,
        admins_alone: false,
        root_generation: u64::from(in_group),
        away: false,
        server: None,
        settings: api::Settings { max_copy: 200 << 20, max_copy_away: 20 << 20 },
        processes: BTreeMap::new(),
        next_process: 0,
        next_copy: 0,
        place: 1,
        left_out: Vec::new(),
        next_device: 10,
        bug: None,
        near: Vec::new(),
        renames_name: false,
    })
}

struct Inner {
    st: Mutex<State>,
    events: Events,
    closed: AtomicBool,
    /// How long files take for each tenth of them.
    step: Duration,
    /// What the fake calls when the app's state may have changed.
    poke: Mutex<Option<crate::state::Poke>>,
    /// Holds the other devices' answers, for the tests.
    gate: Mutex<Gate>,
    opened: std::sync::Condvar,
}

/// The other devices' answers to a command: at once, or
/// held until the test lets them go with a yes or a no.
#[derive(Default)]
struct Gate {
    held: bool,
    /// Bumped by each letting go.
    round: u64,
    yes: bool,
}

/// The fake engine.
pub struct Fake {
    inner: Arc<Inner>,
}

impl Fake {
    /// A fake engine on a scenario; `name` and `os` are this device's.
    pub fn new(cfg: &api::engine_config::Fake, name: &str, os: &str, events: Events) -> Result<Fake, api::Error> {
        let st = scenario(&cfg.scenario, name, os)?;
        let inner = Arc::new(Inner {
            st: Mutex::new(st),
            events,
            closed: AtomicBool::new(false),
            step: Duration::from_millis(cfg.step_ms.into()),
            poke: Mutex::new(None),
            gate: Mutex::new(Gate::default()),
            opened: std::sync::Condvar::new(),
        });
        if cfg.step_ms > 0 {
            let weak = Arc::downgrade(&inner);
            let every = Duration::from_millis(cfg.step_ms.into());
            std::thread::Builder::new()
                .name("cbb-fake-steps".into())
                .spawn(move || steps(&weak, every))
                .map_err(|e| error::bug("engine/thread", e.to_string()))?;
        }
        Ok(Fake { inner })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.inner.st.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn emit(&self, events: Vec<api::Event>) {
        for e in events {
            (self.inner.events)(e);
        }
        self.poke();
    }

    fn poke(&self) {
        let poke = self.inner.poke.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        if let Some(p) = poke {
            p();
        }
    }

    /// For the tests: a rename changes the device's own name and leaves
    /// its display name empty, as an engine on the core 0.6 shows it.
    pub fn rename_as_core_06(&self) {
        self.lock().renames_name = true;
    }

    /// For the tests: another device comes online or goes.
    pub fn set_online(&self, device: &[u8], online: bool) {
        if let Some(d) = self.lock().devices.iter_mut().find(|d| d.id == device) {
            d.online = online;
        }
        self.poke();
    }

    /// For the tests: the main device of the group becomes `device`.
    pub fn move_root(&self, device: &[u8]) {
        let mut st = self.lock();
        for d in &mut st.devices {
            d.root = d.id == device;
        }
        st.root_generation += 1;
        drop(st);
        self.poke();
    }

    /// For the tests: the other devices' answers wait until
    /// [`Fake::answer_now`].
    pub fn hold_answers(&self) {
        self.inner.gate.lock().unwrap_or_else(std::sync::PoisonError::into_inner).held = true;
    }

    /// For the tests: the answers held go, done with yes, refused without;
    /// the next ones come at once.
    pub fn answer_now(&self, yes: bool) {
        let mut g = self.inner.gate.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        g.held = false;
        g.yes = yes;
        g.round += 1;
        self.inner.opened.notify_all();
    }

    /// Waits while the answers are held; true when the device does it.
    fn device_answers(&self) -> bool {
        let mut g = self.inner.gate.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !g.held {
            return true;
        }
        let round = g.round;
        while g.round == round {
            g = self.inner.opened.wait(g).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        g.yes
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.inner.closed.store(true, Ordering::Relaxed);
    }
}

/// Moves every process that does not wait for the person one step on.
fn steps(inner: &Weak<Inner>, every: Duration) {
    loop {
        std::thread::sleep(every);
        let Some(inner) = inner.upgrade() else { return };
        if inner.closed.load(Ordering::Relaxed) {
            return;
        }
        let mut out = Vec::new();
        {
            let mut st = inner.st.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let names: Vec<String> = st.processes.keys().cloned().collect();
            for p in names {
                if let Some(e) = advance(&mut st, &p) {
                    out.push(e);
                }
            }
        }
        for e in out {
            (inner.events)(e);
        }
    }
}

fn state_of(name: &str, p: &Process) -> api::ProcessState {
    api::ProcessState { process: name.into(), version: p.version, state: Some(p.state.clone()) }
}

fn process_event(name: &str, p: &Process) -> api::Event {
    api::Event { event: Some(event::Event::Process(state_of(name, p))) }
}

/// Sets a process to its next state and applies what reaching it does.
fn enter(st: &mut State, name: &str, next: Step) -> Option<api::Event> {
    let (kind, state) = {
        let p = st.processes.get_mut(name)?;
        p.version += 1;
        p.state = next.state;
        p.waits = next.waits;
        if ended(&p.state) {
            p.script.clear();
        }
        (p.kind, p.state.clone())
    };
    if let Ps::Done(_) = state {
        finish(st, kind);
    }
    st.processes.get(name).map(|p| process_event(name, p))
}

/// The next scripted step of a process, unless it waits for the person.
fn advance(st: &mut State, name: &str) -> Option<api::Event> {
    let p = st.processes.get_mut(name)?;
    if p.waits {
        return None;
    }
    let next = p.script.pop_front()?;
    enter(st, name, next)
}

/// What a finished process changes in the group.
fn finish(st: &mut State, kind: Kind) {
    match kind {
        Kind::AddDevice | Kind::Invite => {
            st.next_device = st.next_device.wrapping_add(1);
            st.devices.push(Dev::new(st.next_device, "Pixel", api::DeviceKind::Phone, "android"));
        }
        Kind::Join => {
            st.devices.truncate(1);
            st.devices.push(mac());
            st.in_group = true;
            st.root_generation = 1;
        }
        // The person kept the recovery sheet, so the group stays
        // (process.proto, CreateGroup).
        Kind::CreateGroup => {
            st.devices.truncate(1);
            st.devices[0].root = true;
            st.in_group = true;
            st.root_generation = 1;
        }
        Kind::ChangeRoot => {
            if !st.in_group {
                st.devices.truncate(1);
                st.devices.push(mac());
                st.in_group = true;
            }
            let me = st.me().id.clone();
            let out = std::mem::take(&mut st.left_out);
            st.devices.retain(|d| d.id == me || !out.contains(&d.id));
            for (place, d) in st.devices.iter_mut().enumerate() {
                d.root = d.id == me;
                if d.root {
                    d.admin = false;
                    st.me = place;
                }
            }
            st.root_generation += 1;
        }
    }
}

/// The main device of the group that this one joins or takes over.
fn mac() -> Dev {
    let mut mac = Dev::new(2, "Mac", api::DeviceKind::Computer, "macos");
    mac.root = true;
    mac
}

/// The recovery key of a group.
fn sheet() -> Ps {
    Ps::ShowRecovery(api::process_state::ShowRecovery {
        text: vec![
            "ABCD EFGH IJKL MNOP".into(),
            "QRST UVWX YZ23 4567".into(),
            "ABCD EFGH IJKL MNOP".into(),
            "QRST UVWX YZ23 4567".into(),
        ],
        qr: "cbb://recovery#fake".into(),
        modules: Vec::new(),
    })
}

/// A failure after which the person may try again is no end.
fn ended(state: &Ps) -> bool {
    match state {
        Ps::Done(_) | Ps::Closed(_) => true,
        Ps::Failed(f) => !f.retry,
        _ => false,
    }
}

fn step(state: Ps) -> Step {
    Step { state, waits: false }
}

fn waits(state: Ps) -> Step {
    Step { state, waits: true }
}

fn confirm(name: &str, by: Option<api::DeviceRef>) -> Ps {
    Ps::Confirm(api::process_state::Confirm {
        name: name.into(),
        fingerprint: FINGERPRINT.into(),
        accepted_by: by,
        key: api::KeyLevel::KeyHardware as i32,
        kind: api::DeviceKind::Phone as i32,
        then_alone: false,
        agreed: false,
    })
}

fn done(device: api::DeviceRef, by: Option<api::DeviceRef>, generation: u64) -> Ps {
    Ps::Done(api::process_state::Done {
        device: Some(device),
        group: GROUP.into(),
        admitted_by: by,
        root_generation: generation,
    })
}

/// The steps of a process, the first one included.
fn script(st: &State, kind: &api::process_open::Kind) -> Result<(Kind, Vec<Step>), api::Error> {
    use api::process_open::{Kind as K, join::Code};
    use api::process_state as s;
    let pixel = api::DeviceRef { id: id(st.next_device.wrapping_add(1)), name: "Pixel".into() };
    let me = st.me().r();
    Ok(match kind {
        K::AddDevice(a) => {
            st.admin()?;
            let looks = !a.joiner.is_empty() || !a.digits.is_empty();
            let main = st.devices.iter().find(|d| d.root).map(Dev::r);
            let first = if !st.me().root && !looks {
                return Ok((Kind::AddDevice, vec![waits(Ps::NeedCode(s::NeedCode {}))]));
            } else if !looks {
                Ps::ShowCode(s::ShowCode {
                    qr: "cbb://pair?fake".into(),
                    expires_ms: NOW_MS + 300_000,
                    ..Default::default()
                })
            } else if a.joiner.starts_with("cbb://joiner?") || a.digits == DIGITS {
                if !st.me().root {
                    // The person at the main device decides.
                    use s::carried::Stage;
                    let at = |stage: Stage, name: &str| {
                        step(Ps::Carried(s::Carried { main: main.clone(), stage: stage as i32, name: name.into() }))
                    };
                    let added = step(done(pixel, main.clone(), st.root_generation));
                    return Ok((Kind::AddDevice, vec![at(Stage::Looks, ""), at(Stage::Asks, "Pixel"), added]));
                }
                Ps::Connecting(Default::default())
            } else {
                let e = error::failed("join/wrong_digits", "These are not the digits of the new device.");
                return Ok((Kind::AddDevice, vec![waits(Ps::Failed(s::Failed { error: Some(e), retry: true }))]));
            };
            let connecting = Ps::Connecting(s::Connecting { name: "Pixel".into(), carried: false });
            let added = done(pixel, Some(me), st.root_generation);
            (Kind::AddDevice, vec![step(first), waits(confirm("Pixel", None)), step(connecting), step(added)])
        }
        K::Invite(_) => {
            st.root()?;
            let code = Ps::ShowCode(s::ShowCode {
                invite: "cbb://join#fake".into(),
                expires_ms: NOW_MS + 3_600_000,
                ..Default::default()
            });
            let connecting = Ps::Connecting(s::Connecting { name: "Pixel".into(), carried: false });
            let added = done(pixel, Some(me), st.root_generation);
            (Kind::Invite, vec![step(code), step(connecting), waits(confirm("Pixel", None)), step(added)])
        }
        K::Join(j) => {
            if st.in_group {
                return Err(error::refused("group/already", "This device is already in a group."));
            }
            if j.code.is_none() {
                return Err(error::refused("api/args", "Give the code to join with."));
            }
            let mac = api::DeviceRef { id: id(2), name: "Mac".into() };
            let mut steps = match &j.code {
                Some(Code::OwnCode(_)) => vec![step(Ps::ShowCode(s::ShowCode {
                    qr: "cbb://joiner?fake".into(),
                    digits: DIGITS.into(),
                    expires_ms: NOW_MS + 600_000,
                    ..Default::default()
                }))],
                Some(Code::Digits(_)) => {
                    let m = "Type the digits of the new device on the main device of the group.";
                    return Err(error::refused("join/host_digits", m));
                }
                Some(Code::Invite(_)) if !j.consent => {
                    let m = "Agree to reach a server on the internet first.";
                    return Err(error::refused("away/consent", m));
                }
                Some(Code::Invite(_)) => vec![
                    step(Ps::Starting(s::Starting {})),
                    step(Ps::Connecting(s::Connecting { name: "Mac".into(), carried: false })),
                    step(Ps::ShowFingerprint(s::ShowFingerprint { fingerprint: FINGERPRINT.into() })),
                ],
                _ => vec![step(Ps::Connecting(Default::default()))],
            };
            if !matches!(j.code, Some(Code::Invite(_))) {
                steps.push(step(Ps::SentToRoot(s::SentToRoot { name: "Mac".into() })));
            }
            steps.push(step(done(me, Some(mac), 1)));
            (Kind::Join, steps)
        }
        K::CreateGroup(_) => {
            if st.in_group {
                return Err(error::refused("group/already", "This device is already in a group."));
            }
            (Kind::CreateGroup, vec![waits(sheet()), step(done(me, None, 1))])
        }
        K::ChangeRoot(_) => {
            if st.me().root {
                return Err(error::refused("move/host", "This device is the group's main device already."));
            }
            let row = |d: &Dev| s::preview::Row {
                device: Some(d.r()),
                os: d.os.clone(),
                outcome: "stays".into(),
                main: d.root,
                me: d.id == st.me().id,
            };
            let mut rows: Vec<_> = st.devices.iter().map(row).collect();
            if !st.in_group {
                rows = vec![row(&mac()), row(st.me())];
            }
            let preview = s::Preview { rows, made_ms: NOW_MS - 3_600_000, from: "Mac".into(), ..Default::default() };
            let steps = vec![
                waits(Ps::NeedKey(s::NeedKey {})),
                waits(Ps::Preview(preview)),
                waits(sheet()),
                step(done(me, None, st.root_generation + 1)),
            ];
            (Kind::ChangeRoot, steps)
        }
        K::AdmitRequest(a) => {
            st.root()?;
            if a.request != REQUEST {
                return Err(error::refused("join/request_over", "This request is over. Add the device again."));
            }
            let by = st.devices.iter().find(|d| d.admin).map(Dev::r);
            let connecting = Ps::Connecting(s::Connecting { name: "Pixel".into(), carried: false });
            let added = done(pixel, Some(me), st.root_generation);
            (Kind::AddDevice, vec![waits(confirm("Pixel", by)), step(connecting), step(added)])
        }
    })
}

impl Fake {
    fn open(&self, o: api::ProcessOpen) -> Answer {
        let kind = o.kind.ok_or_else(|| error::refused("api/args", "Say which process to open."))?;
        let (result, events) = {
            let mut st = self.lock();
            if !o.replaces.is_empty() {
                if st.processes.get(&o.replaces).is_none_or(|p| ended(&p.state)) {
                    return Err(error::refused("process/unknown", "There is no such process."));
                }
                st.processes.remove(&o.replaces);
            }
            let (kind, steps) = script(&st, &kind)?;
            let mut steps = VecDeque::from(steps);
            let first = steps.pop_front().ok_or_else(|| error::bug("engine/script", "a process without steps"))?;
            st.next_process += 1;
            let name = format!("p{}", st.next_process);
            let p = Process { kind, version: 1, state: first.state, waits: first.waits, script: steps };
            let result = api::ProcessOpenResult { process: name.clone(), state: Some(state_of(&name, &p)) };
            st.processes.insert(name, p);
            (result, Vec::new())
        };
        self.emit(events);
        Ok(R::ProcessOpen(result))
    }

    fn answer(&self, a: api::ProcessAnswer) -> Answer {
        use api::process_answer::Answer as A;
        let answer = a.answer.ok_or_else(|| error::refused("api/args", "Give the answer."))?;
        let (result, events) = {
            let mut st = self.lock();
            let p = st
                .processes
                .get(&a.process)
                .ok_or_else(|| error::refused("process/unknown", "There is no such process."))?;
            let fits = matches!(
                (&p.state, &answer),
                (Ps::Confirm(_), A::Confirm(_))
                    | (Ps::ShowRecovery(_), A::Saved(true) | A::Card(_) | A::Skip(true))
                    | (Ps::NeedKey(_), A::Sheet(_) | A::Card(_))
                    | (Ps::Preview(_), A::LeaveOut(_) | A::Confirm(true))
            );
            if !fits || !p.waits {
                return Err(error::refused("process/answer", "This step does not take that answer."));
            }
            // A confirm answers the question or the list it names by version,
            // never a later one.
            if matches!(answer, A::Confirm(_)) && a.version != p.version {
                return Err(error::refused(
                    "process/stale",
                    "The question this answers has changed: answer the one shown now.",
                ));
            }
            let mut events = Vec::new();
            let next = if matches!((&p.kind, &answer), (Kind::Invite, A::Confirm(false))) {
                // Who has the text came once: it serves nobody after that.
                let m = "The device was not let in, and the invitation is no longer valid. Make a new one.";
                let error = Some(error::failed("join/invite_refused", m));
                step(Ps::Failed(api::process_state::Failed { error, retry: false }))
            } else if matches!(answer, A::Confirm(false)) {
                let brought = matches!(&p.state, Ps::Confirm(c) if c.accepted_by.is_some());
                let reason = if brought { "refused" } else { "declined" };
                step(Ps::Closed(api::process_state::Closed { reason: reason.into() }))
            } else if let (Ps::Preview(shown), A::LeaveOut(l)) = (&p.state, &answer) {
                // The preview again, with the devices left out marked so;
                // the yes that follows writes it.
                let mut again = shown.clone();
                for row in &mut again.rows {
                    let id = row.device.as_ref().map(|d| d.id.clone()).unwrap_or_default();
                    if l.devices.contains(&id) {
                        row.outcome = "out".into();
                    } else if row.outcome == "out" {
                        row.outcome = "stays".into();
                    }
                }
                st.left_out = l.devices.clone();
                waits(Ps::Preview(again))
            } else {
                let p = st.processes.get_mut(&a.process).ok_or_else(|| error::bug("engine/process", "lost"))?;
                p.waits = false;
                p.script.pop_front().ok_or_else(|| error::bug("engine/script", "no step after an answer"))?
            };
            events.extend(enter(&mut st, &a.process, next));
            (R::Done(api::Done {}), events)
        };
        self.emit(events);
        Ok(result)
    }

    fn next(&self, n: api::ProcessNext) -> Answer {
        let (result, events) = {
            let mut st = self.lock();
            let p = st
                .processes
                .get(&n.process)
                .ok_or_else(|| error::refused("process/unknown", "There is no such process."))?;
            let mut events = Vec::new();
            if p.version <= n.version {
                events.extend(advance(&mut st, &n.process));
            }
            let p = st.processes.get(&n.process).ok_or_else(|| error::bug("engine/process", "lost"))?;
            let state = state_of(&n.process, p);
            (R::ProcessState(state), events)
        };
        self.emit(events);
        Ok(result)
    }

    fn close(&self, c: api::ProcessClose) -> Answer {
        let events = {
            let mut st = self.lock();
            let p = st
                .processes
                .get(&c.process)
                .ok_or_else(|| error::refused("process/unknown", "There is no such process."))?;
            let ended = ended(&p.state);
            let closed = step(Ps::Closed(api::process_state::Closed { reason: "closed".into() }));
            let events = if ended { Vec::new() } else { enter(&mut st, &c.process, closed).into_iter().collect() };
            st.processes.remove(&c.process);
            events
        };
        self.emit(events);
        Ok(R::Done(api::Done {}))
    }

    fn command(&self, c: api::CommandSend) -> Answer {
        use api::command_send::Command as C;
        if !self.device_answers() {
            return Err(error::command_refused(refusal::PASTE_OFF, "the device's person turned this off"));
        }
        let st = self.lock();
        let command = c.command.ok_or_else(|| error::refused("api/args", "Say which command to send."))?;
        match command {
            C::Attest(_) => st.root()?,
            _ => st.in_group()?,
        }
        let i = st.other(&c.device)?;
        if !st.devices[i].online {
            return Err(error::command_not_done("the device is offline"));
        }
        Ok(R::Done(api::Done {}))
    }

    /// The parts as if they were saved into the folder `into`.
    fn saved(parts: &[api::MediaPart], into: &str) -> R {
        let into = into.trim_end_matches('/');
        let parts = parts.iter().map(|p| api::MediaPart { file: format!("{into}/{}", p.path), ..p.clone() });
        R::ClipMedia(api::ClipMediaResult { parts: parts.collect() })
    }

    /// The files of other devices that wait here, in a group or not.
    fn waiting(&self, op: &Op) -> Option<Answer> {
        let mut st = self.lock();
        let gone = || Err(error::refused("clip/gone", "These files are no longer here."));
        match op {
            Op::ClipFiles(_) => {
                Some(Ok(R::ClipFiles(api::ClipFilesResult { files: st.files.clone(), moving: st.moving.clone() })))
            }
            Op::ClipFilesTook(t) => {
                let there = st.files.extract_if(.., |f| f.id == t.id).next();
                Some(there.map_or_else(gone, |_| Ok(R::Done(api::Done {}))))
            }
            Op::ClipMedia(m) => st.files.iter().find(|f| f.id == m.copy).map(|f| Ok(Self::saved(&f.parts, &m.into))),
            _ => None,
        }
    }

    /// Files go to another device: by a tenth, until half of them wait for its
    /// answer, and then the rest.
    fn sends(&self, moving: api::FilesMoving) -> Result<(), api::Error> {
        let tell = |done: Option<u64>| {
            if moving.total == 0 {
                return;
            }
            let moving = {
                let mut st = self.lock();
                st.moving.retain(|f| f.id != moving.id);
                st.moving.extend(done.map(|done| api::FilesMoving { done, ..moving.clone() }));
                st.moving.clone()
            };
            let moving = api::ClipFilesMoving { moving };
            self.emit(vec![api::Event { event: Some(event::Event::ClipFilesMoving(moving)) }]);
        };
        let mut answers = true;
        for tenth in 0..10 {
            tell(Some(moving.total.saturating_mul(tenth) / 10));
            std::thread::sleep(self.inner.step);
            if tenth == 5 {
                answers = self.device_answers();
            }
            if !answers {
                break;
            }
        }
        tell(None);
        if answers { Ok(()) } else { Err(error::command_not_done("the device did not answer")) }
    }

    fn clip(&self, op: Op) -> Answer {
        if let Some(answer) = self.waiting(&op) {
            return answer;
        }
        let mut st = self.lock();
        st.in_group()?;
        Ok(match op {
            Op::ClipSend(s) => {
                if !st.me().rights.publish {
                    return Err(error::refused("rights/publish", "This device may not send copies."));
                }
                let kind = if s.secret { api::CopyKind::Secret } else { api::CopyKind::Text };
                R::ClipSend(api::ClipSendResult { copy: Some(st.copy(kind, s.text, Vec::new())) })
            }
            Op::ClipSendMedia(m) => {
                if m.parts.is_empty() {
                    return Err(error::refused("api/args", "Give the images or files to send."));
                }
                let parts: Vec<_> = m
                    .parts
                    .into_iter()
                    .map(|p| api::MediaPart {
                        size: match p.size {
                            0 if p.file.is_empty() => p.data.len() as u64,
                            0 => std::fs::metadata(&p.file).map_or(0, |f| f.len()),
                            size => size,
                        },
                        data: Vec::new(),
                        ..p
                    })
                    .collect();
                // To a device it goes there alone, and nothing changes here.
                if !m.device.is_empty() {
                    let i = st.other(&m.device)?;
                    if !st.devices[i].online {
                        return Err(error::command_not_done("the device is offline"));
                    }
                    st.next_copy = st.next_copy.wrapping_add(1);
                    let moving = api::FilesMoving {
                        id: vec![st.next_copy; 16],
                        device: Some(st.devices[i].r()),
                        total: parts.iter().map(|p| p.size).sum(),
                        ..Default::default()
                    };
                    drop(st);
                    self.sends(moving)?;
                    return Ok(R::ClipSendMedia(api::ClipSendMediaResult { copy: None }));
                }
                R::ClipSendMedia(api::ClipSendMediaResult { copy: Some(st.copy(api::CopyKind::Media, m.text, parts)) })
            }
            Op::ClipCurrent(_) => R::ClipCurrent(api::ClipCurrentResult { copy: st.current.clone() }),
            Op::ClipMedia(m) => {
                let copy = st.current.as_ref().filter(|c| c.id == m.copy && !c.media.is_empty());
                let copy =
                    copy.ok_or_else(|| error::refused("clip/no_media", "This copy holds no images or files."))?;
                Self::saved(&copy.media, &m.into)
            }
            Op::ClipButton(_) | Op::ClipOpened(_) => {
                let copy = st.current.clone().filter(|_| !st.taken);
                R::ClipButton(api::ClipButtonResult { sends: false, copy })
            }
            Op::ClipTook(t) => {
                if st.current.as_ref().is_some_and(|c| c.id == t.copy) {
                    st.taken = true;
                }
                R::Done(api::Done {})
            }
            Op::ClipSync(s) => {
                st.standing.sync_off = !s.on;
                st.standing.sync_off_until_ms = if !s.on && s.for_ms > 0 { NOW_MS + s.for_ms } else { 0 };
                let standing = st.standing.clone();
                drop(st);
                self.emit(vec![api::Event { event: Some(event::Event::ClipStanding(standing.clone())) }]);
                R::Standing(standing)
            }
            Op::ClipStanding(_) => R::Standing(st.standing.clone()),
            _ => return Err(error::bug("engine/route", "not a clipboard operation")),
        })
    }

    fn group(&self, op: Op) -> Answer {
        if matches!(op, Op::AdminsMake(_) | Op::AdminsTake(_)) && !self.device_answers() {
            return Err(error::command_not_done("the device did not take it"));
        }
        let mut st = self.lock();
        let mut changed = false;
        let result = match op {
            Op::GroupSnapshot(_) => R::GroupSnapshot(st.snapshot()),
            Op::GroupNotices(_) => R::GroupNotices(api::GroupNoticesResult::default()),
            Op::GroupDismiss(_) | Op::GroupRootChangeSeen(_) => {
                st.in_group()?;
                R::Done(api::Done {})
            }
            Op::GroupLeave(l) => {
                st.in_group()?;
                let others: Vec<String> =
                    if st.me().root { st.devices[1..].iter().map(|d| d.name.clone()).collect() } else { Vec::new() };
                if l.close && !st.me().root {
                    return Err(error::not_root());
                }
                let goes_on = l.without_closing && st.key_lost;
                if !others.is_empty() && !st.closed && !l.close && !goes_on {
                    return Err(error::root_leaves(&others));
                }
                if !others.is_empty() && l.close {
                    st.owner_key()?;
                    st.closed = true;
                    let shown = st.snapshot();
                    drop(st);
                    self.emit(vec![api::Event { event: Some(event::Event::GroupChanged(shown)) }]);
                    return Ok(R::GroupLeave(api::GroupLeaveResult { closed: true }));
                }
                st.in_group = false;
                st.closed = false;
                st.devices.truncate(1);
                st.devices[0].root = false;
                st.devices[0].admin = false;
                st.current = None;
                R::GroupLeave(api::GroupLeaveResult::default())
            }
            Op::GroupLifetimes(l) => {
                st.admin()?;
                if let Some(ms) = l.copy_ms {
                    if !(60_000..=3_600_000).contains(&ms) {
                        return Err(error::refused("group/lifetime", "A copy lives from 1 minute to 1 hour."));
                    }
                    st.copy_ttl_ms = ms;
                }
                if let Some(ms) = l.secret_ms {
                    if !(5_000..=60_000).contains(&ms) {
                        return Err(error::refused("group/lifetime", "A secret lives from 5 seconds to 1 minute."));
                    }
                    st.secret_ttl_ms = ms;
                }
                changed = true;
                R::GroupLifetimes(api::GroupLifetimesResult { copy_ms: st.copy_ttl_ms, secret_ms: st.secret_ttl_ms })
            }
            Op::RecoveryErase(_) => {
                st.root()?;
                return Err(error::refused("notice/unknown", "There is no such notice."));
            }
            Op::GroupKeyLevel(_) => {
                st.root()?;
                R::GroupKeyLevel(api::GroupKeyLevelResult::default())
            }
            Op::MembersRemove(m) => {
                st.admin()?;
                st.owner_key()?;
                let all: Vec<_> = [&m.device].into_iter().chain(&m.others).collect();
                for d in &all {
                    let i = st.other(d)?;
                    if st.devices[i].root {
                        return Err(error::refused("rights/remove_root", "The main device cannot be removed."));
                    }
                }
                let mut removed = Vec::new();
                for d in all {
                    // One that is named twice is gone.
                    let Ok(i) = st.other(d) else { continue };
                    removed.push(st.devices.remove(i).r());
                }
                changed = true;
                let mut removed = removed.into_iter();
                R::MembersRemove(api::MembersRemoveResult { device: removed.next(), others: removed.collect() })
            }
            Op::MembersRights(m) => {
                st.root()?;
                let i = st.other(&m.device)?;
                let rights = m.rights.ok_or_else(|| error::refused("api/args", "Give the rights."))?;
                st.devices[i].rights = rights;
                changed = true;
                R::MembersRights(api::MembersRightsResult { rights: Some(rights) })
            }
            Op::MembersSecrets(m) => {
                st.root()?;
                let i = st.other(&m.device)?;
                st.devices[i].rights.secrets = m.on;
                changed = true;
                R::Done(api::Done {})
            }
            Op::MembersKeepCopy(k) => {
                st.root()?;
                let i = st.other(&k.device)?;
                st.devices[i].no_copy = !k.on;
                changed = true;
                R::MembersKeepCopy(api::MembersKeepCopyResult { device: Some(st.devices[i].r()) })
            }
            Op::AdminsMake(a) => {
                st.root()?;
                let i = st.other(&a.device)?;
                st.devices[i].admin = true;
                changed = true;
                R::AdminsMake(api::AdminsMakeResult { device: Some(st.devices[i].r()) })
            }
            // The fake's admins got their yes already.
            Op::AdminsAlone(a) => {
                st.root()?;
                st.admins_alone = a.on;
                st.devices.iter_mut().for_each(|d| d.adds_alone = a.on && d.admin);
                changed = true;
                R::AdminsAlone(api::AdminsAloneResult { on: a.on })
            }
            Op::AdminsAskAgain(a) => {
                st.root()?;
                let i = st.other(&a.device)?;
                if !std::mem::take(&mut st.devices[i].adds_alone) {
                    let m = "This device asks you about each device it brings already.";
                    return Err(error::refused("rights/asks", m));
                }
                changed = true;
                R::AdminsAskAgain(api::AdminsAskAgainResult { device: Some(st.devices[i].r()) })
            }
            Op::AdminsTake(a) => {
                st.root()?;
                let i = st.other(&a.device)?;
                if !st.devices[i].admin {
                    return Err(error::refused("rights/take_admin", "This device is no admin."));
                }
                st.devices[i].admin = false;
                changed = true;
                R::AdminsTake(api::AdminsTakeResult { device: Some(st.devices[i].r()) })
            }
            _ => return Err(error::bug("engine/route", "not a group operation")),
        };
        let event = changed.then(|| api::Event { event: Some(event::Event::GroupChanged(st.snapshot())) });
        drop(st);
        self.emit(event.into_iter().collect());
        Ok(result)
    }

    fn devices(&self, op: Op) -> Answer {
        let mut st = self.lock();
        Ok(match op {
            Op::DevicesList(l) => {
                let devices = st.devices.iter().map(|d| st.device(d)).filter(|d| l.offline || d.online || d.self_);
                R::DevicesList(api::DevicesListResult { devices: devices.collect() })
            }
            Op::DevicesView(_) => {
                let others: Vec<&Dev> = st.devices.iter().filter(|d| d.id != st.me().id).collect();
                // This device is always the first tile.
                let tiles = std::iter::once(st.me()).chain(others.iter().copied());
                let tiles = tiles.map(|d| api::Tile { tile: Some(api::tile::Tile::Device(d.id.clone())) });
                R::DevicesView(api::DevicesViewResult {
                    tiles: tiles.collect(),
                    online: others.iter().filter(|d| d.online).count() as u32,
                    others: others.len() as u32,
                    ..Default::default()
                })
            }
            Op::DevicesDisplayName(r) => {
                st.admin()?;
                let name = r.name.trim();
                if name.is_empty() || name.chars().count() > 64 {
                    return Err(error::refused("devices/name", "A name has 1 to 64 characters."));
                }
                let i = st
                    .devices
                    .iter()
                    .position(|d| d.id == r.device)
                    .ok_or_else(|| error::refused("devices/unknown", "There is no such device in the group."))?;
                let renames_name = st.renames_name;
                let d = &mut st.devices[i];
                let previous =
                    std::mem::replace(if renames_name { &mut d.name } else { &mut d.display_name }, name.into());
                R::DevicesDisplayName(api::DevicesDisplayNameResult { previous })
            }
            Op::DevicesWhy(_) => {
                R::DevicesWhy(api::DevicesWhyResult { why: st.closed.then(why_closed).into_iter().collect() })
            }
            _ => return Err(error::bug("engine/route", "not a devices operation")),
        })
    }

    fn away(&self, op: Op) -> Answer {
        let mut st = self.lock();
        st.in_group()?;
        let agreed = |consent: bool| {
            let no = || error::refused("away/consent", "Agree to reach a server on the internet first.");
            consent.then_some(()).ok_or_else(no)
        };
        match op {
            Op::AwaySet(s) => {
                if s.on {
                    agreed(s.consent)?;
                }
                st.away = s.on;
            }
            Op::AwayServer(s) => {
                st.root()?;
                st.server = match s.link.trim() {
                    "" => None,
                    link => {
                        let own = error::server_link(link)?;
                        agreed(s.consent)?;
                        Some(own)
                    }
                };
            }
            _ => {}
        }
        let at = st.server.clone().unwrap_or_else(Address::project);
        let server = api::Endpoint {
            endpoint: at.to_string(),
            connected: st.away,
            project: st.server.is_none(),
            secret_path: at.path.is_some(),
            ..Default::default()
        };
        Ok(R::Away(api::Away { on: st.away, server: Some(server) }))
    }
}

impl Engine for Fake {
    fn hello(&self, _: &api::EngineHello) -> api::EngineHelloResult {
        let st = self.lock();
        let mut capabilities =
            vec![capability::MEDIA_SEND, capability::MEDIA_RECEIVE, capability::GROUP_ADMINS, capability::GROUP_CREATE];
        if st.me().kind == api::DeviceKind::Phone {
            capabilities.extend([capability::PUSH, capability::PRESENCE]);
        }
        api::EngineHelloResult {
            core: "fake".into(),
            place: "fake".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            core_version: env!("CARGO_PKG_VERSION").into(),
            capabilities: capabilities.into_iter().map(String::from).collect(),
            in_group: st.in_group,
            role: st.role() as i32,
            ..Default::default()
        }
    }

    fn call(&self, op: Op) -> Answer {
        match op {
            Op::EngineStatus(_) => {
                let st = self.lock();
                Ok(R::EngineStatus(api::EngineStatusResult {
                    device: Some(st.me().r()),
                    role: st.role() as i32,
                    group: if st.in_group { GROUP.into() } else { String::new() },
                    standing: Some(st.standing.clone()),
                    away_on: st.away,
                    bug: st.bug.is_some(),
                    why: st.closed.then(why_closed).into_iter().collect(),
                    ..Default::default()
                }))
            }
            Op::EventsSubscribe(_) => Ok(R::Done(api::Done {})),
            // A report the app files waits for the person's answer; the fake
            // sends nothing.
            Op::EngineBugReport(r) => {
                let e = r.error.unwrap_or_default();
                let bug = api::EngineBugResult {
                    report: format!("{{\n  \"kind\": \"{}\",\n  \"name\": \"{}\"\n}}", r.kind, e.code),
                    details: e.details,
                    action: "ask".into(),
                    ..Default::default()
                };
                self.lock().bug = Some(bug.clone());
                Ok(R::EngineBug(bug))
            }
            Op::EngineBug(_) => Ok(R::EngineBug(self.lock().bug.clone().unwrap_or_default())),
            Op::EngineBugAnswer(_) => {
                self.lock().bug = None;
                Ok(R::Done(api::Done {}))
            }
            Op::HostBugOutbox(_) => Ok(R::HostBugOutbox(api::HostBugOutboxResult::default())),
            Op::HostBugSent(_) => Err(error::refused("bug/unknown", "No report with this fingerprint waits.")),
            Op::SettingsGet(_) => Ok(R::Settings(self.lock().settings)),
            Op::SettingsSet(s) => {
                let mut st = self.lock();
                if let Some(v) = s.max_copy {
                    st.settings.max_copy = v;
                }
                if let Some(v) = s.max_copy_away {
                    st.settings.max_copy_away = v;
                }
                Ok(R::Settings(st.settings))
            }
            op @ (Op::ClipSend(_)
            | Op::ClipSendMedia(_)
            | Op::ClipCurrent(_)
            | Op::ClipMedia(_)
            | Op::ClipButton(_)
            | Op::ClipOpened(_)
            | Op::ClipTook(_)
            | Op::ClipSync(_)
            | Op::ClipStanding(_)
            | Op::ClipFiles(_)
            | Op::ClipFilesTook(_)) => self.clip(op),
            op @ (Op::DevicesList(_) | Op::DevicesView(_) | Op::DevicesDisplayName(_) | Op::DevicesWhy(_)) => {
                self.devices(op)
            }
            op @ (Op::GroupSnapshot(_)
            | Op::GroupNotices(_)
            | Op::GroupDismiss(_)
            | Op::GroupRootChangeSeen(_)
            | Op::GroupLeave(_)
            | Op::GroupLifetimes(_)
            | Op::GroupKeyLevel(_)
            | Op::RecoveryErase(_)
            | Op::MembersRemove(_)
            | Op::MembersRights(_)
            | Op::MembersSecrets(_)
            | Op::AdminsMake(_)
            | Op::MembersKeepCopy(_)
            | Op::AdminsAlone(_)
            | Op::AdminsAskAgain(_)
            | Op::AdminsTake(_)) => self.group(op),
            Op::CommandSend(c) => self.command(c),
            Op::ActionsList(_) => Ok(R::ActionsList(api::ActionsListResult::default())),
            op @ (Op::AwayStatus(_) | Op::AwaySet(_) | Op::AwayServer(_)) => self.away(op),
            Op::ProcessOpen(o) => self.open(o),
            Op::ProcessAnswer(a) => self.answer(a),
            Op::ProcessNext(n) => self.next(n),
            Op::ProcessClose(c) => self.close(c),
            // An invitation of the fake is any text of cbb://join#.
            Op::ProcessReadInvite(r) => match r.invite.strip_prefix("cbb://join#") {
                Some(_) => Ok(R::ProcessReadInvite(api::ProcessReadInviteResult {})),
                None => Err(error::refused("join/not_invite", "This is not an invitation of CBB.")),
            },
            Op::HostPause(_)
            | Op::HostResume(_)
            | Op::HostNetwork(_)
            | Op::HostFound(_)
            | Op::HostLost(_)
            | Op::HostAbilities(_)
            | Op::HostPush(_) => Ok(R::Done(api::Done {})),
            Op::HostWireOpen(_)
            | Op::HostWireCame(_)
            | Op::HostWireTook(_)
            | Op::HostWireClose(_)
            | Op::HostRequestServer(_)
            | Op::HostRequestAnswer(_) => Ok(R::Done(api::Done {})),
            Op::HostNear(n) => {
                let mut st = self.lock();
                let changed = st.near != n.devices;
                st.near = n.devices;
                let event = (changed && st.in_group)
                    .then(|| api::Event { event: Some(event::Event::GroupChanged(st.snapshot())) });
                drop(st);
                self.emit(event.into_iter().collect());
                Ok(R::Done(api::Done {}))
            }
            Op::HostListen(l) => {
                Ok(R::HostListen(api::HostListenResult { port: if l.port == 0 { 7400 } else { l.port } }))
            }
            Op::HostWait(_) => Ok(R::HostWait(api::HostWaitResult { connected: true })),
            _ => Err(error::unavailable("this operation in the fake engine")),
        }
    }

    fn watch(&self, poke: crate::state::Poke) {
        *self.inner.poke.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(poke);
    }
}
