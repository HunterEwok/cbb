// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The whole app, from the button to the engine: the real window, the real
//! logic of the screens and the engine's own library, with the made-up groups
//! that it has for this (docs/scenario.md names the steps).

use std::rc::Rc;
use std::{cell::Cell, fs};

use cbb_desk::api::{EngineConfig, engine_config::Fake, error::Kind as ErrorKind};
use cbb_desk::content;
use cbb_desk::engine::Failure;
use cbb_desk::look::tokens::THEMES;
use cbb_desk::model::devices::{Connection, Reads};
use cbb_desk::model::sheet::{Kind, Sheet};
use cbb_desk::system::{Allow, PasteConsent, Refused};
use cbb_desk::views::main;
use cbb_desktop::inside::core::Core;
use cbb_desktop::ui::{Chord, Key};
use cbb_screens::{Screens, names};
use gtk::prelude::*;
use names::{ad, dc, hm, ji, lv, mv};

use super::shown::Shown;

const KEY: &str = "ABCD EFGH IJKL MNOP QRST UVWX YZ23 4567 ABCD EFGH IJKL MNOP QRST UVWX YZ23 4567";

/// The engine with a group of its own making: no_group, member, admin, root or root_key_lost.
async fn with(scenario: &'static str) -> Shown {
    let config = move || EngineConfig {
        name: "Desk".into(),
        os: "linux".into(),
        version: "0.7.0".into(),
        fake: Some(Fake { scenario: scenario.into(), step_ms: 30 }),
        host: vec!["media.receive".into(), "recovery.card".into()],
        ..EngineConfig::default()
    };
    let engine = Core::new(Box::new(config), Box::new(|_| {}));
    let app = Shown::new(Rc::new(engine), Box::new(Screens::default()), "en");
    app.app.start();
    app.until(|| app.app.state().is_some(), "the state").await;
    if scenario != "no_group" {
        let there = || app.app.screen(names::HM).is_some() && app.app.screen(names::DC).is_some();
        app.until(there, "the screens of a group").await;
    }
    app
}

/// Nothing broke unseen.
fn sound(app: &Shown) {
    let logged = app.logged.borrow();
    let bugs: Vec<&String> = logged.iter().filter(|l| l.to_lowercase().contains("bug")).collect();
    assert!(bugs.is_empty(), "{bugs:?}");
}

fn key_of(app: &Shown, device: &str) -> String {
    app.app.devices().iter().find(|d| d.shown() == device).expect("the device").id_hex()
}

async fn chosen(app: &Shown, device: &str) {
    let id = key_of(app, device);
    app.app.select(&id);
    let there = || {
        let screen = app.app.screen(names::DC);
        content!(screen.as_deref(), Device).and_then(|d| d.device.as_ref()).is_some_and(|d| d.id_hex() == id)
    };
    app.until(there, &format!("the card of {device}")).await;
}

fn last(app: &Shown) -> Sheet {
    app.app.sheets().last().expect("a sheet").clone()
}

fn closed(app: &Shown) -> bool {
    app.app.sheets().is_empty()
}

// A group is made, and a device added.

#[gtk::test]
async fn a_group_is_made_and_a_device_added() {
    let app = with("no_group").await;
    assert!(!app.has("add"));
    app.go("start.create").await;
    app.comes("CR.key").await;
    assert_eq!(app.text_of("CR.key").replace('\n', " "), KEY);
    // The key does not go without the person's word.
    assert!(!app.app.may_leave(&last(&app).kind));
    app.go("CR.print").await;
    assert!(app.system.was_asked("print"));
    app.go("CR.skip").await;
    app.yes("question.no").await;
    app.go("CR.done").await;
    app.yes("kept").await;
    app.says("The group is made").await;
    app.until(|| app.app.is_root(), "the main device").await;
    assert!(app.app.highlights_add());
    assert!(app.app.new_key().is_none());

    app.go("add").await;
    assert!(!app.app.highlights_add());
    app.go(ad::ADD).await;
    app.says("Pixel joined the group.").await;
    assert!(closed(&app));
    app.until(|| app.parts("tile").len() == 2, "the tile of the new device").await;
    sound(&app);
}

