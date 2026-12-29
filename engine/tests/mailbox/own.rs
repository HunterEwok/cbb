// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A server on this machine, and an owner who listens to it.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_core::bytes::{hex, random_bytes};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::Owner;
use cbb_core::mailbox::names::Token;
use cbb_core::mailbox::unit::UNIT;
use cbb_engine::Log;
use cbb_engine::mailbox::{Client, Keeper, News, Start};
use cbb_mailbox::limits::Times;
use cbb_mailbox::server::{Config, Front, Server};
use cbb_mailbox::settings::{self, Settings};
use cbb_mailbox::tls::Keys;
use socket2::{Domain, Socket, Type};

/// A test that waits so long has failed.
pub const LONG: Duration = Duration::from_secs(60);

/// A server and its folder.
pub struct Own {
    dir: PathBuf,
    said: Arc<Mutex<Vec<String>>>,
    times: Times,
    /// The lines of the settings file.
    settings: &'static str,
    server: Option<Server>,
    /// Holds the port of a server that is stopped: whoever still dials it hears that
    /// nobody is there, and does not come to the server of another test, which would
    /// have got the port.
    held: Option<Socket>,
    pub port: u16,
}

impl Own {
    pub fn new() -> Own {
        Own::with(Times::PAGE)
    }

    pub fn with(times: Times) -> Own {
        Own::set(times, "")
    }

    pub fn set(times: Times, settings: &'static str) -> Own {
        let dir = std::env::temp_dir().join(format!("cbb-own-{}", hex(&random_bytes::<8>())));
        let mut h = Own { dir, said: Arc::default(), times, settings, server: None, held: None, port: 0 };
        h.start();
        h
    }

    pub fn start(&mut self) {
        let said = self.said.clone();
        std::fs::create_dir_all(&self.dir).unwrap();
        let file = self.dir.join(settings::FILE);
        std::fs::write(&file, self.settings).unwrap();
        let set = Settings::read(&file, true).unwrap();
        // Linux gives the port to the server beside the socket that holds it, so it is
        // never free. The other systems do not.
        if cfg!(not(target_os = "linux")) {
            self.held = None;
        }
        let server = Server::start(Config {
            listen: ([127, 0, 0, 1], self.port).into(),
            dir: self.dir.clone(),
            front: Front::Tls(Keys::Own),
            paths: Vec::new(),
            shares: false,
            tiers: set.tiers,
            totals: set.totals,
            times: self.times,
            debug: true,
            clock: Arc::new(cbb_mailbox::clock::System),
            log: Arc::new(move |s: &str| said.lock().unwrap().push(s.into())),
        });
        let server = server.unwrap();
        self.held = None;
        self.port = server.port();
        self.server = Some(server);
    }

    pub fn stop(&mut self) {
        self.server.take();
        let held = Socket::new(Domain::IPV4, Type::STREAM, None).unwrap();
        // The connections of the server may still be at their end.
        held.set_reuse_address(true).unwrap();
        held.bind(&std::net::SocketAddr::from(([127, 0, 0, 1], self.port)).into()).unwrap();
        self.held = Some(held);
    }

    pub fn address(&self) -> Address {
        let key = self.server.as_ref().unwrap().key();
        Address { key, ..Address::typed(&format!("127.0.0.1:{}", self.port)).unwrap() }
    }

    pub fn client(&self) -> Client {
        Client::new(self.address())
    }

    /// The log once it has `line` as often as that: the server writes the
    /// line of a request after its answer.
    pub fn said(&self, line: &str, times: usize) -> String {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let said = self.said.lock().unwrap().join("\n");
            if said.matches(line).count() >= times {
                return said;
            }
            assert!(Instant::now() < end, "no {line:?} {times} times: {said}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        self.server.take();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub fn owner(n: u8) -> Owner {
    Owner::new(Token::new([n; 32]))
}

/// So many units with bytes in them.
pub fn units(n: u64) -> Vec<u8> {
    (0..n as usize * UNIT).map(|i| (i.wrapping_mul(7) >> 3) as u8).collect()
}

/// One unit that begins with these bytes.
pub fn unit(b: &[u8]) -> Vec<u8> {
    let mut u = b.to_vec();
    u.resize(UNIT, 0);
    u
}

pub struct Ears {
    pub keeper: Keeper,
    pub client: Client,
    pub news: Receiver<News>,
    pub said: Receiver<String>,
}

impl Ears {
    pub fn new(to: Address, me: &Owner) -> Ears {
        Ears::on(Client::new(to), me)
    }

    /// One whose connection others use too.
    pub fn on(client: Client, me: &Owner) -> Ears {
        let ((tell, news), (say, said)) = (channel(), channel());
        let log: Log = Arc::new(move |s: &str| drop(say.send(s.to_string())));
        let start =
            Start { client: client.clone(), owner: me.clone(), hear: Box::new(move |n| drop(tell.send(n))), log };
        Ears { keeper: Keeper::start(start).unwrap(), client, news, said }
    }

    pub fn next(&self) -> News {
        self.news.recv_timeout(LONG).unwrap()
    }

    /// Waits until units arrive, and returns why they did not before.
    #[track_caller]
    pub fn here(&self) -> Vec<Failure> {
        let mut gone = Vec::new();
        loop {
            match self.next() {
                News::Here => return gone,
                News::Gone(f) => gone.push(f),
                News::Open(_) => {}
                n => panic!("{n:?} before the connection"),
            }
        }
    }
}

/// What lies in a mailbox, the oldest first, as a new connection gets it.
#[track_caller]
pub fn lies(own: &Own, me: &Owner) -> Vec<(u64, Vec<u8>)> {
    let ears = Ears::new(own.address(), me);
    ears.here();
    let mut all = Vec::new();
    loop {
        match ears.next() {
            News::Unit(Some(n), b) => all.push((n, b)),
            News::All => return all,
            n => panic!("{n:?} among what lay there"),
        }
    }
}
