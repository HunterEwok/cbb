// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::net::TcpListener;

use cbb_core::records::body::ROLE_MEMBER;

use super::*;

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cbb-restoring-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_computer_in_no_group_restores_the_group_and_becomes_its_root() {
    let desk = crate::admitting::tests_support::root_mesh("restoring");
    let ln = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = ln.local_addr().unwrap();
    let d2 = desk.clone();
    std::thread::spawn(move || {
        for sock in ln.incoming().take(2).flatten() {
            let _ = d2.accept_port(sock);
        }
    });
    let me = Me { name: "laptop", os: 1, caps: 0, role: ROLE_MEMBER };
    // Another group's recovery key: the member gives nothing.
    let dir = temp("laptop");
    let other = Sheet { secret: cbb_core::secret::Zeroizing::new([2; 32]), group: None };
    assert!(restore(&dir, &other, &me, Some(addr)).is_err());
    assert!(crate::set::load(&dir, &crate::set::local_key(&dir).unwrap()).unwrap().is_none());
    // The group's: the laptop is the root, here and at the member.
    let sheet = Sheet { secret: cbb_core::secret::Zeroizing::new([1; 32]), group: None };
    let r = restore(&dir, &sheet, &me, Some(addr)).unwrap();
    assert_eq!(r.devices, 2);
    let kept = crate::set::load(&dir, &crate::set::local_key(&dir).unwrap()).unwrap().unwrap();
    let st = kept.state();
    let own = Own::load(&dir).unwrap();
    let mine = st.device_by_key(&own.hash()).unwrap();
    assert_eq!(st.root_device, Some(mine.id));
    assert!(own.root.is_some(), "the new root key is kept");
    assert_eq!(desk.state().root_device, Some(mine.id));
    // In a group now, it restores no other.
    assert!(restore(&dir, &sheet, &me, Some(addr)).is_err());
    desk.close();
}
