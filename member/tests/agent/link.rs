// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The link between the clipboard of a session and the service: what the
//! agent says of itself and of each copy, what it writes, how a secret
//! leaves the clipboard, and how the link comes back. The clipboard here is
//! an X11 session's.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::service::Conn;
use crate::session::{Agent, Server, Session};
use crate::x11::{self, Client, Offer, SECRET};

/// A session on an X server of its own, with its agent linked.
pub fn linked() -> (Session, Server, Agent, Conn) {
    let mut s = Session::new();
    let x = x11::start(&mut s);
    let (a, w) = link(&s);
    (s, x, a, w)
}

/// Starts the agent of a session on an X server.
pub fn link(s: &Session) -> (Agent, Conn) {
    let a = s.agent();
    a.says("cbb: linked the clipboard through X11\n");
    let w = s.service.watch(0);
    (a, w)
}

/// The write of a text, as the service sends it.
fn write(w: &mut Conn, seq: u64, text: &str) {
    w.send(&json!({"op": "write", "seq": seq}), text.as_bytes());
}

/// The write of a secret that may stay for ttl.
fn write_secret(w: &mut Conn, seq: u64, text: &str, ttl: Duration) {
    let ttl = ttl.as_millis() as u64;
    w.send(&json!({"op": "write", "seq": seq, "kind": "secret", "ttl_ms": ttl}), text.as_bytes());
}

/// The agent's next message about a copy, without its payload's length.
fn told(w: &mut Conn) -> (Value, Vec<u8>) {
    let mut m = w.read().expect("a message about a copy");
    m.h.as_object_mut().unwrap().remove("len");
    (m.h, m.payload)
}

/// The watch request says what the session can do, and nothing of an empty
/// clipboard.
#[test]
fn says_what_the_session_can_do() {
    let (_s, _x, _a, w) = linked();
    assert_eq!(
        w.first.h,
        json!({"op": "watch", "inject": "desktop", "act": true, "images": true, "files": true, "html": true})
    );
    assert_eq!(w.first.payload, b"");
}

/// What the clipboard held before the agent came goes with the watch
/// request, which is no copy: a text, a secret as one, and no image, which
/// the group did not ask for.
#[test]
fn says_what_the_clipboard_holds_at_the_start() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    let first = |offer: Offer| {
        let _own = offer.own(&s);
        let (_a, w) = link(&s);
        (w.first.h["kind"].clone(), w.first.h["via"].clone(), w.first.payload)
    };
    assert_eq!(first(Offer::text("before")), (json!("text"), json!("copy"), b"before".to_vec()));
    let secret = Offer::of(&[("UTF8_STRING", b"hunter2"), (SECRET, b"secret")]);
    assert_eq!(first(secret), (json!("secret"), json!("copy"), b"hunter2".to_vec()));
    assert_eq!(first(Offer::of(&[("image/png", b"png")])), (Value::Null, Value::Null, Vec::new()));
}

/// Another program's copy goes to the service with the last write that the
/// clipboard had; a marked secret only as what the clipboard holds.
#[test]
fn reports_each_copy() {
    let (s, _x, _a, mut w) = linked();
    let _one = Offer::text("copied there").own(&s);
    assert_eq!(told(&mut w), (json!({"op": "copied", "kind": "text", "via": "copy"}), b"copied there".to_vec()));
    write(&mut w, 7, "from the group");
    Client::new(&s).holds("from the group");
    w.settled();
    let _two = Offer::text("\u{43f}\u{440}\u{438}\n\u{1f600}").own(&s);
    assert_eq!(
        told(&mut w),
        (json!({"op": "copied", "kind": "text", "via": "copy", "seq": 7}), "\u{43f}\u{440}\u{438}\n\u{1f600}".into())
    );
    let _three = Offer::of(&[(SECRET, b"secret"), ("UTF8_STRING", b"hunter2")]).own(&s);
    assert_eq!(told(&mut w), (json!({"op": "clipboard", "kind": "secret", "via": "copy"}), b"hunter2".to_vec()));
    // The value of the hint does not matter, nor does its place.
    let _four = Offer::of(&[("UTF8_STRING", b"hunter3"), (SECRET, b"")]).own(&s);
    assert_eq!(told(&mut w), (json!({"op": "clipboard", "kind": "secret", "via": "copy"}), b"hunter3".to_vec()));
}

/// The watch answer's seq is the last write of the clipboard when the link
/// begins.
#[test]
fn begins_with_the_services_last_write() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    let _a = s.agent();
    let mut w = s.service.watch(41);
    let _own = Offer::text("x").own(&s);
    assert_eq!(told(&mut w).0["seq"], 41);
}

