// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way over a server, on the real bus and a server in memory: devices that
//! sleep or are in other networks (docs/bus-exchange.md, "Over a server").

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::sync::{Arc, Mutex};

use cbb_core::bus::card::Card;
use cbb_core::bus::clip::Content;
use cbb_core::bus::command::{Order, Outcome, Paste, What};
use cbb_core::bus::error::Error;
use cbb_core::bus::mail::Mail;
use cbb_core::bus::member::{Event, Waiting};
use cbb_core::bus::message::Text;
use cbb_core::bus::node::{RequestHandle, Role};
use cbb_core::bus::unit::wrap;

use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::tiers::Tier;
use cbb_core::mailbox::unit::UNIT;
use cpb::device::names::StopReason;
use group::lost::Kept;
use group::{Group, HOST, ONE, OWN_SERVER, TWO, plain};
use zeroize::Zeroizing;

const THREE: [usize; 3] = [HOST, ONE, TWO];
const SECOND: u64 = 1_000;
const MINUTE: u64 = 60 * SECOND;

/// The group with three devices that met at home and have their mailboxes.
fn group() -> Group<'static> {
    let mut g = Group::with(&THREE);
    THREE.into_iter().for_each(|d| g.internet(d));
    g.pass(5 * SECOND);
    g
}

type Ended = Arc<Mutex<Option<Outcome>>>;

/// ONE tells TWO to paste `text`.
fn paste(g: &mut Group<'_>, text: &str) -> Ended {
    let ended = Ended::default();
    let (now, to, end) = (g.now, g.ids[TWO], ended.clone());
    let what = What::Text(Text::Here(Zeroizing::new(text.into())));
    let order = Order::Paste(Paste { what, hidden: false, typed: false, enter: false });
    let end = Box::new(move |o| assert!(end.lock().unwrap().replace(o).is_none(), "it ends once"));
    g.member(ONE).command(now, to, order, end).unwrap();
    ended
}

fn outcome(e: &Ended) -> Option<Outcome> {
    e.lock().unwrap().clone()
}

/// The commands that came to TWO since the last look.
fn asked(g: &mut Group<'_>) -> Vec<RequestHandle> {
    let events = std::mem::take(&mut g.events[TWO]);
    events.into_iter().filter_map(|e| if let Event::Order { request, .. } = e { Some(request) } else { None }).collect()
}

/// Whether `from` sees `to`, and whether over a server.
fn sees(g: &mut Group<'_>, from: usize, to: usize) -> (bool, bool) {
    let id = g.ids[to];
    let met = g.member(from).devices().into_iter().find(|d| d.peer.id == id).expect("it is in the group");
    (met.near, met.relay)
}

/// Everybody has a mailbox, and nothing goes there while they are at home.
#[test]
fn at_home_nothing_goes_over_a_server() {
    let mut g = group();
    let (before, _) = g.office.put();
    for (n, d) in THREE.into_iter().enumerate() {
        g.copy(d, &format!("text {n}"));
        g.pass(3 * SECOND);
        assert!(THREE.iter().all(|o| g.shown(*o) == Some(format!("text {n}"))));
    }
    assert_eq!(g.office.put(), (before, 0));
}

/// A phone sleeps while two texts are copied: they lie in its mailbox, and when
/// it wakes up it has the later one. A third one that was hidden and lived a
/// minute is gone.
#[test]
fn a_device_that_sleeps_finds_the_copy_in_its_mailbox() {
    let mut g = group();
    g.away(TWO, false);
    g.copy(ONE, "the first");
    g.pass(3 * SECOND);
    g.copy(HOST, "the second");
    g.pass(3 * SECOND);
    let name = g.mailbox(TWO);
    assert_eq!((g.office.lie(name), g.shown(TWO)), (2, None));
    g.connected(TWO, true);
    g.settle();
    assert_eq!((g.office.lie(name), g.shown(TWO).as_deref()), (0, Some("the second")));

    g.connected(TWO, false);
    g.hidden_copy(ONE, "for a minute");
    g.pass(10 * SECOND);
    assert_eq!(g.office.lie(name), 1);
    g.pass(MINUTE);
    assert_eq!(g.office.lie(name), 0);
    g.connected(TWO, true);
    g.settle();
    assert_ne!(g.shown(TWO).as_deref(), Some("for a minute"));
}

