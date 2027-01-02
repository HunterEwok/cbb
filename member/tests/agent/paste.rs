// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste and the quick actions in a session (docs/design.md,
//! "Remote paste" and "Quick actions"), here on X11, into a window that
//! takes keys and pastes as a text field does.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::common::Msg;
use crate::link::{link, linked};
use crate::service::Conn;
use crate::session::until;
use crate::x11::{self, Client, Field, Offer, SECRET, keyboard};

/// A paste went in: the answer says nothing but which one it was.
#[track_caller]
fn went_in(m: &Msg) {
    assert_eq!(m.h, json!({"op": "injected", "seq": m.h["seq"]}));
}

/// A paste was refused for a reason with these words, and the catalogue's
/// word why, or none.
#[track_caller]
fn refused(m: &Msg, why: &str, words: &str) {
    assert!(m.h["refused"] == true && m.error().contains(words) && m.s("why") == why, "{why}, {words}: {:?}", m.h);
}

/// A text is pasted into the window with the focus, and the clipboard has
/// what it had again, unless it is a secret.
#[test]
fn pastes_into_the_focused_window() {
    let (s, _x, _a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    w.send(&json!({"op": "write", "seq": 1}), b"there before");
    c.holds("there before");
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "pasted \u{e9} \u{3b1}\u{20ac} line\ntwo, "));
    f.holds("pasted \u{e9} \u{3b1}\u{20ac} line\ntwo, ");
    c.holds("there before");
    went_in(&w.inject(json!({"seq": 2, "method": "paste", "kind": "secret"}), "a secret"));
    f.holds("pasted \u{e9} \u{3b1}\u{20ac} line\ntwo, a secret");
    c.holds("there before");
    let pastes = f.pastes.lock().unwrap().clone();
    let hidden: Vec<bool> = pastes.iter().map(|t| t.contains(&SECRET.to_string())).collect();
    assert_eq!(hidden, [false, true], "the hint for password managers goes with the secret alone");
    // Terminals paste from the other selection.
    let t = Field::of(&s, ("xterm", "XTerm"), "PRIMARY");
    went_in(&w.inject(json!({"seq": 3, "method": "paste"}), "in a terminal"));
    t.holds("in a terminal");
}

/// A clipboard that was empty is empty again, and a secret that was there
/// is a secret again.
#[test]
fn gives_the_clipboard_back() {
    let (s, _x, _a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "one "));
    f.holds("one ");
    c.holds_nothing();
    let _own = Offer::of(&[("UTF8_STRING", b"hunter2"), (SECRET, b"secret")]).own(&s);
    w.expect("clipboard");
    went_in(&w.inject(json!({"seq": 2, "method": "paste"}), "two"));
    f.holds("one two");
    c.holds("hunter2");
    assert!(c.targets("CLIPBOARD").contains(&SECRET.to_string()), "the secret lost its mark");
}

/// Whatever the clipboard held is there again after a paste: an image, a
/// formatted text, files.
#[test]
fn gives_back_more_than_a_text() {
    let (s, _x, _a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    std::fs::write(s.dir.join("a b"), b"hi").unwrap();
    let uri = format!("file://{}/a%20b\r\n", s.dir.display());
    let photo = crate::media::noise(700_000);
    let mut pasted = String::new();
    for (i, types) in [
        vec![("image/png", &photo[..])],
        vec![("image/jpeg", b"jpeg")],
        vec![("text/html", b"<b>x</b>"), ("UTF8_STRING", b"x")],
        vec![("text/uri-list", uri.as_bytes())],
    ]
    .iter()
    .enumerate()
    {
        let _own = Offer { pieces: 100_000, ..Offer::of(types) }.own(&s);
        s.service.next("copied_media").take();
        let text = format!("paste {i} ");
        went_in(&w.inject(json!({"seq": i + 1, "method": "paste"}), &text));
        pasted += &text;
        f.holds(&pasted);
        for (typ, data) in types {
            until(&format!("{typ} is back"), || (c.get("CLIPBOARD", typ).as_deref() == Some(*data)).then_some(()));
        }
        if types.len() == 1 {
            let text = c.get("CLIPBOARD", "UTF8_STRING");
            assert!(
                text.as_deref() != Some(b"") && text.as_deref() != Some(format!("paste {i} ").as_bytes()),
                "{text:?}"
            );
        }
    }
    assert!(s.service.next_within("copied_media", Duration::from_millis(300)).is_none(), "the way back is no copy");
}

/// What cannot be had back leaves the pasted text, and the log says why;
/// a secret goes all the same.
#[test]
fn says_what_it_cannot_give_back() {
    let (s, _x, a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    let refuses = || Offer { refuses: vec!["image/png".into()], ..Offer::default() }.own(&s);
    let asked = refuses();
    while asked.recv().unwrap() != "image/png" {}
    let before = a.log();
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "a text "));
    f.holds("a text ");
    c.holds("a text ");
    until("the log says why the clipboard is not as it was", || (a.log() != before).then_some(()));
    let asked = refuses();
    while asked.recv().unwrap() != "image/png" {}
    went_in(&w.inject(json!({"seq": 2, "method": "paste", "kind": "secret"}), "a secret"));
    f.holds("a text a secret");
    c.holds_nothing();
}

