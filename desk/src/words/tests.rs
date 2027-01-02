// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::collections::BTreeSet;

use super::*;
use crate::testing::{quoted, sources};

/// The places of a text in the order of the alphabet, each without its number.
fn places(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find('%') {
        rest = &rest[at + 1..];
        let Some((len, _)) = place(rest) else { continue };
        let kind = &rest[..len];
        all.push(kind.rsplit('$').next().unwrap().to_owned());
        rest = &rest[len..];
    }
    all.sort();
    all
}

/// A text that is not in the catalogue would stay English in every language,
/// and one that no app of a computer says anymore has no place here.
#[test]
fn every_text_of_the_apps_is_in_every_language() {
    let said: BTreeSet<String> = ["desk/src", "apps/linux/src", "console/src"]
        .iter()
        .flat_map(|folder| sources(folder))
        .flat_map(|s| quoted(&s, "t!("))
        .collect();
    assert!(said.len() > 500, "{}", said.len());
    for (code, name) in LANGUAGES.iter().filter(|l| l.0 != "en") {
        let known: BTreeSet<String> = texts(code).into_keys().collect();
        let missing: Vec<_> = said.difference(&known).collect();
        assert!(missing.is_empty(), "{name}: {missing:#?}");
        let idle: Vec<_> = known.difference(&said).collect();
        assert!(idle.is_empty(), "{name} has what nothing says: {idle:#?}");
    }
}

#[test]
fn every_translation_has_the_places_of_its_text() {
    for (code, _) in TEXTS {
        for (english, text) in texts(code) {
            assert_eq!(places(&english), places(&text), "{code}: {english}");
        }
    }
}

#[test]
fn the_language_is_the_first_wish_that_the_app_speaks() {
    assert_eq!(choose([Some(""), None, Some("ru_RU.UTF-8"), Some("es")]), "ru");
    assert_eq!(choose([Some("iw-IL")]), "he");
    assert_eq!(choose([Some("fr-FR"), Some("zh-Hant-TW")]), "zh");
    assert_eq!(choose([Some("fr:sw:en")]), "sw");
    assert_eq!(choose([Some("C.UTF-8"), Some("ru")]), "en");
    assert_eq!(choose([Some("fr"), Some("de")]), "en");
    assert_eq!(of_surroundings("hi"), "hi");
    speak("ar");
    assert!(right_to_left());
    assert_eq!(list(["a", "b"]), "a\u{60c} b");
    speak("zh");
    assert!(!right_to_left());
    assert_eq!(list(["a", "b"]), "a\u{3001}b");
    speak("fr");
    assert_eq!((language(), list(["a", "b"])), ("en", "a, b".into()));
}

#[test]
fn what_goes_into_the_places() {
    assert_eq!(t!("%lld of %lld online", 2, 5), "2 of 5 online");
    assert_eq!(fill("%2$@ before %1$@, 100%%", &[&"a", &"b"]), "b before a, 100%");
    assert_eq!(fill("only %@", &[]), "only %@");
    assert_eq!(fill("%@ %@", &[&"x"]), "x %@");
    assert_eq!(fill("50% of %0$@ %12", &[&"x"]), "50% of %0$@ %12");
    assert_eq!(fill("the end %", &[&"x"]), "the end %");
    speak("ru");
    assert_eq!(t!("%lld of %lld online", 2, 5), "\u{412} \u{441}\u{435}\u{442}\u{438}: 2 \u{438}\u{437} 5");
}

#[test]
fn sizes() {
    for (bytes, text) in [
        (0, "0\u{a0}B"),
        (999, "999\u{a0}B"),
        (1_500, "2\u{a0}KB"),
        (1_500_000, "1.5\u{a0}MB"),
        (2_000_000, "2\u{a0}MB"),
        (250_000_000, "250\u{a0}MB"),
        (5_000_000_000, "5\u{a0}GB"),
        (5_000_000_000_000, "5000\u{a0}GB"),
    ] {
        assert_eq!(size(bytes), text);
    }
    speak("ru");
    assert_eq!(size(1_500_000), "1,5\u{a0}MB");
}
