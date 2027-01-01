// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Which needs wake a closed phone, and how often (docs/bus-exchange.md, "Waking a
//! device"), on the real bus and a server in memory.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::sync::{Arc, Mutex};

use cbb_core::bus::command::{Order, Outcome, Paste, Set, Switch, What};
use cbb_core::bus::limits::{ANSWER_MS, LOUD_MS, WAKE_MS};
use cbb_core::bus::member::{Event, Waiting};
use cbb_core::bus::message::Text;
use cbb_core::bus::waking::{Push, Reached};
use cbb_core::mailbox::tiers::Tier;
use cbb_core::media::{Manifest, Part};
use group::{Group, HOST, ONE, TWO};
use zeroize::Zeroizing;

const SECOND: u64 = 1_000;
const MINUTE: u64 = 60 * SECOND;
/// Less than a session of this group lives.
const LONG: u64 = 50 * MINUTE;

/// The group with its mailboxes; its host and TWO are phones that can be woken.
fn group() -> Group<'static> {
    let mut g = Group::new();
    g.recoverable();
    // A server of their own, which takes files.
    g.office.takes(Tier::OWN);
    [HOST, ONE, TWO].into_iter().for_each(|d| g.start(d).unwrap());
    g.settle();
    for d in [HOST, ONE, TWO] {
        let now = g.now;
        g.member(d).takes_files(now, true);
        g.internet(d);
    }
    g.pass(5 * SECOND);
    for d in [HOST, TWO] {
        let push = Reached { address: Zeroizing::new(address(d)), made_ms: 1, of: [0; 32] };
        let now = g.now;
        g.member(d).set_push(now, Some(push)).unwrap();
    }
    // The others write down where they are.
    g.pass(MINUTE);
    wakes(&mut g, ONE);
    g
}

fn address(device: usize) -> Vec<u8> {
    vec![device as u8 + 1; 40]
}

/// The person closes the app of a phone.
fn closes(g: &mut Group<'_>, device: usize) {
    g.connected(device, false);
    g.stop(device);
}

/// The app is there again: a new session.
fn opens(g: &mut Group<'_>, device: usize) {
    g.start(device).unwrap();
    g.path(device, true);
    g.opens(device);
    let now = g.now;
    g.member(device).takes_files(now, true);
}

/// Whom `device` has woken since the last look.
fn wakes(g: &mut Group<'_>, device: usize) -> Vec<(usize, Push)> {
    let ids = g.ids;
    let events = std::mem::take(&mut g.events[device]);
    let wake = |e| if let Event::Wake { device, push } = e { Some((device, push)) } else { None };
    let all: Vec<_> = events.into_iter().filter_map(wake).collect();
    all.into_iter().map(|(d, p)| (ids.iter().position(|i| *i == d).unwrap(), p)).collect()
}

/// Lets time pass and says what was woken, with the second after the start.
fn woken(g: &mut Group<'_>, device: usize, ms: u64) -> Vec<(u64, usize, Push)> {
    let from = g.now;
    let mut all = Vec::new();
    while g.now < from + ms {
        g.pass(SECOND / 2);
        let at = (g.now - from) / SECOND;
        all.extend(wakes(g, device).into_iter().map(|(d, p)| (at, d, p)));
    }
    all
}

type Ended = Arc<Mutex<Option<Outcome>>>;

fn tells(g: &mut Group<'_>, order: Order) -> Ended {
    let ended = Ended::default();
    let (now, to, end) = (g.now, g.ids[TWO], ended.clone());
    let end = Box::new(move |o| assert!(end.lock().unwrap().replace(o).is_none(), "it ends once"));
    g.member(ONE).command(now, to, order, end).unwrap();
    ended
}

fn mute() -> Order {
    Order::Set(Set { switch: Switch::Mute, on: true, for_ms: 0 })
}