/// What the person copies while a paste goes in stays on the clipboard.
#[test]
fn leaves_what_the_person_copied_meanwhile() {
    let (s, _x, _a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    w.send(&json!({"op": "write", "seq": 1}), b"there before");
    c.holds("there before");
    w.send(&json!({"op": "inject", "seq": 1, "method": "paste"}), b"pasted");
    f.holds("pasted");
    let _own = Offer::text("copied meanwhile").own(&s);
    let (mut injected, mut copied) = (false, false);
    while !(injected && copied) {
        let m = w.read().unwrap();
        match m.s("op") {
            "injected" => injected = true,
            "copied" => copied = m.payload == b"copied meanwhile",
            _ => panic!("{:?}", m.h),
        }
    }
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"copied meanwhile");
}

/// A text that is asked to be typed is typed key by key, whatever its
/// characters, and the keyboard is then as it was; the clipboard has
/// nothing to do with it.
#[test]
fn types_key_by_key() {
    let (s, _x, _a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    let before = keyboard(&s);
    let text = "typed Text: \u{e9} \u{3b1}\u{3b2}\u{3b3}\u{20ac}\u{1f600} & ~|\ttab";
    went_in(&w.inject(json!({"seq": 1, "method": "type"}), text));
    f.holds(text);
    assert_eq!(c.owner("CLIPBOARD"), 0);
    until("the keyboard is as it was", || (keyboard(&s) == before).then_some(()));
    // More characters than the keyboard has keys to spare.
    let many: String = (0..400).map(|i| char::from_u32(0x4e00 + i).unwrap()).collect();
    went_in(&w.inject(json!({"seq": 2, "method": "type"}), &many));
    f.holds(&format!("{text}{many}"));
    until("the keyboard is as it was", || (keyboard(&s) == before).then_some(()));
}

/// A window that shows another computer gets keys: a paste would reach only
/// its own clipboard. A long text, and one with lines that the user did not
/// allow to press Enter, are pasted there too.
#[test]
fn types_into_a_remote_screen() {
    let (s, _x, _a, mut w) = linked();
    let f = Field::of(&s, ("remmina", "Org.Remmina.Remmina"), "CLIPBOARD");
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "typed "));
    f.holds("typed ");
    assert!(f.pastes.lock().unwrap().is_empty());
    went_in(&w.inject(json!({"seq": 2, "method": "paste"}), "two\nlines "));
    f.holds("typed two\nlines ");
    assert_eq!(f.pastes.lock().unwrap().len(), 1);
    let long = "x".repeat(4097);
    went_in(&w.inject(json!({"seq": 3, "method": "paste"}), &long));
    f.holds(&format!("typed two\nlines {long}"));
    assert_eq!(f.pastes.lock().unwrap().len(), 2);
    s.consent(true, false);
    went_in(&w.inject(json!({"seq": 4, "method": "paste"}), "\nEnter"));
    f.holds(&format!("typed two\nlines {long}\nEnter"));
    assert_eq!(f.pastes.lock().unwrap().len(), 2);
}