/// It wakes up at home: what lies in the mailbox comes first, and what is newer
/// after it, whichever way is faster.
#[test]
fn what_lies_in_the_mailbox_comes_before_what_is_new() {
    let mut g = group();
    g.away(TWO, false);
    g.copy(ONE, "older");
    g.pass(3 * SECOND);
    g.events[TWO].clear();
    // The way at home is there a moment before the mailbox.
    g.path(TWO, true);
    g.copy(ONE, "newer");
    g.settle();
    g.now += 300;
    g.connected(TWO, true);
    g.settle();
    g.pass(5 * SECOND);
    assert_eq!(g.shown(TWO).as_deref(), Some("newer"));
    assert!(g.arrived(TWO).len() <= 2, "each comes once");
}

/// A device that started again since cannot read what lies there, and goes on.
#[test]
fn what_lies_in_the_mailbox_of_a_device_that_restarted_is_lost() {
    let mut g = group();
    g.away(TWO, false);
    g.copy(ONE, "lost");
    g.pass(3 * SECOND);
    g.start(TWO).unwrap();
    g.path(TWO, false);
    g.connected(TWO, true);
    g.pass(10 * SECOND);
    assert_eq!((g.shown(TWO), g.office.lie(g.mailbox(TWO))), (None, 0));
    g.pass(3 * MINUTE);
    g.copy(ONE, "the next one");
    g.pass(5 * SECOND);
    assert_eq!(g.shown(TWO).as_deref(), Some("the next one"), "{}", g.log(TWO));
}

/// The connection breaks while a long text comes out of the mailbox: what came
/// of it is not given up, and the rest completes it.
#[test]
fn a_text_that_half_came_from_the_mailbox_comes_whole() {
    let mut g = group();
    g.away(TWO, false);
    let text = "x".repeat(40 << 10);
    g.copy(ONE, &text);
    g.pass(3 * SECOND);
    let name = g.mailbox(TWO);
    let lies = g.office.lie(name);
    assert_eq!(lies, 64, "41 packets, made up to the next power of two");
    g.office.breaks(name, 20);
    g.connected(TWO, true);
    g.settle();
    assert_eq!((g.shown(TWO), g.office.lie(name)), (None, lies - 20));
    // The device is at home again meanwhile, and hears the others.
    g.path(TWO, true);
    g.pass(30 * SECOND);
    g.connected(TWO, true);
    g.settle();
    assert_eq!((g.shown(TWO), g.office.lie(name)), (Some(text), 0), "{}", g.log(TWO));
}

/// The same packets come straight and out of the mailbox, because the answer
/// took too long: the bus takes each once, and the command is done once.
#[test]
fn what_comes_both_ways_happens_once() {
    let mut g = group();
    // The network at home holds everything back for longer than an answer may take.
    g.net.hold();
    let id = g.copy(ONE, "both ways");
    let e = paste(&mut g, "once");
    g.pass(4 * SECOND);
    assert_eq!((g.shown(TWO).as_deref(), g.arrived_now(TWO)), (Some("both ways"), vec![id]));
    let first = asked(&mut g);
    assert_eq!(first.len(), 1);
    g.net.release(false);
    g.pass(2 * SECOND);
    assert_eq!((g.arrived_now(TWO), asked(&mut g)), (vec![], vec![]));
    let now = g.now;
    g.member(TWO).ordered(now, first[0], &Outcome::Done).unwrap();
    g.settle();
    assert_eq!(outcome(&e), Some(Outcome::Done), "{}", g.log(ONE));
}

/// Devices in different networks see each other over their servers, and nothing
/// that goes between them stays there.
#[test]
fn devices_in_other_networks_exchange_over_their_servers() {
    let mut g = group();
    for d in THREE {
        g.away(d, true);
    }
    g.pass(3 * MINUTE);
    for (a, b) in [(HOST, ONE), (ONE, TWO), (TWO, HOST)] {
        assert_eq!((sees(&mut g, a, b), sees(&mut g, b, a)), ((true, true), (true, true)));
    }
    g.copy(ONE, "from afar");
    g.pass(3 * SECOND);
    assert!(THREE.iter().all(|d| g.shown(*d).as_deref() == Some("from afar")));
    let e = paste(&mut g, "there");
    g.settle();
    let [id] = asked(&mut g)[..] else { panic!("one command") };
    let now = g.now;
    g.member(TWO).ordered(now, id, &Outcome::Done).unwrap();
    g.settle();
    assert_eq!(outcome(&e), Some(Outcome::Done));
    assert!(THREE.iter().all(|d| g.office.lie(g.mailbox(*d)) == 0));
    // One of them comes home: it is reached straight again.
    g.path(ONE, true);
    g.path(TWO, true);
    g.pass(MINUTE);
    assert_eq!(sees(&mut g, ONE, TWO), (true, false));
}

