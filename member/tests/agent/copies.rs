// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The link between the clipboard of a Windows PC or a Mac and the service:
//! what the agent says of each copy, and what other programs find of the
//! group's. Each system has its own formats, in
//! testdata/agent/clipboard.json.

use std::path::PathBuf;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::computer::{Session, names, until};
#[cfg(target_os = "macos")]
use crate::mac::{Clipboard, FILES, HTML, PNG};
use crate::service::Conn;
#[cfg(windows)]
use crate::windows::{Clipboard, FILES, HTML, PNG};

const SYSTEM: &str = if cfg!(windows) { "windows" } else { "mac" };
const MIB: usize = 1 << 20;

/// This system's examples of what programs copy (read) or of what the agent
/// writes (write).
fn examples(key: &str) -> Vec<Value> {
    crate::examples("clipboard.json")[SYSTEM][key].as_array().unwrap().clone()
}

fn bytes(v: &Value) -> Vec<u8> {
    STANDARD.decode(v.as_str().unwrap()).unwrap()
}

/// Whether got is want: Windows may give a block a little longer than it was
/// made.
fn same(got: &[u8], want: &[u8]) -> bool {
    got == want || cfg!(windows) && got.starts_with(want) && got.len() < want.len() + 16
}

/// The next message about a copy, which is op: what a marked copy holds may
/// be said before it.
fn told(w: &mut Conn, op: &str) -> crate::common::Msg {
    loop {
        let m = w.read().expect("a message about a copy");
        if m.s("op") == op {
            return m;
        }
        assert_eq!((m.s("op"), m.s("kind")), ("clipboard", "secret"), "{:?}", m.h);
    }
}

/// Waits until the agent is done with what was sent: it takes one request
/// after the other, and refuses this one.
fn settled(w: &mut Conn) {
    w.send(&json!({"op": "act", "seq": 99, "name": "nothing", "command": ["nothing"]}), b"");
    let m = w.expect("acted");
    assert_eq!((m.h["seq"].clone(), m.h["refused"].clone()), (json!(99), json!(true)), "{:?}", m.h);
}

/// The write of a text, as the service sends it.
fn write(w: &mut Conn, seq: u64, text: &str) {
    w.send(&json!({"op": "write", "seq": seq}), text.as_bytes());
}

fn write_secret(w: &mut Conn, seq: u64, text: &str, ttl_ms: u64) {
    w.send(&json!({"op": "write", "seq": seq, "kind": "secret", "ttl_ms": ttl_ms}), text.as_bytes());
}

/// The service's word that the group has a copy of more than text, and the
/// copy that the agent fetches.
fn give(s: &Session, w: &mut Conn, seq: u64, text: &str, parts: &[(Value, &[u8])]) {
    w.send(&json!({"op": "write", "seq": seq, "kind": "media"}), text.as_bytes());
    s.service.next("paste_media").give(text, parts);
}

fn holds(s: &Session, text: &str) {
    until(&format!("the clipboard holds {text:?}"), || (s.clipboard.text().as_deref() == Some(text)).then_some(()));
}

fn holds_nothing(s: &Session) {
    until("the clipboard is empty", || s.clipboard.text().is_none().then_some(()));
}

/// The watch request says what the session can do, and nothing of an empty
/// clipboard.
#[test]
fn says_what_the_session_can_do() {
    let Some(s) = Session::new() else { return };
    let (_a, w) = s.link();
    let mut want = json!({"op": "watch", "act": true, "images": true, "files": true, "html": true});
    if cfg!(windows) {
        want["inject"] = json!("desktop");
    }
    assert_eq!((&w.first.h, &w.first.payload[..]), (&want, &b""[..]));
}

/// What the clipboard held before the agent came goes with the watch
/// request.
#[test]
fn says_what_the_clipboard_holds_at_the_start() {
    let Some(s) = Session::new() else { return };
    s.clipboard.put_text("before");
    let (a, w) = s.link();
    assert_eq!((w.first.s("kind"), w.first.s("via"), &w.first.payload[..]), ("text", "copy", &b"before"[..]));
    drop((a, w));
    s.clipboard.put(&[(PNG.into(), b"png".into())]);
    let (_a, w) = s.link();
    assert_eq!((w.first.h["kind"].clone(), &w.first.payload[..]), (Value::Null, &b""[..]), "an image is not said");
}

