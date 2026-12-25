// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What one device of the group tells another to do, over the real bus: the
//! group of testdata/bus, with a network and a clock of the test.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::sync::{Arc, Mutex};

use cbb_core::bus::command::{End, Order, Outcome, Paste, Set, Switch, What};
use cbb_core::bus::error::Error;
use cbb_core::bus::member::Event;
use cbb_core::bus::message::Text;
use cbb_core::bus::node::RequestHandle;
use cbb_core::bus::records::RecordName;
use cbb_core::bus::switch::Off;
use cbb_core::refusal::{BUSY, LATE, NO_TARGET};
use group::{Group, HOST, ONE, TWO};
use zeroize::Zeroizing;

type Ended = Arc<Mutex<Option<Outcome>>>;

/// The device `from` tells `to` to do `order`; nothing is delivered yet.
fn tell(g: &mut Group, from: usize, to: usize, order: Order) -> Ended {
    let ended = Ended::default();
    let (now, to, end) = (g.now, g.ids[to], ended.clone());
    let end = Box::new(move |o| assert!(end.lock().unwrap().replace(o).is_none(), "it ends once"));
    g.member(from).command(now, to, order, end).unwrap();
    ended
}

fn outcome(e: &Ended) -> Option<Outcome> {
    e.lock().unwrap().clone()
}

fn paste(text: &str) -> Order {
    let what = What::Text(Text::Here(Zeroizing::new(text.into())));
    Order::Paste(Paste { what, hidden: false, typed: false, enter: true })
}

fn turn(switch: Switch, on: bool, for_ms: u64) -> Order {
    Order::Set(Set { switch, on, for_ms })
}

/// What the app of `device` is asked for since the last look.
fn asked(g: &mut Group, device: usize) -> Vec<(RequestHandle, Order)> {
    let from = g.ids;
    let events = std::mem::take(&mut g.events[device]);
    let order = |e| match e {
        Event::Order { from: f, request, order } => {
            assert!(from.contains(&f));
            Some((request, order))
        }
        _ => None,
    };
    events.into_iter().filter_map(order).collect()
}

/// The group with three devices on.
fn group() -> Group<'static> {
    Group::with(&[HOST, ONE, TWO])
}

fn done(g: &mut Group, device: usize, request: RequestHandle, outcome: Outcome) {
    let now = g.now;
    g.member(device).ordered(now, request, &outcome).unwrap();
}

#[test]
fn a_paste_and_an_action_are_carried_out_once_and_their_outcome_comes_back() {
    let mut g = group();
    // The reason stays in the log of the device: the bus passes it in debug mode
    // only.
    let refused = Outcome::Refused { word: NO_TARGET.into(), reason: "nobody is here".into() };
    let comes = Outcome::refused(NO_TARGET);
    for (order, ends, comes) in
        [(paste("ls\n"), Outcome::Done, Outcome::Done), (Order::Action("lock".into()), refused, comes)]
    {
        let e = tell(&mut g, ONE, TWO, order.clone());
        g.settle();
        let got = asked(&mut g, TWO);
        assert_eq!(got.iter().map(|(_, o)| o).collect::<Vec<_>>(), [&order]);
        assert_eq!(outcome(&e), None, "the device is at it");
        done(&mut g, TWO, got[0].0, ends);
        // A second answer of the app goes nowhere.
        done(&mut g, TWO, got[0].0, Outcome::Done);
        g.settle();
        assert_eq!(outcome(&e), Some(comes));
    }
    assert!(!g.log(TWO).contains("ls") && !g.log(ONE).contains("ls\n"));
}

/// A command goes once, and so does its outcome. Whichever of the two is lost
/// where no mailbox is, the person hears after half a minute that nobody knows.
#[test]
fn a_command_whose_messages_get_lost_goes_once() {
    for lost in 0..2 {
        for packets in 1..=2 {
            let mut g = group();
            let lose = |g: &mut Group, message| g.net.lose(if lost == message { packets } else { 0 });
            lose(&mut g, 0);
            let e = tell(&mut g, ONE, TWO, paste("once"));
            let mut times = 0;
            for _ in 0..32 {
                g.settle();
                for (request, _) in asked(&mut g, TWO) {
                    times += 1;
                    lose(&mut g, 1);
                    done(&mut g, TWO, request, Outcome::Done);
                }
                g.pass(1_000);
            }
            assert_eq!((times, outcome(&e)), (lost, Some(Outcome::Unknown)), "{packets} packets of message {lost}");
        }
    }
}

