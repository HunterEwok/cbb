// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The clipboard and remote paste of a Wayland session whose compositor
//! lets programs without a window at the clipboard (data-control): the
//! standard protocol, and the older one of wlroots.

use std::time::Duration;

use serde_json::{Value, json};

use crate::media::noise;
use crate::service::Conn;
use crate::session::{Agent, Session, until};
use crate::wayland::{Compositor, EXT, KEYS, WLR};
use crate::x11::{self, Offer, SECRET};

const TEXT: &str = "text/plain;charset=utf-8";

/// A session with a compositor of its own, and its agent linked.
fn linked(offers: &[&str]) -> (Session, Compositor, Agent, Conn) {
    let mut s = Session::new();
    let c = Compositor::start(&mut s, offers);
    let a = s.agent();
    a.says("cbb: linked the clipboard through Wayland data-control\n");
    let w = s.service.watch(0);
    (s, c, a, w)
}

fn write(w: &mut Conn, seq: u64, text: &str) {
    w.send(&json!({"op": "write", "seq": seq}), text.as_bytes());
}

fn write_secret(w: &mut Conn, seq: u64, text: &str, ttl_ms: u64) {
    w.send(&json!({"op": "write", "seq": seq, "kind": "secret", "ttl_ms": ttl_ms}), text.as_bytes());
}

/// A text goes both ways over either protocol, in both selections, and the
/// agent's own writes are no copies.
#[test]
fn text_both_ways() {
    for protocol in [EXT, WLR] {
        let (_s, c, _a, mut w) = linked(&[protocol, KEYS]);
        assert_eq!(w.first.s("inject"), "desktop", "{protocol}");
        c.copy(&[("TEXT", b"old"), (TEXT, "\u{43f}\u{440}\u{438}".as_bytes())]);
        let m = w.expect("copied");
        assert_eq!((m.s("kind"), m.s("via"), &m.payload[..]), ("text", "copy", "\u{43f}\u{440}\u{438}".as_bytes()));
        let text = "written by cbb \u{1f600}\nline two";
        write(&mut w, 1, text);
        c.holds(text);
        w.settled();
        for typ in [TEXT, "UTF8_STRING", "text/plain", "STRING", "TEXT"] {
            assert_eq!(c.get(false, typ).unwrap(), text.as_bytes(), "{typ}");
            assert_eq!(c.get(true, typ).unwrap(), text.as_bytes(), "{typ}, the primary selection");
        }
        assert!(!c.types().contains(&SECRET.to_string()));
        let large = "0123456789abcdef".repeat((1 << 20) / 16);
        write(&mut w, 2, &large);
        c.holds(&large);
        c.copy(&[(TEXT, b"of another program")]);
        assert_eq!(w.expect("copied").payload, b"of another program", "the agent's own writes are no copies");
        c.check();
    }
}

/// Where a compositor has both protocols, the standard one is used.
#[test]
fn prefers_the_standard_protocol() {
    let (_s, c, _a, mut w) = linked(&[WLR, EXT]);
    c.copy(&[(TEXT, b"x")]);
    assert_eq!(w.expect("copied").payload, b"x");
    c.check();
    assert_eq!(c.bound(), [EXT]);
}

/// What the clipboard held before the agent came is no copy.
#[test]
fn says_what_the_clipboard_holds_at_the_start() {
    let first = |types: &[(&str, &[u8])]| {
        let mut s = Session::new();
        let copy = types.iter().map(|(t, d)| ((*t).into(), Some(d.to_vec()))).collect();
        let c = Compositor::start_with(&mut s, &[EXT], copy);
        let _a = s.agent();
        let mut w = s.service.watch(0);
        c.copy(&[(TEXT, b"the next")]);
        assert_eq!(w.expect("copied").payload, b"the next");
        (w.first.h["kind"].clone(), w.first.payload)
    };
    assert_eq!(first(&[(TEXT, b"before")]), (json!("text"), b"before".to_vec()));
    assert_eq!(first(&[(TEXT, b"hunter2"), (SECRET, b"")]), (json!("secret"), b"hunter2".to_vec()));
    assert_eq!(first(&[("image/png", b"png")]), (Value::Null, Vec::new()));
}

