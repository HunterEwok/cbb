// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images, files and formatted text (docs/design.md, "Images and files"):
//! copied here, written for the group, and sent to this device by another
//! one. The clipboard here is an X11 session's.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine as _;
use serde_json::{Value, json};

use crate::link::{link, linked};
use crate::service::{Conn, LIMIT};
use crate::session::{Session, names, until};
use crate::x11::{self, Client, Offer, SECRET};

/// A large piece of data that no two places of repeat.
pub fn noise(n: usize) -> Vec<u8> {
    let mut x = 1u32;
    std::iter::repeat_with(|| {
        x = x.wrapping_mul(48271) % 0x7fff_ffff;
        (x >> 8) as u8
    })
    .take(n)
    .collect()
}

/// The service's word that the group has a copy of more than text, which
/// the agent fetches.
fn announce(w: &mut Conn, seq: u64, text: &str) {
    w.send(&json!({"op": "write", "seq": seq, "kind": "media"}), text.as_bytes());
}

/// Gives the agent the copy that it fetches: text and the parts.
fn fetched(s: &Session, text: &str, parts: &[(Value, &[u8])]) {
    let mut c = s.service.next("paste_media");
    assert_eq!(c.first.s("value"), "", "the group's copy has no name here");
    c.give(text, parts);
}

fn image(typ: &str, data: &[u8]) -> Value {
    json!({"type": typ, "size": data.len()})
}

fn file(path: &str, data: &[u8]) -> Value {
    json!({"path": path, "size": data.len()})
}

fn folder(path: &str) -> Value {
    json!({"path": path, "dir": true})
}

/// Waits until the clipboard offers typ, and returns what it is.
fn offered(c: &Client, typ: &str) -> Vec<u8> {
    until(&format!("the clipboard offers {typ}"), || {
        (c.owner("CLIPBOARD") != 0 && c.targets("CLIPBOARD").contains(&typ.to_string())).then_some(())
    });
    c.get("CLIPBOARD", typ).unwrap()
}

/// A copy of more than text goes to the service by a connection of its
/// own, with the last write that the clipboard had.
#[test]
fn a_copied_image_goes_to_the_service() {
    let (s, _x, _a, mut w) = linked();
    w.send(&json!({"op": "write", "seq": 3}), b"from the group");
    Client::new(&s).holds("from the group");
    w.settled();
    let png = noise(2_500_000);
    let _own = Offer { pieces: 100_000, ..Offer::of(&[("image/png", &png)]) }.own(&s);
    let mut c = s.service.next("copied_media");
    assert_eq!((c.first.h["seq"].clone(), &c.first.payload[..]), (json!(3), &b""[..]));
    let parts = c.take();
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].0, image("image/png", &png));
    assert!(parts[0].1 == png, "the image changed on its way");
    c.ok(json!({}), 0, b"");
    assert!(c.read().is_none());
}

/// Of several forms of one copy, files go before a text, a text before an
/// image, and of the images a GIF, then a PNG, then a JPEG.
#[test]
fn takes_the_best_form_of_a_copy() {
    let (s, _x, _a, mut w) = linked();
    let _one = Offer::of(&[("image/jpeg", b"jpeg"), ("image/png", b"png")]).own(&s);
    assert_eq!(s.service.next("copied_media").take()[0].0["type"], "image/png");
    let _two = Offer::of(&[("image/png", b"png"), ("image/gif", b"gif")]).own(&s);
    assert_eq!(s.service.next("copied_media").take()[0].0["type"], "image/gif");
    let _three = Offer::of(&[("image/jpeg", b"jpeg")]).own(&s);
    assert_eq!(s.service.next("copied_media").take()[0].0["type"], "image/jpeg");
    // A spreadsheet offers a picture of the cells too.
    let _four = Offer::of(&[("image/png", b"png"), ("UTF8_STRING", b"cells")]).own(&s);
    assert_eq!(w.expect("copied").payload, b"cells");
    // A file manager offers the paths as text, and an image's preview.
    std::fs::write(s.dir.join("photo.png"), b"a photo").unwrap();
    let uri = format!("file://{}\r\n", s.dir.join("photo.png").display());
    let _five =
        Offer::of(&[("UTF8_STRING", b"/photo.png"), ("image/png", b"png"), ("text/uri-list", uri.as_bytes())]).own(&s);
    assert_eq!(s.service.next("copied_media").take(), [(file("photo.png", b"a photo"), b"a photo".to_vec())]);
}

