// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server beside a hub's service, and the program cbb-mailbox.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

use super::*;
use crate::beside::{How, run};
use crate::frames;
use crate::settings::FILE;
use cbb_core::cbor::Encoder;

/// The service's side of the two pipes.
struct Service {
    to: Option<std::io::PipeWriter>,
    from: std::io::PipeReader,
    status: Receiver<i32>,
    said: Arc<Mutex<Vec<String>>>,
}

fn beside(state_every: Duration, folder: Option<PathBuf>) -> Service {
    let (input, to) = std::io::pipe().unwrap();
    let (from, output) = std::io::pipe().unwrap();
    let w = World::hub();
    let (clock, log) = (w.clock.clone(), w.log());
    let how = How { times: Some(w.times), state_every, debug: true, clock, log, folder, confine: false };
    let (tx, status) = channel();
    std::thread::spawn(move || tx.send(run(input, output, how)));
    Service { to: Some(to), from, status, said: w.said.clone() }
}

fn start(e: &mut Encoder, f: &Folder) {
    e.uint(1).text("127.0.0.1:0").uint(2).text(&f.0.display().to_string());
    e.uint(4).bytes(&sha256(&ENTRY));
}

impl Service {
    fn say(&mut self, b: &[u8]) {
        self.to.as_mut().unwrap().write_all(b).unwrap();
    }

    fn hear(&mut self) -> Vec<u8> {
        frames::read(&mut self.from, 1 << 20).unwrap().expect("a frame")
    }

    fn started(f: &Folder, state_every: Duration) -> (Service, u16, [u8; 32]) {
        let mut s = beside(state_every, None);
        s.say(&frames::of(1, 3, |e| {
            start(e, f);
            e
        }));
        let ready = s.hear();
        let v = decode(&ready).unwrap();
        assert_eq!(v.get(0).unwrap().as_uint(), Some(3));
        let port = v.get(1).unwrap().as_uint().unwrap() as u16;
        let key = v.get(2).unwrap().as_bytes().unwrap().try_into().unwrap();
        (s, port, key)
    }
}

/// A client that knows only what the service knows.
fn client(port: u16, key: [u8; 32]) -> Client {
    let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut c = Client { tcp, tls: Some(session(b"http/1.1")), buf: Vec::new(), source: None, word: None };
    assert!(c.shake());
    let t = c.tls.as_ref().unwrap();
    assert_eq!(Cert::parse(&t.peer_certificates().unwrap()[0]).unwrap().key_hash(), key);
    c
}

/// All six frames, and the end of the input as the end of the server.
#[test]
fn a_service_runs_its_server() {
    let f = Folder::new();
    // The person's numbers of this hub.
    std::fs::create_dir_all(&f.0).unwrap();
    std::fs::write(f.0.join(FILE), "mailboxes = 1\n[tier 0]\npackets = 100\n").unwrap();
    let (mut s, port, key) = Service::started(&f, Duration::from_secs(600));
    let tier = client(port, key).open(Owner(1)).ok();
    assert_eq!((tier.number(1), tier.number(2)), (Some(100), Some(Tier::HUB.room)));
    assert_eq!(client(port, key).open(Owner(2)).code(), "server/full", "one mailbox, as the file says");
    // A frame of another version is skipped.
    s.say(&frames::of(99, 0, |e| e));
    s.say(&frames::of(2, 1, |e| e.uint(1).bytes(&sha256(&[9; 32]))));
    assert_eq!(s.hear(), [0xa1, 0, 4]);
    assert_eq!(client(port, key).open(Owner(1)).code(), "access/entry");
    client(port, key).open_with(Owner(1), &[9; 32]).ok();
    drop(s.to.take());
    assert_eq!(s.status.recv().unwrap(), 0);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    assert_eq!(frames::read(&mut s.from, 99).unwrap(), None);
    // It has the same key and mailbox the next time.
    let (mut s, port, again) = Service::started(&f, Duration::from_millis(1));
    assert_eq!(again, key);
    assert_eq!(client(port, key).live(Owner(1)).begun().lies(), []);
    assert_eq!(s.hear(), [0xa4, 0, 5, 1, 1, 2, 0, 3, 0]);
}

