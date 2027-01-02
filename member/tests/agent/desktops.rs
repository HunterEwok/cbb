// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste on the desktops whose compositor gives no virtual
//! keyboard: through the keys helper when the computer has it, else
//! through the RemoteDesktop portal; and files for Flatpak apps.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use crate::bus;
use crate::common::Msg;
use crate::portal::{Portal, Transfers, Ways};
use crate::service::Conn;
use crate::session::{Agent, Server, Session, until};
use crate::wayland::{Compositor, EXT, KEYS};
use crate::x11;

/// A desktop like KDE's: data-control, no virtual keyboard, and the portal.
struct Desktop {
    portal: Portal,
    c: Compositor,
    _bus: Server,
    s: Session,
}

fn desktop(ways: Ways) -> Desktop {
    let mut s = Session::new();
    let _bus = bus::start(&mut s);
    let c = Compositor::start(&mut s, &[EXT]);
    let keys = c.clone();
    let portal = Portal::start(&s, ways, move |code, down| keys.key(code, down));
    Desktop { portal, c, _bus, s }
}

impl Desktop {
    fn agent(&self) -> (Agent, Conn) {
        let a = self.s.agent();
        (a, self.s.service.watch(0))
    }
}

fn paste(w: &mut Conn, seq: u64, text: &str) -> Msg {
    w.inject(json!({"seq": seq, "method": "paste"}), text)
}

const TWO: Ways = Ways {
    version: 2,
    late: false,
    failures: 0,
    dialog: false,
    code: 0,
    no_session: false,
    no_ei: false,
    no_keyboard: false,
};

/// The first paste starts a session of the portal, and the keys reach the
/// compositor. The token that stands for the user's yes is kept, and the
/// next session brings it, in this agent and in the next.
#[test]
fn pastes_through_the_portal() {
    let d = desktop(TWO);
    let (a, mut w) = d.agent();
    assert_eq!(w.first.s("inject"), "desktop");
    assert_eq!(d.portal.starts(), 0, "no dialog before the first paste");
    assert_eq!(paste(&mut w, 1, "one, ").h, json!({"op": "injected", "seq": 1}));
    d.c.field_holds("one, ");
    let token = d.s.dir.join("state/cbb/portal-restore-token");
    assert_eq!(std::fs::read_to_string(&token).unwrap().trim(), "restore-1");
    use std::os::unix::fs::PermissionsExt as _;
    assert_eq!(std::fs::metadata(&token).unwrap().permissions().mode() & 0o777, 0o600);
    // The same session goes on; Enter with the person's consent.
    d.s.consent(true, false);
    w.inject(json!({"seq": 2, "method": "paste", "enter": true}), "two");
    d.c.field_holds("one, two\n");
    assert_eq!(d.portal.starts(), 1);
    // The portal follows the keyboard's layout, so it does not type.
    let m = w.inject(json!({"seq": 3, "method": "type"}), "x");
    assert!(m.h["refused"] == true && m.error().contains("send it as a paste"), "{:?}", m.h);
    // The compositor ends the session, as GNOME does when the screen locks:
    // the first paste after it goes in, through another.
    d.portal.end_session();
    assert_eq!(paste(&mut w, 4, "three").h, json!({"op": "injected", "seq": 4}));
    d.c.field_holds("one, two\nthree");
    a.says("cbb: the RemoteDesktop session ended: ei: the server closed the connection\n");
    assert_eq!((d.portal.starts(), d.portal.closed()), (2, Vec::new()), "a session that is over is not closed");
    drop((a, w));
    let (_a, mut w) = d.agent();
    paste(&mut w, 5, ", four");
    d.c.field_holds("one, two\nthree, four");
    let token = |t: &str| Some(t.to_string());
    assert_eq!(d.portal.restored(), [None, token("restore-1"), token("restore-2")]);
}

/// A session whose keyboard is paused is closed, and the first paste after
/// it goes in through another, which brings the token of the user's yes.
#[test]
fn starts_another_session_when_the_keyboard_is_paused() {
    let d = desktop(TWO);
    let (a, mut w) = d.agent();
    paste(&mut w, 1, "one, ");
    d.c.field_holds("one, ");
    d.portal.pause();
    assert_eq!(paste(&mut w, 2, "two").h, json!({"op": "injected", "seq": 2}));
    d.c.field_holds("one, two");
    a.says("cbb: the RemoteDesktop session ended: ei: the keyboard is paused\n");
    assert_eq!(d.portal.closed(), ["/org/freedesktop/portal/desktop/session/1"]);
    assert_eq!(d.portal.restored(), [None, Some("restore-1".into())]);
}