/// Formatted text goes with its plain text, in the encoding that the
/// browsers give; a program whose formatted text cannot be read gives its
/// text alone.
#[test]
fn a_copied_formatted_text_goes_with_its_plain_text() {
    let (s, _x, _a, mut w) = linked();
    let _own = Offer::of(&[("text/html", b"\xff\xfe<\0b\0>\0\xe9\0"), ("UTF8_STRING", "\u{e9}".as_bytes())]).own(&s);
    let mut c = s.service.next("copied_media");
    assert_eq!(c.first.payload, "\u{e9}".as_bytes());
    let html = "<b>\u{e9}".as_bytes();
    assert_eq!(c.take(), [(image("text/html", html), html.to_vec())]);
    c.ok(json!({}), 0, b"");
    let _refuses =
        Offer { refuses: vec!["text/html".into()], ..Offer::of(&[("UTF8_STRING", b"only the text")]) }.own(&s);
    assert_eq!(w.expect("copied").payload, b"only the text");
    let _secret = Offer::of(&[("text/html", b"<b>x</b>"), ("UTF8_STRING", b"x"), (SECRET, b"secret")]).own(&s);
    let m = w.expect("clipboard");
    assert_eq!((m.s("kind"), &m.payload[..]), ("secret", &b"x"[..]), "a secret goes as a secret alone");
}