/// The straight way between two devices ends while both are connected to the
/// server, and nobody copies anything: they see each other there at once, not
/// when each looks over the mailboxes the next time.
#[test]
fn devices_that_lose_the_straight_way_see_each_other_over_the_server_at_once() {
    let mut g = group();
    g.pass(5 * SECOND);
    for d in [ONE, TWO] {
        assert_eq!(sees(&mut g, d, HOST), (true, false));
        g.path(d, false);
    }
    g.pass(5 * SECOND);
    for (a, b) in [(HOST, ONE), (ONE, TWO), (TWO, HOST)] {
        assert_eq!((sees(&mut g, a, b), sees(&mut g, b, a)), ((true, true), (true, true)), "{}", g.log(a));
    }
}

/// The devices leave home, and two of them start again: only their servers
/// connect them, and each still knows where the mailbox of the other is, as it
/// said at home. The owner signed nothing since that would tell it.
#[test]
fn devices_in_other_networks_find_each_other_after_a_start() {
    let mut g = Group::new();
    g.recoverable();
    THREE.into_iter().for_each(|d| g.start(d).unwrap());
    g.settle();
    THREE.into_iter().for_each(|d| g.internet(d));
    g.pass(MINUTE);
    g.away(HOST, true);
    for d in [ONE, TWO] {
        g.away(d, false);
        g.start(d).unwrap();
        g.away(d, true);
    }
    g.pass(3 * MINUTE);
    assert!(g.member(ONE).settings().cards.is_empty(), "the owner signed them");
    assert_eq!((sees(&mut g, ONE, TWO), sees(&mut g, TWO, ONE)), ((true, true), (true, true)), "{}", g.log(ONE));
    g.copy(ONE, "from far away");
    g.pass(3 * SECOND);
    assert_eq!(g.shown(TWO).as_deref(), Some("from far away"), "{}", g.log(ONE));
}

/// The person turns the internet off at a device.
fn off(g: &mut Group<'_>, device: usize) {
    let now = g.now;
    g.member(device).internet(now, false).unwrap();
}

/// Its last words come over a server, and it is away with them: the owner signed no
/// mailbox of it.
#[test]
fn a_device_that_turns_the_internet_off_is_away() {
    let mut g = group();
    g.away(TWO, true);
    g.pass(3 * MINUTE);
    assert_eq!(sees(&mut g, TWO, ONE), (true, true));
    off(&mut g, ONE);
    g.pass(SECOND);
    assert!(!sees(&mut g, TWO, ONE).0);
}

/// The same where the owner signed its mailbox and the others keep it. Its server counts it
/// as connected for a moment longer, and passes on what the others answer: it stays away.
#[test]
fn a_mailbox_that_is_known_makes_nobody_near_who_turned_the_internet_off() {
    for signed in [false, true] {
        let mut g = Group::new();
        g.recoverable();
        THREE.into_iter().for_each(|d| g.start(d).unwrap());
        g.settle();
        THREE.into_iter().for_each(|d| g.internet(d));
        g.pass(MINUTE);
        if signed {
            g.set_lifetimes(Some(120_000), None).unwrap();
            g.pass(5 * SECOND);
        }
        g.away(TWO, true);
        g.pass(3 * MINUTE);
        assert_eq!(g.member(TWO).settings().cards.is_empty(), !signed);
        assert_eq!((sees(&mut g, TWO, HOST), sees(&mut g, TWO, ONE)), ((true, true), (true, true)));
        off(&mut g, ONE);
        for _ in 0..4 {
            g.pass(SECOND);
            assert!(!sees(&mut g, TWO, ONE).0, "{signed}: {}", g.log(TWO));
        }
        // On again, it says itself where it is.
        g.internet(ONE);
        g.pass(5 * SECOND);
        assert_eq!((sees(&mut g, TWO, ONE), sees(&mut g, ONE, TWO)), ((true, true), (true, true)), "{signed}");
    }
}

/// The internet is off at a device whose mailbox the owner signed, and another one starts
/// again: the first word it hears is that there is no mailbox. That counts more than the
/// settings, so nothing is left where nobody looks for it.
#[test]
fn after_a_start_the_word_of_a_device_without_a_mailbox_counts_more_than_the_settings() {
    let (mut g, _) = recoverable();
    let one = g.ids[ONE];
    off(&mut g, ONE);
    g.pass(5 * SECOND);
    g.connected(ONE, false);
    g.start(TWO).unwrap();
    g.pass(5 * SECOND);
    assert!(g.member(TWO).settings().cards.iter().any(|(d, _)| *d == one), "the owner signed it");
    assert_eq!(sees(&mut g, TWO, ONE), (true, false));
    g.path(ONE, false);
    g.pass(MINUTE);
    let before = g.office.put();
    g.copy(TWO, "for those at home");
    g.pass(3 * MINUTE);
    assert_eq!(g.shown(HOST).as_deref(), Some("for those at home"));
    assert!(!sees(&mut g, TWO, ONE).0);
    assert_eq!(g.office.put(), before, "{}", g.log(TWO));
}