/// What the person selects with the mouse is no copy.
#[test]
fn leaves_the_mouse_selection_alone() {
    let (_s, c, _a, mut w) = linked(&[EXT]);
    for i in 0..3 {
        c.mouse(&format!("selected {i}"));
    }
    c.copy(&[(TEXT, b"copied")]);
    assert_eq!(w.expect("copied").payload, b"copied");
    c.check();
}

/// Images, files and formatted text come and go as on X11.
#[test]
fn more_than_text_both_ways() {
    let (s, c, _a, mut w) = linked(&[EXT]);
    let png = noise(2_500_000);
    c.copy(&[("image/jpeg", b"jpeg"), ("image/png", &png)]);
    let parts = s.service.next("copied_media").take();
    assert_eq!(parts[0].0, json!({"type": "image/png", "size": png.len()}));
    assert!(parts[0].1 == png, "the image changed on its way");
    c.copy(&[("text/html", b"<i>x</i>\0"), (TEXT, b"x")]);
    let mut from = s.service.next("copied_media");
    assert_eq!(from.first.payload, b"x");
    assert_eq!(from.take(), [(json!({"type": "text/html", "size": 8}), b"<i>x</i>".to_vec())]);
    std::fs::write(s.dir.join("a b"), b"hi").unwrap();
    let uri = format!("copy\nfile://{}/a%20b", s.dir.display());
    c.copy(&[("image/png", b"preview"), (TEXT, b"/a b"), ("x-special/gnome-copied-files", uri.as_bytes())]);
    assert_eq!(s.service.next("copied_media").take(), [(json!({"path": "a b", "size": 2}), b"hi".to_vec())]);
    c.copy(&[("image/png", b"cells"), (TEXT, b"a text wins")]);
    assert_eq!(w.expect("copied").payload, b"a text wins");
    c.copy(&[("text/uri-list", b"https://example.com/"), (TEXT, b"a link")]);
    assert_eq!(w.expect("copied").payload, b"a link");

    let mut give = |seq: u64, text: &str, part: Value, data: &[u8]| {
        w.send(&json!({"op": "write", "seq": seq, "kind": "media"}), text.as_bytes());
        s.service.next("paste_media").give(text, &[(part, data)]);
    };
    give(1, "", json!({"type": "image/png", "size": png.len()}), &png);
    assert!(c.offered("image/png") == png, "the image changed on its way");
    assert!(!c.types().contains(&TEXT.to_string()), "an image without a text has none");
    give(2, "bold", json!({"type": "text/html", "size": 11}), b"<b>bold</b>");
    assert_eq!(c.offered("text/html"), b"<b>bold</b>");
    c.holds("bold");
    give(3, "a.txt", json!({"path": "a.txt", "size": 2}), b"hi");
    let list = String::from_utf8(c.offered("text/uri-list")).unwrap();
    let path = list.strip_prefix("file://").unwrap().trim_end();
    assert_eq!(std::fs::read(path).unwrap(), b"hi");
    assert_eq!(c.get(false, "x-special/gnome-copied-files").unwrap(), format!("copy\nfile://{path}").as_bytes());
    c.holds(path);
    c.check();
}

/// A marked copy stays here, whatever it holds.
#[test]
fn a_marked_copy_stays_here() {
    let (s, c, _a, mut w) = linked(&[EXT]);
    let uri = format!("file://{}", s.dir.join("locked").display());
    for (typ, data) in [
        ("image/png", &b"png"[..]),
        ("text/uri-list", uri.as_bytes()),
        ("x-special/gnome-copied-files", uri.as_bytes()),
        ("text/html", b"<b>x</b>"),
        (TEXT, b"x"),
    ] {
        c.copy(&[(typ, data), (TEXT, b"x"), (SECRET, b"secret")]);
        std::thread::sleep(Duration::from_millis(100));
        c.copy(&[(typ, data), (SECRET, b"")]);
        std::thread::sleep(Duration::from_millis(100));
        c.copy(&[(TEXT, b"the next")]);
        loop {
            let m = w.read().unwrap();
            if m.s("op") == "copied" {
                assert_eq!(m.payload, b"the next", "{typ}");
                break;
            }
            assert_eq!((m.s("op"), m.s("kind")), ("clipboard", "secret"), "{typ}");
        }
        assert!(s.service.next_within("copied_media", Duration::ZERO).is_none(), "{typ}");
    }
}

