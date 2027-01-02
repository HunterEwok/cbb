// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Devices of a group exchange a text copy over the real bus: the group of
//! testdata/bus, with a network and a clock of the test.

#[allow(dead_code, reason = "the tests of troubles.rs use the rest of it")]
mod group;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::Content;
use cbb_core::bus::content::object;
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::group::{Came, Missing};
use cbb_core::bus::mark::{DeviceKind, KeyPlace, Says};
use cbb_core::bus::member::{About, Event, Member, Met, Waiting};
use cbb_core::bus::memory::{Memory, Plan, Room};
use cbb_core::bus::message::{Carries, Given, MAX_TEXT, PROTOCOLS, Request, State, Takes};
use cbb_core::bus::node::{Happened, Node, Way};
use cbb_core::bus::records::{MemoryRecords, RecordError, RecordName, Records};
use cbb_core::bus::settings::Settings;
use cbb_core::bus::switch::Off;
use cbb_core::bus::transport::{Address as Place, Flying, Path, SendError, To, Transport, announces};
use cpb::device::names::{KeyLocation, Role, StopReason};
use cpb_application_protocols::ErrorCode;
use group::{EPOCH, Group, HOST, ONE, OUTSIDE, TWO, plain};

/// A device whose system has a name or a version no `hello` may hold meets
/// the others all the same: it leaves the two out.
#[test]
fn a_name_too_long_for_the_others_is_left_out() {
    let mut g = Group::new();
    g.about = About { os: "Linux".into(), os_version: "x".repeat(33), mac: None, ..g.about };
    g.start(HOST).unwrap();
    g.start(ONE).unwrap();
    g.settle();
    let left = About { os: String::new(), os_version: String::new(), ..g.about.clone() };
    for d in [HOST, ONE] {
        let met = g.member(d).devices();
        assert!(met.iter().any(|m| m.near && m.about.as_ref() == Some(&left)), "{met:?}");
    }
}

/// The others learn the version of the program from the description the bus
/// keeps of a device: also the new one, after an update.
#[test]
fn an_update_shows_its_version_to_the_others() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let one = g.ids[ONE];
    let shows = |g: &mut Group, d: usize| {
        let of = g.member(d).devices().into_iter().find(|m| m.peer.id == one).unwrap();
        of.about.expect("it said what it is").version
    };
    assert_eq!([HOST, TWO].map(|d| shows(&mut g, d)), ["0.7.0", "0.7.0"]);
    g.about.version = "0.7.1-rc.2".into();
    g.start(ONE).unwrap();
    g.pass(60_000);
    assert_eq!([HOST, TWO].map(|d| shows(&mut g, d)), ["0.7.1-rc.2", "0.7.1-rc.2"], "{}", g.log(HOST));
}

/// The description has what a device is and its system too, in the words of
/// the bus. It is for people: the others give no right for it.
#[test]
fn a_device_describes_itself_in_the_words_of_the_bus() {
    for (form, os, version, told) in [
        ("laptop", "macos", "26.2", "0x0080, its system \"macos\" \"26.2\""),
        ("board", "linux", "Debian 13", "0x0080, its system \"linux\" \"Debian 13\""),
        ("phone", "ios", "26.2", "0x0040, its system \"ios\" \"26.2\""),
        ("watch", "watchos", "26.2", "0x00c0, its system \"watchos\" \"26.2\""),
        ("", "", "", "0x0000, its system \"\" \"\""),
        // The bus takes no other name than one of os-release, and 32 bytes.
        ("desktop", "Open SUSE", &"ä".repeat(20), &format!("0x0080, its system \"opensuse\" {:?}", "ä".repeat(16))),
    ] {
        let mut g = Group::new();
        g.about = About { form: form.into(), os: os.into(), os_version: version.into(), ..g.about };
        g.start(HOST).unwrap();
        g.start(ONE).unwrap();
        g.settle();
        let line = format!("{:?} says that it is {told}", g.ids[ONE]);
        assert!(g.log(HOST).contains(&line), "{line}: {}", g.log(HOST));
    }
}

#[test]
fn two_members_and_the_host_start_and_a_copy_reaches_both_others() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    for d in [HOST, ONE, TWO] {
        let standing = g.member(d).standing();
        assert_eq!(standing.role, if d == HOST { Role::Host } else { Role::Member });
        assert!(standing.ready, "the host's certificate came to device {d}");
        assert_eq!(standing.boots, 1);
        assert_eq!(g.member(d).waiting(), None);
        let mut devices = g.member(d).devices();
        if d == HOST {
            // The host knows of the one that is off as well.
            let off = devices.pop().unwrap();
            assert_eq!((off.peer.id, off.near, off.peer.heard), (g.ids[OUTSIDE], false, None));
        }
        assert_eq!(devices.len(), 2);
        assert!(devices.iter().all(|d| d.near && d.peer.host == (d.peer.id == g.ids[HOST])));
        assert!(devices.iter().all(|d| d.about.as_ref() == Some(&g.about)), "each said what it is");
    }
    for (from, text) in [(ONE, "Grüße, 世界"), (HOST, "from the host"), (TWO, "")] {
        let id = g.copy(from, text);
        assert_eq!(g.shown(from).as_deref(), Some(text), "its own clipboard has it at once");
        g.settle();
        for d in [HOST, ONE, TWO].into_iter().filter(|d| *d != from) {
            assert_eq!(g.shown(d).as_deref(), Some(text));
            assert_eq!(g.arrived(d), [id], "it arrives once");
            let source = g.member(d).current().unwrap().source;
            assert_eq!(source, g.ids[from]);
        }
        assert!(g.arrived(from).is_empty());
        g.now += 1_000;
    }
}

/// A device takes nothing of the others before the host gave it a certificate,
/// so what is for it waits until it says a word.
#[test]
fn a_copy_waits_for_a_device_that_has_no_certificate_yet() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let [host, two] = [HOST, TWO].map(|d| g.ids[d]);
    g.stop(TWO);
    g.net.part(host, two, true);
    g.start(TWO).unwrap();
    g.settle();
    assert!(!g.member(TWO).standing().ready);
    g.copy(ONE, "made a moment too early");
    g.pass(1_000);
    assert_eq!(g.shown(TWO), None);
    g.net.part(host, two, false);
    g.pass(4_000);
    assert_eq!(g.shown(TWO).as_deref(), Some("made a moment too early"), "{}", g.log(TWO));
    let one = g.member(TWO).devices().into_iter().find(|d| d.peer.id != host).unwrap();
    assert_eq!(one.about.unwrap().version, "0.7.0", "it is asked what it is no sooner either");
}

#[test]
fn the_group_owners_names_of_the_devices_come() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let ids = g.ids;
    for d in [HOST, ONE, TWO] {
        for Met { peer, .. } in g.member(d).devices() {
            let line = ids.iter().position(|i| *i == peer.id).unwrap();
            assert_eq!(peer.name, format!("device {line}"));
        }
    }
}

#[test]
fn a_device_whose_key_is_held_outside_takes_part() {
    let mut g = Group::with(&[HOST, ONE, OUTSIDE]);
    g.copy(OUTSIDE, "signed outside");
    g.settle();
    for d in [HOST, ONE] {
        assert_eq!(g.shown(d).as_deref(), Some("signed outside"));
    }
    let secret = g.records[OUTSIDE].secret();
    let kept = [RecordName::Bus { kind: 2, index: 0 }, RecordName::Local, RecordName::Away];
    assert_eq!(secret, kept, "its records hold the random seed, the local secret and no key");
}

#[test]
fn the_longest_text_goes_whole_and_a_longer_one_is_refused() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let long = "é".repeat(MAX_TEXT / 2);
    g.copy(ONE, &long);
    g.settle();
    assert_eq!(g.shown(TWO), Some(long.clone()));
    let now = g.now;
    let e = g.member(ONE).copy(now, plain(&(long + "x"))).unwrap_err();
    assert_eq!((e.code().as_str(), e.kind()), ("clip/too_long", Kind::Refused));
    assert_eq!(e.details(), "1048577 bytes, at most 1048576");
}

#[test]
fn packets_that_come_in_the_opposite_order_or_not_at_all_do_no_harm() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let long = "0123456789abcdef".repeat(2_000);
    g.net.hold();
    let id = g.copy(ONE, &long);
    g.net.release(true);
    g.settle();
    // The bus discards a data packet before its setup packet, and the copy goes
    // once.
    g.pass(6_000);
    assert_eq!((g.shown(TWO), sent(&mut g, ONE)), (None, vec![(id, false)]));

    // To two devices, and with two packets each.
    for lost in 0..=8 {
        let text = format!("without {lost} messages");
        g.net.lose(lost);
        let id = g.copy(ONE, &text);
        g.settle();
        g.pass(3_000);
        let has: Vec<_> = [HOST, TWO].into_iter().filter(|d| g.arrived(*d) == [id]).collect();
        assert!(has.iter().all(|d| g.shown(*d).as_deref() == Some(&text)), "{lost}");
        assert_eq!(has.len(), if lost < 4 { 2 - lost.div_ceil(2) } else { 0 }, "{lost}");
        let (last, reached) = sent(&mut g, ONE).pop().unwrap();
        assert_eq!((last, reached), (id, !has.is_empty()), "{lost}");
        // What was to be lost of this one is lost of nothing else.
        g.net.lose(0);
    }
    let id = g.copy(ONE, "whole");
    g.settle();
    assert_eq!((g.arrived(HOST), g.arrived(TWO)), (vec![id], vec![id]));
}

/// What goes now overtakes the messages `earlier` on the network.
fn overtakes(g: &mut Group, earlier: Vec<Flying>) {
    let now = g.net.take_held();
    now.iter().chain(&earlier).for_each(|m| g.net.deliver(m));
    g.net.release(false);
}

/// Two people copy at once. Whatever comes first, every device ends with the
/// copy that was made last by the time of the group.
#[test]
fn two_copies_at_almost_the_same_moment_end_with_the_last_that_was_made() {
    for backwards in [false, true] {
        let mut g = Group::with(&[HOST, ONE, TWO]);
        g.net.hold();
        let one = g.copy(ONE, "one");
        let earlier = if backwards { g.net.take_held() } else { Vec::new() };
        g.now += 40;
        let two = g.copy(TWO, "two");
        overtakes(&mut g, earlier);
        g.pass(100_000);
        for d in [HOST, ONE, TWO] {
            assert_eq!(g.shown(d).as_deref(), Some("two"), "device {d}, backwards: {backwards}");
        }
        assert!(g.arrived(HOST).ends_with(&[two]));
        assert!(!g.arrived(TWO).contains(&one), "the older one takes no place");
    }
}