/// The person turns the internet off: from then on nothing of this device goes to a
/// server, whether another one is far away or this one starts again. At home the
/// exchange goes on.
#[test]
fn with_the_internet_off_nothing_goes_to_a_server() {
    let mut g = Group::new();
    g.recoverable();
    THREE.into_iter().for_each(|d| g.start(d).unwrap());
    g.settle();
    THREE.into_iter().for_each(|d| g.internet(d));
    g.pass(MINUTE);
    g.away(TWO, true);
    g.pass(3 * MINUTE);
    assert_eq!(sees(&mut g, TWO, ONE), (true, true));
    off(&mut g, HOST);
    off(&mut g, ONE);
    // At once: its connection is not over yet.
    g.copy(ONE, "at home only");
    g.pass(5 * SECOND);
    assert_eq!((g.shown(HOST).as_deref(), g.shown(TWO)), (Some("at home only"), None));
    assert!(!sees(&mut g, ONE, TWO).0);
    // The next look over the server finds nobody there.
    [HOST, ONE].into_iter().for_each(|d| g.connected(d, false));
    g.pass(3 * MINUTE);
    assert!(!sees(&mut g, TWO, ONE).0);
    g.connected(TWO, false);
    g.stop(TWO);

    let before = g.office.put();
    g.copy(ONE, "to nobody else");
    // Every session is another one after a day.
    g.pass(25 * 60 * MINUTE);
    g.start(ONE).unwrap();
    g.pass(25 * 60 * MINUTE);
    g.copy(HOST, "nor after a start");
    g.pass(MINUTE);
    assert_eq!(g.shown(ONE).as_deref(), Some("nor after a start"));
    assert_eq!((g.office.put(), g.office.lie(g.mailbox(TWO))), (before, 0));

    // On again. A device that starts needs a word of the host for the others.
    [HOST, ONE].into_iter().for_each(|d| g.internet(d));
    g.start(TWO).unwrap();
    g.away(TWO, true);
    g.pass(3 * MINUTE);
    g.copy(ONE, "on again");
    g.pass(5 * SECOND);
    assert_eq!(g.shown(TWO).as_deref(), Some("on again"), "{}", g.log(ONE));
}

/// A device that starts with the internet already off asks no server for anybody, and
/// what it copies for another that fell asleep since is not left there.
#[test]
fn a_start_with_the_internet_off_asks_no_server() {
    let mut g = group();
    off(&mut g, ONE);
    g.pass(5 * SECOND);
    THREE.into_iter().for_each(|d| g.stop(d));
    [HOST, TWO].into_iter().for_each(|d| g.connected(d, false));
    let before = g.office.put();
    g.start(ONE).unwrap();
    g.pass(5 * MINUTE);
    assert_eq!(g.office.put(), before, "{}", g.log(ONE));

    g.start(HOST).unwrap();
    g.pass(MINUTE);
    g.copy(ONE, "at home");
    g.pass(SECOND);
    assert_eq!(g.shown(HOST).as_deref(), Some("at home"));
    g.stop(HOST);
    let before = g.office.put();
    g.copy(ONE, "to nobody");
    g.pass(5 * MINUTE);
    let lie = [HOST, TWO].map(|d| g.office.lie(g.mailbox(d)));
    assert_eq!((g.office.put(), lie), (before, [0, 0]), "{}", g.log(ONE));
}

/// The others hear for two seconds that the internet is off here. What still waits for an
/// answer then, of a device at home or of one far away, does not go to a server.
#[test]
fn after_the_last_words_what_waits_goes_to_no_server() {
    let mut g = group();
    g.away(TWO, true);
    g.pass(3 * MINUTE);
    assert_eq!(sees(&mut g, ONE, TWO), (true, true));
    g.stop(TWO);
    g.connected(HOST, false);
    // The host would find it in its mailbox once it said nothing for two seconds.
    g.net.lose(usize::MAX);
    g.copy(ONE, "on its way");
    g.pass(SECOND);
    let before = g.office.put();
    off(&mut g, ONE);
    g.pass(2 * SECOND);
    assert_eq!(g.office.lie(g.mailbox(HOST)), 0, "{}", g.log(ONE));
    g.stop(HOST);
    let last = g.office.put();
    assert_ne!(last, before, "no last words");
    g.pass(5 * MINUTE);
    assert_eq!(g.office.put(), last, "{}", g.log(ONE));
}

