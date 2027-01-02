// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the window does with a state that the engine sends: groups of the
//! tests' own making, with the real logic of the screens and an engine that
//! keeps what it was asked.

use std::cell::{Cell, RefCell};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::rc::Rc;

use cbb_desk::api::screen_press::With;
use cbb_desk::api::{
    AppState, ClipFilesResult, ClipMediaResult, ComputerPasteReceive, Device, DeviceRef, DevicesArrange,
    DevicesViewResult, Done, EngineBugAnswer, EngineBugResult, EngineStatusResult, Error, Files, MediaPart, Notice,
    ScreenFiles, ScreenInput, ScreenOutput, Standing, Why, command_send::Command, devices_arrange::Op as Change,
    error::Kind as ErrorKind, request::Op, response::Result as R, tile::Tile as Of, why::Level,
};
use cbb_desk::engine::{Away, Failure, Says};
use cbb_desk::files::hex;
use cbb_desk::model::logic::Function;
use cbb_desk::model::sheet::Kind;
use cbb_desk::model::tray::{self, Face};
use cbb_desk::system::PasteConsent;
use cbb_desk::views::main;
use cbb_desktop::ui::{Chord, Dragging, Key};
use cbb_screens::{Screens, names};
use gtk::prelude::*;
use names::{hm, nt, wh};

use super::fakes::{FakeEngine, refused};
use super::shown::{Shown, menu};
use super::states::{collection, device, devices, group, id, key, of};

async fn with(state: AppState, first: impl FnOnce(&FakeEngine)) -> (Shown, Rc<FakeEngine>) {
    with_logic(state, Box::new(Screens::default()), first).await
}

async fn with_logic(
    state: AppState,
    logic: Box<dyn Function>,
    first: impl FnOnce(&FakeEngine),
) -> (Shown, Rc<FakeEngine>) {
    let engine = FakeEngine::new(state);
    engine.hello.borrow_mut().capabilities.push("paste.receive".into());
    first(&engine);
    let app = Shown::new(engine.clone(), logic, "en");
    app.app.start();
    let there = || app.app.state().is_some() && (!app.app.in_group() || app.app.screen(names::DC).is_some());
    app.until(there, "the state").await;
    (app, engine)
}

/// The next state: what the test changes of the one before.
async fn next(app: &Shown, engine: &FakeEngine, change: impl FnOnce(&mut AppState)) {
    let mut state = engine.state.borrow().clone();
    state.revision += 1;
    change(&mut state);
    engine.says(state);
    app.now().await;
}

fn arranged(engine: &FakeEngine) -> Vec<Change> {
    engine.of(|op| match op {
        Op::DevicesArrange(DevicesArrange { op }) => op.clone(),
        _ => None,
    })
}

fn main_key(app: &Shown, key: Key, ctrl: bool) -> bool {
    main::pressed(&app.stage.ui, Chord { key, ctrl, alt: false })
}

// Tiles, the list, the orbits.

#[gtk::test]
async fn the_three_layouts_show_the_same_devices() {
    let others = (2..=9).map(|n| Device { online: n % 3 != 0, ..device(n, &format!("Device {n}")) });
    let (app, _) = with(group(others.collect()), |_| {}).await;
    for (line, key_, layout) in
        [("List", Key::Char('2'), "list"), ("Orbit", Key::Char('3'), "orbit"), ("Tiles", Key::Char('1'), "tiles")]
    {
        app.choose(&app.the("view"), &[line]).await;
        assert_eq!(app.settings.layout(), layout);
        assert_eq!(app.parts("tile").len(), 9, "{line}");
        app.settings.set_layout("");
        assert!(main_key(&app, key_, true));
        assert_eq!(app.settings.layout(), layout);
        app.now().await;
        if app.has("lost-phone.close") {
            app.press("lost-phone.close").await;
        }
        app.named("tile", "Device 4").press();
        app.now().await;
        assert_eq!(app.app.selected(), Some(key(4)));
        app.named("tile", "Desk").press();
        app.now().await;
    }
    assert!(app.settings.lost_phone_closed());
    let tall = || app.named("tile", "Desk").widget.height();
    app.choose(&app.the("view"), &["Large tiles"]).await;
    app.laid().await;
    let large = tall();
    app.choose(&app.the("view"), &["Normal tiles"]).await;
    app.laid().await;
    assert!(tall() < large, "{} {large}", tall());
    app.choose(&app.the("view"), &["Tile size to fit"]).await;
    assert_eq!(app.settings.tile_size(), "auto");
    assert!(!main_key(&app, Key::Char('n'), false));
    assert!(!main_key(&app, Key::Char('b'), true));
    assert!(main_key(&app, Key::Char('n'), true));
    assert_eq!(app.app.sheets().len(), 1);
    // Over a sheet the keys of the window do nothing.
    assert!(!main_key(&app, Key::Char('1'), true));
}

