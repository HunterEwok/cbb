// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine on the bus, as an app sees it: one device of the test group
//! (testdata/bus) runs under the engine, behind the dispatcher and the keeper
//! of the app's state; the test drives the others. A test waits for what it
//! expects, never for a fixed time.

#[path = "../../core/tests/group/mod.rs"]
#[allow(dead_code, reason = "the tests of bus/ use the rest of it")]
mod group;
#[path = "cpb/screens.rs"]
mod screens;

use std::path::{Path as File, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_api::v1::{self as api, engine_hello_result::Role, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::clip::Times;
use cbb_core::bus::command::{Order, Outcome, Set, Switch};
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::{About, Event, Waiting};
use cbb_core::bus::memory::Room;
use cbb_core::bus::message::{Arrived, Carries, Purpose};
use cbb_core::bus::node::{Signer as _, StopReason};
use cbb_core::bus::records::{RecordName, Records as _};
use cbb_core::bus::transport::{Address, Path, SendError, To, Transport};
#[cfg(not(windows))]
use cbb_core::mailbox::address::{Address as Where, SecretPath};
use cbb_core::media::Manifest;
use cbb_engine::cpb::content::{MAX_COPY, Shelf};
use cbb_engine::cpb::disk::{Over, Unopened, Vault, Wrapped};
use cbb_engine::cpb::owner::Safe;
use cbb_engine::cpb::{Command, Commander, Cpb, Door, Home, Place, Setup, Start};
use cbb_engine::state::{Keeper, Stateful, Timing};
use cbb_engine::{API, Answer, Dispatcher, Engine, error};
use group::{Change, EPOCH, Group, HOST, ONE, OUTSIDE, Owner, TWO};
use zeroize::Zeroizing;

/// How long a test waits for what it expects at most.
const PATIENCE: Duration = Duration::from_secs(60);

/// The program around the engine: it keeps the arrangement, answers one
/// operation of its own, and carries out the quick action `lock` and pastes.
/// The third says how forgetting the group ends, the fourth why the last group is
/// over, the fifth what keeps the owner's keys, the sixth where files of the
/// others wait, and the most bytes of them, and the last what keeps the key of
/// those.
#[derive(Clone, Default)]
struct Around(
    Arc<Mutex<Option<Vec<u8>>>>,
    Arc<Mutex<Vec<(Commander, Command)>>>,
    Arc<Mutex<Option<api::Error>>>,
    Arc<Mutex<Option<Over>>>,
    Arc<Mutex<Option<Chip>>>,
    Arc<Mutex<Option<(PathBuf, u64)>>>,
    Arc<Mutex<Chip>>,
);

/// Keeps each key as it is, counts how often one is asked back, and may
/// refuse. While the third is held, the person has not confirmed yet.
#[derive(Clone, Default)]
struct Chip(Arc<AtomicUsize>, Option<Unopened>, Arc<Mutex<()>>);

impl Vault for Chip {
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        Ok(Some(Wrapped { by: "chip".into(), key: key.to_vec() }))
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        self.0.fetch_add(1, Ordering::Relaxed);
        drop(self.2.lock().unwrap());
        self.1.clone().map_or_else(|| Ok(Zeroizing::new(wrapped.key.clone())), Err)
    }
}

/// Keeps the keys of the group's records, which removing a device does not
/// need.
struct Closed;

impl Vault for Closed {
    fn wrap(&self, _: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        unreachable!()
    }

    fn unwrap(&self, _: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        unreachable!()
    }
}

impl Place for Around {
    fn call(&self, op: Op, names: &dyn Fn() -> Vec<String>) -> Answer {
        match op {
            Op::EngineBug(_) => {
                Ok(R::EngineBug(api::EngineBugResult { details: names().join(", "), ..Default::default() }))
            }
            _ => Err(error::unavailable("the place")),
        }
    }

    fn capabilities(&self) -> Vec<String> {
        vec!["qr.read".into()]
    }

    fn bug_waits(&self) -> bool {
        true
    }

    fn command(&self, from: &Commander, command: Command) -> Result<(), api::Error> {
        let result = match &command {
            Command::Paste(_) => Ok(()),
            Command::Action(a) if a.id == "lock" => Ok(()),
            Command::Action(a) if a.id == "break" => panic!("it broke"),
            Command::Action(_) => Err(error::command_refused("action_missing", "no such action")),
            _ => Err(error::unavailable("the rest")),
        };
        self.1.lock().unwrap().push((from.clone(), command));
        result
    }

    fn received(&self) -> Option<PathBuf> {
        self.5.lock().unwrap().as_ref().map(|r| r.0.clone())
    }

    fn most(&self) -> (u64, u64) {
        self.5.lock().unwrap().as_ref().map_or((MAX_COPY, MAX_COPY), |r| (r.1, r.1))
    }

    fn arrangement(&self) -> Option<Vec<u8>> {
        self.0.lock().unwrap().clone()
    }

    fn keep_arrangement(&self, bytes: &[u8]) -> Result<(), api::Error> {
        *self.0.lock().unwrap() = Some(bytes.to_vec());
        Ok(())
    }

    fn home(&self) -> Result<Home, api::Error> {
        let chip = self.received().map(|_| Box::new(self.6.lock().unwrap().clone()) as Box<dyn Vault>);
        Ok(Home { dir: PathBuf::new(), vault: chip.unwrap_or_else(|| Box::new(Closed)) })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        let chip = self.4.lock().unwrap().clone().ok_or_else(|| error::unavailable("a chip"))?;
        Ok(Box::new(chip))
    }

    fn over(&self) -> Option<Over> {
        *self.3.lock().unwrap()
    }

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        if let Some(e) = self.2.lock().unwrap().take() {
            return Err(e);
        }
        *self.3.lock().unwrap() = over;
        *self.0.lock().unwrap() = None;
        Ok(())
    }

    fn notices(&self) -> Vec<api::Notice> {
        let own = api::Notice { id: "own".into(), kind: "refused".into(), dismissable: true, ..Default::default() };
        if self.0.lock().unwrap().is_some() { vec![own] } else { Vec::new() }
    }

    fn dismiss(&self, id: &str) -> bool {
        id == "own" && self.0.lock().unwrap().take().is_some()
    }
}

/// A folder that goes with this.
struct Folder(PathBuf);