/// A copy that the group does not carry stays here: an empty one, one over
/// 1 MiB, one that is not UTF-8. The next one goes again.
#[test]
fn keeps_what_the_group_does_not_carry() {
    let (s, _x, a, mut w) = linked();
    let mib = vec![b'x'; 1 << 20];
    let _largest = Offer { pieces: 100_000, ..Offer::of(&[("UTF8_STRING", &mib)]) }.own(&s);
    assert!(told(&mut w).1 == mib, "a text of 1 MiB changed on its way");
    for (data, says) in [
        (&b""[..], ""),
        (b"\xff\xfe", "a copy of 2 bytes is not synced: larger than 1 MiB, or not UTF-8 text"),
        (&vec![b'x'; (1 << 20) + 1], ""),
    ] {
        let asked = Offer { pieces: 100_000, ..Offer::of(&[("UTF8_STRING", data)]) }.own(&s);
        while asked.recv().unwrap() != "UTF8_STRING" {}
        a.says(says);
        let _next = Offer::text("the next").own(&s);
        assert_eq!(told(&mut w).1, b"the next", "after {} bytes", data.len());
    }
}

/// Programs of every age: one that offers only older types, one that lists
/// no text and still has one, one that refuses or never answers.
#[test]
fn reads_programs_of_every_age() {
    let (s, _x, _a, mut w) = linked();
    for (name, offer) in [
        ("text/plain;charset=utf-8", Offer::of(&[("text/plain;charset=utf-8", b"mime")])),
        ("text/plain", Offer::of(&[("text/plain", b"plain")])),
        ("STRING", Offer::of(&[("STRING", b"string")])),
        ("unlisted", Offer { unlisted: vec![("UTF8_STRING".into(), b"unlisted".to_vec())], ..Offer::default() }),
        ("UTF8_STRING first", Offer::of(&[("STRING", b"old"), ("text/plain", b"mid"), ("UTF8_STRING", b"new")])),
        ("in small pieces", Offer { pieces: 3, ..Offer::text("piece by piece") }),
    ] {
        let want = offer.types.last().or(offer.unlisted.last()).unwrap().1.clone();
        let _own = offer.own(&s);
        assert_eq!(told(&mut w).1, want, "{name}");
    }
    let refuses = Offer { refuses: vec!["UTF8_STRING".into()], ..Offer::default() }.own(&s);
    while refuses.recv().unwrap() != "UTF8_STRING" {}
    let _own = Offer::text("after a refusal").own(&s);
    assert_eq!(told(&mut w).1, b"after a refusal");
    // One that never answers holds the agent up only for a while.
    let ignores = Offer { ignores: vec!["UTF8_STRING".into()], ..Offer::default() }.own(&s);
    while ignores.recv().unwrap() != "UTF8_STRING" {}
    let end = Instant::now() + crate::service::LIMIT;
    let got = loop {
        assert!(Instant::now() < end, "a program that does not answer stops the agent");
        let _own = Offer::text("after a silence").own(&s);
        if let Some(m) = w.read_within(Duration::from_secs(1)) {
            break m;
        }
    };
    assert_eq!(got.payload, b"after a silence");
}

/// A text of the group is in both selections, for every type of a text, and
/// the agent does not report it as a copy.
#[test]
fn writes_what_the_group_copied() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    let text = "written by cbb \u{43f}\u{440}\u{438}\nline two";
    write(&mut w, 1, text);
    c.holds(text);
    w.settled();
    assert_eq!(c.get("PRIMARY", "UTF8_STRING").unwrap(), text.as_bytes());
    for typ in ["STRING", "TEXT", "text/plain;charset=utf-8", "text/plain"] {
        assert_eq!(c.get("CLIPBOARD", typ).unwrap(), text.as_bytes(), "{typ}");
    }
    let large = "0123456789abcdef".repeat((1 << 20) / 16);
    write(&mut w, 2, &large);
    c.holds(&large);
    // A tool that people use reads it too.
    assert_eq!(s.run("xclip", &["-selection", "clipboard", "-o"], b""), large.as_bytes());
    let _own = Offer::text("of another program").own(&s);
    assert_eq!(told(&mut w).1, b"of another program", "the agent's own writes are no copies");
}

