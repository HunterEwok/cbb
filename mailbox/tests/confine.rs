// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a closed process can still do (src/confine.rs). A program of its own,
//! as it tries to start another one: until that one runs, the new process
//! has a copy of every open file, and so would hold the lock of a folder that
//! a test beside it gives back.

#![cfg(target_os = "linux")]

use std::net::{TcpListener, TcpStream};

use cbb_mailbox::confine::confine;

/// Landlock closes the thread that asks for it, so the test has one of
/// its own. A kernel without Landlock has nothing to try.
#[test]
fn a_closed_process_has_its_folder_and_port_only() {
    let dir = std::env::temp_dir().join(format!("cbb-confine-{}", std::process::id()));
    let (own, other) = (dir.join("own"), dir.join("other"));
    std::fs::create_dir_all(own.join("old")).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("key"), "secret").unwrap();
    // Its own port, held at another address of this computer until it listens.
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let there = std::net::SocketAddr::from(([127, 0, 0, 2], held.local_addr().unwrap().port()));
    let listens = TcpListener::bind("127.0.0.1:0").unwrap();
    let (to, folder) = (listens.local_addr().unwrap(), own.clone());
    let end = std::thread::spawn(move || {
        let Some(closed) = confine(&folder, there.port()).unwrap() else { return };
        let refused = |r: std::io::Result<()>| {
            assert_eq!(r.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        };
        refused(std::fs::read(other.join("key")).map(drop));
        refused(std::fs::read_dir(&other).map(drop));
        refused(std::fs::write(other.join("new"), ""));
        refused(std::fs::remove_file(other.join("key")));
        refused(std::process::Command::new("/bin/true").status().map(drop));
        // What the server does.
        std::fs::write(folder.join("new"), "an item").unwrap();
        std::fs::rename(folder.join("new"), folder.join("old").join("item")).unwrap();
        assert_eq!(std::fs::read(folder.join("old").join("item")).unwrap(), b"an item");
        std::fs::OpenOptions::new().write(true).open(folder.join("old/item")).unwrap().set_len(2).unwrap();
        std::fs::remove_dir_all(folder.join("old")).unwrap();
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
        if closed.network {
            TcpListener::bind(there).unwrap();
            refused(TcpListener::bind("127.0.0.1:0").map(drop));
            refused(TcpStream::connect(to).map(drop));
        }
    });
    end.join().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