#[gtk::test]
async fn many_devices_are_searched() {
    let others = (2..=15).map(|n| Device { online: n < 5, ..device(n, &format!("Device {n}")) });
    let (app, _) = with(group(others.collect()), |_| {}).await;
    app.types("search", "DEVICE 1").await;
    assert_eq!(app.parts("tile").len(), 6);
    app.press("online-only").await;
    app.comes("no-match").await;
    app.types("search", "android").await;
    assert_eq!(app.parts("tile").len(), 2);
    app.press("online-only").await;
    assert_eq!(app.parts("tile").len(), 7);
    assert!(app.key(&app.the("search"), Key::Escape, false).await);
    assert!(!app.key(&app.the("search"), Key::Char('a'), false).await);
    assert_eq!(app.parts("tile").len(), 15);
}

#[gtk::test]
async fn a_few_are_searched_when_the_person_asks() {
    let (app, _) = with(group(devices([(2, "Phone")])), |_| {}).await;
    assert!(!app.has("search"));
    assert!(main_key(&app, Key::Char('f'), true));
    app.comes("search").await;
    app.key(&app.the("search"), Key::Escape, false).await;
    assert!(!app.has("search"));
}

#[gtk::test]
async fn an_empty_group_says_how_to_go_on() {
    let (app, engine) = with(group(vec![]), |_| {}).await;
    assert!(app.text().contains("No other devices yet"));
    app.press("lost-phone.guide").await;
    assert!(app.system.was_asked("browse https://cbb.tools/en/docs/guide/lost-device.html"));
    next(&app, &engine, |s| {
        s.devices.clear();
        s.view = None;
        s.engine = Some(EngineStatusResult::default());
        s.why.push(Why { code: "removed".into(), level: Level::Stop as i32, ..Why::default() });
    })
    .await;
    assert!(app.text_of("over").contains("removed from the group"));
    next(&app, &engine, |s| s.why[0].code = "group_closed".into()).await;
    assert!(app.text_of("over").contains("The group was closed"));
}

// The order.

fn ordered() -> AppState {
    let mut state = group(devices([(2, "Phone"), (3, "Server"), (4, "Tablet")]));
    let tiles = vec![
        of(Of::Device(id(1))),
        of(Of::Device(id(2))),
        collection("c1", "Office", &[3]),
        of(Of::Device(id(4))),
        collection("c2", "Empty", &[]),
    ];
    state.view = Some(DevicesViewResult { custom: true, tiles, ..DevicesViewResult::default() });
    state
}

fn arranges(engine: &FakeEngine) {
    let view = engine.state.borrow().view.clone().expect("the order");
    engine.answer(move |op| match op {
        Op::DevicesArrange(DevicesArrange { op: Some(Change::Reset(_)) }) => {
            Some(Ok(refused("arrange/fit", ErrorKind::Refused, "")))
        }
        Op::DevicesArrange(_) => Some(Ok(R::DevicesView(view.clone()))),
        _ => None,
    });
}

/// What a move goes before: the device's ID or the collection's, nothing at the end.
fn before(change: &Change) -> Option<String> {
    let Change::Move(m) = change else { panic!("{change:?} is no move") };
    m.before.clone().and_then(|t| t.tile).map(|t| match t {
        Of::Device(d) => hex(&d),
        Of::Collection(c) => c.id,
    })
}

/// Every change of a drag is in the menu of the tile too. This device is first
/// and no part of any of them.
#[gtk::test]
async fn the_tiles_move_by_their_menus() {
    let (app, engine) = with(ordered(), arranges).await;
    let last = async |tile: &str, line: &[&str]| {
        app.choose(&app.named("tile", tile), line).await;
        arranged(&engine).pop().expect("a change")
    };
    assert_eq!(before(&last("Phone", &["Move later"]).await), Some(key(4)));
    assert_eq!(before(&last("Phone", &["Move to end"]).await), None);
    assert_eq!(before(&last("Tablet", &["Move earlier"]).await), Some("c1".into()));
    assert_eq!(before(&last("Tablet", &["Move to start"]).await), Some(key(2)));
    let Change::Into(into) = last("Phone", &["Move to collection", "Office"]).await else { panic!("not into it") };
    assert_eq!(into.collection, "c1");
    let own: Vec<String> = menu(&app.named("tile", "Desk")).into_iter().map(|l| l.text).collect();
    assert_eq!(own, ["Arrange devices", "Back to the group's order"]);
    let asked = arranged(&engine).len();
    app.choose(&app.named("tile", "Phone"), &["Move to collection", "New collection…"]).await;
    assert_eq!(arranged(&engine).len(), asked);
    app.types("question.field", " ").await;
    assert!(!app.the("collection.save").can());
    app.types("question.field", " Home ").await;
    app.press("collection.save").await;
    let Some(Change::New(new)) = arranged(&engine).pop() else { panic!("no new collection") };
    assert_eq!((new.name.as_str(), new.devices), ("Home", vec![id(2)]));
    app.choose(&app.named("tile", "Office"), &["Rename collection…"]).await;
    app.types("question.field", "Work").await;
    app.press("collection.save").await;
    let Some(Change::Rename(new)) = arranged(&engine).pop() else { panic!("no new name") };
    assert_eq!((new.collection.as_str(), new.name.as_str()), ("c1", "Work"));
    let Change::Ungroup(gone) = last("Office", &["Ungroup"]).await else { panic!("not ungrouped") };
    assert_eq!(gone.collection, "c1");
    // A change that does not fit leaves them as they are.
    app.choose(&app.named("tile", "Phone"), &["Back to the group's order"]).await;
    app.says("The tiles stay as they were").await;
    let moved =
        |c: &Change| matches!(c, Change::Move(m) if m.item.as_ref().is_some_and(|t| t.tile == Some(Of::Device(id(1)))));
    assert!(!arranged(&engine).iter().any(moved));
}