/// The devices order the copies by the time of the group: one whose clock runs
/// a year ahead neither keeps its copy the newest nor ends another's before its
/// time.
#[test]
fn a_clock_far_ahead_wins_nothing() {
    let mut g = Group::new();
    g.ahead[ONE] = 365 * 24 * 3600 * 1000;
    for d in [HOST, ONE, TWO] {
        g.start(d).unwrap();
    }
    g.settle();
    g.copy(ONE, "from the clock ahead");
    g.pass(1_000);
    g.copy(TWO, "the last");
    g.pass(1_000);
    // A meeting of the two decides the same.
    g.path(ONE, false);
    g.settle();
    g.path(ONE, true);
    g.pass(60_000);
    for d in [HOST, ONE, TWO] {
        assert_eq!(g.shown(d).as_deref(), Some("the last"), "device {d}");
    }
    g.pass(300_000);
    for d in [HOST, ONE, TWO] {
        assert_eq!(g.shown(d), None, "device {d}: its lifetime is over");
    }
}

#[test]
fn a_copy_that_comes_late_does_not_return_an_old_clipboard() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.net.hold();
    g.copy(ONE, "first");
    let first = g.net.take_held();
    g.now += 10;
    g.copy(ONE, "second");
    overtakes(&mut g, first);
    g.pass(120_000);
    for d in [HOST, TWO] {
        assert_eq!(g.shown(d).as_deref(), Some("second"));
    }
}

/// What became of the copies made on `device`.
fn sent(g: &mut Group, device: usize) -> Vec<(cbb_core::bus::message::Id, bool)> {
    let of = |e: &Event| if let Event::Sent { id, reached } = e { Some((*id, *reached)) } else { None };
    g.events[device].iter().filter_map(of).collect()
}

/// A copy goes once. Where nobody has a mailbox, one whose answer did not come
/// within two seconds is given up, and the device says so, whether the copy
/// arrived or not.
#[test]
fn a_copy_goes_once_whatever_is_lost() {
    for arrives in [true, false] {
        let mut g = Group::with(&[HOST, ONE]);
        // The copy or its answer: a setup and a data packet.
        if !arrives {
            g.net.lose(2);
        }
        let id = g.copy(ONE, "once");
        let now = g.now;
        if arrives {
            g.net.lose(2);
            g.member(HOST).drive(now).unwrap();
        }
        g.settle();
        let has = arrives.then_some("once");
        let count = g.net.sent();
        g.pass(1_900);
        assert_eq!((g.shown(HOST).as_deref(), sent(&mut g, ONE), g.member(ONE).unsent()), (has, vec![], false));
        g.pass(200);
        assert_eq!((sent(&mut g, ONE), g.member(ONE).unsent()), (vec![(id, false)], true));
        g.pass(60_000);
        assert_eq!(g.net.sent(), count, "nothing goes again");
        assert_eq!((g.shown(HOST).as_deref(), g.arrived(HOST).len()), (has, usize::from(arrives)));
    }
}

/// A device that is held up has the copy and answers late. The log of the one that
/// copied says that nobody answered in time, and then that this one did.
#[test]
fn the_log_tells_of_an_answer_that_came_late() {
    let mut g = Group::with(&[HOST, ONE]);
    let lost = {
        g.net.lose(2);
        g.copy(ONE, "lost")
    };
    g.pass(2_100);
    g.net.hold();
    let late = g.copy(ONE, "late");
    g.pass(2_100);
    let silent = |id| format!("did not answer copy {id}");
    let answered = |id| format!("answered copy {id}, later than this device waits");
    for id in [lost, late] {
        assert!(g.log(ONE).contains(&silent(id)) && !g.log(ONE).contains(&answered(id)), "{}", g.log(ONE));
    }
    overtakes(&mut g, Vec::new());
    g.settle();
    let log = g.log(ONE);
    assert!(log.contains(&answered(late)) && !log.contains(&answered(lost)), "{log}");
    assert_eq!(log.matches("later than this device waits").count(), 1, "{log}");
    assert!(!log.contains("no exchange waits"), "{log}");
    assert_eq!(g.arrived(HOST), [late]);
}

/// A device remembers the last 64 copies that it gave up, and no more: it takes an
/// answer to one of them for late, and one to an older copy for an answer to nothing.
#[test]
fn a_device_remembers_only_the_last_copies_that_it_gave_up() {
    for (others, remembered) in [(63, true), (64, false)] {
        let mut g = Group::with(&[HOST, ONE]);
        g.net.hold();
        let first = g.copy(ONE, "first");
        let held = g.net.take_held();
        g.net.release(false);
        g.pass(2_100);
        for n in 0..others {
            g.net.lose(2);
            g.copy(ONE, &format!("lost {n}"));
            g.pass(2_100);
        }
        assert_eq!(g.log(ONE).matches("did not answer copy").count(), others + 1, "{}", g.log(ONE));
        held.iter().for_each(|m| g.net.deliver(m));
        g.settle();
        let log = g.log(ONE);
        let late = log.contains(&format!("answered copy {first}, later than this device waits"));
        assert_eq!((late, log.contains("no exchange waits")), (remembered, !remembered), "{others}: {log}");
    }
}

/// More copies than a device may have on their way: one that a newer one replaces
/// before its turn goes to nobody, and the log says so of each. All the others
/// arrive.
#[test]
fn the_log_tells_of_a_copy_that_a_newer_one_replaced() {
    let mut g = Group::with(&[HOST, ONE]);
    g.net.hold();
    let made: Vec<_> = (0..20).map(|n| g.copy(ONE, &format!("copy {n}"))).collect();
    overtakes(&mut g, Vec::new());
    g.pass(5_000);
    let log = g.log(ONE);
    let replaced = |id| log.contains(&format!("copy {id} does not go to "));
    let (never, went): (Vec<_>, Vec<_>) = made.iter().copied().partition(|id| replaced(*id));
    assert_eq!(g.arrived(HOST), went, "{log}");
    assert!(!never.is_empty() && went.last() == made.last(), "{never:?}: {log}");
}

/// A device starts anew while the host still waits for the rest of what it sent
/// before. The numbers of its transfers begin anew too, so the host gives up those
/// of the session before without shutting out the ones of this session.
#[test]
fn what_was_lost_before_a_new_session_shuts_nothing_out() {
    let mut g = Group::with(&[HOST, ONE]);
    // Of each copy the setup packet comes, and the data packet is lost.
    for _ in 0..Room::group(4).transfers {
        g.net.hold();
        g.copy(ONE, "half of it");
        g.net.deliver(&g.net.take_held()[0]);
        g.net.release(false);
        g.now += 3_000;
        g.settle();
    }
    assert_eq!(g.shown(HOST), None);
    g.now += 120_000;
    g.start(ONE).unwrap();
    g.pass(5_000);
    g.copy(ONE, "all of it");
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("all of it"), "{}", g.log(HOST));
}

/// The device says once that a copy reached somebody, however many devices
/// took it.
#[test]
fn the_first_device_that_takes_a_copy_counts() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.path(TWO, false);
    g.settle();
    let id = g.copy(ONE, "for who is there");
    g.pass(60_000);
    assert_eq!((sent(&mut g, ONE), g.member(ONE).unsent()), (vec![(id, true)], false));
    assert_eq!((g.shown(HOST).as_deref(), g.shown(TWO)), (Some("for who is there"), None));
}

/// The group changes while a copy is on its way: the device that has it already
/// drops what was sealed for the group before. The copy goes in the new group once
/// its sender is there too, and is taken once.
#[test]
fn a_copy_goes_on_in_the_new_group() {
    for text in ["short".to_owned(), "long ".repeat(20_000)] {
        let mut g = Group::managed(&[HOST, ONE, TWO]);
        g.settle();
        // The host is out of reach of one of them while it changes the group.
        let (host, one) = (g.ids[HOST], g.ids[ONE]);
        g.net.part(host, one, true);
        g.set_lifetimes(Some(600_000), None).unwrap();
        g.settle();
        assert_ne!(g.member(ONE).standing().group, g.member(TWO).standing().group);
        g.copy(ONE, &text);
        g.settle();
        assert_eq!(g.shown(TWO), None, "it is of the group before");
        g.net.part(host, one, false);
        g.pass(1_500);
        assert_eq!(g.member(ONE).standing().group, g.member(TWO).standing().group);
        g.pass(1_000);
        assert_eq!(g.shown(TWO), Some(text), "{}", g.log(ONE));
        assert_eq!(g.arrived(TWO).len(), 1);
    }
}

/// A copy goes out once: whoever is not there and has no mailbox does not get
/// it, and hears of the next one.
#[test]
fn a_device_that_was_away_gets_the_next_copy() {
    let mut g = Group::with(&[HOST, ONE]);
    g.copy(ONE, "while two was off");
    g.pass(100_000);
    g.start(TWO).unwrap();
    g.pass(60_000);
    assert_eq!((g.shown(TWO), g.arrived(TWO)), (None, Vec::new()));
    let next = g.copy(ONE, "with everybody there");
    g.settle();
    assert_eq!(g.shown(TWO).as_deref(), Some("with everybody there"));
    assert_eq!(g.arrived(TWO), [next]);
}

/// A copy waits for no path, a hidden one as little: without one and without a
/// mailbox the device says at once that nobody has it, and it goes to nobody
/// later.
#[test]
fn a_copy_made_without_a_path_goes_to_nobody() {
    for hidden in [false, true] {
        let mut g = Group::with(&[HOST, ONE, TWO]);
        g.path(ONE, false);
        g.settle();
        let id = if hidden { g.hidden_copy(ONE, "made alone") } else { g.copy(ONE, "made alone") };
        assert!(g.member(ONE).unsent(), "hidden: {hidden}");
        g.settle();
        assert_eq!(sent(&mut g, ONE), [(id, false)]);
        g.path(ONE, true);
        g.pass(30_000);
        for d in [HOST, TWO] {
            assert_eq!(g.shown(d), None, "device {d}, hidden: {hidden}");
        }
        assert!(g.member(ONE).unsent(), "it goes to nobody later");
    }
}

/// Who begins a session after a copy was made does not get it, however soon.
#[test]
fn a_device_that_begins_a_session_a_moment_later_gets_no_earlier_copy() {
    let mut g = Group::with(&[HOST, ONE]);
    g.copy(ONE, "before it");
    g.start(TWO).unwrap();
    g.pass(10_000);
    assert_eq!((g.shown(HOST).as_deref(), g.shown(TWO)), (Some("before it"), None));
}