fn folder() -> Folder {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("cbb-cpb-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    Folder(folder)
}

impl std::ops::Deref for Folder {
    type Target = File;
    fn deref(&self) -> &File {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An app on one device of the group.
struct App {
    d: Arc<Dispatcher>,
    engine: Arc<Cpb>,
    group: Group<'static>,
    me: usize,
    around: Around,
    events: Arc<Mutex<Vec<E>>>,
    lines: Arc<Mutex<Vec<String>>>,
    _content: Option<Folder>,
}

fn setup(events: &Arc<Mutex<Vec<E>>>, lines: &Arc<Mutex<Vec<String>>>) -> Setup {
    let (events, lines) = (events.clone(), lines.clone());
    Setup {
        place: "inapp",
        name: "This phone".into(),
        about: About {
            version: "0.7.1".into(),
            form: "phone".into(),
            os: "ios".into(),
            os_version: "26".into(),
            ..Default::default()
        },
        events: Arc::new(move |e: api::Event| events.lock().unwrap().extend(e.event)),
        log: Arc::new(move |l: &str| lines.lock().unwrap().push(l.into())),
    }
}

fn call(d: &Dispatcher, op: Op) -> Answer {
    match d.call(api::Request { api: API, id: 1, op: Some(op), ..Default::default() }).result.unwrap() {
        R::Error(e) => Err(e),
        r => Ok(r),
    }
}

impl App {
    /// The app on the device `me`, with the devices `others` on, before
    /// anything went between them.
    fn start(me: usize, others: &[usize]) -> App {
        App::with(me, others, |t| t)
    }

    /// The same, its way to the others changed by `through`.
    fn with(me: usize, others: &[usize], through: impl FnOnce(Box<dyn Transport>) -> Box<dyn Transport>) -> App {
        App::of(Group::new(), me, others, None, through)
    }

    /// The host with the keys of the group owner, which `chip` keeps. The
    /// person kept no recovery key.
    fn hosts(others: &[usize], chip: Chip) -> App {
        let mut group = Group::new();
        group.owner(Change::Keys(EPOCH + 1)).unwrap();
        let key = Owner::of(EPOCH + 1).signer();
        let closure = group.closure_in(EPOCH + 1);
        let mut safe = Safe::new(&chip, key.private(), key.public_key(), &closure).unwrap();
        safe.set_unkept(true);
        let app = App::of(group, HOST, others, Some(safe), |t| t);
        *app.around.4.lock().unwrap() = Some(chip);
        app
    }

    fn of(
        mut group: Group<'static>,
        me: usize,
        others: &[usize],
        owner: Option<Safe>,
        through: impl FnOnce(Box<dyn Transport>) -> Box<dyn Transport>,
    ) -> App {
        for d in others {
            group.start(*d).unwrap();
        }
        let door = Door::default();
        let mut parts = group.parts(me);
        parts.transport = through(parts.transport);
        assert!(group.net.wakes(group.ids[me], door.waker()), "the device is on the network");
        let since = Instant::now();
        let content = folder();
        let start = Start {
            parts,
            room: Room::group(4),
            times: Times::default(),
            clock: Arc::new(move || since.elapsed().as_millis() as u64 + 1),
            door,
            lan: None,
            content: content.to_path_buf(),
            owner,
            key: KeyPlace::Hardware,
        };
        App { _content: Some(content), ..App::open(group, me, Some(Ok(start))) }
    }

    fn open(group: Group<'static>, me: usize, start: Option<Result<Start, api::Error>>) -> App {
        let events = Arc::new(Mutex::new(Vec::<E>::new()));
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let around = Around::default();
        let s = setup(&events, &lines);
        let (sink, log) = (s.events.clone(), s.log.clone());
        let cpb = Arc::new(Cpb::open(s, Box::new(around.clone()), start));
        let timing = Timing { offline: Duration::ZERO, merge: Duration::from_millis(5), ..Timing::default() };
        let engine = Arc::new(Stateful::new(cpb.clone(), sink, timing));
        App {
            d: Arc::new(Dispatcher::new(engine, api::ErrorMode::Debug, log)),
            engine: cpb,
            group,
            me,
            around,
            events,
            lines,
            _content: None,
        }
    }

    fn call(&self, op: Op) -> Answer {
        call(&self.d, op)
    }

    /// The same for one that waits for the others, which work meanwhile.
    fn wait(&mut self, op: Op) -> Answer {
        let d = self.d.clone();
        let asked = std::thread::spawn(move || call(&d, op));
        self.until("the answer", |_| asked.is_finished().then_some(()));
        asked.join().unwrap()
    }

    /// The same, while the device `other` ends each order with `outcome`.
    fn wait_with(&mut self, op: Op, other: usize, outcome: &Outcome) -> Answer {
        let d = self.d.clone();
        let asked = std::thread::spawn(move || call(&d, op));
        self.until("the answer", |a| {
            for e in std::mem::take(&mut a.group.events[other]) {
                if let Event::Order { request, .. } = e {
                    let now = a.group.now;
                    a.group.member(other).ordered(now, request, outcome).unwrap();
                }
            }
            asked.is_finished().then_some(())
        });
        asked.join().unwrap()
    }

    fn code(&self, op: Op) -> String {
        self.call(op).expect_err("it is refused").code
    }

    /// Lets the others work until `f` gives something.
    fn until<T>(&mut self, what: &str, mut f: impl FnMut(&mut App) -> Option<T>) -> T {
        let end = Instant::now() + PATIENCE;
        loop {
            if let Some(t) = f(self) {
                return t;
            }
            assert!(Instant::now() < end, "never: {what}\n{:?}\n{}", self.lines, self.group.log(self.me));
            self.others_work();
        }
    }

    /// Waits for what this device does alone.
    fn alone<T>(&mut self, what: &str, mut f: impl FnMut(&mut App) -> Option<T>) -> T {
        let end = Instant::now() + PATIENCE;
        loop {
            if let Some(t) = f(self) {
                return t;
            }
            assert!(Instant::now() < end, "never: {what}\n{:?}\n{}", self.lines, self.group.log(self.me));
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The others do what is due.
    fn others_work(&mut self) {
        let now = self.group.now;
        let closed = self.group.net.closed();
        for (m, events) in self.group.members.iter_mut().zip(&mut self.group.events) {
            if let Some(m) = m {
                m.drive(now).unwrap();
                events.extend(std::iter::from_fn(|| m.event()));
            }
        }
        // They saw that a connection closed, and connect again.
        if closed {
            self.group.net.connect_again();
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    /// The device has the settings of the group, which tell it who is in there.
    fn has_settings(&mut self) {
        self.group.set_admin(TWO, true).unwrap();
        self.until("the settings", |a| (a.code(tell(&[9; 32], paste("x"))) == "devices/unknown").then_some(()));
    }

    fn devices(&self) -> Vec<api::Device> {
        match self.call(Op::DevicesList(api::DevicesList { offline: true })) {
            Ok(R::DevicesList(l)) => l.devices,
            r => panic!("{r:?}"),
        }
    }

    /// Waits until this device exchanges with `n` others.
    fn meet(&mut self, n: usize) {
        self.until("the others are online, with what they are", |a| {
            let others = a.devices().into_iter().filter(|d| !d.self_ && d.online && !d.version.is_empty());
            (others.count() == n).then_some(())
        });
    }

    fn why(&self) -> Vec<api::Why> {
        match self.call(Op::DevicesWhy(api::DevicesWhy {})) {
            Ok(R::DevicesWhy(w)) => w.why,
            r => panic!("{r:?}"),
        }
    }

    fn status(&self) -> api::EngineStatusResult {
        match self.call(Op::EngineStatus(api::EngineStatus {})) {
            Ok(R::EngineStatus(s)) => s,
            r => panic!("{r:?}"),
        }
    }

    fn snapshot(&self) -> api::GroupSnapshotResult {
        match self.call(Op::GroupSnapshot(api::GroupSnapshot {})) {
            Ok(R::GroupSnapshot(g)) => g,
            r => panic!("{r:?}"),
        }
    }

    fn hello(&self) -> api::EngineHelloResult {
        match self.call(Op::EngineHello(api::EngineHello::default())) {
            Ok(R::EngineHello(h)) => h,
            r => panic!("{r:?}"),
        }
    }

    fn view(&self, op: Op) -> api::DevicesViewResult {
        match self.call(op) {
            Ok(R::DevicesView(v)) => v,
            r => panic!("{r:?}"),
        }
    }

    fn button(&self, op: Op) -> api::ClipButtonResult {
        match self.call(op) {
            Ok(R::ClipButton(b)) => b,
            r => panic!("{r:?}"),
        }
    }

    fn id(&self, device: usize) -> Vec<u8> {
        self.group.ids[device].0.to_vec()
    }
}

fn press(board: &str) -> Op {
    Op::ClipButton(api::ClipButton { board: board.into() })
}

fn send(text: &str) -> Op {
    Op::ClipSend(api::ClipSend { text: text.into(), secret: false })
}

fn open(kind: api::process_open::Kind) -> Op {
    Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), ..Default::default() })
}

#[test]
fn the_app_sees_its_group_and_what_the_devices_are() {
    for me in [ONE, HOST] {
        let mut a = App::start(me, &[HOST, ONE, TWO].into_iter().filter(|d| *d != me).collect::<Vec<_>>());
        a.meet(2);
        let role = if me == HOST { Role::Root } else { Role::Member } as i32;
        let h = a.hello();
        assert_eq!((h.core.as_str(), h.place.as_str(), h.version.as_str()), ("cpb", "inapp", "0.7.1"));
        assert_eq!((h.in_group, h.role, h.capabilities), (true, role, vec!["qr.read".to_string()]));
        let s = a.status();
        assert_eq!(s.device, Some(api::DeviceRef { id: a.id(me), name: "This phone".into() }));
        let named: String = s.group.split(' ').collect();
        assert_eq!(named, cbb_core::bytes::hex(&a.id(HOST)[..8]), "the group is named by its host");
        assert!(s.role == role && s.bug, "{s:?}");
        // Only the host knows of the device that is off.
        let away = |w: &api::Why| w.devices.iter().map(|d| d.id.clone()).collect::<Vec<_>>();
        let why: Vec<_> = s.why.iter().map(|w| (w.code.as_str(), away(w))).collect();
        assert_eq!(why, if me == HOST { vec![("devices_offline", vec![a.id(OUTSIDE)])] } else { Vec::new() });
        let g = a.snapshot();
        assert_eq!((g.root.unwrap().id, g.group), (a.id(HOST), s.group));
        assert_eq!((g.role, g.halted, g.copy_ttl_ms), (role, false, 300_000));
        for d in a.devices() {
            let line = a.group.ids.iter().position(|i| i.0[..] == d.id).unwrap();
            assert_eq!(d.root, line == HOST);
            if d.self_ {
                assert_eq!((d.name.as_str(), d.os.as_str(), d.form.as_str()), ("This phone", "ios", "phone"));
                assert_eq!((d.kind, d.mac.as_str()), (api::DeviceKind::Phone as i32, ""));
                continue;
            }
            assert_eq!(d.name, format!("device {line}"), "the name the group owner gave");
            if line == OUTSIDE {
                assert!(me == HOST && !d.online && d.last_seen_ms == 0, "{d:?}");
                assert_eq!(
                    (d.version.as_str(), d.actions),
                    ("", vec!["remove".into(), "make_admin".into(), "drop_copy".into()])
                );
                continue;
            }
            assert_eq!((d.version.as_str(), d.form.as_str()), ("0.7.0", "laptop"));
            assert_eq!((d.os.as_str(), d.os_version.as_str()), ("linux", "Debian 13"));
            assert_eq!(d.mac, "02:00:00:00:0a:ff");
            assert_eq!(d.kind, api::DeviceKind::Computer as i32);
            let host = ["remove", "make_admin", "drop_copy", "mute"];
            assert_eq!(d.actions, if me == HOST { &host[..] } else { &host[3..] }, "only the host changes the group");
        }
    }
}

#[test]
fn a_copy_goes_from_the_app_to_the_others_and_back() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let Ok(R::ClipSend(sent)) = a.call(send("from the app")) else { panic!("not sent") };
    let sent = sent.copy.unwrap();
    assert_eq!((sent.text.as_str(), sent.kind), ("from the app", api::CopyKind::Text as i32));
    assert_eq!(sent.origin.unwrap().name, "This phone");
    assert!(sent.place > 0);
    a.until("the others have it", |a| {
        [HOST, TWO].into_iter().all(|d| a.group.shown(d).as_deref() == Some("from the app")).then_some(())
    });
    // The phone's clipboard holds what it sent: the button moves nothing.
    assert_eq!(a.button(press("from the app")), api::ClipButtonResult::default());

    a.group.now += 1_000;
    let id = a.group.copy(TWO, "from the laptop");
    let came = a.until("the copy arrives as an event", |a| {
        a.events.lock().unwrap().iter().find_map(|e| if let E::ClipArrived(c) = e { Some(c.clone()) } else { None })
    });
    assert_eq!((came.id.clone(), came.text.as_str()), (id.0.to_vec(), "from the laptop"));
    assert_eq!(came.origin, Some(api::DeviceRef { id: a.id(TWO), name: format!("device {TWO}") }));
    let Ok(R::ClipCurrent(now)) = a.call(Op::ClipCurrent(api::ClipCurrent {})) else { panic!("no copy") };
    assert_eq!(now.copy.unwrap().id, came.id);
    // The app tells the older of the two by their places, whichever it hears of first.
    assert!(came.place > sent.place, "{} after {}", came.place, sent.place);
    let Ok(R::ClipSend(next)) = a.call(send("the app's next")) else { panic!("not sent") };
    assert!(next.copy.unwrap().place > came.place);
    a.group.now += 1_000;
    a.group.copy(TWO, "from the laptop");
    let came = a.until("the second copy arrives", |a| {
        let new = |e: &E| match e {
            E::ClipArrived(c) if c.id != came.id => Some(c.clone()),
            _ => None,
        };
        a.events.lock().unwrap().iter().find_map(new)
    });

    // The clipboard still holds the phone's own text, which went already:
    // only the group's copy comes in, and once taken it does not go back.
    let b = a.button(press("the app's next"));
    assert!(!b.sends && b.copy.unwrap().id == came.id);
    a.call(Op::ClipTook(api::ClipTook { copy: came.id })).unwrap();
    let opened = |board: &str| Op::ClipOpened(api::ClipOpened { board: board.into(), changed: true });
    assert_eq!(a.button(opened("from the laptop")), api::ClipButtonResult::default());
    assert!(a.button(opened("typed on the phone")).sends);
}

/// A secret says so on every device.
#[test]
fn a_secret_is_shown_as_one() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let secret = Op::ClipSend(api::ClipSend { text: "from the app".into(), secret: true });
    let Ok(R::ClipSend(sent)) = a.call(secret) else { panic!("not sent") };
    let sent = sent.copy.unwrap();
    assert_eq!((sent.text.as_str(), sent.ttl_ms), ("from the app", 60_000));
    assert_eq!((sent.kind(), sent.unread), (api::CopyKind::Secret, false));
    a.until("the others have it", |a| {
        [HOST, TWO].into_iter().all(|d| a.group.shown(d).as_deref() == Some("from the app")).then_some(())
    });
    assert_eq!(a.button(press("from the app")), api::ClipButtonResult::default());

    a.group.now += 1_000;
    let id = a.group.hidden_copy(TWO, "from the laptop");
    let came = a.until("the secret arrives as an event", |a| {
        a.events.lock().unwrap().iter().find_map(|e| if let E::ClipArrived(c) = e { Some(c.clone()) } else { None })
    });
    assert_eq!(came.id, id.0);
    assert_eq!((came.text.as_str(), came.kind(), came.unread), ("from the laptop", api::CopyKind::Secret, false));
    assert_eq!(came.ttl_ms, 60_000);
}

fn part(kind: &str, path: &str, data: &[u8]) -> api::MediaPart {
    api::MediaPart { r#type: kind.into(), path: path.into(), data: data.to_vec(), ..Default::default() }
}

fn send_media(text: &str, parts: Vec<api::MediaPart>) -> Op {
    Op::ClipSendMedia(api::ClipSendMedia { text: text.into(), parts, ..Default::default() })
}

fn fetch(copy: &api::Copy, into: &File, max: u64) -> Op {
    Op::ClipMedia(api::ClipMedia { copy: copy.id.clone(), into: into.display().to_string(), max })
}

/// Where the parts are, by their names.
fn saved(a: Answer) -> Vec<(String, String)> {
    let Ok(R::ClipMedia(m)) = a else { panic!("{a:?}") };
    m.parts.into_iter().map(|p| (p.path, p.file)).collect()
}

fn picture(length: usize) -> Vec<u8> {
    (0..length as u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 13) as u8).collect()
}

/// The files in a folder and in those in it.
fn all_in(at: &File) -> Vec<PathBuf> {
    let all = std::fs::read_dir(at).unwrap().map(|f| f.unwrap().path());
    all.flat_map(|p| if p.is_dir() { all_in(&p) } else { vec![p] }).collect()
}

/// The device `other` offers `media` to the app, for a paste or to save.
fn offers(a: &mut App, other: usize, pastes: bool, media: &Manifest) -> Arc<Mutex<Option<Outcome>>> {
    let ended = Arc::new(Mutex::new(None));
    let (end, now, me) = (ended.clone(), a.group.now, a.group.ids[a.me]);
    let end = Box::new(move |o| *end.lock().unwrap() = Some(o));
    let m = a.group.member(other);
    if pastes { m.paste_files(now, me, media, true, end) } else { m.send_files(now, me, media, end) }.unwrap();
    ended
}

/// Files that another device sends wait for the person, and go when the person
/// has them. A device that saves none, or none so large, says so.
#[test]
fn files_of_another_device_wait_for_the_person() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let (at, out) = (folder(), folder());
    let there = folder();
    let shelf = Shelf::new(there.to_path_buf());
    a.group.member(TWO).gives(Box::new(shelf.clone()));
    let png = picture((5 << 20) + 1234);
    let mut picked = shelf.outgoing(u64::MAX).unwrap();
    picked.part("", "Trip/cat.png").unwrap();
    png.chunks(100_000).for_each(|c| picked.write(c).unwrap());
    let media = shelf.put(picked).unwrap();

    let refused = |a: &mut App, pastes| {
        let e = offers(a, TWO, pastes, &media);
        let Outcome::Refused { word, .. } = a.until("the refusal", |_| e.lock().unwrap().clone()) else { panic!() };
        word
    };
    assert_eq!(refused(&mut a, false), "no_files");
    *a.around.5.lock().unwrap() = Some((at.join("waits"), png.len() as u64 - 1));
    a.engine.carries_changed();
    assert_eq!(refused(&mut a, false), "too_large");
    *a.around.5.lock().unwrap() = Some((at.join("waits"), png.len() as u64));
    a.engine.carries_changed();

    let ended = offers(&mut a, TWO, false, &media);
    a.until("the files", |_| (*ended.lock().unwrap() == Some(Outcome::Done)).then_some(()));
    let listed = |a: &App| match a.call(Op::ClipFiles(api::ClipFiles {})) {
        Ok(R::ClipFiles(f)) => f.files,
        r => panic!("{r:?}"),
    };
    let all = listed(&a);
    let origin = Some(api::DeviceRef { id: a.id(TWO), name: format!("device {TWO}") });
    assert_eq!((all.len(), &all[0].origin, all[0].parts.len()), (1, &origin, 1));
    assert_eq!((all[0].parts[0].path.as_str(), all[0].parts[0].size), ("Trip/cat.png", png.len() as u64));
    let told = |e: &E| matches!(e, E::ClipFilesArrived(f) if *f == all[0]);
    assert!(a.events.lock().unwrap().iter().any(told), "the app hears of them");
    let current = a.call(Op::ClipCurrent(api::ClipCurrent {}));
    assert_eq!(current, Ok(R::ClipCurrent(api::ClipCurrentResult { copy: None })), "they are no copy");

    // Whoever has the disk finds neither what is in them nor their names.
    for file in all_in(&at) {
        let has = std::fs::read(&file).unwrap();
        let shows = |what: &[u8]| has.windows(what.len()).any(|w| w == what);
        assert!(!shows(&png[..64]) && !shows(b"cat.png") && !shows(b"device"), "{}", file.display());
    }
    // They are here, so nobody is needed, and the program may have begun again.
    a.group.stop(TWO);
    let again = Cpb::open(setup(&a.events, &a.lines), Box::new(a.around.clone()), None);
    assert_eq!(again.files(), all);
    assert!(again.waiting(&all[0].id).unwrap().save(&out.join("again")).is_ok());
    assert!(std::fs::read(out.join("again/Trip/cat.png")).unwrap() == png);
    drop(again);
    let save = |into: &str, max| {
        Op::ClipMedia(api::ClipMedia { copy: all[0].id.clone(), into: out.join(into).display().to_string(), max })
    };
    let e = a.call(save("small", 1 << 20)).unwrap_err();
    assert_eq!((e.code.as_str(), e.kind()), ("clip/too_large", api::error::Kind::Refused));
    assert!(e.details.contains("5244114"), "{e:?}");
    let parts = saved(a.call(save("a/b", 0)));
    assert!(std::fs::read(&parts[0].1).unwrap() == png);
    assert_eq!(a.code(save("a/b", 0)), "clip/files", "the folder is not new");
    let took = Op::ClipFilesTook(api::ClipFilesTook { id: all[0].id.clone() });
    a.call(took.clone()).unwrap();
    assert_eq!(listed(&a), []);
    assert_eq!((a.code(took), a.code(save("late", 0))), ("clip/gone".into(), "clip/gone".into()));
}

/// What waits is on the disk once, and is the person's in no group too: also when the
/// largest copy is smaller by then, and one lot after another of the same files.
#[test]
fn files_that_wait_stay_when_the_group_goes() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    let (at, out, there) = (folder(), folder(), folder());
    *a.around.5.lock().unwrap() = Some((at.to_path_buf(), 1 << 20));
    a.engine.carries_changed();
    a.meet(2);
    let shelf = Shelf::new(there.to_path_buf());
    a.group.member(TWO).gives(Box::new(shelf.clone()));
    let png = picture(300_000);
    let mut picked = shelf.outgoing(u64::MAX).unwrap();
    picked.part("", "cat.png").unwrap();
    picked.write(&png).unwrap();
    let media = shelf.put(picked).unwrap();
    for _ in 0..2 {
        let ended = offers(&mut a, TWO, false, &media);
        a.until("the files", |_| (*ended.lock().unwrap() == Some(Outcome::Done)).then_some(()));
    }
    let ids: Vec<_> = a.engine.files().into_iter().map(|f| f.id).collect();
    assert_eq!(ids.len(), 2);
    let content = a._content.as_ref().unwrap().to_path_buf();
    assert_eq!(all_in(&content), [""; 0].map(PathBuf::from), "a second copy of them stays");

    *a.around.5.lock().unwrap() = Some((at.to_path_buf(), 1));
    a.engine.carries_changed();
    let save = |id: &[u8], into: &str, max| {
        Op::ClipMedia(api::ClipMedia { copy: id.to_vec(), into: out.join(into).display().to_string(), max })
    };
    let took = |id: &[u8]| Op::ClipFilesTook(api::ClipFilesTook { id: id.to_vec() });
    assert!(std::fs::read(&saved(a.call(save(&ids[0], "in the group", 0)))[0].1).unwrap() == png);
    a.call(took(&ids[0])).unwrap();
    a.call(LEAVE).unwrap();
    assert_eq!(a.code(Op::ClipCurrent(api::ClipCurrent {})), "group/none");
    let Ok(R::ClipFiles(f)) = a.call(Op::ClipFiles(api::ClipFiles {})) else { panic!() };
    assert_eq!(f.files.iter().map(|f| &f.id).collect::<Vec<_>>(), [&ids[1]]);
    assert_eq!(a.code(save(&ids[1], "small", 1000)), "clip/too_large");
    assert!(std::fs::read(&saved(a.call(save(&ids[1], "in no group", 0)))[0].1).unwrap() == png);
    a.call(took(&ids[1])).unwrap();
    assert_eq!(a.code(save(&ids[1], "late", 0)), "group/none");
    assert_eq!(a.code(took(&ids[1])), "clip/gone");
}

