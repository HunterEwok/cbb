// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The examples in `examples/`: what went in, what the engine is asked, what
//! the screen shows. The apps of every platform draw the same files. Messages
//! are written as Protobuf's JSON. `CBB_SCREENS_WRITE=1 cargo test -p
//! cbb-screens --test examples` writes `asks` and `screen` anew; read the
//! difference before you commit it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use cbb_api::v1::ScreenInput;
use cbb_api::v1::process_answer::sheet::Sheet;
use cbb_api::v1::screen_input::Input;
use cbb_api::v1::screen_press::With;
use cbb_screens::Screens;
use prost::Message;
use prost_reflect::{DescriptorPool, DynamicMessage, SerializeOptions};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Serialize, Deserialize)]
struct File {
    comment: String,
    /// The keys, PINs, codes and invitations that the person gives in the examples
    /// and the keys they are shown, all made up. Nothing but the output of the one
    /// step may have them, unless the step says that it `keeps` one.
    secrets: Vec<String>,
    /// Inputs that several examples begin with.
    begins: std::collections::BTreeMap<String, Vec<Value>>,
    examples: Vec<Example>,
}

#[derive(Serialize, Deserialize)]
struct Example {
    name: String,
    /// The rows of docs/scenario.md that it shows.
    rows: Vec<String>,
    /// The name of its first inputs, in `begins`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    begin: Option<String>,
    steps: Vec<Step>,
}

#[derive(Serialize, Deserialize)]
struct Step {
    /// A ScreenInput.
    #[serde(rename = "in")]
    input: Value,
    /// The Requests for the engine.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    asks: Vec<Value>,
    /// The Screen, if it changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    screen: Option<Value>,
    /// The Screen that changed with it, as files go from SF to FL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    also: Option<Value>,
    /// Which of the secrets the screens have still, for a request to come.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    keeps: Vec<String>,
}

/// What the person gives with a press that nobody else may see.
fn given(input: &ScreenInput) -> Vec<&str> {
    let p = match &input.input {
        Some(Input::Press(p)) => p,
        Some(Input::Open(o)) if !o.link.is_empty() => return vec![o.link.as_str()],
        _ => return Vec::new(),
    };
    let given = match &p.with {
        Some(With::Code(c)) => vec![c.as_str()],
        Some(With::Sheet(s)) => match &s.sheet {
            Some(Sheet::Text(t) | Sheet::Qr(t)) => vec![t.as_str()],
            None => Vec::new(),
        },
        Some(With::Card(c)) => vec![c.pin.as_str()],
        Some(With::Paste(p)) => vec![p.text.as_str()],
        Some(With::Notice(n)) => n.card.iter().map(|c| c.pin.as_str()).collect(),
        // None of the rest is secret.
        Some(
            With::Device(_)
            | With::Media(_)
            | With::Files(_)
            | With::Going(_)
            | With::Name(_)
            | With::ForMs(_)
            | With::Action(_)
            | With::Mute(_),
        )
        | None => Vec::new(),
    };
    given.into_iter().filter(|g| !g.trim().is_empty()).collect()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn pool() -> DescriptorPool {
    let proto = root().join("api/proto");
    let files = [proto.join("cbb/api/v1/screen.proto")];
    DescriptorPool::from_file_descriptor_set(protox::compile(files, [proto]).expect("the schema")).expect("the schema")
}

fn read<M: Message + Default>(pool: &DescriptorPool, name: &str, v: &Value) -> M {
    let of = pool.get_message_by_name(&format!("cbb.api.v1.{name}")).expect("the message");
    let m = DynamicMessage::deserialize(of, v).unwrap_or_else(|e| panic!("{name} {v}: {e}"));
    M::decode(m.encode_to_vec().as_slice()).expect("the same message")
}

fn written<M: Message>(pool: &DescriptorPool, name: &str, m: &M) -> Value {
    let of = pool.get_message_by_name(&format!("cbb.api.v1.{name}")).expect("the message");
    let m = DynamicMessage::decode(of, m.encode_to_vec().as_slice()).expect("the message");
    m.serialize_with_options(serde_json::value::Serializer, &SerializeOptions::new()).expect("its JSON")
}

#[test]
fn the_screens_do_what_the_examples_say() {
    let pool = pool();
    let write = std::env::var_os("CBB_SCREENS_WRITE").is_some();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    for path in std::fs::read_dir(dir).expect("the examples").map(|e| e.expect("a file").path()) {
        let text = std::fs::read_to_string(&path).expect("the examples");
        let mut file: File = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut names = BTreeSet::new();
        for x in &mut file.examples {
            assert!(names.insert(x.name.clone()), "two examples are called {}", x.name);
            let mut screens = Screens::default();
            let mut version = Value::Null;
            for v in x.begin.iter().flat_map(|b| &file.begins[b]) {
                let out = screens.take(read(&pool, "ScreenInput", v));
                version = out.screens.first().map_or(version, |s| s.version.to_string().into());
            }
            for (i, step) in x.steps.iter_mut().enumerate() {
                // A press without a version is one at the screen that is shown.
                if let Some(press) = step.input.get_mut("press").filter(|p| write && p.get("version").is_none()) {
                    press["version"] = version.clone();
                }
                let at = format!("{}, step {}: {}", x.name, i + 1, step.input);
                let input: ScreenInput = read(&pool, "ScreenInput", &step.input);
                for given in given(&input) {
                    assert!(file.secrets.iter().any(|s| s == given), "{at}: {given} is none of `secrets`");
                }
                let out = screens.take(input);
                let asks: Vec<_> = out.requests.iter().map(|r| written(&pool, "Request", r)).collect();
                let mut shown = out.screens.iter().map(|s| written(&pool, "Screen", s));
                let (screen, also) = (shown.next(), shown.next());
                version = screen.as_ref().map_or(version, |s| s["version"].clone());
                assert!(out.screens.len() < 3, "{at}: three screens");
                let keeps: Vec<_> = file.secrets.iter().filter(|s| screens.holds(s)).cloned().collect();
                if write {
                    (step.asks, step.screen, step.also, step.keeps) = (asks, screen, also, keeps);
                } else {
                    assert_eq!(keeps, step.keeps, "{at}: what the screens keep");
                    assert_eq!(json!(asks), json!(step.asks), "{at}: the requests");
                    assert_eq!(screen, step.screen, "{at}: the screen");
                    assert_eq!(also, step.also, "{at}: the other screen");
                }
                let kept = format!("{screens:?}");
                // By its place in the file: a log does not repeat a key, not even a made-up one.
                let shows = file.secrets.iter().position(|s| kept.contains(s));
                assert_eq!(
                    shows,
                    None,
                    "{}, step {}: this one of `secrets` shows in what the screens have",
                    x.name,
                    i + 1
                );
            }
        }
        if write {
            let text = serde_json::to_string_pretty(&file).expect("the examples' JSON");
            std::fs::write(&path, text + "\n").expect("the examples");
        }
    }
}
