// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The examples in testdata/agent: inputs, and what the agent answers.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use super::{Scratch, examples, flag, picture, raw, seen, text};
use crate::agent::connector::{How, Item, report};
use crate::agent::media::{Image, image_forms};
use crate::agent::put_in::{Took, Ways, put_in};
use crate::agent::remote_apps::remote_app;
use crate::control::Part;
use crate::error::Error;
use crate::fail::Fail;
use crate::mediafile;

/// A text of the examples, its piece so many times over.
fn repeated(v: &Value) -> Vec<u8> {
    raw(&v["text"]).repeat(v["times"].as_u64().unwrap() as usize)
}

/// An example with remote set is of a copy that Windows or the Mac marks as
/// another device's; the desktops of Linux know none.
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
        let paste = |_: &Took| {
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