/// The chip lost the key that the received files lie under. Nobody opens them any
/// more, and the next ones come all the same.
#[test]
fn files_come_after_the_chip_lost_their_key() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    let (at, there) = (folder(), folder());
    *a.around.5.lock().unwrap() = Some((at.to_path_buf(), 1 << 20));
    a.engine.carries_changed();
    a.meet(2);
    let shelf = Shelf::new(there.to_path_buf());
    a.group.member(TWO).gives(Box::new(shelf.clone()));
    let gives = |a: &mut App, name: &str| {
        let mut picked = shelf.outgoing(u64::MAX).unwrap();
        picked.part("", name).unwrap();
        picked.write(name.as_bytes()).unwrap();
        let ended = offers(a, TWO, false, &shelf.put(picked).unwrap());
        a.until("the outcome", |_| ended.lock().unwrap().clone())
    };
    assert_eq!(gives(&mut a, "one"), Outcome::Done);
    let names = |e: &Cpb| e.files().iter().map(|f| f.parts[0].path.clone()).collect::<Vec<_>>();
    assert_eq!(names(&a.engine), ["one"]);

    // It has the files at another place, so that it asks for the key anew.
    let moved = folder();
    let now = moved.join("now");
    std::fs::rename(&*at, &now).unwrap();
    *a.around.5.lock().unwrap() = Some((now, 1 << 20));
    *a.around.6.lock().unwrap() = Chip(Arc::default(), Some(Unopened::Now("busy".into())), Arc::default());
    assert_eq!(names(&a.engine), [""; 0]);
    assert!(matches!(gives(&mut a, "two"), Outcome::Refused { .. }), "the chip may give it later");
    *a.around.6.lock().unwrap() = Chip::default();
    assert_eq!(names(&a.engine), ["one"]);

    let lost = moved.join("lost");
    std::fs::rename(moved.join("now"), &lost).unwrap();
    *a.around.5.lock().unwrap() = Some((lost, 1 << 20));
    *a.around.6.lock().unwrap() = Chip(Arc::default(), Some(Unopened::Lost("reset".into())), Arc::default());
    assert_eq!(gives(&mut a, "three"), Outcome::Done);
    assert_eq!(names(&a.engine), ["three"]);
}

/// Files for a paste come before the paste, which the program around does with
/// their ID.
#[test]
fn files_of_another_device_are_pasted() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    *a.around.5.lock().unwrap() = Some((PathBuf::new(), 1 << 20));
    a.engine.carries_changed();
    a.meet(2);
    let (at, out) = (folder(), folder());
    let shelf = Shelf::new(at.to_path_buf());
    a.group.member(TWO).gives(Box::new(shelf.clone()));
    let png = picture(70_000);
    let mut picked = shelf.outgoing(u64::MAX).unwrap();
    picked.part("image/png", "").unwrap();
    picked.write(&png).unwrap();
    let media = shelf.put(picked).unwrap();
    let ended = offers(&mut a, TWO, true, &media);
    a.until("the paste", |_| (*ended.lock().unwrap() == Some(Outcome::Done)).then_some(()));
    let (_, command) = a.around.1.lock().unwrap().last().cloned().unwrap();
    let Command::Paste(p) = command else { panic!("{command:?}") };
    let Some(api::command_send::paste::What::Copy(id)) = p.what else { panic!("{p:?}") };
    assert!(p.enter && a.engine.offered(&id));
    let into = out.join("in").display().to_string();
    let parts = saved(a.call(Op::ClipMedia(api::ClipMedia { copy: id, into, max: 0 })));
    assert!(std::fs::read(&parts[0].1).unwrap() == png);
}

/// A device of the group that this one did not meet yet is away. Only of one that is
/// not in the group it says that there is none.
#[test]
fn a_device_that_was_not_met_is_offline_and_not_unknown() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let two = a.id(TWO);
    let media = |a: &App| {
        Op::ClipSendMedia(api::ClipSendMedia {
            device: a.id(TWO),
            parts: vec![part("", "a.jpg", b"a")],
            ..Default::default()
        })
    };
    let away = |a: &App| [tell(&two, paste("x")), media(a)].map(|op| a.code(op));
    assert_eq!(away(&a), ["commands/not_done"; 2]);
    a.has_settings();
    assert_eq!(away(&a), ["commands/not_done"; 2]);
}

/// Each list of files on their way that the app heard.
fn moved(a: &App) -> Vec<Vec<api::FilesMoving>> {
    let events = a.events.lock().unwrap();
    let list = |e: &E| if let E::ClipFilesMoving(m) = e { Some(m.moving.clone()) } else { None };
    events.iter().filter_map(list).collect()
}

fn moving(a: &App) -> Vec<api::FilesMoving> {
    match a.call(Op::ClipFiles(api::ClipFiles {})) {
        Ok(R::ClipFiles(f)) => f.moving,
        r => panic!("{r:?}"),
    }
}