/// Nobody sends a copy to a device whose exchange is off, nor the mark of a
/// hidden text, and it does not have to refuse one.
#[test]
fn a_device_whose_exchange_is_off_is_sent_no_copy() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let now = g.now;
    g.member(ONE).turn(now, Some(Off::default())).unwrap();
    g.pass(1_000);
    g.net.hold();
    for hidden in [false, true] {
        g.now += 1_000;
        let _ = if hidden { g.hidden_copy(TWO, "a hidden text") } else { g.copy(TWO, "a text") };
        let now = g.now;
        g.member(TWO).drive(now).unwrap();
        let sent = g.net.take_held();
        assert!(sent.iter().any(|m| m.to == g.ids[HOST]), "hidden: {hidden}");
        assert!(sent.iter().all(|m| m.to != g.ids[ONE]), "hidden: {hidden}");
    }
}

/// Off, a device gives and takes nothing, the others know it, and what was
/// copied there stays there when it is on again.
#[test]
fn a_device_whose_exchange_is_off_keeps_its_clipboard_to_itself() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.copy(HOST, "before");
    g.settle();
    let now = g.now;
    g.member(ONE).turn(now, Some(Off::default())).unwrap();
    assert_eq!(g.member(ONE).off(), Some(Off::default()));
    g.settle();
    let one = g.ids[ONE];
    let off = |g: &mut Group| g.member(TWO).devices().iter().find(|d| d.peer.id == one).map(|d| (d.near, d.off));
    assert_eq!(off(&mut g), Some((true, true)), "it is there, and its exchange is off");

    g.now += 1_000;
    g.copy(TWO, "for the others");
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("for the others"));
    assert_eq!(g.shown(ONE).as_deref(), Some("before"));
    g.now += 1_000;
    g.copy(ONE, "of this device alone");
    g.pass(60_000);
    assert_eq!(g.shown(TWO).as_deref(), Some("for the others"));

    // The start keeps it off.
    g.start(ONE).unwrap();
    g.settle();
    assert_eq!(g.member(ONE).off(), Some(Off::default()));
    assert_eq!(g.shown(ONE), None);
    g.copy(ONE, "of this device alone");
    g.settle();

    let now = g.now;
    g.member(ONE).turn(now, None).unwrap();
    g.settle();
    assert_eq!(off(&mut g), Some((true, false)));
    assert_eq!(g.shown(TWO).as_deref(), Some("for the others"), "what was copied there stays there");
    assert_eq!(g.shown(ONE).as_deref(), Some("of this device alone"), "and nothing older takes its place");
    g.now += 1_000;
    g.copy(TWO, "to everybody");
    g.settle();
    assert_eq!(g.shown(ONE).as_deref(), Some("to everybody"));
    g.now += 1_000;
    g.copy(ONE, "from there again");
    g.settle();
    assert_eq!(g.shown(TWO).as_deref(), Some("from there again"));
}

#[test]
fn an_exchange_that_is_off_for_a_while_turns_on_by_itself() {
    let mut g = Group::with(&[HOST, ONE]);
    g.copy(HOST, "meanwhile");
    let now = g.now;
    let off = Off { until: Some(now + 30_000), wall: 1_800_000_000_000, by: None };
    g.member(ONE).turn(now, Some(off)).unwrap();
    g.settle();
    assert_eq!(g.shown(ONE), None);
    g.pass(29_000);
    assert_eq!(g.member(ONE).off(), Some(off));
    g.pass(2_000);
    g.settle();
    assert_eq!(g.member(ONE).off(), None);
    assert_eq!(g.shown(ONE), None, "what the group copied meanwhile does not come");
    g.copy(HOST, "after it");
    g.settle();
    assert_eq!(g.shown(ONE).as_deref(), Some("after it"));
    g.start(ONE).unwrap();
    assert_eq!(g.member(ONE).off(), None, "it stays on");

    // Over a start the time of day tells how much of the while is left.
    let now = g.now;
    let wall = g.time(ONE).wall.unwrap();
    let ends = |ms| Off { until: Some(now + 30_000), wall: wall.checked_add_signed(ms).unwrap(), by: None };
    g.member(ONE).turn(now, Some(ends(5_000))).unwrap();
    g.start(ONE).unwrap();
    let left = Some(Off { until: Some(now + 5_000), ..ends(5_000) });
    assert_eq!(g.member(ONE).off(), left);
    g.member(ONE).time_of_day(now, wall + 4_000);
    assert_eq!(g.member(ONE).off(), left, "a clock that is set changes nothing after that");
    g.member(ONE).turn(now, Some(ends(-5_000))).unwrap();
    g.start(ONE).unwrap();
    assert_eq!(g.member(ONE).off(), None);

    // A switch that cannot be written stays as it was.
    let now = g.now;
    g.records[ONE].fail(Some(28));
    let e = g.member(ONE).turn(now, Some(off)).unwrap_err();
    assert!(matches!(e, Error::Record { name: RecordName::Switch, .. }), "{e:?}");
    assert_eq!(g.member(ONE).off(), None);
}

#[test]
fn a_device_that_starts_again_exchanges_and_brings_nothing_old_back() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.copy(ONE, "old");
    g.settle();
    g.now += 1_000;
    g.copy(ONE, "current");
    g.settle();
    g.start(TWO).unwrap();
    assert_eq!(g.member(TWO).standing().boots, 2);
    g.pass(60_000);
    assert_eq!(g.shown(TWO), None, "a copy goes once, and no record holds its text");
    // The order of the copies goes on over the start of any device.
    for (starts, from) in [(ONE, ONE), (HOST, TWO), (TWO, HOST)] {
        g.start(starts).unwrap();
        g.pass(1_000);
        let text = format!("after the start of {starts}");
        g.copy(from, &text);
        g.settle();
        for d in [HOST, ONE, TWO] {
            assert_eq!(g.shown(d).as_deref(), Some(text.as_str()), "device {d}");
        }
    }
}

#[test]
fn without_the_host_nothing_goes_and_the_reason_shows() {
    let mut g = Group::with(&[ONE, TWO]);
    g.copy(ONE, "too early");
    g.pass(20_000);
    for d in [ONE, TWO] {
        assert_eq!(g.member(d).waiting(), Some(Waiting::Host));
        assert!(!g.member(d).standing().ready);
    }
    assert_eq!(g.shown(TWO), None);
    g.start(HOST).unwrap();
    g.settle();
    for d in [ONE, TWO] {
        assert_eq!(g.member(d).waiting(), None);
        assert!(g.events[d].contains(&Event::Standing));
    }
    assert_eq!((g.shown(HOST), g.shown(TWO)), (None, None), "nobody waited for it that long");
    g.copy(ONE, "with the host");
    g.settle();
    for d in [HOST, TWO] {
        assert_eq!(g.shown(d).as_deref(), Some("with the host"), "device {d}");
    }
    // Once begun, the exchange goes on without the host.
    g.stop(HOST);
    g.settle();
    g.copy(TWO, "without the host");
    g.settle();
    assert_eq!(g.shown(ONE).as_deref(), Some("without the host"));
}

/// Whose key is copied, as `device` knows it.
fn copied(g: &mut Group, device: usize) -> Vec<DeviceId> {
    g.member(device).devices().into_iter().filter(|d| d.peer.copied).map(|d| d.peer.id).collect()
}

/// A device that starts from older records uses a key as another device would
/// that has a copy of it. The others hear so, also after a restart, exchange
/// nothing with it, and go on among themselves.
#[test]
fn the_others_know_whose_key_is_copied() {
    let mut g = Group::managed(&[HOST, ONE, TWO]);
    // The settings have a mark of it, as of every device that was admitted.
    g.set_admin(ONE, true).unwrap();
    g.settle();
    g.stop(ONE);
    let before = g.records[ONE].load().unwrap();
    g.start(ONE).unwrap();
    g.settle();
    assert!([HOST, ONE, TWO].iter().all(|d| copied(&mut g, *d).is_empty()));
    g.stop(ONE);
    g.records[ONE] = MemoryRecords::default();
    for (name, bytes) in &before {
        g.records[ONE].write(*name, false, bytes).unwrap();
    }
    while g.member(TWO).event().is_some() {}
    g.start(ONE).unwrap();
    g.pass(60_000);

    let one = vec![g.ids[ONE]];
    assert_eq!((copied(&mut g, HOST), copied(&mut g, TWO)), (one.clone(), one.clone()), "{}", g.log(HOST));
    assert!(had(&mut g, TWO, &Event::Devices));
    assert!(g.log(TWO).contains("another device uses the key of"), "{}", g.log(TWO));
    let heard = |g: &mut Group| g.member(TWO).devices().into_iter().find(|d| d.peer.copied).and_then(|d| d.peer.heard);
    assert_eq!(heard(&mut g), None, "nobody says when it was here");
    assert!(g.member(ONE).waiting().is_some(), "it exchanges with nobody");
    for d in [HOST, TWO] {
        g.start(d).unwrap();
    }
    g.pass(60_000);
    assert_eq!((copied(&mut g, HOST), copied(&mut g, TWO)), (one.clone(), one), "after a restart");
    g.copy(HOST, "one");
    g.settle();
    assert_eq!((g.shown(TWO).as_deref(), g.shown(ONE)), (Some("one"), None));

    // Out of the group, the device is nobody's any more.
    g.remove(ONE).unwrap();
    g.pass(60_000);
    assert!([HOST, TWO].iter().all(|d| copied(&mut g, *d).is_empty()));
}

/// The host is put back to a day before, records and all, and changes the group
/// anew: the owner key signs two states with one number. Who has the first one
/// says so, also after a restart, until the group has a new owner key.
#[test]
fn the_others_know_of_two_states_with_one_number() {
    let mut g = Group::managed(&[HOST, ONE, TWO]);
    g.settle();
    g.stop(HOST);
    let before = g.records[HOST].load().unwrap();
    g.start(HOST).unwrap();
    g.set_admin(ONE, true).unwrap();
    g.pass(60_000);
    assert!([ONE, TWO].iter().all(|d| g.member(*d).conflict().is_none()));
    g.stop(HOST);
    g.records[HOST] = MemoryRecords::default();
    for (name, bytes) in &before {
        g.records[HOST].write(*name, false, bytes).unwrap();
    }
    // It runs once while the others are off. Its second session is one more
    // than they know of, so they take it.
    g.stop(ONE);
    g.stop(TWO);
    g.start(HOST).unwrap();
    g.remove(TWO).unwrap();
    for d in [HOST, ONE] {
        g.start(d).unwrap();
    }
    g.pass(60_000);
    let state = Some(g.member(ONE).standing().group.into());
    assert_eq!(g.member(ONE).conflict(), state, "{}", g.log(ONE));
    assert!(had(&mut g, ONE, &Event::Devices));
    assert!(g.log(ONE).contains("the owner key signed two group states"), "{}", g.log(ONE));
    g.stop(HOST);
    g.start(ONE).unwrap();
    assert_eq!(g.member(ONE).conflict(), state, "after a restart");

    g.change_owner_key(2);
    g.start(HOST).unwrap();
    g.pass(60_000);
    assert_eq!(g.member(ONE).conflict(), None, "{}", g.log(ONE));
}

