// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files on the control socket, with the service on the test group.

use super::*;
use cbb_api::v1::event::Event as E;
use cbb_core::bus::command::Outcome;
use cbb_core::bus::member::Event;
use cbb_core::bus::message::{Arrived, Purpose};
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

/// Images and files that somebody copies go into this computer's own clipboard,
/// and to no other device.
#[test]
fn files_copied_here_stay_here() {
    let mut w = World::with("media-copy", ONE, &[HOST, TWO]);
    assert_eq!(why(paste(&w, "")), "the clipboard holds no images or files");
    let long = vec![9; (2 << 20) + 7];
    let folder = control::Part { dir: true, ..part("", "Trip", 0) };
    let parts = [(folder, &b""[..]), (part("", "Trip/one?.bin", long.len()), &long), (part("", "none", 0), b"")];
    copy(&w, "copy_media", "", &stream(&parts)).unwrap();
    let write = w.svc.pending.lock().unwrap().clone().expect("a write waits for the desktop");
    assert_eq!((write.kind, write.text.as_str()), (Kind::Media, ""));
    assert!(w.svc.clipboard.still(&write.text, write.kind));

    let (text, got) = paste(&w, "").unwrap();
    assert_eq!((text.as_str(), got.len(), got[0].0.dir), ("", 3, true));
    assert_eq!(got.iter().map(|p| p.0.path.as_str()).collect::<Vec<_>>(), ["Trip", "Trip/one_.bin", "none"]);
    assert!(got[1].1 == long && got[2].1.is_empty());

    // An image a watcher reports is written nowhere.
    let png = [(part("image/png", "", 4), &b"\x89PNG"[..])];
    let latest = || *w.svc.latest.lock().unwrap();
    let before = latest();
    copy(&w, "copied_media", "a cat", &stream(&png)).unwrap();
    assert_eq!(latest(), before);
    assert_eq!(w.ask(message("paste")).unwrap().payload, b"a cat");
    assert_eq!(paste(&w, "").unwrap().1[0].1, b"\x89PNG");

    // Unless a write that its clipboard did not have yet is going over it.
    assert!(before > 0);
    let png = [(part("image/png", "", 4), &b"\x89PNI"[..])];
    let late = Header { seq: before - 1, ..message("copied_media") };
    let mut sends = true;
    let wire = stream(&png);
    w.svc.copy_media(&Message::new(late, Vec::new()), &mut control::Reader::new(wire.as_slice()), &mut sends).unwrap();
    assert_eq!(latest(), before + 1);

    // An image alone is no text.
    copy(&w, "copied_media", "", &stream(&[(part("image/png", "", 4), &b"\x89PNH"[..])])).unwrap();
    let no_text = "the clipboard holds images or files without a text; cbb paste -o DIR saves them";
    assert_eq!(why(w.ask(message("paste"))), no_text);
    assert_eq!((w.group.shown(HOST), w.group.shown(TWO)), (None, None));

    // A newer text of the group takes its place.
    w.group.now += 1_000;
    w.group.copy(TWO, "newer");
    w.until("the text", |w| w.svc.clipboard.still("newer", Kind::Text).then_some(()));
    assert_eq!(why(paste(&w, "")), "the clipboard holds no images or files");
}

/// `cbb send -on`: the answer comes once the other device has said how it went.
#[test]
fn files_go_to_one_device() {
    let mut w = World::with("media-send", ONE, &[HOST, TWO]);
    let now = w.group.now;
    w.group.member(TWO).takes_files(now, true);
    let send = |w: &World, device: &str| {
        let (svc, h) = (w.svc.clone(), Header { device: device.into(), ..message("send_media") });
        let wire = stream(&[(part("", "none", 0), b"")]);
        std::thread::spawn(move || {
            let mut sends = true;
            svc.take_media(
                &Message::new(h, Vec::new()),
                &mut control::Reader::new(wire.as_slice()),
                By::default(),
                &mut sends,
            )
        })
    };
    for (how, end) in [(Arrived::Saved, Ok("device 2")), (Arrived::NoRoom, Err("still keeps files"))] {
        let asked = send(&w, "device 2");
        let (id, media) = w.until("the offer", |w| {
            w.group.events[TWO].drain(..).find_map(|e| match e {
                Event::Offer { id, media, purpose: Purpose::Files, .. } => Some((id, media)),
                _ => None,
            })
        });
        assert_eq!(media.parts[0].path, "none");
        let me = w.group.ids[ONE];
        w.group.member(TWO).arrived(now, me, id, how).unwrap();
        w.until("the answer", |_| asked.is_finished().then_some(()));
        let ended = asked.join().unwrap();
        match end {
            Ok(name) => assert_eq!(ended.unwrap().header.name, name),
            Err(said) => assert!(why(ended).contains(said)),
        }
    }
    let ended = |w: &mut World, device: &str| {
        let asked = send(w, device);
        w.until("the answer", |_| asked.is_finished().then_some(()));
        why(asked.join().unwrap())
    };
    assert_eq!(ended(&mut w, "desk"), "files go to another device; this one has them");
    assert!(ended(&mut w, "nobody").contains("nobody"));
    assert!(!ended(&mut w, "device 0").is_empty(), "it takes no files");
}

