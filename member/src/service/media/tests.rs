// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files on the control socket, with the service on the test group.

use super::*;
use cbb_core::media::Manifest;
use cbb_engine::cpb::content::Shelf;
use world::{HOST, ONE, TWO, World};

fn message(op: &str) -> Header {
    Header { op: op.into(), ..Default::default() }
}

/// What a client sends after its request: each part with its bytes, in two
/// messages, and the end.
fn stream(parts: &[(control::Part, &[u8])]) -> Vec<u8> {
    let mut wire = Vec::new();
    let mut put = |h: Header, bytes: &[u8]| control::write(&mut wire, &Message::new(h, bytes.to_vec())).unwrap();
    for (p, bytes) in parts {
        put(Header { part: Some(p.clone()), ..message("part") }, &[]);
        for half in [&bytes[..bytes.len() / 2], &bytes[bytes.len() / 2..]] {
            if !half.is_empty() {
                put(message("data"), half);
            }
        }
    }
    put(Header { done: true, ..message("part") }, &[]);
    wire
}

fn part(kind: &str, path: &str, size: usize) -> control::Part {
    control::Part { kind: kind.into(), path: path.into(), size: size as i64, ..Default::default() }
}

fn copy(w: &World, op: &str, text: &str, wire: &[u8]) -> Result<()> {
    let mut sends = true;
    let copied = w.svc.copy_media(&Message::new(message(op), text.into()), &mut control::Reader::new(wire), &mut sends);
    assert!(!sends || copied.is_err());
    copied
}

/// A part with its bytes.
type Given = (control::Part, Vec<u8>);

/// What `paste_media` gave: the text, and each part with its bytes.
fn paste(w: &World, copy: &str) -> Result<(String, Vec<Given>)> {
    let mut wire = Vec::new();
    w.svc.paste_media(&mut wire, copy)?;
    let mut r = control::Reader::new(wire.as_slice());
    let first = r.read()?.unwrap();
    assert_eq!((first.header.op.as_str(), first.header.kind.as_str()), ("reply", "media"));
    let mut parts: Vec<Given> = Vec::new();
    loop {
        let m = r.read()?.unwrap();
        match m.header.part {
            _ if m.header.done => return Ok((String::from_utf8(first.payload).unwrap(), parts)),
            Some(p) => parts.push((p, Vec::new())),
            None => parts.last_mut().unwrap().1.extend(m.payload),
        }
    }
}

fn why(r: Result<impl Sized>) -> String {
    r.err().expect("it is refused").message().to_owned()
}

fn current(w: &World, device: usize) -> Option<Arc<Manifest>> {
    w.group.members[device].as_ref()?.current()?.media.clone()
}

#[test]
fn files_copied_here_go_to_the_group_and_into_the_clipboard() {
    let mut w = World::with("media-copy", ONE, &[HOST, TWO]);
    assert_eq!(why(paste(&w, "")), "the clipboard holds no images or files");
    let long = vec![9; (2 << 20) + 7];
    let folder = control::Part { dir: true, ..part("", "Trip", 0) };
    let parts = [(folder, &b""[..]), (part("", "Trip/one?.bin", long.len()), &long), (part("", "none", 0), b"")];
    copy(&w, "copy_media", "", &stream(&parts)).unwrap();
    let list = w.until("the others have the list", |w| current(w, HOST).filter(|_| current(w, TWO).is_some()));
    assert_eq!(list.parts.iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["Trip", "Trip/one_.bin", "none"]);
    let write = w.svc.pending.lock().unwrap().clone().expect("a write waits for the desktop");
    assert_eq!((write.kind, write.text.as_str()), (Kind::Media, ""));
    assert!(w.svc.clipboard.still(&write.text, write.kind));

    let (text, got) = paste(&w, "").unwrap();
    assert_eq!((text.as_str(), got.len(), got[0].0.dir), ("", 3, true));
    assert!(got[1].1 == long && got[2].1.is_empty());

    // An image a watcher reports goes once, and is written nowhere.
    let png = [(part("image/png", "", 4), &b"\x89PNG"[..])];
    copy(&w, "copied_media", "a cat", &stream(&png)).unwrap();
    let cat = w.until("the image", |w| current(w, HOST).filter(|m| !m.files()));
    let latest = w.svc.next_write();
    copy(&w, "copied_media", "a cat", &stream(&png)).unwrap();
    assert_eq!((w.svc.next_write(), current(&w, HOST)), (latest + 1, Some(cat.clone())));
    assert_eq!(w.ask(message("paste")).unwrap().payload, b"a cat");
    assert_eq!(paste(&w, "").unwrap().1[0].1, b"\x89PNG");

    // An image alone is no text.
    copy(&w, "copied_media", "", &stream(&[(part("image/png", "", 4), &b"\x89PNH"[..])])).unwrap();
    let no_text = "the clipboard holds images or files without a text; cbb paste -o DIR saves them";
    assert_eq!(why(w.ask(message("paste"))), no_text);
    let newest = |m: &Arc<Manifest>| m.parts.len() == 1 && *m != cat;
    w.until("the image alone", |w| current(w, TWO).filter(newest));

    // A newer text of the group takes its place.
    w.group.now += 1_000;
    w.group.copy(TWO, "newer");
    w.until("the text", |w| w.svc.clipboard.still("newer", Kind::Text).then_some(()));
    assert_eq!(why(paste(&w, "")), "the clipboard holds no images or files");
}