/// The group owner closes the group while a device is off: every device
/// says that it ended, also after a start, and the host still tells the one
/// that comes later.
#[test]
fn a_closed_group_exchanges_nothing_and_everybody_learns_it() {
    let closed = Some(Waiting::Stopped(StopReason::GroupClosed));
    let mut g = Group::with(&[HOST, ONE]);
    g.copy(ONE, "before");
    g.settle();
    let closure = g.closure();
    g.give(HOST, &closure);
    g.settle();
    for d in [HOST, ONE] {
        assert_eq!(g.member(d).waiting(), closed, "device {d}: {}", g.log(d));
        assert!(g.events[d].contains(&Event::Standing));
    }
    g.copy(HOST, "after");
    g.pass(20_000);
    assert_eq!(g.shown(ONE).as_deref(), Some("before"));
    g.start(HOST).unwrap();
    g.start(TWO).unwrap();
    g.pass(20_000);
    for d in [HOST, TWO] {
        assert_eq!(g.member(d).waiting(), closed, "device {d}: {}", g.log(d));
    }
    assert_eq!(g.shown(TWO), None);
}

/// A device in the next epoch alone waits for its host, which gives it the
/// group state of that epoch.
#[test]
fn a_new_epoch_makes_the_device_wait_for_the_host() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.stop(HOST);
    let update = g.next_epoch();
    g.give(ONE, &update);
    g.settle();
    assert_eq!(g.member(ONE).standing().group.0, EPOCH + 1, "{}", g.log(ONE));
    assert_eq!(g.member(ONE).waiting(), Some(Waiting::Host));
    assert!(g.events[ONE].contains(&Event::Standing));
    g.copy(ONE, "in the new epoch");
    g.pass(20_000);
    assert_eq!(g.shown(TWO), None);
    assert_eq!(g.member(TWO).standing().group.0, EPOCH);
}

#[test]
fn the_host_brings_along_a_device_that_slept_through_16_owner_keys() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.stop(ONE);
    g.change_owner_key(16);
    g.start(HOST).unwrap();
    g.start(ONE).unwrap();
    g.settle();
    for d in [ONE, TWO] {
        assert_eq!(g.member(d).standing().group.0, EPOCH + 16, "{}", g.log(d));
        assert_eq!(g.member(d).waiting(), None);
    }
    g.copy(ONE, "awake");
    g.settle();
    assert_eq!(g.shown(TWO).as_deref(), Some("awake"));
}

/// One more, and the host lacks the way: the device waits instead of
/// stopping, says why, and does so again after a start.
#[test]
fn a_device_that_slept_through_17_owner_keys_waits_and_says_why() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.stop(ONE);
    g.stop(TWO);
    g.change_owner_key(17);
    g.start(HOST).unwrap();
    for _ in 0..2 {
        g.events[ONE].clear();
        g.start(ONE).unwrap();
        assert_eq!(g.member(ONE).waiting(), Some(Waiting::Host), "the host tells it anew");
        g.settle();
        let standing = g.member(ONE).standing();
        assert_eq!((standing.role, standing.group.0), (Role::Member, EPOCH), "{}", g.log(ONE));
        assert_eq!(g.member(ONE).waiting(), Some(Waiting::Behind));
        assert!(g.events[ONE].contains(&Event::Standing));
        g.copy(ONE, "nobody gets it");
        g.pass(20_000);
        assert_eq!(g.shown(HOST), None);
    }
    let told = "no longer keeps the changes of the owner key";
    assert_eq!(g.log(ONE).matches(told).count(), 2, "once in each start: {}", g.log(ONE));
}

#[test]
fn a_copy_ends_after_five_minutes_everywhere() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let id = g.copy(ONE, "short");
    g.settle();
    g.pass(299_000);
    assert!([HOST, ONE, TWO].into_iter().all(|d| g.shown(d).is_some()));
    g.pass(1_001);
    for d in [HOST, ONE, TWO] {
        assert_eq!(g.shown(d), None);
        assert!(g.events[d].contains(&Event::Ended(id)));
    }
}

#[test]
fn a_start_whose_record_cannot_be_written_announces_nothing_and_says_why() {
    let mut g = Group::with(&[HOST, TWO]);
    g.records[ONE].fail(Some(28));
    let sent = g.net.sent();
    let e = g.start(ONE).unwrap_err();
    let error = RecordError { code: 28, doing: "write" };
    assert_eq!(e, Error::Record { name: RecordName::Bus { kind: 2, index: 0 }, error });
    assert_eq!((e.code().as_str(), e.kind()), ("records/full", Kind::Failed));
    assert!(e.message().contains("Free up some space"), "{}", e.message());
    assert_eq!(e.details(), "record 2.0 of the bus: write, code 28");
    assert!(g.log(ONE).contains("records/full"), "{}", g.log(ONE));
    assert_eq!(g.net.sent(), sent, "nothing went out");
    g.records[ONE].fail(None);
    g.start(ONE).unwrap();
    g.settle();
    g.copy(ONE, "it works again");
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("it works again"));
}

/// The record of the copies only keeps an old one from coming back after a
/// start. A full disk does not stop the exchange, and the app hears of it.
#[test]
fn copies_go_and_come_without_a_disk() {
    let mut g = Group::with(&[HOST, ONE]);
    g.settle();
    g.events[ONE].clear();
    g.records[ONE].fail(Some(5));
    g.copy(ONE, "goes");
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("goes"));
    let told = |e: &Event| matches!(e, Event::Problem(Error::Record { name: RecordName::Copies, .. }));
    assert_eq!(g.events[ONE].iter().filter(|e| told(e)).count(), 1);
    g.now += 1_000;
    g.copy(HOST, "comes");
    g.settle();
    assert_eq!(g.shown(ONE).as_deref(), Some("comes"));
    assert_eq!(g.events[ONE].iter().filter(|e| told(e)).count(), 2);
}

#[test]
fn a_record_of_the_bus_that_does_not_read_is_named() {
    let mut g = Group::new();
    let name = RecordName::Bus { kind: 3, index: 0 };
    g.records[ONE].clone().write(name, false, b"nonsense").unwrap();
    let e = g.start(ONE).unwrap_err();
    assert_eq!(e.code(), "bus/invalid_record");
    assert_eq!(e.kind(), Kind::Bug);
    assert!(e.details().starts_with("give a record back: CPB_STATUS_INVALID_RECORD (21), check "), "{}", e.details());
    assert!(g.log(ONE).contains("record 3.0 of the bus"), "{}", g.log(ONE));
}

#[test]
fn a_record_of_the_copies_that_does_not_read_is_named() {
    // What breaks, and the map that breaks it.
    let cases: [(&str, &[u8]); 3] =
        [("copies/cbor", b"nonsense"), ("copies/version", &[0xA1, 0, 3]), ("copies/last", &[0xA1, 0, 2])];
    for (rule, bytes) in cases {
        let mut g = Group::new();
        g.records[ONE].clone().write(RecordName::Copies, false, bytes).unwrap();
        let e = g.start(ONE).unwrap_err();
        assert_eq!((e.code().as_str(), e.kind()), ("bus/broken_record", Kind::Bug));
        assert_eq!(e.details(), format!("breaks {rule}"));
    }
}

#[test]
fn the_memory_follows_the_devices_and_the_host_takes_more() {
    let size = |devices, host| {
        let room = Room { host, ..Room::group(devices) };
        Memory::new(Plan::new(room, KeyLocation::InLibrary).unwrap()).unwrap().size()
    };
    assert!(size(4, false) < size(4, true));
    assert!(size(4, true) < size(64, true));
    // The bus writes to all of it at the start, and a router has 128 MiB.
    assert!(size(16, true) < 11 << 19, "{} bytes for a small group", size(16, true));
}

/// What CBB cannot do yet has one honest answer, and leaves the device
/// and its records as they were.
#[test]
fn what_the_bus_cannot_do_yet_says_so_and_changes_nothing() {
    let mut g = Group::with(&[HOST, ONE]);
    let one = g.ids[ONE];
    let mut owner = g.element();
    let kept = g.records[ONE].load().unwrap();
    let e = g.member(HOST).rename(&mut owner, one, "laptop").err();
    assert_eq!(e, Some(Missing::Rename.error()));
    let e = Missing::Rename.error();
    assert_eq!((e.code().as_str(), e.kind()), ("bus/not_built", Kind::Refused));
    assert_eq!(e.message(), "CBB cannot do this yet.");
    assert!(e.details().contains("CPB_STATUS_NOT_BUILT (23), the bus has no function"), "{}", e.details());
    assert_eq!(g.records[ONE].load().unwrap(), kept);
    g.copy(ONE, "still in the group");
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("still in the group"));
}

/// Any other device than the host lets nobody in, and says so.
#[test]
fn only_the_host_lets_a_device_in() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let (now, two, owner) = (g.now, g.ids[TWO], Box::new(g.element()));
    let one = g.member(ONE);
    let errors = [
        one.make_code(now, 300, Vec::new()).err(),
        one.take_code(now, 300, Came::Digits("12345678")).err(),
        one.admit(now, owner, two, "phone").err(),
    ];
    for e in errors {
        assert_eq!(e.expect("it is not the host").code(), "rights/not_root");
    }
}

#[test]
fn the_records_with_keys_and_seeds_are_kept_apart() {
    let mut g = Group::managed(&[HOST, ONE]);
    // The first settings that the group owner signed.
    g.set_lifetimes(Some(60_000), None).unwrap();
    g.settle();
    let bus = |kind| RecordName::Bus { kind, index: 0 };
    let secret = [bus(1), bus(2), RecordName::Settings, RecordName::Local, RecordName::Away, RecordName::KeptCopy];
    assert_eq!(g.records[ONE].secret(), secret);
}