fn sends_files(g: &mut Group<'_>) -> Ended {
    let ended = Ended::default();
    let (now, to, end) = (g.now, g.ids[TWO], ended.clone());
    let part = Part { path: "a.txt".into(), size: 3, sha256: Some(vec![7; 32]), ..Part::default() };
    let media = Manifest { size: 3, parts: vec![part] };
    let end = Box::new(move |o| assert!(end.lock().unwrap().replace(o).is_none(), "it ends once"));
    g.member(ONE).send_files(now, to, &media, end).unwrap();
    ended
}

fn outcome(e: &Ended) -> Option<Outcome> {
    e.lock().unwrap().clone()
}

const FIRST: u64 = ANSWER_MS / SECOND;
const LOUD: u64 = (ANSWER_MS + LOUD_MS) / SECOND;

/// A switch for a phone whose app is closed: one loud push, and the phone does it once,
/// when its person opened the app.
#[test]
fn a_switch_waits_for_a_phone_that_is_woken() {
    let mut g = group();
    closes(&mut g, TWO);
    g.pass(MINUTE);
    let kept = g.office.put().1;
    let e = tells(&mut g, mute());
    assert_eq!(woken(&mut g, ONE, 3 * MINUTE), [(FIRST, TWO, Push::Loud)]);
    assert_eq!((outcome(&e), g.office.put().1), (None, kept), "it waits here and not in the mailbox");
    let to = g.ids[TWO];
    assert_eq!(g.member(ONE).push_address(to), Some(address(TWO).as_slice()));
    opens(&mut g, TWO);
    g.pass(5 * SECOND);
    assert_eq!(outcome(&e), Some(Outcome::Done), "{}", g.log(ONE));
    assert!(g.member(TWO).muted().is_some());
    let now = g.now;
    g.member(TWO).mute(now, None).unwrap();
    assert_eq!(woken(&mut g, ONE, LONG), []);
    assert!(g.member(TWO).muted().is_none(), "it came twice");
}

/// Files for a phone: its app was closed, or its system held it. It opens at home, or in
/// another network, where only its server leads to it.
#[test]
fn files_wait_for_a_phone_that_is_woken_and_come_once() {
    for (closed, far) in [(true, false), (true, true), (false, true)] {
        let mut g = group();
        if closed {
            closes(&mut g, TWO);
        } else {
            g.away(TWO, false);
        }
        g.pass(MINUTE);
        let e = sends_files(&mut g);
        assert_eq!(woken(&mut g, ONE, 4 * MINUTE), [(FIRST, TWO, Push::Loud)]);
        assert_eq!(outcome(&e), None);
        if closed {
            opens(&mut g, TWO);
            g.path(TWO, !far);
        } else {
            g.connected(TWO, true);
        }
        assert_eq!(woken(&mut g, ONE, 30 * SECOND), []);
        let offers = g.events[TWO].iter().filter(|e| matches!(e, Event::Offer { .. })).count();
        assert_eq!(offers, 1, "closed: {closed}, far: {far}, {}", g.log(ONE));
        assert_eq!(outcome(&e), None, "the phone asks for them now");
        // It does not, and that is the end.
        g.pass(LONG);
        assert_eq!(outcome(&e), Some(Outcome::Unknown));
    }
}

/// Nobody opens the app: the person hears it after five minutes, and the phone rang once.
#[test]
fn a_phone_that_does_not_come_rings_once() {
    let mut g = group();
    closes(&mut g, TWO);
    g.pass(MINUTE);
    let (from, e) = (g.now, tells(&mut g, mute()));
    assert_eq!(woken(&mut g, ONE, WAKE_MS - SECOND), [(FIRST, TWO, Push::Loud)]);
    assert_eq!((outcome(&e), g.now), (None, from + WAKE_MS - SECOND));
    assert_eq!(woken(&mut g, ONE, 10 * MINUTE), []);
    assert_eq!(outcome(&e), Some(Outcome::Away));
    opens(&mut g, TWO);
    g.pass(MINUTE);
    assert!(g.member(TWO).muted().is_none(), "what was given up does not go any more");
}