/// The app hears how far the files are that another device sends: at once as they
/// begin, then what is written here, and at the end that none are on their way.
#[test]
fn the_app_hears_how_far_files_for_it_are() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    let (at, there) = (folder(), folder());
    *a.around.5.lock().unwrap() = Some((at.to_path_buf(), 100 << 20));
    a.engine.carries_changed();
    a.meet(2);
    let shelf = Shelf::new(there.to_path_buf());
    a.group.member(TWO).gives(Box::new(shelf.clone()));
    let film = picture(12 << 20);
    let mut picked = shelf.outgoing(u64::MAX).unwrap();
    for name in ["film", "the same film"] {
        picked.part("", name).unwrap();
        film.chunks(1 << 20).for_each(|c| picked.write(c).unwrap());
    }
    let media = shelf.put(picked).unwrap();
    assert_eq!((moving(&a), moved(&a)), (vec![], vec![]));

    let ended = offers(&mut a, TWO, false, &media);
    let first = a.until("they begin", |a| moved(a).pop());
    let [f] = first.as_slice() else { panic!("{first:?}") };
    let from = Some(api::DeviceRef { id: a.id(TWO), name: format!("device {TWO}") });
    assert_eq!((f.incoming, &f.device, f.done, f.total), (true, &from, 0, film.len() as u64));
    assert!(ended.lock().unwrap().is_none());
    // A little comes, and then the other device is quiet: the app hears of it still.
    (0..8).for_each(|_| a.others_work());
    let some = a.alone("a part of them", |a| moved(a).pop().filter(|l| l[0].done > 0));
    assert_eq!(moving(&a), some);
    a.until("the files", |_| (*ended.lock().unwrap() == Some(Outcome::Done)).then_some(()));
    a.until("their end", |a| moved(a).last().unwrap().is_empty().then_some(()));
    assert_eq!(moving(&a), []);
    assert_eq!(a.engine.files()[0].id, f.id);

    let all = moved(&a);
    let (_, way) = all.split_last().unwrap();
    let done: Vec<_> = way.iter().map(|l| (l.len(), l[0].done)).collect();
    assert!(done.is_sorted() && done.iter().all(|(n, done)| *n == 1 && *done < f.total), "{done:?}");

    // What comes for a paste is no file for the person.
    let ended = offers(&mut a, TWO, true, &media);
    a.until("the paste", |_| ended.lock().unwrap().clone());
    assert_eq!(moved(&a).len(), all.len());
}

/// Of files that go to two devices at once the app hears each on its own, and when
/// the group goes, that none are on their way.
#[test]
fn the_app_hears_how_far_its_own_files_are() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let long = picture(200_000);
    let size = long.len() as u64;
    let now = a.group.now;
    let mut asked = Vec::new();
    for to in [HOST, TWO] {
        a.group.member(to).takes_files(now, true);
        let (d, device) = (a.d.clone(), a.id(to));
        let parts = vec![part("", "a.bin", &long), part("", "empty", b"")];
        let op = Op::ClipSendMedia(api::ClipSendMedia { parts, device, ..Default::default() });
        asked.push(std::thread::spawn(move || call(&d, op)));
    }
    let both = a.until("both begin", |a| moved(a).pop().filter(|l| l.len() == 2));
    let of = |l: &[api::FilesMoving], id: &[u8]| {
        let f = l.iter().find(|f| f.device.as_ref().unwrap().id == id)?;
        assert!(!f.incoming && f.total == size);
        Some((f.id.clone(), f.done))
    };
    let (host, two) = (a.id(HOST), a.id(TWO));
    let (host_id, 0) = of(&both, &host).unwrap() else { panic!("{both:?}") };
    let (two_id, 0) = of(&both, &two).unwrap() else { panic!("{both:?}") };
    assert_ne!(host_id, two_id);

    let offered = a.until("the offer", |a| {
        a.group.events[HOST].drain(..).find_map(|e| if let Event::Offer { id, .. } = e { Some(id) } else { None })
    });
    assert_eq!(offered.0.to_vec(), host_id);
    struct Away;
    impl cbb_core::bus::content::Sink for Away {
        fn write(&mut self, _: usize, _: &[u8]) -> Result<(), cbb_core::bus::records::RecordError> {
            Ok(())
        }
        fn end(&mut self, result: Result<(), cbb_core::bus::error::Error>) {
            result.unwrap();
        }
    }
    let (source, item) = (a.group.ids[ONE], cbb_core::bus::content::object(&long));
    let item = cbb_core::bus::content::Item { sha256: item.sha256, size };
    a.group.member(HOST).fetch(now, source, vec![item], Box::new(Away));
    // The host has them all and did not save them yet.
    let there = a.until("they are there", |a| moved(a).pop().filter(|l| of(l, &host).unwrap().1 == size - 1));
    assert_eq!(of(&there, &two), Some((two_id.clone(), 0)), "nobody gets these");
    a.group.member(HOST).arrived(now, source, offered, Arrived::Saved).unwrap();
    let left = a.until("the host saved them", |a| moved(a).pop().filter(|l| l.len() == 1));
    assert_eq!(of(&left, &two), Some((two_id, 0)));
    a.call(LEAVE).unwrap();
    a.until("the end", |_| asked.iter().all(|t| t.is_finished()).then_some(()));
    a.until("none are on their way", |a| moved(a).last().unwrap().is_empty().then_some(()));
    assert_eq!(moving(&a), []);
    let answers: Vec<_> = asked.into_iter().map(|t| t.join().unwrap().is_ok()).collect();
    assert_eq!(answers, [true, false]);
}

/// Folders with nothing in them are no bytes on their way: the app hears of none.
#[test]
fn empty_folders_are_not_on_their_way() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let now = a.group.now;
    a.group.member(TWO).takes_files(now, true);
    let dir = |name| api::MediaPart { dir: true, ..part("", name, b"") };
    let op =
        api::ClipSendMedia { parts: vec![dir("Trip"), dir("Trip/Day 1")], device: a.id(TWO), ..Default::default() };
    let d = a.d.clone();
    let asked = std::thread::spawn(move || call(&d, Op::ClipSendMedia(op)));
    let offered = a.until("the offer", |a| {
        a.group.events[TWO].drain(..).find_map(|e| if let Event::Offer { id, .. } = e { Some(id) } else { None })
    });
    assert_eq!(moving(&a), []);
    let (now, source) = (a.group.now, a.group.ids[ONE]);
    a.group.member(TWO).arrived(now, source, offered, Arrived::Saved).unwrap();
    a.until("the end", |_| asked.is_finished().then_some(()));
    asked.join().unwrap().unwrap();
    assert!(moved(&a).is_empty(), "{:?}", moved(&a));
}

/// Images and files that the app copies stay here; the ones that it sends to a
/// device go there, and the answer says how that ended.
#[test]
fn files_of_this_device_go_to_one_device() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let at = folder();
    let long = picture(300_000);
    std::fs::write(at.join("photo"), &long).unwrap();
    let file = api::MediaPart { file: at.join("photo").display().to_string(), ..part("", "Trip/Ba\u{308}r?.jpg", b"") };
    let dir = api::MediaPart { dir: true, ..part("", "Trip", b"") };
    let parts = vec![dir, file, part("", "empty.txt", b""), part("", "same.jpg", &long)];
    let sent = a.call(send_media("", parts.clone()));
    let Ok(R::ClipSendMedia(sent)) = sent else { panic!("{sent:?}") };
    let copy = sent.copy.unwrap();
    let names: Vec<_> = copy.media.iter().map(|p| (p.path.as_str(), p.dir, p.size)).collect();
    let size = long.len() as u64;
    let want =
        [("Trip", true, 0), ("Trip/B\u{e4}r_.jpg", false, size), ("empty.txt", false, 0), ("same.jpg", false, size)];
    assert_eq!((copy.kind(), names), (api::CopyKind::Files, want.to_vec()));
    // The copy is here already, and saved under its names.
    let mine = saved(a.call(fetch(&copy, &at.join("saved"), 0)));
    assert_eq!(mine.len(), 4);
    assert!(std::fs::read(&mine[1].1).unwrap() == long && std::fs::read(&mine[2].1).unwrap().is_empty());
    let b = a.button(press("on the phone"));
    assert!(b.sends && b.copy.is_some_and(|c| c.id == copy.id), "files are for saving, whatever the clipboard has");
    a.call(Op::ClipTook(api::ClipTook { copy: copy.id })).unwrap();

    #[derive(Clone, Default)]
    struct Got(Arc<Mutex<(Vec<u8>, bool)>>);
    impl cbb_core::bus::content::Sink for Got {
        fn write(&mut self, _: usize, bytes: &[u8]) -> Result<(), cbb_core::bus::records::RecordError> {
            self.0.lock().unwrap().0.extend_from_slice(bytes);
            Ok(())
        }
        fn end(&mut self, result: Result<(), cbb_core::bus::error::Error>) {
            result.unwrap();
            self.0.lock().unwrap().1 = true;
        }
    }
    let to = |a: &App, device: usize| {
        Op::ClipSendMedia(api::ClipSendMedia { parts: parts.clone(), device: a.id(device), ..Default::default() })
    };
    let now = a.group.now;
    a.group.member(HOST).takes_files(now, true);
    for (how, answer) in [(Arrived::Saved, Ok(())), (Arrived::NoRoom, Err("command/no_room"))] {
        let (d, op) = (a.d.clone(), to(&a, HOST));
        let asked = std::thread::spawn(move || call(&d, op));
        let (id, media) = a.until("the offer", |a| {
            a.group.events[HOST].drain(..).find_map(|e| match e {
                Event::Offer { id, media, purpose: Purpose::Files, .. } => Some((id, media)),
                _ => None,
            })
        });
        assert!(media.parts.iter().map(|p| p.path.as_str()).eq(want.iter().map(|w| w.0)));
        let (got, source) = (Got::default(), a.group.ids[ONE]);
        let item = cbb_core::bus::content::Item { sha256: cbb_core::bytes::sha256(&long), size };
        a.group.member(HOST).fetch(now, source, vec![item], Box::new(got.clone()));
        a.until("the host has the photo", |_| got.0.lock().unwrap().1.then_some(()));
        assert!(got.0.lock().unwrap().0 == long);
        assert!(!asked.is_finished(), "the host has not said yet that it saved them");
        a.group.member(HOST).arrived(now, source, id, how).unwrap();
        a.until("the answer", |_| asked.is_finished().then_some(()));
        let ended = asked.join().unwrap();
        match answer {
            Ok(()) => assert_eq!(ended, Ok(R::ClipSendMedia(api::ClipSendMediaResult { copy: None }))),
            Err(code) => assert_eq!(ended.unwrap_err().code, code),
        }
    }
    // The other takes none, and one that is unknown is not asked.
    let op = to(&a, TWO);
    assert_eq!(a.wait(op).unwrap_err().code, "command/no_files");
    let nobody = api::ClipSendMedia { parts: parts.clone(), device: vec![9; 32], ..Default::default() };
    a.has_settings();
    assert_eq!(a.code(Op::ClipSendMedia(nobody)), "devices/unknown");
}

#[test]
fn images_and_files_that_cannot_go_say_why() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let gone = api::MediaPart { file: "/no/such/file".into(), ..part("", "a.txt", b"") };
    for (parts, code) in [
        (vec![], "api/args"),
        (vec![gone], "clip/files"),
        (vec![part("image/x-other", "", b"x")], "clip/names"),
        (vec![part("", "a.txt", b"1"), part("", "A.txt", b"2")], "clip/names"),
        (vec![part("", "a", b""); 10_001], "clip/too_many"),
    ] {
        assert_eq!(a.code(send_media("", parts)), code);
    }
}

#[test]
fn a_text_too_long_says_so() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let e = a.call(send(&"x".repeat(1_100_000))).unwrap_err();
    assert_eq!((e.code.as_str(), e.kind), ("clip/too_long", api::error::Kind::Refused as i32));
    assert!(e.details.contains("1100000"), "{e:?}");
}

#[test]
fn a_device_that_goes_is_offline_and_the_apps_own_link_brings_it_near() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    a.group.stop(TWO);
    let two = a.id(TWO);
    a.until("the device is offline", |a| a.devices().iter().any(|d| d.id == two && !d.online && !d.near).then_some(()));
    let why = a.why();
    assert_eq!((why.len(), why[0].code.as_str()), (1, "devices_offline"));
    assert_eq!(why[0].devices, [api::DeviceRef { id: two.clone(), name: format!("device {TWO}") }]);
    let listed = |a: &App, offline| match a.call(Op::DevicesList(api::DevicesList { offline })) {
        Ok(R::DevicesList(l)) => l.devices.len(),
        r => panic!("{r:?}"),
    };
    assert_eq!((listed(&a, true), listed(&a, false)), (3, 2));
    a.call(Op::HostNear(api::HostNear { devices: vec![two.clone()] })).unwrap();
    let d = a.devices().into_iter().find(|d| d.id == two).unwrap();
    assert!(d.online && d.near, "{d:?}");
    // The state the screens draw follows by itself.
    a.until("the state shows it online", |a| {
        let events = a.events.lock().unwrap();
        let last = events.iter().rev().find_map(|e| if let E::StateChanged(s) = e { Some(s) } else { None })?;
        last.devices.iter().any(|d| d.id == two && d.near).then_some(())
    });
}

