// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};

use cbb_desk::api::{AdminsAlone, ClipSync, GroupLeave, StateGet, engine_config::Fake, event::Event as E, request::Op};
use cbb_desk::engine::ask;

use super::*;
use crate::fakes::Folder;
use crate::testing::wait;

fn fake(scenario: &str) -> EngineConfig {
    let fake = Some(Fake { scenario: scenario.into(), ..Fake::default() });
    EngineConfig { name: "Desk".into(), os: "linux".into(), fake, ..EngineConfig::default() }
}

fn state() -> api::Request {
    api::Request { op: Some(Op::StateGet(StateGet {})), ..api::Request::default() }
}

fn started(core: &Core) -> Receiver<Says> {
    let (says, said) = channel();
    core.start(Box::new(move |what| _ = says.send(what)));
    said
}

#[test]
fn it_answers_refuses_and_says_what_changes() {
    let core = Core::new(Box::new(|| fake("member")), Box::new(|_| {}));
    // A call before the engine is there waits for it.
    let early = core.call(state());
    let said = started(&core);
    assert!(matches!(said.recv().unwrap(), Says::Back));
    assert!(matches!(wait(early).unwrap().result, Some(R::State(state)) if state.devices.len() == 3));
    assert!(matches!(wait(ask(&core, Op::AdminsAlone(AdminsAlone { on: true }))), Err(Failure::Engine(_))));
    wait(ask(&core, Op::ClipSync(ClipSync { on: false, ..ClipSync::default() }))).unwrap();
    let off = said.iter().any(|what| match what {
        Says::Came(event) => matches!(event.event, Some(E::ClipStanding(s)) if s.sync_off),
        _ => false,
    });
    assert!(off);
    let shared = core.0.clone();
    drop(core);
    assert!(shared.call(&state()).unwrap_err().to_string().contains("closed"));
}

#[test]
fn an_engine_that_does_not_open_is_tried_again() {
    let tries = AtomicU32::new(0);
    let config = move || fake(if tries.fetch_add(1, Ordering::Relaxed) < 2 { "no such one" } else { "no_group" });
    let core = Core::pausing(Box::new(config), Box::new(|_| {}), Duration::from_millis(1));
    let said = started(&core);
    for _ in 0..2 {
        assert!(matches!(said.recv().unwrap(), Says::Gone(Some(Failure::Engine(e))) if e.code == "engine/scenario"));
    }
    assert!(matches!(said.recv().unwrap(), Says::Back));
}

#[test]
fn an_app_that_ends_waits_for_no_engine() {
    let core = Core::pausing(Box::new(|| fake("no such one")), Box::new(|_| {}), Duration::from_secs(600));
    let said = started(&core);
    assert!(matches!(said.recv().unwrap(), Says::Gone(_)));
    let waits = core.call(state());
    drop(core);
    assert!(wait(waits).is_err());
    assert!(said.recv().is_err());
}

/// The core's own engine, on a folder of the app.
#[test]
fn the_engine_of_the_core_opens_in_its_folder() {
    let folder = Folder::new();
    let dir = folder.to_string_lossy().into_owned();
    let config = move || EngineConfig {
        dir: dir.clone(),
        name: "Desk".into(),
        os: "linux".into(),
        version: "0.7.0".into(),
        folder_key: vec![7; 32],
        keys_in_file: true,
        no_mdns: true,
        ..EngineConfig::default()
    };
    let core = Core::new(Box::new(config), Box::new(|_| {}));
    let said = started(&core);
    assert!(matches!(said.recv().unwrap(), Says::Back));
    assert!(matches!(wait(ask(&core, Op::StateGet(StateGet {}))), Ok(R::State(_))));
    assert!(wait(ask(&core, Op::GroupLeave(GroupLeave::default()))).is_err());
}

#[test]
fn what_does_not_read_is_in_the_log() {
    let (send, lines) = channel();
    let log = Mutex::new(send);
    let core =
        Core::new(Box::new(|| fake("no_group")), Box::new(move |line| _ = log.lock().unwrap().send(line.to_owned())));
    let ctx = Arc::as_ptr(&core.0).cast::<c_void>().cast_mut();
    // SAFETY: `core` lives until the end of the test, and the bytes too.
    unsafe {
        on_event(ctx, [0xffu8].as_ptr(), 1);
        on_log(ctx, b"a word".as_ptr(), 6);
        on_log(ctx, std::ptr::null(), 0);
    }
    assert!(lines.recv().unwrap().contains("does not read"));
    assert_eq!(lines.recv().unwrap(), "a word");
    assert!(read(&[0xff]).unwrap_err().to_string().contains("do not read"));
    let declined = api::Error { code: "owner/declined".into(), ..api::Error::default() };
    let answer = Response { result: Some(R::Error(declined)), ..Response::default() };
    assert!(matches!(read(&answer.encode_to_vec()), Err(Failure::Cancelled)));
    // What came before anybody heard is kept for the first who does.
    let event = Event::default().encode_to_vec();
    // SAFETY: as above.
    unsafe { on_event(ctx, event.as_ptr(), event.len()) };
    let said = started(&core);
    assert!(matches!(said.recv().unwrap(), Says::Back));
    assert!(matches!(said.recv().unwrap(), Says::Came(event) if event.event.is_none()));
}