/// The keys go another way than the clipboard: they wait until the
/// compositor has the text, or the paste would be of what was there before.
#[test]
fn presses_the_keys_once_the_text_is_there() {
    let d = desktop(TWO);
    let (_a, mut w) = d.agent();
    d.c.copy(&[("text/plain;charset=utf-8", b"there before")]);
    w.expect("copied");
    d.c.slow();
    paste(&mut w, 1, "one, ");
    d.c.field_holds("one, ");
    w.send(&json!({"op": "inject", "seq": 2, "kind": "media", "method": "paste"}), b"01");
    d.s.service.next("paste_media").give("bold", &[(json!({"type": "text/html", "size": 11}), b"<b>bold</b>")]);
    d.c.field_holds("one, bold");
    assert!(d.c.pastes()[1].contains(&"text/html".into()));
}

/// A compositor that does not answer may not have the text: the sender gets
/// an error, and no key is pressed, now or when the compositor goes on.
#[test]
fn presses_no_key_while_the_compositor_hangs() {
    let mut s = Session::new();
    let c = Compositor::start(&mut s, &[EXT, KEYS]);
    let _a = s.agent();
    hangs(&c, &mut s.service.watch(0), "");
    let d = desktop(TWO);
    let (_a, mut w) = d.agent();
    paste(&mut w, 1, "one, ");
    d.c.field_holds("one, ");
    hangs(&d.c, &mut w, "one, ");
}

/// Pastes while the compositor hangs, and again when it does not.
fn hangs(c: &Compositor, w: &mut Conn, before: &str) {
    c.deaf(true);
    let m = paste(w, 8, "lost");
    assert_ne!(m.h["refused"], true, "{:?}", m.h);
    assert!(m.s("detail").contains("the compositor did not answer"), "{:?}", m.h);
    c.deaf(false);
    until("a paste", || (paste(w, 9, "two").h == json!({"op": "injected", "seq": 9})).then_some(()));
    c.field_holds(&format!("{before}two"));
}

/// The user's yes is kept in ~/.local/state without XDG_STATE_HOME; where
/// it cannot be kept the log says so, and the paste goes in.
#[test]
fn keeps_the_users_yes_in_the_state_folder() {
    let mut d = desktop(TWO);
    d.s.unset("XDG_STATE_HOME");
    let state = d.s.dir.join("home/.local/state/cbb");
    let (a, mut w) = d.agent();
    paste(&mut w, 1, "one, ");
    assert_eq!(std::fs::read_to_string(state.join("portal-restore-token")).unwrap().trim(), "restore-1");
    drop((a, w));
    std::fs::remove_dir_all(&state).unwrap();
    std::fs::create_dir_all(state.join("portal-restore-token")).unwrap();
    let (a, mut w) = d.agent();
    assert_eq!(paste(&mut w, 2, "two").h, json!({"op": "injected", "seq": 2}));
    a.says("cbb: keeping the portal's restore token: ");
    assert_eq!(d.portal.restored(), [None, None]);
}

/// While the user has not answered the portal's dialog, a paste is refused
/// with the words to paste again; it opens no second dialog.
#[test]
fn asks_the_user_once() {
    let d = desktop(Ways { dialog: true, ..TWO });
    let (_a, mut w) = d.agent();
    for seq in 1..3 {
        let m = paste(&mut w, seq, "x");
        assert!(m.h["refused"] == true && m.error().contains("paste again after they allow it"), "{:?}", m.h);
        assert_eq!(m.s("why"), "paste_asked");
    }
    assert_eq!(d.portal.starts(), 1);
    d.portal.answer();
    // The paste after the answer may still find the session starting.
    until("a paste after the user's yes", || {
        (paste(&mut w, 3, "x").h == json!({"op": "injected", "seq": 3})).then_some(())
    });
    d.c.field_holds("x");
    assert_eq!(d.portal.starts(), 1);
}

