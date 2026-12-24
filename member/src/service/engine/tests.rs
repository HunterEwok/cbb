// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service on the group its state folder keeps.

use super::*;
use crate::vault::Hardware;
use testgroup::group::ONE;

struct Dir(PathBuf);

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
    fn empty(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("cbb-saved-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn start(&self) -> (Arc<Service>, Arc<Mutex<Vec<String>>>) {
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
            hub_socket: None,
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
        assert_eq!(st.why[0].code, "broken");
        assert!(st.why[0].detail.contains("records/damaged"), "{:?}", st.why);
        assert!(lines.lock().unwrap().iter().any(|l| l.contains("records/damaged") && l.contains("index")));
        let e = svc.send("lost".into(), Kind::Text, Via::Copy).unwrap_err();
        assert_eq!(e.code, "records/damaged");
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

/// A request of the command line, or the code of the error.
fn ask(svc: &Service, name: &str, code: &str) -> Result<Message, String> {
    let op = if code.is_empty() { control::op::NEW } else { control::op::RECOVERY_KEY };
    let h = Header { op: op.into(), name: name.into(), code: code.into(), ..Default::default() };
    svc.group_request(&Message::new(h, Vec::new())).expect("a request about the group").map_err(|e| {
        let e = e.find::<control::EngineError>().unwrap_or_else(|| panic!("{}", e.for_log()));
        e.0.code.clone()
    })
}

/// cbb new: the group is there, on the networks this computer is on, once its
/// recovery key is kept, and the next start goes on in it.
#[test]
fn a_computer_makes_a_group() {
    let dir = Dir::empty("makes");
    let (svc, _) = dir.start();
    let made = ask(&svc, "", "").unwrap();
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
    assert_eq!(ask(&svc, "", "").err().unwrap(), "group/already");
    assert!(svc.network.lock().unwrap().is_some(), "it looks for the others");
    assert!(svc.networks.strange().is_empty(), "the networks here are the group's");
    let device = &svc.devices().unwrap()[0];
    assert!(device.this && device.root && device.name == "desk", "{device:?}");
    *svc.lan.lock().unwrap() = None;
    svc.leave_network();
    cbb_engine::Engine::close(svc.engine());

    let (svc, _) = dir.start();
    assert_eq!(svc.status().unwrap().device, st.device);
    cbb_engine::Engine::close(svc.engine());
}

#[test]
fn a_group_nobody_wants_leaves_nothing() {
    let dir = Dir::empty("unwanted");
    let (svc, _) = dir.start();
    let code = ask(&svc, "", "").unwrap().header.code;
    ask(&svc, "close", &code).unwrap();
    assert_eq!(ask(&svc, "saved", &code).err().unwrap(), "process/unknown");
    // No YubiKey is plugged into the machine of the tests, or none may be
    // read: the group waits for another answer.
    let code = ask(&svc, "", "").unwrap().header.code;
    assert!(crate::piv::one_piv_card().is_err(), "this test never writes to a card");
    assert_eq!(ask(&svc, "yubikey", &code).err().unwrap(), "recovery/card");
    ask(&svc, "skip", &code).unwrap();
    assert!(svc.in_group());
    let notices = svc.engine().call(Op::GroupNotices(api::GroupNotices {})).unwrap();
    let cbb_api::v1::response::Result::GroupNotices(n) = notices else { panic!() };
    assert_eq!(n.notices[0].kind, "recovery_not_saved");
    *svc.lan.lock().unwrap() = None;
    svc.leave_network();
    cbb_engine::Engine::close(svc.engine());
}
