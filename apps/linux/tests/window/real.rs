// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app on the real service, as on a computer where it is installed: the
//! window makes a group, adds a second computer and sends it a file. A third
//! one has the engine inside the app.
//! `CBB_BIN` names the `cbb` to run, or else it is the one that `cargo build`
//! left at the top of the repository.

use std::cell::RefCell;
use std::fs;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use cbb_desk::Later;
use cbb_desk::api::{
    ClipCurrent, ClipFiles, ClipSend, EngineConfig, EngineHello, ProcessNext, ProcessOpen, ProcessState, Request,
    process_open, process_state::State as Step, request::Op, response::Result as R,
};
use cbb_desk::engine::service::ServiceEngine;
use cbb_desk::engine::{Engine, Failure};
use cbb_desk::model::devices::Reads;
use cbb_desktop::inside;
use cbb_desktop::inside::alone::{Alone, Around, Item};
use cbb_desktop::inside::core::Core;
use cbb_screens::{Screens, names};
use gtk::glib;
use names::{ad, cr};

use super::fakes::Folder;
use super::shown::Shown;

/// A `cbb service` of the tests' own, in a folder of its own: in no group, and with no search of the network.
struct Service {
    process: Child,
    folder: Folder,
}

impl Service {
    async fn start(name: &str) -> Service {
        static PORT: AtomicU32 = AtomicU32::new(0);
        let port = 20_000 + std::process::id() % 20_000 + PORT.fetch_add(1, Ordering::Relaxed);
        let folder = Folder::new();
        let cbb = std::env::var_os("CBB_BIN").map_or_else(
            || PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/debug/cbb")),
            PathBuf::from,
        );
        let said = fs::File::create(folder.join("said")).expect("the log of the service");
        let process = Command::new(&cbb)
            .arg("-state")
            .arg(folder.join("s"))
            .arg("-socket")
            .arg(folder.join("r/control.sock"))
            .args(["service", "-name", name, "-no-mdns", "-port", &port.to_string()])
            .envs([("CBB_LANG", "en"), ("CBB_HELPER", ""), ("CBB_DEBUG", "1")])
            .stdin(Stdio::null())
            .stdout(said.try_clone().expect("the log of the service"))
            .stderr(said)
            .spawn()
            .unwrap_or_else(|e| panic!("{}: {e}. Build it with cargo build -p cbb-member", cbb.display()));
        let mut service = Service { process, folder };
        let end = Instant::now() + Duration::from_secs(30);
        while UnixStream::connect(service.admin()).is_err() {
            let over = service.process.try_wait().expect("the service");
            assert!(over.is_none() && Instant::now() < end, "{name} did not start: {over:?}\n{}", service.said());
            glib::timeout_future(Duration::from_millis(20)).await;
        }
        service
    }

    /// What any user of the computer may reach.
    fn control(&self) -> PathBuf {
        self.folder.join("r/control.sock")
    }

    /// The service's own user alone: nothing is confirmed there.
    fn admin(&self) -> PathBuf {
        self.folder.join("r/admin.sock")
    }

    fn said(&self) -> String {
        let said = fs::read_to_string(self.folder.join("said")).unwrap_or_default();
        let lines: Vec<&str> = said.lines().collect();
        lines[lines.len().saturating_sub(25)..].join("\n")
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("The service:\n{}", self.said());
        }
        _ = self.process.kill();
        _ = self.process.wait();
    }
}

async fn ask(engine: &dyn Engine, op: Op) -> Result<R, Failure> {
    engine.call(Request { op: Some(op), ..Request::default() }).await.map(|r| r.result.expect("an answer"))
}

/// The other computer, which joins by the code that it shows.
struct Joining<'a> {
    engine: &'a dyn Engine,
    process: String,
    state: ProcessState,
}