#[test]
fn nothing_of_a_copy_is_in_the_log() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.net.lose(3);
    g.copy(ONE, "never-in-a-log");
    g.pass(120_000);
    for d in [HOST, ONE, TWO] {
        assert!(!g.log(d).contains("never-in-a-log"));
        // The devices are named "device 0" to "device 3".
        let named = g.log(d).split([',', '\n']).any(|part| part.trim().len() == 8 && part.contains("device "));
        assert!(!named, "no name of a device: {}", g.log(d));
    }
}

/// Whether the device knows that the current copy is a hidden text it does not
/// have.
fn knows_of_a_hidden_text(g: &mut Group, device: usize) -> bool {
    let now = g.now;
    g.member(device).shown(now).is_some_and(|h| h.hidden && h.text.is_none())
}

#[test]
fn a_hidden_text_reaches_the_others_and_ends_after_a_minute() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.copy(HOST, "before");
    g.settle();
    g.arrived(TWO);
    let id = g.hidden_copy(ONE, "hunter2");
    g.settle();
    for d in [HOST, ONE, TWO] {
        assert_eq!(g.shown(d).as_deref(), Some("hunter2"), "device {d}");
        let h = g.member(d).current().unwrap();
        assert_eq!((h.hidden, h.source), (true, g.ids[ONE]));
    }
    assert_eq!(g.arrived(TWO), [id]);
    g.pass(59_000);
    assert!(g.shown(TWO).is_some());
    g.pass(1_000);
    for d in [HOST, ONE, TWO] {
        assert_eq!(g.shown(d), None, "device {d}");
        let now = g.now;
        assert!(g.member(d).shown(now).is_none(), "the older copy does not come back");
    }
    // It is in no record and in no log.
    for d in [HOST, ONE, TWO] {
        let kept = g.records[d].clone().load().unwrap();
        assert!(kept.iter().all(|(_, b)| !b.windows(7).any(|w| w == b"hunter2")), "device {d}");
        assert!(!g.log(d).contains("hunter2"));
    }
    g.copy(TWO, "after");
    g.settle();
    assert_eq!(g.shown(ONE).as_deref(), Some("after"));
}

/// Nobody passes a hidden text on: a device that comes later hears nothing of
/// it, from its source or anybody else.
#[test]
fn a_hidden_text_goes_once() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.copy(HOST, "before");
    g.settle();
    g.arrived(TWO);
    g.path(TWO, false);
    g.pass(1_000);
    g.hidden_copy(ONE, "hunter2");
    g.pass(10_000);
    assert_eq!(g.shown(HOST).as_deref(), Some("hunter2"));
    g.path(TWO, true);
    g.pass(10_000);
    assert_eq!(g.shown(TWO).as_deref(), Some("before"));
    assert!(g.arrived(TWO).is_empty() && !knows_of_a_hidden_text(&mut g, TWO));
}

#[test]
fn a_device_that_takes_no_hidden_texts_hears_that_there_is_one() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    let now = g.now;
    g.member(TWO).takes_hidden(now, false);
    g.settle();
    g.copy(HOST, "before");
    g.settle();
    g.arrived(TWO);
    let id = g.hidden_copy(ONE, "hunter2");
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("hunter2"));
    assert!(knows_of_a_hidden_text(&mut g, TWO));
    assert_eq!((g.shown(TWO), g.arrived(TWO)), (None, vec![id]));
    // A meeting does not bring it either.
    g.path(TWO, false);
    g.settle();
    g.path(TWO, true);
    g.pass(10_000);
    assert!(knows_of_a_hidden_text(&mut g, TWO));
    // Told to, it takes the next one.
    let now = g.now;
    g.member(TWO).takes_hidden(now, true);
    g.settle();
    assert_eq!(g.shown(TWO), None);
    g.hidden_copy(ONE, "hunter3");
    g.settle();
    assert_eq!(g.shown(TWO).as_deref(), Some("hunter3"));
}

/// The others know what a device carries out for them, and hear each change,
/// also of a device whose exchange is off.
#[test]
fn a_device_says_which_commands_it_carries_out() {
    let mut g = Group::with(&[HOST, ONE]);
    g.settle();
    let says = |g: &mut Group| {
        let one = g.ids[ONE];
        g.member(HOST).devices().into_iter().find(|d| d.peer.id == one).unwrap().carries
    };
    assert_eq!(says(&mut g), Carries::default());
    let heard = |g: &mut Group| std::mem::take(&mut g.events[HOST]).contains(&Event::Devices);
    for (off, paste, actions) in [(false, true, false), (false, true, true), (true, false, true), (true, false, false)]
    {
        let (now, carries) = (g.now, Carries { paste, actions });
        g.member(ONE).turn(now, off.then_some(Off { until: None, wall: 0, by: None })).unwrap();
        g.settle();
        heard(&mut g);
        g.member(ONE).carries_out(now, carries);
        g.settle();
        assert_eq!(says(&mut g), carries);
        assert!(heard(&mut g), "{carries:?}: the app hears of it");
        // The same again is nothing new.
        g.member(ONE).carries_out(now, carries);
        g.settle();
        assert!(!heard(&mut g));
    }
}

/// The others know whether a device takes files: not before it says so, and
/// not while its exchange is off.
#[test]
fn a_device_says_whether_it_takes_files() {
    let mut g = Group::with(&[HOST, ONE]);
    g.settle();
    let says = |g: &mut Group| {
        let one = g.ids[ONE];
        g.member(HOST).devices().into_iter().find(|d| d.peer.id == one).unwrap().takes_files
    };
    assert_ne!(says(&mut g), Some(true));
    for (takes, off, shows) in [(true, false, true), (true, true, false), (true, false, true), (false, false, false)] {
        let now = g.now;
        g.member(ONE).takes_files(now, takes);
        g.member(ONE).turn(now, off.then_some(Off { until: None, wall: 0, by: None })).unwrap();
        g.settle();
        assert_eq!(says(&mut g), Some(shows), "takes {takes}, off {off}");
        assert!(had(&mut g, HOST, &Event::Devices), "takes {takes}, off {off}: the app hears of it");
    }
}

/// Whether the device `d` had `e` since the last question.
fn had(g: &mut Group, d: usize, e: &Event) -> bool {
    std::mem::take(&mut g.events[d]).contains(e)
}

#[test]
fn the_longest_hidden_text_goes_whole_and_a_longer_one_is_refused() {
    let mut g = Group::with(&[HOST, ONE]);
    let long = "é".repeat(MAX_TEXT / 2);
    g.hidden_copy(ONE, &long);
    g.settle();
    assert!(g.shown(HOST) == Some(long.clone()));
    let now = g.now;
    let e = g.member(ONE).copy(now, Content { hidden: true, ..plain(&(long + "x")) }).unwrap_err();
    assert_eq!((e.code().as_str(), e.details().as_str()), ("clip/too_long", "1048577 bytes, at most 1048576"));
}

/// A slow way gets the word of a long text once, not again while its parts are
/// on their way.
#[test]
fn a_long_text_waits_longer_for_its_answer() {
    let mut g = Group::with(&[HOST, ONE]);
    g.net.hold();
    let long = "x".repeat(MAX_TEXT);
    g.copy(ONE, &long);
    g.settle();
    let sent = g.net.sent();
    g.pass(15_000);
    assert_eq!(g.net.sent(), sent);
    g.net.release(false);
    g.settle();
    assert!(g.shown(HOST) == Some(long));
}

#[test]
fn devices_at_rest_send_nothing() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.copy(ONE, "x");
    g.settle();
    let sent = g.net.sent();
    g.pass(600_000);
    assert_eq!(g.net.sent(), sent);
}

/// Messages whose last packets never come take no room for long, however many
/// they are.
#[test]
fn messages_whose_packets_stop_give_their_place_back() {
    let mut g = Group::with(&[HOST, ONE]);
    let long = "0123456789abcdef".repeat(2_000);
    for _ in 0..12 {
        g.net.hold();
        g.copy(ONE, &long);
        g.net.drop_held(5);
        g.net.release(false);
        let now = g.now;
        g.member(HOST).drive(now).unwrap();
        g.path(ONE, false);
        g.pass(8_000);
        g.path(ONE, true);
        g.pass(1_000);
        assert_eq!(g.shown(HOST), None);
    }
    g.copy(ONE, "short");
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("short"));
    g.copy(ONE, &long);
    g.settle();
    assert_eq!(g.shown(HOST), Some(long));
}

#[test]
fn the_exchange_goes_on_when_the_sessions_end() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    for hour in 1..5 {
        g.pass(3_600_000);
        let text = format!("hour {hour}");
        g.copy(ONE, &text);
        // Some sessions ended this very moment: what went out with their keys
        // goes again.
        g.pass(3_000);
        for d in [HOST, TWO] {
            assert_eq!(g.shown(d).as_deref(), Some(text.as_str()), "device {d}");
        }
    }
    assert!(g.member(ONE).standing().boots > 1, "a session ended and a new one began");
    // Without the host the next session does not begin the exchange.
    g.stop(HOST);
    g.pass(2 * 3_600_000);
    assert_eq!(g.member(ONE).waiting(), Some(Waiting::Host));
}

/// The core of the bus makes each message of a session once. Whichever of them
/// is lost, it goes again, and the device joins the exchange.
#[test]
fn a_lost_message_of_the_bus_goes_again() {
    for lost in 1..=16 {
        let mut g = Group::with(&[HOST, TWO]);
        g.net.lose(lost);
        g.start(ONE).unwrap();
        g.pass(130_000);
        assert_eq!(g.member(ONE).waiting(), None, "{lost} lost: {}", g.log(ONE));
        g.copy(ONE, "after the loss");
        g.settle();
        for d in [HOST, TWO] {
            assert_eq!(g.shown(d).as_deref(), Some("after the loss"), "{lost} lost, device {d}");
        }
    }
}

/// A network none of whose paths is proven: nobody knows yet whether the end
/// is the device or somebody who repeats what it once said. So it looks while
/// two devices have a second connection that brings what the first one did.
struct Unproven {
    net: Box<dyn Transport>,
    known: Vec<Place>,
}

impl Transport for Unproven {
    fn send(&mut self, to: To, message: &[u8]) -> Result<(), SendError> {
        self.net.send(to, message)
    }

    fn receive(&mut self) -> Option<(Place, Vec<u8>)> {
        self.net.receive()
    }

    fn reached(&self) -> Vec<Path> {
        self.net.reached().into_iter().map(|p| Path { proven: false, ..p }).collect()
    }

    fn asks(&self, _: &Place) -> bool {
        true
    }

    fn whose(&mut self, from: &Place, _: DeviceId, _: bool) -> bool {
        let new = !self.known.contains(from);
        if new {
            self.known.push(*from);
        }
        new
    }
}