/// The app takes its time, and the outcome comes when it is there.
#[test]
fn a_command_that_takes_long_happens_once() {
    let mut g = group();
    let e = tell(&mut g, ONE, TWO, paste("slow"));
    g.pass(25_000);
    let got = asked(&mut g, TWO);
    assert_eq!((got.len(), outcome(&e)), (1, None));
    done(&mut g, TWO, got[0].0, Outcome::Done);
    g.settle();
    assert_eq!((outcome(&e), asked(&mut g, TWO)), (Some(Outcome::Done), vec![]));
}

/// The device begins again while it is at it: it does not do it anew, and the
/// person hears that nobody knows.
#[test]
fn a_command_is_not_done_again_after_a_start() {
    let mut g = group();
    let e = tell(&mut g, ONE, TWO, paste("once"));
    g.settle();
    assert_eq!(asked(&mut g, TWO).len(), 1);
    g.stop(TWO);
    g.start(TWO).unwrap();
    g.pass(31_000);
    assert_eq!((asked(&mut g, TWO), outcome(&e)), (vec![], Some(Outcome::Unknown)));
}

#[test]
fn a_device_that_is_not_there_is_not_reached() {
    let mut g = group();
    g.stop(TWO);
    g.settle();
    let e = [paste("x"), turn(Switch::Mute, true, 0)].map(|o| tell(&mut g, ONE, TWO, o));
    // Nothing went out, so nobody waits.
    assert_eq!(e.each_ref().map(outcome), [Some(Outcome::Away), Some(Outcome::Away)]);
    // One that goes while it is at it: nobody knows.
    let e = tell(&mut g, ONE, HOST, paste("x"));
    g.settle();
    assert_eq!(asked(&mut g, HOST).len(), 1);
    g.stop(HOST);
    g.pass(29_000);
    assert_eq!(outcome(&e), None);
    g.pass(1_000);
    assert_eq!(outcome(&e), Some(Outcome::Unknown));
}

/// What the network held back for longer than ten seconds is not begun: the
/// person no longer waits for it.
#[test]
fn a_command_that_comes_late_is_refused() {
    for (way, begun) in [(9_000, true), (11_000, false)] {
        let mut g = group();
        g.net.hold();
        let e = tell(&mut g, ONE, TWO, paste("late"));
        // Only the clock of the target goes on: its sender does not give up.
        g.ahead[TWO] = way;
        g.net.release(false);
        g.settle();
        assert_eq!(asked(&mut g, TWO).len(), usize::from(begun), "{way} ms on its way");
        assert_eq!(
            outcome(&e).map(|o| matches!(o, Outcome::Refused { word, .. } if word == LATE)),
            (!begun).then_some(true)
        );
    }
}

/// A muted device takes the copies of the others and gives none of its own;
/// everybody knows it, and it ends by itself, over a start too.
#[test]
fn a_muted_device_gives_no_copies() {
    let mut g = group();
    let (one, host) = (g.ids[ONE], g.ids[HOST]);
    let e = tell(&mut g, HOST, ONE, turn(Switch::Mute, true, 60_000));
    g.settle();
    assert_eq!(outcome(&e), Some(Outcome::Done));
    assert!(g.events[ONE].contains(&Event::Switch));
    let muted = g.member(ONE).muted().unwrap();
    assert_eq!((muted.until, muted.by), (Some(g.now + 60_000), Some(host)));
    let seen = |g: &mut Group| {
        let met = g.member(TWO).devices();
        met.iter().find(|d| d.peer.id == one).and_then(|d| d.muted).and_then(|o| o.until)
    };
    assert_eq!(seen(&mut g), muted.until);
    g.copy(ONE, "stays there");
    g.settle();
    assert_eq!((g.shown(HOST), g.shown(TWO)), (None, None));
    g.now += 1_000;
    g.copy(TWO, "for all");
    g.settle();
    assert_eq!(g.shown(ONE).as_deref(), Some("for all"));
    g.start(ONE).unwrap();
    g.pass(58_000);
    assert_eq!(g.member(ONE).muted().and_then(|m| m.by), Some(host));
    g.pass(2_000);
    assert_eq!((g.member(ONE).muted(), seen(&mut g)), (None, None));
    g.copy(ONE, "goes again");
    g.settle();
    assert_eq!(g.shown(TWO).as_deref(), Some("goes again"));
}