#[gtk::test]
async fn the_tiles_are_dragged_while_they_are_arranged() {
    let (app, engine) = with(ordered(), arranges).await;
    app.choose(&app.the("view"), &["Arrange devices"]).await;
    app.comes("arrange.done").await;
    let drag = |tile: &str| -> Dragging {
        let node = app.named("tile", tile).node;
        let d = node.drag.as_ref().expect("it is dragged");
        Dragging {
            begins: d.begins.clone(),
            ends: d.ends.clone(),
            may: d.may.clone(),
            enters: d.enters.clone(),
            dropped: d.dropped.clone(),
        }
    };
    assert!(app.named("tile", "Desk").node.drag.is_none());
    assert!(!(drag("Phone").may)());
    (drag("Phone").begins)();
    assert!((drag("Tablet").may)());
    (drag("Phone").enters)();
    (drag("Office").enters)();
    assert!(arranged(&engine).is_empty());
    (drag("Tablet").enters)();
    app.now().await;
    assert_eq!(arranged(&engine).len(), 1);
    assert_eq!(before(&arranged(&engine)[0]), Some("c2".into()));
    (drag("Office").dropped)();
    app.now().await;
    let Some(Change::Into(into)) = arranged(&engine).pop() else { panic!("not into it") };
    assert_eq!((into.device, into.collection.as_str()), (id(2), "c1"));
    (drag("Tablet").begins)();
    (drag("Phone").enters)();
    app.now().await;
    assert_eq!(before(&arranged(&engine).pop().expect("a move")), Some(key(2)));
    (drag("Tablet").ends)();
    assert!(app.stage.ui.dragged.borrow().is_none());
    let asked = arranged(&engine).len();
    // By the keyboard too.
    let tile = |name: &str| app.named("tile", name);
    assert!(!app.key(&tile("Phone"), Key::Right, false).await);
    assert!(!app.key(&tile("Phone"), Key::Char('a'), true).await);
    for key in [Key::Right, Key::Down, Key::End] {
        assert!(app.key(&tile("Phone"), key, true).await);
    }
    for key in [Key::Left, Key::Up, Key::Home] {
        assert!(app.key(&tile("Tablet"), key, true).await);
    }
    assert_eq!(arranged(&engine).len(), asked + 6);
    app.press("arrange.done").await;
    assert!(!app.has("arrange.done"));
}

#[gtk::test]
async fn a_collection_has_its_page() {
    let (app, engine) = with(ordered(), arranges).await;
    app.named("tile", "Office").press();
    app.comes("collection.back").await;
    assert_eq!(app.parts("tile").len(), 1);
    app.choose(&app.named("tile", "Server"), &["Take out of collection"]).await;
    let Some(Change::Out(out)) = arranged(&engine).pop() else { panic!("not out of it") };
    assert_eq!(out.device, id(3));
    app.choose(&app.the("collection.menu"), &["Arrange"]).await;
    app.press("collection.back").await;
    assert!(!app.stage.ui.arranging.get());
    app.named("tile", "Empty").press();
    app.says("Drag devices here, or add them").await;
    // A collection that is gone takes its page along.
    next(&app, &engine, |s| _ = s.view.as_mut().expect("the order").tiles.remove(4)).await;
    assert!(!app.has("collection.back"));
    app.choose(&app.the("view"), &["List"]).await;
    // Its devices are in the list under it.
    assert_eq!(app.parts("tile").len(), 5);
}

#[gtk::test]
async fn a_tile_mutes_its_device() {
    let (app, engine) = with(group(devices([(2, "Phone"), (3, "Server")])), |_| {}).await;
    app.until(|| app.parts(hm::MUTE).len() == 2, "the mutes").await;
    app.choose(&app.parts(hm::MUTE)[0], &["For 8 hours"]).await;
    let mutes = engine.of(|op| match op {
        Op::CommandSend(c) => match &c.command {
            Some(Command::Mute(m)) => Some(m.for_ms),
            _ => None,
        },
        _ => None,
    });
    assert_eq!(mutes, [28_800_000]);
    let muted = Standing { muted: true, muted_until_ms: 1_900_000_000_000, ..Standing::default() };
    next(&app, &engine, |s| s.devices[1].standing = Some(muted)).await;
    assert!(app.text().contains("muted"));
    assert!(matches!(&app.parts(hm::MUTE)[0].node.kind, cbb_desktop::ui::Kind::Push(p) if p.opens.is_none()));
    next(&app, &engine, |s| s.devices[0].standing = Some(Standing { sync_off: true, ..Standing::default() })).await;
    assert!(app.text().contains("Sync off"));
}