/// Files go with their names, a folder with what is in it, and links stay
/// out: as testdata/agent/mediafile.json has it.
#[test]
fn copied_files_go_as_the_examples_say() {
    let (s, _x, a, _w) = linked();
    let v = crate::examples("mediafile.json");
    let root = s.dir.join("files");
    lay_out(&root, &v["collect"]["entries"]);
    let mut skipped = String::new();
    for (i, case) in v["collect"]["cases"].as_array().unwrap().iter().enumerate() {
        let paths: Vec<&str> = case["paths"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
        if paths.is_empty() {
            continue; // no list of files at all
        }
        let list: String = paths
            .iter()
            .map(|p| format!("\nfile://{}", root.join(p).display().to_string().replace(' ', "%20")))
            .collect();
        let before = a.log().len();
        let _own = Offer::of(&[("x-special/gnome-copied-files", format!("copy{list}").as_bytes())]).own(&s);
        let Value::Object(want) = &case["want"] else {
            until("the log says why the files do not go", || a.log()[before..].contains("copied files").then_some(()));
            continue;
        };
        let mut c = s.service.next("copied_media");
        let got: Vec<Value> = c
            .take()
            .iter()
            .map(|(p, data)| {
                let size = p["size"].as_u64().unwrap_or(0);
                assert_eq!(size, data.len() as u64, "{paths:?}: {p}");
                json!({"path": p["path"], "kind": if p["dir"] == true { "dir" } else { "file" }, "size": size})
            })
            .collect();
        assert_eq!(Value::Array(got), want["parts"], "example {i}, {paths:?}");
        c.ok(json!({}), 0, b"");
        if want["skipped"] != 0 {
            skipped = format!("left out {} links and special files", want["skipped"]);
            a.says(&skipped);
        }
    }
    assert!(!skipped.is_empty());
}

/// Makes the files and folders of an example in root.
fn lay_out(root: &Path, entries: &Value) {
    std::fs::create_dir(root).unwrap();
    for e in entries.as_array().unwrap() {
        let at = root.join(e["path"].as_str().unwrap());
        match e["kind"].as_str().unwrap() {
            "dir" => std::fs::create_dir(at).unwrap(),
            "link" => std::os::unix::fs::symlink(root.join(e["to"].as_str().unwrap()), at).unwrap(),
            _ => std::fs::write(at, vec![0; e["size"].as_u64().unwrap() as usize]).unwrap(),
        }
    }
}

/// A list that names no file of this computer is a text, when it has one.
#[test]
fn a_list_without_files_is_its_text() {
    let (s, _x, _a, mut w) = linked();
    let _own = Offer::of(&[("text/uri-list", b"https://example.com/\r\n"), ("UTF8_STRING", b"a link")]).own(&s);
    assert_eq!(w.expect("copied").payload, b"a link");
    // Without one it is no copy.
    let asked = Offer::of(&[("text/uri-list", b"https://example.com/\r\n")]).own(&s);
    while asked.recv().unwrap() != "text/uri-list" {}
    let _own = Offer::text("the next").own(&s);
    assert_eq!(w.expect("copied").payload, b"the next");
}

/// What cannot go stays here, and the log says why; the link goes on.
#[test]
fn says_why_a_copy_does_not_go() {
    let (s, _x, a, mut w) = linked();
    let big = s.dir.join("big");
    std::fs::File::create(&big).unwrap().set_len((1 << 30) + 1).unwrap();
    let _own = Offer::of(&[("text/uri-list", format!("file://{}", big.display()).as_bytes())]).own(&s);
    a.says("the group carries at most 1 GiB");
    let _own = Offer::of(&[("image/png", b"png")]).own(&s);
    let mut c = s.service.next("copied_media");
    c.take();
    c.answer(json!({"error": "no device is near", "done": true}), b"");
    a.says("no device is near");
    let _own = Offer::text("the next").own(&s);
    assert_eq!(w.expect("copied").payload, b"the next");
}

/// A marked copy stays here, whatever it holds.
#[test]
fn a_marked_copy_stays_here() {
    let (s, _x, _a, mut w) = linked();
    let uri = format!("file://{}", s.dir.join("locked").display());
    let uri = uri.as_bytes();
    for types in [
        vec![("image/png", &b"png"[..])],
        vec![("image/jpeg", b"jpeg")],
        vec![("image/gif", b"gif")],
        vec![("text/uri-list", uri)],
        vec![("x-special/gnome-copied-files", uri)],
        vec![("text/uri-list", uri), ("UTF8_STRING", b"/locked")],
        vec![("text/html", b"<b>x</b>"), ("UTF8_STRING", b"x")],
        vec![("UTF8_STRING", b"x")],
    ] {
        for hint in [&b"secret"[..], b""] {
            let mut marked = types.clone();
            marked.push((SECRET, hint));
            let _own = Offer::of(&marked).own(&s);
            // The service may hear what the clipboard holds, never of a copy.
            std::thread::sleep(Duration::from_millis(100));
            let _next = Offer::text("the next").own(&s);
            loop {
                let m = w.read().unwrap();
                if m.s("op") == "copied" {
                    assert_eq!(m.payload, b"the next", "{marked:?}");
                    break;
                }
                assert_eq!((m.s("op"), m.s("kind")), ("clipboard", "secret"), "{marked:?}");
            }
            assert!(s.service.next_within("copied_media", Duration::ZERO).is_none(), "{marked:?}");
        }
    }
}

/// A newer copy stops the one on its way.
#[test]
fn a_newer_copy_stops_the_one_on_its_way() {
    let (s, _x, _a, mut w) = linked();
    let _one = Offer::of(&[("image/png", b"png")]).own(&s);
    let mut c = s.service.next("copied_media");
    c.take(); // and no answer
    let _two = Offer::text("newer").own(&s);
    assert_eq!(w.expect("copied").payload, b"newer");
    assert!(c.read().is_none(), "the older copy goes on");
}

/// An image of the group is on the clipboard as it came, a GIF as a PNG of
/// its first frame too, and a text beside it.
#[test]
fn writes_an_image_of_the_group() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    announce(&mut w, 1, "");
    let png = noise(1_500_000);
    fetched(&s, "", &[(image("image/png", &png), &png)]);
    assert!(offered(&c, "image/png") == png, "the image changed on its way");
    assert!(!c.targets("CLIPBOARD").contains(&"UTF8_STRING".to_string()), "an image without a text has none");
    announce(&mut w, 2, "a picture");
    fetched(&s, "a picture", &[(image("image/jpeg", b"jpeg"), b"jpeg")]);
    assert_eq!(offered(&c, "image/jpeg"), b"jpeg");
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"a picture");
    // Of several images the PNG goes before the JPEG, and the GIF before both.
    for (seq, png) in [(3, &b"first"[..]), (4, b"last")] {
        let mut parts = vec![(image("image/jpeg", b"jpeg"), &b"jpeg"[..]), (image("image/png", png), png)];
        if seq == 3 {
            parts.reverse();
        }
        announce(&mut w, seq, "");
        fetched(&s, "", &parts);
        until("the PNG is there", || (c.get("CLIPBOARD", "image/png").as_deref() == Some(png)).then_some(()));
        assert!(!c.targets("CLIPBOARD").contains(&"image/jpeg".to_string()));
    }
    let v = crate::examples("connector.json");
    let of = |name: &str| v["image_forms"].as_array().unwrap().iter().find(|c| c["name"] == name).unwrap().clone();
    let animated = of("an animated GIF");
    let gif = base64::engine::general_purpose::STANDARD.decode(animated["data"].as_str().unwrap()).unwrap();
    announce(&mut w, 5, "");
    fetched(
        &s,
        "",
        &[
            (image("image/jpeg", b"jpeg"), b"jpeg"),
            (image("image/png", b"png"), b"png"),
            (image("image/gif", &gif), &gif),
        ],
    );
    assert_eq!(offered(&c, "image/gif"), gif);
    let shown = crate::pixels(&c.get("CLIPBOARD", "image/png").expect("the first frame as a PNG"));
    assert_eq!(shown, animated["frame"]);
}