/// Any member ends a mute that has no end of its own, and so does the device
/// itself; the exchange of a device is turned off and on in the same way.
#[test]
fn what_one_device_turns_off_another_turns_on() {
    let mut g = group();
    let tells = |g: &mut Group, from, switch, on| {
        let e = tell(g, from, ONE, turn(switch, on, 0));
        g.settle();
        assert_eq!(outcome(&e), Some(Outcome::Done));
    };
    tells(&mut g, HOST, Switch::Mute, true);
    let muted = |g: &mut Group| g.member(ONE).muted();
    assert_eq!(muted(&mut g), Some(Off { by: Some(g.ids[HOST]), ..Off::default() }));
    tells(&mut g, TWO, Switch::Mute, false);
    assert_eq!(muted(&mut g), None);
    tells(&mut g, TWO, Switch::Mute, true);
    let now = g.now;
    g.member(ONE).mute(now, None).unwrap();
    assert_eq!(muted(&mut g), None);
    tells(&mut g, TWO, Switch::Exchange, false);
    assert_eq!(g.member(ONE).off().and_then(|o| o.by), Some(g.ids[TWO]));
    g.copy(TWO, "not for ONE");
    g.settle();
    assert_eq!((g.shown(ONE), g.shown(HOST).as_deref()), (None, Some("not for ONE")));
    // Within the first seconds of a copy it would still come.
    g.pass(8_000);
    tells(&mut g, HOST, Switch::Exchange, true);
    assert_eq!((g.member(ONE).off(), g.shown(ONE)), (None, None));
}

/// A copy that waits for the group when the device is muted, or its exchange
/// turned off, goes nowhere.
#[test]
fn a_copy_nobody_has_stays_when_the_device_is_muted() {
    for mute in [true, false] {
        let mut g = Group::with(&[HOST, ONE]);
        g.path(ONE, false);
        g.settle();
        g.copy(ONE, "nobody has it");
        let (now, off) = (g.now, Some(Off::default()));
        if mute { g.member(ONE).mute(now, off) } else { g.member(ONE).turn(now, off) }.unwrap();
        g.path(ONE, true);
        g.pass(120_000);
        assert_eq!(g.shown(HOST), None);
    }
}

/// The switches of the computer itself are the app's. The way breaks while the
/// app is at it: the command does not come again, and its outcome does.
#[test]
fn a_switch_of_the_app_is_turned_once() {
    let mut g = group();
    let e = tell(&mut g, ONE, TWO, turn(Switch::Actions, false, 0));
    g.pass(10_000);
    let got = asked(&mut g, TWO);
    assert_eq!(got.len(), 1);
    g.path(TWO, false);
    g.pass(1_000);
    assert_eq!(outcome(&e), None);
    g.path(TWO, true);
    g.pass(1_000);
    done(&mut g, TWO, got[0].0, Outcome::Done);
    g.pass(5_000);
    assert_eq!((outcome(&e), asked(&mut g, TWO)), (Some(Outcome::Done), vec![]));
}

#[test]
fn a_mute_that_cannot_be_written_is_refused_with_the_reason() {
    let mut g = group();
    g.records[ONE].fail(Some(28));
    let e = tell(&mut g, HOST, ONE, turn(Switch::Mute, true, 0));
    g.settle();
    let Some(Outcome::Refused { word, reason }) = outcome(&e) else { panic!("{:?}", outcome(&e)) };
    assert_eq!((word.as_str(), reason.as_str()), ("", "code 0x0007"));
    assert!(g.log(ONE).contains("write, code 28"), "{}", g.log(ONE));
    let told = |e: &Event| matches!(e, Event::Problem(Error::Record { name: RecordName::Switch, .. }));
    assert!(g.events[ONE].iter().any(told));
    assert_eq!(g.member(ONE).muted(), None);
}

/// A device that has too much to do says so.
#[test]
fn a_device_carries_out_only_so_much_at_once() {
    let mut g = group();
    let all: Vec<Ended> = (0..9).map(|_| tell(&mut g, ONE, TWO, turn(Switch::Paste, false, 0))).collect();
    g.settle();
    assert_eq!(asked(&mut g, TWO).len(), 8);
    let busy = all.iter().filter(|e| outcome(e) == Some(Outcome::refused(BUSY))).count();
    assert_eq!(busy, 1);
}

/// The word of a device that leaves goes once: whoever misses it does not know,
/// and the person who leaves hears that.
#[test]
fn a_word_that_a_device_leaves_goes_once() {
    let mut g = group();
    let now = g.now;
    let told = Arc::new(Mutex::new(Vec::new()));
    g.net.lose(1);
    let of = |d| {
        let told = told.clone();
        let end = move |o: Outcome| told.lock().unwrap().push((d, o == Outcome::Done));
        Box::new(end) as End
    };
    g.member(ONE).leave(now, of).unwrap();
    g.settle();
    let count = g.net.sent();
    g.pass(30_000);
    assert_eq!(g.net.sent(), count, "nothing goes again");
    let one = g.ids[ONE];
    for (d, knows) in told.lock().unwrap().clone() {
        let device = g.ids.iter().position(|i| *i == d).unwrap();
        let met = g.member(device).devices().into_iter().find(|d| d.peer.id == one).unwrap();
        assert_eq!(met.left, knows, "{device}");
    }
    let mut knows: Vec<_> = told.lock().unwrap().iter().map(|(_, knows)| *knows).collect();
    knows.sort_unstable();
    assert_eq!(knows, [false, true]);
}