// The cards.

fn notice(id: &str, kind: &str, args: &[(&str, &str)]) -> Notice {
    let args = args.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    Notice { id: id.into(), kind: kind.into(), dismissable: true, args }
}

fn dismissed(engine: &FakeEngine) -> Vec<String> {
    engine.of(|op| match op {
        Op::GroupDismiss(d) => Some(d.id.clone()),
        _ => None,
    })
}

#[gtk::test]
async fn a_refusal_needs_the_person_once() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    let phone = key(2);
    next(&app, &engine, |s| {
        let paste = ComputerPasteReceive { on: true, no_lock_check: true, ..Default::default() };
        s.engine.as_mut().expect("the engine").paste = Some(paste);
        s.notices.push(notice("r1", "refused", &[("by", &phone), ("why", "enter_off")]));
        s.notices.push(notice("r2", "refused", &[("by", &phone), ("why", "app_closed")]));
    })
    .await;
    let asked = app.system.asked.borrow().clone();
    assert!(
        asked.len() == 2 && asked[0].starts_with("notify r1 true") && asked[1].starts_with("notify r2 false"),
        "{asked:?}"
    );
    next(&app, &engine, |_| {}).await;
    assert_eq!(app.system.asked.borrow().len(), 2);
    app.go("allow").await;
    let pastes = || {
        engine.of(|op| match op {
            Op::ComputerPasteReceive(p) => Some(*p),
            _ => None,
        })
    };
    assert!(matches!(pastes()[..], [ComputerPasteReceive { on: true, enter: true, console: false, .. }]));
    for why in ["console_off", "paste_off", "app_closed"] {
        app.app.allow(why).await;
    }
    assert_eq!(pastes().len(), 3);
    // The session follows the switches, and nothing of a change that the service refused.
    let (enter, text) = (|on| PasteConsent { enter: on, no_lock_check: true }, PasteConsent::default());
    assert_eq!(app.system.consents.take(), [enter(true), enter(false), enter(false)]);
    app.app.set_paste(false, Some(true), None).await;
    assert_eq!(app.system.consents.take(), [text]);
    engine.answer(|op| match op {
        Op::ComputerPasteReceive(_) => Some(Ok(refused("host/authorize", ErrorKind::Refused, "no"))),
        _ => None,
    });
    app.app.set_paste(true, Some(true), None).await;
    assert!(app.system.consents.borrow().is_empty());
    engine.answer(|_| None);
    app.go(nt::CLOSE).await;
    assert_eq!(dismissed(&engine), ["r1"]);
    next(&app, &engine, |s| s.notices.clear()).await;
    assert!(app.system.was_asked("take back r1"));
    assert!(app.settings.notified_refusals().is_empty());
}

#[gtk::test]
async fn the_notices_of_the_group_lead_on() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    let comes = async |notice: Notice| next(&app, &engine, |s| s.notices = vec![notice]).await;
    let phone = key(2);
    comes(notice("root", "root_changed", &[("from", "Phone"), ("name", "Desk")])).await;
    app.go(nt::NOT_ME).await;
    app.yes("question.no").await;
    comes(notice("asks", "asks_to_join", &[("request", "q7"), ("name", "TV"), ("by", &phone)])).await;
    app.go(nt::ANSWER).await;
    assert!(matches!(&*app.app.sheets()[0].kind, Kind::Join(j) if j.request == "q7"));
    app.go("joining.close").await;
    comes(notice("copied", "device_key_copied", &[("device", &phone), ("name", "Phone")])).await;
    app.go(nt::DEVICE).await;
    assert_eq!(app.app.selected(), Some(phone.clone()));
    comes(notice("conflict", "group_conflict", &[])).await;
    app.go(nt::MOVE).await;
    let sheet = app.app.sheets().remove(0);
    assert!(matches!(&*sheet.kind, Kind::Move));
    app.app.leave(&sheet);
    comes(notice("former_recovery_key/1", "former_recovery_key", &[("yubikey", "77")])).await;
    app.go(nt::ERASE).await;
    app.comes("question").await;
    app.types("question.field", "123456").await;
    app.yes(nt::ERASE).await;
    let pins = engine.of(|op| match op {
        Op::RecoveryErase(e) => e.card.as_ref().map(|c| c.pin.clone()),
        _ => None,
    });
    assert_eq!(pins, ["123456"]);
    app.go(nt::GONE).await;
    app.yes(nt::GONE).await;
    assert_eq!(dismissed(&engine), ["former_recovery_key/1"]);
}

