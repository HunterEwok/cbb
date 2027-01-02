// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The program itself, as the desktop starts it: here with the engine in it.

use std::process::{Child, Command};
use std::time::{Duration, Instant};

use gtk::gio::prelude::*;
use gtk::{gio, glib};

use super::fakes::Folder;

const NAME: &str = "tools.cbb.App";

/// The app with a home of the test's, which ends with this.
struct Program {
    child: Child,
}

impl Drop for Program {
    fn drop(&mut self) {
        _ = self.child.kill();
        _ = self.child.wait();
    }
}

fn program(home: &Folder, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cbb-desktop"));
    command.args(args).env("HOME", &**home).env("CBB_LANG", "en").env_remove("CBB_DEBUG");
    for (name, folder) in
        [("CONFIG_HOME", "config"), ("DATA_HOME", "data"), ("CACHE_HOME", "cache"), ("STATE_HOME", "state")]
    {
        command.env(format!("XDG_{name}"), home.join(folder));
    }
    command
}

fn call(
    to: &str,
    path: &str,
    interface: &str,
    method: &str,
    with: &glib::Variant,
) -> Result<glib::Variant, glib::Error> {
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).expect("a session bus");
    let none = gio::Cancellable::NONE;
    bus.call_sync(Some(to), path, interface, method, Some(with), None, gio::DBusCallFlags::NO_AUTO_START, 5000, none)
}

fn until(what: &str, mut is: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    while !is() {
        assert!(Instant::now() < end, "{what} did not come");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The windows that the app shows or showed.
fn windows() -> bool {
    let seen =
        call(NAME, "/tools/cbb/App/window", "org.freedesktop.DBus.Introspectable", "Introspect", &().to_variant());
    seen.is_ok_and(|all| all.child_value(0).str().is_some_and(|xml| xml.contains("node name=\"1\"")))
}

#[test]
fn one_app_runs_for_a_user_and_opens_what_it_is_given() {
    let home = Folder::new();
    let mut app = Program { child: program(&home, &["--quiet"]).spawn().expect("it starts") };
    let owner = || {
        let asked = call("org.freedesktop.DBus", "/", "org.freedesktop.DBus", "NameHasOwner", &(NAME,).to_variant());
        asked.expect("the bus answers").get() == Some((true,))
    };
    until("the app", owner);
    // The engine in it opened in a folder that is this user's alone.
    let engine = home.join("data/cbb/engine");
    until("the engine", || engine.is_dir());
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(&engine).expect("a folder").permissions().mode() & 0o777, 0o700);
    // Another start gives its link to the one that runs, and ends.
    let other = program(&home, &["cbb://no-such-link?secret"]).status().expect("it starts");
    assert!(other.success());
    until("the window", windows);
    let log = || std::fs::read_to_string(home.join("state/cbb/app.log")).unwrap_or_default();
    until("a word on the link", || log().contains("a link that this app does not open: cbb://no-such-link"));
    assert!(!log().contains("secret") && !log().contains("the start: "), "{}", log());
    assert_eq!(app.child.try_wait().expect("it is ours"), None);
    let quit = ("quit", Vec::<glib::Variant>::new(), std::collections::HashMap::<String, glib::Variant>::new());
    call(NAME, "/tools/cbb/App", "org.gtk.Actions", "Activate", &quit.to_variant()).expect("the app hears");
    until("the end", || app.child.try_wait().expect("it is ours").is_some());
    assert_eq!(app.child.wait().expect("it ended").code(), Some(0));
}
