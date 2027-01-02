// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::sync::{Arc, Mutex};

use super::*;
use crate::api::MediaPart;
use crate::engine::service::tests::Fake;
use crate::testing::Folder;

/// The lines and the bytes that came, until the end of the request.
fn taken(stream: &UnixStream) -> Vec<String> {
    let (mut from, mut all) = (BufReader::new(stream), Vec::new());
    loop {
        let mut line = String::new();
        from.read_line(&mut line).unwrap();
        let json: Value = serde_json::from_str(&line).unwrap();
        let mut payload = vec![0; json["len"].as_u64().unwrap() as usize];
        from.read_exact(&mut payload).unwrap();
        all.push(format!("{} {} {}", json["op"].as_str().unwrap(), json["args"], String::from_utf8_lossy(&payload)));
        if json["args"] == json!({ "done": true }) {
            return all;
        }
    }
}

fn files(file: &std::path::Path) -> ClipSendMedia {
    let size = std::fs::metadata(file).unwrap().len();
    let file = MediaPart { path: "box/a.txt".into(), file: file.to_str().unwrap().into(), size, ..Default::default() };
    let parts = vec![MediaPart { path: "box".into(), dir: true, ..Default::default() }, file];
    ClipSendMedia { device: vec![0xab, 0xcd], parts, ..Default::default() }
}

fn end(service: &Fake, files: &ClipSendMedia) -> String {
    match send(UnixStream::connect(&service.socket).unwrap(), files) {
        Ok(()) => "sent".into(),
        Err(Failure::Engine(e)) => format!("{} {:?}", e.code, e.kind()),
        Err(Failure::Away(why, _)) => format!("{why:?}"),
        Err(other) => format!("{other:?}"),
    }
}

#[test]
fn files_go_as_their_bytes() {
    let folder = Folder::new();
    let got: Arc<Mutex<Vec<String>>> = Arc::default();
    let keeps = got.clone();
    let service = Fake::new(move |mut stream| {
        *keeps.lock().unwrap() = taken(&stream);
        stream.write_all(b"{\"ok\":{}}\n").unwrap();
    });
    assert_eq!(end(&service, &files(&folder.file("a", "hello"))), "sent");
    let got: Vec<String> = got.lock().unwrap().iter().map(|l| l.trim_end().to_owned()).collect();
    assert_eq!(
        got,
        [
            r#"send_media {"device":"abcd"}"#,
            r#"part {"part":{"dir":true,"path":"box"}}"#,
            r#"part {"part":{"path":"box/a.txt","size":5}}"#,
            "data {} hello",
            r#"part {"done":true}"#,
        ]
    );
}

#[test]
fn what_the_service_answers_instead() {
    let folder = Folder::new();
    let files = files(&folder.file("a", "hello"));
    let long = "x".repeat(70_000);
    for (answer, goes) in [
        (r#"{"error":"no","why":"no_room"}"#, "command/no_room Refused"),
        (r#"{"error":"no","details":"devices/unknown: x"}"#, "devices/unknown Failed"),
        (r#"{"error":"no","details":7}"#, "service/refused Failed"),
        ("", "Broken"),
        ("{", "Broken"),
        (&long, "Broken"),
    ] {
        let says = answer.to_owned();
        let service = Fake::new(move |mut stream| {
            taken(&stream);
            _ = stream.write_all(says.as_bytes());
        });
        assert_eq!(end(&service, &files), goes, "{answer:.50}");
    }
}

/// It refuses midway, and closes before it read them all.
#[test]
fn a_refusal_midway_is_heard() {
    let folder = Folder::new();
    let big = folder.join("big");
    std::fs::File::create(&big).unwrap().set_len(20 << 20).unwrap();
    let full = Fake::new(|mut stream| {
        stream.write_all(b"{\"error\":\"no\",\"why\":\"too_large\"}\n").unwrap();
        stream.read_exact(&mut [0; 1000]).unwrap();
    });
    assert_eq!(end(&full, &files(&big)), "command/too_large Refused");
    let gone = Fake::new(|mut stream| stream.read_exact(&mut [0; 1000]).unwrap());
    assert_eq!(end(&gone, &files(&big)), "Broken");
}

#[test]
fn files_that_are_gone_meanwhile() {
    let folder = Folder::new();
    let file = folder.file("a", "hello");
    let files = files(&file);
    let service = Fake::new(|mut stream| _ = stream.read_to_end(&mut Vec::new()));
    std::fs::write(&file, "he").unwrap();
    assert_eq!(end(&service, &files), "clip/files Failed");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(end(&service, &files), "clip/files Failed");
}