#[gtk::test]
async fn an_update_is_installed_or_named() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    next(&app, &engine, |s| s.engine.as_mut().expect("the engine").update = "0.8.0".into()).await;
    app.go("update").await;
    assert!(app.system.was_asked("update"));
    app.says("CBB is updated.").await;
    app.system.breaks.replace(Some(Failure::Said("no network".into(), "code 7".into())));
    app.go("update").await;
    app.says("no network").await;
    // What stood against it is over, and so is its message.
    next(&app, &engine, |s| s.internet.as_mut().expect("the internet").on = false).await;
    assert_eq!(app.app.message(), None);
    app.system.breaks.replace(Some(Failure::Cancelled));
    app.app.install_update().await;
    assert_eq!(app.app.message(), None);
    next(&app, &engine, |s| s.engine.as_mut().expect("the engine").update_command = "apt upgrade cbb".into()).await;
    app.go("update.copy").await;
    assert_eq!(*app.system.copied.borrow(), "apt upgrade cbb");
    app.system.updates_itself.set(false);
    app.app.settings_changed();
    app.now().await;
    assert!(!app.has("update.copy"));
}

#[gtk::test]
async fn what_stops_the_group_here_is_said() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    next(&app, &engine, |s| {
        s.devices[0].actions.push("unmute".into());
        let engine = s.engine.as_mut().expect("the engine");
        engine.standing = Some(Standing { muted: true, ..Standing::default() });
        s.why.push(Why { code: "newer".into(), value: "3".into(), ..Why::default() });
    })
    .await;
    assert!(app.text().contains("This device is muted: its copies do not reach the group."));
    assert!(app.text().contains("3 records of a later version"));
    app.go("unmute").await;
    let unmutes =
        |op: &Op| matches!(op, Op::CommandSend(c) if matches!(c.command, Some(Command::Unmute(_)))).then_some(());
    assert!(!engine.of(unmutes).is_empty());
    next(&app, &engine, |s| {
        s.engine.as_mut().and_then(|e| e.standing.as_mut()).expect("the standing").muted_until_ms = 1_900_000_000_000;
    })
    .await;
    assert!(app.text().contains("This device is muted until"));
}

async fn because(app: &Shown, engine: &FakeEngine, code: &str, level: Level) {
    next(app, engine, |s| {
        s.standing.as_mut().expect("the standing").sync_off = code == "sync_off";
        s.internet.as_mut().expect("the internet").on = code != "internet_off";
        let phone = DeviceRef { name: "Phone".into(), ..DeviceRef::default() };
        s.why = vec![
            Why {
                code: code.into(),
                level: level as i32,
                detail: "detail of it".into(),
                value: "1.2.3".into(),
                ..Why::default()
            },
            Why { code: "clock_off".into(), level: Level::Warn as i32, device: Some(phone), ..Why::default() },
        ];
    })
    .await;
    if !app.has("why-sheet") {
        app.go("why").await;
    }
    app.comes(&format!("why-{code}")).await;
}

#[gtk::test]
async fn the_reasons_lead_to_what_helps() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    because(&app, &engine, "internet_off", Level::Warn).await;
    app.press("why.done").await;
    let asked = |which: fn(&Op) -> bool| !engine.of(|op| which(op).then_some(())).is_empty();
    let leads = |button: &str| match button {
        wh::ON => asked(|op| matches!(op, Op::ClipSync(s) if s.on)),
        wh::INTERNET_ON => app.has(hm::AGREE),
        wh::TRUST => asked(|op| matches!(op, Op::NetworkHome(_))),
        wh::SERVER => app.has("server"),
        wh::RESTORE => app.has("move"),
        wh::UPDATE => app.system.was_asked("update"),
        _ => app.has("question"),
    };
    for (code, button) in [
        ("sync_off", wh::ON),
        ("internet_off", wh::INTERNET_ON),
        ("new_network", wh::TRUST),
        ("server", wh::SERVER),
        ("damaged", wh::RESTORE),
        ("update", wh::UPDATE),
        ("behind", wh::LEAVE),
    ] {
        because(&app, &engine, code, Level::Stop).await;
        app.go(button).await;
        app.until(|| leads(button), &format!("what follows from {button}")).await;
        for sheet in app.app.sheets() {
            app.app.leave(&sheet);
        }
        app.now().await;
    }
    app.settings.set_error_details(Some(true));
    because(&app, &engine, "sync_off", Level::Stop).await;
    assert!(app.text_of("why-sync_off").contains("sync_off: detail of it"));
    app.settings.set_error_details(Some(false));
    next(&app, &engine, |s| {
        s.why.clear();
        s.standing.as_mut().expect("the standing").sync_off = false;
    })
    .await;
    assert!(!app.has("why"));
    assert!(app.has("connection"));
}

// The engine goes and breaks.