/// Other programs' requests are answered as the ICCCM says.
#[test]
fn answers_other_programs() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    write_secret(&mut w, 1, "hello", Duration::from_secs(600));
    c.holds("hello");
    let (at, typ, data) = c.convert("CLIPBOARD", "TEXT", Some("A_PROPERTY")).unwrap();
    assert_eq!((at.as_str(), typ.as_str(), &data[..]), ("A_PROPERTY", "UTF8_STRING", &b"hello"[..]));
    let (at, _, data) = c.convert("CLIPBOARD", "UTF8_STRING", None).unwrap();
    assert_eq!((at.as_str(), &data[..]), ("UTF8_STRING", &b"hello"[..]), "an obsolete client names no property");
    assert_eq!(c.get("CLIPBOARD", "image/png"), None, "a type that the copy does not have");
    assert_eq!(c.get("CLIPBOARD", SECRET).unwrap(), b"secret");
    let targets = c.targets("CLIPBOARD");
    for t in ["TARGETS", "TIMESTAMP", "UTF8_STRING", "TEXT", SECRET] {
        assert!(targets.contains(&t.to_string()), "TARGETS lacks {t}: {targets:?}");
    }
    write(&mut w, 2, "no secret");
    c.holds("no secret");
    assert!(!c.targets("CLIPBOARD").contains(&SECRET.to_string()));
}

/// A write that is not newer than the last one is dropped.
#[test]
fn drops_an_older_write() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    write(&mut w, 5, "five");
    c.holds("five");
    write(&mut w, 4, "four");
    write(&mut w, 5, "five again");
    write(&mut w, 0, "none");
    // The answer to a request after them says that the agent has read them.
    let m = w.inject(json!({"seq": 1, "method": "speak"}), "x");
    assert_ne!(m.error(), "");
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"five");
    write(&mut w, 6, "six");
    c.holds("six");
}

/// A secret leaves the clipboard when its time is over; not before, and not
/// when something else is there by then.
#[test]
fn gives_a_secret_up() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    write_secret(&mut w, 1, "hunter2", Duration::from_millis(1500));
    c.holds("hunter2");
    let from = Instant::now();
    c.holds_nothing();
    assert!(from.elapsed() > Duration::from_millis(800), "gone after {:?}", from.elapsed());
    crate::session::until("the middle button gives it up too", || (c.owner("PRIMARY") == 0).then_some(()));

    // A text after it stays.
    write_secret(&mut w, 2, "hunter3", Duration::from_millis(300));
    write(&mut w, 3, "a text");
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"a text");

    // So does what the person copied meanwhile, and the second secret has a
    // time of its own.
    write_secret(&mut w, 4, "hunter4", Duration::from_millis(300));
    c.holds("hunter4");
    let _own = Offer::text("the person's own").own(&s);
    assert_eq!(told(&mut w).1, b"the person's own");
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"the person's own");
    write_secret(&mut w, 5, "hunter5", Duration::from_millis(300));
    write_secret(&mut w, 6, "hunter6", Duration::from_secs(600));
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"hunter6");
}

/// A secret that the service gives no time stays for a minute, not for good.
#[test]
fn a_secret_without_a_time_goes_after_a_minute() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    w.send(&json!({"op": "write", "seq": 1, "kind": "secret"}), b"hunter2");
    c.holds("hunter2");
    std::thread::sleep(Duration::from_secs(50));
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"hunter2");
    c.holds_nothing();
}

/// An agent whose display does not open again ends: it does not outlive its
/// session.
#[test]
fn ends_without_a_display() {
    let none = Session::new();
    let mut dead = Session::new();
    dead.set("DISPLAY", ":4711"); // no server answers there
    let agents = [(&none, none.agent()), (&dead, dead.agent())];
    for (s, mut a) in agents {
        let code = a.end_within(Duration::from_secs(120)).expect("it still waits for a display");
        assert!(!code.success(), "{code}: {}", a.log());
        a.says("cbb: cannot open the display: ");
        assert!(s.service.next_within("watch", Duration::ZERO).is_none(), "it linked no clipboard");
    }
}

/// A service that goes does not keep a secret in the clipboard, and the
/// agent links again with what the clipboard holds.
#[test]
fn links_again_when_the_service_comes_back() {
    let (s, _x, a, mut w) = linked();
    let c = Client::new(&s);
    write_secret(&mut w, 9, "hunter2", Duration::from_millis(500));
    c.holds("hunter2");
    w.close();
    a.says("cbb: the service connection ended: ");
    c.holds_nothing();
    let mut w = s.service.watch(0);
    assert_eq!(w.first.payload, b"");
    // The new link counts the service's writes from the start.
    write(&mut w, 1, "one");
    c.holds("one");
    w.close();
    let w = s.service.watch(0);
    assert_eq!((w.first.s("kind"), &w.first.payload[..]), ("text", &b"one"[..]));
}