/// Each of two devices says again what it said when it learns whose an
/// unproven path is. They do it once, not at every message of the other.
#[test]
fn devices_on_unproven_paths_come_to_rest() {
    let mut g = Group::new();
    for d in [HOST, ONE, TWO] {
        let mut parts = g.parts(d);
        parts.transport = Box::new(Unproven { net: parts.transport, known: Vec::new() });
        let memory = Box::leak(Box::new(parts.memory(Room::group(4)).unwrap()));
        g.members[d] = Some(Member::start(g.time(d), memory, parts, g.about.clone(), g.times).unwrap());
    }
    g.settle();
    g.copy(ONE, "x");
    g.settle();
    assert_eq!([HOST, TWO].map(|d| g.shown(d).unwrap()), ["x", "x"]);
    let sent = g.net.sent();
    g.pass(600_000);
    assert_eq!(g.net.sent(), sent, "{}", g.log(ONE));
}

/// 900 KB go over a line of 20 KB a second, which takes longer than any answer is
/// waited for at first. They go once, and never so many of them at a time that
/// something else would wait for long behind them.
#[test]
fn a_long_text_comes_over_a_slow_line() {
    const TEXT: usize = 900 << 10;
    let mut g = Group::with(&[HOST, ONE]);
    let text = "x".repeat(TEXT);
    g.net.hold();
    g.copy(ONE, &text);
    let (mut line, mut room) = (VecDeque::<Flying>::new(), 0);
    let (mut waited, mut went) = (0, 0);
    let begins = g.now;
    while g.shown(HOST).as_ref() != Some(&text) {
        g.pass(50);
        assert!(g.now < begins + 60_000, "{went} bytes went: {}", g.log(ONE));
        for m in g.net.take_held() {
            if m.from == g.ids[ONE] { line.push_back(m) } else { g.net.deliver(&m) }
        }
        waited = waited.max(line.iter().map(|m| m.bytes.len()).sum());
        room += 1_000;
        while let Some(m) = line.pop_front_if(|m| m.bytes.len() <= room) {
            room -= m.bytes.len();
            went += m.bytes.len();
            g.net.deliver(&m);
        }
        room = room.min(2_000);
    }
    g.net.release(false);
    g.settle();
    assert!(went < TEXT * 11 / 10, "{went} bytes went");
    assert!(waited < 100_000, "{waited} bytes waited");
    let sent = g.events[ONE].iter().any(|e| matches!(e, Event::Sent { reached: true, .. }));
    assert!(sent, "{}", g.log(ONE));
}

/// A network that brings the announcement of a device once more, over a second
/// connection beside the proven one.
struct Second {
    net: Box<dyn Transport>,
    announced: Option<(Place, Vec<u8>)>,
    comes: Arc<AtomicBool>,
    beside: Option<Place>,
}

impl Transport for Second {
    fn send(&mut self, to: To, message: &[u8]) -> Result<(), SendError> {
        self.net.send(to, message)
    }

    fn receive(&mut self) -> Option<(Place, Vec<u8>)> {
        if self.comes.swap(false, Relaxed) {
            let (from, message) = self.announced.clone().unwrap();
            self.beside = Place::new(&[from.as_bytes(), b"second"].concat());
            return Some((self.beside.unwrap(), message));
        }
        let (from, message) = self.net.receive()?;
        if announces(&message) {
            self.announced = Some((from, message.clone()));
        }
        Some((from, message))
    }

    fn reached(&self) -> Vec<Path> {
        self.net.reached()
    }

    fn asks(&self, from: &Place) -> bool {
        self.beside.as_ref() == Some(from)
    }

    fn whose(&mut self, from: &Place, _: DeviceId, _: bool) -> bool {
        self.asks(from)
    }
}

/// Two devices have a proven connection and nothing to say to each other when a
/// second one comes up. Only a packet proves that one, so the device asks something
/// at once, and hears an answer: once, and not again.
#[test]
fn a_second_connection_gets_its_proof_at_once() {
    let mut g = Group::new();
    g.start(ONE).unwrap();
    let mut parts = g.parts(HOST);
    let comes = Arc::new(AtomicBool::new(false));
    parts.transport = Box::new(Second { net: parts.transport, announced: None, comes: comes.clone(), beside: None });
    let memory = Box::leak(Box::new(parts.memory(Room::group(4)).unwrap()));
    g.members[HOST] = Some(Member::start(g.time(HOST), memory, parts, g.about.clone(), g.times).unwrap());
    g.pass(10_000);
    let sent = g.net.sent();
    g.pass(1_000);
    assert_eq!(g.net.sent(), sent, "they have nothing to say");
    comes.store(true, Relaxed);
    g.settle();
    // The question and its answer, each a setup and a data packet.
    assert_eq!(g.net.sent(), sent + 4, "{}", g.log(HOST));
    g.pass(10_000);
    assert_eq!(g.net.sent(), sent + 4, "{}", g.log(HOST));
}

/// A device says who it is on its connection to another one, which has still the group
/// state before and cannot check that. It is said once. As soon as the other one has the
/// new state from the host, it knows whose the connection is.
#[test]
fn an_announcement_that_came_before_its_group_state_names_the_connection() {
    let mut g = Group::managed(&[HOST, ONE, TWO]);
    g.settle();
    let [host, one, two, _] = g.ids;
    g.net.part(host, two, true);
    g.net.part(one, two, true);
    g.set_admin(ONE, true).unwrap();
    g.settle();
    let state = g.member(ONE).standing().group;
    assert_ne!(g.member(TWO).standing().group, state);

    g.net.hold();
    g.net.part(one, two, false);
    g.net.unnamed(two, one);
    g.net.greets(one, two);
    let said = g.net.take_held();
    let [early] = &said[..] else { panic!("{said:?}") };
    g.net.deliver(early);
    g.pass(100);
    assert!(!g.net.all_named(two), "{}", g.log(TWO));

    g.net.part(host, two, false);
    for _ in 0..50 {
        g.pass(100);
        // Nothing more comes from the device over that connection.
        g.net.take_held().iter().filter(|m| (m.from, m.to) != (one, two)).for_each(|m| g.net.deliver(m));
    }
    assert_eq!(g.member(TWO).standing().group, state, "{}", g.log(TWO));
    assert!(g.net.all_named(two), "{}", g.log(TWO));
}

/// Loss, separations, starts and copies in any order: nothing breaks, the
/// devices come to rest, and the next copy with all of them there reaches
/// everybody.
#[test]
fn any_order_of_troubles_ends_with_the_last_copy_everywhere() {
    for seed in 1..=60u64 {
        let mut random = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut next = move |n: u64| {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            random % n
        };
        let mut g = Group::with(&[HOST, ONE, TWO]);
        for step in 0..40 {
            let d = [HOST, ONE, TWO][next(3) as usize];
            match next(8) {
                0 => {
                    g.copy(d, &format!("{seed} {step}"));
                }
                1 => {
                    g.hidden_copy(d, &format!("hidden {seed} {step}"));
                }
                2 => g.path(d, next(2) == 0),
                3 => g.start(d).unwrap(),
                4 => g.net.lose(next(6) as usize),
                5 => g.net.hold(),
                6 => g.net.release(next(2) == 0),
                _ => g.pass(next(70_000)),
            }
            if next(2) == 0 {
                g.settle();
            }
        }
        g.net.lose(0);
        g.net.release(false);
        for d in [HOST, ONE, TWO] {
            g.path(d, true);
        }
        g.pass(130_000);
        let from = [HOST, ONE, TWO][next(3) as usize];
        g.copy(from, "the last");
        g.pass(70_000);
        for d in [HOST, ONE, TWO] {
            assert_eq!(g.shown(d).as_deref(), Some("the last"), "seed {seed}, device {d}: {}", g.log(d));
        }
    }
}

#[test]
fn the_memory_has_room_for_the_group_the_records_hold() {
    let kept = |name, devices| (name, Settings { devices, ..Settings::default() }.keep());
    let small = [kept(RecordName::Settings, 4)];
    assert_eq!(cbb_core::bus::memory::devices(&small), 4);
    assert_eq!(Room::of(&small), Room::group(16), "a small group grows without a new start");
    // The change that is not in force yet may be when the bus starts.
    let grows = [kept(RecordName::Settings, 20), kept(RecordName::NextSettings, 21)];
    assert_eq!(Room::of(&grows), Room::group(42));
    assert_eq!(cbb_core::bus::memory::devices(&[]), 0);
}

/// How many devices the host waits for, and how many of them have the local
/// secret it has.
fn given(g: &mut Group) -> Option<(usize, usize)> {
    g.member(HOST).local_given()
}

/// The host makes the local secret at its first start and gives it to each
/// device it meets, once.
#[test]
fn the_host_gives_every_device_the_local_secret() {
    let mut g = Group::with(&[HOST, ONE]);
    assert_eq!(given(&mut g), Some((3, 1)));
    let of = |g: &mut Group, d| g.member(d).local_number();
    let first = of(&mut g, HOST);
    assert!(first.is_some());
    assert_eq!(of(&mut g, ONE), first);
    // Who comes later gets it then; a lost message goes again.
    g.net.lose(12);
    g.start(TWO).unwrap();
    g.start(OUTSIDE).unwrap();
    g.pass(120_000);
    assert_eq!((given(&mut g), of(&mut g, TWO), of(&mut g, OUTSIDE)), (Some((3, 3)), first, first));
    // A start changes nothing: who answered is on the disk by now.
    let sent = |g: &mut Group| g.net.sent();
    g.start(HOST).unwrap();
    assert_eq!(given(&mut g), Some((3, 3)));
    g.settle();
    let before = sent(&mut g);
    g.pass(60_000);
    assert_eq!((of(&mut g, HOST), sent(&mut g)), (first, before));
    for d in [HOST, ONE, TWO, OUTSIDE] {
        assert!(!g.log(d).contains("secret of"), "{}", g.log(d));
    }
}

/// Without a disk for it nothing goes out, and the app learns why; then the
/// host tries again by itself.
#[test]
fn a_local_secret_that_cannot_be_written_is_not_given() {
    // The bus has its own records to write before that.
    let fails = |after| {
        let mut g = Group::with(&[HOST]);
        g.start(ONE).unwrap();
        g.records[ONE].slip(after, 28);
        g.settle();
        let told = |e: &Event| matches!(e, Event::Problem(Error::Record { name: RecordName::Local, .. }));
        g.events[ONE].iter().any(told).then_some(g)
    };
    let mut g = (0..32).find_map(fails).expect("no write of the local secret failed");
    assert_eq!((given(&mut g), g.member(ONE).local_number()), (Some((3, 0)), None));
    g.pass(60_000);
    assert_eq!(given(&mut g), Some((3, 1)));
}