#[test]
fn a_server_that_cannot_run_says_why() {
    let failed = |first: Vec<u8>| {
        let mut s = beside(Duration::from_secs(600), None);
        s.say(&first);
        let b = s.hear();
        assert_eq!(s.status.recv().unwrap(), 1);
        assert_eq!(lock(&s.said).len(), 1, "the log has it too");
        let v = decode(&b).unwrap();
        assert_eq!(v.get(0).unwrap().as_uint(), Some(6));
        let e = v.get(1).unwrap();
        let text = |k| e.get(k).unwrap().as_text().unwrap().to_string();
        (text(0), text(3))
    };
    let of = |fill: &dyn Fn(&mut Encoder), n| {
        failed(frames::of(1, n, |e| {
            fill(e);
            e
        }))
    };
    let busy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let f = Folder::new();
    let (at, dir) = (busy.local_addr().unwrap().to_string(), f.0.display().to_string());
    let (code, why) = of(&|e| hash_after(e.uint(1).text(&at).uint(2).text(&dir)), 3);
    assert_eq!(code, "server/broken");
    assert!(why.contains("cannot listen on"), "{why}");
    let bad = "request/malformed".to_string();
    assert_eq!(
        of(&|e| hash_after(e.uint(1).text("nowhere").uint(2).text(&dir)), 3),
        (bad.clone(), "start without an address".into())
    );
    assert_eq!(
        of(&|e| hash_after(e.uint(1).text("[::1]:0").uint(2).text("")), 3),
        (bad.clone(), "start without a folder".into())
    );
    assert_eq!(
        of(
            &|e| {
                e.uint(1).text("[::1]:0").uint(2).text(&dir);
            },
            2
        )
        .0,
        bad
    );
    assert_eq!(
        failed(frames::of(2, 1, |e| e.uint(1).bytes(&[0; 32]))),
        (bad.clone(), "the first frame is not start".into())
    );
    // Nor does it go on with other numbers than the person's.
    std::fs::create_dir_all(&f.0).unwrap();
    std::fs::write(f.0.join(FILE), "mailboxes = 1\npackets = 9\n").unwrap();
    let (code, why) = of(&|e| hash_after(e.uint(1).text("[::1]:0").uint(2).text(&dir)), 3);
    assert_eq!(code, "server/settings");
    assert!(why.ends_with("cbb-mailbox.conf, line 2: there is no setting packets"), "{why}");
    std::fs::remove_file(f.0.join(FILE)).unwrap();
    assert_eq!(failed(frames::frame(vec![0xff])).0, bad);
    assert_eq!(failed(vec![0xff; 4]).0, bad);
    // A later frame that cannot be right ends it too.
    let (mut s, ..) = Service::started(&f, Duration::from_secs(600));
    s.say(&frames::of(2, 1, |e| e.uint(1).bytes(b"short")));
    assert_eq!(decode(&s.hear()).unwrap().get(0).unwrap().as_uint(), Some(6));
    assert_eq!(s.status.recv().unwrap(), 1);
    // An input that ends before anything was said is no failure.
    let mut s = beside(Duration::from_secs(600), None);
    drop(s.to.take());
    assert_eq!(s.status.recv().unwrap(), 0);
}

fn hash_after(e: &mut Encoder) {
    e.uint(4).bytes(&[0; 32]);
}

/// A server of a user of its own: the service names no folder, and has it
/// emptied when its group is left.
#[test]
fn a_server_with_a_folder_of_its_own() {
    let f = Folder::new();
    let named = Folder::new();
    let far = Duration::from_secs(600);
    let mut s = beside(far, Some(f.0.clone()));
    s.say(&frames::of(1, 3, |e| {
        start(e, &named);
        e
    }));
    assert_eq!(decode(&s.hear()).unwrap().get(0).unwrap().as_uint(), Some(3));
    assert!(f.0.join("cert.der").is_file() && !named.0.join("cert.der").exists());
    drop(s.to.take());
    assert_eq!(s.status.recv().unwrap(), 0);

    // The settings are not the group's, and stay.
    std::fs::write(f.0.join(FILE), "mailboxes = 9").unwrap();
    let mut s = beside(far, Some(f.0.clone()));
    s.say(&frames::of(7, 0, |e| e));
    assert_eq!(s.hear(), [0xa1, 0, 8]);
    assert_eq!(s.status.recv().unwrap(), 0);
    let left: Vec<_> = std::fs::read_dir(&f.0).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, [FILE]);

    // One that cannot be emptied says so; a second process of the service
    // empties nothing.
    for (folder, why) in [(Some(f.0.join("none")), "erasing "), (None, "the first frame is not start")] {
        let mut s = beside(far, folder);
        s.say(&frames::of(7, 0, |e| e));
        let b = s.hear();
        let v = decode(&b).unwrap();
        assert_eq!(v.get(0).unwrap().as_uint(), Some(6));
        let said = v.get(1).unwrap().get(3).unwrap().as_text().unwrap();
        assert!(said.starts_with(why), "{said}");
        assert_eq!(s.status.recv().unwrap(), 1);
    }
}

/// On every address the server takes both kinds of IP.
#[test]
fn every_address_of_the_machine() {
    let w = World::hub();
    let mut cfg = w.config();
    cfg.listen = "[::]:0".parse().unwrap();
    let s = Server::start(cfg).unwrap();
    Client::to(&s).open(Owner(1)).ok();
}
