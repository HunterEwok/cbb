// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device for the service's tests: an engine of its own beside the
//! service, which shows its code over a real connection on this computer.

use cbb_core::bus::member::About;
use cbb_engine::cpb::disk::{Disk, KeyStore, Over};
use cbb_engine::cpb::lan::{Home as Local, Lan};
use cbb_engine::cpb::{Cpb, Home, Place, Setup, Start};
use cbb_engine::{Answer, Engine as _, error};

use cbb_api::v1::{self as api, process_open, process_state::State, request::Op, response::Result as R};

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

    fn start(&self, disk: Disk) -> Result<Start, api::Error> {
        let since = Instant::now();
        let clock = Arc::new(move || since.elapsed().as_millis() as u64 + 1);
        Start::of(disk, Box::new(Local { cgnat: false }), clock, Arc::new(|_: &str| {}))
    }

    fn reached(&self, lan: &Lan) -> Vec<std::net::SocketAddr> {
        vec![(std::net::Ipv4Addr::LOCALHOST, lan.listen(0).unwrap()).into()]
    }
}

impl Newcomer {
    /// A device called `name` that waits to be let into a group.
    pub fn new(name: &str) -> Newcomer {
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
        let code = Some(process_open::join::Code::OwnCode(process_open::join::OwnCode::default()));
        let kind = Some(process_open::Kind::Join(process_open::Join { code, ..Default::default() }));
        let opened = engine.call(Op::ProcessOpen(api::ProcessOpen { kind, ..Default::default() }));
        let Ok(R::ProcessOpen(p)) = opened else { panic!("{opened:?}") };
        let Some(State::ShowCode(code)) = p.state.unwrap().state else { panic!("it shows no code") };
        Newcomer { engine, process: p.process, line: code.qr, dir }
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