/// A text longer than the free server takes goes to nobody who is only there,
/// and the person hears how long it is and how long one may be. Formatting that
/// makes it longer stays behind.
#[test]
fn a_text_longer_than_the_mailbox_takes_does_not_go() {
    let mut g = group();
    g.away(TWO, false);
    g.away(HOST, false);
    let now = g.now;
    let e = g.member(ONE).copy(now, plain(&"x".repeat(80 << 10))).unwrap_err();
    let Error::OverLimit { length, limit } = &e else { panic!("{e:?}") };
    assert_eq!((*length, e.code().as_str()), (80 << 10, "clip/over_limit"));
    assert!((63 << 10..64 << 10).contains(limit), "{limit}");
    assert_eq!(g.office.lie(g.mailbox(TWO)), 0);
    // It is here all the same.
    assert_eq!(g.shown(ONE).unwrap().len(), 80 << 10);

    g.pass(SECOND);
    let html = Some(Zeroizing::new(format!("<b>{}</b>", "y".repeat(40 << 10))));
    let now = g.now;
    g.member(ONE).copy(now, Content { html, ..plain(&"y".repeat(40 << 10)) }).unwrap();
    g.pass(3 * SECOND);
    g.connected(TWO, true);
    g.settle();
    let held = g.member(TWO).current().unwrap();
    assert_eq!((held.text.as_ref().map(|t| t.len()), held.html.is_none()), (Some(40 << 10), true));
}

/// The number of the server holds, not one of this device: a server that takes
/// more gets more.
#[test]
fn a_server_that_takes_more_gets_more() {
    let mut g = Group::with(&THREE);
    g.office.takes(Tier::OWN);
    THREE.into_iter().for_each(|d| g.internet(d));
    g.pass(5 * SECOND);
    g.away(TWO, false);
    g.copy(ONE, &"x".repeat(80 << 10));
    g.pass(5 * SECOND);
    g.connected(TWO, true);
    g.settle();
    assert_eq!(g.shown(TWO).map(|t| t.len()), Some(80 << 10));
}

/// A command waits for a device that sleeps ten seconds. One that was taken
/// later is not carried out, and the person hears that nobody knows.
#[test]
fn a_command_waits_in_the_mailbox_for_a_moment() {
    for (sleeps, done) in [(5 * SECOND, true), (20 * SECOND, false)] {
        let mut g = group();
        g.away(TWO, false);
        let e = paste(&mut g, "ls");
        g.settle();
        assert_eq!(g.office.lie(g.mailbox(TWO)), 1);
        // The server keeps it longer than it was told to.
        for _ in 0..sleeps / SECOND {
            g.now += SECOND;
            g.settle();
        }
        g.connected(TWO, true);
        g.settle();
        let came = asked(&mut g);
        assert_eq!(came.len(), usize::from(done), "{}", g.log(TWO));
        if let [id] = came[..] {
            let now = g.now;
            g.member(TWO).ordered(now, id, &Outcome::Done).unwrap();
        }
        g.pass(MINUTE);
        let right = match outcome(&e) {
            Some(Outcome::Done) => done,
            Some(Outcome::Unknown | Outcome::Refused { .. }) => !done,
            _ => false,
        };
        assert!(right, "{:?} after {sleeps} ms", outcome(&e));
    }
}

/// The server is down: what is at home goes on, the device that is away hears
/// nothing, and the command for it says that it is not there.
#[test]
fn without_the_server_the_devices_at_home_go_on() {
    let mut g = group();
    g.away(TWO, false);
    g.office.up(false);
    g.copy(ONE, "at home");
    g.pass(3 * SECOND);
    assert_eq!((g.shown(HOST).as_deref(), g.shown(TWO)), (Some("at home"), None));
    let e = paste(&mut g, "x");
    g.pass(MINUTE);
    assert!(matches!(outcome(&e), Some(Outcome::Away | Outcome::Unknown)), "{:?}", outcome(&e));
    g.office.up(true);
    THREE.into_iter().for_each(|d| g.connected(d, true));
    g.pass(3 * MINUTE);
    g.copy(ONE, "back");
    g.pass(3 * SECOND);
    assert_eq!(g.shown(TWO).as_deref(), Some("back"));
}