impl Joining<'_> {
    async fn open(engine: &dyn Engine) -> Joining<'_> {
        let join = process_open::Join {
            code: Some(process_open::join::Code::OwnCode(Default::default())),
            ..Default::default()
        };
        let open = ProcessOpen { kind: Some(process_open::Kind::Join(join)), ..ProcessOpen::default() };
        let Ok(R::ProcessOpen(opened)) = ask(engine, Op::ProcessOpen(open)).await else { panic!("it does not join") };
        Joining { engine, process: opened.process, state: opened.state.unwrap_or_default() }
    }

    async fn until(&mut self, so: impl Fn(&Step) -> bool) {
        let end = Instant::now() + Duration::from_secs(30);
        while !self.state.state.as_ref().is_some_and(&so) {
            let fails = matches!(self.state.state, Some(Step::Failed(_)));
            assert!(!fails && Instant::now() < end, "the joining stood at {:?}", self.state);
            let next = ProcessNext { process: self.process.clone(), version: self.state.version, timeout_ms: 1000 };
            match ask(self.engine, Op::ProcessNext(next)).await {
                Ok(R::ProcessState(state)) => self.state = state,
                other => panic!("{other:?}"),
            }
        }
    }
}

/// The window makes a group on a service.
async fn group(desk: &Service) -> Shown {
    let app = Shown::new(Rc::new(ServiceEngine::new(desk.admin())), Box::new(Screens::default()), "en");
    app.app.start();
    app.until(|| app.app.state().is_some(), "the state").await;
    assert!(!app.app.in_group());

    app.go("start.create").await;
    let asks = || app.has("CR.key") || app.has(cr::KEYS_IN_FILE);
    app.until(asks, "the key, or the question of a computer without hardware for keys").await;
    if app.has(cr::KEYS_IN_FILE) {
        app.go(cr::KEYS_IN_FILE).await;
    }
    app.comes("CR.key").await;
    assert!(app.has("CR.qr"), "the key has no QR code: the service gives its text alone");
    app.go("CR.skip").await;
    app.yes("question.no").await;
    app.go("CR.done").await;
    app.yes("kept").await;
    app.says("The group is made").await;
    app.until(|| app.app.is_root(), "the main device").await;
    app
}

/// The window adds another computer by the code that it shows, as the camera or a link gives it.
async fn add(app: &Shown, other: &dyn Engine) {
    app.go("add").await;
    app.comes("AD.qr").await;
    let mut joins = Joining::open(other).await;
    joins.until(|step| matches!(step, Step::ShowCode(c) if !c.qr.is_empty())).await;
    let Some(Step::ShowCode(code)) = joins.state.state.clone() else { unreachable!() };
    app.app.open_link(&code.qr);
    app.go(ad::ADD).await;
    joins.until(|step| matches!(step, Step::Done(_))).await;
    app.says("Laptop joined the group.").await;
    let online = || app.app.devices().iter().any(|d| d.shown() == "Laptop" && d.online);
    app.until(online, "Laptop online").await;
}

#[gtk::test]
async fn the_window_on_the_real_service() {
    let desk = Service::start("Desk").await;
    let laptop = Service::start("Laptop").await;
    let other = ServiceEngine::new(laptop.admin());
    let app = group(&desk).await;
    add(&app, &other).await;

    send_a_file(&app).await;
    the_file_came(&app, &other).await;
}

/// The window sends a file to the laptop.
async fn send_a_file(app: &Shown) {
    let file = app.system.folder.join("report.txt");
    fs::write(&file, "what the report says").expect("the file");
    let to = app.app.devices().iter().find(|d| d.shown() == "Laptop").expect("Laptop").id_hex();
    app.app.send(vec![file], to).await;
    assert_eq!(app.app.message(), None);
}

/// The file waits in the service of the laptop.
async fn the_file_came(app: &Shown, laptop: &dyn Engine) {
    let end = Instant::now() + Duration::from_secs(30);
    let came = loop {
        let Ok(R::ClipFiles(came)) = ask(laptop, Op::ClipFiles(ClipFiles::default())).await else { panic!("no files") };
        if !came.files.is_empty() {
            break came;
        }
        assert!(Instant::now() < end, "the file did not come: {}", app.text());
        glib::timeout_future(Duration::from_millis(50)).await;
    };
    assert_eq!(came.files[0].parts[0].path, "report.txt");
}