/// Formatted text of the group is on the clipboard with its plain text.
#[test]
fn writes_a_formatted_text_of_the_group() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    announce(&mut w, 1, "bold");
    fetched(&s, "bold", &[(image("text/html", b"<b>bold</b>"), b"<b>bold</b>")]);
    assert_eq!(offered(&c, "text/html"), b"<b>bold</b>");
    c.holds("bold");
    let _own = Offer::text("after it").own(&s);
    assert_eq!(w.expect("copied").payload, b"after it", "the agent's own write is no copy");
}

/// Files of the group are saved in a folder that only the user opens, and
/// are on the clipboard as a file manager copies them.
#[test]
fn writes_files_of_the_group() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    let received = s.dir.join("cache/cbb/received");
    std::fs::create_dir_all(received.join("copy-of-yesterday")).unwrap();
    let (_a, mut w) = link(&s);
    let c = Client::new(&s);
    announce(&mut w, 1, "a b.txt");
    let data = noise(1_200_000);
    fetched(
        &s,
        "a b.txt",
        &[
            (file("a b.txt", b"hi"), b"hi"),
            (folder("trip"), b""),
            (folder("trip/day 1"), b""),
            (file("trip/day 1/photo.jpg", &data), &data),
            (file("trip/empty", b""), b""),
            (file("trip/com0", b"x"), b"x"),
        ],
    );
    let list = String::from_utf8(offered(&c, "text/uri-list")).unwrap();
    let copies = names(&received);
    assert_eq!(copies.len(), 1, "the folders of earlier agents go: {copies:?}");
    let dir = received.join(&copies[0]);
    assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o077, 0, "others can open the folder");
    assert_eq!(names(&dir), ["a b.txt", "trip"]);
    assert_eq!(std::fs::read(dir.join("a b.txt")).unwrap(), b"hi");
    assert!(std::fs::read(dir.join("trip/day 1/photo.jpg")).unwrap() == data, "the file changed on its way");
    assert_eq!(names(&dir.join("trip")), ["com0_", "day 1", "empty"]);
    assert_eq!(dir.join("a b.txt").metadata().unwrap().permissions().mode() & 0o111, 0, "a file can run");
    let at = dir.display();
    assert_eq!(list, format!("file://{at}/a%20b.txt\r\nfile://{at}/trip\r\n"));
    let gnome = c.get("CLIPBOARD", "x-special/gnome-copied-files").unwrap();
    assert_eq!(String::from_utf8(gnome).unwrap(), format!("copy\nfile://{at}/a%20b.txt\nfile://{at}/trip"));
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), format!("{at}/a b.txt\n{at}/trip").as_bytes());
    // The next copy has a folder of its own; what was pasted from this one
    // may still be read.
    announce(&mut w, 2, "b");
    fetched(&s, "b", &[(file("b", b"2"), b"2")]);
    until("the second copy's folder", || (names(&received).len() == 2).then_some(()));
    assert!(dir.join("a b.txt").exists());
    let _own = Offer::text("after them").own(&s);
    assert_eq!(w.expect("copied").payload, b"after them", "the agent's own writes are no copies");
}