/// What anybody puts into a mailbox without its key opens nothing, stops
/// nothing and does not stay.
#[test]
fn junk_in_a_mailbox_holds_nothing_up() {
    let mut g = group();
    g.away(TWO, false);
    let card = g.member(TWO).away().card().unwrap().clone();
    let mut other = g.office.desk(cbb_core::mailbox::names::Token::new([9; 32]));
    for n in 1..200u64 {
        other.post(n, &card, 600, vec![n as u8; UNIT * (n as usize % 3 + 1)]);
    }
    g.copy(ONE, "between the junk");
    g.pass(3 * SECOND);
    g.connected(TWO, true);
    g.settle();
    assert_eq!((g.shown(TWO).as_deref(), g.office.lie(g.mailbox(TWO))), (Some("between the junk"), 0));
}

/// The group owner closes the group while a device sleeps elsewhere: the word
/// lies nowhere, and the host gives it when the device is there again.
#[test]
fn a_device_that_slept_through_the_closure_hears_it_over_the_server() {
    let mut g = group();
    g.away(TWO, false);
    let closure = g.closure();
    g.close(&closure).unwrap();
    g.pass(10 * MINUTE);
    assert_eq!(g.member(TWO).waiting(), None);
    g.connected(TWO, true);
    g.pass(10 * MINUTE);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)), "{}", g.log(TWO));
}

/// The group at home with its mailboxes, and what its owner keeps of it.
fn recoverable() -> (Group<'static>, Kept) {
    let mut g = Group::new();
    g.recoverable();
    THREE.into_iter().for_each(|d| g.start(d).unwrap());
    g.settle();
    THREE.into_iter().for_each(|d| g.internet(d));
    g.pass(MINUTE);
    let kept = g.kept();
    (g, kept)
}

/// `devices` are in the group of the host, and a text of each comes to all.
fn together(g: &mut Group<'_>, devices: &[usize]) {
    let of = g.member(HOST).standing();
    assert_eq!(of.role, Role::Host);
    for d in devices {
        let s = g.member(*d).standing();
        assert_eq!((s.group, s.ready), (of.group, true), "{d}: {}", g.log(*d));
    }
    for d in devices {
        let text = format!("from {d} at {}", g.now);
        g.copy(*d, &text);
        g.pass(5 * SECOND);
        for o in devices {
            assert_eq!(g.shown(*o).as_deref(), Some(text.as_str()), "{o} from {d}: {}", g.log(*o));
        }
    }
}

/// The host is lost and a new phone takes the group far from home: it knows the
/// mailboxes of the others from the copy of the group, and they come along over
/// the servers, although none of them knows it.
#[test]
fn a_new_phone_takes_the_group_over_the_servers() {
    let (mut g, kept) = recoverable();
    g.away(ONE, true);
    g.away(TWO, true);
    g.recover(kept);
    g.internet(HOST);
    g.away(HOST, true);
    g.pass(5 * MINUTE);
    together(&mut g, &THREE);
}

/// The host is lost right after a copy that it did not answer, and a new one
/// takes the group: the bus seals nothing for the lost one any more. The device
/// gives that up and rests, and does not try again without end.
#[test]
fn a_copy_for_a_host_that_is_lost_is_given_up() {
    let (mut g, kept) = recoverable();
    g.net.hold();
    g.copy(ONE, "for nobody");
    g.net.release(true);
    g.recover(kept);
    // It fails where a device wants to be looked at without end.
    g.pass(MINUTE);
    together(&mut g, &THREE);
}

/// The same, a device sleeps meanwhile, and the new host starts again before
/// the device is there: nothing that was said before the restart counts.
#[test]
fn a_new_host_that_restarts_brings_along_one_that_slept() {
    let (mut g, kept) = recoverable();
    g.away(ONE, true);
    g.away(TWO, false);
    g.recover(kept);
    g.internet(HOST);
    g.away(HOST, true);
    g.pass(5 * MINUTE);
    together(&mut g, &[HOST, ONE]);
    g.start(HOST).unwrap();
    g.away(HOST, false);
    g.connected(HOST, true);
    g.pass(3 * MINUTE);
    g.connected(TWO, true);
    g.pass(5 * MINUTE);
    together(&mut g, &THREE);
}