#[test]
fn the_order_of_the_tiles_is_kept_with_this_device_first() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let (me, host, two) = (a.id(ONE), a.id(HOST), a.id(TWO));
    let v = a.view(Op::DevicesView(api::DevicesView {}));
    assert_eq!((v.online, v.others, v.custom, v.tiles.len()), (2, 2, false, 3));
    let device = |id: &[u8]| api::Tile { tile: Some(api::tile::Tile::Device(id.to_vec())) };
    let arrange = |op| Op::DevicesArrange(api::DevicesArrange { op: Some(op) });
    use api::devices_arrange::{Move, New, Op as Wish};
    let mv = |item: &[u8], before: &[u8]| Wish::Move(Move { item: Some(device(item)), before: Some(device(before)) });
    let order = if v.tiles[1] == device(&host) { mv(&two, &host) } else { mv(&host, &two) };
    let v2 = a.view(arrange(order));
    assert!(v2.custom);
    assert_eq!(v2.tiles, [v.tiles[0].clone(), v.tiles[2].clone(), v.tiles[1].clone()]);
    assert_eq!(v2.tiles[0], device(&me));
    assert!(a.around.0.lock().unwrap().is_some(), "the order is kept");
    let v = a.view(arrange(Wish::New(New { name: "Desk".into(), devices: vec![host.clone(), two.clone()] })));
    let Some(api::tile::Tile::Collection(c)) = v.tiles.last().unwrap().tile.clone() else { panic!("{v:?}") };
    assert_eq!((c.name.as_str(), c.devices.len()), ("Desk", 2));
    assert_eq!(a.view(Op::DevicesView(api::DevicesView {})), v, "the next look shows the same");
    assert_eq!(a.code(arrange(mv(&me, &two))), "devices/arrange");
    assert_eq!(a.code(Op::DevicesArrange(api::DevicesArrange { op: None })), "api/args");
}

#[test]
fn what_waits_for_the_bus_and_what_cbb_has_not_written_say_which() {
    use api::process_open::{self as p, Kind as K};
    let unwritten = [
        Op::HostPushRenewals(api::HostPushRenewals::default()),
        Op::HostAttestStatus(api::HostAttestStatus::default()),
    ];
    let mut host = App::start(HOST, &[ONE]);
    host.meet(1);
    let mut member = App::start(ONE, &[HOST]);
    member.meet(1);
    let before = (host.snapshot(), host.devices().len());
    let rename = Op::DevicesDisplayName(api::DevicesDisplayName { device: host.id(ONE), name: "New".into() });
    let e = host.call(rename.clone()).unwrap_err();
    assert_eq!((e.code.as_str(), e.message.as_str()), ("bus/not_built", "CBB cannot do this yet."));
    assert!(e.details.contains("the bus has no function"), "{e:?}");
    assert_eq!(member.code(rename), "rights/not_root");
    let op = open(K::Invite(p::Invite::default()));
    assert_eq!((host.code(op.clone()), member.code(op)), ("away/off".into(), "rights/not_root".into()));
    let add = p::AddDevice { digits: "55667788".into(), ..Default::default() };
    assert_eq!(member.code(open(K::AddDevice(add))), "rights/not_admin");
    for a in [&host, &member] {
        for op in &unwritten {
            let e = a.call(op.clone()).unwrap_err();
            assert_eq!((e.code.as_str(), e.kind), ("engine/not_written", api::error::Kind::Refused as i32), "{op:?}");
            assert!(e.details.len() > "not written on the bus yet: ".len());
        }
        assert_eq!(a.code(open(K::CreateGroup(p::CreateGroup::default()))), "group/already");
        assert_eq!(a.code(open(K::Join(p::Join::default()))), "group/already");
        assert_eq!(a.code(Op::ProcessOpen(api::ProcessOpen { kind: None, ..Default::default() })), "api/args");
        assert_eq!(a.code(Op::ProcessNext(api::ProcessNext::default())), "process/unknown");
        assert_eq!(a.code(Op::GroupDismiss(api::GroupDismiss::default())), "notice/unknown");
        assert!(matches!(a.call(Op::AwayStatus(api::AwayStatus {})), Ok(R::Away(w)) if !w.on));
        assert!(matches!(a.call(Op::ClipStanding(api::ClipStanding {})), Ok(R::Standing(s)) if !s.sync_off));
        assert!(
            matches!(a.call(Op::GroupNotices(api::GroupNotices {})), Ok(R::GroupNotices(n)) if n.notices.is_empty())
        );
        a.call(Op::HostPause(api::HostPause {})).unwrap();
        a.call(Op::HostResume(api::HostResume {})).unwrap();
    }
    let level = Op::GroupKeyLevel(api::GroupKeyLevel::default());
    assert_eq!((host.code(level.clone()), member.code(level)), ("engine/not_written".into(), "rights/not_root".into()));
    assert_eq!((host.snapshot(), host.devices().len()), before, "nothing changed");
}

fn remove(device: Vec<u8>) -> Op {
    Op::MembersRemove(api::MembersRemove { device, ..Default::default() })
}

/// The person removes a device that is connected and one that is off: the
/// owner's key opens for each, the first one hears of it at once, and the
/// app shows the group without them.
#[test]
fn the_main_device_removes_devices() {
    let mut a = App::hosts(&[ONE, TWO], Chip::default());
    a.meet(2);
    let chip = a.around.4.lock().unwrap().clone().unwrap().0;
    let opened = chip.load(Ordering::Relaxed);
    let (one, off) = (a.id(ONE), a.id(OUTSIDE));
    let named = |a: &App, id: &[u8]| a.devices().into_iter().find(|d| d.id == id).map(|d| (d.name, d.last_seen_ms));
    let (name, seen) = named(&a, &off).expect("the host lists the one it never met");
    assert!(!name.is_empty() && seen == 0, "{name:?} {seen}");
    assert!(named(&a, &one).unwrap().1 > 0);

    a.events.lock().unwrap().clear();
    let R::MembersRemove(r) = a.call(remove(one.clone())).unwrap() else { panic!() };
    assert_eq!(r.device.unwrap().id, one);
    a.until("the removed device knows", |a| {
        (a.group.member(ONE).waiting() == Some(Waiting::Stopped(StopReason::Removed))).then_some(())
    });
    a.until("the app hears of it", |a| {
        a.events.lock().unwrap().iter().any(|e| matches!(e, E::GroupChanged(_))).then_some(())
    });
    assert_eq!(named(&a, &one), None);
    let R::MembersRemove(r) = a.call(remove(off.clone())).unwrap() else { panic!() };
    assert_eq!(r.device.unwrap(), api::DeviceRef { id: off.clone(), name });
    assert_eq!((named(&a, &off), a.devices().len()), (None, 2));
    assert_eq!(chip.load(Ordering::Relaxed), opened + 2);

    for (id, code) in [(one, "devices/unknown"), (a.id(HOST), "devices/unknown"), (vec![1], "api/args")] {
        assert_eq!(a.code(remove(id)), code);
    }
    a.meet(1);
}

/// Without the keys of the group owner nobody is removed, and the person
/// hears why.
#[test]
fn a_main_device_whose_owner_keys_do_not_open_removes_nobody() {
    let (busy, lost) = (Unopened::Now("busy".into()), Unopened::Lost("another chip".into()));
    for (why, code) in [(busy, "records/key"), (lost, "records/key_lost"), (Unopened::Declined, "owner/declined")] {
        let a = App::hosts(&[], Chip(Arc::default(), Some(why), Arc::default()));
        assert_eq!(a.code(remove(a.id(ONE))), code);
        assert_eq!(a.devices().len(), 4);
    }
    let a = App::start(HOST, &[]);
    assert_eq!(a.code(remove(a.id(ONE))), "engine/unavailable");
    *a.around.4.lock().unwrap() = Some(Chip::default());
    let e = a.call(remove(a.id(ONE))).unwrap_err();
    assert_eq!(e.code, "records/damaged");
    assert!(e.details.contains("there is no record of them"), "{e:?}");
    assert_eq!(a.devices().len(), 4);
}

/// While the person is asked to confirm, the app shows the group as before.
#[test]
fn the_app_goes_on_while_the_person_confirms() {
    // The host of a closed group knows only the devices it met, here none.
    for (closes, left) in [(false, 3), (true, 1)] {
        let chip = Chip::default();
        let (opened, asks) = (chip.0.clone(), chip.2.clone());
        let a = App::hosts(&[], chip);
        let before = opened.load(Ordering::Relaxed);
        let ask = |op| {
            let (d, (said, hears)) = (a.d.clone(), std::sync::mpsc::channel());
            std::thread::spawn(move || drop(said.send(call(&d, op))));
            hears
        };
        let asked = asks.lock().unwrap();
        let done = ask(if closes { CLOSE } else { remove(a.id(ONE)) });
        let end = Instant::now() + PATIENCE;
        while opened.load(Ordering::Relaxed) == before {
            assert!(Instant::now() < end, "nobody asked for the key");
            std::thread::yield_now();
        }
        let shown = ask(Op::GroupNotices(api::GroupNotices {})).recv_timeout(PATIENCE);
        let R::GroupNotices(_) = shown.expect("the notices wait for the person").unwrap() else { panic!() };
        assert_eq!((a.devices().len(), a.snapshot().halted), (4, false));
        drop(asked);
        assert!(done.recv_timeout(PATIENCE).unwrap().is_ok());
        assert_eq!((a.devices().len(), a.snapshot().halted), (left, closes));
    }
}

const LEAVE: Op = Op::GroupLeave(api::GroupLeave { close: false, without_closing: false });
const CLOSE: Op = Op::GroupLeave(api::GroupLeave { close: true, without_closing: false });
const LEAVE_WITHOUT_CLOSING: Op = Op::GroupLeave(api::GroupLeave { close: false, without_closing: true });
/// The main device is still in the group that is closed.
const STAYS: R = R::GroupLeave(api::GroupLeaveResult { closed: true });

/// The person closes the group on its main device, which names the others
/// before that. Those that hear it erase the group; the main device stays,
/// tells one that comes later, and leaves when the person says so.
#[test]
fn the_main_device_closes_its_group() {
    let closed = Some(Waiting::Stopped(StopReason::GroupClosed));
    let mut a = App::hosts(&[ONE], Chip::default());
    a.meet(1);
    let me = a.id(HOST);
    let mut others: Vec<String> = a.devices().into_iter().filter(|d| d.id != me).map(|d| d.name).collect();
    let refused = a.call(LEAVE).unwrap_err();
    let mut named: Vec<&str> = refused.details.lines().collect();
    others.sort();
    named.sort_unstable();
    assert_eq!((refused.code.as_str(), named.len()), ("group/root_leaves", 3));
    assert_eq!(named, others);

    let chip = a.around.4.lock().unwrap().clone().unwrap().0;
    let opened = chip.load(Ordering::Relaxed);
    let unsaved = |a: &App| {
        let R::GroupNotices(n) = a.call(Op::GroupNotices(api::GroupNotices {})).unwrap() else { panic!() };
        n.notices.iter().any(|n| n.kind == "recovery_not_saved")
    };
    assert!(unsaved(&a));
    a.events.lock().unwrap().clear();
    assert_eq!(a.call(CLOSE), Ok(STAYS));
    assert!(!unsaved(&a), "a closed group needs no recovery key");
    a.until("the other one knows", |a| (a.group.member(ONE).waiting() == closed).then_some(()));
    a.until("the app hears it", |a| {
        let events = a.events.lock().unwrap();
        events.iter().any(|e| matches!(e, E::GroupChanged(g) if g.halted)).then_some(())
    });
    assert!(a.hello().in_group);
    let shown = a.snapshot();
    assert!(shown.halted);
    assert_eq!(a.why().iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), ["group_closed"]);
    assert!(a.devices().iter().filter(|d| d.id != me).all(|d| !d.actions.iter().any(|a| a == "remove")));
    assert_eq!(a.code(remove(a.id(ONE))), "group/closed");
    assert_eq!(a.call(CLOSE), Ok(STAYS), "once more changes nothing");
    assert_eq!(chip.load(Ordering::Relaxed), opened + 1, "the closure opens once");

    a.group.start(TWO).unwrap();
    a.until("one that comes later knows", |a| (a.group.member(TWO).waiting() == closed).then_some(()));
    assert_eq!(a.call(LEAVE), Ok(R::GroupLeave(api::GroupLeaveResult { closed: false })));
    assert!(!a.hello().in_group);
    assert_eq!(a.status().why, [], "it left by itself");
}

