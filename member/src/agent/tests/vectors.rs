// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The examples in testdata/agent: inputs, and what the agent answers.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use super::Scratch;
use crate::agent::connector::{How, Item, report};
use crate::agent::desktop::files::{file_data, file_paths};
use crate::agent::desktop::html::html_text;
use crate::agent::desktop::system::xdg_downloads;
use crate::agent::desktop::wayland_paste::{keymap, keysym_name};
use crate::agent::desktop::x11_paste::rune_keysym;
use crate::agent::media::{Image, image_forms};
use crate::agent::put_in::{Ways, put_in};
use crate::agent::remote_apps::remote_app;
use crate::control::Part;
use crate::error::Error;
use crate::fail::Fail;
use crate::mediafile;

/// The examples under key in the file name.
fn examples(name: &str, key: &str) -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/agent").join(name);
    let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let list = key.split('.').fold(&file, |v, k| &v[k]).as_array().unwrap();
    assert!(!list.is_empty());
    list.clone()
}

/// Bytes as the examples write them: a string where they are UTF-8, else
/// {"b64": "..."}.
fn raw(v: &Value) -> Vec<u8> {
    match v {
        Value::String(s) => s.clone().into_bytes(),
        v => STANDARD.decode(text(&v["b64"])).unwrap(),
    }
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("no string: {v}"))
}

fn flag(v: &Value) -> bool {
    v.as_bool().unwrap_or_else(|| panic!("no boolean: {v}"))
}

/// A text of the examples, its piece so many times over.
fn repeated(v: &Value) -> Vec<u8> {
    raw(&v["text"]).repeat(v["times"].as_u64().unwrap() as usize)
}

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

/// An example with remote set is of a copy that Windows or the Mac marks as
/// another device's; no board here knows one.
#[test]
fn reports_a_copied_text() {
    let mut seen = 0;
    for c in examples("connector.json", "report") {
        if flag(&c["remote"]) {
            continue;
        }
        seen += 1;
        let t = repeated(&c["text"]);
        let got = report(text(&c["op"]), Item::text(&t, flag(&c["secret"])));
        if let Some(m) = &got {
            assert_eq!(m.payload, t);
        }
        let got = got.map_or(Value::Null, |m| json!({"op": m.header.op, "kind": m.header.kind, "via": m.header.via}));
        assert_eq!(got, c["want"], "{} of {} bytes, secret {}", c["op"], t.len(), c["secret"]);
    }
    assert!(seen >= 32);
}

/// Nothing reads the focused field on Linux and FreeBSD, so the examples with
/// one are not for this agent.
#[test]
fn puts_a_text_in() {
    let mut seen = 0;
    for c in examples("connector.json", "put_in") {
        seen += 1;
        let did = RefCell::new(Vec::new());
        let f = &c["field"];
        let (held, was_read) = (RefCell::new(String::new()), Cell::new(false));
        let field = || {
            was_read.set(true);
            (flag(&f["ok"]) && !flag(&f["secure"])).then(|| held.borrow().clone())
        };
        let paste = || {
            did.borrow_mut().push("paste");
            if !f.is_null() && flag(&f["takes"]) {
                held.borrow_mut().push_str("pasted");
            }
            match text(&c["paste_fails"]) {
                "" => Ok(()),
                "error" => Err(Fail::Failed(Error::msg("no clipboard"))),
                _ => Err(Fail::Refused { why: "locked", reason: "locked".into() }),
            }
        };
        let typed = || {
            did.borrow_mut().push("type");
            Ok(())
        };
        let remote = || flag(&c["remote"]);
        let w = Ways {
            paste: &paste,
            typed: if flag(&c["types"]) { Some(&typed) } else { None },
            remote: Some(&remote),
            field: if f.is_null() { None } else { Some(&field) },
        };
        let how = How {
            method: text(&c["method"]).into(),
            enter: false,
            secret: flag(&c["secret"]),
            grant: String::new(),
            enter_allowed: flag(&c["enter_allowed"]),
            no_lock_check: false,
        };
        let (result, reason, why) = match put_in(&w, &String::from_utf8(repeated(&c["text"])).unwrap(), &how) {
            Ok(()) => ("", String::new(), ""),
            Err(Fail::Refused { why, reason }) => ("refused", reason, why),
            Err(Fail::Failed(_)) => ("error", String::new(), ""),
        };
        let got =
            json!({"did": did.into_inner(), "result": result, "reason": reason, "why": why, "read": was_read.get()});
        assert_eq!(got, c["want"], "{}", c["name"]);
    }
    assert!(seen >= 20);
}

#[test]
fn knows_the_windows_of_other_computers() {
    for c in examples("connector.json", "remote_app") {
        assert_eq!(remote_app(text(&c["name"])), flag(&c["want"]), "{}", c["name"]);
    }
}

#[test]
fn saves_under_a_free_name() {
    let dir = Scratch::new();
    for c in examples("connector.json", "free_name") {
        let at = mediafile::free_name(dir.path(), text(&c["name"]));
        assert_eq!(at, dir.path().join(text(&c["want"])), "{}", c["name"]);
        std::fs::write(at, b"").unwrap();
    }
}

#[test]
fn offers_an_image_in_its_forms() {
    for c in examples("connector.json", "image_forms") {
        let data = Arc::new(STANDARD.decode(text(&c["data"])).unwrap());
        let forms = image_forms(&Image { kind: text(&c["type"]).into(), data: data.clone() });
        let kinds: Vec<&str> = forms.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(json!(kinds), c["forms"], "{}", c["name"]);
        assert_eq!(forms[0].1, data, "{} is offered as it came", c["name"]);
        if c["frame"].is_null() {
            assert_eq!(forms.len(), 1, "{}", c["name"]);
            continue;
        }
        let (width, height, rgba) = picture(&forms[1].1);
        assert_eq!(json!([width, height]), json!([c["frame"]["width"], c["frame"]["height"]]), "{}", c["name"]);
        assert_eq!(rgba, seen(STANDARD.decode(text(&c["frame"]["rgba"])).unwrap()), "{}", c["name"]);
    }
}

/// A PNG's size and its pixels as RGBA.
fn picture(data: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut d = png::Decoder::new(std::io::Cursor::new(data));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        other => panic!("{other:?}"),
    };
    (info.width, info.height, seen(rgba))
}

/// The pixels without the colors of those that nobody sees.
fn seen(mut rgba: Vec<u8>) -> Vec<u8> {
    for p in rgba.chunks_mut(4).filter(|p| p[3] == 0) {
        p.fill(0);
    }
    rgba
}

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

#[test]
fn names_a_part_that_is_saved() {
    let mut kinds = HashSet::new();
    for c in examples("mediafile.json", "saved_name") {
        let part = Part { kind: text(&c["type"]).into(), path: text(&c["path"]).into(), ..Default::default() };
        let got = mediafile::saved_name(&part);
        let want = c["want"].as_str().filter(|w| !w.is_empty());
        assert_eq!(got.ok().as_deref(), want, "{c}");
        kinds.insert(want.is_some());
    }
    assert_eq!(kinds.len(), 2, "some are refused, some are not");
}
