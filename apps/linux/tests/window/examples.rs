// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Draws every example of the shared screens (docs/screens.md) with the app's
//! own views, in English and Russian: exactly the buttons that the logic
//! names are there, and those can be pressed that it says can.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cbb_desk::api::{
    self, AppState, DevicesViewResult, EngineStatusResult, ProcessState, Screen, ScreenInput, Tile,
    create_screen::Step, event, screen, screen_input::Input, tile,
};
use cbb_desk::files::hex;
use cbb_desk::model::devices::Reads;
use cbb_desk::model::logic::ScreenReads;
use cbb_desk::model::sheet::{Join, Kind};
use cbb_desk::names;
use cbb_screens::Screens;
use prost::Message;
use prost_reflect::{DescriptorPool, DynamicMessage};
use serde_json::Value;

use super::fakes::{FakeEngine, FakeScreens, Told};
use super::shown::{Part, Shown};

/// What another part of the system shows on a phone: a computer has no such screens.
const ELSEWHERE: [&str; 2] = [names::PS, names::SF];

const TYPED: [&str; 8] = [
    names::ad::CODE,
    names::jn::CODE,
    names::ji::CODE,
    names::mv::KEY_SHEET,
    names::mv::KEY_CARD,
    names::mv::EARLIER_SHEET,
    names::mv::EARLIER_CARD,
    names::sv::LINK,
];

/// Buttons that this app has nowhere: a computer's keyboard and pointer are
/// at hand, so it pastes and acts by itself and no window asks another device
/// to; files that came are saved without a press; and files are sent from the
/// device's card or by dropping them.
const NEVER: [&str; 10] = [
    names::dc::PASTE,
    names::dc::ACTION,
    names::dc::ACTIONS_OFF,
    names::fl::OPEN,
    names::fl::SAVED,
    names::fl::PHOTOS,
    names::fl::SHARE,
    names::fl::DELETE,
    names::fl::CLOSE,
    names::fl::SEND,
];