/// A device that was removed still knows the mailboxes of the others. What it
/// says there gives it nothing: a device answers with its announcement, which
/// goes to everybody on a local network, once a minute at most and to no more
/// than 8 such ones, and exchanges nothing.
#[test]
fn a_removed_device_gets_only_the_announcement() {
    let (mut g, _) = recoverable();
    let cards: Vec<Card> = [HOST, ONE].map(|d| g.member(d).away().card().unwrap().clone()).into();
    g.away(TWO, false);
    let two = g.ids[TWO];
    g.remove(TWO).unwrap();
    g.pass(MINUTE);
    assert!(!g.listed(TWO));
    let mine = g.member(TWO).away().card().unwrap().clone();
    // It says who it is again and again, in a new unit each time.
    let lies = |g: &Group<'_>| g.office.lie(g.mailbox(TWO));
    let mut desk = g.office.desk(cbb_core::mailbox::names::Token::new([9; 32]));
    let (before, _) = g.office.put();
    let mut said = 0;
    for n in 0..60 {
        for c in &cards {
            let units = wrap(c, two, Some(&mine), &[vec![0; 40]], false).unwrap().unwrap();
            desk.post(n, c, 0, units);
            said += 1;
        }
        g.now += SECOND;
        g.settle();
    }
    let (after, kept) = g.office.put();
    // Each of the two answers at the first word, and may once more within it.
    assert!(after - before - said <= 2 * 2, "{} answers", after - before - said);
    assert_eq!((kept, lies(&g)), (0, 0));
    g.copy(ONE, "not for it");
    g.pass(5 * SECOND);
    g.connected(TWO, true);
    g.pass(MINUTE);
    assert_eq!(g.shown(TWO), None, "{}", g.log(TWO));
    assert_eq!(lies(&g), 0);
}

/// Junk with cards of devices that do not exist: the core holds 8 of them, and
/// answers each once a minute.
#[test]
fn invented_devices_are_answered_seldom() {
    use cbb_core::bus::DeviceId;
    let mut g = group();
    let card = g.member(ONE).away().card().unwrap().clone();
    let mut desk = g.office.desk(cbb_core::mailbox::names::Token::new([9; 32]));
    let invented = g.member(TWO).away().card().unwrap().clone();
    let said = |g: &mut Group<'_>, desk: &mut dyn Mail, devices: u8| {
        let (before, _) = g.office.put();
        for d in 1..=devices {
            let units = wrap(&card, DeviceId([d; 32]), Some(&invented), &[vec![0; 40]], false).unwrap().unwrap();
            desk.post(d.into(), &card, 0, units);
        }
        g.settle();
        g.office.put().0 - before - usize::from(devices)
    };
    assert_eq!(said(&mut g, &mut desk, 8), 8);
    assert_eq!(said(&mut g, &mut desk, 8), 0);
    g.now += MINUTE;
    assert_eq!(said(&mut g, &mut desk, 8), 8);
}

/// The group of the owner, and the person names the server of their own on the
/// host. `sleeps` is a device that hears nothing of it yet.
fn moved_to_own_server(sleeps: Option<usize>) -> Group<'static> {
    let (mut g, _) = recoverable();
    if let Some(d) = sleeps {
        g.away(d, false);
    }
    g.set_server(OWN_SERVER).unwrap();
    g.settle();
    for d in THREE.into_iter().filter(|d| Some(*d) != sleeps) {
        assert_eq!(g.member(d).away().mailbox().unwrap().0.link(), OWN_SERVER);
        assert_eq!(g.member(d).away().card(), None, "its mailbox is not open there yet");
        g.opens(d);
    }
    g.pass(MINUTE);
    g
}

/// Every device of the group opens another mailbox at the server that the person
/// names, and nothing goes over the one before. The same way back, with the
/// devices far from each other and the server before gone from the first moment.
#[test]
fn the_group_goes_to_the_server_that_the_person_names() {
    let mut g = moved_to_own_server(None);
    THREE.into_iter().for_each(|d| g.away(d, true));
    let before = g.office.put();
    g.pass(3 * MINUTE);
    together(&mut g, &THREE);
    assert_eq!(g.office.put(), before, "something went over the server before");
    // The devices keep it over a start.
    g.start(ONE).unwrap();
    assert_eq!(g.member(ONE).away().card().unwrap().address.link(), OWN_SERVER);
    // Only the host may name one.
    let hosts = g.member(HOST).settings().clone();
    assert!(g.member(ONE).settings().same(&hosts));
    let (now, address) = (g.now, Address::project());
    let owner = Box::new(g.hand(false));
    assert!(g.member(ONE).set_server(now, owner, address.clone()).is_err());

    g.opens(ONE);
    g.away(ONE, true);
    g.pass(10 * MINUTE);
    g.set_server(&address.link()).unwrap();
    // The others hear of it at the server before, and ask the host at the new one.
    g.opens(HOST);
    g.pass(5 * SECOND);
    for d in THREE {
        let own = g.member(d).settings().own_server.clone();
        assert_eq!(own, None, "{d}: {}", g.log(d));
    }
    g.own.up(false);
    [ONE, TWO].into_iter().for_each(|d| g.opens(d));
    g.pass(10 * MINUTE);
    let before = g.own.put();
    together(&mut g, &THREE);
    assert_eq!(g.own.put(), before);
}