/// What programs copy goes to the service as the examples say, and a marked
/// copy stays here.
#[test]
fn reads_what_programs_copy() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    let file = s.dir.join("report 1.pdf");
    std::fs::write(&file, b"a report").unwrap();
    for (i, c) in examples("read").iter().enumerate() {
        let name = c["name"].as_str().unwrap();
        let formats: Vec<(String, Vec<u8>)> = c["formats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| match f["format"].as_str().unwrap() {
                // A file has to be there.
                FILES => Clipboard::of_file(&file),
                format => (format.into(), bytes(&f["data"])),
            })
            .collect();
        s.clipboard.put(&formats);
        let want = &c["want"];
        let text = want["text"].as_str().unwrap_or_default();
        let via = if c["remote"] == true { "universal-clipboard" } else { "copy" };
        if c["marked"] == true || want.is_null() {
            // The service may hear what the clipboard holds, never of a copy.
            if c["marked"] == true && !text.is_empty() {
                let m = w.expect("clipboard");
                assert_eq!((m.s("kind"), m.s("via"), &m.payload[..]), ("secret", "copy", text.as_bytes()), "{name}");
            } else {
                // The agent looks at it before the next copy comes.
                std::thread::sleep(Duration::from_millis(1200));
            }
        } else if want["type"].is_null() && want["files"].is_null() && want["html"].is_null() {
            let m = told(&mut w, "copied");
            assert_eq!((m.s("kind"), m.s("via")), ("text", via), "{name}");
            assert_eq!(m.payload, text.as_bytes(), "{name}");
        } else {
            let mut m = s.service.next("copied_media");
            assert_eq!(m.first.payload, text.as_bytes(), "{name}");
            let parts = m.take();
            m.ok(json!({}), 0, b"");
            let [(part, data)] = &parts[..] else { panic!("{name}: {} parts", parts.len()) };
            assert_eq!(part["size"], data.len(), "{name}");
            if let Some(html) = want["html"].as_str() {
                assert_eq!((part["type"].as_str(), &data[..]), (Some("text/html"), html.as_bytes()), "{name}");
            } else if !want["files"].is_null() {
                assert_eq!((part["path"].as_str(), &data[..]), (Some("report 1.pdf"), &b"a report"[..]), "{name}");
            } else {
                assert_eq!(part["type"], want["type"], "{name}");
                if want["data"].is_null() {
                    shows(data, &want["picture"], name);
                } else {
                    assert!(same(data, &bytes(&want["data"])), "{name}: the image changed on its way");
                }
            }
        }
        let next = format!("after copy {i}");
        s.clipboard.put_text(&next);
        assert_eq!(told(&mut w, "copied").payload, next.as_bytes(), "after {name}");
        assert!(s.service.next_within("copied_media", Duration::ZERO).is_none(), "after {name}");
    }
}

/// A PNG shows a picture of the examples, whose colors another decoder may
/// have a little different where near is set.
fn shows(png: &[u8], want: &Value, name: &str) {
    let got = crate::pixels(png);
    assert_eq!((&got["width"], &got["height"]), (&want["width"], &want["height"]), "{name}");
    let near = if want["near"] == true { 40 } else { 0 };
    for (g, w) in bytes(&got["rgba"]).iter().zip(bytes(&want["rgba"])) {
        assert!(g.abs_diff(w) <= near, "{name}: {g} for {w}");
    }
}

