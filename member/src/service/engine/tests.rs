// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service on the group its state folder keeps.

use super::*;
use crate::service::world::{HOST, TWO, World};
use crate::vault::Hardware;
use cbb_api::v1::response::Result as R;
use testgroup::group::ONE;

pub(in crate::service) struct Dir(pub PathBuf);

impl Dir {
    /// The state folder of a computer that is the device ONE of the group.
    fn new(name: &str) -> Dir {
        let dir = Dir::empty(name);
        testgroup::fill(
            &dir.0,
            ONE,
            &Hardware { enclave: None, tpm: crate::tpm::tests::none(), off: false, log: Arc::new(|_| {}) },
        )
        .unwrap();
        dir
    }

    /// The state folder of a computer in no group.
    pub fn empty(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("cbb-saved-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    pub fn start(&self) -> (Arc<Service>, Arc<Mutex<Vec<String>>>) {
        let socket = self.0.join("cbb.sock");
        let state_dir = self.0.clone();
        let cfg = Config {
            state_dir,
            socket_name: socket.display().to_string(),
            socket,
            name: "desk".into(),
            port: None,
            peers: Vec::new(),
            mdns: false,
        };
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let l = lines.clone();
        (Service::new(&cfg, Arc::new(move |s| l.lock().unwrap().push(s.into())), false, None).unwrap(), lines)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_service_goes_on_in_its_group_after_a_restart() {
    let dir = Dir::new("restart");
    let mut device = String::new();
    for _ in 0..2 {
        let (svc, _) = dir.start();
        let st = svc.status().unwrap();
        assert_eq!((st.keys_in.as_str(), st.why[0].code.as_str()), ("file", "host_silent"), "{:?}", st.why);
        assert!(!st.device.is_empty() && !st.group.is_empty());
        assert!(device.is_empty() || device == st.device, "the same device");
        device = st.device;
        cbb_engine::Engine::close(svc.engine());
    }
}

/// A hidden text is copied again without the mark, by `cbb copy` or in a program:
/// this computer hides it still. In a group of one nobody else gets it.
#[test]
fn a_hidden_text_stays_hidden_when_it_is_copied_again() {
    let dir = Dir::empty("hidden");
    let (svc, _) = dir.start();
    let made = begin(&svc).unwrap();
    ask(&svc, "saved", &made.header.code).unwrap();
    let copies = |text: &str, kind| {
        let e = svc.send(text.into(), kind, Via::Copy);
        assert!(e.as_ref().map_or_else(|e| e.code.starts_with("clip/"), |_| true), "{e:?}");
    };
    let holds = || svc.clipboard.text().map(|(t, kind)| (t.to_string(), kind));
    let pin = Some(("pin".to_owned(), Kind::Secret));
    copies("pin", Kind::Secret);
    assert_eq!(holds(), pin);
    copies("another", Kind::Text);
    copies("pin", Kind::Text);
    assert_eq!(holds(), pin, "cbb copy");
    for (text, kind) in [("code", Kind::Secret), ("one more", Kind::Text)] {
        svc.copied(text, kind, Via::Copy, u64::MAX).unwrap();
        assert_eq!(holds(), Some((text.into(), kind)));
    }
    svc.copied("code", Kind::Text, Via::Copy, u64::MAX).unwrap();
    assert_eq!(holds(), Some(("code".into(), Kind::Secret)), "a program");
    cbb_engine::Engine::close(svc.engine());
}

/// What this computer's clipboard was told to hold last, and what the group's
/// current copy is.
fn last(w: &World) -> (String, String) {
    let write = w.svc.pending.lock().unwrap().as_ref().map(|w| w.text.clone()).unwrap_or_default();
    let holds = w.svc.clipboard.text().map(|(t, _)| t.to_string()).unwrap_or_default();
    assert_eq!(write, holds);
    let R::ClipCurrent(now) = w.svc.engine().call(Op::ClipCurrent(api::ClipCurrent {})).unwrap() else { panic!() };
    (write, now.copy.unwrap_or_default().text)
}

/// The user copies here while a copy of another device comes, and the service
/// hears of the older of the two last: the newer one stays in the clipboard.
#[test]
fn an_older_copy_that_is_heard_of_last_stays_out_of_the_clipboard() {
    let mut w = World::with("at-once", ONE, &[HOST, TWO]);
    let own = w.svc.engine().copy_text("own".into(), false).unwrap().copy.unwrap();
    w.group.now += 1_000;
    w.group.copy(TWO, "from another");
    w.until("the other's copy is there", |w| (last(w).0 == "from another").then_some(()));
    assert!(!w.svc.put(&own, None, Via::Copy, None));
    assert_eq!(last(&w), ("from another".into(), "from another".into()));

    let R::ClipCurrent(came) = w.svc.engine().call(Op::ClipCurrent(api::ClipCurrent {})).unwrap() else { panic!() };
    w.svc.send("own again".into(), Kind::Text, Via::Copy).unwrap();
    w.svc.arrived(&came.copy.unwrap());
    assert_eq!(last(&w), ("own again".into(), "own again".into()));
}

/// A copy that a watcher reports late, after a write that was still on its way
/// to the clipboard, comes back there.
#[test]
fn a_write_on_its_way_does_not_cover_a_newer_copy() {
    let mut w = World::with("covered", ONE, &[HOST, TWO]);
    let latest = |w: &World| *w.svc.latest.lock().unwrap();
    w.group.copy(TWO, "from another");
    w.until("the write", |w| (last(w).0 == "from another").then_some(()));
    let seen = latest(&w);
    // The clipboard had that write before the user copied: nothing goes over it.
    w.svc.copied("own", Kind::Text, Via::Copy, seen).unwrap();
    assert_eq!(latest(&w), seen);
    w.group.now += 1_000;
    w.group.copy(TWO, "the next");
    w.until("the next write", |w| (latest(w) > seen).then_some(()));
    // The user copied before it was there.
    w.svc.copied("own again", Kind::Text, Via::Copy, seen).unwrap();
    assert_eq!((latest(&w), last(&w).0.as_str()), (seen + 2, "own again"));
}

/// LV4: files of the group that do not read stop neither the service nor
/// what else it does; it says why, and leaves the files as they are.
#[test]
fn a_damaged_group_is_said_and_the_service_runs() {
    let dir = Dir::new("damaged");
    let file = dir.0.join(FOLDER).join("index");
    std::fs::write(&file, b"no index").unwrap();
    for _ in 0..2 {
        let (svc, lines) = dir.start();
        assert!(svc.in_group(), "it does not take itself for a new device");
        let st = svc.status().unwrap();
        assert_eq!(st.why[0].code, "damaged");
        let line = crate::status_text::why_line(&st.why[0]);
        assert!(line.contains("is damaged.") && line.contains("cbb leave") && line.contains("cbb recovery"), "{line}");
        assert!(st.why[0].detail.contains("records/damaged"), "{:?}", st.why);
        assert!(lines.lock().unwrap().iter().any(|l| l.contains("records/damaged") && l.contains("index")));
        let e = svc.send("lost".into(), Kind::Text, Via::Copy).unwrap_err();
        assert_eq!(e.code, "records/damaged");
        assert!(e.message.contains("Leave the group here"), "{}", e.message);
        cbb_engine::Engine::close(svc.engine());
    }
    assert_eq!(std::fs::read(&file).unwrap(), b"no index");
}

/// procd and launchd start the new service before the old one has stopped.
#[test]
fn a_restart_waits_for_the_service_it_replaces() {
    let dir = Dir::new("waits");
    let (old, _) = dir.start();
    let ends = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        cbb_engine::Engine::close(old.engine());
    });
    let (new, _) = dir.start();
    assert_eq!(new.status().unwrap().why[0].code, "host_silent");
    ends.join().unwrap();
    cbb_engine::Engine::close(new.engine());
}

/// What cbb asks about the recovery key of the group being made.
fn ask(svc: &Service, name: &str, code: &str) -> Result<Message, String> {
    let op = control::op::RECOVERY_KEY.into();
    send(svc, Header { op, name: name.into(), code: code.into(), ..Default::default() })
}

/// cbb new, of a person who agrees to keys in a file.
fn begin(svc: &Service) -> Result<Message, String> {
    send(svc, Header { op: control::op::NEW.into(), consent: true, ..Default::default() })
}

/// The answer to a request of the command line, or the code of the error.
fn send(svc: &Service, h: Header) -> Result<Message, String> {
    svc.group_request(&Message::new(h, Vec::new())).expect("a request about the group").map_err(|e| {
        let e = e.find::<control::EngineError>().unwrap_or_else(|| panic!("{}", e.for_log()));
        e.0.code.clone()
    })
}

/// What the other devices may do on this computer: remote paste, the names of the quick
/// actions, and whether it goes over the internet.
fn allows(svc: &Service) -> (remotepaste::Settings, Vec<String>, bool) {
    let on = actions::load(&svc.state_dir).unwrap().all().into_iter().filter(|a| a.on).map(|a| a.name).collect();
    (remotepaste::load(&svc.state_dir).unwrap(), on, svc.status().unwrap().away.is_some_and(|a| a.on))
}

fn nothing() -> (remotepaste::Settings, Vec<String>, bool) {
    Default::default()
}

fn everything(own: &[&str]) -> (remotepaste::Settings, Vec<String>, bool) {
    let actions = actions::PRESETS.iter().chain(own).map(ToString::to_string).collect();
    (remotepaste::Settings { on: true, enter: true, console: true, no_lock_check: false }, actions, true)
}

fn stops(svc: &Service) {
    *svc.lan.lock().unwrap() = None;
    svc.leave_network();
    cbb_engine::Engine::close(svc.engine());
}

/// A computer that joins allows its group everything: remote paste with Enter and the
/// consoles, every quick action, its user's own among them, and the internet. What the
/// user turns off stays off after the next start, as an update is one; a leave turns
/// remote paste and the actions off, and the next joining turns all on again. One that
/// the main device does not let in allows nothing.
#[test]
fn a_computer_that_joins_allows_everything() {
    use crate::service::newcomer::Main;

    let dir = Dir::empty("joins");
    let mut own = actions::Settings::default();
    own.set(actions::Action { name: "backup".into(), command: vec!["/bin/true".into()], ..Default::default() });
    actions::save(&dir.0, &own).unwrap();
    let (mut svc, _) = dir.start();
    let joins = |svc: &Service, main: &Main, yes: bool| {
        let h = Header { op: "join".into(), ..Default::default() };
        let m = svc.request(&Message::new(h, main.line.clone().into_bytes())).unwrap();
        main.says(yes);
        let until = Instant::now() + crate::service::world::PATIENCE;
        let next = |seq| Header {
            op: control::op::PROCESS.into(),
            name: "next".into(),
            code: m.header.code.clone(),
            seq,
            ..Default::default()
        };
        let mut seq = 0;
        let came = loop {
            assert!(Instant::now() < until, "it does not end");
            let Ok(m) = svc.request(&Message::new(next(seq), Vec::new())) else { break false };
            let p: control::Process = serde_json::from_slice(&m.payload).unwrap();
            if p.state == "done" {
                break true;
            }
            seq = p.version;
        };
        assert_eq!(came, yes);
        assert_eq!(svc.in_group(), yes);
    };
    assert_eq!(allows(&svc), nothing());
    joins(&svc, &Main::new("Mac"), false);
    assert_eq!(allows(&svc), nothing());

    let main = Main::new("Mac");
    joins(&svc, &main, true);
    assert_eq!(allows(&svc), everything(&["backup"]));
    for h in [
        Header { op: "paste_receive".into(), name: "off".into(), ..Default::default() },
        Header { op: "actions_off".into(), ..Default::default() },
    ] {
        svc.request(&Message::new(h, Vec::new())).unwrap();
    }
    let R::Away(_) = svc.engine().call(Op::AwaySet(api::AwaySet { on: false, consent: false })).unwrap() else {
        panic!("the switch")
    };
    assert_eq!(allows(&svc), nothing());
    stops(&svc);
    (svc, _) = dir.start();
    assert!(svc.in_group());
    assert_eq!(allows(&svc), nothing());

    svc.save_paste(everything(&[]).0).unwrap();
    svc.request(&Message::new(Header { op: control::op::LEAVE.into(), ..Default::default() }, Vec::new())).unwrap();
    assert_eq!(allows(&svc), nothing());
    joins(&svc, &Main::new("Mac"), true);
    assert_eq!(allows(&svc), everything(&["backup"]));
    stops(&svc);
    (svc, _) = dir.start();
    assert_eq!(allows(&svc), everything(&["backup"]), "the next start leaves it as it is");
    stops(&svc);
}

/// cbb new: the group is there, on the networks this computer is on, once its
/// recovery key is kept, and the next start goes on in it.
#[test]
fn a_computer_makes_a_group() {
    let dir = Dir::empty("makes");
    let (svc, _) = dir.start();
    let made = begin(&svc).unwrap();
    let sheet: serde_json::Value = serde_json::from_slice(&made.payload).unwrap();
    let text = cbb_core::sheet::read(sheet["sheet"].as_str().unwrap()).unwrap();
    assert_eq!(text.secret, cbb_core::sheet::read(sheet["qr"].as_str().unwrap()).unwrap().secret);
    assert!(!svc.in_group());
    let code = made.header.code;
    assert_eq!(ask(&svc, "show", &code).unwrap().payload, made.payload);
    assert_eq!(ask(&svc, "show", "another").err().unwrap(), "process/unknown");

    let st = ask(&svc, "saved", &code).unwrap().header.status.unwrap();
    assert!(!st.group.is_empty() && !st.device.is_empty());
    assert_eq!(st.keys_in, svc.status().unwrap().keys_in);
    assert_eq!(ask(&svc, "show", &code).err().unwrap(), "process/unknown", "the key is gone from here");
    assert_eq!(begin(&svc).err().unwrap(), "group/already");
    assert!(svc.network.lock().unwrap().is_some(), "it looks for the others");
    assert_eq!(allows(&svc), nothing(), "who makes a group turns on what they want");
    assert!(svc.networks.strange().is_empty(), "the networks here are the group's");
    let device = &svc.devices().unwrap()[0];
    assert!(device.this && device.root && device.name == "desk", "{device:?}");
    stops(&svc);

    let (svc, _) = dir.start();
    assert_eq!(svc.status().unwrap().device, st.device);
    cbb_engine::Engine::close(svc.engine());
}

/// The copies of a group that a test has.
struct Given(Vec<cbb_core::bus::records::Stored>);

impl cbb_engine::cpb::moving::Copies for Given {
    fn find(
        &self,
        key: &[u8; 32],
        _: Option<cbb_engine::cpb::moving::Found>,
        _: Option<&cbb_engine::cpb::lan::Lan>,
    ) -> Result<Vec<cbb_engine::cpb::moving::Found>, api::Error> {
        use cbb_core::bus::group_copy::{Held, Recoveries};
        let state = (0, 1);
        let copy = Held::of_host(&self.0, state.into(), 5, &Recoveries::new(Some(key))).unwrap();
        Ok(vec![cbb_engine::cpb::moving::Found { own: false, from: "desk".into(), state, local: None, copy }])
    }
}

/// cbb recovery: a computer in no group takes over the group of a lost one, with
/// the devices and the new recovery key that its user saw.
#[test]
fn a_computer_takes_a_group_over() {
    let lost = Dir::empty("lost");
    let (svc, _) = lost.start();
    let made = begin(&svc).unwrap();
    ask(&svc, "saved", &made.header.code).unwrap();
    let device = svc.status().unwrap().device;
    stops(&svc);
    let hardware = Hardware { enclave: None, tpm: crate::tpm::tests::none(), off: false, log: Arc::new(|_| {}) };
    let copy = {
        use cbb_core::bus::records::Records as _;
        Disk::open(&lost.0, &hardware).unwrap().unwrap().load().unwrap()
    };

    let dir = Dir::empty("takes");
    let (svc, _) = dir.start();
    let call = |h: Header, payload: &str| {
        let said = svc.group_request(&Message::new(h, payload.as_bytes().to_vec())).expect("a request about the group");
        said.map_err(|e| {
            let code = e.find::<control::EngineError>().map(|e| e.0.code.clone());
            code.unwrap_or_else(|| e.message().to_owned())
        })
    };
    let begins = || Header { op: control::op::RECOVER.into(), consent: true, ..Default::default() };
    *svc.copies.lock().unwrap() = Some(Box::new(Given(copy)));
    let begun = call(begins(), "").unwrap().header;
    assert_eq!(begun.name, "key");
    let says = |name: &str| Header {
        op: control::op::RECOVERY_KEY.into(),
        name: name.into(),
        code: begun.code.clone(),
        ..Default::default()
    };
    assert_eq!(call(says("key"), "AAAA").err().unwrap(), "recovery/sheet");
    let sheet = |m: &Message| {
        let v: serde_json::Value = serde_json::from_slice(&m.payload).unwrap();
        v["sheet"].as_str().unwrap().to_owned()
    };
    let list = |m: Message| {
        assert_eq!(m.header.name, "list");
        serde_json::from_slice::<control::Moving>(&m.payload).unwrap()
    };
    let shown = list(call(says("key"), &sheet(&made)).unwrap());
    assert_eq!((shown.made_ms, shown.from.as_str(), shown.older), (5, "desk", false));
    let rows = |l: &control::Moving| l.devices.iter().map(|d| (d.id.clone(), d.out)).collect::<Vec<_>>();
    assert_eq!(rows(&shown), [(device.clone(), false), (String::new(), false)]);
    assert_eq!(shown.devices.iter().map(|d| d.main).collect::<Vec<_>>(), [true, false]);

    // Both are "desk", so the lost one goes by its ID.
    let leaves = |who: &str| Header { leave: vec![who.into()], ..says("leave") };
    assert!(call(leaves("desk"), "").err().unwrap().contains(&device));
    assert!(call(leaves("laptop"), "").err().unwrap().contains("laptop"));
    let last = list(call(leaves(&device[..8]), "").unwrap());
    assert_eq!(rows(&last), [(device, true), (String::new(), false)]);
    let yes = |version| Header { seq: version, ..says("yes") };
    assert_eq!(call(yes(shown.version), "").err().unwrap(), "process/stale");
    assert_eq!(list(call(says("show"), "").unwrap()), last);
    let new = call(yes(last.version), "").unwrap();
    assert_eq!(new.header.name, "sheet");
    assert_ne!(sheet(&new), sheet(&made));
    assert!(!svc.in_group());
    let st = call(says("saved"), "").unwrap().header.status.unwrap();
    assert_eq!(st.device, svc.status().unwrap().device);
    assert_eq!(call(says("show"), "").err().unwrap(), "process/unknown");
    let devices = svc.devices().unwrap();
    assert!(matches!(&devices[..], [d] if d.this && d.root), "{devices:?}");
    assert_eq!(allows(&svc), everything(&[]), "it came into the group from outside");
    assert!(svc.networks.strange().is_empty(), "the networks here are the group's");
    stops(&svc);

    let (svc, _) = dir.start();
    assert_eq!(svc.status().unwrap().device, st.device);
    assert!(svc.devices().unwrap()[0].root);
    cbb_engine::Engine::close(svc.engine());
}

/// The keys lie in a file only if the person agreed, and only where there is
/// no hardware for them.
#[test]
fn a_computer_without_hardware_asks_first() {
    use cbb_engine::cpb::disk::Vault as _;
    let dir = Dir::empty("asks");
    let (svc, _) = dir.start();
    let here = Hardware::here(Arc::new(|_| {})).wrap(&[7; 32]).unwrap();
    let made = send(&svc, Header { op: control::op::NEW.into(), ..Default::default() });
    match here {
        Some(_) => drop(made.unwrap()),
        None => assert_eq!(made.err().unwrap(), "group/keys_in_file"),
    }
    assert!(!svc.in_group());
    cbb_engine::Engine::close(svc.engine());
}

#[test]
fn a_group_nobody_wants_leaves_nothing() {
    let dir = Dir::empty("unwanted");
    let (svc, _) = dir.start();
    let code = begin(&svc).unwrap().header.code;
    ask(&svc, "close", &code).unwrap();
    assert_eq!(ask(&svc, "saved", &code).err().unwrap(), "process/unknown");
    // No YubiKey is plugged into the machine of the tests, or none may be
    // read: the group waits for another answer.
    let code = begin(&svc).unwrap().header.code;
    assert!(crate::piv::one_piv_card().is_err(), "this test never writes to a card");
    assert_eq!(ask(&svc, "yubikey", &code).err().unwrap(), "recovery/card");
    ask(&svc, "skip", &code).unwrap();
    assert!(svc.in_group());
    let notices = svc.engine().call(Op::GroupNotices(api::GroupNotices {})).unwrap();
    let cbb_api::v1::response::Result::GroupNotices(n) = notices else { panic!() };
    assert_eq!(n.notices[0].kind, "recovery_not_saved");
    stops(&svc);
}