#[test]
fn images_of_another_device_come_when_a_program_asks() {
    let mut w = World::with("media-paste", ONE, &[HOST, TWO]);
    let shelf = Shelf::new(w.dir.join("two"));
    std::fs::create_dir_all(w.dir.join("two")).unwrap();
    w.group.member(TWO).gives(Box::new(shelf.clone()));
    let give = |w: &mut World, bytes: &[u8]| {
        let mut o = shelf.outgoing(u64::MAX).unwrap();
        o.part("image/png", "").unwrap();
        o.write(bytes).unwrap();
        let (now, list) = (w.group.now, shelf.put(o).unwrap());
        w.group.member(TWO).media(now, String::from("a dog").into(), list).unwrap()
    };
    let id = give(&mut w, b"a dog's picture");
    let watcher = w.until("the write", |w| w.svc.pending.lock().unwrap().clone());
    assert_eq!((watcher.kind, watcher.text.as_str()), (Kind::Media, "a dog"));
    assert!(w.said("a copy of 1 images or files, 15 bytes, from device 2"));
    // The whole way, with the others at work meanwhile.
    let fetched = |w: &mut World, copy: &str| {
        let (svc, copy) = (w.svc.clone(), copy.to_owned());
        let asked = std::thread::spawn(move || {
            let mut wire = Vec::new();
            svc.paste_media(&mut wire, &copy).map(|()| wire)
        });
        w.until("the answer", |_| asked.is_finished().then_some(()));
        asked.join().unwrap()
    };
    let wire = fetched(&mut w, "").unwrap();
    assert!(wire.windows(15).any(|b| b == b"a dog's picture"));
    assert_eq!(paste(&w, &cbb_core::bytes::hex(&id.0)).unwrap().0, "a dog", "by its ID, as a remote paste asks");
    assert_eq!(why(paste(&w, "0102")), "This copy is no longer the group's current copy.");

    // One larger than this computer takes is not fetched, and status says so.
    w.svc.limits.lock().unwrap().home = 20;
    w.group.now += 1_000;
    give(&mut w, b"a picture of a larger dog");
    w.until("the next write", |w| w.svc.pending.lock().unwrap().clone().filter(|n| n.seq > watcher.seq));
    let large =
        "the copy is larger than this device's limit of 20 bytes; cbb config max-copy SIZE raises it, up to 1 GiB";
    assert_eq!(why(paste(&w, "")), large);
    assert_eq!(w.svc.status().unwrap().media.unwrap().failed, large);
}

#[test]
fn a_watcher_gets_what_its_clipboard_takes() {
    let of = |parts: &[(&str, bool)], text: &str| WriteReq {
        text: text.into(),
        kind: Kind::Media,
        media: Some(Forms::of(parts.iter().copied())),
        via: Via::Copy,
        seq: 1,
        ttl: None,
    };
    let images = Forms { images: true, ..Default::default() };
    let got = |w: &WriteReq, takes| w.to(takes).map(|w| (w.kind, w.media.is_some(), w.text));
    let whole = |text: &str| Some((Kind::Media, true, text.to_owned()));
    let page = of(&[("image/png", false), ("text/html", false)], "a page");
    assert_eq!(got(&page, images), whole("a page"));
    assert_eq!(got(&page, Forms { html: true, ..Default::default() }), whole("a page"));
    assert_eq!(got(&page, Forms::default()), Some((Kind::Text, false, "a page".into())));
    let files = of(&[("", true)], "");
    assert_eq!(got(&files, images), None, "no text to write");
    assert_eq!(got(&files, Forms { files: true, ..Default::default() }), whole(""));
    let text = WriteReq { kind: Kind::Text, media: None, ..page };
    assert_eq!(got(&text, Forms::default()), Some((Kind::Text, false, "a page".into())));
}

#[test]
fn a_copy_that_does_not_come_as_said_is_refused() {
    let w = World::with("media-bad", ONE, &[HOST]);
    let one = |p: control::Part, bytes: &[u8]| copy(&w, "copy_media", "", &stream(&[(p, bytes)]));
    let said = "the bytes of a part did not come as said";
    assert_eq!(why(one(part("image/png", "", 1), b"four")), said);
    assert_eq!(why(one(part("image/png", "", 9), b"four")), said);
    assert_eq!(why(one(control::Part { size: -1, ..part("image/png", "", 0) }, b"")), "a part without its description");
    assert_eq!(why(copy(&w, "copy_media", "", &stream(&[]))), "the copy has no parts");
    assert_eq!(why(copy(&w, "copy_media", "", b"")), "the copy ended before its last part");
    let mut wire = Vec::new();
    control::write(&mut wire, &Message::new(message("data"), Vec::new())).unwrap();
    assert_eq!(why(copy(&w, "copy_media", "", &wire)), "expected a part, got \"data\"");
    w.svc.limits.lock().unwrap().home = 1 << 20;
    assert!(why(one(part("image/png", "", (1 << 20) + 1), b"")).contains("this device's limit of 1 MiB"));
    assert!(one(part("image/x-other", "", 1), b"x").is_err());
    let alone = World::alone("media-alone");
    assert_eq!(
        why(copy(&alone, "copied_media", "", &stream(&[]))),
        "this device is in no group; run cbb new here to start one, or cbb pair to join one"
    );
}