#[gtk::test]
async fn a_group_is_made_without_keeping_the_key() {
    let app = with("no_group").await;
    app.go("start.create").await;
    app.go("CR.yubikey").await;
    app.comes("question").await;
    assert!(!app.the("pin").can());
    app.types("question.field", "123456").await;
    app.go("pin").await;
    // A YubiKey took it: the sheet stays, to be printed too.
    app.until(|| app.app.new_key().is_some_and(|k| k.on_card.get()), "the key on the card").await;
    assert!(!app.has("CR.skip"));
    assert!(app.text_of("CR.message").contains("YubiKey"));
    app.go("CR.done").await;
    app.says("The group is made").await;
    sound(&app);
}

/// An admin gives the new device's code, and the person at the main device answers.
#[gtk::test]
async fn an_admin_adds_a_device_by_its_digits() {
    let app = with("admin").await;
    app.go("add").await;
    app.comes("AD.main").await;
    assert!(!app.the(ad::CODE).can());
    app.types("AD.field", "1111 1111").await;
    app.go(ad::CODE).await;
    app.comes("AD.problem").await;
    app.comes("AD.field").await;
    app.types("AD.field", "12345678").await;
    app.go(ad::CODE).await;
    app.says("Pixel joined the group.").await;
    assert!(app.system.consents.borrow().is_empty() && app.system.allows.borrow().is_empty());
    sound(&app);
}