/// The devices hear of the new server at home, and part before one of them has its mailbox
/// there. None says by that that it uses no server, so they find each other there.
#[test]
fn devices_that_part_while_they_move_to_another_server_keep_each_other() {
    let (mut g, _) = recoverable();
    g.set_server(OWN_SERVER).unwrap();
    g.pass(5 * SECOND);
    for d in THREE {
        assert_eq!(g.member(d).away().mailbox().unwrap().0.link(), OWN_SERVER, "{d}: {}", g.log(d));
        assert_eq!(g.member(d).away().card(), None, "its mailbox is not open there yet");
        g.path(d, false);
    }
    g.pass(MINUTE);
    THREE.into_iter().for_each(|d| g.opens(d));
    g.pass(5 * SECOND);
    together(&mut g, &THREE);
}

/// A device sleeps while the group goes to another server, and the one before
/// still answers: the others go on putting things there, so the device hears
/// of the new one and comes along, far from home all the time.
#[test]
fn a_device_that_slept_through_a_change_of_the_server_comes_along() {
    let mut g = moved_to_own_server(Some(TWO));
    assert_eq!(g.member(TWO).away().mailbox().unwrap().0, &Address::project());
    g.connected(TWO, true);
    g.pass(10 * MINUTE);
    assert_eq!(g.member(TWO).away().mailbox().unwrap().0.link(), OWN_SERVER, "{}", g.log(TWO));
    g.opens(TWO);
    THREE.into_iter().for_each(|d| g.away(d, true));
    g.pass(10 * MINUTE);
    together(&mut g, &THREE);
}

/// The same when the server before is gone: the device is alone until it comes
/// home, and hears of the new one there.
#[test]
fn without_the_server_before_a_device_hears_of_the_new_one_at_home() {
    let mut g = moved_to_own_server(Some(TWO));
    g.office.up(false);
    g.connected(TWO, true);
    g.pass(10 * MINUTE);
    assert_eq!(g.member(TWO).away().mailbox().unwrap().0, &Address::project());
    g.path(TWO, true);
    g.pass(MINUTE);
    assert_eq!(g.member(TWO).away().mailbox().unwrap().0.link(), OWN_SERVER, "{}", g.log(TWO));
    g.opens(TWO);
    THREE.into_iter().for_each(|d| g.away(d, true));
    g.pass(10 * MINUTE);
    together(&mut g, &THREE);
}

/// The host is lost, and the server before is gone. A new phone learns the
/// server of the group from the copy of the group alone, which was made before the
/// others said that they are there, and finds them.
#[test]
fn a_new_phone_finds_the_server_in_the_copy_of_the_group() {
    let mut g = moved_to_own_server(None);
    let kept = g.kept();
    g.office.up(false);
    g.away(ONE, true);
    g.away(TWO, true);
    g.recover(kept);
    assert!(g.member(HOST).away().mailbox().is_none(), "the person did not turn it on yet");
    g.internet(HOST);
    assert_eq!(g.member(HOST).away().mailbox().unwrap().0.link(), OWN_SERVER);
    g.away(HOST, true);
    g.pass(10 * MINUTE);
    together(&mut g, &THREE);
}

/// The person changes the server twice at once, far from home: nobody could
/// know the mailboxes at the second one. The host finds the others at the first
/// server, where they still are, and they find each other with the next settings
/// that the owner signs.
#[test]
fn two_changes_of_the_server_at_once_lose_nobody() {
    let (mut g, _) = recoverable();
    THREE.into_iter().for_each(|d| g.away(d, true));
    g.pass(3 * MINUTE);
    g.set_server(&Address::typed("server.example.net:8765").unwrap().link()).unwrap();
    g.set_server(OWN_SERVER).unwrap();
    g.opens(HOST);
    g.pass(10 * MINUTE);
    for d in [ONE, TWO] {
        assert_eq!(g.member(d).away().mailbox().unwrap().0.link(), OWN_SERVER, "{d}: {}", g.log(d));
        g.opens(d);
    }
    g.office.up(false);
    g.pass(10 * MINUTE);
    assert_eq!((sees(&mut g, HOST, ONE), sees(&mut g, HOST, TWO)), ((true, true), (true, true)));
    g.set_lifetimes(Some(120_000), None).unwrap();
    g.pass(5 * MINUTE);
    together(&mut g, &THREE);
}
