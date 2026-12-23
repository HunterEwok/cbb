// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine on the bus, as an app sees it: one device of the test group
//! (testdata/bus) runs under the engine, behind the dispatcher and the keeper
//! of the app's state; the test drives the others. A test waits for what it
//! expects, never for a fixed time.

#[path = "../../core/tests/group/mod.rs"]
#[allow(dead_code, reason = "the tests of bus/ use the rest of it")]
mod group;

use std::path::{Path as File, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_api::v1::{self as api, engine_hello_result::Role, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::clip::Times;
use cbb_core::bus::member::About;
use cbb_core::bus::memory::Room;
use cbb_core::bus::transport::{Address, Path, SendError, To, Transport};
use cbb_engine::cpb::content::Shelf;
use cbb_engine::cpb::{Cpb, Door, Place, Setup, Start};
use cbb_engine::state::{Stateful, Timing};
use cbb_engine::{API, Answer, Dispatcher, error};
use group::{Group, HOST, ONE, TWO};

/// How long a test waits for what it expects at most.
const PATIENCE: Duration = Duration::from_secs(60);

/// The program around the engine: it keeps the arrangement, and answers one
/// operation of its own.
#[derive(Clone, Default)]
struct Around(Arc<Mutex<Option<Vec<u8>>>>);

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

    fn arrangement(&self) -> Option<Vec<u8>> {
        self.0.lock().unwrap().clone()
    }

    fn keep_arrangement(&self, bytes: &[u8]) -> Result<(), api::Error> {
        *self.0.lock().unwrap() = Some(bytes.to_vec());
        Ok(())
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
    group: Group,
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
            mac: None,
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
        let mut group = Group::new();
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
        };
        App { _content: Some(content), ..App::open(group, me, Some(Ok(start))) }
    }

    fn open(group: Group, me: usize, start: Option<Result<Start, api::Error>>) -> App {
        let events = Arc::new(Mutex::new(Vec::<E>::new()));
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let around = Around::default();
        let s = setup(&events, &lines);
        let (sink, log) = (s.events.clone(), s.log.clone());
        let engine = Cpb::open(s, Box::new(around.clone()), start);
        let timing = Timing { offline: Duration::ZERO, merge: Duration::from_millis(5), ..Timing::default() };
        let engine = Arc::new(Stateful::new(Arc::new(engine), sink, timing));
        App {
            d: Arc::new(Dispatcher::new(engine, api::ErrorMode::Debug, log)),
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
            let now = self.group.now;
            for (m, events) in self.group.members.iter_mut().zip(&mut self.group.events) {
                if let Some(m) = m {
                    m.drive(now).unwrap();
                    events.extend(std::iter::from_fn(|| m.event()));
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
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

/// The copy of another device that the app got last.
fn arrived(a: &mut App) -> Option<api::Copy> {
    let events = a.events.lock().unwrap();
    events.iter().rev().find_map(|e| if let E::ClipArrived(c) = e { Some(c.clone()) } else { None })
}

fn send(text: &str) -> Op {
    Op::ClipSend(api::ClipSend { text: text.into(), secret: false })
}

fn open(kind: api::process_open::Kind) -> Op {
    Op::ProcessOpen(api::ProcessOpen { kind: Some(kind) })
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
        assert!(s.role == role && s.bug && s.why.is_empty(), "{s:?}");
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
            assert_eq!((d.version.as_str(), d.form.as_str()), ("0.7.0", "laptop"));
            assert_eq!((d.os.as_str(), d.os_version.as_str()), ("linux", "Debian 13"));
            assert_eq!(d.mac, "02:00:00:00:0a:ff");
            assert_eq!(d.kind, api::DeviceKind::Computer as i32);
            assert_eq!(d.actions.is_empty(), me != HOST, "only the host changes the group");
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

    // The clipboard still holds the phone's own text, which went already:
    // only the group's copy comes in, and once taken it does not go back.
    let b = a.button(press("from the app"));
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
    let id = a.group.secret_copy(TWO, "from the laptop");
    let came = a.until("the secret arrives as an event", |a| {
        a.events.lock().unwrap().iter().find_map(|e| if let E::ClipArrived(c) = e { Some(c.clone()) } else { None })
    });
    assert_eq!(came.id, id.0);
    assert_eq!((came.text.as_str(), came.kind(), came.unread), ("from the laptop", api::CopyKind::Secret, false));
    assert_eq!(came.ttl_ms, 60_000);
}

/// The source of a secret is gone when the phone comes: the others say that
/// there is one and give it not, and it never goes into the clipboard.
#[test]
fn a_secret_that_does_not_come_is_shown_as_hidden() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.group.path(ONE, false);
    a.group.secret_copy(TWO, "not for the phone");
    a.until("the host has it", |a| (a.group.shown(HOST).as_deref() == Some("not for the phone")).then_some(()));
    a.group.path(TWO, false);
    a.group.now += 10_000;
    a.group.path(ONE, true);
    let current = |a: &App| {
        let Ok(R::ClipCurrent(now)) = a.call(Op::ClipCurrent(api::ClipCurrent {})) else { panic!("no copy") };
        now.copy
    };
    let known = a.until("the phone knows of it", |a| current(a));
    assert_eq!((known.text.as_str(), known.kind(), known.unread), ("", api::CopyKind::SecretHidden, true));
    assert_eq!(known.ttl_ms, 50_000, "what is left of its minute");
    let b = a.button(press("on the phone"));
    assert!(b.sends && b.copy.is_none(), "{b:?}");
}

fn part(kind: &str, path: &str, data: &[u8]) -> api::MediaPart {
    api::MediaPart { r#type: kind.into(), path: path.into(), data: data.to_vec(), ..Default::default() }
}

fn send_media(text: &str, parts: Vec<api::MediaPart>) -> Op {
    Op::ClipSendMedia(api::ClipSendMedia { text: text.into(), parts })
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

/// Images and files that came from another device: the app gets the list,
/// and the bytes when it asks for them.
#[test]
fn images_and_files_of_another_device_come_when_the_app_asks() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let at = folder();
    let shelf = Shelf::new(at.to_path_buf());
    a.group.member(TWO).gives(Box::new(shelf.clone()));
    let png = picture((5 << 20) + 1234);
    let mut copied = shelf.outgoing(u64::MAX).unwrap();
    copied.part("image/png", "").unwrap();
    png.chunks(100_000).for_each(|c| copied.write(c).unwrap());
    let now = a.group.now;
    let list = shelf.put(copied).unwrap();
    a.group.member(TWO).media(now, String::from("a cat").into(), list).unwrap();
    let copy = a.until("the picture", arrived);
    assert_eq!((copy.kind(), copy.text.as_str(), copy.unread), (api::CopyKind::Media, "a cat", false));
    assert_eq!(
        (copy.media.len(), copy.media[0].size, copy.media[0].r#type.as_str()),
        (1, png.len() as u64, "image/png")
    );
    let key = format!("\0image:{}", cbb_core::bytes::hex(&cbb_core::bytes::sha256(&png)));
    let s = a.button(press("on the phone"));
    assert!(s.sends && s.copy.is_some_and(|c| c.id == copy.id));
    assert_eq!(a.button(press(&key)), Default::default(), "the clipboard has it");

    let out = folder();
    let e = a.call(fetch(&copy, &out.join("small"), 1 << 20)).unwrap_err();
    assert_eq!((e.code.as_str(), e.kind()), ("clip/too_large", api::error::Kind::Refused));
    assert!(e.details.contains("5244114"), "{e:?}");
    let parts = saved(a.wait(fetch(&copy, &out.join("a/b"), 0)));
    assert!(std::fs::read(&parts[0].1).unwrap() == png);
    // It is here now, so nobody is needed.
    a.group.members[TWO] = None;
    let again = saved(a.call(fetch(&copy, &out.join("again"), 0)));
    assert!(std::fs::read(&again[0].1).unwrap() == png);
    let e = a.call(fetch(&copy, &out.join("again"), 0)).unwrap_err();
    assert_eq!(e.code, "clip/files", "the folder is not new: {e:?}");
    a.call(Op::ClipTook(api::ClipTook { copy: copy.id.clone() })).unwrap();

    // A text has none, and a copy that is over is not to be had.
    a.group.copy(HOST, "a text");
    a.until("the text", |a| arrived(a).filter(|c| c.text == "a text"));
    assert!(!a.button(press(&key)).sends, "the phone took it");
    let Ok(R::ClipCurrent(now)) = a.call(Op::ClipCurrent(api::ClipCurrent {})) else { panic!("no copy") };
    assert_eq!(a.code(fetch(&now.copy.unwrap(), &out.join("none"), 0)), "clip/no_media");
    assert_eq!(a.code(fetch(&copy, &out.join("over"), 0)), "clip/gone");
}

#[test]
fn files_of_this_device_go_to_the_others() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let at = folder();
    let long = picture(300_000);
    std::fs::write(at.join("photo"), &long).unwrap();
    let file = api::MediaPart { file: at.join("photo").display().to_string(), ..part("", "Trip/Ba\u{308}r?.jpg", b"") };
    let dir = api::MediaPart { dir: true, ..part("", "Trip", b"") };
    let sent = a.call(send_media("", vec![dir, file, part("", "empty.txt", b""), part("", "same.jpg", &long)]));
    let Ok(R::ClipSendMedia(sent)) = sent else { panic!("{sent:?}") };
    let copy = sent.copy.unwrap();
    let names: Vec<_> = copy.media.iter().map(|p| (p.path.as_str(), p.dir, p.size)).collect();
    let size = long.len() as u64;
    let want =
        [("Trip", true, 0), ("Trip/B\u{e4}r_.jpg", false, size), ("empty.txt", false, 0), ("same.jpg", false, size)];
    assert_eq!((copy.kind(), names), (api::CopyKind::Files, want.to_vec()));
    a.until("it reaches the host", |a| a.group.member(HOST).current()?.media.clone());

    // Another device asks for it.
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
    let got = Got::default();
    let (now, source) = (a.group.now, a.group.ids[ONE]);
    let item = cbb_core::bus::content::Item { sha256: cbb_core::bytes::sha256(&long), size };
    a.group.member(HOST).fetch(now, source, vec![item], Box::new(got.clone()));
    a.until("the host has the photo", |_| got.0.lock().unwrap().1.then_some(()));
    assert!(got.0.lock().unwrap().0 == long);

    // The phone's own copy is here already, and saved under its names.
    let parts = saved(a.call(fetch(&copy, &at.join("saved"), 0)));
    assert_eq!(parts.len(), 4);
    assert!(std::fs::read(&parts[1].1).unwrap() == long && std::fs::read(&parts[2].1).unwrap().is_empty());
    let b = a.button(press("on the phone"));
    assert!(b.sends && b.copy.is_some_and(|c| c.id == copy.id), "files are for saving, whatever the clipboard has");
    // What it sent from its clipboard stays its own after files.
    a.call(Op::ClipTook(api::ClipTook { copy: copy.id })).unwrap();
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
    assert_eq!(a.code(send_media(&"x".repeat(300_000), vec![part("image/png", "", b"x")])), "clip/too_long");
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
    let change = |id: &[u8]| {
        let name = api::DevicesDisplayName { device: id.to_vec(), name: "New".into() };
        vec![
            Op::DevicesDisplayName(name),
            Op::MembersRemove(api::MembersRemove { device: id.to_vec() }),
            open(K::AddDevice(p::AddDevice::default())),
            open(K::Invite(p::Invite::default())),
            open(K::AdmitRequest(p::AdmitRequest::default())),
        ]
    };
    let unwritten =
        || vec![Op::CommandSend(api::CommandSend::default()), Op::AwaySet(api::AwaySet { on: true, consent: true })];
    let host_only = [Op::GroupLifetimes(api::GroupLifetimes::default()), Op::AdminsMake(api::AdminsMake::default())];
    let mut host = App::start(HOST, &[ONE]);
    host.meet(1);
    let mut member = App::start(ONE, &[HOST]);
    member.meet(1);
    let before = (host.snapshot(), host.devices().len());
    for op in change(&host.id(ONE)) {
        let e = host.call(op.clone()).unwrap_err();
        assert_eq!((e.code.as_str(), e.message.as_str()), ("bus/not_built", "CBB cannot do this yet."), "{op:?}");
        assert!(e.details.contains("the bus has no cpb_"), "{e:?}");
        assert_eq!(member.code(op), "rights/not_root");
    }
    assert_eq!(host.code(Op::GroupLeave(api::GroupLeave::default())), "bus/not_built", "the host closes the group");
    for a in [&host, &member] {
        for op in unwritten() {
            let e = a.call(op.clone()).unwrap_err();
            assert_eq!((e.code.as_str(), e.kind), ("engine/not_written", api::error::Kind::Refused as i32), "{op:?}");
            assert!(e.details.len() > "not written on the bus yet: ".len());
        }
        assert_eq!(a.code(open(K::CreateGroup(p::CreateGroup::default()))), "group/already");
        assert_eq!(a.code(open(K::Join(p::Join::default()))), "group/already");
        assert_eq!(a.code(open(K::ChangeRoot(p::ChangeRoot {}))), "bus/not_built");
        assert_eq!(a.code(Op::ProcessOpen(api::ProcessOpen { kind: None })), "api/args");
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
    for op in host_only {
        assert_eq!(host.code(op.clone()), "engine/not_written");
        assert_eq!(member.code(op), "rights/not_root");
    }
    assert_eq!(member.code(Op::GroupLeave(api::GroupLeave::default())), "engine/not_written");
    assert_eq!((host.snapshot(), host.devices().len()), before, "nothing changed");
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
    for kind in [
        K::CreateGroup(p::CreateGroup { name: "This phone".into() }),
        K::Join(p::Join::default()),
        K::ChangeRoot(p::ChangeRoot {}),
    ] {
        assert_eq!(a.code(open(kind)), "bus/not_built");
    }
    let invite = api::ProcessReadInvite { invite: "cbb".into() };
    assert_eq!(a.code(Op::ProcessReadInvite(invite)), "bus/not_built");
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
    assert_eq!(why[0].code, "broken");
    assert!(why[0].detail.contains("records/damaged") && why[0].detail.contains("2-0.record"), "{why:?}");
    assert!(a.lines.lock().unwrap().iter().any(|l| l.contains("2-0.record is missing")), "it is in the log");
    // What is about no group works.
    assert!(a.call(Op::EngineBug(api::EngineBug {})).is_ok());
    a.d.close();
}

#[test]
fn a_closed_engine_answers_that_it_stopped() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    a.d.close();
    assert_eq!(a.code(send("late")), "engine/closed");
    a.d.close();
}