/// What is for everybody, and what a person does at a computer, wakes nobody.
#[test]
fn a_copy_and_a_paste_wake_nobody() {
    let mut g = group();
    closes(&mut g, TWO);
    g.pass(MINUTE);
    g.copy(ONE, "for everybody");
    let what = What::Text(Text::Here(Zeroizing::new("ls".into())));
    let paste = tells(&mut g, Order::Paste(Paste { what, hidden: false, typed: false, enter: false }));
    let action = tells(&mut g, Order::Action("lights".into()));
    assert_eq!(woken(&mut g, ONE, 10 * MINUTE), []);
    assert!(outcome(&paste).is_some() && outcome(&action).is_some());
}

/// A phone in another network whose app is open gets it over the server, without a push.
#[test]
fn a_phone_that_is_connected_gets_no_push() {
    let mut g = group();
    g.away(TWO, true);
    g.pass(5 * SECOND);
    let e = tells(&mut g, mute());
    assert_eq!(woken(&mut g, ONE, MINUTE), []);
    assert_eq!(outcome(&e), Some(Outcome::Done));
    // At home nothing asks the server either.
    g.path(TWO, true);
    g.pass(5 * SECOND);
    let (put, _) = g.office.put();
    let e = tells(&mut g, mute());
    g.pass(SECOND);
    assert_eq!((outcome(&e), g.office.put().0), (Some(Outcome::Done), put));
}

/// Without an address nothing waits: the person hears at once that the phone is not there.
#[test]
fn a_phone_without_an_address_is_away_at_once() {
    let mut g = group();
    let now = g.now;
    g.member(TWO).set_push(now, None).unwrap();
    g.pass(5 * SECOND);
    closes(&mut g, TWO);
    g.pass(MINUTE);
    let e = sends_files(&mut g);
    g.pass(SECOND);
    assert_eq!(outcome(&e), Some(Outcome::Away));
    assert_eq!(wakes(&mut g, ONE), []);
}

/// A computer begins while the phone that is the host is closed: one silent push. It rings
/// only when a person is at the computer, and once.
#[test]
fn a_host_rings_only_for_a_person_who_waits() {
    for (person, comes) in [(false, LONG), (true, 0), (true, 20 * MINUTE)] {
        let mut g = group();
        closes(&mut g, HOST);
        closes(&mut g, ONE);
        g.pass(MINUTE);
        opens(&mut g, ONE);
        let silent = (FIRST, HOST, Push::Silent);
        if comes > 0 {
            assert_eq!(woken(&mut g, ONE, comes), [silent]);
        }
        assert_eq!(g.member(ONE).waiting(), Some(Waiting::Host));
        if !person {
            continue;
        }
        let now = g.now;
        g.member(ONE).person_did(now).unwrap();
        let loud = [silent, (LOUD, HOST, Push::Loud)];
        let goes = woken(&mut g, ONE, LONG);
        assert_eq!(goes, if comes > 0 { vec![(0, HOST, Push::Loud)] } else { loud.to_vec() });
        // The host comes, and the next need is a new one.
        opens(&mut g, HOST);
        g.pass(MINUTE);
        assert_eq!(g.member(ONE).waiting(), None);
        closes(&mut g, HOST);
        assert_eq!(woken(&mut g, ONE, 5 * MINUTE), [], "nobody needs it");
    }
}

/// The silent push brought the host: it does not ring.
#[test]
fn a_host_that_came_by_itself_does_not_ring() {
    let mut g = group();
    closes(&mut g, HOST);
    closes(&mut g, ONE);
    g.pass(MINUTE);
    opens(&mut g, ONE);
    let now = g.now;
    g.member(ONE).on_screen(now, true).unwrap();
    assert_eq!(woken(&mut g, ONE, 10 * SECOND), [(FIRST, HOST, Push::Silent)]);
    opens(&mut g, HOST);
    assert_eq!(woken(&mut g, ONE, LONG), []);
    assert_eq!(g.member(ONE).waiting(), None);
}

