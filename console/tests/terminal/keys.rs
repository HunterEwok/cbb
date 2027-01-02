// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a person does in the terminal with the keys alone, on groups of the
//! tests' own making and with the real logic of the screens.

use std::rc::Rc;

use cbb_console::End;
use cbb_console::face::Face;
use cbb_desk::api::{
    Allowed, AppState, Can, CommandSend, ComputerPasteReceive, CopiesScreen, DeviceCan, DeviceRef, DevicesArrange,
    DevicesViewResult, EngineStatusResult, JoiningScreen, ProcessState, Screen,
    command_send::Command,
    copies_screen::{Row, State},
    devices_arrange::Op as Change,
    error::Kind as ErrorKind,
    event::Event,
    joining_screen::Step,
    process_state::ShowCode,
    request::Op,
    screen::{Button, Content, Wait, wait::What},
    tile::Tile as Of,
};
use cbb_desk::model::sheet::{Join, Kind, Question};
use cbb_screens::{Screens, names};
use names::{dc, gc};
use ratatui_crossterm::crossterm::event::{KeyCode, KeyModifiers};

use super::fakes::{FakeEngine, FakeScreens, Told, refused};
use super::shown::Shown;
use super::states::{collection, devices, group, key, of};

const PLAIN: Face = Face { colors: false, unicode: false };

fn sized(state: AppState, size: (u16, u16)) -> (Shown, Rc<FakeEngine>) {
    let engine = FakeEngine::new(state);
    let app = Shown::with(engine.clone(), Box::new(Screens::default()), "en", PLAIN, size);
    app.app.start();
    app.draw();
    assert!(app.app.state().is_some());
    (app, engine)
}

fn with(state: AppState) -> (Shown, Rc<FakeEngine>) {
    sized(state, (80, 24))
}

/// A computer in no group.
fn alone() -> AppState {
    AppState { revision: 1, engine: Some(EngineStatusResult::default()), ..AppState::default() }
}

