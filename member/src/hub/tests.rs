// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};

use cbb_mailbox::beside::How;
use cbb_mailbox::limits::Times;

use super::*;

const LONG: Duration = Duration::from_secs(60);

/// The real server, on a thread instead of in a process.
pub fn inside() -> Run {
    Box::new(|| {
        let (from, input) = std::io::pipe()?;
        let (output, to) = std::io::pipe()?;
        let how = How {
            times: Some(Times::PAGE),
            state_every: LONG,
            debug: true,
            clock: Arc::new(cbb_mailbox::clock::System),
            log: Arc::new(|_| ()),
            folder: None,
            confine: false,
        };
        let runs = std::thread::spawn(move || cbb_mailbox::beside::run(from, to, how));
        let end = move |_| format!("status {}", runs.join().unwrap());
        Ok(Process { input: Box::new(input), output: Box::new(output), log: None, end: Box::new(end) })
    })
}

struct World {
    dir: PathBuf,
    hub: Hub,
    news: Receiver<News>,
    lines: Arc<Mutex<Vec<String>>>,
}

impl World {
    fn new(run: Run) -> World {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("cbb-hub-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        World::at(dir, run)
    }

    fn at(dir: PathBuf, run: Run) -> World {
        let (tell, news) = channel();
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let log = lines.clone();
        let log = Arc::new(move |l: &str| log.lock().unwrap().push(l.into()));
        let hub = Hub::new(&dir, Runs { run, erase: None }, log, Box::new(move |n| drop(tell.send(n))));
        World { dir, hub, news, lines }
    }

    fn serving(&self) -> (Address, Address, [u8; 32]) {
        loop {
            match self.news.recv_timeout(LONG).unwrap_or_else(|e| panic!("{e}: {:?}", self.lines)) {
                News::Serving(there, here, entry) => return (there, *here, entry),
                News::Error => {}
            }
        }
    }

    fn error(&self) -> api::Error {
        loop {
            if let Some(e) = self.hub.error() {
                return e;
            }
            self.news.recv_timeout(LONG).unwrap();
        }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = self.hub.erase();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn serve(addrs: &[&str], port: u32, on: bool) -> api::AwayServe {
    let addrs = addrs.iter().map(ToString::to_string).collect();
    api::AwayServe { on, addrs, port, ..Default::default() }
}

/// A port that is free now.
fn free() -> u16 {
    TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
}

#[test]
fn the_server_runs_while_the_group_wants_it() {
    let w = World::new(inside());
    let port = free();
    w.hub.serve(&serve(&[&format!("Hub.Example.org:{port}")], 0, true)).unwrap();
    assert!(w.hub.serves());
    w.hub.entry(Some([1; 32]));
    let (there, here, entry) = w.serving();
    assert_eq!((there.to_string(), entry), (format!("hub.example.org:{port}"), [1; 32]));
    assert_eq!((here.to_string(), here.key), (format!("127.0.0.1:{port}"), there.key));
    assert!(there.key.is_some());
    // Another state of the group, another entry.
    w.hub.entry(Some([2; 32]));
    assert_eq!(w.serving(), (there.clone(), here, [2; 32]));
    // The same port under another name, then another port.
    w.hub.serve(&serve(&[&format!("192.0.2.7:{port}")], 0, true)).unwrap();
    assert_eq!(w.serving().0, Address { host: Host::Ip([192, 0, 2, 7].into()), ..there.clone() });
    let other = free();
    w.hub.serve(&serve(&[&format!("192.0.2.7:{other}")], 0, true)).unwrap();
    let (moved, _, entry) = w.serving();
    assert_eq!((moved.port, moved.key, entry), (other, there.key, [2; 32]), "it is the same server");
    // Nobody wants it, and then somebody does: the new one waits for the port.
    w.hub.entry(None);
    w.hub.entry(Some([3; 32]));
    assert_eq!(w.serving().2, [3; 32]);
    assert!(w.dir.join(FOLDER).is_dir());
    w.hub.erase().unwrap();
    assert!(!w.dir.join(FOLDER).exists());
    TcpListener::bind(("127.0.0.1", other)).expect("it is gone");
    assert_eq!(w.hub.error(), None, "{:?}", w.lines);
}

#[test]
fn a_server_that_stops_starts_again_and_says_why() {
    let taken = TcpListener::bind(("0.0.0.0", 0)).unwrap();
    let port = taken.local_addr().unwrap().port();
    let runs = AtomicUsize::new(0);
    let real = inside();
    let w = World::new(Box::new(move || match runs.fetch_add(1, Ordering::Relaxed) {
        0 => Err(std::io::Error::other("no program")),
        _ => real(),
    }));
    w.hub.serve(&serve(&[&format!("192.0.2.7:{port}")], 0, true)).unwrap();
    w.hub.entry(Some([1; 32]));
    let e = w.error();
    assert_eq!((e.code.as_str(), e.details.as_str()), ("hub/server", "no program"));
    // The next one finds its port taken, and the one after that serves.
    while !w.error().details.contains(&port.to_string()) {
        w.news.recv_timeout(LONG).unwrap();
    }
    assert!(w.lines.lock().unwrap().iter().any(|l| l.contains("the hub: hub/server") && l.contains("no program")));
    drop(taken);
    assert_eq!(w.serving().0.port, port);
    assert_eq!(w.hub.error(), None);
}

/// A server that ends without a word, or that nobody understands.
#[test]
fn a_server_without_a_reason_says_how_it_ended() {
    let w = World::new(Box::new(|| {
        let end = Box::new(|_| "status 9".to_owned());
        Ok(Process { input: Box::new(std::io::sink()), output: Box::new(&b""[..]), log: None, end })
    }));
    w.hub.serve(&serve(&["192.0.2.7:9"], 0, true)).unwrap();
    w.hub.entry(Some([1; 32]));
    assert_eq!(w.error().details, "status 9");
    let w = World::new(Box::new(|| {
        let said = [&[0, 0, 0, 1, 0xff][..], &frames::of(9, 0, |e| e), &[0xff; 4]].concat();
        let log: Box<dyn Read + Send> = Box::new(&b"a line of it\n"[..]);
        let output = Box::new(std::io::Cursor::new(said));
        Ok(Process { input: Box::new(std::io::sink()), output, log: Some(log), end: Box::new(|_| String::new()) })
    }));
    w.hub.serve(&serve(&["192.0.2.7:9"], 0, true)).unwrap();
    w.hub.entry(Some([1; 32]));
    assert!(w.error().details.contains("a frame of"), "{:?}", w.hub.error());
    while !w.lines.lock().unwrap().iter().any(|l| l == "cbb: the hub: a line of it") {
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_computer_is_a_hub_where_an_address_leads_to_it() {
    let mut w = World::new(inside());
    assert!(w.hub.allowed() && !w.hub.serves(), "on from the join, but nothing leads here");
    assert_eq!(w.hub.serve(&serve(&[], 0, true)).unwrap_err().code, "hub/no_address");
    let own = Some(Ipv4Addr::new(198, 51, 100, 9));
    assert!(w.hub.look(own) && !w.hub.look(own) && w.hub.serves());
    let at = |w: &World| w.hub.0.state().at().unwrap().to_string();
    assert_eq!(at(&w), "198.51.100.9:8765");
    w.hub.serve(&serve(&[], 9000, true)).unwrap();
    assert_eq!(at(&w), "198.51.100.9:9000");
    // Off and on again by the switch keeps what the person named.
    w.hub.serve(&serve(&["hub.example.org:9001"], 9001, true)).unwrap();
    w.hub.serve(&serve(&[], 0, false)).unwrap();
    assert!(!w.hub.allowed() && !w.hub.serves());
    w.hub.allow(true).unwrap();
    assert_eq!(at(&w), "hub.example.org:9001");
    assert!(!w.hub.look(None), "the named one stays");
    for bad in [
        serve(&["hub.example.org"], 0, true),
        serve(&["hub.example.org:9001"], 9002, true),
        serve(&["a:1", "b:1"], 0, true),
        serve(&[], 65_536, true),
    ] {
        assert_eq!(w.hub.serve(&bad).unwrap_err().code, "api/args", "{bad:?}");
    }
    // The next start has it as it was; one that does not read is no hub.
    let dir = w.dir.clone();
    w = World::at(dir.clone(), inside());
    assert_eq!(at(&w), "hub.example.org:9001");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(FILE), "{").unwrap();
    w = World::at(dir.clone(), inside());
    assert!(!w.hub.serves());
    assert_eq!(w.hub.error().unwrap().code, "hub/settings");
    std::fs::create_dir_all(&dir).unwrap();
    w.hub.allow(false).unwrap();
    assert_eq!(w.hub.error(), None);
}

#[test]
fn an_address_of_the_internet_is_public() {
    for (a, public) in [
        ("8.8.8.8", true),
        ("100.63.255.255", true),
        ("100.64.0.1", false),
        ("10.1.2.3", false),
        ("127.0.0.1", false),
        ("169.254.1.1", false),
        ("172.15.0.1", true),
        ("172.16.0.1", false),
        ("192.168.1.1", false),
        ("192.0.2.1", false),
        ("198.19.0.1", false),
        ("224.0.0.1", false),
        ("255.255.255.255", false),
    ] {
        assert_eq!(is_public(a.parse().unwrap()), public, "{a}");
    }
}