/// The person gives the code of a new device while the host sleeps: it rings at once, for
/// the code alone, and not once more for what this device needs by itself.
#[test]
fn a_code_that_waits_for_the_host_rings_at_once() {
    for anew in [false, true] {
        let mut g = group();
        closes(&mut g, HOST);
        if anew {
            closes(&mut g, ONE);
        }
        g.pass(MINUTE);
        if anew {
            opens(&mut g, ONE);
            assert_eq!(woken(&mut g, ONE, 10 * SECOND), [(FIRST, HOST, Push::Silent)]);
        }
        let now = g.now;
        g.member(ONE).on_screen(now, true).unwrap();
        g.member(ONE).gives_code(now, "12345678").unwrap();
        assert_eq!(woken(&mut g, ONE, LONG), [(FIRST, HOST, Push::Loud)], "anew: {anew} {}", g.log(ONE));
    }
}

/// A computer that started after the phone was closed wakes it as well.
#[test]
fn a_phone_that_was_not_met_since_the_start_is_woken() {
    let mut g = group();
    closes(&mut g, TWO);
    closes(&mut g, ONE);
    opens(&mut g, ONE);
    g.pass(5 * SECOND);
    let (files, switch) = (sends_files(&mut g), tells(&mut g, mute()));
    assert_eq!(woken(&mut g, ONE, MINUTE), [(FIRST, TWO, Push::Loud), (FIRST, TWO, Push::Loud)]);
    assert_eq!((outcome(&files), outcome(&switch)), (None, None));
    opens(&mut g, TWO);
    g.pass(10 * SECOND);
    assert_eq!(outcome(&switch), Some(Outcome::Done));
}

/// The phone leaves the group while something waits for it: that ends at once.
#[test]
fn nothing_waits_for_a_phone_that_was_removed() {
    let mut g = group();
    closes(&mut g, TWO);
    g.pass(MINUTE);
    let (from, e) = (g.now, tells(&mut g, mute()));
    g.pass(10 * SECOND);
    g.remove(TWO).unwrap();
    g.pass(10 * SECOND);
    assert!(outcome(&e).is_some_and(|o| o != Outcome::Done), "{}", g.log(ONE));
    assert_eq!(wakes(&mut g, ONE), [(TWO, Push::Loud)]);
    assert!(g.now < from + MINUTE);
}

/// The others keep the address over a start, and forget it when the phone says that it
/// has none.
#[test]
fn an_address_is_kept_and_taken_back() {
    let mut g = group();
    let (two, host) = (g.ids[TWO], g.ids[HOST]);
    closes(&mut g, TWO);
    closes(&mut g, ONE);
    opens(&mut g, ONE);
    g.pass(5 * SECOND);
    assert_eq!(g.member(ONE).push_address(two), Some(address(TWO).as_slice()));
    assert_eq!(g.member(ONE).push_address(host), Some(address(HOST).as_slice()));
    opens(&mut g, TWO);
    assert_eq!(g.member(TWO).away().push().map(|p| p.address.to_vec()), Some(address(TWO)));
    let of = g.member(TWO).push_for(b"token");
    assert_ne!(of, g.member(TWO).push_for(b"another"));
    g.pass(5 * SECOND);
    assert_eq!(of, g.member(TWO).push_for(b"token"), "it met the others, and the group is the same");
    g.remove(ONE).unwrap();
    g.pass(5 * SECOND);
    assert_ne!(of, g.member(TWO).push_for(b"token"), "the device that left has the address");
    let now = g.now;
    g.member(TWO).internet(now, false).unwrap();
    g.pass(5 * SECOND);
    assert_eq!(g.member(HOST).push_address(two), None);
}