/// A computer whose clipboard is the test's.
#[derive(Default)]
struct Laptop {
    holds: RefCell<Option<Item>>,
    wrote: RefCell<Vec<Item>>,
}

impl Around for Laptop {
    fn read(&self) -> Later<Option<Item>> {
        Box::pin(std::future::ready(self.holds.borrow().clone()))
    }

    fn write(&self, item: Item) {
        self.wrote.borrow_mut().push(item);
    }

    fn clear_if_unchanged(&self) {}

    fn has_camera(&self) -> bool {
        false
    }

    fn new_folder(&self) -> std::io::Result<PathBuf> {
        Err(std::io::ErrorKind::Unsupported.into())
    }

    fn model(&self) -> String {
        String::new()
    }

    fn version(&self) -> String {
        "dev".into()
    }

    fn post(&self, url: String, _: Vec<u8>) -> Later<Result<Vec<u8>, String>> {
        Box::pin(std::future::ready(Err(format!("nothing goes to {url}"))))
    }
}

/// A computer with the engine inside the app, as in a sandbox, joins the
/// group, saves a file that comes to it and shares its clipboard.
#[gtk::test]
async fn an_app_with_the_engine_in_it_joins_the_group() {
    let desk = Service::start("Desk").await;
    let app = group(&desk).await;
    let folder = Folder::new();
    let config = EngineConfig {
        name: "Laptop".into(),
        folder_key: vec![7; 32],
        ..inside::config(&folder, &app.settings, &app.app.log)
    };
    let core = Core::new(Box::new(move || config.clone()), Box::new(|line| eprintln!("the engine: {line}")));
    let around = Rc::new(Laptop::default());
    let laptop = Alone::new(Rc::new(core), around.clone(), app.app.log.clone());
    let sandboxed = Shown::new(Rc::new(laptop.clone()), Box::new(Screens::default()), "en");
    sandboxed.app.start();
    add(&app, &laptop).await;
    send_a_file(&app).await;
    sandboxed.says("Files from Desk").await;
    let saved = sandboxed.system.folder.join("downloads/report.txt");
    assert_eq!(fs::read_to_string(saved).expect("the file"), "what the report says");

    let desk = ServiceEngine::new(desk.admin());
    ask(&desk, Op::ClipSend(ClipSend { text: "from the desk".into(), ..ClipSend::default() })).await.expect("it goes");
    app.until(|| around.wrote.borrow().iter().any(|i| i.text == "from the desk"), "the copy on the laptop").await;
    around.holds.replace(Some(Item { text: "from the laptop".into(), ..Item::default() }));
    laptop.copied();
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        let Ok(R::ClipCurrent(latest)) = ask(&desk, Op::ClipCurrent(ClipCurrent::default())).await else {
            panic!("no copy")
        };
        if latest.copy.is_some_and(|c| c.text == "from the laptop") {
            break;
        }
        assert!(Instant::now() < end, "the copy did not come to the desk");
        glib::timeout_future(Duration::from_millis(50)).await;
    }
}

/// What only a person may do is asked on the socket that any user reaches.
#[gtk::test]
async fn on_the_control_socket_the_system_asks_the_person() {
    let desk = Service::start("Desk").await;
    let engine = ServiceEngine::new(desk.control());
    let in_group = async || match ask(&engine, Op::EngineHello(EngineHello::default())).await {
        Ok(R::EngineHello(hello)) => hello.in_group,
        other => panic!("{other:?}"),
    };
    assert!(!in_group().await);
    let open =
        ProcessOpen { kind: Some(process_open::Kind::CreateGroup(Default::default())), ..ProcessOpen::default() };
    let made = ask(&engine, Op::ProcessOpen(open)).await;
    // A computer of the tests has nobody to ask, or nothing to ask with.
    let refused = match &made {
        Err(Failure::Engine(e)) => matches!(e.code.as_str(), "host/authorize" | "owner/declined"),
        Err(Failure::Cancelled) => true,
        _ => false,
    };
    assert!(refused, "{made:?}");
    assert!(!in_group().await);
}