/// What the group copied is on the clipboard in every format that programs
/// read it by, and is no copy of its own.
#[test]
fn writes_what_the_group_copied() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    for (i, c) in examples("write").iter().enumerate() {
        let (name, put) = (c["name"].as_str().unwrap(), &c["put"]);
        // Something else, so that what comes is what the agent writes.
        s.clipboard.put_text(&format!("before {i}"));
        told(&mut w, "copied");
        let seq = i as u64 + 1;
        let text = put["text"].as_str().unwrap_or_default();
        if let Some(html) = put["html"].as_str() {
            let part = json!({"type": "text/html", "size": html.len()});
            give(&s, &mut w, seq, text, &[(part, html.as_bytes())]);
        } else if !put["files"].is_null() {
            let part = json!({"path": "a b.txt", "size": 2});
            give(&s, &mut w, seq, text, &[(part, b"hi")]);
        } else if !put["type"].is_null() {
            let data = bytes(&put["data"]);
            give(&s, &mut w, seq, text, &[(json!({"type": put["type"], "size": data.len()}), &data)]);
        } else if put["secret"] == true {
            write_secret(&mut w, seq, text, 600_000);
        } else {
            write(&mut w, seq, text);
        }
        for f in c["formats"].as_array().unwrap() {
            let format = f["format"].as_str().unwrap();
            if format == FILES {
                let files = until(name, || Some(s.clipboard.files()).filter(|f| !f.is_empty()));
                assert_eq!(files.len(), 1, "{name}: {files:?}");
                assert_eq!(std::fs::read(&files[0]).unwrap(), b"hi", "{name}");
                assert_eq!(files[0].file_name().unwrap(), "a b.txt", "{name}");
                continue;
            }
            let want = f["data"].as_str().map(|_| bytes(&f["data"]));
            until(&format!("{name} as {format}"), || {
                let got = s.clipboard.get(format)?;
                want.as_ref().is_none_or(|w| same(&got, w)).then_some(())
            });
        }
        for format in c["without"].as_array().unwrap() {
            let format = format.as_str().unwrap();
            assert!(s.clipboard.get(format).is_none(), "{name} as {format} too");
        }
    }
    s.clipboard.put_text("another program's");
    assert_eq!(told(&mut w, "copied").payload, b"another program's", "the agent's own writes are no copies");
}

/// Another program finds the pictures of an image of the group as they are,
/// and its formatted text by the format's own reader.
#[test]
fn other_programs_read_the_groups_image() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    let of = |v: Value, name: &str| v.as_array().unwrap().iter().find(|c| c["name"] == name).unwrap().clone();
    let animated = of(crate::examples("connector.json")["image_forms"].clone(), "an animated GIF");
    let gif = bytes(&animated["data"]);
    give(&s, &mut w, 1, "", &[(json!({"type": "image/gif", "size": gif.len()}), &gif)]);
    let png = until("the first frame as a PNG", || s.clipboard.get(PNG));
    shows(&png, &animated["frame"], "a GIF");
    give(&s, &mut w, 2, "hi", &[(json!({"type": "text/html", "size": 9}), b"<b>hi</b>")]);
    let html = until("the formatted text", || s.clipboard.get(HTML));
    let html = String::from_utf8(html).unwrap();
    if cfg!(windows) {
        let at = |key: &str| {
            let rest = &html[html.find(key).unwrap_or_else(|| panic!("no {key} in {html}")) + key.len()..];
            rest.lines().next().unwrap().trim().parse::<usize>().unwrap()
        };
        assert_eq!(&html[at("StartFragment:")..at("EndFragment:")], "<b>hi</b>", "{html}");
    } else {
        assert_eq!(html, "<b>hi</b>");
    }
}

/// A small file of very many pixels is refused before anything takes the
/// memory for them, and the copy's text is there instead; a screen's picture
/// is not refused.
#[test]
fn refuses_an_image_too_large_to_open() {
    let Some(s) = Session::new() else { return };
    let (a, mut w) = s.link();
    for (i, c) in crate::examples("windows.json")["image_size"].as_array().unwrap().iter().enumerate() {
        let name = c["name"].as_str().unwrap();
        let data: Vec<u8> = c["data"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|p| bytes(&p["data"]).repeat(p["times"].as_u64().unwrap() as usize))
            .collect();
        let text = format!("picture {i}");
        give(&s, &mut w, i as u64 + 1, &text, &[(json!({"type": c["type"], "size": data.len()}), &data)]);
        holds(&s, &text);
        let image = if c["type"] == "image/jpeg" && !cfg!(windows) { "public.jpeg" } else { PNG };
        assert_eq!(s.clipboard.get(image).is_some(), c["fits"] == true, "{name}\n{}", a.log());
    }
}

/// A copy that the group does not carry stays here: an empty one, one over
/// 1 MiB. The next one goes again, and one of 1 MiB too.
#[test]
fn keeps_what_the_group_does_not_carry() {
    let Some(s) = Session::new() else { return };
    let (a, mut w) = s.link();
    let largest = "x".repeat(MIB);
    s.clipboard.put_text(&largest);
    assert!(told(&mut w, "copied").payload == largest.as_bytes(), "a text of 1 MiB changed on its way");
    for text in [String::new(), "x".repeat(MIB + 1)] {
        s.clipboard.put_text(&text);
        if text.is_empty() {
            std::thread::sleep(Duration::from_millis(1200));
        } else {
            a.says("is not synced: larger than 1 MiB");
        }
        s.clipboard.put_text("the next");
        assert_eq!(told(&mut w, "copied").payload, b"the next", "after {} bytes", text.len());
    }
}