/// Nobody but the main device closes the group, and it not without the
/// person's keys. Alone in the group it has nobody to tell.
#[test]
fn a_group_is_closed_by_its_main_device_for_the_others() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    assert_eq!(a.code(CLOSE), "rights/not_root");
    for (why, code) in [(Unopened::Now("busy".into()), "records/key"), (Unopened::Declined, "owner/declined")] {
        let a = App::hosts(&[], Chip(Arc::default(), Some(why), Arc::default()));
        assert_eq!(a.code(CLOSE), code);
        assert!(!a.snapshot().halted, "the group goes on");
    }
    let a = App::hosts(&[], Chip::default());
    for d in [ONE, TWO, OUTSIDE] {
        a.call(remove(a.id(d))).unwrap();
    }
    assert_eq!(a.call(CLOSE), Ok(R::GroupLeave(api::GroupLeaveResult { closed: false })));
    assert!(!a.hello().in_group);
}

/// A main device whose system lost the keys of the group owner can neither
/// close the group nor remove a device. It leaves when the person agrees to
/// leave the others behind, who keep the group. The engine takes that word
/// only once it saw itself that the keys are gone for good.
#[test]
fn a_main_device_whose_keys_are_gone_leaves_without_closing() {
    let hosts = |others: &[usize], why| App::hosts(others, Chip(Arc::default(), why, Arc::default()));
    let opened = |a: &App| a.around.4.lock().unwrap().as_ref().unwrap().0.load(Ordering::Relaxed);
    for (why, code) in [
        (None, "group/root_leaves"),
        (Some(Unopened::Now("busy".into())), "records/key"),
        (Some(Unopened::Damaged("cut".into())), "records/damaged"),
        (Some(Unopened::Declined), "owner/declined"),
    ] {
        let a = hosts(&[], why);
        let e = a.call(LEAVE_WITHOUT_CLOSING).unwrap_err();
        assert_eq!(e.code, code);
        assert!(code != "group/root_leaves" || e.details.lines().count() == 3, "it names the others: {e:?}");
        assert!(a.hello().in_group && !a.snapshot().halted, "{code}: the group goes on");
        assert_eq!(opened(&a), 1, "the engine looked itself");
    }

    let mut a = hosts(&[ONE], Some(Unopened::Lost("no such key".into())));
    a.meet(1);
    assert_eq!(a.code(LEAVE), "group/root_leaves");
    assert_eq!(opened(&a), 0, "nobody is asked for a leave that is refused anyway");
    assert_eq!(a.code(remove(a.id(TWO))), "records/key_lost");
    assert_eq!(a.code(CLOSE), "records/key_lost");
    assert_eq!(a.code(LEAVE), "group/root_leaves", "that the keys are gone is not the person's word");
    let both = Op::GroupLeave(api::GroupLeave { close: true, without_closing: true });
    assert_eq!(a.code(both), "api/args");
    assert!(a.hello().in_group);
    assert_eq!(a.call(LEAVE_WITHOUT_CLOSING), Ok(R::GroupLeave(api::GroupLeaveResult { closed: false })));
    assert!(!a.hello().in_group);
    assert_eq!((a.snapshot(), a.status().why), (api::GroupSnapshotResult::default(), Vec::new()));
    assert_eq!(a.group.member(ONE).waiting(), None, "the other one keeps the group");

    // A device that is not the main one leaves as always.
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    assert_eq!(a.wait(LEAVE_WITHOUT_CLOSING), Ok(R::GroupLeave(api::GroupLeaveResult { closed: false })));
}

/// What could not be erased is a group still, which says why, and the person
/// may leave once more.
#[test]
fn leaving_that_fails_may_be_tried_again() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let full = api::Error { details: "ENOSPC".into(), ..error::failed("records/unsaved", "The disk is full.") };
    *a.around.2.lock().unwrap() = Some(full.clone());
    let e = a.wait(LEAVE).unwrap_err();
    assert_eq!((&e.code, &e.details), (&full.code, &full.details));
    let one = a.id(ONE);
    let met = a.group.member(HOST).devices();
    assert!(met.iter().any(|d| d.peer.id.0[..] == one[..] && d.left), "the others know it: {met:?}");
    assert!(a.hello().in_group);
    assert!(a.why().iter().any(|w| w.code == "broken" && w.detail.contains("ENOSPC")), "{:?}", a.why());
    assert_eq!(a.code(send("x")), "records/unsaved");
    assert_eq!(a.code(CLOSE), "records/unsaved", "the others would not hear it");
    assert!(a.hello().in_group);
    let done = api::GroupLeaveResult::default();
    assert_eq!(a.call(LEAVE), Ok(R::GroupLeave(done)));
    assert!(!a.hello().in_group);
    assert_eq!(a.snapshot(), api::GroupSnapshotResult::default());
    let none = error::no_group().code;
    assert_eq!([LEAVE, send("x")].map(|op| a.code(op)), [none.clone(), none]);
    assert!(a.lines.lock().unwrap().iter().any(|l| l == "this device left its group"));
}

/// The group is closed while the app runs: the device erases it without a
/// question, and the app hears it and says why until the next group.
#[test]
fn a_device_of_a_closed_group_erases_it_by_itself() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    a.events.lock().unwrap().clear();
    let closure = a.group.closure();
    a.group.give(HOST, &closure);
    let codes = |w: Vec<api::Why>| w.into_iter().map(|w| w.code).collect::<Vec<_>>();
    // The status answers at any moment, and never without the reason.
    let first = a.until("the device is in no group", |a| {
        (0..50).map(|_| a.status()).find(|s| s.group.is_empty() || s.standing.is_none())
    });
    assert_eq!((first.group.as_str(), codes(first.why)), ("", vec!["group_closed".to_owned()]));
    a.until("the app hears it", |a| {
        let events = a.events.lock().unwrap();
        events.iter().any(|e| *e == E::GroupChanged(api::GroupSnapshotResult::default())).then_some(())
    });
    assert_eq!(*a.around.3.lock().unwrap(), Some(Over::Closed));
    assert_eq!(codes(a.status().why), ["group_closed"]);
    assert_eq!(a.code(Op::DevicesWhy(api::DevicesWhy {})), "group/none");
    let shown = a.until("the state of the app says it", |a| {
        let events = a.events.lock().unwrap();
        let last = events.iter().rev().find_map(|e| if let E::StateChanged(s) = e { Some(s.clone()) } else { None });
        last.filter(|s| s.engine.as_ref().unwrap().group.is_empty())
    });
    assert_eq!(codes(shown.why), ["group_closed"]);
    assert!(a.lines.lock().unwrap().iter().any(|l| l == "the group was closed, and this device erased it"));
    let host = a.group.member(HOST).waiting();
    assert_eq!(host, Some(Waiting::Stopped(StopReason::GroupClosed)), "the host stays in it");
}

/// The disk refuses to erase the group that is over: the app says the error,
/// and the person leaves the group by hand.
#[test]
fn a_group_that_is_over_and_not_erased_says_so() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let full = api::Error { details: "ENOSPC".into(), ..error::failed("records/unsaved", "The disk is full.") };
    *a.around.2.lock().unwrap() = Some(full.clone());
    let closure = a.group.closure();
    a.group.give(HOST, &closure);
    let bug = a.until("the error is told", |a| {
        a.events.lock().unwrap().iter().find_map(|e| if let E::EngineBug(b) = e { Some(b.clone()) } else { None })
    });
    assert_eq!((bug.code, bug.details), (full.code, full.details));
    assert!(a.hello().in_group);
    a.call(LEAVE).unwrap();
    assert!(!a.hello().in_group);
}

/// The way out of a group whose records do not open.
#[test]
fn a_device_leaves_a_group_that_does_not_run() {
    let broken = error::failed("records/damaged", "The records are damaged.");
    let a = App::open(Group::new(), ONE, Some(Err(broken)));
    assert_eq!(a.code(send("x")), "records/damaged");
    a.call(LEAVE).unwrap();
    assert!(!a.hello().in_group);
}

/// The notices of the group and of the program around are one list, and each
/// closes for good.
#[test]
fn the_notices() {
    let mut a = App::start(HOST, &[ONE, TWO]);
    a.meet(2);
    a.around.keep_arrangement(b"x").unwrap();
    let now = a.group.now;
    a.group.member(TWO).leave(now, |_| Box::new(|_| {})).unwrap();
    let get = |a: &App| match a.call(Op::GroupNotices(api::GroupNotices {})) {
        Ok(R::GroupNotices(n)) => n.notices,
        r => panic!("{r:?}"),
    };
    let notices = a.until("both notices", |a| Some(get(a)).filter(|n| n.len() == 2));
    let kinds: Vec<&str> = notices.iter().map(|n| n.kind.as_str()).collect();
    assert_eq!(kinds, ["device_left", "refused"]);
    let left = a.id(TWO);
    let away = a.why().into_iter().filter(|w| w.code == "devices_offline").flat_map(|w| w.devices);
    assert_eq!(away.map(|d| d.id).collect::<Vec<_>>(), [a.id(OUTSIDE)], "one that left is not away");
    let state = a.until("the state says it", |a| match a.call(Op::StateGet(api::StateGet {})) {
        Ok(R::State(s)) => Some(s).filter(|s| s.notices.len() == 2),
        r => panic!("{r:?}"),
    });
    assert!(state.devices.iter().any(|d| d.id == left && d.leaving && !d.online));
    for n in notices {
        a.call(Op::GroupDismiss(api::GroupDismiss { id: n.id.clone() })).unwrap();
        assert_eq!(a.code(Op::GroupDismiss(api::GroupDismiss { id: format!("own{}", n.id) })), "notice/unknown");
    }
    assert_eq!(get(&a), []);
}

fn tell(device: &[u8], command: Command) -> Op {
    Op::CommandSend(api::CommandSend { device: device.to_vec(), command: Some(command) })
}

fn paste(text: &str) -> Command {
    let what = Some(api::command_send::paste::What::Text(text.into()));
    Command::Paste(api::command_send::Paste { what, enter: true, ..Default::default() })
}

fn action(id: &str) -> Command {
    Command::Action(api::command_send::Action { id: id.into() })
}

/// An app that asks before the first state went out to it: its keeper knows
/// no device.
struct Untold {
    engine: Arc<Cpb>,
    keeper: Arc<Keeper>,
}

impl Engine for Untold {
    fn hello(&self, hello: &api::EngineHello) -> api::EngineHelloResult {
        self.engine.hello(hello)
    }

    fn call(&self, op: Op) -> Answer {
        self.keeper.run(op, |op| self.engine.call(op))
    }
}

impl App {
    fn untold(&self) -> Arc<Dispatcher> {
        let nothing = Arc::new(|_| Err(error::closed()));
        let keeper = Keeper::new(nothing, Arc::new(|_| {}), Timing::default());
        let engine = Arc::new(Untold { engine: self.engine.clone(), keeper });
        Arc::new(Dispatcher::new(engine, api::ErrorMode::Debug, Arc::new(|_: &str| {})))
    }
}