/// How far files are that one user sends is for the programs of that user alone; the
/// command that sends them hears it too when it asks.
#[cfg(unix)]
#[test]
fn only_their_sender_hears_how_far_files_are() {
    let mut w = World::with("media-moves", ONE, &[HOST, TWO]);
    let (me, other) = (Some(1000), Some(1001));
    let hears = |rx: &mpsc::Receiver<api::Event>| -> Vec<Vec<api::FilesMoving>> {
        let list = |e: api::Event| if let Some(E::ClipFilesMoving(m)) = e.event { Some(m.moving) } else { None };
        rx.try_iter().filter_map(list).collect()
    };
    let now = w.group.now;
    w.group.member(TWO).takes_files(now, true);
    let (mine, others, unknown) = (w.svc.subscribe(me), w.svc.subscribe(other), w.svc.subscribe(None));
    let (ours, theirs) = crate::sys::UnixStream::pair().unwrap();
    let long = vec![7; 100_000];
    let (svc, h) = (w.svc.clone(), Header { device: "device 2".into(), ..message("send_media") });
    let wire = stream(&[(part("", "long", long.len()), &long)]);
    let by = By { who: me, hears: Some(ours) };
    let asked = std::thread::spawn(move || {
        svc.take_media(&Message::new(h, Vec::new()), &mut control::Reader::new(wire.as_slice()), by, &mut true)
    });
    let id = w.until("the offer", |w| {
        w.group.events[TWO].drain(..).find_map(|e| if let Event::Offer { id, .. } = e { Some(id) } else { None })
    });
    let first = w.until("its user hears of them", |_| hears(&mine).pop());
    assert_eq!((first.len(), &first[0].id[..], first[0].done, first[0].total), (1, &id.0[..], 0, 100_000));
    let listed = |who| w.svc.sendings.heard_by(who, &w.svc.engine().moving()).len();
    assert_eq!([listed(me), listed(other), listed(None)], [1, 0, 0]);
    let late = w.svc.subscribe(me);

    let sha256 = cbb_core::bytes::sha256(&long);
    struct Away;
    impl cbb_core::bus::content::Sink for Away {
        fn write(&mut self, _: usize, _: &[u8]) -> Result<(), cbb_core::bus::records::RecordError> {
            Ok(())
        }
        fn end(&mut self, _: Result<(), cbb_core::bus::error::Error>) {}
    }
    let (source, item) = (w.group.ids[ONE], cbb_core::bus::content::Item { sha256, size: 100_000 });
    w.group.member(TWO).fetch(now, source, vec![item], Box::new(Away));
    w.until("they are there", |_| hears(&mine).pop().filter(|l| l[0].done == 99_999));
    w.group.member(TWO).arrived(now, source, id, Arrived::Saved).unwrap();
    w.until("the answer", |_| asked.is_finished().then_some(()));
    asked.join().unwrap().unwrap();
    for rx in [&mine, &late] {
        w.until("its user hears of the end", |_| hears(rx).pop().filter(|l| l.is_empty()));
    }
    assert_eq!((hears(&others), hears(&unknown)), (vec![], vec![]), "nor that somebody sends something");
    let mut told = control::Reader::new(theirs);
    let mut moved = Vec::new();
    while let Some(m) = told.read().unwrap() {
        moved.push(m.header.moved.unwrap());
    }
    let (first, last) = (moved[0], moved[moved.len() - 1]);
    assert_eq!((first.done, last.done, last.total), (0, 99_999, 100_000));
}

/// Files of another device wait here until somebody saves them.
#[test]
fn files_of_another_device_wait_until_somebody_saves_them() {
    let mut w = World::with("media-files", ONE, &[HOST, TWO]);
    let next = |w: &World| w.ask(message("files")).unwrap().header;
    assert_eq!(next(&w).value, "");
    let shelf = w.shelf(TWO);
    let given = |w: &mut World, bytes: &[u8]| {
        let mut o = shelf.outgoing(u64::MAX).unwrap();
        o.part("", "Trip/dog.png").unwrap();
        o.write(bytes).unwrap();
        let list = shelf.put(o).unwrap();
        w.given(TWO, |m, now, me, end| m.send_files(now, me, &list, end).unwrap())
    };
    assert_eq!(given(&mut w, b"a dog's picture"), Outcome::Done);
    assert!(w.said("1 files from device 2 wait here"));
    let first = next(&w);
    assert_eq!((first.name.as_str(), first.value.len()), ("device 2", 32));
    let (_, got) = paste(&w, &first.value).unwrap();
    assert_eq!((got.len(), got[0].0.path.as_str(), got[0].1.as_slice()), (1, "Trip/dog.png", &b"a dog's picture"[..]));
    let took = Header { value: first.value.clone(), ..message("files_took") };
    // Two may save them at once.
    for _ in 0..2 {
        w.ask(took.clone()).unwrap();
    }
    assert_eq!(next(&w).value, "");
    assert_eq!(why(paste(&w, &first.value)), "This copy is no longer the group's current copy.");

    // One larger than this computer takes does not come.
    w.svc.limits.lock().unwrap().home = 1 << 10;
    w.svc.carries_changed();
    w.until("a larger one is refused", |w| {
        matches!(given(w, &[7; 2000]), Outcome::Refused { word, .. } if word == "too_large").then_some(())
    });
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
