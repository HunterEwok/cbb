// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The forms of the desktops of Linux and FreeBSD, by the examples in
//! testdata/agent.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{Scratch, examples, raw, text};
use crate::agent::desktop::files::{file_data, file_paths};
use crate::agent::desktop::html::html_text;
use crate::agent::desktop::system::xdg_downloads;
use crate::agent::desktop::wayland_paste::{keymap, keysym_name};
use crate::agent::desktop::x11_paste::rune_keysym;
use crate::mediafile;

#[test]
fn finds_the_downloads() {
    use std::os::unix::ffi::OsStringExt as _;
    for c in examples("downloads.json", "xdg_downloads") {
        let got = xdg_downloads(&raw(&c["conf"]), Path::new(text(&c["home"])));
        let want = Some(raw(&c["want"])).filter(|w| !w.is_empty());
        assert_eq!(got.map(|p| p.into_os_string().into_vec()), want, "{c}");
    }
}

#[test]
fn reads_the_paths_of_copied_files() {
    use std::os::unix::ffi::OsStrExt as _;
    for c in examples("desktop.json", "file_paths") {
        let got: Vec<Vec<u8>> =
            file_paths(text(&c["type"]), &raw(&c["data"])).iter().map(|p| p.as_os_str().as_bytes().to_vec()).collect();
        let want: Vec<Vec<u8>> = c["want"].as_array().unwrap().iter().map(raw).collect();
        assert_eq!(got, want, "{c}");
    }
}

#[test]
fn offers_the_paths_of_files() {
    use std::os::unix::ffi::OsStringExt as _;
    for c in examples("desktop.json", "file_data") {
        let paths: Vec<PathBuf> =
            c["paths"].as_array().unwrap().iter().map(|p| std::ffi::OsString::from_vec(raw(p)).into()).collect();
        let mut got = file_data(&paths, text(&c["key"]));
        got.sort();
        let want: Vec<(String, Vec<u8>)> =
            c["want"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), raw(v))).collect();
        assert_eq!(got, want, "{c}");
    }
}

#[test]
fn reads_formatted_text_in_any_encoding() {
    for c in examples("desktop.json", "html_text") {
        assert_eq!(html_text(&raw(&c["data"])), raw(&c["want"]), "{c}");
    }
}

#[test]
fn names_the_keys_of_characters() {
    for c in examples("desktop.json", "keysyms") {
        let ch = text(&c["char"]).chars().next().unwrap();
        assert_eq!(
            (keysym_name(ch).as_str(), u64::from(rune_keysym(ch))),
            (text(&c["name"]), c["sym"].as_u64().unwrap())
        );
    }
}

#[test]
fn makes_a_keymap() {
    for c in examples("desktop.json", "keymap") {
        let syms: Vec<String> = c["syms"].as_array().unwrap().iter().map(|s| text(s).to_string()).collect();
        assert_eq!(keymap(&syms), text(&c["want"]));
    }
}

/// The names of the examples are ones that a folder of Windows or of a Mac
/// cannot hold.
#[test]
fn collects_a_copy_of_files() {
    let dir = Scratch::new();
    for e in examples("mediafile.json", "collect.entries") {
        let at = dir.path().join(text(&e["path"]));
        match text(&e["kind"]) {
            "dir" => std::fs::create_dir(at).unwrap(),
            "file" => std::fs::write(at, vec![b'x'; e["size"].as_u64().unwrap() as usize]).unwrap(),
            _ => std::os::unix::fs::symlink(dir.path().join(text(&e["to"])), at).unwrap(),
        }
    }
    let mut refused = 0;
    for c in examples("mediafile.json", "collect.cases") {
        let paths: Vec<PathBuf> = c["paths"].as_array().unwrap().iter().map(|p| dir.path().join(text(p))).collect();
        let got = mediafile::collect(&paths);
        if c["want"].is_null() {
            assert!(got.is_err(), "{}", c["paths"]);
            refused += 1;
            continue;
        }
        let (parts, skipped) = got.unwrap_or_else(|e| panic!("{}: {e:?}", c["paths"]));
        let parts: Vec<Value> = parts
            .iter()
            .map(|(p, _)| json!({"path": p.path, "kind": if p.dir { "dir" } else { "file" }, "size": p.size}))
            .collect();
        assert_eq!(json!({"parts": parts, "skipped": skipped}), c["want"], "{}", c["paths"]);
    }
    assert!(refused > 0);
}

/// A pipe has no end to read to: one that the user copied is refused, and one
/// in a copied folder stays behind.
#[test]
fn collects_no_pipe() {
    let dir = Scratch::new();
    let trip = dir.path().join("trip");
    std::fs::create_dir(&trip).unwrap();
    let pipe = trip.join("pipe");
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let e = mediafile::collect(std::slice::from_ref(&pipe)).unwrap_err();
    assert!(e.for_log().contains("not a file or a folder"), "{}", e.for_log());
    let (parts, skipped) = mediafile::collect(&[trip]).unwrap();
    assert_eq!((parts.len(), skipped), (1, 1));
}