/// The user's no stands until they sign in again: no further dialog.
#[test]
fn keeps_the_users_no() {
    let d = desktop(Ways { code: 1, ..TWO });
    let (_a, mut w) = d.agent();
    for seq in 1..3 {
        let m = paste(&mut w, seq, "x");
        assert!(m.h["refused"] == true && m.error().contains("declined remote paste"), "{:?}", m.h);
        assert_eq!(m.s("why"), "paste_declined");
    }
    assert_eq!(d.portal.starts(), 1);
    assert!(d.c.types().is_empty(), "a refused text is not on the clipboard");
}

/// A portal that fails is an error that says what failed, in the answer and
/// in the log, and the next paste tries again.
#[test]
fn says_why_the_portal_fails() {
    for (ways, want) in [
        (Ways { no_session: true, ..TWO }, "CreateSession returned no session"),
        (Ways { code: 2, ..TWO }, "Start ended with code 2"),
        (Ways { no_ei: true, ..TWO }, "ConnectToEIS: no ei here"),
    ] {
        let d = desktop(ways);
        let (a, mut w) = d.agent();
        for seq in 1..3 {
            let m = paste(&mut w, seq, "x");
            assert_ne!(m.h["refused"], true, "{:?}", m.h);
            assert_eq!(m.error(), "the desktop target could not paste");
            assert!(m.s("detail").contains(want), "{:?}", m.h);
        }
        let tries = || a.log().matches("cbb: the RemoteDesktop portal: ").count();
        until("the second paste tries again", || (tries() == 2).then_some(()));
        let log = a.log();
        assert!(log.contains(want), "{log}");
    }
}

/// A compositor that hands out a connection and no keyboard is given up.
#[test]
fn gives_up_a_session_without_a_keyboard() {
    let d = desktop(Ways { no_keyboard: true, ..TWO });
    let (a, mut w) = d.agent();
    assert!(paste(&mut w, 1, "x").h["error"].is_string());
    a.says("cbb: the RemoteDesktop portal: ei: the server gave no keyboard\n");
    assert!(paste(&mut w, 2, "x").h["error"].is_string());
    until("a new session", || (d.portal.starts() == 2).then_some(()));
}

/// A portal without ei (version 1), or without a bus: no paste target.
#[test]
fn is_no_target_without_ei() {
    let d = desktop(Ways { version: 1, ..TWO });
    let (_a, mut w) = d.agent();
    assert_eq!(w.first.h["inject"], Value::Null);
    let m = paste(&mut w, 1, "x");
    assert!(m.h["refused"] == true, "{:?}", m.h);
    let mut s = Session::new();
    let _c = Compositor::start(&mut s, &[EXT]);
    let _a = s.agent();
    assert_eq!(s.service.watch(0).first.h["inject"], Value::Null);
}

/// The clipboard goes on without the portal: both ways, and as no target.
fn goes_on_without(a: &Agent, w: &mut Conn, c: &Compositor) {
    assert_eq!(w.first.h["inject"], Value::Null, "{:?}", w.first.h);
    c.copy(&[("text/plain;charset=utf-8", b"from here")]);
    assert_eq!(w.expect("copied").payload, b"from here");
    w.send(&json!({"op": "write", "seq": 1}), b"from the group");
    until("the group's text", || (c.get(false, "text/plain;charset=utf-8")? == b"from the group").then_some(()));
    assert!(!a.log().contains("remote paste works now"), "{}", a.log());
}

/// The same agent links again once the portal is there, as a target that
/// takes a paste, and leaves the clipboard as it is. It does so at once, and
/// not as after a service that went: that is logged, and waits.
fn then_pastes(a: &Agent, s: &Session, mut old: Conn, c: &Compositor) {
    let mut w = s.service.watch(1);
    assert_eq!(w.first.s("inject"), "desktop");
    assert_eq!(w.first.payload, b"from the group", "{:?}", w.first.h);
    assert!(old.read().is_none(), "the connection without a target stays");
    assert_eq!(paste(&mut w, 2, "pasted").h, json!({"op": "injected", "seq": 2}));
    c.field_holds("pasted");
    until("what was there before", || (c.get(false, "text/plain;charset=utf-8")? == b"from the group").then_some(()));
    // Now the service does go, and the log has come this far.
    const WENT: &str = "the service connection ended: ";
    w.close();
    a.says(WENT);
    s.service.watch(1);
    assert_eq!(a.log().matches(WENT).count(), 1, "the first time was for the portal:\n{}", a.log());
}

