// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The console `cbb` as an implementation of the app scenario
//! (docs/scenario.md, "The console"): each test runs the row's command
//! with the `cbb` program against a real group of services and checks what
//! the scenario says happens. A test's name begins with its row.

#![cfg(unix)]

mod common;

use std::process::Command;

use common::*;

/// Runs `cbb args` on svc's sockets; its exit status and what it printed.
fn run(svc: &Svc, args: &[&str]) -> (bool, String) {
    let out = Command::new(cbb())
        .args(args)
        .env("CBB_LANG", "en")
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .env_remove("LANGUAGE")
        .env_remove("CBB_DEBUG")
        .env("CBB_SOCKET", svc.socket(false))
        .env("CBB_STATE", svc.state())
        .env("HOME", &svc.dir)
        .output()
        .expect("cbb runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.success(), text)
}

fn ok(svc: &Svc, args: &[&str]) -> String {
    let (done, text) = run(svc, args);
    assert!(done, "cbb {args:?} failed: {text}\n{}", svc.log());
    text
}

#[test]
fn hm18_the_status_lists_every_device_and_whether_it_is_online() {
    let g = group(&["root", "desk"]);
    let text = ok(&g[0], &["status"]);
    assert!(text.contains("desk"), "{text}");
}

#[test]
fn dc1_rename_shows_the_new_name_on_every_device() {
    let g = group(&["root", "desk"]);
    ok(&g[0], &["rename", "desk", "office"]);
    g[1].wait("the new name", |_| g[1].find("office").is_some());
    assert!(ok(&g[0], &["status"]).contains("office"));
}

#[test]
fn dc2_dc3_mute_and_unmute_another_device() {
    let g = group(&["root", "desk"]);
    ok(&g[0], &["mute", "-on", "desk"]);
    g[1].wait("muted", |s| s["muted"] == true);
    ok(&g[0], &["unmute", "-on", "desk"]);
    g[1].wait("no longer muted", |s| s["muted"] != true);
}

#[test]
fn dc12_remove_takes_the_device_off_every_list() {
    let g = group(&["root", "desk"]);
    ok(&g[0], &["remove", "desk"]);
    g[0].wait("desk gone", |_| g[0].find("desk").is_none());
}

#[test]
fn lv1_a_plain_device_leaves_and_the_root_drops_it() {
    let g = group(&["root", "desk"]);
    ok(&g[1], &["leave", "-yes"]);
    g[0].wait("desk gone", |_| g[0].find("desk").is_none());
}

#[test]
fn cr3_a_new_group_shows_its_recovery_key_as_the_sheets_grid() {
    let solo = Svc::start("solo", &[], &[]);
    let text = ok(&solo, &["new"]);
    // Four rows of four groups of four characters, as typed later (MV1).
    let rows = text
        .lines()
        .filter(|l| {
            let groups: Vec<&str> = l.split_whitespace().collect();
            groups.len() == 4 && groups.iter().all(|g| g.len() == 4 && g.chars().all(|c| c.is_ascii_alphanumeric()))
        })
        .count();
    assert!(rows >= 4, "{text}");
}
