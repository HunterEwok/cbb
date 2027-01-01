// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service of one computer for the service's tests: in no group, or as
//! one device of the test group on the bus (testdata/bus), whose others the
//! test drives. A test waits for what it expects, never for a fixed time.

use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::Times;
use cbb_core::bus::command::{End, Order, Outcome};
use cbb_core::bus::mark::KeyPlace;
use cbb_core::bus::member::{Event, Member};
use cbb_core::bus::memory::Room;
use cbb_engine::cpb::content::Shelf;
use cbb_engine::cpb::disk::KeyStore;
use cbb_engine::cpb::{Door, Start};

use super::*;
use testgroup::group::{Change, EPOCH};
pub(super) use testgroup::group::{Group, HOST, ONE, OUTSIDE, TWO};

/// How long a test waits for what it expects at most.
pub(super) const PATIENCE: Duration = Duration::from_secs(60);

pub(super) struct World {
    pub svc: Arc<Service>,
    pub dir: PathBuf,
    pub group: Group<'static>,
    /// What this computer told the others to do.
    pub orders: Vec<Order>,
    me: usize,
    lines: Lines,
    /// The computers of the same group that run beside this one.
    beside: Vec<(Arc<Service>, PathBuf)>,
}

type Lines = Arc<Mutex<Vec<String>>>;

/// What the service runs with as the device `me` of `group`, whose network is
/// in the memory.
fn start(group: &Group, me: usize, content: PathBuf) -> Start {
    let door = Door::default();
    let parts = group.parts(me);
    assert!(group.net.wakes(group.ids[me], door.waker()), "the device is on the network");
    let since = Instant::now();
    Start {
        parts,
        room: Room::group(4),
        times: Times::default(),
        clock: Arc::new(move || since.elapsed().as_millis() as u64 + 1),
        door,
        lan: None,
        content,
        owner: (me == HOST).then(|| testgroup::keys(group, &KeyStore::new(&[], true).unwrap()).unwrap()),
        key: KeyPlace::File,
    }
}