/// The desktop starts the portal beside the agent, and it may be the slower
/// one: a paste goes in once it is there, without another agent.
#[test]
fn finds_a_portal_that_starts_after_it() {
    let mut s = Session::new();
    let _bus = bus::start(&mut s);
    let c = Compositor::start(&mut s, &[EXT]);
    let a = s.agent();
    let mut w = s.service.watch(0);
    goes_on_without(&a, &mut w, &c);
    a.says("cbb: no remote paste here yet: the RemoteDesktop portal: ");
    let keys = c.clone();
    let _portal = Portal::start(&s, TWO, move |code, down| keys.key(code, down));
    then_pastes(&a, &s, w, &c);
    a.says("cbb: the RemoteDesktop portal is there; remote paste works now\n");
}

/// A portal that is asked and takes its time holds up no clipboard.
#[test]
fn waits_for_no_slow_portal() {
    let d = desktop(Ways { late: true, ..TWO });
    let (a, mut w) = d.agent();
    goes_on_without(&a, &mut w, &d.c);
    d.portal.ready();
    then_pastes(&a, &d.s, w, &d.c);
}

/// A portal that failed to answer is asked again, also when nothing tells
/// that it is better now; the log says each reason once.
#[test]
fn asks_a_portal_that_failed_again() {
    let d = desktop(Ways { failures: 2, ..TWO });
    let (a, mut w) = d.agent();
    goes_on_without(&a, &mut w, &d.c);
    then_pastes(&a, &d.s, w, &d.c);
    let log = a.log();
    assert_eq!(log.matches("no remote paste here yet: ").count(), 1, "{log}");
    assert!(log.contains("not ready"), "{log}");
}

/// A locked session takes no paste through the portal either, and asks
/// its user nothing.
#[test]
fn refuses_while_the_session_is_locked() {
    let d = desktop(TWO);
    d.s.locked(Some("yes"));
    let (_a, mut w) = d.agent();
    assert_eq!(paste(&mut w, 1, "x").s("why"), "locked");
    assert_eq!(d.portal.starts(), 0);
}

/// On a desktop like GNOME's the clipboard goes through XWayland, and the
/// keys through the portal.
#[test]
fn pastes_through_xwayland_and_the_portal() {
    let mut s = Session::new();
    let _bus = bus::start(&mut s);
    let _x = x11::start(&mut s);
    let _c = Compositor::start(&mut s, &[]);
    x11::bridge(&s, Duration::ZERO);
    let keys = x11::Keys::new(&s);
    let _portal = Portal::start(&s, TWO, move |code, down| keys.key(code, down));
    let a = s.agent();
    a.says("cbb: linked the clipboard through X11 through XWayland\n");
    let mut w = s.service.watch(0);
    assert_eq!(w.first.s("inject"), "desktop");
    let field = x11::Field::new(&s);
    w.send(&json!({"op": "write", "seq": 1}), b"there before");
    x11::Client::new(&s).holds("there before");
    assert_eq!(paste(&mut w, 1, "through the portal").h, json!({"op": "injected", "seq": 1}));
    field.holds("through the portal");
    x11::Client::new(&s).holds("there before");
}

/// What the compositor reads of a paste for itself is no program that took
/// it: a slow one still gets the pasted text, not what was there before.
#[test]
fn waits_for_a_slow_program_beside_the_compositor() {
    let mut s = Session::new();
    let _bus = bus::start(&mut s);
    let _x = x11::start(&mut s);
    let _c = Compositor::start(&mut s, &[]);
    x11::bridge(&s, Duration::from_millis(300));
    let keys = x11::Keys::new(&s);
    let _portal = Portal::start(&s, TWO, move |code, down| keys.key(code, down));
    let a = s.agent();
    a.says("cbb: linked the clipboard through X11 through XWayland\n");
    let mut w = s.service.watch(0);
    let field = x11::Field::slow(&s, Duration::from_millis(1200));
    w.send(&json!({"op": "write", "seq": 1}), b"there before");
    x11::Client::new(&s).holds("there before");
    assert_eq!(paste(&mut w, 1, "pasted").h, json!({"op": "injected", "seq": 1}));
    field.holds("pasted");
    x11::Client::new(&s).holds("there before");
    // Just after another write, the compositor has yet to read both.
    w.send(&json!({"op": "write", "seq": 2}), b"there now");
    assert_eq!(paste(&mut w, 2, ", again").h, json!({"op": "injected", "seq": 2}));
    field.holds("pasted, again");
    x11::Client::new(&s).holds("there now");
}