/// A service that refuses the agent is asked again every two seconds, and
/// the log says so once.
#[test]
fn asks_a_service_that_refuses_again() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    let a = s.agent();
    let refuse = |mut w: Conn| {
        w.answer(json!({"error": "this device is in no group", "done": true}), b"");
        Instant::now()
    };
    let first = refuse(s.service.next("watch"));
    let second = refuse(s.service.next("watch"));
    let gap = second - first;
    assert!(gap > Duration::from_millis(1800) && gap < Duration::from_secs(8), "asked again after {gap:?}");
    let mut w = s.service.watch(0);
    let _own = Offer::text("x").own(&s);
    assert_eq!(told(&mut w).1, b"x");
    a.says("this device is in no group");
    let log = a.log();
    assert_eq!(log.matches("the service does not take the clipboard yet").count(), 1, "{log}");
}

/// The agent waits for a service that is not there yet.
#[test]
fn waits_for_the_service() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    let socket = s.service.socket.clone();
    std::fs::remove_file(&socket).unwrap();
    let a = s.agent();
    a.says("trying again in 1s");
    s.service = crate::service::Service::listen(&socket);
    s.service.watch(0);
}

/// When the X server goes, the agent waits for the session's next one, and
/// links that one's clipboard; before there is any, too.
#[test]
fn opens_the_display_again() {
    let mut s = Session::new();
    let number = 20_000 + std::process::id() % 20_000;
    s.set("DISPLAY", &format!(":{number}"));
    let a = s.agent();
    assert!(s.service.next_within("watch", Duration::from_millis(1500)).is_none(), "linked without a display");
    let x = x11::start_on(number);
    let w = s.service.watch(0);
    drop(x);
    a.says("opening the display again");
    drop(w);
    let _x = x11::start_on(number);
    let mut w = s.service.watch(0);
    let _own = Offer::text("in the new session").own(&s);
    assert_eq!(told(&mut w).1, b"in the new session");
}

/// A login screen has no user whose clipboard the agent could link, and its
/// desktop starts the user units too: the agent ends at once, without an
/// error, so that nothing starts it again, and asks the service nothing.
#[test]
fn ends_on_the_login_screen() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    s.class("greeter");
    let mut a = s.agent();
    let status = a.end();
    assert!(status.success(), "{status}: {}", a.log());
    a.says("cbb: this is the login screen: no clipboard to link\n");
    assert!(s.service.next_within("watch", Duration::ZERO).is_none(), "the login screen is linked");
    // The next session there is a user's.
    s.class("user");
    let _a = s.agent();
    s.service.watch(0);
}

/// One session has one agent: the second ends at once and without an
/// error; the next one links after the first has gone.
#[test]
fn a_session_has_one_agent() {
    let (s, _x, a, _w) = linked();
    let mut second = s.agent();
    assert!(second.end().success(), "{}", second.log());
    second.says("cbb: another agent links this session's clipboard already\n");
    assert!(s.service.next_within("watch", Duration::ZERO).is_none());
    drop(a);
    let _third = s.agent();
    s.service.watch(0);
}

/// Without a runtime directory there is nothing to lock: the agent links
/// all the same.
#[test]
fn links_without_a_runtime_directory() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    s.unset("XDG_RUNTIME_DIR");
    let _a = s.agent();
    s.service.watch(0);
}

/// An agent that is asked to stop ends, and leaves no secret behind.
#[test]
fn stops_when_asked() {
    let (s, _x, mut a, mut w) = linked();
    let c = Client::new(&s);
    write_secret(&mut w, 1, "hunter2", Duration::from_secs(600));
    c.holds("hunter2");
    a.terminate();
    a.end();
    c.holds_nothing();
    assert!(w.read().is_none());
}

/// A service that breaks the rules of its socket ends that link, not the
/// agent.
#[test]
fn outlives_a_service_that_sends_nonsense() {
    let (s, _x, _a, mut w) = linked();
    for nonsense in
        ["this is not a message\n", "{\"op\":\"write\",\"args\":7}\n", "{\"op\":\"write\",\"len\":99999999}\n"]
    {
        w.raw(nonsense.as_bytes());
        w = s.service.watch(0);
    }
    w.send(&json!({"op": "a word of a newer service"}), b"");
    write(&mut w, 1, "still here");
    Client::new(&s).holds("still here");
}
