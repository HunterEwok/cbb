// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use alloc::format;
use alloc::vec::Vec;

use super::*;
use crate::media::Part;

const ME: DeviceId = DeviceId([1; 32]);
const YOU: DeviceId = DeviceId([2; 32]);
/// The time of the group when a test begins.
const NOON: u64 = 1_800_000_000_000;

fn clip() -> Clip {
    Clip::new(ME, Times::default()).unwrap()
}

fn id(n: u8) -> Id {
    Id([n; 16])
}

fn text(t: &str) -> Content {
    Content { text: Zeroizing::new(t.into()), ..Content::default() }
}

fn hidden(t: &str) -> Content {
    Content { hidden: true, ..text(t) }
}

fn came(n: u8, time: u64, t: &str) -> Came {
    let text = Some(Zeroizing::new(t.into()));
    Came { stamp: Stamp { time, id: id(n) }, source: YOU, age: 0, hidden: false, text, html: None }
}

fn shown(c: &Clip) -> Option<&str> {
    c.held()?.text.as_ref().map(|t| t.as_str())
}

/// Whatever way they come in, every device ends with the copy that was made
/// last.
#[test]
fn an_older_copy_that_comes_late_does_not_replace_a_younger_one() {
    let mut all = Vec::from([came(1, NOON, "a"), came(3, NOON + 1, "c"), came(2, NOON + 1, "b")]);
    for turn in 0..6 {
        all.rotate_left(1);
        if turn == 3 {
            all.swap(0, 1);
        }
        let mut c = clip();
        for one in &all {
            c.take(0, Some(NOON), one.clone());
        }
        assert_eq!(shown(&c), Some("c"), "of one millisecond the greater ID: {turn}");
        for one in &all {
            assert_eq!(c.take(0, Some(NOON), one.clone()), Taken::Known, "nothing comes twice");
        }
    }
    // What is over keeps the older ones away too.
    let mut c = clip();
    c.take(0, Some(NOON), came(3, NOON + 1, "c"));
    assert!(c.tick(Times::default().life));
    assert_eq!(c.take(Times::default().life, Some(NOON), came(1, NOON, "a")), Taken::Known);
    assert_eq!(shown(&c), None);
}

#[test]
fn a_copy_made_here_is_newer_than_all_that_came() {
    let mut c = clip();
    c.take(0, Some(NOON), came(9, NOON + 500, "theirs"));
    // The clock here is behind.
    c.copy(1, NOON, id(1), text("mine"));
    assert_eq!((shown(&c), c.held().unwrap().stamp), (Some("mine"), NOON + 501));
    assert_eq!(c.take(2, Some(NOON), came(9, NOON + 500, "theirs")), Taken::Known);
}

#[test]
fn a_copy_ends_by_its_age_and_leaves_its_id() {
    let life = Times::default().life;
    let mut c = clip();
    c.take(1_000, Some(NOON), Came { age: 60_000, html: Some(Zeroizing::new("<b>".into())), ..came(1, NOON, "a") });
    assert_eq!(c.deadline(), Some(1_000 + life - 60_000), "its age counts from when it was made");
    assert!(!c.tick(1_000 + life - 60_001));
    assert!(c.tick(1_000 + life - 60_000));
    assert!(!c.tick(1_000 + life), "once");
    let h = c.held().unwrap();
    assert_eq!((h.id, h.text.is_none(), h.html.is_none(), c.deadline()), (id(1), true, true, None));
    // One that is already over does not come.
    let late = Came { age: life, ..came(2, NOON + 1, "b") };
    assert_eq!(c.take(0, Some(NOON), late), Taken::Refused(code::LATE));
    let hidden = Came { hidden: true, age: Times::default().hidden, ..came(3, NOON + 1, "b") };
    assert_eq!(c.take(0, Some(NOON), hidden), Taken::Refused(code::LATE), "a hidden one ends sooner");
    // The group owner changes how long they live: the one here as well.
    c.take(0, Some(NOON), came(4, NOON + 2, "d"));
    c.lifetimes(90_000, 10_000);
    assert_eq!((c.deadline(), c.life(true)), (Some(90_000), 10_000));
}

#[test]
fn a_copy_from_the_future_is_refused() {
    let mut c = clip();
    let most = NOON + AHEAD_MS;
    assert_eq!(c.take(0, Some(NOON), came(1, most + 1, "a")), Taken::Refused(code::AHEAD));
    assert_eq!(c.held(), None);
    assert_eq!(c.take(0, Some(NOON), came(1, most, "a")), Taken::New);
    // While nobody is sure of the time, there is no future.
    assert_eq!(c.take(0, None, came(2, u64::MAX - 1, "b")), Taken::New);
}