/// The app pastes on another device and hears how it ended; what the device
/// did not do is the same error for every command, and whether the app was
/// told of the device before or not.
#[test]
fn a_command_of_the_app_is_carried_out_and_its_end_comes_back() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let two = a.id(TWO);
    a.until("the state has the device", |a| match a.call(Op::StateGet(api::StateGet {})) {
        Ok(R::State(s)) => s.devices.iter().any(|d| d.id == two).then_some(()),
        r => panic!("{r:?}"),
    });
    // The reason in words stays in the log of the device that refused.
    let ends = [
        (Outcome::Refused { word: "locked".into(), reason: "nobody is here".into() }, "command/locked", ""),
        (Outcome::Refused { word: String::new(), reason: "not now".into() }, "command/refused", "code 0x0007"),
    ];
    let both = [a.d.clone(), a.untold()];
    for d in &both {
        a.d = d.clone();
        for command in [paste("ls\n"), Command::PasteOff(api::command_send::Empty {})] {
            assert_eq!(a.wait_with(tell(&two, command.clone()), TWO, &Outcome::Done), Ok(R::Done(api::Done {})));
            for (end, code, details) in &ends {
                let not = a.wait_with(tell(&two, command.clone()), TWO, end).unwrap_err();
                assert_eq!((not.code.as_str(), not.details.as_str()), (*code, *details));
            }
        }
    }
    a.group.stop(TWO);
    a.until("it is away", |a| a.devices().iter().any(|d| d.id == two && !d.online).then_some(()));
    for d in both {
        a.d = d;
        let away = a.call(tell(&two, paste("x"))).unwrap_err();
        assert_eq!((away.code.as_str(), away.details.as_str()), ("commands/not_done", "the device is offline"));
    }
    assert_eq!(a.code(tell(b"nobody", paste("x"))), "devices/unknown");
    a.has_settings();
    assert_eq!(a.code(tell(&[9; 32], paste("x"))), "devices/unknown");
    assert_eq!(a.code(tell(&a.id(ONE), paste("x"))), "api/args", "not on itself");
    assert_eq!(a.code(Op::CommandSend(api::CommandSend { device: two, command: None })), "api/args");
}

/// What another device asks for reaches the program around, and it hears how
/// that ended.
#[test]
fn a_command_of_another_device_is_carried_out() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let me = a.group.ids[ONE];
    let ask = |a: &mut App, order: Order| {
        let (ended, now) = (Arc::new(Mutex::new(None)), a.group.now);
        let end = ended.clone();
        a.group.member(HOST).command(now, me, order, Box::new(move |o| *end.lock().unwrap() = Some(o))).unwrap();
        a.until("the command ended", |_| ended.lock().unwrap().clone())
    };
    let act = |name: &str| Order::Action(name.into());
    assert_eq!(ask(&mut a, act("lock")), Outcome::Done);
    let (from, command) = a.around.1.lock().unwrap().last().cloned().unwrap();
    assert_eq!((from.device.id, from.host, from.kind), (a.id(HOST), true, api::DeviceKind::Computer));
    assert_eq!(command, action("lock"));
    // The reason stays in the log of the device that refused.
    let missing = Outcome::refused("action_missing");
    assert_eq!(ask(&mut a, act("dance")), missing);
    let Outcome::Refused { word, reason } = ask(&mut a, act("break")) else { panic!("it broke") };
    assert_eq!((word.as_str(), reason.as_str()), ("", "code 0x0007"));
    assert!(a.lines.lock().unwrap().iter().any(|l| l.contains("it broke")));
    let turn = |switch, on| Order::Set(Set { switch, on, for_ms: 0 });
    assert_eq!(ask(&mut a, turn(Switch::Paste, false)), Outcome::refused("no_command"));
    assert_eq!(ask(&mut a, turn(Switch::Actions, true)), Outcome::refused("no_command"));
    assert!(a.lines.lock().unwrap().iter().any(|l| l.contains("action_missing: no such action")));
}

/// A device muted by another one says who did it, and ends it itself.
#[test]
fn a_mute_shows_on_both_ends_and_the_device_ends_it() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let (now, me, host) = (a.group.now, a.group.ids[ONE], a.id(HOST));
    let mute = |for_ms| Order::Set(Set { switch: Switch::Mute, on: true, for_ms });
    a.group.member(HOST).command(now, me, mute(3_600_000), Box::new(|_| {})).unwrap();
    let standing = |a: &App| match a.call(Op::ClipStanding(api::ClipStanding {})) {
        Ok(R::Standing(s)) => s,
        r => panic!("{r:?}"),
    };
    a.until("the app is muted", |a| standing(a).muted.then_some(()));
    let s = standing(&a);
    assert!(s.muted_until_ms > 0 && !s.sync_off);
    assert_eq!(s.by, Some(api::DeviceRef { id: host.clone(), name: format!("device {HOST}") }));
    let why = a.why();
    assert_eq!((why[0].code.as_str(), why[0].until_ms), ("muted", s.muted_until_ms));
    assert_eq!(a.devices()[0].actions, ["unmute"]);
    a.call(tell(&a.id(ONE), Command::Unmute(api::command_send::Empty {}))).unwrap();
    assert!(!standing(&a).muted);
    // The app mutes the other one.
    let muted = |a: &App| a.devices().into_iter().find(|d| d.id == host).unwrap();
    assert_eq!(muted(&a).actions, ["mute"]);
    let r = a.wait(tell(&host, Command::Mute(api::command_send::Mute { for_ms: 60_000 })));
    assert_eq!(r, Ok(R::Done(api::Done {})));
    a.until("the other shows as muted", |a| muted(a).standing.filter(|s| s.muted && s.muted_until_ms > 0));
    assert_eq!(muted(&a).actions, ["unmute"]);
    assert!(a.why().iter().any(|w| w.code == "devices_muted" && w.devices[0].id == host));
    for (command, off) in [
        (Command::SyncOff(api::command_send::Mute::default()), true),
        (Command::SyncOn(api::command_send::Empty {}), false),
    ] {
        a.call(tell(&a.id(ONE), command)).unwrap();
        assert_eq!(standing(&a).sync_off, off);
        assert_eq!(a.devices()[0].standing.as_ref().is_some_and(|s| s.sync_off), off, "its own row says so");
    }
}

/// Remote paste, the quick actions and the files of another computer show as
/// what its own user lets the others do there, while it is near.
#[test]
fn a_computer_shows_what_its_user_lets_the_others_do() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let host = a.id(HOST);
    let does = |a: &App| a.devices().into_iter().find(|d| d.id == host).unwrap().actions;
    assert_eq!(does(&a), ["mute"]);
    for (paste, actions, files, shows) in [
        (true, false, false, vec!["mute", "paste"]),
        (true, true, false, vec!["mute", "paste", "actions"]),
        (false, false, true, vec!["mute", "send_files"]),
        (false, false, false, vec!["mute"]),
    ] {
        let now = a.group.now;
        a.group.member(HOST).carries_out(now, Carries { paste, actions });
        a.group.member(HOST).takes_files(now, files);
        a.until("the app shows it", |a| (does(a) == shows).then_some(()));
    }
    let now = a.group.now;
    a.group.member(HOST).carries_out(now, Carries { paste: true, actions: true });
    a.group.member(HOST).takes_files(now, true);
    a.until("the app shows it", |a| (does(a).len() == 4).then_some(()));
    a.group.path(HOST, false);
    a.until("it is away", |a| does(a).is_empty().then_some(()));
}

/// The host sets how long copies live and who is an admin; every device of
/// the group shows it.
#[test]
fn the_host_sets_the_lifetimes_and_the_admins() {
    let lives = |copy_ms, secret_ms| Op::GroupLifetimes(api::GroupLifetimes { copy_ms, secret_ms });
    let make = |device: &[u8]| Op::AdminsMake(api::AdminsMake { device: device.to_vec() });
    let take = |device: &[u8]| Op::AdminsTake(api::AdminsTake { device: device.to_vec() });
    let mut host = App::hosts(&[ONE], Chip::default());
    host.meet(1);
    let one = host.id(ONE);
    let snapshot = host.snapshot();
    assert_eq!((snapshot.copy_ttl_ms, snapshot.secret_ttl_ms), (300_000, 60_000));
    let set = host.call(lives(Some(600_000), None)).unwrap();
    assert_eq!(set, R::GroupLifetimes(api::GroupLifetimesResult { copy_ms: 600_000, secret_ms: 60_000 }));
    host.call(send("ten minutes")).unwrap();
    let Ok(R::ClipCurrent(c)) = host.call(Op::ClipCurrent(api::ClipCurrent {})) else { panic!("no copy") };
    assert!(c.copy.unwrap().ttl_ms > 590_000);
    assert_eq!(host.code(lives(Some(1), None)), "group/lifetime");
    let device = Some(api::DeviceRef { id: one.clone(), name: format!("device {ONE}") });
    assert_eq!(host.call(make(&one)).unwrap(), R::AdminsMake(api::AdminsMakeResult { device: device.clone() }));
    let shown = |a: &App| {
        let d = a.devices().into_iter().find(|d| d.id == one).unwrap();
        (d.admin, d.actions)
    };
    assert_eq!(shown(&host), (true, ["remove", "take_admin", "drop_copy", "mute"].map(String::from).to_vec()));
    host.until("the admin has the settings", |a| {
        let s = a.group.member(ONE).settings().clone();
        (s.copy_ms == 600_000 && s.is_admin(a.group.ids[ONE])).then_some(())
    });
    assert_eq!(host.call(take(&one)).unwrap(), R::AdminsTake(api::AdminsTakeResult { device }));
    assert_eq!(shown(&host).1[1], "make_admin");
    assert_eq!(host.code(take(&one)), "rights/take_admin");
    assert_eq!((host.code(make(&host.id(HOST))), host.code(make(b"x"))), ("devices/unknown".into(), "api/args".into()));
}

/// An admin sees that it is one, and still changes nothing itself.
#[test]
fn an_admin_knows_it_and_changes_no_settings() {
    let mut group = Group::new();
    group.change_owner_key(1);
    let mut a = App::of(group, ONE, &[HOST], None, |t| t);
    a.meet(1);
    a.group.set_admin(ONE, true).unwrap();
    a.until("the app is an admin's", |a| (a.snapshot().role == Role::Admin as i32).then_some(()));
    assert_eq!((a.hello().role, a.status().role), (Role::Admin as i32, Role::Admin as i32));
    assert!(a.devices()[0].admin && a.devices()[1].actions == ["mute"]);
    for op in [
        Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(60_000), secret_ms: None }),
        Op::AdminsTake(api::AdminsTake { device: a.id(ONE) }),
    ] {
        assert_eq!(a.code(op), "rights/not_root");
    }
}

#[test]
fn a_device_in_no_group_says_what_it_can_begin() {
    use api::process_open::{self as p, Kind as K};
    let a = App::open(Group::new(), ONE, None);
    let h = a.hello();
    assert_eq!((h.in_group, h.role), (false, 0));
    let s = a.status();
    assert_eq!((s.device.unwrap().name.as_str(), s.standing, s.why.len()), ("This phone", None, 0));
    assert_eq!(a.snapshot(), api::GroupSnapshotResult::default());
    let join = |code| open(K::Join(p::Join { code, ..Default::default() }));
    use p::join::Code;
    for (op, code) in [
        (join(None), "api/args"),
        (join(Some(Code::Digits("55667788".into()))), "join/host_digits"),
        (join(Some(Code::Invite("x".into()))), "join/not_invite"),
    ] {
        assert_eq!(a.code(op), code);
    }
    let invite = api::ProcessReadInvite { invite: "cbb".into() };
    assert_eq!(a.code(Op::ProcessReadInvite(invite)), "join/not_invite");
    for op in [
        send("nobody hears"),
        press("x"),
        Op::DevicesList(api::DevicesList::default()),
        Op::DevicesWhy(api::DevicesWhy {}),
        Op::GroupLeave(api::GroupLeave::default()),
        Op::GroupNotices(api::GroupNotices {}),
        Op::MembersRemove(api::MembersRemove::default()),
        Op::AwayStatus(api::AwayStatus {}),
        Op::HostWait(api::HostWait { timeout_ms: 1 }),
        open(K::AddDevice(p::AddDevice::default())),
    ] {
        assert_eq!(a.code(op.clone()), "group/none", "{op:?}");
    }
    a.call(Op::HostNear(api::HostNear { devices: vec![vec![1]] })).unwrap();
}

#[test]
fn the_program_around_answers_the_rest_with_the_names_of_the_group() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let Ok(R::EngineBug(b)) = a.call(Op::EngineBug(api::EngineBug {})) else { panic!("no answer") };
    assert_eq!(b.details, format!("device {HOST}, This phone"));
    assert_eq!(a.code(Op::HostPushKey(api::HostPushKey {})), "engine/unavailable");
}