/// The keys helper that the test plays: it writes down what it is asked,
/// and answers as answers say, each for one request.
fn keys_helper(s: &mut Session, c: &Compositor, answers: &[&str]) -> Arc<Mutex<Vec<String>>> {
    let socket = s.dir.join("keys");
    s.set("CBB_TEST_KEYS_SOCKET", &socket.display().to_string());
    let listener = UnixListener::bind(&socket).unwrap();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (all, c) = (asked.clone(), c.clone());
    let answers: Vec<String> = answers.iter().map(|a| (*a).into()).collect();
    std::thread::spawn(move || {
        for answer in answers {
            let Ok((mut stream, _)) = listener.accept() else { return };
            let mut line = String::new();
            BufReader::new(stream.try_clone().unwrap()).read_line(&mut line).unwrap();
            let line = line.trim_end_matches('\n').to_string();
            if answer == "ok" {
                let codes: &[_] = if line.starts_with("enter ") { &[28] } else { &[42, 110] };
                codes.iter().for_each(|k| c.key(*k, true));
                codes.iter().rev().for_each(|k| c.key(*k, false));
            }
            all.lock().unwrap().push(line);
            let _ = stream.write_all(answer.as_bytes()); // with its newline, or cut short
            let _ = stream.write_all(if answer.is_empty() { b"" } else { b"\n" });
        }
    });
    asked
}

/// Where the computer has the keys helper, it presses the keys, with the
/// grant that the service gave for this paste; the portal is not asked.
#[test]
fn pastes_through_the_keys_helper() {
    let mut d = desktop(TWO);
    let asked = keys_helper(
        &mut d.s,
        &d.c,
        &["ok", "ok", "ok", "refused the session is locked", "error uinput: no such device", "", "what?"],
    );
    let (_a, mut w) = d.agent();
    assert_eq!(w.first.s("inject"), "desktop");
    let h = |seq: u64| json!({"seq": seq, "method": "paste", "keys": format!("grant-{seq}")});
    assert_eq!(w.inject(h(1), "one").h, json!({"op": "injected", "seq": 1}));
    d.c.field_holds("one");
    d.s.consent(true, false);
    let mut enter = h(2);
    enter["enter"] = true.into();
    w.inject(enter, " two");
    d.c.field_holds("one two\n");
    assert_eq!(*asked.lock().unwrap(), ["paste grant-1", "paste grant-2", "enter grant-2"]);
    let m = w.inject(h(3), "x");
    assert_eq!((&m.h["refused"], m.error()), (&json!(true), "the session is locked"));
    for (seq, want) in [
        (4, "the keys helper: uinput: no such device"),
        (5, "the keys helper did not answer"),
        (6, "the keys helper answered \"what?"),
    ] {
        let m = w.inject(h(seq), "x");
        assert_ne!(m.h["refused"], true, "{:?}", m.h);
        assert!(m.s("detail").contains(want), "{:?}", m.h);
    }
    let m = w.inject(json!({"seq": 7, "method": "type"}), "x");
    assert!(m.h["refused"] == true && m.error().contains("send it as a paste"), "{:?}", m.h);
    assert_eq!(d.portal.starts(), 0);
    d.c.field_holds("one two\n");
}

/// A virtual keyboard of the compositor comes before the keys helper.
#[test]
fn needs_no_helper_with_a_virtual_keyboard() {
    let mut s = Session::new();
    let c = Compositor::start(&mut s, &[EXT, KEYS]);
    let asked = keys_helper(&mut s, &c, &["refused"]);
    let _a = s.agent();
    let mut w = s.service.watch(0);
    w.inject(json!({"seq": 1, "method": "type", "keys": "grant"}), "typed");
    c.field_holds("typed");
    assert!(asked.lock().unwrap().is_empty());
}

fn give_files(s: &Session, w: &mut Conn, seq: u64, names: &[&str]) {
    w.send(&json!({"op": "write", "seq": seq, "kind": "media"}), names.join("\n").as_bytes());
    let parts: Vec<_> = names.iter().map(|n| (json!({"path": n, "size": 2}), &b"hi"[..])).collect();
    s.service.next("paste_media").give(&names.join("\n"), &parts);
}