#[test]
fn a_hidden_text_stays_hidden_whatever_brings_it_back() {
    let mut c = clip();
    c.copy(0, NOON, id(1), Content { html: Some(Zeroizing::new("<b>".into())), ..hidden("hunter2") });
    let h = c.held().unwrap();
    assert!(h.hidden && h.html.is_none(), "formatting would show it");
    c.copy(1, NOON + 1, id(2), text("hunter2"));
    assert!(c.held().unwrap().hidden, "copied again as a text");
    assert!(c.was_hidden("hunter2") && !c.was_hidden("hunter3"));
    c.take(2, Some(NOON), Came { hidden: true, ..came(3, NOON + 5, "theirs") });
    assert!(c.was_hidden("theirs"));
    // It remembers the last ones.
    for n in 0..HIDDEN_KNOWN {
        assert!(c.was_hidden("theirs"), "{n}");
        c.copy(3, NOON + 10, id(4), hidden(&format!("{n}")));
    }
    assert!(!c.was_hidden("theirs"));
    assert!(!format!("{:?}", c.held()).contains("Zeroizing"), "no log shows a text");
}

/// A hidden text that this device does not take is known of until it is over.
#[test]
fn a_hidden_text_can_be_only_known() {
    let mut c = clip();
    c.take(0, Some(NOON), Came { hidden: true, text: None, ..came(1, NOON, "") });
    let end = Times::default().hidden;
    assert_eq!((shown(&c), c.is_only_known(end - 1), c.is_only_known(end)), (None, true, false));
}

#[test]
fn a_copy_nobody_took_is_unsent() {
    let mut c = clip();
    c.copy(0, NOON, id(1), text("a"));
    assert!(!c.unsent(), "it is on its way");
    assert!(!c.shared(id(9)) && !c.lost(id(9)), "another one went");
    assert_eq!((c.shared(id(1)), c.shared(id(1))), (true, false), "the first device counts");
    // The last of the others did not take it.
    assert!(!c.lost(id(1)) && !c.unsent());

    c.copy(0, NOON, id(2), text("b"));
    assert_eq!((c.lost(id(2)), c.lost(id(2)), c.unsent()), (true, false, true));
    // What stays here on purpose is not unsent.
    c.stays();
    assert!(c.held().unwrap().stays() && !c.unsent());
    let media = Some(Arc::new(Manifest { size: 1, parts: Vec::from([Part { path: "a".into(), ..Part::default() }]) }));
    c.copy(0, NOON, id(3), Content { media, ..text("") });
    assert!(c.held().unwrap().stays() && !c.lost(id(3)));
    c.take(0, Some(NOON), came(4, NOON + 9, "d"));
    assert!(!c.lost(id(4)), "it came from another device");
}

#[test]
fn a_start_keeps_older_copies_away_and_not_the_copy() {
    let mut c = clip();
    c.take(0, Some(NOON), came(5, NOON + 7, "a"));
    let kept = c.kept(&GroupTime::default());
    let mut again = clip();
    again.restore(&kept).unwrap();
    assert_eq!(again.held(), None);
    assert!(again.knows(Stamp { time: NOON + 7, id: id(5) }) && !again.knows(Stamp { time: NOON + 7, id: id(6) }));
    assert_eq!(again.kept(&GroupTime::default()), kept);

    let with = |key: u16, v| {
        let Value::Map(mut m) = cbor::decode(&kept).unwrap() else { panic!("a map") };
        m.retain(|(k, _)| *k != key);
        m.push((key, v));
        m.sort_by_key(|(k, _)| *k);
        clip().restore(&Value::Map(m).encode()).map(drop)
    };
    assert_eq!(with(0, Value::Uint(1)), Err(Error::Older));
    assert_eq!(with(0, Value::Uint(3)), Err(Error::Broken("copies/version")));
    assert_eq!(with(1, Value::Text("x")), Err(Error::Broken("copies/last")));
    assert_eq!(with(2, Value::Bytes(&[1; 15])), Err(Error::Broken("copies/last")));
    assert!(with(3, Value::Uint(1)).is_err());
    assert_eq!(clip().restore(b"\xff").map(drop), Err(Error::Broken("copies/cbor")));
}

#[test]
fn the_text_matters_more_than_how_it_looks() {
    assert_eq!(goes(100, 10, None), Goes::Whole);
    assert_eq!(goes(100, 10, Some(100)), Goes::Whole);
    assert_eq!(goes(100, 10, Some(99)), Goes::Plain);
    assert_eq!(goes(100, 10, Some(9)), Goes::Nothing);
}
