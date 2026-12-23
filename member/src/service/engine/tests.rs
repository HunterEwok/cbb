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
        let dir = std::env::temp_dir().join(format!("cbb-saved-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        testgroup::fill(
            &dir,
            ONE,
            &Hardware { enclave: None, tpm: crate::tpm::tests::none(), off: false, log: Arc::new(|_| {}) },
        )
        .unwrap();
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