/// The service of the device `me` of `group`, or in no group unless `member`: with
/// its folder and what it logs.
fn service(name: &str, group: &Group, me: usize, member: bool) -> (Arc<Service>, PathBuf, Lines) {
    let dir = std::env::temp_dir().join(format!("cbb-svc-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let socket = dir.join("cbb.sock");
    let cfg = Config {
        state_dir: dir.clone(),
        socket_name: socket.display().to_string(),
        socket,
        name: "desk".into(),
        port: None,
        peers: Vec::new(),
        mdns: false,
    };
    let start = member.then(|| start(group, me, dir.clone()));
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let l = lines.clone();
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |s| l.lock().unwrap().push(s.to_string()));
    (Service::new(&cfg, log, false, start).unwrap(), dir, lines)
}

impl World {
    /// A computer in no group.
    pub fn alone(name: &str) -> World {
        World::open(name, Group::new(), ONE, false)
    }

    /// The computer as the group's device `me`, and `others` on.
    pub fn with(name: &str, me: usize, others: &[usize]) -> World {
        let mut group = Group::new();
        if me == HOST {
            // The key of the group's first epoch is not kept.
            group.owner(Change::Keys(EPOCH + 1)).unwrap();
        }
        for d in others {
            group.start(*d).unwrap();
        }
        let mut w = World::open(name, group, me, true);
        w.until("the others are online, with what they are", |w| {
            let there = w.svc.devices().unwrap().into_iter().filter(|d| !d.this && d.online && !d.version.is_empty());
            (there.count() == others.len()).then_some(())
        });
        w
    }

    /// Another computer in the group beside this one: its device `me`, with a
    /// service of its own.
    pub fn beside(&mut self, name: &str, me: usize) -> Arc<Service> {
        self.group.net.set(self.group.ids[me], true);
        let (svc, dir, _) = service(name, &self.group, me, true);
        self.beside.push((svc.clone(), dir));
        svc
    }

    fn open(name: &str, group: Group<'static>, me: usize, member: bool) -> World {
        let (svc, dir, lines) = service(name, &group, me, member);
        World { svc, dir, group, orders: Vec::new(), me, lines, beside: Vec::new() }
    }

    /// Lets the others work until `f` gives something.
    pub fn until<T>(&mut self, what: &str, mut f: impl FnMut(&mut World) -> Option<T>) -> T {
        let end = Instant::now() + PATIENCE;
        loop {
            if let Some(t) = f(self) {
                return t;
            }
            assert!(Instant::now() < end, "never: {what}\n{:?}\n{}", self.lines, self.group.log(self.me));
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
    }

    /// Whether the service logged `what`.
    pub fn said(&self, what: &str) -> bool {
        self.lines.lock().unwrap().iter().any(|l| l.contains(what))
    }

    /// How many lines of the log have `what`.
    pub fn count(&self, what: &str) -> usize {
        self.lines.lock().unwrap().iter().filter(|l| l.contains(what)).count()
    }

    pub fn id(&self, device: usize) -> Vec<u8> {
        self.group.ids[device].0.to_vec()
    }

    /// The person copies `text` with `h`. Nobody else works meanwhile, so a copy
    /// that waited for one of them would never end.
    pub fn copy(&self, h: Header, text: &[u8]) -> Result<Message> {
        self.svc.request(&Message::new(h, text.to_vec()))
    }

    /// Runs a request of the JSON table.
    pub fn ask(&self, h: Header) -> Result<Message> {
        self.svc.request(&Message::new(h, Vec::new()))
    }

    /// Runs a request that waits for the other devices, which end each
    /// order of this computer with `outcome` meanwhile.
    pub fn tell(&mut self, h: Header, payload: &[u8], outcome: &Outcome) -> Result<Message> {
        let (svc, m) = (self.svc.clone(), Message::new(h, payload.to_vec()));
        let asked = std::thread::spawn(move || svc.request(&m));
        self.until("the answer", |w| {
            w.end_orders(outcome);
            asked.is_finished().then_some(())
        });
        asked.join().unwrap()
    }

    /// The others end each order of this computer that is there with `outcome`.
    pub fn end_orders(&mut self, outcome: &Outcome) {
        let now = self.group.now;
        for d in [HOST, ONE, TWO] {
            for e in std::mem::take(&mut self.group.events[d]) {
                if let Event::Order { request, order, .. } = e {
                    self.group.member(d).ordered(now, request, outcome).unwrap();
                    self.orders.push(order);
                }
            }
        }
    }

    /// Tells this computer to do `order`, as the device `from`.
    pub fn told(&mut self, from: usize, order: Order) -> Outcome {
        self.given(from, |m, now, me, end| m.command(now, me, order, end).unwrap())
    }

    /// How what the device `from` gives this computer ended.
    pub fn given<T>(&mut self, from: usize, f: impl FnOnce(&mut Member<'static>, u64, DeviceId, End) -> T) -> Outcome {
        let (now, me) = (self.group.now, self.group.ids[self.me]);
        let ended = Arc::new(Mutex::new(None));
        let end = ended.clone();
        f(self.group.member(from), now, me, Box::new(move |o| *end.lock().unwrap() = Some(o)));
        self.until("it ended", |_| ended.lock().unwrap().clone())
    }

    /// Where another device keeps the images and files that it sends.
    pub fn shelf(&mut self, device: usize) -> Shelf {
        let folder = self.dir.join(format!("device {device}"));
        std::fs::create_dir_all(&folder).unwrap();
        let shelf = Shelf::new(folder);
        self.group.member(device).gives(Box::new(shelf.clone()));
        shelf
    }

    /// The code of the engine's error a request ends with.
    pub fn code(&self, h: Header) -> String {
        let op = h.op.clone();
        let e = self.ask(h).err().unwrap_or_else(|| panic!("{op} is not refused"));
        e.find::<control::EngineError>().unwrap_or_else(|| panic!("{op}: {}", e.for_log())).0.code.clone()
    }

    /// A request that is refused for `why`, in the service's own words.
    pub fn refused(&self, h: Header, why: &str) {
        let op = h.op.clone();
        let e = self.ask(h).err().unwrap_or_else(|| panic!("{op} is not refused"));
        assert!(e.message().contains(why), "{op}: {}", e.for_log());
    }

    /// A watcher that offers the paste target `target` as `uid`, with room
    /// for `queue` things that wait for it.
    pub fn watcher(&self, target: &str, uid: Option<peer::Who>, queue: usize) -> mpsc::Receiver<ToWatcher> {
        self.add_watcher(target, uid, false, queue)
    }

    /// An agent that runs the quick actions of `uid`.
    pub fn agent(&self, uid: Option<peer::Who>, queue: usize) -> mpsc::Receiver<ToWatcher> {
        self.add_watcher("", uid, true, queue)
    }

    fn add_watcher(&self, target: &str, uid: Option<peer::Who>, act: bool, queue: usize) -> mpsc::Receiver<ToWatcher> {
        let (tx, rx) = mpsc::sync_channel(queue);
        let id = self.svc.next_watcher.fetch_add(1, Ordering::SeqCst);
        self.svc.watchers.lock().unwrap().push(Watcher {
            id,
            target: target.into(),
            board: false,
            uid,
            act,
            takes: Default::default(),
            tx,
        });
        rx
    }

    pub fn clear_watchers(&self) {
        self.svc.watchers.lock().unwrap().clear();
    }
}

impl Drop for World {
    /// The group stops before its files go: it may still be writing them.
    fn drop(&mut self) {
        cbb_engine::Engine::close(self.svc.engine());
        let _ = std::fs::remove_dir_all(&self.dir);
        for (svc, dir) in &self.beside {
            cbb_engine::Engine::close(svc.engine());
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// A request of the JSON table with nothing but its op.
pub(super) fn op(op: &str) -> Header {
    Header { op: op.into(), ..Default::default() }
}