struct Example {
    name: String,
    begins: Vec<ScreenInput>,
    steps: Vec<(ScreenInput, Option<Screen>)>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files() -> Vec<String> {
    let all = std::fs::read_dir(root().join("screens/examples")).expect("the examples");
    let mut names: Vec<String> =
        all.map(|f| f.expect("a file").path().file_stem().expect("a name").to_string_lossy().into_owned()).collect();
    names.sort();
    names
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

fn examples(pool: &DescriptorPool, file: &str) -> Vec<Example> {
    let text = std::fs::read_to_string(root().join(format!("screens/examples/{file}.json"))).expect("the examples");
    let all: Value = serde_json::from_str(&text).expect("JSON");
    let inputs = |v: &Value| v.as_array().into_iter().flatten().map(|i| read(pool, "ScreenInput", i)).collect();
    let step = |s: &Value| (read(pool, "ScreenInput", &s["in"]), s.get("screen").map(|s| read(pool, "Screen", s)));
    let example = |e: &Value| Example {
        name: e["name"].as_str().expect("a name").to_owned(),
        begins: e.get("begin").and_then(Value::as_str).map(|b| inputs(&all["begins"][b])).unwrap_or_default(),
        steps: e["steps"].as_array().expect("steps").iter().map(step).collect(),
    };
    all["examples"].as_array().expect("examples").iter().map(example).collect()
}

/// `CBB_EXAMPLES` names the ones to draw while a view is worked on, as "dc-en"; all of them without it.
fn chosen(which: &str) -> bool {
    std::env::var("CBB_EXAMPLES").ok().filter(|w| !w.is_empty()).is_none_or(|w| w.split(' ').any(|w| w == which))
}

/// Draws the examples of a language, every third file for each of three tests.
async fn draws(language: &str, part: usize) {
    let (pool, mut wrong, mut seen) = (pool(), Vec::new(), 0);
    let files = files().into_iter().filter(|f| !ELSEWHERE.contains(&f.to_uppercase().as_str()));
    for file in files.enumerate().filter(|(i, _)| i % 3 == part).map(|(_, f)| f) {
        if !chosen(&format!("{file}-{language}")) {
            continue;
        }
        let examples = examples(&pool, &file);
        let steps = examples.iter().flat_map(|e| &e.steps).filter_map(|s| s.1.as_ref());
        let names: BTreeSet<String> = steps.flat_map(|s| &s.buttons).map(|b| b.name.clone()).collect();
        for (at, example) in examples.iter().enumerate() {
            let which = format!("{file}-{language}-{:02}", at + 1);
            seen += draw(&which, example, &names, language, &mut wrong).await;
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(seen > 20 || std::env::var_os("CBB_EXAMPLES").is_some(), "{seen}");
}

#[gtk::test]
async fn the_first_third_in_english() {
    draws("en", 0).await;
}

#[gtk::test]
async fn the_second_third_in_english() {
    draws("en", 1).await;
}

#[gtk::test]
async fn the_last_third_in_english() {
    draws("en", 2).await;
}

#[gtk::test]
async fn the_first_third_in_russian() {
    draws("ru", 0).await;
}

#[gtk::test]
async fn the_second_third_in_russian() {
    draws("ru", 1).await;
}

#[gtk::test]
async fn the_last_third_in_russian() {
    draws("ru", 2).await;
}

/// The engine and the logic of an example around the window.
struct Drawn {
    engine: Rc<FakeEngine>,
    screens: Rc<FakeScreens>,
    library: Screens,
    app: Shown,
    revision: u64,
}

impl Drawn {
    async fn give(&mut self, input: &ScreenInput) {
        if let Some(Input::Event(api::Event { event: Some(event::Event::StateChanged(state)), .. })) = &input.input {
            self.revision += 1;
            self.engine.says(whole(state, self.revision));
        }
        let app = self.app.app.clone();
        for screen in self.library.take(input.clone()).screens {
            self.screens.shown.borrow_mut().insert(screen.name.clone(), screen.clone());
            if screen.name == names::LV {
                continue;
            }
            if let Some(screen::Content::Device(d)) = &screen.content
                && let Some(about) = &d.device
            {
                app.select(&about.id_hex());
            }
            if let Some(sheet) = sheet_of(&screen)
                && !app.sheets().iter().any(|s| std::mem::discriminant(&*s.kind) == std::mem::discriminant(&sheet))
            {
                app.open(sheet);
            }
            self.screens.coming.borrow_mut().push_back(screen);
            self.engine.event(event::Event::Process(ProcessState::default()));
            self.app.now().await;
        }
    }
}

/// A state as the engine sends it: an example has only what its screen reads.
fn whole(state: &AppState, revision: u64) -> AppState {
    let mut state = AppState { revision, ..state.clone() };
    let group = if state.devices.is_empty() { "" } else { "group" };
    state.engine.get_or_insert_with(|| EngineStatusResult { group: group.into(), ..EngineStatusResult::default() });
    if state.view.is_none() {
        let tile = |d: &api::Device| Tile { tile: Some(tile::Tile::Device(d.id.clone())) };
        let tiles = state.devices.iter().map(tile).collect();
        state.view = Some(DevicesViewResult { tiles, ..DevicesViewResult::default() });
    }
    state
}

fn sheet_of(screen: &Screen) -> Option<Kind> {
    let join = |screen| Kind::Join(Join { screen, camera: true, ..Join::default() });
    Some(match screen.name.as_str() {
        names::AD => join(names::AD),
        names::IN => join(names::IN),
        names::JN => join(names::JN),
        names::JI => join(names::JI),
        names::CR => Kind::Create,
        names::MV => Kind::Move,
        names::SV => Kind::Server(String::new()),
        names::WH => Kind::Why,
        names::GC => Kind::Copies,
        _ => return None,
    })
}

async fn draw(
    which: &str,
    example: &Example,
    names: &BTreeSet<String>,
    language: &str,
    wrong: &mut Vec<String>,
) -> usize {
    let (engine, screens) = (FakeEngine::new(AppState::default()), Rc::new(FakeScreens::default()));
    let app = Shown::new(engine.clone(), Box::new(Told(screens.clone())), language);
    app.app.start();
    let mut drawn = Drawn { engine, screens, library: Screens::default(), app, revision: 0 };
    for input in &example.begins {
        drawn.give(input).await;
    }
    let mut seen = 0;
    for (n, (input, expected)) in example.steps.iter().enumerate() {
        drawn.give(input).await;
        let Some(screen) = expected else { continue };
        let app = &drawn.app;
        if screen.name == names::LV {
            if !screen.buttons.iter().any(|b| b.can) || screen.problem.is_some() {
                continue;
            }
            let open = app.app.sheets();
            open.iter().filter(|s| matches!(*s.kind, Kind::Question(_))).for_each(|s| app.app.leave(s));
            let asks = app.app.clone();
            app.app.go(async move { asks.ask_leave().await });
        }
        app.now().await;
        let which = format!("{which}-{:02}", n + 1);
        app.picture(&which).await;
        let found = looked(app, screen, names).into_iter().chain(app.nameless());
        wrong.extend(found.map(|w| format!("{which} ({}): {w}", example.name)));
        seen += 1;
    }
    seen
}

/// What does not agree with the logic.
fn looked(app: &Shown, screen: &Screen, names: &BTreeSet<String>) -> Vec<String> {
    let mut wrong = Vec::new();
    let key = app.app.new_key().is_some();
    let some_can = |parts: &[Part]| parts.iter().any(Part::can);
    for name in names.iter().filter(|n| n.starts_with(&screen.name) && *n != names::hm::MUTE) {
        let name = name.as_str();
        if matches!(
            name,
            names::cr::KEY_SAVED
                | names::cr::KEY_SKIP
                | names::cr::KEY_CARD
                | names::mv::NEW_KEY_SAVED
                | names::mv::NEW_KEY_SKIP
                | names::mv::NEW_KEY_CARD
        ) {
            // The sheet of a new key asks before it says any of them, by buttons of its own.
            continue;
        }
        if TYPED.contains(&name) {
            // It goes on with what the person types, and nothing is typed here.
            let there = app.parts(name);
            if some_can(&there) || (!there.is_empty() && !screen.has(name)) {
                wrong.push(format!("{name} goes on with nothing typed"));
            }
            continue;
        }
        if name == names::mv::DEVICE {
            let Some(screen::Content::Move(m)) = &screen.content else { continue };
            for row in &m.devices {
                let device = row.device.clone().unwrap_or_default();
                let can = app.the(&format!("{name}.{}", hex(&device.id))).can();
                if can != (screen.can(name) && !row.me) {
                    wrong.push(format!("{name} of {} can: {can}", device.name));
                }
            }
            continue;
        }
        let there = app.parts(if name == names::hm::DECLINE { "question.no" } else { name });
        let (can, has) = (some_can(&there), screen.has(name) && !NEVER.contains(&name));
        if there.is_empty() == has || can != (has && screen.can(name)) {
            let (count, said, may) = (there.len(), screen.has(name), screen.can(name));
            wrong.push(format!("{name} is there {count} times, can {can}; the logic: {said}, {may}"));
        }
    }
    if key {
        let (saved, skip, card) = if screen.name == names::MV {
            (names::mv::NEW_KEY_SAVED, names::mv::NEW_KEY_SKIP, names::mv::NEW_KEY_CARD)
        } else {
            (names::cr::KEY_SAVED, names::cr::KEY_SKIP, names::cr::KEY_CARD)
        };
        for (own, name) in [("done", saved), ("skip", skip), ("yubikey", card)] {
            if app.the(&format!("{}.{own}", screen.name)).can() != screen.can(name) {
                wrong.push(format!("{own} can: {}", !screen.can(name)));
            }
        }
    }
    // A sheet that is over is gone, and the window says why; files that did not save are a message of the window too.
    let over = matches!(&screen.content, Some(screen::Content::Create(c)) if c.step() == Step::Over);
    let problem = screen.problem.is_some() && !over && screen.name != names::FL;
    if app.has(&format!("{}.problem", screen.name)) != problem {
        wrong.push(format!("the problem is there: {}", !problem));
    }
    wrong
}