/// A copy names the last write that the clipboard had, and a write that is
/// not newer than the last one is dropped.
#[test]
fn keeps_the_order_of_writes() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    write(&mut w, 5, "five");
    holds(&s, "five");
    write(&mut w, 4, "four");
    write(&mut w, 5, "five again");
    settled(&mut w);
    assert_eq!(s.clipboard.text().as_deref(), Some("five"));
    s.clipboard.put_text("a copy");
    assert_eq!(told(&mut w, "copied").h["seq"], 5);
    write(&mut w, 6, "six");
    holds(&s, "six");
}

/// A secret leaves the clipboard when its time is over, and not when
/// something else is there by then.
#[test]
fn gives_a_secret_up() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    write_secret(&mut w, 1, "hunter2", 3000);
    holds(&s, "hunter2");
    holds_nothing(&s);
    write_secret(&mut w, 2, "hunter3", 300);
    write(&mut w, 3, "a text");
    std::thread::sleep(Duration::from_millis(1000));
    assert_eq!(s.clipboard.text().as_deref(), Some("a text"));
    write_secret(&mut w, 4, "hunter4", 3000);
    holds(&s, "hunter4");
    s.clipboard.put_text("the person's own");
    assert_eq!(told(&mut w, "copied").payload, b"the person's own");
    std::thread::sleep(Duration::from_millis(3500));
    assert_eq!(s.clipboard.text().as_deref(), Some("the person's own"));
}

/// A service that goes does not keep a secret in the clipboard, and the
/// agent links again with what the clipboard holds.
#[test]
fn links_again_when_the_service_comes_back() {
    let Some(s) = Session::new() else { return };
    let (a, mut w) = s.link();
    write_secret(&mut w, 9, "hunter2", 2000);
    holds(&s, "hunter2");
    w.close();
    a.says("cbb: the service connection ended: ");
    holds_nothing(&s);
    let mut w = s.service.watch(0);
    write(&mut w, 1, "one");
    holds(&s, "one");
    w.close();
    let w = s.service.watch(0);
    assert_eq!((w.first.s("kind"), &w.first.payload[..]), ("text", &b"one"[..]));
}

/// Files of the group go into a folder of the user's own, several with their
/// folders, and the folders of earlier agents go.
#[test]
fn keeps_the_groups_files_in_a_folder_of_its_own() {
    let Some(s) = Session::new() else { return };
    std::fs::create_dir_all(s.received().join("copy-of-yesterday")).unwrap();
    let (_a, mut w) = s.link();
    let parts: [(Value, &[u8]); 3] = [
        (json!({"path": "trip", "dir": true}), b""),
        (json!({"path": "trip/day 1", "dir": true}), b""),
        (json!({"path": "trip/day 1/photo.jpg", "size": 5}), b"photo"),
    ];
    give(&s, &mut w, 1, "trip", &parts);
    let files: Vec<PathBuf> = until("the folder", || Some(s.clipboard.files()).filter(|f| !f.is_empty()));
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(std::fs::read(files[0].join("day 1").join("photo.jpg")).unwrap(), b"photo");
    let copies = names(&s.received());
    assert_eq!(copies.len(), 1, "the folders of earlier agents go: {copies:?}");
    assert!(files[0].starts_with(s.received().join(&copies[0])), "{files:?}");
}

/// The user's own command runs, and only the one that the user set.
#[test]
fn runs_only_the_users_own_commands() {
    let Some(s) = Session::new() else { return };
    let (_a, mut w) = s.link();
    let out = s.dir.join("ran");
    let out_name = out.to_str().unwrap();
    let make = if cfg!(windows) { json!(["cmd", "/c", "mkdir", out_name]) } else { json!(["/bin/mkdir", out_name]) };
    let mut act = |command: &Value| {
        w.send(&json!({"op": "act", "seq": 5, "name": "lights", "command": command}), b"");
        w.expect("acted")
    };
    let m = act(&make);
    assert!(m.h["refused"] == true && m.error().contains("runs only the commands its user set"), "{:?}", m.h);
    s.setting("own-actions.json", &json!({"lights": make}).to_string());
    assert_eq!(act(&json!(["other"])).h["refused"], true);
    assert!(!out.exists());
    assert_eq!(act(&make).h, json!({"op": "acted", "seq": 5}));
    assert!(out.exists());
}