/// Enter is pressed only when the session's own user allowed it, whatever
/// the service says; so is a typed line break, which is Return.
#[test]
fn presses_enter_only_with_the_users_consent() {
    let (s, _x, _a, mut w) = linked();
    let f = Field::new(&s);
    let words = "presses Enter only when its user allowed it";
    let asks = [
        (json!({"method": "paste", "enter": true}), "a"),
        (json!({"method": "type", "enter": true}), "a"),
        (json!({"method": "type"}), "a\nb"),
        (json!({"method": "type"}), "a\rb"),
    ];
    let ask = |w: &mut Conn, i: usize| {
        let (mut h, text) = asks[i].clone();
        h["seq"] = json!(i + 1);
        w.inject(h, text)
    };
    for i in 0..asks.len() {
        refused(&ask(&mut w, i), "enter_off", words);
    }
    s.consent(false, true);
    refused(&ask(&mut w, 0), "enter_off", words);
    // A consent that cannot be read is none.
    s.setting("paste-consent.json", "{");
    for i in 0..asks.len() {
        refused(&ask(&mut w, i), "", "cannot read its user's consent");
    }
    refused(&w.inject(json!({"seq": 9, "method": "paste"}), "x"), "", "cannot read its user's consent");
    assert_eq!(f.text(), "");
    s.consent(true, false);
    for i in 0..3 {
        went_in(&ask(&mut w, i));
    }
    f.holds("a\na\na\nb");
    // No Enter that nobody asked for.
    went_in(&w.inject(json!({"seq": 9, "method": "paste"}), "."));
    f.holds("a\na\na\nb.");
}

/// A locked session takes no paste; nor does one of which nothing tells
/// whether it is locked, unless its own user and the service both allow
/// that.
#[test]
fn refuses_while_the_session_is_locked() {
    let (s, _x, _a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    let paste = json!({"seq": 1, "method": "paste"});
    let unchecked = json!({"seq": 2, "method": "paste", "no_lock_check": true});
    s.consent(false, true);
    s.locked(Some("yes"));
    refused(&w.inject(paste.clone(), "x"), "locked", "the session is locked");
    refused(&w.inject(unchecked.clone(), "x"), "locked", "the session is locked");
    for hint in [Some(""), None] {
        s.locked(hint);
        refused(&w.inject(paste.clone(), "x"), "", "cannot tell whether its session is locked");
        s.consent(true, false);
        refused(&w.inject(unchecked.clone(), "x"), "", "cannot tell whether its session is locked");
        s.consent(false, true);
        went_in(&w.inject(unchecked.clone(), "allowed "));
        s.locked(Some("no"));
    }
    f.holds("allowed allowed ");
    assert!(s.logind_asked().starts_with("show-session auto -p LockedHint\n"), "{}", s.logind_asked());
    // The X server's own screen saver counts as a lock.
    c.screen_saver(true);
    refused(&w.inject(unchecked, "x"), "locked", "the screen saver is on");
    refused(&w.inject(json!({"seq": 3, "method": "paste", "kind": "media"}), "01"), "locked", "the screen saver is on");
    c.screen_saver(false);
    went_in(&w.inject(paste, "after it"));
    f.holds("allowed allowed after it");
}

/// A screen locker that runs is a locked screen, also where logind says that
/// the session is not locked: many lockers tell logind nothing.
#[test]
fn refuses_while_a_screen_locker_runs() {
    use std::process::Stdio;
    let mut s = crate::session::Session::alone();
    let _x = x11::start(&mut s);
    let (_a, mut w) = link(&s);
    let f = Field::new(&s);
    // A copy of the shell: a script goes by its interpreter's name on FreeBSD.
    let at = s.dir.join("bin/swaylock");
    std::fs::copy("/bin/sh", &at).unwrap();
    // Through a shell: the file may still be open for writing in a process
    // that another test starts, and then does not run at once.
    let run = format!("until exec '{}' -c 'echo locked; read unlock'; do sleep 0.01; done", at.display());
    let mut c = s.command("/bin/sh").args(["-c", &run]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    std::io::Read::read_exact(c.stdout.as_mut().unwrap(), &mut [0; 7]).unwrap();
    let paste = json!({"seq": 1, "method": "paste", "no_lock_check": true});
    s.consent(false, true);
    refused(&w.inject(paste.clone(), "x"), "locked", "the screen is locked (swaylock runs)");
    s.locked(None);
    refused(&w.inject(paste.clone(), "x"), "locked", "the screen is locked (swaylock runs)");
    drop(c.stdin.take());
    c.wait().unwrap();
    went_in(&w.inject(paste, "unlocked"));
    f.holds("unlocked");
}

/// The lock is asked of the session that the agent runs in, when it has one.
#[test]
fn asks_about_its_own_session() {
    let mut s = crate::session::Session::new();
    let _x = x11::start(&mut s);
    s.set("XDG_SESSION_ID", "c7");
    let (_a, mut w) = link(&s);
    let _f = Field::new(&s);
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "x"));
    assert!(s.logind_asked().starts_with("show-session c7 "), "{}", s.logind_asked());
}