#[test]
fn without_the_host_the_app_says_the_host_is_silent() {
    let mut a = App::start(ONE, &[TWO]);
    let why = a.until("the app says why", |a| Some(a.why()).filter(|w| !w.is_empty()));
    assert_eq!((why[0].code.as_str(), why[0].level), ("host_silent", api::why::Level::Stop as i32));
    a.group.start(HOST).unwrap();
    a.meet(2);
    assert!(a.why().is_empty());
}

#[test]
fn a_device_that_slept_through_too_many_owner_keys_says_that_it_was_away_too_long() {
    let mut a = App::start(ONE, &[TWO]);
    a.group.stop(TWO);
    a.group.change_owner_key(17);
    a.group.start(HOST).unwrap();
    let why = a.until("the app says why", |a| Some(a.why()).filter(|w| w.iter().any(|w| w.code == "behind")));
    let api::Why { code, level, detail, .. } = &why[0];
    let stop = api::why::Level::Stop as i32;
    assert_eq!(
        (why.len(), code.as_str(), *level, detail.as_str()),
        (1, "behind", stop, "CPB_EVENT_UPDATE_UNAVAILABLE")
    );
}

/// A way to the others that breaks on demand.
struct Breaks {
    inner: Box<dyn Transport>,
    now: Arc<Mutex<bool>>,
}

impl Transport for Breaks {
    fn send(&mut self, to: To, message: &[u8]) -> Result<(), SendError> {
        self.inner.send(to, message)
    }

    fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
        assert!(!*self.now.lock().unwrap_or_else(|e| e.into_inner()), "broken on purpose");
        self.inner.receive()
    }

    fn reached(&self) -> Vec<Path> {
        self.inner.reached()
    }
}

#[test]
fn a_group_that_breaks_says_its_error_to_everybody_who_asks() {
    let now: Arc<Mutex<bool>> = Arc::default();
    let n = now.clone();
    let mut a = App::with(ONE, &[HOST], move |inner| Box::new(Breaks { inner, now: n }));
    a.meet(1);
    *now.lock().unwrap() = true;
    a.group.copy(HOST, "never read");
    let bug = a.until("the break is told", |a| {
        a.events.lock().unwrap().iter().find_map(|e| if let E::EngineBug(b) = e { Some(b.clone()) } else { None })
    });
    assert_eq!((bug.code.as_str(), bug.kind), ("engine/panic", api::error::Kind::Bug as i32));
    assert!(bug.details.contains("broken on purpose"));
    let e = a.call(send("lost")).unwrap_err();
    assert_eq!(e, bug, "the cause, not that the engine is closed");
    let why = a.why();
    assert_eq!(why[0].code, "broken");
    assert!(why[0].detail.contains("broken on purpose"), "{why:?}");
    assert!(a.lines.lock().unwrap().iter().any(|l| l.contains("broken on purpose")), "it is in the log");
    assert!(a.hello().in_group && !a.status().group.is_empty());
}

#[test]
fn a_group_that_does_not_start_says_why_and_the_app_goes_on() {
    let e = error::failed("records/damaged", "The saved group of this device is damaged.");
    let e = error::Details::details(e, "2-0.record is missing");
    let a = App::open(Group::new(), ONE, Some(Err(e.clone())));
    assert!(a.hello().in_group && !a.status().group.is_empty(), "the device is in its group still");
    assert_eq!(a.call(send("lost")).unwrap_err(), e);
    let why = a.why();
    assert_eq!((why[0].code.as_str(), why[0].value.as_str()), ("damaged", "records/damaged"));
    assert!(why[0].detail.contains("records/damaged") && why[0].detail.contains("2-0.record"), "{why:?}");
    assert!(a.lines.lock().unwrap().iter().any(|l| l.contains("2-0.record is missing")), "it is in the log");
    // What is about no group works.
    assert!(a.call(Op::EngineBug(api::EngineBug {})).is_ok());
    a.d.close();
}

/// A restart mends neither damaged records nor a full disk, so each has a
/// reason of its own, and the person can do what it says, on the main device
/// too.
#[test]
fn what_a_restart_does_not_mend_says_what_does() {
    for (code, reason) in
        [("records/damaged", "damaged"), ("bus/broken_record", "damaged"), ("records/full", "disk_full")]
    {
        let e = error::Details::details(error::failed(code, "No."), "why");
        let a = App::open(Group::new(), HOST, Some(Err(e)));
        let why = a.why();
        assert_eq!((why[0].code.as_str(), why[0].value.as_str()), (reason, code));
        assert!(why[0].detail.ends_with("(why)"), "{why:?}");
        let R::GroupLeave(left) = a.call(Op::GroupLeave(api::GroupLeave::default())).unwrap() else { panic!() };
        assert!(!left.closed && !a.hello().in_group, "{code}");
        a.d.close();
    }
}

/// Waiting does not help there, so the person is told another thing.
#[test]
fn a_lost_key_is_a_reason_of_its_own() {
    let e = error::refused("records/key_lost", "This device's security chip does not have the key.");
    let a = App::open(Group::new(), ONE, Some(Err(error::Details::details(e, "another Name"))));
    let why = a.why();
    assert_eq!((why[0].code.as_str(), why[0].value.as_str()), ("key_lost", "records/key_lost"));
    assert!(why[0].detail.contains("another Name"), "{why:?}");
    a.d.close();
}

/// The records of an earlier version are not read: the person hears that the
/// group is to be made anew, the log has the cause, and they can leave it.
#[test]
fn a_group_of_an_earlier_version_is_left() {
    for me in [HOST, ONE] {
        let mut group = Group::new();
        let older = [0xA5, 0, 1, 4, 1, 5, 0x19, 0xEA, 0x60, 6, 0x19, 0x13, 0x88, 7, 0x80];
        group.records[me].write(RecordName::Settings, false, &older).unwrap();
        let a = App::of(group, me, &[], None, |t| t);
        let why = a.why();
        assert_eq!((why[0].code.as_str(), why[0].value.as_str()), ("group_older", "records/older"), "{why:?}");
        assert!(a.lines.lock().unwrap().iter().any(|l| l.contains("records/older") && l.contains("version")));
        assert_eq!(a.code(send("lost")), "records/older");
        let R::GroupLeave(left) = a.call(Op::GroupLeave(api::GroupLeave::default())).unwrap() else { panic!() };
        assert!(!left.closed && !a.hello().in_group);
        a.d.close();
    }
}

#[test]
fn a_closed_engine_answers_that_it_stopped() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    a.d.close();
    assert_eq!(a.code(send("late")), "engine/closed");
    a.d.close();
}

/// A server of the group's own, and its folder. Windows runs none.
#[cfg(not(windows))]
struct Server {
    runs: Option<cbb_mailbox::server::Server>,
    _folder: Folder,
}

#[cfg(not(windows))]
const PATH: &str = "a_path_that_only_the_link_names";

#[cfg(not(windows))]
impl Server {
    fn new() -> Server {
        use cbb_mailbox::server as mailbox;
        let dir = folder();
        let server = mailbox::Server::start(mailbox::Config {
            listen: ([127, 0, 0, 1], 0).into(),
            dir: dir.to_path_buf(),
            front: mailbox::Front::Tls(cbb_mailbox::tls::Keys::Own),
            paths: Vec::from([SecretPath::read(PATH).unwrap()]),
            shares: false,
            tiers: vec![cbb_mailbox::limits::Tier::OWN],
            totals: cbb_mailbox::limits::Totals::OWN,
            times: cbb_mailbox::limits::Times::PAGE,
            debug: true,
            clock: Arc::new(cbb_mailbox::clock::System),
            log: Arc::new(|_| ()),
        });
        Server { runs: Some(server.unwrap()), _folder: dir }
    }

    fn address(&self) -> Where {
        let server = self.runs.as_ref().unwrap();
        let at = Where::typed(&format!("127.0.0.1:{}", server.port())).unwrap();
        Where { key: server.key(), path: SecretPath::read(PATH), ..at }
    }
}

#[cfg(not(windows))]
impl App {
    fn away(&self) -> api::Away {
        match self.call(Op::AwayStatus(api::AwayStatus {})) {
            Ok(R::Away(a)) => a,
            r => panic!("{r:?}"),
        }
    }

    fn at_server(&self) -> api::Endpoint {
        self.away().server.unwrap()
    }

    fn internet(&self, on: bool, consent: bool) -> Answer {
        self.call(Op::AwaySet(api::AwaySet { on, consent }))
    }

    fn server(&self, link: &str, consent: bool) -> Answer {
        self.call(Op::AwayServer(api::AwayServer { link: link.into(), consent }))
    }
}

#[cfg(not(windows))]
#[test]
fn a_device_keeps_its_mailbox_open_while_the_person_wants_it() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let mut server = Server::new();
    a.group.set_server(&server.address().link()).unwrap();
    let own = a.until("it heard of the server", |a| Some(a.at_server()).filter(|s| !s.project));
    assert_eq!((own.endpoint.as_str(), own.secret_path), (server.address().to_string().as_str(), true));
    assert!(!a.away().on && !own.connected && own.error.is_empty(), "the way is off");
    assert_eq!(a.internet(true, false).unwrap_err().code, "away/consent");
    let Ok(R::Away(on)) = a.internet(true, true) else { panic!("it is on") };
    assert!(on.on && a.status().away_on);
    let there = a.until("it is there", |a| Some(a.at_server()).filter(|s| s.connected));
    assert_eq!((there.error.as_str(), there.most_text), ("", 0));
    // A phone off the screen keeps no connection.
    a.call(Op::HostPause(api::HostPause {})).unwrap();
    assert!(a.away().on && !a.at_server().connected);
    a.call(Op::HostResume(api::HostResume {})).unwrap();
    a.until("it is there again", |a| a.at_server().connected.then_some(()));
    // The server goes: the person sees why, and the device goes to no other one.
    drop(server.runs.take());
    let gone = a.until("it is gone", |a| Some(a.at_server()).filter(|s| !s.connected && !s.error.is_empty()));
    assert!(gone.detail.starts_with("server/") && !gone.project, "{gone:?}");
    a.internet(false, false).unwrap();
    assert!(!a.away().on && a.at_server().error.is_empty());
    let said = a.lines.lock().unwrap().join("\n") + &format!("{:?}", a.events.lock().unwrap());
    assert!(!said.contains(PATH), "the path is told: {said}");
}

/// The person names a server of their own on the host, and later goes back to
/// that of the project.
#[cfg(not(windows))]
#[test]
fn the_person_names_the_server_of_the_group_on_the_host() {
    let mut a = App::hosts(&[ONE], Chip::default());
    a.meet(1);
    assert!(a.at_server().project);
    let server = Server::new();
    let link = server.address().link();
    for (wrong, code) in [
        ("https://example.org", "server_link/start"),
        ("cbb://server?path=12345678", "server_link/addr"),
        ("cbb://server?addr=a%3A1&path=1", "server_link/path"),
    ] {
        assert_eq!(a.server(wrong, true).unwrap_err().code, code);
    }
    assert_eq!(a.server(&link, false).unwrap_err().code, "away/consent");
    // Without the path of its link the server is none.
    let bare = Where { path: None, ..server.address() };
    assert_eq!(a.server(&bare.link(), true).unwrap_err().code, "server/between");
    assert!(a.at_server().project, "nothing changed");
    let Ok(R::Away(now)) = a.server(&format!(" {link}\n"), true) else { panic!("it is the server") };
    let now = now.server.unwrap();
    assert!(!now.project && now.secret_path && now.endpoint == server.address().to_string());
    a.until("the others heard of it", |a| (a.group.member(ONE).settings().server() == server.address()).then_some(()));
    let Ok(R::Away(back)) = a.server("", false) else { panic!("it is the project's") };
    assert!(back.server.unwrap().project);
    a.until("the others went back too", |a| (a.group.member(ONE).settings().changes == 2).then_some(()));

    let member = App::start(ONE, &[HOST]);
    assert_eq!(member.code(Op::AwayServer(api::AwayServer { link, consent: true })), "rights/not_root");
}