/// A device knows for how long it met nobody of its group, over a start as
/// well, and writes it down once a day.
#[test]
fn a_device_knows_when_it_met_its_group() {
    const DAY: u64 = 86_400_000;
    let mut g = Group::with(&[HOST, ONE]);
    let last = |g: &mut Group| {
        let now = g.now;
        g.member(ONE).met(now).unwrap()
    };
    let days = |g: &mut Group| last(g).1;
    assert_eq!(days(&mut g), 0);
    g.pass(2 * DAY);
    g.settle();
    assert_eq!(days(&mut g), 0, "they are together all the while");
    let (met, _) = last(&mut g);
    g.stop(HOST);
    g.pass(3 * DAY);
    assert_eq!(days(&mut g), (g.time(ONE).wall.unwrap() - met) / DAY);
    g.stop(ONE);
    g.now += 20 * DAY;
    g.start(ONE).unwrap();
    assert!(days(&mut g) >= 23, "{:?}", last(&mut g));
    g.start(HOST).unwrap();
    g.pass(60_000);
    assert_eq!(days(&mut g), 0);
}

/// The first secret of a device gives way to the one its host has.
#[test]
fn the_host_replaces_the_first_secret() {
    let mut g = Group::with(&[HOST]);
    let first = g.recognizes(ONE);
    g.records[ONE].write(RecordName::Local, true, &first).unwrap();
    g.start(ONE).unwrap();
    assert_eq!(g.member(ONE).local_number(), Some(Default::default()));
    g.settle();
    let number = g.member(HOST).local_number();
    assert!(number > Some(Default::default()));
    assert_eq!(g.member(ONE).local_number(), number);
}

/// What each device of `devices` holds of the group's settings.
fn settings(g: &mut Group, devices: &[usize]) -> Vec<Settings> {
    devices.iter().map(|d| g.member(*d).settings().clone()).collect()
}

/// What the person sets on the host holds on every device, on one that comes
/// later too, and after a start.
#[test]
fn the_settings_of_the_host_hold_everywhere() {
    let mut g = Group::managed(&[HOST, ONE]);
    let one = g.ids[ONE];
    g.set_lifetimes(Some(60_000), Some(5_000)).unwrap();
    g.set_admin(ONE, true).unwrap();
    // A lost message goes again.
    g.net.lose(2);
    g.start(TWO).unwrap();
    g.pass(30_000);
    let held = settings(&mut g, &[HOST, ONE, TWO]);
    assert!(held.iter().all(|s| *s == held[0]) && held[0].is_admin(one), "{held:?}");
    assert_eq!((held[0].copy_ms, held[0].hidden_ms), (60_000, 5_000));
    assert_eq!(held[0].number, u64::from(EPOCH + 1) << 32 | 2, "the second ones of the epoch");
    assert!(g.events[ONE].contains(&Event::Settings));
    g.copy(ONE, "short");
    g.pass(59_000);
    assert_eq!(g.shown(TWO).as_deref(), Some("short"));
    g.pass(1_000);
    assert_eq!((g.shown(HOST), g.shown(ONE), g.shown(TWO)), (None, None, None));
    g.stop(HOST);
    g.start(TWO).unwrap();
    assert_eq!(settings(&mut g, &[TWO]), held[..1]);
    // The same again is no change, and at rest nobody says anything.
    g.start(HOST).unwrap();
    g.settle();
    let (sent, state) = (g.net.sent(), g.member(HOST).standing().group);
    g.set_admin(ONE, true).unwrap();
    g.pass(60_000);
    assert_eq!((settings(&mut g, &[HOST]), g.net.sent()), (held[..1].to_vec(), sent));
    assert_eq!(g.member(HOST).standing().group, state, "the owner signs nothing for it");
}

/// Every device has the hash of the settings from the group owner. Others that
/// a host gives are taken by nobody, and hold nowhere.
#[test]
fn settings_that_the_owner_did_not_sign_are_refused() {
    let mut g = Group::managed(&[HOST, ONE]);
    g.set_lifetimes(Some(60_000), None).unwrap();
    g.settle();
    let signed = settings(&mut g, &[HOST, ONE]);
    g.stop(HOST);
    // Somebody has the disk of the host, and not the group owner's key.
    let other = Settings { number: signed[0].number + 1, copy_ms: 3_600_000, ..signed[0].clone() };
    g.records[HOST].write(RecordName::Settings, false, &other.keep()).unwrap();
    g.start(HOST).unwrap();
    g.pass(120_000);
    assert_eq!(settings(&mut g, &[ONE]), signed[..1], "{}", g.log(ONE));
}

/// A program on the host that gives settings all the same is told that they are
/// not those of the group, whatever number they have.
#[test]
fn a_device_takes_no_settings_that_the_owner_did_not_sign() {
    let mut g = Group::managed(&[HOST, ONE]);
    g.set_lifetimes(Some(60_000), None).unwrap();
    g.settle();
    let signed = settings(&mut g, &[ONE]);
    let other = Settings { number: signed[0].number + 1, copy_ms: 3_600_000, ..signed[0].clone() };
    let (told, _, asked) = offers(&mut g, HOST, &[ONE], &other);
    assert!(told == 1 && asked > 0, "it heard of them, and asked");
    assert_eq!(settings(&mut g, &[ONE]), signed);
    assert!(g.log(ONE).contains("the settings that came are not of this group state"), "{}", g.log(ONE));
}

/// The settings that were on their way when the group changed again are not
/// those of the group any more: the device gets the ones of now.
#[test]
fn a_device_ends_with_the_settings_of_the_last_change() {
    let mut g = Group::managed(&[HOST, ONE, TWO]);
    for n in 0..20u64 {
        g.set_lifetimes(Some(60_000 + n * 1_000), None).unwrap();
        let now = g.now;
        if n % 3 == 0 {
            g.member(HOST).drive(now).unwrap();
        }
        if n % 5 == 0 {
            g.member(ONE).drive(now).unwrap();
        }
        if n % 7 == 0 {
            g.set_admin(TWO, n % 2 == 0).unwrap();
        }
    }
    g.pass(60_000);
    let held = settings(&mut g, &[HOST, ONE, TWO]);
    assert!(held.iter().all(|s| *s == held[0] && s.copy_ms == 79_000), "{held:?}\n{}", g.log(ONE));
}

/// The host takes the word of a device that its key is in a file, and no word
/// that it is in the hardware: nothing proves it. It shows so itself at once, and
/// the others hear of it with the next change that the owner signs.
#[test]
fn a_device_says_for_the_worse_where_its_key_is() {
    let mut g = Group::managed(&[HOST, TWO]);
    let one = g.ids[ONE];
    let says = |g: &mut Group| [HOST, TWO].map(|d| g.member(d).says_now(one));
    let lines = |g: &Group, what: &str| {
        let log = g.logs[HOST].lock().unwrap();
        log.iter().filter(|l| l.contains(what) && l.contains(&format!("{one:?}"))).count()
    };
    assert_eq!(says(&mut g), [Says::default(); 2], "it came before the host noted such things");
    g.start(ONE).unwrap();
    g.settle();
    assert_eq!(says(&mut g), [Says::default(); 2], "no word makes it a key in the hardware");
    assert_eq!(lines(&g, "of itself"), 1);

    g.about.key = KeyPlace::File;
    g.start(ONE).unwrap();
    g.settle();
    let file = Says { key: KeyPlace::File, kind: DeviceKind::Unknown };
    assert_eq!(says(&mut g), [file, Says::default()], "{}", g.log(HOST));
    // A change of something else brings it to everybody.
    g.set_lifetimes(Some(60_000), None).unwrap();
    g.settle();
    assert_eq!(says(&mut g), [file; 2]);
    assert_eq!(g.member(HOST).settings().says(one), file);
    assert_eq!(lines(&g, "is in a file from now on"), 1);

    g.about.key = KeyPlace::Hardware;
    g.about.form = "watch".into();
    let said = lines(&g, "of itself");
    for _ in 0..3 {
        g.start(ONE).unwrap();
        g.settle();
        g.pass(120_000);
    }
    g.set_lifetimes(Some(61_000), None).unwrap();
    g.settle();
    assert_eq!(says(&mut g), [file; 2]);
    assert_eq!(lines(&g, "of itself"), said, "the log has it once");
    assert_eq!(lines(&g, "is in a file from now on"), 1);
}

/// Where a key is shows at once, though the disk of the host takes nothing now, and
/// is noted with the first change that it takes.
#[test]
fn a_key_in_a_file_is_noted_once_the_disk_takes_it() {
    let mut g = Group::managed(&[HOST]);
    let one = g.ids[ONE];
    g.about.key = KeyPlace::File;
    g.records[HOST].fail(Some(28));
    g.start(ONE).unwrap();
    g.settle();
    assert_eq!(g.member(HOST).says_now(one).key, KeyPlace::File);
    assert!(g.set_lifetimes(Some(60_000), None).is_err());
    assert_eq!(g.member(HOST).settings().says(one).key, KeyPlace::Unknown);
    g.records[HOST].fail(None);
    g.set_lifetimes(Some(60_000), None).unwrap();
    g.settle();
    assert_eq!(g.member(HOST).settings().says(one).key, KeyPlace::File);
}

/// A device whose settings are those of an earlier version does not start, and
/// says why.
#[test]
fn settings_of_an_earlier_version_are_named() {
    let mut g = Group::new();
    // The map of five fields that version 1 wrote.
    let older = [0xA5, 0, 1, 4, 1, 5, 0x19, 0xEA, 0x60, 6, 0x19, 0x13, 0x88, 7, 0x80];
    g.records[ONE].write(RecordName::Settings, false, &older).unwrap();
    let e = g.start(ONE).unwrap_err();
    assert_eq!((e.code().as_str(), e.kind()), ("records/older", Kind::Refused), "{e}");
    assert!(e.details().contains("version"), "{}", e.details());
}

/// A lifetime made shorter ends a copy that is older.
#[test]
fn a_shorter_lifetime_holds_for_the_copy_there_is() {
    let mut g = Group::managed(&[HOST, ONE]);
    g.copy(ONE, "two minutes old");
    g.pass(120_000);
    g.set_lifetimes(Some(60_000), None).unwrap();
    g.settle();
    assert_eq!((g.shown(HOST), g.shown(ONE)), (None, None));
}