/// A device that leaves says so to those it reaches, and they know it at
/// once; it takes nothing more, and they send it nothing more.
#[test]
fn a_device_that_leaves_says_so() {
    let mut g = group();
    let (now, one) = (g.now, g.ids[ONE]);
    let told = Arc::new(Mutex::new(Vec::new()));
    let hears = told.clone();
    g.member(ONE)
        .leave(now, |d| {
            let hears = hears.clone();
            Box::new(move |o| hears.lock().unwrap().push((d, o)))
        })
        .unwrap();
    g.pass(4_000);
    let mut told = told.lock().unwrap().clone();
    told.sort_by_key(|(d, _)| *d);
    let mut all = vec![(g.ids[HOST], Outcome::Done), (g.ids[TWO], Outcome::Done)];
    all.sort_by_key(|(d, _)| *d);
    assert_eq!(told, all);
    for device in [HOST, TWO] {
        let met = g.member(device).devices().into_iter().find(|d| d.peer.id == one).unwrap();
        assert!(met.left && !met.near, "{met:?}");
    }
    let id = g.copy(TWO, "after");
    g.settle();
    assert_eq!(g.member(HOST).current().map(|h| h.id), Some(id));
    assert_ne!(g.member(ONE).current().map(|h| h.id), Some(id));
    let e = tell(&mut g, TWO, ONE, turn(Switch::Mute, true, 0));
    g.pass(30_000);
    assert_eq!(outcome(&e), Some(Outcome::Away));

    // It could not erase its keys and began again: it is in the group still.
    g.stop(ONE);
    g.start(ONE).unwrap();
    g.settle();
    let met = g.member(HOST).devices().into_iter().find(|d| d.peer.id == one).unwrap();
    assert!(met.near && !met.left, "{met:?}");
}

/// The host closes the group; it does not leave it.
#[test]
fn the_host_does_not_leave() {
    let mut g = group();
    let now = g.now;
    let host = g.ids[HOST];
    g.member(HOST).leave(now, |_| Box::new(|_| {})).unwrap();
    g.settle();
    let met = g.member(ONE).devices().into_iter().find(|d| d.peer.id == host).unwrap();
    assert!(met.near && !met.left, "{met:?}");
}

/// The way over the internet stays as the person left it. Another device
/// turns it off here, but not on.
#[test]
fn the_way_over_the_internet_is_turned_on_here_and_off_from_anywhere() {
    let mut g = group();
    let now = g.now;
    let away = |g: &mut Group| std::mem::take(&mut g.events[ONE]).contains(&Event::Away);
    assert!(!g.member(ONE).away().on() && g.member(ONE).away().secret().is_none());
    g.member(ONE).internet(now, true).unwrap();
    g.settle();
    assert!(away(&mut g));
    let secret = g.member(ONE).away().secret().cloned().unwrap();
    g.stop(ONE);
    g.start(ONE).unwrap();
    g.pass(20_000);
    assert_eq!(g.member(ONE).away().secret(), Some(&secret), "it is the same mailbox");
    let now = g.now;
    g.member(ONE).serve(now, true).unwrap();
    // To turn it on, or to make it a hub, is for the program around the core.
    for (order, ends) in [(turn(Switch::Internet, true, 0), Outcome::Done), (turn(Switch::Hub, true, 0), Outcome::Done)]
    {
        let e = tell(&mut g, HOST, ONE, order.clone());
        g.settle();
        let got = asked(&mut g, ONE);
        assert_eq!(got.iter().map(|(_, o)| o).collect::<Vec<_>>(), [&order]);
        done(&mut g, ONE, got[0].0, ends.clone());
        g.settle();
        assert_eq!(outcome(&e), Some(ends));
    }
    // A record that cannot be written changes nothing, and says why.
    g.records[ONE].fail(Some(28));
    let e = tell(&mut g, TWO, ONE, turn(Switch::Internet, false, 0));
    g.settle();
    let Some(Outcome::Refused { word, reason }) = outcome(&e) else { panic!("{e:?}") };
    assert_eq!((word.as_str(), reason.as_str()), ("", "code 0x0007"));
    assert!(g.log(ONE).contains("write, code 28"), "{}", g.log(ONE));
    assert!(g.member(ONE).away().on() && g.member(ONE).away().entry().is_some());
    g.records[ONE].fail(None);
    let e = tell(&mut g, TWO, ONE, turn(Switch::Internet, false, 0));
    g.settle();
    assert_eq!(outcome(&e), Some(Outcome::Done));
    assert!(away(&mut g));
    let kept = g.member(ONE).away();
    assert!(!kept.on() && kept.secret().is_none() && kept.entry().is_none(), "and it is no hub");
}