#[gtk::test]
async fn an_invitation_brings_a_device() {
    let app = with("root").await;
    app.app.join(names::IN);
    app.go(names::r#in::ACCEPT).await;
    app.says("The device joined the group;").await;
    assert!(app.system.consents.borrow().is_empty());
    sound(&app);
}

// This device joins.

/// What the service turns on for a device that came into a group.
const ENTER: PasteConsent = PasteConsent { enter: true, no_lock_check: false };

#[gtk::test]
async fn this_device_joins_by_its_own_code() {
    let app = with("no_group").await;
    app.go("start.join").await;
    app.comes("join-notice").await;
    app.go("join-notice.close").await;
    assert!(closed(&app));
    app.go("start.join").await;
    app.go("join-notice.hide").await;
    app.go("join-notice.go").await;
    assert!(app.settings.skips_join_notice());
    app.says("Joined the group.").await;
    app.until(|| app.app.in_group(), "the group").await;
    assert!(!app.app.is_admin());
    assert!(!app.has("add"));
    app.until(|| !app.system.allows.borrow().is_empty(), "the administrator's part").await;
    assert_eq!(app.system.consents.take(), [ENTER]);
    assert_eq!(app.system.allows.take(), [Allow::Joined]);
    sound(&app);
}

#[gtk::test]
async fn this_device_joins_by_an_invitation() {
    let app = with("no_group").await;
    app.settings.set_skips_join_notice(true);
    let file = app.system.folder.join("invitation");
    app.go("start.invitation").await;
    app.system.invitation.replace(Some(file.clone()));
    app.go("JI.file").await;
    app.comes("JI.problem").await;
    fs::write(&file, "cbb://join#fake\n").expect("the invitation");
    app.go("JI.file").await;
    app.system.breaks.replace(Some(Failure::Said(String::new(), "the folder is read-only".into())));
    app.go(ji::JOIN).await;
    app.says("Enter and line breaks stay off").await;
    assert!(app.logged.borrow().iter().any(|l| l.contains("the folder is read-only")));
    assert!(app.app.in_group());
    assert_eq!(app.system.consents.take(), [ENTER]);
    // The server came first, and with it all the rest.
    app.until(|| app.system.allows.borrow().len() == 2, "the administrator's part").await;
    assert_eq!(app.system.allows.take(), [Allow::Invitation("cbb://join#fake".into()), Allow::Internet]);
    sound(&app);
}

#[gtk::test]
async fn the_administrator_does_not_allow_it() {
    let app = with("no_group").await;
    app.settings.set_skips_join_notice(true);
    let file = app.system.folder.join("invitation");
    fs::write(&file, "cbb://join#fake\n").expect("the invitation");
    app.system.invitation.replace(Some(file));
    app.system.refuses.replace(Some(Refused::Closed));
    app.go("start.invitation").await;
    app.go("JI.file").await;
    app.go(ji::JOIN).await;
    // Nobody reached the server: the screen says so, and the way on is there.
    app.comes("JI.problem").await;
    assert!(!app.app.in_group());
    app.system.refuses.take();
    app.go(ji::AGAIN).await;
    app.until(|| app.app.in_group(), "the group").await;
    sound(&app);

    // After a joining it is a part that stays off.
    let app = with("no_group").await;
    app.settings.set_skips_join_notice(true);
    app.system.refuses.replace(Some(Refused::Closed));
    app.go("start.join").await;
    app.says("a restart or shutdown from another device, may not work").await;
    app.says("turn Internet off and on").await;
    assert!(app.app.in_group() && app.logged.borrow().iter().any(|l| l.contains("did not allow it")));
    app.system.refuses.replace(Some(Refused::ByHand("sudo cbb allow internet".into())));
    app.system.allows.take();
    app.go(hm::INTERNET_ON).await;
    app.yes(hm::AGREE).await;
    app.says("run: sudo cbb allow internet").await;
    assert_eq!(app.system.allows.take(), [Allow::Internet]);
    sound(&app);
}

// Links.

#[gtk::test]
async fn links_without_a_group() {
    let app = with("no_group").await;
    app.settings.set_skips_join_notice(true);
    let asked = Rc::new(Cell::new(0));
    let counts = asked.clone();
    app.app.on_window_asked(move || counts.set(counts.get() + 1));
    app.app.open_link("cbb://server?x");
    app.says("This is the link of a server.").await;
    app.app.open_link("cbb://joiner?x");
    app.says("Add the device on the group's main device.").await;
    app.app.open_link("cbb://other?secret");
    app.now().await;
    assert!(app.logged.borrow().iter().any(|l| l.contains("cbb://other")));
    assert!(!app.logged.borrow().iter().any(|l| l.contains("secret")));
    app.app.open_link(" cbb://join#fake ");
    app.go(ji::JOIN).await;
    app.says("Joined the group.").await;
    assert_eq!(asked.get(), 4);
    app.app.open_link("cbb://pair?x");
    app.says("This device is in a group already.").await;
    sound(&app);
}

#[gtk::test]
async fn links_in_a_group() {
    let app = with("root").await;
    app.app.open_link("cbb://joiner?x");
    app.go(ad::REFUSE).await;
    app.until(|| app.has(ad::AGAIN) || closed(&app), "the end of it").await;
    if !closed(&app) {
        app.go("joining.close").await;
    }
    app.app.open_link("cbb://server?x");
    app.comes("server").await;
    app.go("server.done").await;
    assert!(closed(&app));
    sound(&app);
}

// The devices.

/// A button of the card, and the yes to its question.
async fn ask(app: &Shown, button: &str) {
    app.go(button).await;
    app.yes(button).await;
}

#[gtk::test]
async fn a_device_is_muted_renamed_and_removed() {
    let app = with("root").await;
    assert_eq!(app.text_of("online"), "2 of 3 online");
    chosen(&app, "Mac").await;
    assert_eq!(app.text_of("panel.name"), "Mac");
    app.choose(&app.the(dc::MUTE), &["For an hour"]).await;
    app.go(dc::RENAME).await;
    app.comes("question").await;
    app.types("question.field", " ").await;
    assert!(!app.the(dc::RENAME).can());
    app.types("question.field", "Studio").await;
    app.yes(dc::RENAME).await;
    app.until(|| app.text_of("panel.name") == "Studio", "the new name").await;

    ask(&app, dc::TAKE_ADMIN).await;
    app.comes(dc::MAKE_ADMIN).await;
    ask(&app, dc::MAKE_ADMIN).await;
    app.comes(dc::TAKE_ADMIN).await;
    ask(&app, dc::REMOVE).await;
    app.until(|| app.app.devices().len() == 2, "the device gone").await;
    // Its card goes with it: this device's is there.
    assert_eq!(app.app.selected(), app.app.this().map(|d| d.id_hex()));
    sound(&app);
}

fn main_key(app: &Shown, key: Key) -> bool {
    main::pressed(&app.stage.ui, Chord { key, ctrl: true, alt: false })
}

#[gtk::test]
async fn a_device_off_the_group_and_a_member() {
    let app = with("member").await;
    // A member changes nothing of another device.
    chosen(&app, "Mac").await;
    assert!(!app.has(dc::RENAME) && !app.has(dc::REMOVE) && !app.has("add"));
    assert!(!main_key(&app, Key::Char('n')));
    chosen(&app, "Office PC").await;
    assert_eq!(app.text_of("panel.online"), "offline");
    assert!(!app.has(dc::SEND_FILES) || !app.the(dc::SEND_FILES).can());
    app.press("more").await;
    assert!(!app.has("device-id"));
    app.press("more").await;
    app.press("device-id").await;
    assert_eq!(Some(app.system.copied.borrow().clone()), app.app.selected());
    assert!(app.text_of("device-id").contains("Copied"));
    app.until(|| !app.text_of("device-id").contains("Copied"), "the ID again").await;
    sound(&app);
}

// The switches and the files.

#[gtk::test]
async fn the_switches_of_home() {
    let app = with("member").await;
    app.go(hm::OFF).await;
    app.until(|| app.has(hm::ON) && app.the(hm::ON).can(), "sync off").await;
    let home = app.app.screen(names::HM);
    assert_eq!(Connection::of(content!(home.as_deref(), Home)), Connection::Off);
    app.go("why").await;
    app.until(|| app.has("why-sheet") && app.app.screen(names::WH).is_some(), "the reasons").await;
    app.go("why.done").await;
    app.go(hm::ON).await;
    app.comes(hm::OFF).await;
    // The internet asks once.
    app.go(hm::INTERNET_ON).await;
    app.yes("question.no").await;
    assert!(!app.settings.agreed_internet());
    app.go(hm::INTERNET_ON).await;
    app.yes(hm::AGREE).await;
    app.comes(hm::INTERNET_OFF).await;
    assert!(app.settings.agreed_internet());
    app.until(|| !app.system.allows.borrow().is_empty(), "the administrator's part").await;
    assert_eq!(app.system.allows.take(), [Allow::Internet]);
    app.go(hm::INTERNET_OFF).await;
    app.go(hm::INTERNET_ON).await;
    app.comes(hm::INTERNET_OFF).await;
    assert!(closed(&app));
    sound(&app);
}

#[gtk::test]
async fn files_go_to_a_device() {
    let app = with("member").await;
    let file = app.system.folder.join("notes.txt");
    fs::write(&file, "notes").expect("the file");
    chosen(&app, "Mac").await;
    app.comes(dc::SEND_FILES).await;
    app.choose(&app.the(dc::SEND_FILES), &["Files"]).await;
    assert!(app.system.was_asked("files"));
    app.system.files.replace(vec![file.clone()]);
    app.choose(&app.the(dc::SEND_FILES), &["Folder"]).await;
    app.comes("FL8").await;
    app.until(|| !app.has("FL8"), "the end of it").await;
    // Dropped on its tile.
    let takes = app.named("tile", "Mac").node.takes_files.clone().expect("it takes files");
    takes(vec![file.clone()]);
    app.comes("FL8").await;
    assert!(app.named("tile", "Desk").node.takes_files.is_none());
    assert!(app.named("tile", "Office PC").node.takes_files.is_none());
    let mac = app.app.selected().expect("the Mac");
    app.app.send(vec![app.system.folder.join("none")], mac).await;
    app.says("The files could not be read.").await;
    sound(&app);
}

// The settings.

#[gtk::test]
async fn the_settings_of_the_group() {
    let app = with("root").await;
    let group = || app.app.state().and_then(|s| s.group.clone()).unwrap_or_default();
    app.go("settings").await;
    app.go("advanced").await;
    app.comes("ttl").await;
    app.pick("ttl", "15 min").await;
    app.says("Saved. Every device of the group follows it.").await;
    app.until(|| group().copy_ttl_ms == 900_000, "the new lifetime").await;
    app.press("settings.message.close").await;
    assert!(app.app.message().is_none());
    app.pick("secret-ttl", "30 s").await;
    app.until(|| group().secret_ttl_ms == 30_000, "the new lifetime").await;
    app.go("settings.message.close").await;
    app.go("attestation").await;
    app.comes("settings.message").await;
    app.go("admins-alone").await;
    app.until(|| group().admins_alone, "the admins").await;
    app.until(|| app.the("max-copy").can(), "the sizes").await;
    app.pick("max-copy", "500\u{a0}MB").await;
    app.until(|| app.picked("max-copy") == "500\u{a0}MB", "the size").await;
    app.pick("max-copy-away", "25\u{a0}MB").await;
    app.go(names::GC).await;
    app.comes("copies").await;
    app.go("copies.done").await;
    app.go(names::SV).await;
    app.comes("SV.server").await;
    assert_eq!(app.text_of("SV.server"), "cbb.tools");
    app.go("server.done").await;
    assert!(!app.has("move.open"));
    app.go("settingsDone").await;
    assert!(closed(&app));
    sound(&app);
}

#[gtk::test]
async fn the_settings_of_this_computer() {
    let app = with("no_group").await;
    app.go("settings").await;
    assert!(!app.has("advanced") && !app.has("leave"));
    app.press("appearance.dark").await;
    assert!(adw::StyleManager::default().is_dark());
    app.press("appearance.light").await;
    assert!(!adw::StyleManager::default().is_dark());
    for theme in &THEMES {
        app.press(&format!("theme.{}", theme.name)).await;
        assert_eq!(app.settings.theme(), theme.name);
    }
    app.pick("language", "\u{420}\u{443}\u{441}\u{441}\u{43a}\u{438}\u{439}").await;
    assert_eq!(app.settings.language(), "ru");
    app.press("sign-in").await;
    app.until(|| app.system.was_asked("sign-in false"), "the switch").await;
    app.settings.set_language("en");
    app.now().await;
    app.system.breaks.replace(Some(Failure::new("app/sign_in", ErrorKind::Failed, "the folder is read-only", "")));
    app.press("sign-in").await;
    app.comes("sign-in.problem").await;
    app.system.breaks.replace(None);
    // The details of errors show after seven clicks.
    for _ in 0..7 {
        assert!(!app.has("errorDetails"));
        app.press("version").await;
    }
    app.press("errorDetails").await;
    app.until(|| app.settings.error_details() == Some(true), "the switch").await;
    app.press("source").await;
    assert!(app.system.was_asked("browse https://github.com/HunterEwok/cbb"));
}

// The group moves here, and its end.

async fn gives_key(app: &Shown) {
    // Pasted into the first field, it fills them all.
    app.comes("MV.group.0").await;
    app.types("MV.group.0", KEY).await;
    let whole = || app.the("MV.group.15").widget.downcast::<gtk::Entry>().expect("a field").text() == "4567";
    app.until(whole, "the whole key").await;
    app.go(mv::KEY_SHEET).await;
}

#[gtk::test]
async fn the_group_moves_here() {
    let app = with("member").await;
    app.settings.set_advanced(true);
    app.go("settings").await;
    app.go("move.open").await;
    app.comes("MV.other").await;
    app.go("MV.other").await;
    app.types("MV.pin", "123").await;
    assert!(!app.the(mv::KEY_CARD).can());
    app.go("MV.other").await;
    gives_key(&app).await;
    let office = format!("{}.{}", mv::DEVICE, key_of(&app, "Office PC"));
    app.go(&office).await;
    let unticked = || {
        let screen = app.app.screen(names::MV);
        content!(screen.as_deref(), Move).is_some_and(|m| m.devices.iter().any(|r| !r.stays))
    };
    app.until(unticked, "the device unticked").await;
    app.go(mv::DEVICES_NEXT).await;
    app.comes("MV.key").await;
    assert!(app.app.new_key().expect("the new key").moves);
    app.go("MV.skip").await;
    app.yes("unsaved").await;
    app.says("main device now").await;
    assert!(app.system.consents.borrow().is_empty() && app.system.allows.borrow().is_empty());
    app.until(|| app.app.is_root(), "the main device").await;
    app.until(|| app.app.devices().len() == 2, "the group without the unticked device").await;
    sound(&app);
}

#[gtk::test]
async fn a_group_is_restored() {
    let app = with("no_group").await;
    app.go("start.restore").await;
    app.go(mv::CANCEL).await;
    assert!(closed(&app));
    app.go("start.restore").await;
    app.go("MV.other").await;
    app.types("MV.pin", "123456").await;
    app.go(mv::KEY_CARD).await;
    app.go(mv::DEVICES_NEXT).await;
    app.go("MV.yubikey").await;
    app.comes("question").await;
    app.types("question.field", "123456").await;
    app.go("pin").await;
    app.until(|| app.app.new_key().is_some_and(|k| k.on_card.get()), "the key on the card").await;
    app.go("MV.done").await;
    app.says("The group is restored").await;
    assert_eq!(app.system.consents.take(), [ENTER]);
    app.until(|| !app.system.allows.borrow().is_empty(), "the administrator's part").await;
    assert_eq!(app.system.allows.take(), [Allow::Joined]);
    app.until(|| app.app.is_root(), "the main device").await;
    sound(&app);
}

#[gtk::test]
async fn this_device_leaves() {
    let app = with("member").await;
    app.go("settings").await;
    app.go("leave").await;
    app.yes("question.no").await;
    assert!(app.app.in_group());
    app.go("leave").await;
    app.yes(lv::LEAVE).await;
    app.says("Left the group. This device can join a group again.").await;
    app.until(|| closed(&app) && app.has("start.create"), "the window without a group").await;
    sound(&app);
}

#[gtk::test]
async fn the_main_device_closes_its_group() {
    let app = with("root").await;
    app.go("settings").await;
    app.go("leave").await;
    app.comes("question").await;
    assert!(app.text_of("question.text").contains("Mac"));
    app.yes(lv::CLOSE).await;
    app.says("The group is closed.").await;
    // It stays there until it leaves by itself.
    app.until(|| app.app.group_closed(), "the closed group").await;
    app.go("leave").await;
    app.yes(lv::LEAVE).await;
    app.comes("start.create").await;
    sound(&app);
}

#[gtk::test]
async fn the_key_that_closes_the_group_is_gone() {
    let app = with("root_key_lost").await;
    app.go("settings").await;
    app.go("leave").await;
    app.yes(lv::CLOSE).await;
    let why = || app.app.sheets().iter().any(|s| matches!(&*s.kind, Kind::Question(q) if q.id != lv::CLOSE));
    app.until(why, "why it did not close").await;
    if app.has("LV.failed") {
        app.yes("LV.failed").await;
        app.go("leave").await;
    }
    app.yes(lv::LEAVE_OPEN).await;
    app.comes("start.create").await;
    sound(&app);
}