/// A device of the group that this one did not meet yet is in the group all the
/// same: only of a strange one it says that there is none.
#[test]
fn a_device_that_was_not_met_is_in_the_group() {
    let mut g = Group::with(&[HOST, ONE]);
    let (one, two, nobody) = (g.ids[ONE], g.ids[TWO], DeviceId([9; 32]));
    let lists = |g: &mut Group<'_>, d, id| g.member(d).lists(id);
    assert!(!g.member(ONE).devices().iter().any(|d| d.peer.id == two));
    assert_eq!([two, nobody].map(|id| lists(&mut g, HOST, id)), [Some(true), Some(false)]);
    assert_eq!([two, nobody].map(|id| lists(&mut g, ONE, id)), [None, None], "it has no settings yet");
    g.set_admin(TWO, true).unwrap();
    g.settle();
    assert!(!g.member(ONE).devices().iter().any(|d| d.peer.id == two));
    assert_eq!([two, nobody, one].map(|id| lists(&mut g, ONE, id)), [Some(true), Some(false), Some(false)]);
    // Nor does one that is not the host say so: it may not do it.
    for f in [Member::set_admin, Member::set_copy] {
        let (owner, now) = (Box::new(g.hand(false)), g.now);
        assert_eq!(f(g.member(ONE), now, owner, two, true).unwrap_err().code(), "rights/not_root");
    }
}

#[test]
fn only_the_host_changes_the_settings_and_within_the_rules() {
    let mut g = Group::managed(&[HOST, ONE]);
    let ids = g.ids;
    let (before, state) = (settings(&mut g, &[HOST, ONE]), g.member(HOST).standing().group);
    let mut codes = Vec::new();
    let (owner, now) = (g.hand(false), g.now);
    codes.push(g.member(ONE).set_lifetimes(now, Box::new(owner), Some(60_000), None).unwrap_err().code());
    for (device, on) in [(ids[HOST], true), (DeviceId([9; 32]), true), (ids[ONE], false)] {
        let owner = Box::new(g.hand(false));
        codes.push(g.member(HOST).set_admin(now, owner, device, on).unwrap_err().code());
    }
    codes.push(g.set_lifetimes(Some(1), None).unwrap_err().code());
    let unknown = "devices/unknown";
    assert_eq!(codes, ["rights/not_root", unknown, unknown, "rights/take_admin", "group/lifetime"]);
    // The person says no when the key is to sign.
    let owner = Box::new(g.hand(true));
    let e = g.member(HOST).set_lifetimes(now, owner, Some(60_000), None).unwrap_err();
    assert_eq!(e, Error::Unsigned);
    g.settle();
    assert_eq!((settings(&mut g, &[HOST, ONE]), g.member(HOST).standing().group), (before, state));
    assert!(!g.records[HOST].load().unwrap().iter().any(|(n, _)| *n == RecordName::NextSettings));
}

/// Settings that did not get to the disk are not in force, on the host or on
/// another device, which gets them again.
#[test]
fn settings_that_cannot_be_written_do_not_hold() {
    let mut g = Group::managed(&[HOST, ONE]);
    let before = settings(&mut g, &[HOST, ONE]);
    g.records[HOST].fail(Some(28));
    let e = g.set_lifetimes(Some(60_000), None).unwrap_err();
    assert!(matches!(e, Error::Record { name: RecordName::NextSettings, .. }), "{e:?}");
    assert_eq!(settings(&mut g, &[HOST]), before[..1]);
    g.records[HOST].fail(None);
    g.records[ONE].fail(Some(28));
    g.set_lifetimes(Some(60_000), None).unwrap();
    g.settle();
    assert_eq!(settings(&mut g, &[ONE]), before[1..]);
    g.records[ONE].fail(None);
    g.pass(120_000);
    let held = settings(&mut g, &[HOST, ONE]);
    assert_eq!((held[0].copy_ms, &held[0]), (60_000, &held[1]), "{}", g.log(ONE));
}

/// The settings on the disk of a device, and its next ones.
fn on_the_disk(g: &Group, device: usize) -> [Option<Settings>; 2] {
    let kept = g.records[device].clone().load().unwrap();
    let of = |name| kept.iter().find(|(n, _)| *n == name).map(|(_, b)| Settings::restore(b).unwrap());
    [of(RecordName::Settings), of(RecordName::NextSettings)]
}

/// The disk of the host fails at each write of a change of the settings in
/// turn: the settings are always those of the group state, and in the end the new
/// ones hold everywhere.
#[test]
fn settings_survive_any_record_that_fails_once() {
    let mut said = Vec::new();
    for after in 0.. {
        let mut g = Group::managed(&[HOST, ONE]);
        g.set_admin(ONE, true).unwrap();
        g.settle();
        g.records[HOST].slip(after, 28);
        let answer = g.set_lifetimes(Some(60_000), None).map_err(|e| e.code());
        g.pass(120_000);
        if g.records[HOST].slips() {
            break;
        }
        if g.member(HOST).settings().copy_ms != 60_000 {
            assert!(answer.is_err(), "{after}: {}", g.log(HOST));
            g.set_lifetimes(Some(60_000), None).unwrap();
            g.pass(120_000);
        }
        let held = settings(&mut g, &[HOST, ONE]);
        assert!(held[0] == held[1] && held[0].copy_ms == 60_000, "{after}: {}", g.log(HOST));
        assert!(held[0].is_admin(g.ids[ONE]), "{after}: the settings of before are lost");
        assert_eq!(on_the_disk(&g, HOST), [Some(held[0].clone()), None], "{after}: {}", g.log(HOST));
        said.push(answer);
    }
    assert!(said.contains(&Ok(())) && said.iter().any(Result::is_err), "{said:?}");
}

/// The power of the host goes at each write of a change in turn, also between
/// the signature and the record of the settings: they are those of the group
/// state after the next start.
#[test]
fn settings_are_whole_or_not_at_all_after_the_power_went() {
    let mut ends = [0; 2];
    for (after, kept) in (0..).flat_map(|n| [(n, false), (n, true)]) {
        let mut g = Group::managed(&[HOST, ONE]);
        g.set_admin(ONE, true).unwrap();
        g.settle();
        g.records[HOST].cut(after, kept, || {});
        let _ = g.set_lifetimes(Some(60_000), None);
        for _ in 0..50 {
            let now = g.now;
            // The host without power says what it wants.
            for d in [HOST, ONE] {
                let _ = g.member(d).drive(now);
            }
        }
        if !g.records[HOST].dark() {
            break;
        }
        g.records[HOST].light();
        g.start(HOST).unwrap();
        g.pass(120_000);
        let held = settings(&mut g, &[HOST, ONE]);
        assert!(held[0] == held[1] && held[0].is_admin(g.ids[ONE]), "{after}, {kept}: {}", g.log(HOST));
        ends[usize::from(held[0].copy_ms == 60_000)] += 1;
        // Whatever was left of it is no trouble for the next change.
        g.set_lifetimes(Some(70_000), None).unwrap();
        g.settle();
        assert_eq!(g.member(ONE).settings().copy_ms, 70_000, "{after}, {kept}");
    }
    assert!(ends.iter().all(|n| *n > 0), "{ends:?}");
}

/// The record of a member that says it is the newest does not outlast what the
/// group owner signed; settings of a member go nowhere.
#[test]
fn settings_come_from_the_host_alone() {
    let mut g = Group::managed(&[HOST, TWO]);
    g.set_lifetimes(Some(60_000), None).unwrap();
    let mine = Settings { number: 1 << 40, copy_ms: 3_600_000, ..Settings::default() };
    g.records[ONE].write(RecordName::Settings, false, &mine.keep()).unwrap();
    g.start(ONE).unwrap();
    assert_eq!(settings(&mut g, &[ONE]), [mine]);
    g.settle();
    let held = settings(&mut g, &[HOST, ONE, TWO]);
    assert!(held.iter().all(|s| *s == held[0] && s.copy_ms == 60_000), "{held:?}");
}

/// A changed program on `device` says to the devices `to` that it has the
/// settings `other`, and gives them to who asks. How many it told, how many
/// answered, and how often it was asked for them.
fn offers(g: &mut Group, device: usize, to: &[usize], other: &Settings) -> (usize, usize, usize) {
    g.stop(device);
    let mut parts = g.parts(device);
    let records = parts.records.load().unwrap();
    let memory = Box::leak(Box::new(parts.memory(Room::group(4)).unwrap()));
    g.net.set(g.ids[device], true);
    let mut node = Node::start(g.now, memory, parts, &records, &PROTOCOLS).unwrap();
    let bytes = other.keep();
    let state = State {
        takes: Takes::default(),
        settings: other.number,
        kept: Some(object(&bytes)),
        muted: None,
        key: KeyPlace::File,
        form: String::new(),
        os: None,
        os_version: None,
        mac: None,
        card: None,
        copy: None,
        group: None,
        release: None,
    };
    let state = Request::State(state.into());
    let (mut told, mut answered, mut asked) = (Vec::new(), 0, 0);
    for _ in 0..100 {
        g.settle();
        node.drive(g.now).unwrap();
        for to in to {
            let on = (state.protocol(), state.answer());
            if !told.contains(&to) && node.ask(g.now, g.ids[*to], on, &state.encode(), Way::Now).is_ok() {
                told.push(to);
            }
        }
        while let Some(h) = node.happened() {
            match h {
                Happened::Answered { .. } => answered += 1,
                Happened::Request { request, protocol, body, .. } => match Request::decode(protocol, &body) {
                    Ok(Request::Get(_)) => {
                        asked += 1;
                        node.reply(g.now, request, &Given::Here(bytes.clone()).encode());
                    }
                    _ => node.fail(g.now, request, ErrorCode::BUSY, ""),
                },
                _ => {}
            }
        }
        node.drive(g.now).unwrap();
        g.pass(100);
    }
    (told.len(), answered, asked)
}

/// A member whose program offers settings all the same, newer than those of the
/// host, is not even asked for them.
#[test]
fn settings_that_a_member_offers_are_not_taken() {
    let mut g = Group::with(&[HOST, TWO]);
    let before = settings(&mut g, &[HOST, TWO]);
    let number = before[0].number + 1000;
    let mine = Settings { number, copy_ms: 3_600_000, ..before[0].clone() };
    assert_eq!(offers(&mut g, ONE, &[HOST, TWO], &mine), (2, 2, 0), "both heard it, and nobody asks");
    let held = settings(&mut g, &[HOST, TWO]);
    assert!(held.iter().all(|s| s.number < number && s.copy_ms == before[0].copy_ms), "{held:?}");
}