#[gtk::test]
async fn an_engine_that_is_away_is_said_after_a_while() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    let away = || Says::Gone(Some(Failure::Away(Away::NotRunning, "no socket".into())));
    engine.say(away());
    engine.say(away());
    app.now().await;
    // A service that only starts again is back before that.
    assert_eq!(app.app.problem(), None);
    engine.say(away());
    app.now().await;
    assert!(app.text().contains("The service does not answer"));
    assert!(!app.has("panel"));
    assert_eq!(tray::face(&app.app), Face::Alone);
    assert!(tray::menu(&app.app, || {}).iter().all(|l| l.text != "CBB"));
    assert_eq!(app.logged.borrow().iter().filter(|l| l.contains("no socket")).count(), 1);
    engine.say(Says::Back);
    app.until(|| app.app.problem().is_none(), "the engine again").await;
    assert!(app.has("panel"));
    engine.answer(|_| Some(Err(Failure::Away(Away::Denied, "no".into()))));
    app.app.refresh().await;
    app.now().await;
    assert!(app.app.problem().is_some());
}

#[gtk::test]
async fn a_report_of_what_broke_goes_only_with_a_yes() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    let answered = || {
        let all = engine.of(|op| match op {
            Op::EngineBugAnswer(a) => Some(*a),
            _ => None,
        });
        *all.last().expect("an answer")
    };
    let bug = EngineBugResult {
        report: "{the report}".into(),
        action: "ask".into(),
        offer_always: true,
        fixed_in: "0.7.1".into(),
        details: "line 7".into(),
    };
    let says = bug.clone();
    engine.answer(move |op| matches!(op, Op::EngineBug(_)).then(|| Ok(R::EngineBug(says.clone()))));
    next(&app, &engine, |s| s.engine.as_mut().expect("the engine").bug = true).await;
    app.comes("bug").await;
    assert!(!app.has("bug.report"));
    app.press("bug.details").await;
    assert_eq!(app.text_of("bug.report"), "{the report}");
    app.press("bug.always").await;
    app.press("bug.allow").await;
    assert!(matches!(answered(), EngineBugAnswer { allow: true, always: true, .. }));
    next(&app, &engine, |_| {}).await;
    app.comes("bug").await;
    app.press("bug.close").await;
    assert!(matches!(answered(), EngineBugAnswer { allow: false, always: false, .. }));
    // With the details on, they show at once and nothing is asked.
    app.settings.set_error_details(Some(true));
    next(&app, &engine, |_| {}).await;
    app.says("line 7").await;
    assert!(app.app.sheets().is_empty());
    app.settings.set_error_details(Some(false));
    let quiet = EngineBugResult { report: String::new(), ..bug };
    engine.answer(move |op| matches!(op, Op::EngineBug(_)).then(|| Ok(R::EngineBug(quiet.clone()))));
    next(&app, &engine, |_| {}).await;
    engine.answer(|op| {
        let fails = matches!(op, Op::EngineBug(_) | Op::EngineBugAnswer(_));
        fails.then(|| Ok(refused("bug/unknown", ErrorKind::Refused, "no")))
    });
    next(&app, &engine, |_| {}).await;
    app.app.answer_bug(true, false).await;
    assert!(app.app.message().is_some());
}

/// The real logic, which breaks once the test says so.
struct Breaking(Screens, Rc<Cell<bool>>);

impl Function for Breaking {
    fn take(&mut self, input: ScreenInput) -> ScreenOutput {
        if self.1.replace(false) {
            let bug = Error {
                code: "screens/panic".into(),
                kind: ErrorKind::Bug as i32,
                message: "odd".into(),
                ..Error::default()
            };
            return ScreenOutput { bug: Some(bug), ..ScreenOutput::default() };
        }
        Function::take(&mut self.0, input)
    }
}

/// A defect of the shared logic closes its screens, and the app says so and goes on.
#[gtk::test]
async fn a_defect_of_the_logic_is_said() {
    let breaks = Rc::new(Cell::new(false));
    let logic = Breaking(Screens::default(), breaks.clone());
    let (app, _) = with_logic(group(devices([(2, "Phone")])), Box::new(logic), |_| {}).await;
    app.app.open(Kind::Why);
    breaks.set(true);
    app.app.join(names::AD);
    app.until(|| app.app.sheets().is_empty() && app.app.message().is_some(), "the word of it").await;
    let again = || app.app.screen(names::HM).is_some() && app.app.screen(names::DC).is_some();
    app.until(again, "the screens again").await;
    assert!(app.logged.borrow().iter().any(|l| l.contains("the screens: screens/panic")));
}