/// A copy that does not arrive whole, or names what it must not, leaves no
/// file, and the clipboard gets the text that stands for it.
#[test]
fn falls_back_to_the_text_of_a_copy() {
    let (s, _x, a, mut w) = linked();
    let c = Client::new(&s);
    let received = s.dir.join("cache/cbb/received");
    let mut seq = 0;
    for (name, parts) in refused_files() {
        seq += 1;
        let text = format!("instead of {name}");
        announce(&mut w, seq, &text);
        fetched(&s, &text, &parts);
        c.holds(&text);
        assert_eq!(names(&received), [""; 0], "{name} left files");
    }
    for (name, parts) in [
        ("an unknown type", vec![(image("image/webp", b"webp"), &b"webp"[..])]),
        ("nothing", vec![]),
        ("more bytes than it says", vec![(json!({"type": "image/png", "size": 2}), b"png")]),
        ("too large a formatted text", vec![(json!({"type": "text/html", "size": (8 << 20) + 1}), b"x")]),
        ("too large an image", vec![(json!({"type": "image/png", "size": (1u64 << 30) + 1}), b"x")]),
    ] {
        seq += 1;
        let text = format!("instead of {name}");
        announce(&mut w, seq, &text);
        fetched(&s, &text, &parts);
        c.holds(&text);
    }
    // The service itself may have nothing to give, or break off.
    announce(&mut w, seq + 1, "its device is away");
    s.service.next("paste_media").answer(json!({"error": "the device is away", "done": true}), b"");
    c.holds("its device is away");
    a.says("the device is away");
    announce(&mut w, seq + 2, "broken off");
    let mut f = s.service.next("paste_media");
    f.more(json!({"kind": "media"}), b"broken off");
    f.more(json!({"part": {"path": "half", "size": 10}}), b"");
    f.more(json!({}), b"half");
    f.close();
    c.holds("broken off");
    assert_eq!(names(&received), [""; 0]);
    // Without a text to stand for it, the clipboard keeps what it had.
    announce(&mut w, seq + 3, "");
    fetched(&s, "", &[]);
    until("the log says that the copy is not written", || {
        (a.log().matches("the copy holds no image or formatted text").count() > 2).then_some(())
    });
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"broken off");
}

