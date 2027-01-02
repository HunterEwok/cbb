// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The other side of a joining for the service's tests, over a real connection on
//! this computer: an engine of its own beside the service, as a new device that
//! shows its code, or as the main device that the service's computer joins.

use cbb_core::bus::member::About;
use cbb_engine::cpb::disk::{Disk, KeyStore, Over, Vault};
use cbb_engine::cpb::lan::{Home as Local, Lan};
use cbb_engine::cpb::{Cpb, Home, Place, Setup, Start};
use cbb_engine::{Answer, Engine as _, error};

use cbb_api::v1::{
    self as api, process_answer, process_open, process_state::State, request::Op, response::Result as R,
};

use super::*;

pub(super) struct Newcomer {
    engine: Cpb,
    process: String,
    /// The line of its QR code.
    pub line: String,
    dir: PathBuf,
}

struct Around(PathBuf);

impl Place for Around {
    fn call(&self, _: Op, _: &dyn Fn() -> Vec<String>) -> Answer {
        Err(error::unavailable("the place"))
    }

    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    fn bug_waits(&self) -> bool {
        false
    }

    fn arrangement(&self) -> Option<Vec<u8>> {
        None
    }

    fn keep_arrangement(&self, _: &[u8]) -> Result<(), api::Error> {
        Ok(())
    }

    fn forget_group(&self, over: Option<Over>) -> Result<(), api::Error> {
        Disk::erase(&self.0, over)
    }

    fn over(&self) -> Option<Over> {
        Disk::over(&self.0)
    }

    fn home(&self) -> Result<Home, api::Error> {
        Ok(Home { dir: self.0.clone(), vault: Box::new(KeyStore::new(&[], true)?) })
    }

    fn owner(&self) -> Result<Box<dyn Vault>, api::Error> {
        Ok(Box::new(KeyStore::new(&[], true)?))
    }

    fn start(&self, disk: Disk) -> Result<Start, api::Error> {
        let since = Instant::now();
        let clock = Arc::new(move || since.elapsed().as_millis() as u64 + 1);
        Start::of(disk, Box::new(Local { cgnat: false }), clock, Arc::new(|_: &str| {}))
    }

    fn reached(&self, lan: &Lan) -> Vec<std::net::SocketAddr> {
        vec![(std::net::Ipv4Addr::LOCALHOST, lan.listen(0).unwrap()).into()]
    }
}

/// An engine in a folder of its own.
fn device(name: &str) -> (Cpb, PathBuf) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("cbb-newcomer-{n}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let setup = Setup {
        place: "inapp",
        name: name.into(),
        about: About { version: "0.7.0".into(), os: "android".into(), form: "phone".into(), ..Default::default() },
        events: Arc::new(|_| {}),
        log: Arc::new(|_: &str| {}),
    };
    let engine = Cpb::open(setup, Box::new(Around(dir.clone())), None);
    (engine, dir)
}

/// Begins a process.
fn opens(engine: &Cpb, kind: process_open::Kind) -> (String, State) {
    let opened = engine.call(Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), ..Default::default() }));
    let Ok(R::ProcessOpen(p)) = opened else { panic!("{opened:?}") };
    (p.process, p.state.unwrap().state.unwrap())
}

impl Newcomer {
    /// A device called `name` that waits to be let into a group.
    pub fn new(name: &str) -> Newcomer {
        let (engine, dir) = device(name);
        let code = Some(process_open::join::Code::OwnCode(process_open::join::OwnCode::default()));
        let join = process_open::Join { code, ..Default::default() };
        let (process, state) = opens(&engine, process_open::Kind::Join(join));
        let State::ShowCode(code) = state else { panic!("it shows no code") };
        Newcomer { engine, process, line: code.qr, dir }
    }

    /// How its joining stands.
    pub fn stands(&self) -> State {
        let next = api::ProcessNext { process: self.process.clone(), ..Default::default() };
        let Ok(R::ProcessState(s)) = self.engine.call(Op::ProcessNext(next)) else { panic!("its process is gone") };
        s.state.unwrap()
    }

    /// What the main device opens to look for it.
    pub fn is_added(&self) -> process_open::Kind {
        process_open::Kind::AddDevice(process_open::AddDevice { joiner: self.line.clone(), ..Default::default() })
    }
}

impl Drop for Newcomer {
    fn drop(&mut self) {
        self.engine.close();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The main device of a group of its own, which shows its code.
pub(super) struct Main {
    engine: Cpb,
    process: String,
    pub line: String,
    dir: PathBuf,
}

impl Main {
    pub fn new(name: &str) -> Main {
        let (engine, dir) = device(name);
        let made = process_open::CreateGroup { keys_in_file: true, ..Default::default() };
        let (process, _) = opens(&engine, process_open::Kind::CreateGroup(made));
        answers(&engine, &process, 1, process_answer::Answer::Saved(true));
        engine.call(Op::ProcessClose(api::ProcessClose { process })).unwrap();
        let (process, state) = opens(&engine, process_open::Kind::AddDevice(Default::default()));
        let State::ShowCode(code) = state else { panic!("it shows no code") };
        Main { engine, process, line: code.qr, dir }
    }

    /// The person lets the device in, or not, once the main device asks.
    pub fn says(&self, yes: bool) {
        let mut version = 0;
        loop {
            let next = api::ProcessNext { process: self.process.clone(), version, timeout_ms: 1000 };
            let Ok(R::ProcessState(s)) = self.engine.call(Op::ProcessNext(next)) else { panic!("its process is gone") };
            version = s.version;
            match s.state.unwrap() {
                State::Confirm(_) => break,
                State::Closed(c) => panic!("{c:?}"),
                _ => {}
            }
        }
        answers(&self.engine, &self.process, version, process_answer::Answer::Confirm(yes));
    }
}

fn answers(engine: &Cpb, process: &str, version: u64, answer: process_answer::Answer) {
    let answer = api::ProcessAnswer { process: process.into(), version, answer: Some(answer) };
    engine.call(Op::ProcessAnswer(answer)).unwrap();
}

impl Drop for Main {
    fn drop(&mut self) {
        self.engine.close();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