#[gtk::test]
async fn an_answer_that_does_not_come_is_one_too() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    // Nothing of it is open.
    app.app.press(names::GC, names::gc::KEEP, None).await;
    assert!(app.app.screen(names::GC).is_none());
    app.until(|| app.app.screen(names::HM).is_some(), "home").await;
    let problem = || app.app.screen(names::HM).and_then(|s| s.problem.as_ref().map(|p| p.code.clone()));
    for (why, code) in [
        (Failure::Cancelled, None),
        (Failure::Away(Away::Broken, "the socket".into()), Some("host/unreachable")),
        (Failure::new("group/closed", ErrorKind::Refused, "no", ""), Some("group/closed")),
    ] {
        engine.answer(move |op| matches!(op, Op::ClipSync(_)).then(|| Err(why.clone())));
        app.app.press(names::HM, hm::OFF, None).await;
        assert_eq!(problem().filter(|c| c != "owner/declined").as_deref(), code);
    }
}

/// A desktop without a store of passwords leaves the keys open in their file: this device's card says so.
#[gtk::test]
async fn keys_in_an_open_file_are_told() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    app.system.keys_lie_open.set(true);
    next(&app, &engine, |_| {}).await;
    app.named("tile", "Desk").press();
    app.now().await;
    assert!(app.text_of("panel").contains("Keys in an unencrypted file"));
    // Of another device nobody here knows it.
    app.named("tile", "Phone").press();
    app.now().await;
    assert!(!app.text_of("panel").contains("unencrypted"));
}

/// Why files did not go stands beside them, and each time in the log.
#[gtk::test]
async fn why_files_did_not_go_is_in_the_log() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |_| {}).await;
    app.until(|| app.app.screen(names::FL).is_some(), "the files").await;
    engine.answer(|op| {
        matches!(op, Op::ClipSendMedia(_)).then(|| Err(Failure::new("clip/disk", ErrorKind::Failed, "full", "no room")))
    });
    let told = || app.logged.borrow().iter().filter(|l| l.contains("clip/disk") && l.contains("no room")).count();
    let part = MediaPart { path: "a.txt".into(), file: "/a.txt".into(), size: 1, ..MediaPart::default() };
    let files = ScreenFiles { device: id(2), parts: vec![part], ..ScreenFiles::default() };
    app.app.press(names::FL, names::fl::SEND, Some(With::Files(files))).await;
    app.comes("FL9.problem").await;
    assert_eq!(told(), 1);
    app.go(names::fl::SEND_AGAIN).await;
    app.until(|| told() == 2, "the second time in the log").await;
}

// Files that came.

fn came() -> ClipFilesResult {
    let part = MediaPart { path: "a.txt".into(), size: 1, ..MediaPart::default() };
    let origin = DeviceRef { id: id(2), name: "Phone".into() };
    ClipFilesResult {
        files: vec![Files { id: id(9), origin: Some(origin), parts: vec![part], ..Files::default() }],
        ..Default::default()
    }
}

/// The engine inside the app leaves files to the app, which saves them at once.
#[gtk::test]
async fn files_that_came_are_saved() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |engine| {
        engine.hello.borrow_mut().place = "inapp".into();
        let there = Cell::new(true);
        engine.answer(move |op| match op {
            Op::ClipFiles(_) => Some(Ok(R::ClipFiles(if there.get() { came() } else { ClipFilesResult::default() }))),
            Op::ClipMedia(_) => {
                let part = MediaPart { path: "a.txt".into(), data: b"x".to_vec(), ..MediaPart::default() };
                Some(Ok(R::ClipMedia(ClipMediaResult { parts: vec![part] })))
            }
            Op::ClipFilesTook(_) => {
                there.set(false);
                Some(Ok(R::Done(Done {})))
            }
            _ => None,
        });
    })
    .await;
    let saved = app.system.folder.join("downloads/a.txt");
    app.until(|| saved.exists(), "the file").await;
    app.says("Files from Phone").await;
    assert!(app.app.message().expect("a message").contains("a.txt"));
    app.until(
        || !engine.of(|op| matches!(op, Op::ClipFilesTook(_)).then_some(())).is_empty(),
        "the word that it is taken",
    )
    .await;
    assert_eq!(std::fs::read(saved).expect("the file"), b"x");
}

/// Until they are in Downloads, files that came lie in a folder that no other user of the computer opens.
#[gtk::test]
async fn files_that_came_are_closed_to_other_users() {
    let modes: Rc<RefCell<Vec<u32>>> = Rc::default();
    let sees = modes.clone();
    let (app, _engine) = with(group(devices([(2, "Phone")])), move |engine| {
        engine.hello.borrow_mut().place = "inapp".into();
        engine.answer(move |op| match op {
            Op::ClipFiles(_) => Some(Ok(R::ClipFiles(came()))),
            Op::ClipMedia(media) => {
                let own = Path::new(&media.into).parent().expect("the folder of the app");
                sees.borrow_mut().push(std::fs::metadata(own).expect("it is there").permissions().mode() & 0o777);
                Some(Ok(refused("clip/disk", ErrorKind::Failed, "full")))
            }
            _ => None,
        });
    })
    .await;
    app.until(|| !modes.borrow().is_empty(), "the folder").await;
    assert_eq!(*modes.borrow(), [0o700]);
}