/// The parts of a copy, each with its bytes.
type Parts = Vec<(Value, &'static [u8])>;

/// Copies of files that must not be saved.
fn refused_files() -> Vec<(&'static str, Parts)> {
    vec![
        ("a path out of the folder", vec![(file("../x", b"1"), &b"1"[..])]),
        ("a path from the root", vec![(file("/x", b"1"), b"1")]),
        ("a path out of a folder", vec![(folder("d"), b""), (file("d/../../x", b"1"), b"1")]),
        ("a file in no folder", vec![(file("ok", b"1"), b"1"), (file("none/x", b"1"), b"1")]),
        ("a name that Windows reserves", vec![(file("con.txt", b"1"), b"1")]),
        ("a file twice", vec![(file("x", b"1"), b"1"), (file("x", b"2"), b"2")]),
        ("a folder twice", vec![(folder("d"), b""), (folder("d"), b"")]),
        ("a file in place of a folder", vec![(folder("d"), b""), (file("d", b"1"), b"1")]),
        ("more bytes of a file than it says", vec![(json!({"path": "x", "size": 1}), b"12")]),
        ("fewer bytes of a file than it says", vec![(json!({"path": "x", "size": 3}), b"1"), (folder("d"), b"")]),
    ]
}

/// A write that comes while a copy is on its way wins, whatever the copy
/// brings later.
#[test]
fn a_newer_write_wins_over_a_copy_on_its_way() {
    let (s, _x, _a, mut w) = linked();
    let c = Client::new(&s);
    announce(&mut w, 1, "older");
    let mut f = s.service.next("paste_media");
    w.send(&json!({"op": "write", "seq": 2}), b"newer");
    c.holds("newer");
    f.give("older", &[(image("image/png", b"png"), b"png")]);
    assert!(f.read().is_none(), "the agent stopped asking for the older copy");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(c.get("CLIPBOARD", "UTF8_STRING").unwrap(), b"newer");
    // A copy of more than text takes a secret's place, and its time.
    w.send(&json!({"op": "write", "seq": 3, "kind": "secret", "ttl_ms": 1000}), b"hunter2");
    c.holds("hunter2");
    announce(&mut w, 4, "");
    fetched(&s, "", &[(image("image/png", b"png"), b"png")]);
    offered(&c, "image/png");
    std::thread::sleep(Duration::from_millis(1300));
    assert_eq!(c.get("CLIPBOARD", "image/png").unwrap(), b"png");
}

/// Files that another device sent wait at the service: the agent saves each
/// lot in the downloads, under names that are free, and only then tells the
/// service to forget it.
#[test]
fn saves_the_files_that_wait() {
    let (s, _x, a, mut w) = linked();
    let dir = s.downloads();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("photo.png"), b"mine").unwrap();
    w.send(&json!({"op": "files"}), b"");
    s.service.next("files").ok(json!({"value": "01ab", "name": "Phone"}), 0, b"");
    let mut f = s.service.next("paste_media");
    assert_eq!(f.first.s("value"), "01ab");
    f.more(json!({"kind": "media"}), b"");
    for (part, data) in
        [(file("photo.png", b"theirs"), &b"theirs"[..]), (folder("trip"), b""), (file("trip/a", b"A"), b"A")]
    {
        f.more(json!({"part": part}), b"");
        if !data.is_empty() {
            f.more(json!({}), data);
        }
    }
    until("the first file of the lot", || names(&dir).iter().any(|n| n.starts_with('.')).then_some(()));
    assert!(!dir.join("photo (2).png").exists(), "saved before the lot is whole");
    f.ok(json!({}), 0, b"");
    let mut took = s.service.next("files_took");
    assert_eq!(took.first.s("value"), "01ab");
    assert_eq!(names(&dir), ["photo (2).png", "photo.png", "trip"], "before the service forgets them");
    assert_eq!(std::fs::read(dir.join("photo.png")).unwrap(), b"mine");
    assert_eq!(std::fs::read(dir.join("photo (2).png")).unwrap(), b"theirs");
    assert_eq!(std::fs::read(dir.join("trip/a")).unwrap(), b"A");
    took.ok(json!({}), 0, b"");
    // The next lot, until none is left.
    s.service.next("files").ok(json!({"value": "02", "name": "Phone"}), 0, b"");
    s.service.next("paste_media").give("", &[(file("photo.png", b"3"), b"3")]);
    s.service.next("files_took").ok(json!({}), 0, b"");
    s.service.next("files").ok(json!({}), 0, b"");
    assert_eq!(std::fs::read(dir.join("photo (3).png")).unwrap(), b"3");
    a.says("saved 2 files and folders of Phone in the downloads");
    // The clipboard has nothing to do with it.
    assert_eq!(Client::new(&s).owner("CLIPBOARD"), 0);
}