/// Written files are offered to Flatpak apps too: a transfer for the files
/// on the clipboard, which ends when the clipboard changes.
#[test]
fn offers_files_to_flatpak_apps() {
    const KEY: &str = "application/vnd.portal.filetransfer";
    for wayland in [true, false] {
        let mut s = Session::new();
        let _bus = bus::start(&mut s);
        let (c, _x) = match wayland {
            true => (Some(Compositor::start(&mut s, &[EXT])), None),
            false => (None, Some(x11::start(&mut s))),
        };
        let transfers = Transfers::start(&s, 0);
        let _a = s.agent();
        let mut w = s.service.watch(0);
        let key = || match &c {
            Some(c) => c.types().contains(&KEY.to_string()).then(|| c.get(false, KEY)).flatten(),
            None => x11::Client::new(&s).get("CLIPBOARD", KEY),
        };
        give_files(&s, &mut w, 1, &["a", "b"]);
        until("the first transfer's key", || (key()? == b"transfer-1").then_some(()));
        let live = transfers.live();
        assert_eq!(live.len(), 1);
        let (_, files) = &live[0];
        assert_eq!(files.len(), 2, "{files:?}");
        assert!(files[0].ends_with("/a") && files[1].ends_with("/b"), "{files:?}");
        give_files(&s, &mut w, 2, &["c"]);
        until("the second transfer's key", || (key()? == b"transfer-2").then_some(()));
        let live = transfers.live();
        assert_eq!((live.len(), &live[0].0[..]), (1, "transfer-2"), "the first one ended");
        w.send(&json!({"op": "write", "seq": 3}), b"a text");
        until("no transfer", || transfers.live().is_empty().then_some(()));
        // The transfer stops before the text takes the files' place.
        until("no key of a transfer", || key().is_none().then_some(()));
    }
}

/// A portal that takes no files costs only the Flatpak apps: the files are
/// on the clipboard, the log says why, and the started transfer is stopped.
#[test]
fn files_go_on_without_the_portal() {
    let mut s = Session::new();
    let _bus = bus::start(&mut s);
    let c = Compositor::start(&mut s, &[EXT]);
    let transfers = Transfers::start(&s, usize::MAX);
    let a = s.agent();
    let mut w = s.service.watch(0);
    for (seq, name) in [(1, "a"), (2, "b")] {
        give_files(&s, &mut w, seq, &[name]);
        until("the files on the clipboard", || {
            let list = c.types().contains(&"text/uri-list".into()).then(|| c.get(false, "text/uri-list")).flatten()?;
            list.ends_with(format!("/{name}\r\n").as_bytes()).then_some(())
        });
        assert!(!c.types().contains(&"application/vnd.portal.filetransfer".into()));
    }
    a.says("cbb: the FileTransfer portal: AddFiles: no files here");
    a.says("; Flatpak apps cannot paste the files\n");
    assert!(transfers.live().is_empty());
}

/// A portal that failed once gets the next files; one that is not there is
/// not asked again.
#[test]
fn offers_the_next_files_after_a_failure() {
    const KEY: &str = "application/vnd.portal.filetransfer";
    for failures in [Some(1), None] {
        let mut s = Session::new();
        let _bus = bus::start(&mut s);
        let c = Compositor::start(&mut s, &[EXT]);
        let transfers = failures.map(|n| Transfers::start(&s, n));
        let a = s.agent();
        let mut w = s.service.watch(0);
        for (seq, name) in [(1, "a"), (2, "b")] {
            give_files(&s, &mut w, seq, &[name]);
            until("the files on the clipboard", || {
                let list =
                    c.types().contains(&"text/uri-list".into()).then(|| c.get(false, "text/uri-list")).flatten()?;
                list.ends_with(format!("/{name}\r\n").as_bytes()).then_some(())
            });
            assert_eq!(c.types().contains(&KEY.into()), transfers.is_some() && seq == 2, "the files {name}");
        }
        a.says("cbb: the FileTransfer portal: ");
        assert_eq!(a.log().matches("cbb: the FileTransfer portal: ").count(), 1, "{}", a.log());
        if let Some(t) = transfers {
            assert_eq!(t.live().len(), 1, "{:?}", t.live());
        }
    }
}
