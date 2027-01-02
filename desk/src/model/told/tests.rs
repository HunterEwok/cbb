// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::collections::BTreeSet;

use super::*;
use crate::api::{DeviceRef, Error, Why};
use crate::testing::{log, repository};

const UNKNOWN: &str = "The service answered something unexpected.";

/// The text, which says something and has no place that nothing filled.
fn filled(text: String, what: &str) -> String {
    assert!(!text.is_empty() && text != what, "{what}");
    let bare = text.replace("100%", "");
    assert!(!["%@", "%s", "%l", "%1"].iter().any(|p| bare.contains(p)), "{what}: {text}");
    text
}

fn code(code: &str, message: &str) -> Error {
    Error { code: code.into(), message: message.into(), ..Error::default() }
}

fn distinct(texts: impl IntoIterator<Item = String>) -> usize {
    texts.into_iter().collect::<BTreeSet<_>>().len()
}

/// The words in quotes of a part of the source.
fn words_of(part: &str, fits: impl Fn(&str) -> bool) -> BTreeSet<&str> {
    part.split('"').skip(1).step_by(2).filter(|w| fits(w)).collect()
}

fn lower(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

fn source() -> String {
    repository("desk/src/model/told.rs")
}

/// Every code that the app knows has words of its own, in each language with
/// all that goes into them.
#[test]
fn every_error_has_its_words() {
    let source = source();
    let part = &source[source.find("fn moving(").unwrap()..source.find("/// Why the files that a person").unwrap()];
    let mut codes = words_of(part, |w| w.split_once('/').is_some_and(|(a, b)| lower(a) && lower(b)));
    codes.extend(["server/tls", "server_link/hash", "rights/other"]);
    assert!(codes.len() > 90, "{}", codes.len());
    for (language, _) in words::LANGUAGES {
        words::speak(language);
        let general = error(&code("other/thing", "x"));
        for one in &codes {
            assert_ne!(filled(error(&code(one, "wrong PIN; 2 tries")), one), general, "{one}");
        }
    }
}

#[test]
fn the_kind_says_what_the_code_does_not() {
    let kinds = [Kind::Unspecified, Kind::Refused, Kind::Failed, Kind::Unavailable, Kind::Bug];
    assert_eq!(distinct(kinds.map(|k| error(&Error { kind: k as i32, ..code("other/thing", "x") }))), 3);
}

#[test]
fn what_a_yubikey_refused() {
    let card = |message| error(&code("recovery/card", message));
    assert_eq!(card("wrong PIN; 2 tries left"), "Wrong PIN. Tries left before the YubiKey blocks it: 2.");
    let refusals = [
        "the PIN is blocked",
        "older than firmware 5.3",
        "holds no recovery key",
        "already holds this group's recovery key",
        "no free retired PIV slot",
        "two recovery keys",
        "the management key",
        "odd",
    ];
    assert_eq!(distinct(refusals.map(card)), refusals.len());
}

#[test]
fn every_refused_command_has_its_words() {
    let source = source();
    let part =
        &source[source.find("pub fn command(").unwrap()..source.find("/// The title of a quick action").unwrap()];
    let whys = words_of(part, lower);
    assert!(whys.len() > 20);
    for why in &whys {
        assert!(*why == "empty" || filled(command(why, "Mac"), why).contains("Mac"), "{why}");
    }
    // "no_user" and "late" say what another word says too.
    assert_eq!(distinct(whys.iter().map(|w| command(w, "Mac"))), whys.len() - 2);
    assert!(command("locked", "").starts_with("The device"));
    let actions = ["lock", "sleep", "reboot", "shutdown", "cancel-shutdown", "restart", "keyboard-layout"];
    assert_eq!(distinct(actions.map(|a| filled(action(a), a))), actions.len());
    assert_eq!(action("my-script"), "my-script");
}

#[test]
fn a_failure_in_words_with_its_cause() {
    use tree::Why::{LongPath, Nothing, TooLarge, TooMany, Unread};
    let words = [Nothing, TooLarge, TooMany, LongPath, Unread].map(refused_files);
    assert_eq!(distinct(words), 5);
    let away = |why| of(&Failure::Away(why, "the socket".into()));
    assert!(away(Away::Denied).0.contains("cbb group"));
    assert!(away(Away::Broken).1.contains("the socket"));
    let refused = tree::Refused { why: TooMany, details: "x".into() };
    assert_eq!(of(&Failure::Files(refused)), (refused_files(TooMany), "TooMany: x".into()));
    assert_eq!(of(&Failure::Said("said".into(), "why".into())), ("said".into(), "why".into()));
    assert_eq!(of(&Failure::Engine(code("a/b", ""))), (UNKNOWN.into(), "a/b: ".into()));
    assert_eq!(of(&Failure::other_answer("x")).0, UNKNOWN);
    assert_eq!(of(&Failure::Cancelled).0, "You did not confirm it, so nothing changed.");
    let (text, cause) = of(&Failure::new("clip/gone", Kind::Failed, "gone", "the file x"));
    assert_eq!(text, "These files are no longer on this device.");
    assert_eq!(cause, "clip/gone (FAILED): gone\nthe file x");
}

#[test]
fn every_reason_has_its_words_and_its_advice() {
    let source = source();
    let part = &source[source.find("pub fn why(").unwrap()..source.find("fn arg<").unwrap()];
    let codes = words_of(part, |w| lower(w) && w.len() > 2);
    assert!(codes.len() > 20);
    for one in codes {
        for until in [0, 1_900_000_000_000] {
            let device = DeviceRef { name: "Mac".into(), ..DeviceRef::default() };
            let level = if until == 0 { Level::Stop } else { Level::Info };
            let full = Why {
                code: one.into(),
                value: "9".into(),
                until_ms: until,
                device: Some(device.clone()),
                devices: vec![device],
                level: level as i32,
                ..Why::default()
            };
            filled(why(&full), one);
            advice(&full).map(|a| filled(a, one));
        }
        filled(why(&Why { code: one.into(), ..Why::default() }), one);
    }
    let odd = Why { code: "odd".into(), ..Why::default() };
    assert_eq!((why(&odd), advice(&odd)), ("odd".into(), None));
}

fn row(kind: &str, args: &[(&str, &str)]) -> notices_screen::Row {
    let args = args.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    let notice = Notice { id: kind.into(), kind: kind.into(), args, ..Notice::default() };
    notices_screen::Row { notice: Some(notice), device: "Mac".into(), ..Default::default() }
}

#[test]
fn every_notice_has_its_words() {
    let names = Names::from([("02".into(), "Mac".into())]);
    let kinds = [
        "change_arriving",
        "asks_to_join",
        "device_left",
        "recovery_not_saved",
        "root_changed",
        "group_conflict",
        "device_key_copied",
        "admins_chip_key",
        "last_recovery_key",
        "former_recovery_key",
        "action_refused",
        "action_no_answer",
        "cancel_refused",
        "refused",
    ];
    let says = |kind| filled(notice(&row(kind, &[("by", "02"), ("name", "Mac"), ("from", "TV")]), &names), kind);
    assert_eq!(distinct(kinds.map(says)), kinds.len());
    assert_eq!(notice(&row("action_refused", &[("code", "command/locked")]), &names), command("locked", "Mac"));
    assert!(notice(&row("former_recovery_key", &[("yubikey", "123")]), &names).contains("YubiKey 123"));
    assert_eq!(notice(&row("odd", &[]), &names), "odd");
    assert_eq!(notice(&Default::default(), &names), "");
    let whys = ["paste_off", "enter_off", "console_off", "app_closed", "action_off", "action_key_in_file", "other"];
    let refusals = whys.map(|w| filled(refused(&row("", &[("by", "02"), ("why", w)]).notice.unwrap(), &names), w));
    assert!(refusals.iter().all(|t| t.contains("Mac")));
    assert_eq!(distinct(refusals), whys.len());
    assert!(refused(&row("", &[("by", "ff")]).notice.unwrap(), &names).contains("ff"));
}

#[test]
fn the_error_details_follow_the_setting_and_are_always_in_the_log() {
    let (log, lines) = log();
    let settings = Rc::new(Settings::new(None, log.clone()));
    let tell_ = Teller::new(settings.clone(), log);
    assert_eq!(["1", "0", "", "yes"].map(asked), [Some(true), Some(false), None, None]);
    if std::env::var_os("CBB_DEBUG").is_none() {
        assert_eq!(tell_.details(), cfg!(debug_assertions));
    }
    for on in [true, false, true] {
        tell_.details_unless_set(on);
        assert_eq!(tell_.details(), on);
    }
    let gone = Failure::new("clip/gone", Kind::Failed, "gone", "x");
    settings.set_error_details(Some(false));
    assert!(!tell_.details());
    assert_eq!(tell_.error(&gone), "These files are no longer on this device.");
    assert!(lines.borrow()[0].ends_with("clip/gone (FAILED): gone\nx"));
    settings.set_error_details(Some(true));
    assert_eq!(tell_.error_as(&gone, Some("Own words.".into())), "Own words.\n\nclip/gone (FAILED): gone\nx");
    assert!(tell_.again(&gone).ends_with("gone\nx"));
    assert_eq!(lines.borrow().len(), 2);
    assert_eq!(
        tell_.told(None, &code("clip/gone", "gone")),
        "These files are no longer on this device.\n\nclip/gone: gone"
    );
    assert_eq!(tell_.shown("text".into(), ""), "text");
}