/// A way of putting a text in that the desktop does not know is refused,
/// and the next one goes in.
#[test]
fn refuses_an_unknown_way() {
    let (s, _x, _a, mut w) = linked();
    let f = Field::new(&s);
    refused(&w.inject(json!({"seq": 1, "method": "speak"}), "x"), "", "not \"speak\"");
    went_in(&w.inject(json!({"seq": 2, "method": "paste"}), "y"));
    f.holds("y");
}

/// Images and files are pasted from a copy that the paste names: on the
/// clipboard first, then the keys; they stay there for the next paste.
#[test]
fn pastes_images_and_files() {
    let (s, _x, _a, mut w) = linked();
    let (c, f) = (Client::new(&s), Field::new(&s));
    let mut media = |h: Value, id: &str, part: Value, data: &[u8]| {
        let mut req = h;
        req["op"] = json!("inject");
        req["kind"] = json!("media");
        w.send(&req, id.as_bytes());
        let mut from = s.service.next("paste_media");
        assert_eq!(from.first.s("value"), id, "the copy that the paste names");
        from.give("", &[(part, data)]);
        w.expect("injected")
    };
    went_in(&media(json!({"seq": 1, "method": "paste"}), "01ab", json!({"type": "image/png", "size": 3}), b"png"));
    until("the paste", || (f.pastes.lock().unwrap().len() == 1).then_some(()));
    assert!(f.pastes.lock().unwrap()[0].contains(&"image/png".to_string()));
    assert_eq!(c.get("CLIPBOARD", "image/png").unwrap(), b"png");
    went_in(&media(json!({"seq": 2, "method": "paste"}), "02cd", json!({"path": "a.txt", "size": 2}), b"hi"));
    until("the second paste", || (f.pastes.lock().unwrap().len() == 2).then_some(()));
    assert!(f.pastes.lock().unwrap()[1].contains(&"text/uri-list".to_string()));
    // Enter needs the consent here too; without it nothing is fetched.
    w.send(&json!({"op": "inject", "seq": 3, "kind": "media", "method": "paste", "enter": true}), b"03");
    refused(&w.expect("injected"), "enter_off", "presses Enter only when its user allowed it");
    assert!(s.service.next_within("paste_media", Duration::ZERO).is_none());
    // A copy that cannot be had presses no key.
    w.send(&json!({"op": "inject", "seq": 4, "kind": "media", "method": "paste"}), b"04");
    s.service.next("paste_media").answer(json!({"error": "no such copy", "done": true}), b"");
    let m = w.expect("injected");
    assert_eq!(m.error(), "the desktop target could not paste the images or files", "{:?}", m.h);
    assert!(m.h["refused"] != true && m.s("detail").contains("no such copy"), "{:?}", m.h);
    assert_eq!(f.pastes.lock().unwrap().len(), 2);
}