/// Files that do not save say why, and are not tried again and again.
#[gtk::test]
async fn files_that_do_not_save_say_why() {
    let (app, engine) = with(group(devices([(2, "Phone")])), |engine| {
        engine.hello.borrow_mut().place = "inapp".into();
        engine.answer(|op| match op {
            Op::ClipFiles(_) => Some(Ok(R::ClipFiles(came()))),
            Op::ClipMedia(_) => Some(Ok(refused("clip/disk", ErrorKind::Failed, "full"))),
            _ => None,
        });
    })
    .await;
    app.until(|| app.app.message().is_some(), "why").await;
    app.comes("FL.came").await;
    let tries = || engine.of(|op| matches!(op, Op::ClipMedia(_)).then_some(())).len();
    let tried = tries();
    next(&app, &engine, |_| {}).await;
    assert_eq!(tries(), tried);
}

// The icon of the tray.

#[gtk::test]
async fn the_menu_of_the_icon() {
    let (app, engine) =
        with(group(vec![device(2, "Phone"), Device { online: false, ..device(3, "Server") }]), |_| {}).await;
    let (opened, quit) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let counts = opened.clone();
    app.app.on_window_asked(move || counts.set(counts.get() + 1));
    let lines = || {
        let quits = quit.clone();
        tray::menu(&app.app, move || quits.set(quits.get() + 1))
    };
    let line = |text: &str| lines().into_iter().find(|l| l.text == text).unwrap_or_else(|| panic!("no '{text}'"));
    let does = |line: tray::Line| (line.does.expect("it does something"))();
    app.until(|| app.app.screen(names::HM).is_some(), "home").await;
    assert_eq!(lines()[0].text, "2 of 3 online");
    assert!(lines()[0].does.is_none());
    assert_eq!(tray::face(&app.app), Face::Online);
    assert_eq!((line("CBB").on, line("Internet").on), (Some(true), Some(true)));
    does(line("Turn sync off").lines.into_iter().find(|l| l.text == "For an hour").expect("an hour"));
    let off = |op: &Op| matches!(op, Op::ClipSync(s) if !s.on && s.for_ms == 3_600_000).then_some(());
    app.until(|| !engine.of(off).is_empty(), "the sync off").await;
    next(&app, &engine, |s| {
        s.standing.as_mut().expect("the standing").sync_off = true;
        s.internet.as_mut().expect("the internet").on = false;
    })
    .await;
    assert_eq!(line("Sync off").on, Some(false));
    assert!(lines().iter().all(|l| l.text != "Turn sync off"));
    // The internet asks the person, in the window.
    next(&app, &engine, |s| s.standing.as_mut().expect("the standing").sync_off = false).await;
    does(line("Internet"));
    app.comes("question").await;
    app.now().await;
    assert_eq!(opened.get(), 1);
    app.app.leave(&app.app.sheets()[0]);
    does(line("Open CBB"));
    does(line("Settings…"));
    assert_eq!(opened.get(), 3);
    assert!(matches!(&*app.app.sheets()[0].kind, Kind::Settings));
    does(line("Quit"));
    assert_eq!(quit.get(), 1);
    app.app.says(Some("x".repeat(200) + "\nsecond"));
    assert_eq!(lines()[1].text.chars().count(), 90);
    next(&app, &engine, |s| {
        let engine = s.engine.as_mut().expect("the engine");
        (engine.update, engine.update_command) = ("0.8.0".into(), "apt upgrade cbb".into());
    })
    .await;
    does(line("Update to 0.8.0"));
    assert_eq!(opened.get(), 4);
    next(&app, &engine, |s| s.engine.as_mut().expect("the engine").update_command.clear()).await;
    does(line("Update to 0.8.0"));
    app.until(|| app.system.was_asked("update"), "the update").await;
    next(&app, &engine, |s| s.devices[1].online = false).await;
    assert_eq!(tray::face(&app.app), Face::Group);
    next(&app, &engine, |s| {
        s.engine = Some(EngineStatusResult::default());
        s.devices.clear();
    })
    .await;
    assert_eq!(tray::state(&app.app), "This device is in no group yet");
}

/// The engine of a sandbox holds no group: nothing offers to make one or to
/// take one over.
#[gtk::test]
async fn a_device_that_may_hold_no_group_only_joins() {
    for holds in [true, false] {
        let engine = |e: &FakeEngine| {
            if !holds {
                e.hello.borrow_mut().capabilities.retain(|c| c != "group.create");
            }
        };
        let (app, _) = with(AppState { revision: 1, ..AppState::default() }, engine).await;
        app.comes("start.join").await;
        assert!(app.has("start.invitation"));
        assert_eq!((app.has("start.create"), app.has("start.restore")), (holds, holds));

        let mut state = group(vec![device(2, "Phone")]);
        state.devices[0].root = false;
        let (app, _) = with(state, engine).await;
        app.settings.set_advanced(true);
        app.go("settings").await;
        app.comes("max-copy").await;
        assert_eq!(app.has("move.open"), holds);
    }
}