/// A lot that does not arrive whole leaves nothing in the downloads and
/// stays at the service; the next word about it tries again.
#[test]
fn a_lot_that_fails_stays_at_the_service() {
    let (s, _x, a, mut w) = linked();
    for (name, parts) in refused_files() {
        w.send(&json!({"op": "files"}), b"");
        s.service.next("files").ok(json!({"value": "01", "name": "Phone"}), 0, b"");
        let before = a.log().len();
        s.service.next("paste_media").give("", &parts);
        until("the log says why", || a.log()[before..].contains("stay at the service").then_some(()));
        assert_eq!(names(&s.downloads()), [""; 0], "{name} left files");
    }
    assert!(s.service.next_within("files_took", Duration::from_millis(200)).is_none(), "the service forgot them");
    w.send(&json!({"op": "files"}), b"");
    s.service.next("files").ok(json!({"value": "01", "name": "Phone"}), 0, b"");
    s.service.next("paste_media").give("", &[(file("whole", b"1"), b"1")]);
    s.service.next("files_took").ok(json!({}), 0, b"");
    assert_eq!(names(&s.downloads()), ["whole"]);
}

/// A lot whose saving the service did not hear of is not saved twice at
/// once: the agent leaves it until the service speaks of it again.
#[test]
fn a_lot_the_service_did_not_forget_waits_for_its_word() {
    let (s, _x, a, mut w) = linked();
    w.send(&json!({"op": "files"}), b"");
    s.service.next("files").ok(json!({"value": "01", "name": "Phone"}), 0, b"");
    s.service.next("paste_media").give("", &[(file("a", b"1"), b"1")]);
    s.service.next("files_took").answer(json!({"error": "busy", "done": true}), b"");
    a.says("busy");
    assert!(s.service.next_within("files", Duration::from_millis(500)).is_none());
    assert_eq!(names(&s.downloads()), ["a"]);
}

/// The downloads are where the desktop's own settings say.
#[test]
fn saves_where_the_desktop_keeps_downloads() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    std::fs::write(s.dir.join("conf/user-dirs.dirs"), "XDG_DOWNLOAD_DIR=\"$HOME/\u{417}\u{430}\u{433}\"\n").unwrap();
    let (_a, mut w) = link(&s);
    w.send(&json!({"op": "files"}), b"");
    s.service.next("files").ok(json!({"value": "01", "name": "Phone"}), 0, b"");
    s.service.next("paste_media").give("", &[(file("a", b"1"), b"1")]);
    s.service.next_within("files_took", LIMIT).unwrap();
    let dir: PathBuf = s.dir.join("home/\u{417}\u{430}\u{433}/CBB");
    assert_eq!(names(&dir), ["a"]);
}

/// Without a folder for copies, files of the group are refused, and the
/// agent goes on.
#[test]
fn takes_no_files_without_a_cache_folder() {
    let mut s = Session::new();
    let _x = x11::start(&mut s);
    s.unset("XDG_CACHE_HOME");
    s.unset("HOME");
    let a = s.agent();
    let mut w = s.service.watch(0);
    announce(&mut w, 1, "instead of a file");
    fetched(&s, "instead of a file", &[(json!({"path": "a.txt", "size": 2}), b"hi")]);
    Client::new(&s).holds("instead of a file");
    a.says("this clipboard takes no files");
}