/// A program that offers a text and never writes it holds the agent up only
/// for a while.
#[test]
fn outlives_a_program_that_does_not_write() {
    let (_s, c, a, mut w) = linked(&[EXT]);
    c.set(vec![(TEXT.into(), None)]);
    a.says("reading the clipboard");
    c.copy(&[(TEXT, b"the next")]);
    assert_eq!(w.expect("copied").payload, b"the next");
    // The formatted text alone may be stuck: the text goes.
    c.set(vec![(TEXT.into(), Some(b"plain".to_vec())), ("text/html".into(), None)]);
    assert_eq!(w.expect("copied").payload, b"plain");
    c.check();
}

/// Copies in quick succession: the last one goes, and the agent keeps the
/// protocol with every offer and source.
#[test]
fn keeps_up_with_many_copies() {
    let (_s, c, _a, mut w) = linked(&[EXT]);
    for i in 0..200 {
        c.copy(&[(TEXT, format!("copy {i}").as_bytes())]);
    }
    while w.expect("copied").payload != b"copy 199" {}
    for i in 0..50 {
        write(&mut w, i + 1, &format!("write {i}"));
    }
    c.holds("write 49");
    until("the last sources alone are live", || (c.sources() == 2).then_some(()));
    c.check();
    c.copy(&[(TEXT, b"after them")]);
    assert_eq!(w.expect("copied").payload, b"after them");
}

/// A secret carries the hint and leaves when its time is over; what the
/// person copied or selected meanwhile stays.
#[test]
fn gives_a_secret_up() {
    let (_s, c, _a, mut w) = linked(&[EXT]);
    write_secret(&mut w, 1, "hunter2", 1500);
    c.holds("hunter2");
    assert_eq!(c.get(false, SECRET).unwrap(), b"secret");
    c.holds_nothing();
    until("the middle button gives it up too", || c.get(true, TEXT).is_none().then_some(()));
    write_secret(&mut w, 2, "hunter3", 1000);
    c.holds("hunter3");
    c.mouse("selected by the person");
    c.holds_nothing();
    assert_eq!(c.get(true, TEXT).unwrap(), b"selected by the person");
    write_secret(&mut w, 3, "hunter4", 500);
    c.holds("hunter4");
    c.copy(&[(TEXT, b"copied by the person")]);
    assert_eq!(w.expect("copied").payload, b"copied by the person");
    std::thread::sleep(Duration::from_millis(1000));
    assert_eq!(c.get(false, TEXT).unwrap(), b"copied by the person");
    c.check();
}

/// The agent links the clipboard again when the compositor comes back, and
/// when it takes the clipboard's device away.
#[test]
fn opens_the_session_again() {
    let (s, c, a, _first) = linked(&[EXT]);
    let again = |n| {
        until("the display opened again", || {
            (a.log().matches("linked the clipboard through Wayland").count() == n).then_some(())
        });
        s.service.watch(0)
    };
    c.stop();
    let _second = again(2);
    c.take_the_device();
    let mut w = again(3);
    c.copy(&[(TEXT, b"still here")]);
    assert_eq!(w.expect("copied").payload, b"still here");
}

/// The compositor's events may come in pieces, and its socket may be named
/// by its whole path.
#[test]
fn reads_events_in_pieces() {
    let mut s = Session::new();
    let c = Compositor::start(&mut s, &[EXT]);
    c.in_pieces();
    s.set("WAYLAND_DISPLAY", &s.dir.join("run/wayland-7").display().to_string());
    let _a = s.agent();
    let mut w = s.service.watch(0);
    c.copy(&[("UTF8_STRING", b"old"), (TEXT, b"in pieces")]);
    assert_eq!(w.expect("copied").payload, b"in pieces");
    write(&mut w, 1, "back");
    c.holds("back");
    c.check();
}