/// A group whose main device may do the usual to each of the others.
fn managed(names: &[(u8, &'static str)]) -> AppState {
    let actions = ["rename", "mute", "send_files", "remove"];
    let allowed = |action: &&str| Allowed { action: (*action).into(), allowed: true, ..Allowed::default() };
    let can = |(n, _): &(u8, &str)| DeviceCan { device: vec![*n], actions: actions.iter().map(allowed).collect() };
    let can = Can { devices: names.iter().map(can).collect(), ..Can::default() };
    AppState { can: Some(can), ..group(devices(names.iter().copied())) }
}

/// The line of the screen that has this text.
fn line(app: &Shown, text: &str) -> usize {
    app.screen().lines().position(|l| l.contains(text)).unwrap_or_else(|| panic!("no '{text}':\n{}", app.screen()))
}

#[test]
fn the_focus_begins_with_what_the_page_is_about() {
    let (app, _) = with(alone());
    // Not with the settings in its head.
    assert_eq!(app.at(), "start.create");
    app.key(KeyCode::Down);
    assert_eq!(app.at(), "start.join");
    app.key(KeyCode::Up);
    app.key(KeyCode::Up);
    assert_eq!(app.at(), "settings");
    // From the first one back to the last.
    app.key(KeyCode::BackTab);
    assert_ne!(app.at(), "settings");
    // The person went there, so it stays where the page is drawn anew.
    let at = app.at();
    cbb_desk::ui::touch();
    app.draw();
    assert_eq!(app.at(), at);
}

/// The line above with its Close goes: an Enter still falls on what the person chose.
#[test]
fn the_focus_stays_when_something_above_it_goes() {
    let (app, _) = with(group(devices([(2, "Phone")])));
    app.press("settings");
    let says = |text: Option<&str>| {
        app.app.says(text.map(str::to_owned));
        app.draw();
        assert_eq!(app.screen().contains("Created."), text.is_some(), "{}", app.screen());
    };
    for id in ["advanced", "settingsDone"] {
        says(Some("Created."));
        app.go(id);
        for text in [None, Some("Created."), None] {
            says(text);
            assert_eq!(app.at(), id, "{text:?}");
        }
    }
    // What had the focus went itself: the next one takes it.
    says(Some("Created."));
    app.press("settings.message.close");
    assert!(!app.at().is_empty() && app.at() != "settings.message.close");
}

/// The message goes, and each row stands where the one above it stood: on the way of the
/// switch there is a menu now, and the Enter must not open it.
#[test]
fn the_focus_does_not_go_to_what_stands_in_the_old_place() {
    let mut state = group(devices([(2, "Phone")]));
    let paste = ComputerPasteReceive { on: true, ..ComputerPasteReceive::default() };
    state.engine.as_mut().expect("the engine").paste = Some(paste);
    let engine = FakeEngine::new(state);
    engine.hello.borrow_mut().capabilities.push("paste.receive".into());
    let app = Shown::with(engine.clone(), Box::new(Screens::default()), "en", PLAIN, (80, 24));
    app.app.start();
    app.app.settings.set_advanced(true);
    app.draw();
    app.press("settings");
    let way = || app.stage.borrow().focused().map(|s| s.path.clone()).expect("a focus");
    let says = |text: Option<&str>| {
        app.app.says(text.map(str::to_owned));
        app.draw();
    };
    says(Some("Created."));
    app.go("max-copy-away");
    let (with_it, ()) = (way(), says(None));
    assert_eq!(app.at(), "max-copy-away");
    let without = way();
    app.go("paste.enter");
    says(Some("Created."));
    // What makes this case: the way of the one is that of the other without the message.
    assert!(with_it != without && way() == without, "{with_it} {without} {}", way());
    says(None);
    assert_eq!(app.at(), "paste.enter");
    app.key(KeyCode::Enter);
    assert!(app.stage.borrow().menu().is_none(), "{}", app.screen());
    let enters = engine.of(|op| match op {
        Op::ComputerPasteReceive(p) => Some(p.enter),
        _ => None,
    });
    assert_eq!(enters, [true]);
}

/// Rows of one kind have buttons of one name: the Enter falls on that of the chosen device.
#[test]
fn the_focus_stays_in_its_row() {
    let all = [(2, "Phone"), (3, "Laptop"), (4, "Tablet")];
    let (app, engine) = with(group(devices(all)));
    app.go_named("tile", "Laptop");
    engine.says(AppState { revision: 2, ..group(devices(all.into_iter().skip(1))) });
    app.draw();
    app.key(KeyCode::Enter);
    assert_eq!(app.app.selected(), Some(key(3)));

    // The line that the engine is away comes above the rows, and goes.
    let screens = Rc::new(FakeScreens::default());
    let row = |(n, name): (u8, &str)| Row {
        device: Some(DeviceRef { id: vec![n], name: name.into() }),
        state: State::Present as i32,
        keeps: true,
        can: true,
    };
    let copies = CopiesScreen { devices: all.map(row).into(), recovery: true, ..CopiesScreen::default() };
    let screen = Screen {
        name: names::GC.into(),
        content: Some(Content::Copies(copies)),
        buttons: vec![Button { name: gc::DROP.into(), can: true, ..Button::default() }],
        ..Screen::default()
    };
    let away = Screen { wait: Some(Wait { what: What::Engine as i32 }), ..screen.clone() };
    screens.shown.borrow_mut().insert(names::GC.into(), screen.clone());
    let engine = FakeEngine::new(group(devices(all)));
    let app = Shown::with(engine.clone(), Box::new(Told(screens.clone())), "en", PLAIN, (80, 24));
    app.app.start();
    app.app.open(Kind::Copies);
    app.draw();
    app.go_named(gc::DROP, "Laptop");
    let at = || app.stage.borrow().focused().map(|s| (s.path.clone(), s.name.clone())).expect("a focus");
    let before = at();
    for (screen, same) in [(away, false), (screen, true)] {
        screens.coming.borrow_mut().push_back(screen);
        engine.event(Event::Process(ProcessState::default()));
        app.draw();
        assert_eq!((at().1, at().0 == before.0), (before.1.clone(), same));
    }
}

#[test]
fn a_question_with_danger_begins_with_the_way_back() {
    let (app, _) = with(group(devices([(2, "Phone")])));
    app.app.ask(Question::new("sure", "Sure?".into(), "Yes".into(), |_| {}).danger());
    app.draw();
    assert_eq!(app.at(), "question.no");
    app.key(KeyCode::Esc);
    assert!(app.app.sheets().is_empty());
}

#[test]
fn every_way_out() {
    for (code, held) in [('c', KeyModifiers::CONTROL), ('q', KeyModifiers::CONTROL), ('q', KeyModifiers::NONE)] {
        let (app, _) = with(alone());
        app.key_with(KeyCode::Char(code), held);
        assert_eq!(app.over.get(), Some(End::Left), "{code} {held:?}");
    }
    // In a field and in a sheet the letter is a letter.
    let (app, _) = with(alone());
    app.press("settings");
    app.key(KeyCode::Char('q'));
    assert_eq!(app.over.get(), None);
}

#[test]
fn a_device_has_its_card_and_its_menu() {
    let (app, engine) = with(managed(&[(2, "Phone"), (3, "Laptop")]));
    app.says("3 of 3 online");
    app.go_named("tile", "Phone");
    app.key(KeyCode::Enter);
    app.says("[ Back ]");
    app.says("Phone");
    assert!(!app.screen().contains("Laptop"), "the card is a page of its own:\n{}", app.screen());
    // The mute's menu, and a line of it.
    app.press(dc::MUTE);
    assert!(app.stage.borrow().menu().is_some());
    app.key(KeyCode::Esc);
    assert!(app.stage.borrow().menu().is_none());
    app.press(dc::MUTE);
    app.choose(&["For an hour"]);
    let sent = engine.of(|op| match op {
        Op::CommandSend(CommandSend { command: Some(Command::Mute(m)), .. }) => Some(m.for_ms),
        _ => None,
    });
    assert_eq!(sent.len(), 1, "{sent:?}");
    // Back to the list, where the device still has the focus.
    app.key(KeyCode::Esc);
    app.says("Laptop");
    assert_eq!(app.at(), "tile");
    app.key(KeyCode::Char(' '));
    assert!(app.stage.borrow().menu().is_some(), "{}", app.screen());
    let empty = |line: &str| line.trim_start().strip_prefix('|').is_some_and(|l| l.trim_matches([' ', '|']).is_empty());
    assert!(!app.screen().lines().any(empty), "nothing is over what is parted:\n{}", app.screen());
}

#[test]
fn a_refusal_is_said_with_its_reason() {
    let (app, engine) = with(managed(&[(2, "Phone")]));
    engine.answer(|op| {
        let mutes = matches!(op, Op::CommandSend(_));
        mutes.then(|| Ok(refused("command/odd", ErrorKind::Refused, "what the engine said of it")))
    });
    app.go_named("tile", "Phone");
    app.key(KeyCode::Enter);
    let mutes = || {
        app.press(dc::MUTE);
        app.choose(&["For an hour"]);
    };
    mutes();
    assert!(app.logged.borrow().iter().any(|l| l.contains("command/odd")), "{:?}", app.logged.borrow());
    assert!(!app.screen().contains("command/odd"), "{}", app.screen());
    app.settings.set_error_details(Some(true));
    mutes();
    app.says("command/odd");
    app.says("what the engine said of it");
    // The files of the menu are asked for by their paths.
    app.press(dc::SEND_FILES);
    app.choose(&["Folder"]);
    assert!(app.system.was_asked("folder"));
}

#[test]
fn a_collection_has_its_devices_under_it() {
    let mut state = managed(&[(2, "Phone"), (3, "Laptop"), (4, "Tablet")]);
    let tiles = vec![collection("c1", "Living room", &[2, 3]), of(Of::Device(vec![4]))];
    state.view = Some(DevicesViewResult { tiles, ..DevicesViewResult::default() });
    let (app, engine) = with(state);
    assert!(line(&app, "Living room") < line(&app, "  > Laptop") && line(&app, "Laptop") < line(&app, "> Tablet"));
    app.go_named("tile", "Living room");
    app.key(KeyCode::Enter);
    app.choose(&["Ungroup"]);
    let ungroups = engine.of(|op| match op {
        Op::DevicesArrange(DevicesArrange { op: Some(Change::Ungroup(u)) }) => Some(u.collection.clone()),
        _ => None,
    });
    assert_eq!(ungroups, ["c1"]);
    app.go_named("tile", "Laptop");
    app.key(KeyCode::Enter);
    assert_eq!(app.app.selected(), Some(key(3)));
    app.says("[ Back ]");
}

#[test]
fn a_wide_terminal_has_the_card_beside_the_list() {
    let (app, _) = sized(managed(&[(2, "Phone"), (3, "Laptop")]), (140, 40));
    app.go_named("tile", "Phone");
    app.key(KeyCode::Enter);
    let list = app.screen().lines().find(|l| l.contains("Laptop")).expect("the list stays").to_owned();
    assert!(app.has(dc::MUTE), "{list}");
    assert!(app.screen().lines().any(|l| l.contains("Laptop") || l.contains("Type")));
}

#[test]
fn text_is_typed_and_pasted() {
    let (app, engine) = with(managed(&[(2, "Phone")]));
    app.go_named("tile", "Phone");
    app.key(KeyCode::Enter);
    app.press(dc::RENAME);
    assert_eq!(app.at(), "question.field");
    for _ in 0..5 {
        app.key(KeyCode::Backspace);
    }
    assert_eq!(app.typed(), "");
    app.types("Pxel");
    app.key(KeyCode::Home);
    app.key(KeyCode::Right);
    app.types("i");
    assert_eq!(app.typed(), "Pixel");
    app.key(KeyCode::Delete);
    assert_eq!(app.typed(), "Piel");
    app.key(KeyCode::End);
    // Several lines are one, and what would steer the terminal is not taken.
    app.paste(" of\nmine\x1b[2J\n");
    assert_eq!(app.typed(), "Pielof mine[2J");
    for _ in 0.." mine[2J".len() {
        app.key(KeyCode::Backspace);
    }
    app.key(KeyCode::Enter);
    let names = engine.of(|op| match op {
        Op::DevicesDisplayName(r) => Some(r.name.clone()),
        _ => None,
    });
    assert_eq!(names, ["Pielof"]);
}

#[test]
fn a_long_list_scrolls_with_the_focus_and_the_pages() {
    let many: Vec<(u8, &str)> = (2..40).map(|n| (n, &*Box::leak(format!("Device {n}").into_boxed_str()))).collect();
    let (app, _) = with(group(devices(many)));
    app.says("PgUp PgDn");
    assert!(!app.screen().contains("Device 39"));
    app.go_named("tile", "Device 39");
    app.says("Device 39");
    app.key(KeyCode::PageUp);
    assert!(!app.screen().contains("Device 39"), "{}", app.screen());
    app.key(KeyCode::PageDown);
    app.says("Device 39");
    // The head stays, and the state of the exchange.
    assert_eq!(line(&app, "39 of 39 online"), 2);
    app.says("Connected");
    // The search takes the letters once it is open.
    app.key_with(KeyCode::Char('f'), KeyModifiers::CONTROL);
    assert_eq!(app.at(), "search");
    app.types("device 17");
    app.says("Device 17");
    assert!(!app.screen().contains("Device 18"));
}

#[test]
fn every_size_is_drawn() {
    let state = || group(devices([(2, "Phone"), (3, "Laptop")]));
    for size in [(1, 1), (10, 3), (20, 8), (40, 12), (80, 24), (109, 30), (112, 30), (300, 90)] {
        let (app, _) = sized(state(), size);
        for _ in 0..12 {
            app.key(KeyCode::Tab);
        }
        app.app.open(Kind::Settings);
        app.draw();
        assert_eq!(app.screen().split('\n').count(), usize::from(size.1), "{size:?}");
    }
}

#[test]
fn a_menu_is_gone_through_with_the_keys() {
    let (app, _) = with(managed(&[(2, "Phone"), (3, "Laptop")]));
    app.go_named("tile", "Phone");
    app.key(KeyCode::Char(' '));
    let lines = || app.stage.borrow().menu().map(|m| m.lines().iter().map(|l| l.text.clone()).collect::<Vec<_>>());
    let top = lines().expect("a menu");
    app.says("Move to collection >");
    // The first line opens more, and the way back leads to it.
    app.key(KeyCode::Right);
    let under = lines().expect("the menu under it");
    assert_ne!(under, top);
    app.key(KeyCode::Left);
    assert_eq!(lines(), Some(top.clone()));
    app.key(KeyCode::Up);
    app.key(KeyCode::Right);
    assert_eq!(lines(), Some(top), "up from the first line comes to the last, which opens nothing");
    app.key(KeyCode::Down);
    app.key(KeyCode::Enter);
    assert_eq!(lines(), Some(under));
    app.key(KeyCode::Esc);
    app.key(KeyCode::Esc);
    assert_eq!(lines(), None);
    assert!(app.screen().contains("3 of 3 online"), "only the menu went:\n{}", app.screen());
}

#[test]
fn the_keys_reach_the_ends_of_a_page() {
    let (app, _) = with(managed(&[(2, "Phone"), (3, "Laptop")]));
    app.go_named("tile", "Phone");
    app.key(KeyCode::Home);
    let first = app.at();
    app.key(KeyCode::Right);
    assert_ne!(app.at(), first);
    app.key(KeyCode::Left);
    assert_eq!(app.at(), first);
    app.key(KeyCode::End);
    let last = app.at();
    assert_ne!(last, first);
    app.key(KeyCode::Tab);
    assert_eq!(app.at(), first, "the end leads to the beginning");
    app.key(KeyCode::BackTab);
    assert_eq!(app.at(), last);
}

/// What a camera sees of the terminal: two rows of the picture a line, each cell four dots wide.
fn seen(app: &Shown) -> (Vec<u8>, usize) {
    let cells = app.cells.borrow();
    let black = Some(ratatui_core::style::Color::Black);
    let mut picture = Vec::new();
    for row in cells.content.chunks(usize::from(cells.area.width)) {
        for upper in [true, false] {
            let dark =
                |c: &ratatui_core::buffer::Cell| c.symbol() == "▀" && Some(if upper { c.fg } else { c.bg }) == black;
            let dots: Vec<u8> = row.iter().flat_map(|c| [if dark(c) { 0 } else { 255 }; 4]).collect();
            picture.extend(std::iter::repeat_n(dots, 4).flatten());
        }
    }
    (picture, usize::from(cells.area.width) * 4)
}

#[test]
fn a_code_shows_on_the_whole_screen() {
    let link = "cbb://joiner?AUcBAA0AAABAW6LUWJc-8B1nxEo4aCSZzm57fOz3LMH9QR3ufw_lpuWG4FFcipi1dZD1MPpVpN5adbODckXabv";
    let shows = |size| {
        let screens = Rc::new(FakeScreens::default());
        let code = ShowCode { qr: link.into(), digits: "58203174".into(), ..ShowCode::default() };
        let content = JoiningScreen { step: Step::Show as i32, code: Some(code), ..JoiningScreen::default() };
        let screen = Screen { name: names::JN.into(), content: Some(Content::Joining(content)), ..Screen::default() };
        screens.shown.borrow_mut().insert(names::JN.into(), screen);
        let app = Shown::with(FakeEngine::new(alone()), Box::new(Told(screens)), "en", PLAIN, size);
        app.app.start();
        app.app.open(Kind::Join(Join { screen: names::JN, ..Join::default() }));
        app.draw();
        app
    };
    let read = |app: &Shown| {
        let (picture, width) = seen(app);
        cbb_desk::qr::read(&picture, width, picture.len() / width)
    };
    // It has no room beside the digits, so a button shows it alone, until the next key.
    let app = shows((80, 24));
    app.says("5820 3174");
    assert!(read(&app).is_empty());
    app.press("JN.qr");
    assert_eq!(read(&app), [link]);
    app.key(KeyCode::Char('x'));
    app.says("5820 3174");
    // A larger terminal has room for both.
    let app = shows((100, 60));
    app.says("5820 3174");
    assert_eq!(read(&app), [link], "{}", app.screen());
    // A smaller one says how large it has to be.
    let app = shows((50, 16));
    app.press("JN.qr");
    app.says("Make this window larger to see the QR code");
}