/// The agent runs a person's own command, and only the one that the person
/// set as that user; presets are the service's work on Linux.
#[test]
fn runs_only_the_users_own_commands() {
    let (s, _x, a, mut w) = linked();
    let out = s.dir.join("ran");
    let touch = json!(["touch", out.display().to_string()]);
    let mut act = |name: &str, command: &Value| {
        let mut h = json!({"op": "act", "seq": 5, "name": name});
        if !command.is_null() {
            h["command"] = command.clone();
        }
        w.send(&h, b"");
        let m = w.expect("acted");
        assert_eq!(m.h["seq"], 5);
        m
    };
    refused(&act("lights", &touch), "", "runs only the commands its user set");
    s.setting("own-actions.json", &json!({"lights": touch, "fails": ["false"], "none": []}).to_string());
    refused(&act("other", &touch), "", "runs only the commands its user set");
    refused(&act("lights", &json!(["touch", "/elsewhere"])), "", "runs only the commands its user set");
    refused(&act("lights", &json!(["touch"])), "", "runs only the commands its user set");
    refused(&act("lock", &Value::Null), "", "runs no presets");
    assert!(!out.exists());
    assert_eq!(act("lights", &touch).h, json!({"op": "acted", "seq": 5}));
    assert!(out.exists());
    let m = act("fails", &json!(["false"]));
    assert_eq!((m.error(), m.h["refused"].clone()), ("the session could not run fails", Value::Null), "{:?}", m.h);
    assert_ne!(m.s("detail"), "", "the answer keeps the cause");
    a.says("cbb: the action fails failed: ");
    s.setting("own-actions.json", "not JSON");
    refused(&act("lights", &touch), "", "cannot read its user's own commands");
}

/// A program that is slow to take a paste gets the pasted text, not what the
/// clipboard held before, which comes back after that.
#[test]
fn waits_for_a_slow_program() {
    let (s, _x, a, mut w) = linked();
    let c = Client::new(&s);
    w.send(&json!({"op": "write", "seq": 1}), b"there before");
    c.holds("there before");
    let f = Field::slow(&s, Duration::from_millis(1200));
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "pasted"));
    f.holds("pasted");
    c.holds("there before");
    assert!(!a.log().contains("nothing took"), "{}", a.log());
}

/// Where no program takes a paste, the clipboard comes back after a few
/// seconds, and the log says so; a copy of the user ends the wait, and stays.
#[test]
fn waits_no_longer_than_a_few_seconds() {
    let (s, _x, a, mut w) = linked();
    let c = Client::new(&s);
    w.send(&json!({"op": "write", "seq": 1}), b"there before");
    c.holds("there before");
    let from = Instant::now();
    went_in(&w.inject(json!({"seq": 1, "method": "paste"}), "pasted"));
    let took = from.elapsed();
    assert!(took >= Duration::from_secs(3) && took < Duration::from_secs(6), "{took:?}");
    a.says("cbb: nothing took a pasted text within 3s\n");
    c.holds("there before");
    w.send(&json!({"op": "inject", "seq": 2, "method": "paste"}), b"pasted");
    until("the text is there", || c.targets("CLIPBOARD").contains(&"UTF8_STRING".into()).then_some(()));
    std::thread::sleep(Duration::from_millis(800));
    let _copy = Offer::text("copied meanwhile").own(&s);
    // The agent tells of the copy and of the paste, in either order.
    let mut told = [w.read().unwrap(), w.read().unwrap()];
    told.sort_by(|a, b| a.s("op").cmp(b.s("op")));
    assert_eq!(told[0].s("op"), "copied");
    went_in(&told[1]);
    c.holds("copied meanwhile");
    assert_eq!(a.log().matches("nothing took a pasted text").count(), 1, "{}", a.log());
}

/// A paste waits for its keys no longer than it takes: the answer comes
/// once the text is in and the clipboard back. Where nothing reads the
/// clipboard by itself, only the first paste waits for that.
#[test]
fn answers_soon() {
    let (s, _x, _a, mut w) = linked();
    let _f = Field::new(&s);
    let mut paste = |seq: u64| {
        let from = Instant::now();
        went_in(&w.inject(json!({"seq": seq, "method": "paste"}), "x"));
        from.elapsed()
    };
    let first = paste(1);
    assert!(first > Duration::from_millis(1000) && first < Duration::from_secs(5), "{first:?}");
    // The best of a few, as a busy computer may hold one up.
    let next = (2..7).map(paste).min().unwrap();
    assert!(next > Duration::from_millis(500) && next < Duration::from_millis(1000), "{next:?}");
}