/// A compositor without data-control, as GNOME's: the clipboard goes
/// through XWayland, and the log says so.
#[test]
fn goes_through_xwayland_without_data_control() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    let _c = Compositor::start(&mut s, &[]);
    let a = s.agent();
    a.says("cbb: linked the clipboard through X11 through XWayland\n");
    let mut w = s.service.watch(0);
    assert_eq!(w.first.h["inject"], Value::Null, "no way to press keys there, so no paste target");
    let m = w.inject(json!({"seq": 1, "method": "paste"}), "x");
    assert!(m.h["refused"] == true, "{:?}", m.h);
    let _own = Offer::text("through XWayland").own(&s);
    assert_eq!(w.expect("copied").payload, b"through XWayland");
}

/// A paste puts the text on the clipboard and in the primary selection,
/// presses Shift+Insert, and gives the clipboard back.
#[test]
fn pastes_into_the_focused_window() {
    let (s, c, _a, mut w) = linked(&[EXT, KEYS]);
    write(&mut w, 1, "there before");
    c.holds("there before");
    let text = "pasted \u{e9} \u{20ac} line\ntwo, ";
    assert_eq!(w.inject(json!({"seq": 1, "method": "paste"}), text).h, json!({"op": "injected", "seq": 1}));
    c.field_holds(text);
    c.holds("there before");
    w.inject(json!({"seq": 2, "method": "paste", "kind": "secret"}), "a secret");
    c.field_holds(&format!("{text}a secret"));
    c.holds("there before");
    let hidden: Vec<bool> = c.pastes().iter().map(|t| t.contains(&SECRET.to_string())).collect();
    assert_eq!(hidden, [false, true]);
    // Enter, only with the person's own consent.
    let enter = json!({"seq": 3, "method": "paste", "enter": true});
    assert_eq!(w.inject(enter.clone(), "x").s("why"), "enter_off");
    s.consent(true, false);
    w.inject(enter, "!");
    c.field_holds(&format!("{text}a secret!\n"));
    c.check();
}

/// A program that is slow to take a paste gets the pasted text, not what the
/// clipboard held before, which comes back after that.
/// Where none takes it, the log says so.
#[test]
fn waits_for_a_slow_program() {
    let (_s, c, a, mut w) = linked(&[EXT, KEYS]);
    c.copy(&[(TEXT, b"there before")]);
    w.expect("copied");
    c.late(Duration::from_millis(1200));
    assert_eq!(w.inject(json!({"seq": 1, "method": "paste"}), "pasted").h, json!({"op": "injected", "seq": 1}));
    c.field_holds("pasted");
    c.holds("there before");
    assert!(!a.log().contains("nothing took"), "{}", a.log());
    c.late(Duration::from_secs(5));
    assert_eq!(w.inject(json!({"seq": 2, "method": "paste"}), "lost").h, json!({"op": "injected", "seq": 2}));
    a.says("cbb: nothing took a pasted text within 3s\n");
    c.holds("there before");
    c.check();
}

/// What a clipboard manager reads of a paste is no program that took it: a
/// slow one still gets the pasted text.
#[test]
fn waits_for_a_slow_program_beside_a_clipboard_manager() {
    let (_s, c, _a, mut w) = linked(&[EXT, KEYS]);
    c.copy(&[(TEXT, b"there before")]);
    w.expect("copied");
    c.manager(Duration::from_millis(300));
    c.late(Duration::from_millis(1200));
    assert_eq!(w.inject(json!({"seq": 1, "method": "paste"}), "pasted").h, json!({"op": "injected", "seq": 1}));
    c.field_holds("pasted");
    c.holds("there before");
    // Just after another write, the manager has yet to read both.
    write(&mut w, 1, "there now");
    assert_eq!(w.inject(json!({"seq": 2, "method": "paste"}), ", again").h, json!({"op": "injected", "seq": 2}));
    c.field_holds("pasted, again");
    c.holds("there now");
}

/// The clipboard is as it was after a paste, whatever it held: nothing, an
/// image, a formatted text.
#[test]
fn gives_the_clipboard_back() {
    let (s, c, _a, mut w) = linked(&[EXT, KEYS]);
    w.inject(json!({"seq": 1, "method": "paste"}), "one ");
    c.field_holds("one ");
    c.holds_nothing();
    c.copy(&[("image/png", b"png")]);
    s.service.next("copied_media").take();
    w.inject(json!({"seq": 2, "method": "paste"}), "two ");
    c.field_holds("one two ");
    assert_eq!(c.offered("image/png"), b"png");
    c.copy(&[("text/html", b"<b>x</b>"), (TEXT, b"x")]);
    s.service.next("copied_media").take();
    w.inject(json!({"seq": 3, "method": "paste"}), "three");
    c.field_holds("one two three");
    assert_eq!(c.offered("text/html"), b"<b>x</b>");
    assert_eq!(c.get(false, TEXT).unwrap(), b"x");
    c.check();
}

/// Typing brings a keymap of its own, a key for each character, and more
/// than one when the text has more characters than a keymap has keys. The
/// clipboard has nothing to do with it.
#[test]
fn types_key_by_key() {
    let (_s, c, _a, mut w) = linked(&[EXT, KEYS]);
    let text = "typed Text: \u{e9} \u{3b1}\u{20ac}\u{1f600} & ~|\ttab";
    assert_eq!(w.inject(json!({"seq": 1, "method": "type"}), text).h, json!({"op": "injected", "seq": 1}));
    c.field_holds(text);
    assert!(c.types().is_empty());
    assert_eq!(c.keymaps().len(), 1);
    // The same keys again need no new keymap.
    w.inject(json!({"seq": 2, "method": "type"}), "Text");
    c.field_holds(&format!("{text}Text"));
    assert_eq!(c.keymaps().len(), 1);
    let many: String = (0..600).map(|i| char::from_u32(0x4e00 + i).unwrap()).collect();
    w.inject(json!({"seq": 3, "method": "type"}), &many);
    c.field_holds(&format!("{text}Text{many}"));
    assert_eq!(c.keymaps().len(), 4);
    c.check();
}

/// Images and files are pasted from the clipboard, where they stay.
#[test]
fn pastes_images_and_files() {
    let (s, c, _a, mut w) = linked(&[EXT, KEYS]);
    w.send(&json!({"op": "inject", "seq": 1, "kind": "media", "method": "paste"}), b"01");
    let mut from = s.service.next("paste_media");
    assert_eq!(from.first.s("value"), "01");
    from.give("", &[(json!({"type": "image/png", "size": 3}), b"png")]);
    assert_eq!(w.expect("injected").h, json!({"op": "injected", "seq": 1}));
    until("the paste", || (c.pastes() == [["image/png"]]).then_some(()));
    assert_eq!(c.get(false, "image/png").unwrap(), b"png");
    c.check();
}

/// A locked session takes no paste over Wayland either.
#[test]
fn refuses_while_the_session_is_locked() {
    let (s, c, _a, mut w) = linked(&[EXT, KEYS]);
    s.locked(Some("yes"));
    for h in [json!({"seq": 1, "method": "paste"}), json!({"seq": 2, "method": "type"})] {
        assert_eq!(w.inject(h, "x").s("why"), "locked");
    }
    w.send(&json!({"op": "inject", "seq": 3, "kind": "media"}), b"01");
    assert_eq!(w.expect("injected").s("why"), "locked");
    s.locked(None);
    let m = w.inject(json!({"seq": 4, "method": "paste"}), "x");
    assert!(m.h["refused"] == true && m.error().contains("cannot tell whether its session is locked"), "{:?}", m.h);
    s.locked(Some("no"));
    let m = w.inject(json!({"seq": 5, "method": "drag"}), "x");
    assert!(m.h["refused"] == true && m.error().contains("not \"drag\""), "{:?}", m.h);
    w.inject(json!({"seq": 6, "method": "paste"}), "y");
    c.field_holds("y");
}
