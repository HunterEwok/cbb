// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Troubles the simulation found (docs/testing.md, "The simulation"), each in
//! its shortest form on the group of testdata/bus.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::collections::BTreeSet;

use cbb_core::bus::error::Error;
use cbb_core::bus::member::{Event, Waiting};
use cbb_core::bus::records::{RecordError, RecordName, Records};
use cbb_core::bus::switch::Off;
use cbb_core::bus::transport::{Flying, announces};
use cpb::codec::MessageKind;
use cpb::device::names::{RecordKind, Role, StopReason};
use group::{Change, EPOCH, Group, HOST, ONE, OUTSIDE, Says, TWO};

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;

/// The next copy of `from` reaches `to`.
#[track_caller]
fn reaches(g: &mut Group, from: usize, to: usize) {
    let text = format!("copied at {}", g.now);
    g.copy(from, &text);
    g.pass(MINUTE);
    assert_eq!(g.shown(to), Some(text), "{}", g.log(to));
}

/// What `from` sends to `to` next, taken off the network.
fn taken(g: &mut Group, from: usize, to: usize) -> Vec<Flying> {
    let now = g.now;
    g.member(from).drive(now).unwrap();
    let (from, to) = (g.ids[from], g.ids[to]);
    g.net.take_held().into_iter().filter(|m| (m.from, m.to) == (from, to)).collect()
}

/// An older message still moves while a later one stalls: the device sleeps
/// until the older one stalls as well.
#[test]
fn a_stalled_message_waits_for_an_older_one_without_a_busy_loop() {
    let mut g = Group::with(&[HOST, ONE]);
    g.net.hold();
    let long = "0123456789abcdef".repeat(2_000);
    g.copy(ONE, &long);
    let older = taken(&mut g, ONE, HOST);
    g.copy(ONE, &long);
    let later = taken(&mut g, ONE, HOST);
    for m in older[..2].iter().chain(&later[..2]) {
        g.net.deliver(m);
    }
    let now = g.now;
    g.member(HOST).drive(now).unwrap();
    g.net.deliver(&older[2]);
    let due = g.member(HOST).drive(now + 20_000).unwrap().unwrap();
    assert!(due > now + 20_000);
    let due = g.member(HOST).drive(now + 31_000).unwrap().unwrap();
    assert!(due > now + 31_000, "due {} ms ago", now + 31_000 - due);
}

/// A session ends while the disk is full: the device begins the next one as
/// soon as there is room, without a start.
#[test]
fn a_session_whose_record_is_not_written_begins_a_little_later() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.pass(HOUR - 5 * MINUTE);
    g.records[ONE].fail(Some(28));
    g.pass(10 * MINUTE);
    g.records[ONE].fail(None);
    g.pass(5 * MINUTE);
    assert_eq!(g.member(ONE).waiting(), None, "{}", g.log(ONE));
    reaches(&mut g, ONE, TWO);
}

/// The seed of the random bytes of a start is written before the device begins:
/// with a full disk it does not start and says why, so no message ever comes to
/// a device without a seed.
#[test]
fn a_device_that_cannot_write_its_seed_does_not_start() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.stop(ONE);
    g.records[ONE].fail(Some(28));
    let refused = g.start(ONE).unwrap_err();
    assert_eq!(refused.code(), "records/full", "{refused:?}");
    g.records[ONE].fail(None);
    g.start(ONE).unwrap();
    g.settle();
    assert_eq!(g.member(ONE).waiting(), None, "{}", g.log(ONE));
    reaches(&mut g, ONE, TWO);
    reaches(&mut g, TWO, ONE);
}

/// The same when the device key refuses to sign the announcement.
#[test]
fn a_session_whose_announcement_is_not_signed_begins_a_little_later() {
    let mut g = Group::with(&[HOST, ONE, OUTSIDE]);
    g.pass(HOUR - 5 * MINUTE);
    *g.element.lock().unwrap() = Says::No;
    g.pass(10 * MINUTE);
    *g.element.lock().unwrap() = Says::Yes;
    g.pass(5 * MINUTE);
    assert_eq!(g.member(OUTSIDE).waiting(), None, "{}", g.log(OUTSIDE));
    reaches(&mut g, OUTSIDE, ONE);
}

/// The device key signs the announcement and then refuses the answer to
/// another device. Once the platform says that the key signs again, the two
/// hear each other in a session that begins a little later.
#[test]
fn an_answer_that_is_not_signed_is_made_a_little_later() {
    let mut g = Group::with(&[HOST, OUTSIDE]);
    *g.element.lock().unwrap() = Says::No;
    g.start(ONE).unwrap();
    g.pass(10_000);
    *g.element.lock().unwrap() = Says::Again;
    g.pass(2 * MINUTE);
    reaches(&mut g, ONE, OUTSIDE);
    reaches(&mut g, OUTSIDE, ONE);
}

/// A phone that refused an answer is unlocked for some seconds and locked
/// again: these seconds are enough for the new session, and none begins
/// while the key refuses.
#[test]
fn a_phone_unlocked_for_some_seconds_loses_nobody() {
    let mut g = Group::with(&[HOST, TWO, OUTSIDE]);
    *g.element.lock().unwrap() = Says::Locked;
    g.start(ONE).unwrap();
    g.pass(10_000);
    let boots = g.member(OUTSIDE).standing().boots;
    *g.element.lock().unwrap() = Says::Again;
    g.pass(10_000);
    *g.element.lock().unwrap() = Says::Locked;
    g.pass(2 * MINUTE);
    assert_eq!(g.member(OUTSIDE).standing().boots, boots + 1);
    for d in [ONE, TWO] {
        reaches(&mut g, d, OUTSIDE);
        reaches(&mut g, OUTSIDE, d);
    }

    // The next answer it owes has to wait for a minute, and is unlocked too
    // early for that.
    g.start(ONE).unwrap();
    g.pass(10_000);
    let next = g.member(OUTSIDE).standing().boots;
    *g.element.lock().unwrap() = Says::Again;
    g.pass(1_000);
    assert_eq!(g.member(OUTSIDE).standing().boots, next + 1, "the minute is over");
    *g.element.lock().unwrap() = Says::Locked;
    g.start(ONE).unwrap();
    g.pass(10_000);
    *g.element.lock().unwrap() = Says::Again;
    g.pass(10_000);
    *g.element.lock().unwrap() = Says::Locked;
    g.pass(5 * MINUTE);
    assert_eq!(g.member(OUTSIDE).standing().boots, next + 1);
    reaches(&mut g, TWO, OUTSIDE);
    reaches(&mut g, OUTSIDE, TWO);
    *g.element.lock().unwrap() = Says::Again;
    g.pass(1_000);
    reaches(&mut g, ONE, OUTSIDE);
}

/// A locked phone has no session: it begins one in the seconds for which it
/// is unlocked, whenever that is.
#[test]
fn a_phone_unlocked_for_some_seconds_begins_its_session() {
    let mut g = Group::with(&[HOST, OUTSIDE]);
    g.pass(HOUR - 5 * MINUTE);
    *g.element.lock().unwrap() = Says::Locked;
    g.pass(33 * MINUTE);
    assert_ne!(g.member(OUTSIDE).waiting(), None);
    *g.element.lock().unwrap() = Says::Again;
    g.pass(5_000);
    *g.element.lock().unwrap() = Says::Locked;
    g.pass(20 * MINUTE);
    reaches(&mut g, HOST, OUTSIDE);
    reaches(&mut g, OUTSIDE, HOST);
}

/// The platform says nothing: that the key signs the answer to one more
/// device says as much.
#[test]
fn a_key_that_signs_another_answer_makes_up_for_the_one_it_refused() {
    let mut g = Group::with(&[HOST, OUTSIDE]);
    *g.element.lock().unwrap() = Says::No;
    g.start(ONE).unwrap();
    g.pass(10_000);
    *g.element.lock().unwrap() = Says::Yes;
    g.pass(5 * MINUTE);
    let boots = g.member(OUTSIDE).standing().boots;
    g.start(TWO).unwrap();
    g.pass(2 * MINUTE);
    assert_eq!(g.member(OUTSIDE).standing().boots, boots + 1);
    reaches(&mut g, ONE, OUTSIDE);
    reaches(&mut g, OUTSIDE, ONE);
}

/// A key that refuses for long costs the devices nothing that hear each
/// other: the session stays, and a message on its way arrives.
#[test]
fn a_key_that_refuses_for_long_ends_no_session() {
    let mut g = Group::with(&[HOST, TWO, OUTSIDE]);
    let boots = g.member(OUTSIDE).standing().boots;
    *g.element.lock().unwrap() = Says::No;
    g.start(ONE).unwrap();
    g.pass(10_000);
    g.net.hold();
    let long = "0123456789abcdef".repeat(4_000);
    g.copy(TWO, &long);
    let parts = taken(&mut g, TWO, OUTSIDE);
    assert!(parts.len() > 10, "{} parts", parts.len());
    for m in &parts {
        g.net.deliver(m);
        g.now += 4_000;
        let now = g.now;
        g.member(OUTSIDE).drive(now).unwrap();
    }
    assert_eq!(g.shown(OUTSIDE), Some(long), "{}", g.log(OUTSIDE));
    g.net.release(true);
    // Within the hour in which nobody begins a new session.
    for _ in 0..3 {
        g.pass(5 * MINUTE);
        reaches(&mut g, TWO, OUTSIDE);
        reaches(&mut g, OUTSIDE, HOST);
    }
    assert_eq!(g.member(OUTSIDE).standing().boots, boots);
}

/// Without a session the device tries again, more and more seldom.
#[test]
fn a_key_that_refuses_the_announcement_is_asked_more_and_more_seldom() {
    let mut g = Group::with(&[HOST, OUTSIDE]);
    g.pass(HOUR - 5 * MINUTE);
    *g.element.lock().unwrap() = Says::No;
    g.pass(3 * HOUR);
    let asked = g.log(OUTSIDE).matches("CPB_STATUS_SIGNATURE_CANCELLED").count();
    assert!((15..25).contains(&asked), "asked {asked} times: {}", g.log(OUTSIDE));
    *g.element.lock().unwrap() = Says::Yes;
    g.pass(11 * MINUTE);
    reaches(&mut g, HOST, OUTSIDE);
}

/// The person confirms a signature long after the session it was for.
#[test]
fn a_signature_that_comes_too_late_does_no_harm() {
    let mut g = Group::with(&[HOST, OUTSIDE]);
    *g.element.lock().unwrap() = Says::Nothing;
    g.start(ONE).unwrap();
    g.pass(2 * HOUR);
    *g.element.lock().unwrap() = Says::Yes;
    g.pass(5 * MINUTE);
    assert!(g.log(OUTSIDE).contains("came too late"), "{}", g.log(OUTSIDE));
    reaches(&mut g, ONE, OUTSIDE);
}

/// The device key refused and signs again, and the group is over for the
/// device before its new session.
#[test]
fn a_device_of_a_closed_group_begins_no_session_again() {
    let mut g = Group::with(&[HOST, OUTSIDE]);
    *g.element.lock().unwrap() = Says::No;
    g.start(ONE).unwrap();
    g.pass(10_000);
    let closure = g.closure();
    g.give(OUTSIDE, &closure);
    *g.element.lock().unwrap() = Says::Again;
    g.pass(2 * MINUTE);
    assert_eq!(g.member(OUTSIDE).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)));
}

/// The host has no way for it, but tells it so.
#[test]
fn a_device_that_slept_through_80_owner_keys_hears_of_it() {
    for (keys, waiting) in [(80, Waiting::Behind), (81, Waiting::Host)] {
        let mut g = Group::with(&[HOST, ONE]);
        g.stop(ONE);
        g.change_owner_key(keys);
        g.start(HOST).unwrap();
        g.start(ONE).unwrap();
        g.pass(MINUTE);
        assert_eq!(g.member(ONE).waiting(), Some(waiting), "{keys} keys");
    }
}

/// Two devices that cannot have a session say so a few times and then rarely: no
/// traffic every minute for good. When their connection begins anew they say it at once.
#[test]
fn devices_that_cannot_follow_each_other_grow_quiet() {
    for keys in [80, 81] {
        let mut g = Group::with(&[HOST, ONE]);
        // Each new session begins from the start: they last a day.
        g.stop(HOST);
        g.owner(Change::Sessions(24 * 3_600)).unwrap();
        g.start(HOST).unwrap();
        g.pass(MINUTE);
        g.stop(ONE);
        g.change_owner_key(keys);
        g.start(HOST).unwrap();
        g.start(ONE).unwrap();
        g.pass(60 * MINUTE);
        let before = g.net.sent();
        g.pass(10 * 60 * MINUTE);
        let sent = g.net.sent() - before;
        assert!(sent <= 10 * 2 * 8, "{sent} messages in ten hours, {keys} keys");
        g.net.breaks(g.ids[HOST], g.ids[ONE]);
        let before = g.net.sent();
        g.pass(MINUTE);
        assert!(g.net.sent() > before, "{keys} keys");
    }
}

/// A device that was removed, and one of a closed group, start and say so.
#[test]
fn a_device_whose_group_is_over_starts_and_says_why() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.stop(HOST);
    g.stop(TWO);
    g.owner(Change::Keys(EPOCH + 1)).unwrap();
    let one = g.ids[ONE];
    g.owner(Change::Remove(one)).unwrap();
    g.start(HOST).unwrap();
    g.pass(MINUTE);
    let closure = g.closure();
    g.start(TWO).unwrap();
    g.give(TWO, &closure);
    g.pass(MINUTE);
    for (d, why) in [(ONE, StopReason::Removed), (TWO, StopReason::GroupClosed)] {
        assert_eq!(g.member(d).waiting(), Some(Waiting::Stopped(why)), "{}", g.log(d));
        g.start(d).unwrap();
        g.settle();
        assert_eq!(g.member(d).waiting(), Some(Waiting::Stopped(why)), "after a start: {}", g.log(d));
    }
}

/// The host changed too many keys while the device was in its session.
#[test]
fn a_device_left_behind_in_its_session_says_so_at_once() {
    let mut g = Group::with(&[HOST, ONE]);
    g.net.part(g.ids[HOST], g.ids[ONE], true);
    g.change_owner_key(20);
    g.start(HOST).unwrap();
    g.net.part(g.ids[HOST], g.ids[ONE], false);
    g.pass(MINUTE);
    assert_eq!(g.member(ONE).waiting(), Some(Waiting::Behind), "{}", g.log(ONE));
}

/// The host could not write down that a device has the local secret, and
/// before it tries again another device takes the secret.
#[test]
fn a_host_with_a_full_disk_waits_before_it_tries_again() {
    let mut g = Group::with(&[HOST, ONE]);
    g.records[HOST].fail(Some(28));
    g.pass(15_000);
    g.start(TWO).unwrap();
    // Group::pass fails when a device asks for the time that is.
    g.pass(5 * MINUTE);
    g.records[HOST].fail(None);
    reaches(&mut g, HOST, TWO);
}

/// The host starts again in a new epoch, and everything it says of it is
/// lost, while its path never goes away for the device.
#[test]
fn a_device_hears_of_a_new_epoch_whose_first_messages_were_lost() {
    let mut g = Group::with(&[HOST, ONE]);
    g.stop(HOST);
    g.owner(Change::Keys(EPOCH + 1)).unwrap();
    g.start(HOST).unwrap();
    g.net.lose(8);
    g.settle();
    g.pass(5 * MINUTE);
    assert_eq!(g.member(ONE).standing().group.0, EPOCH + 1, "{}", g.log(ONE));
    reaches(&mut g, HOST, ONE);
}

/// A device that turned its exchange off gets no newer copy, and the one
/// that was on its way to it is over.
#[test]
fn a_copy_whose_place_is_taken_is_not_due_any_more() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.net.hold();
    g.copy(ONE, "the first");
    // It is lost on its way to the other device.
    assert!(!taken(&mut g, ONE, TWO).is_empty());
    g.net.release(true);
    let now = g.now;
    g.member(TWO).turn(now, Some(Off::default())).unwrap();
    g.settle();
    g.copy(ONE, "the second");
    // Group::pass fails when a device asks for the time that is.
    g.pass(10 * MINUTE);
    assert_eq!(g.shown(TWO), None);
}

/// The host does not get "I have everything" from a device whose certificate
/// was lost: it repeats it.
#[test]
fn a_lost_certificate_comes_again() {
    for lost in 0..12 {
        let mut g = Group::with(&[HOST, ONE]);
        g.net.hold();
        g.start(TWO).unwrap();
        // One message of the host is lost, wherever it stands.
        let mut seen = 0;
        for _ in 0..40 {
            let now = g.now;
            for d in [HOST, ONE, TWO] {
                g.member(d).drive(now).unwrap();
            }
            for m in g.net.take_held() {
                if (m.from, m.to) == (g.ids[HOST], g.ids[TWO]) {
                    seen += 1;
                    if seen == lost + 1 {
                        continue;
                    }
                }
                g.net.deliver(&m);
            }
        }
        g.net.release(false);
        g.pass(2 * MINUTE);
        assert_eq!(g.member(TWO).waiting(), None, "message {lost} lost: {}", g.log(TWO));
    }
}

/// A device whose disk kept nothing of its last copy takes its place in the
/// order again after a start: what it copies then is the newest everywhere.
#[test]
fn a_copy_that_was_not_noted_does_no_harm_after_a_start() {
    let mut g = Group::with(&[HOST, ONE]);
    g.records[ONE].fail(Some(28));
    let now = g.now;
    g.member(ONE).copy(now, group::plain("not written")).unwrap();
    g.settle();
    assert_eq!(g.shown(HOST).as_deref(), Some("not written"));
    g.records[ONE].fail(None);
    g.now += 1_000;
    g.start(ONE).unwrap();
    g.settle();
    reaches(&mut g, ONE, HOST);
    reaches(&mut g, HOST, ONE);
}

/// The host says of itself that the owner key is a later one, while the device
/// holds a session with it: the device asks it how the group is. Whose the
/// discarded message was, the bus says in its record of it, also in the release
/// mode, where the text for a person is without the cause.
#[test]
fn a_device_asks_a_host_that_says_of_a_later_owner_key() {
    let mut changed = Group::with(&[ONE]);
    changed.owner(Change::Keys(EPOCH + 1)).unwrap();
    changed.net.hold();
    changed.start(HOST).unwrap();
    let later = taken(&mut changed, HOST, ONE);
    assert!(!later.is_empty());

    let mut g = Group::with(&[HOST, ONE]);
    g.pass(MINUTE);
    g.net.hold();
    assert!(taken(&mut g, ONE, HOST).is_empty());
    for m in &later {
        g.net.deliver(m);
    }
    assert!(!taken(&mut g, ONE, HOST).is_empty(), "{}", g.log(ONE));
    assert!(g.log(ONE).contains("CPB_CHECK_EPOCH"), "{}", g.log(ONE));
    g.net.release(true);
    g.pass(MINUTE);
    reaches(&mut g, HOST, ONE);
    reaches(&mut g, ONE, HOST);
}

/// Somebody sends the host an old announcement of a device, and it answers
/// with the later one it holds, which the device made for it. The answer of
/// the host that is kept to be repeated stays.
#[test]
fn an_announcement_sent_back_takes_no_place_of_an_answer() {
    let mut g = Group::with(&[HOST, ONE]);
    g.stop(TWO);
    g.net.hold();
    g.start(TWO).unwrap();
    let old = taken(&mut g, TWO, HOST);
    g.start(TWO).unwrap();
    // The host hears of the new session only by the answer to its own.
    taken(&mut g, TWO, HOST);
    g.now += MINUTE;
    for m in taken(&mut g, HOST, TWO) {
        g.net.deliver(&m);
    }
    for m in taken(&mut g, TWO, HOST) {
        g.net.deliver(&m);
    }
    // What the host answers is lost.
    taken(&mut g, HOST, TWO);
    for m in &old {
        g.net.deliver(m);
    }
    assert_eq!(taken(&mut g, HOST, TWO).len(), 1, "the later announcement of the device");
    g.net.release(true);
    g.pass(3 * MINUTE);
    assert_eq!(g.member(TWO).waiting(), None, "{}", g.log(TWO));
}

/// The closure and the first answer of the host are lost on their way, and
/// the owner changed the key many times while a device slept: the host
/// brings it all.
#[test]
fn the_host_of_a_closed_group_repeats_that_it_is_closed() {
    for keys in [0, 16] {
        let mut g = Group::with(&[HOST, ONE]);
        g.stop(ONE);
        g.change_owner_key(keys);
        g.start(HOST).unwrap();
        let closure = g.closure_in(EPOCH + keys);
        g.start(ONE).unwrap();
        g.give(HOST, &closure);
        g.net.lose(usize::MAX);
        g.pass(3 * MINUTE);
        g.net.lose(0);
        g.pass(5 * MINUTE);
        let closed = Some(Waiting::Stopped(StopReason::GroupClosed));
        assert_eq!(g.member(ONE).waiting(), closed, "after {keys} keys: {}", g.log(ONE));
    }
}

/// The group changes while the answer of a device to the host is lost: the
/// device still repeats it.
#[test]
fn an_answer_to_the_host_is_repeated_after_the_group_changed() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.stop(HOST);
    g.owner(Change::Keys(EPOCH + 1)).unwrap();
    g.start(HOST).unwrap();
    g.pass(MINUTE);
    g.stop(HOST);
    let two = g.ids[TWO];
    g.owner(Change::Remove(two)).unwrap();
    g.start(HOST).unwrap();
    // The answer of the device to the new session of the host is lost, and
    // the new state of the group comes.
    g.net.hold();
    let hello = taken(&mut g, HOST, ONE);
    for m in &hello {
        g.net.deliver(m);
    }
    let host = g.ids[HOST];
    // The device says it once more before that state comes.
    for _ in 0..20 {
        g.now += 5_000;
        let now = g.now;
        for d in [HOST, ONE] {
            g.member(d).drive(now).unwrap();
        }
        for m in g.net.take_held() {
            // An answer: an announcement with a line for one device.
            let answer = m.to == host && m.bytes[2] == 24 && m.bytes.len() > 7_000;
            if !answer {
                g.net.deliver(&m);
            }
        }
    }
    g.net.release(false);
    g.pass(5 * MINUTE);
    assert_eq!(g.member(ONE).waiting(), None, "{}", g.log(ONE));
    reaches(&mut g, ONE, HOST);
}

/// What a device said before it turned its exchange on comes after what it
/// said since.
#[test]
fn an_old_word_that_comes_late_does_not_turn_the_exchange_off() {
    let mut g = Group::with(&[HOST, ONE]);
    g.net.hold();
    let now = g.now;
    g.member(ONE).turn(now, Some(Off::default())).unwrap();
    let old = taken(&mut g, ONE, HOST);
    assert!(!old.is_empty());
    g.net.release(true);
    g.member(ONE).turn(now, None).unwrap();
    g.settle();
    for m in &old {
        g.net.deliver(m);
    }
    g.settle();
    reaches(&mut g, HOST, ONE);
}

/// A device is removed, or its group is closed, and the one record of it is
/// not written. The device takes the same message again, also when nobody says it
/// once more.
#[test]
fn a_device_learns_that_the_group_is_over_when_the_record_of_it_fails_once() {
    for (device, over) in [(ONE, StopReason::Removed), (HOST, StopReason::GroupClosed)] {
        let mut g = Group::with(&[HOST, ONE, TWO]);
        if over == StopReason::Removed {
            // The bus approves nothing before the first change of the key.
            g.change_owner_key(1);
            g.start(HOST).unwrap();
            g.pass(MINUTE);
            g.stop(HOST);
            let id = g.ids[ONE];
            g.owner(Change::Remove(id)).unwrap();
            g.records[device].slip(0, 5);
            g.start(HOST).unwrap();
        } else {
            let closure = g.closure();
            g.records[device].slip(0, 5);
            let e = g.close(&closure).unwrap_err();
            assert!(matches!(&e, Error::Unfinished(e) if matches!(**e, Error::Record { .. })), "{e:?}");
        }
        for _ in 0..100 {
            if g.records[device].slips() {
                g.pass(100);
            }
        }
        assert!(!g.records[device].slips(), "{over:?}: a record failed");
        if over == StopReason::Removed {
            let host = g.ids[HOST];
            g.net.set(host, false);
        }
        assert_ne!(g.member(device).waiting(), Some(Waiting::Stopped(over)));
        g.pass(MINUTE);
        assert_eq!(g.member(device).waiting(), Some(Waiting::Stopped(over)), "{}", g.log(device));
        if over == StopReason::GroupClosed {
            assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(over)), "{}", g.log(TWO));
        }
    }
}

/// The disk of a device is full while the group changes and while the device
/// is removed. Every message of another device, which did not hear of the removal
/// yet, gives the change anew; the removal stays to be written all the same.
#[test]
fn a_device_learns_that_it_was_removed_while_its_disk_was_full() {
    let mut g = managed(&[ONE, TWO, OUTSIDE]);
    g.records[ONE].fail(Some(28));
    g.stop(HOST);
    g.owner(Change::Sessions(86_400)).unwrap();
    g.start(HOST).unwrap();
    g.pass(1_000);
    for d in [TWO, OUTSIDE] {
        g.net.part(g.ids[HOST], g.ids[d], true);
    }
    g.remove(ONE).unwrap();
    // The other devices do not know of it. They give this device the change before,
    // which it cannot write either.
    for _ in 0..25 {
        g.pass(2_000);
        g.start(TWO).unwrap();
        g.start(OUTSIDE).unwrap();
    }
    assert_ne!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::Removed)));
    g.records[ONE].fail(None);
    g.pass(MINUTE);
    assert_eq!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{}", g.log(ONE));
}

/// A record fails while the host removes a device, and one more when the person
/// asks for it again. Once the device is out, no answer says that it is not.
#[test]
fn a_device_that_is_out_is_not_said_to_be_in() {
    let mut again = 0;
    for first in 0..12 {
        for second in 0..8 {
            let mut g = managed(&[ONE, TWO]);
            g.records[HOST].slip(first, 5);
            if g.remove(ONE).is_ok() {
                assert!(!g.listed(ONE));
                break;
            }
            again += 1;
            g.records[HOST].slip(second, 5);
            let (answer, listed) = (g.remove(ONE), g.listed(ONE));
            let unknown = |e: &Error| matches!(e, Error::Rule { code: "devices/unknown", .. });
            assert!(
                listed || answer.is_ok() || answer.as_ref().is_err_and(unknown),
                "write {first}, then {second}: {answer:?}"
            );
            assert!(!listed || answer.is_err(), "write {first}, then {second}");
        }
    }
    assert!(again > 0);
}

/// A change waits for its records when the person closes the group: it is
/// finished first, as the bus takes no closure before that.
#[test]
fn a_group_closes_while_a_change_waits_for_its_records() {
    let mut waited = 0;
    for write in 0..12 {
        let mut g = managed(&[ONE, TWO]);
        let closure = g.closure_in(EPOCH + 1);
        g.records[HOST].slip(write, 5);
        waited += usize::from(matches!(g.remove(ONE), Err(Error::Unfinished(_))));
        // The record that fails may be that of the closure itself.
        let closed = g.close(&closure);
        assert!(matches!(closed, Ok(()) | Err(Error::Unfinished(_))), "write {write}: {closed:?}");
        g.pass(MINUTE);
        assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)), "write {write}");
    }
    assert!(waited > 0);
}

/// The disk stays full while a change waits for its records: the person who closes
/// the group hears of the disk, and not that the bus takes no closure now.
#[test]
fn a_group_that_cannot_close_says_what_the_change_before_waits_for() {
    let mut g = managed(&[ONE, TWO]);
    let closure = g.closure_in(EPOCH + 1);
    // The group copy and the change are on the disk, the new group state is not: the bus
    // takes no closure before it is.
    unfinished(&mut g, ONE, 3);
    g.records[HOST].fail(Some(28));
    assert_eq!(g.close(&closure).unwrap_err().code(), "records/full");
    g.records[HOST].fail(None);
    g.close(&closure).unwrap();
    g.pass(MINUTE);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)), "{}", g.log(TWO));
}

/// The host tries a full disk more and more seldom. Once the disk took a record, the
/// next one that fails is tried again within a minute.
#[test]
fn a_disk_that_works_again_is_tried_soon() {
    let mut g = managed(&[ONE, TWO]);
    unfinished(&mut g, ONE, 1);
    g.records[HOST].fail(Some(28));
    g.pass(2 * HOUR);
    assert!(g.listed(ONE));
    g.records[HOST].fail(None);
    g.pass(11 * MINUTE);
    assert!(!g.listed(ONE), "{}", g.log(HOST));
    unfinished(&mut g, TWO, 1);
    g.pass(MINUTE + 1_000);
    assert!(!g.listed(TWO), "{}", g.log(HOST));
}

/// Removes `device` while one record of the change fails, after `written` more of them:
/// the change waits for it.
fn unfinished(g: &mut Group, device: usize, written: usize) {
    g.records[HOST].slip(written, 28);
    assert_eq!(g.remove(device).unwrap_err().code(), "group/unfinished");
}

/// A removed device that did not hear of it is connected again: what is copied
/// after the removal is not even tried with it.
#[test]
fn nothing_is_given_to_a_removed_device_that_does_not_know() {
    let mut g = managed(&[ONE, TWO]);
    g.net.hold();
    g.remove(ONE).unwrap();
    for n in 0..40 {
        g.copy(HOST, &format!("text {n}"));
        g.pass(1_000);
        let removed = g.ids[ONE];
        // The line of the host that says so is lost each time.
        let told = |m: &Flying| m.to == removed && m.bytes.get(2) == Some(&MessageKind::HostLine.value());
        g.net.take_held().iter().filter(|m| !told(m)).for_each(|m| g.net.deliver(m));
    }
    assert_ne!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::Removed)));
    g.pass(1_000);
    assert_ne!(g.shown(ONE).as_deref(), Some("text 39"));
    assert_eq!(g.shown(TWO).as_deref(), Some("text 39"));
    assert!(!g.log(HOST).contains("NO_PEER_SESSION"), "{}", g.log(HOST));
}

/// A removed device that missed the answer of the host is told again in its next
/// session, while the host is still in the session in which it answered.
#[test]
fn a_removed_device_is_told_again_in_its_next_session() {
    let removed = Some(Waiting::Stopped(StopReason::Removed));
    let mut g = managed(&[ONE, TWO]);
    g.net.hold();
    g.remove(ONE).unwrap();
    let (one, mut lost) = (g.ids[ONE], 0);
    for _ in 0..10 {
        g.pass(1_000);
        for m in g.net.take_held() {
            // The line of the host that says so.
            if m.to == one && m.bytes.get(2) == Some(&MessageKind::HostLine.value()) {
                lost += 1;
            } else {
                g.net.deliver(&m);
            }
        }
    }
    assert!(lost > 1, "it goes again: {}", g.log(HOST));
    assert_ne!(g.member(ONE).waiting(), removed, "it cannot know yet");
    let boots = g.member(HOST).standing().boots;
    g.start(ONE).unwrap();
    g.net.release(true);
    g.pass(MINUTE);
    assert_eq!(g.member(ONE).waiting(), removed, "{}", g.log(HOST));
    assert_eq!(g.member(HOST).standing().boots, boots, "the host began no other session");
}

/// The host closes the group with the closure that was signed before: those
/// that hear it are out of the group, one that was off when it is on again,
/// and the host stays to tell it, also after a restart.
#[test]
fn the_host_closes_the_group() {
    let closed = Some(Waiting::Stopped(StopReason::GroupClosed));
    let mut g = managed(&[ONE]);
    let (older, closure) = (g.closure(), g.closure_in(EPOCH + 1));
    let now = g.now;
    assert_eq!(g.member(ONE).close(now, &closure).unwrap_err().code(), "rights/not_root");
    let kept = g.records[HOST].load().unwrap();
    for wrong in [&older[..], &closure[..closure.len() - 1], &[]] {
        assert_eq!(g.close(wrong).unwrap_err().code(), "bus/discarded");
    }
    assert_eq!(g.records[HOST].load().unwrap(), kept);
    reaches(&mut g, HOST, ONE);

    g.close(&closure).unwrap();
    g.pass(1_000);
    assert_eq!((g.member(HOST).waiting(), g.member(ONE).waiting()), (closed, closed));
    assert_eq!(g.member(HOST).standing().role, Role::HostAfterClosure);
    g.close(&closure).unwrap();
    assert_eq!(g.remove(ONE).unwrap_err().code(), "group/closed");
    g.start(HOST).unwrap();
    g.start(TWO).unwrap();
    g.pass(MINUTE);
    assert_eq!((g.member(HOST).waiting(), g.member(TWO).waiting()), (closed, closed), "{}", g.log(TWO));
}

/// A group closes while nobody else is there: the app hears at once that its devices
/// are to be looked at again.
#[test]
fn an_app_hears_that_its_group_closed() {
    let mut g = managed(&[]);
    let closure = g.closure_in(EPOCH + 1);
    g.events[HOST].clear();
    g.close(&closure).unwrap();
    g.settle();
    for event in [Event::Standing, Event::Devices] {
        assert!(g.events[HOST].contains(&event), "{:?}", g.events[HOST]);
    }
}

/// The power goes at the record of the closure: the group is closed or as it
/// was, and the person closes it again.
#[test]
fn a_closure_cut_short_is_made_again() {
    for kept in [false, true] {
        let mut g = managed(&[ONE]);
        let closure = g.closure_in(EPOCH + 1);
        g.records[HOST].cut(0, kept, || {});
        assert_eq!(g.close(&closure).unwrap_err().code(), "group/unfinished");
        assert!(g.records[HOST].dark());
        g.stop(HOST);
        g.records[HOST].light();
        g.start(HOST).unwrap();
        g.pass(1_000);
        let role = g.member(HOST).standing().role;
        assert_eq!(role, if kept { Role::HostAfterClosure } else { Role::Host });
        g.close(&closure).unwrap();
        g.pass(MINUTE);
        assert_eq!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)), "{}", g.log(ONE));
    }
}

/// Any one record that is not written while the group changes leaves a
/// device behind for minutes at most.
#[test]
fn a_change_of_the_group_survives_any_record_that_fails_once() {
    for device in [HOST, ONE] {
        for after in 0.. {
            let mut g = Group::with(&[HOST, ONE, TWO]);
            g.change_owner_key(1);
            g.start(HOST).unwrap();
            g.pass(MINUTE);
            g.stop(HOST);
            let id = g.ids[TWO];
            g.owner(Change::Remove(id)).unwrap();
            g.records[device].slip(after, 5);
            if g.start(HOST).is_err() {
                // It says so, and the next start goes on.
                g.start(HOST).unwrap();
            }
            g.pass(3 * MINUTE);
            if g.records[device].slips() {
                assert!(after > 3, "the change writes records");
                break;
            }
            assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "record {after}");
            reaches(&mut g, HOST, ONE);
            reaches(&mut g, ONE, HOST);
        }
    }
}

/// A device says that its group is over only once the record of it is read
/// back from the disk, and once in each run: what it keeps of the group may
/// go then. The host of a closed group never says it.
#[test]
fn the_group_is_over_once_the_record_of_it_is_read_back() {
    let over = |g: &mut Group, d: usize| -> Vec<Event> {
        let events = std::mem::take(&mut g.events[d]);
        events.into_iter().filter(|e| matches!(e, Event::Over(_) | Event::Problem(_))).collect()
    };
    let closed = RecordName::Bus { kind: RecordKind::GroupClosure.value(), index: 0 };
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.records[TWO].lose(Some(closed));
    let closure = g.closure();
    g.give(HOST, &closure);
    g.pass(10_000);
    assert_eq!(over(&mut g, ONE), [Event::Over(StopReason::GroupClosed)]);
    assert_eq!(over(&mut g, HOST), []);
    let lost = Error::Record { name: closed, error: RecordError { code: 0, doing: "read back" } };
    assert_eq!(over(&mut g, TWO), [Event::Problem(lost)]);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)));
    // The record is there after all, as on a disk that answers again.
    let there = g.records[ONE].load().unwrap().into_iter().find(|(n, _)| *n == closed).unwrap().1;
    g.records[TWO].lose(None);
    g.records[TWO].write(closed, false, &there).unwrap();
    g.pass(2 * MINUTE);
    assert_eq!(over(&mut g, TWO), [Event::Over(StopReason::GroupClosed)]);
    assert_eq!(over(&mut g, ONE), [], "once");
    // The power went before the device erased the group.
    for d in [HOST, ONE] {
        g.start(d).unwrap();
        g.settle();
    }
    assert_eq!(over(&mut g, ONE), [Event::Over(StopReason::GroupClosed)]);
    assert_eq!(over(&mut g, HOST), []);
}

/// The group with `devices` on, in an epoch whose key the test has.
fn managed(devices: &[usize]) -> Group<'static> {
    let mut g = Group::with(devices);
    g.change_owner_key(1);
    g.start(HOST).unwrap();
    g.pass(MINUTE);
    g
}

/// A text is copied while the group changes: some devices have the new group
/// already and others do not, whom the bus lets hear nothing of each other for
/// that moment. The text goes once: who hears it then has it, the person hears
/// that somebody has it only when that is so, and the next one reaches everybody.
#[test]
fn a_copy_made_while_the_group_changes_goes_once() {
    for step in 0..12 {
        let mut g = managed(&[HOST, ONE, TWO]);
        g.remove(OUTSIDE).unwrap();
        let now = g.now;
        for d in [HOST, ONE, TWO].into_iter().cycle().take(step) {
            g.member(d).drive(now).unwrap();
        }
        let id = g.copy(ONE, "meanwhile");
        g.pass(30_000);
        let has = [HOST, TWO].map(|d| g.shown(d).is_some());
        let of = |e: &Event| if let Event::Sent { id, reached } = e { Some((*id, *reached)) } else { None };
        let sent: Vec<_> = g.events[ONE].iter().filter_map(of).collect();
        let [(of, reached)] = sent[..] else { panic!("after {step}: {sent:?}") };
        // An answer that crosses the change is lost.
        assert!(of == id && (has.contains(&true) || !reached), "after {step}: {}", g.log(ONE));
        g.copy(ONE, "after it");
        g.pass(3_000);
        for d in [HOST, TWO] {
            assert_eq!(g.shown(d).as_deref(), Some("after it"), "{d} after {step}: {}", g.log(ONE));
        }
    }
}

/// The host removes a device while all are connected: it knows at once, and
/// the others go on.
#[test]
fn a_device_removed_while_it_is_connected_knows_at_once() {
    let mut g = managed(&[HOST, ONE, TWO]);
    g.remove(ONE).unwrap();
    g.settle();
    assert_eq!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{}", g.log(ONE));
    assert!(!g.listed(ONE));
    assert_eq!(g.remove(ONE).unwrap_err().code(), "devices/unknown", "twice");
    reaches(&mut g, HOST, TWO);
    reaches(&mut g, TWO, HOST);
    g.start(HOST).unwrap();
    g.pass(MINUTE);
    assert!(!g.listed(ONE));
    reaches(&mut g, HOST, TWO);
}

/// A device was lost, and the host started since: it is on the list of the
/// host all the same, by its name, and the person removes it.
#[test]
fn a_lost_device_the_host_did_not_meet_is_listed_and_removed() {
    let mut g = managed(&[HOST, ONE]);
    let names = |g: &mut Group| {
        let devices = g.member(HOST).devices();
        devices.into_iter().map(|d| (d.peer.id, d.peer.name)).collect::<std::collections::BTreeMap<_, _>>()
    };
    let met = names(&mut g);
    g.stop(ONE);
    g.start(HOST).unwrap();
    g.pass(MINUTE);
    assert_eq!(names(&mut g), met);
    assert_eq!(met.len(), 3);
    assert!(met.values().all(|name| !name.is_empty()), "{met:?}");
    g.remove(ONE).unwrap();
    assert!(!g.listed(ONE));
    g.start(ONE).unwrap();
    g.pass(MINUTE);
    assert_eq!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{}", g.log(ONE));
}

/// Another device is removed while the notice for the first one is under way:
/// the connection it comes over stays.
#[test]
fn two_devices_removed_in_a_row_both_know_at_once() {
    for steps in 0..6 {
        let mut g = managed(&[HOST, ONE, TWO]);
        g.remove(ONE).unwrap();
        let now = g.now;
        for _ in 0..steps {
            for d in [HOST, ONE] {
                g.member(d).drive(now).unwrap();
            }
            g.net.connect_again();
        }
        g.remove(TWO).unwrap();
        g.settle();
        for d in [ONE, TWO] {
            assert_eq!(g.member(d).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{steps}: {}", g.log(d));
        }
    }
}

/// The person confirms nothing: the group stays as it was, on the disk as
/// well, and they may confirm it the next time.
#[test]
fn a_removal_the_owner_key_does_not_sign_changes_nothing() {
    let mut g = managed(&[HOST, ONE]);
    let (kept, refuses) = (g.records[HOST].load().unwrap(), g.hand(true));
    assert_eq!(g.remove_by(refuses, ONE), Err(Error::Unsigned));
    assert_eq!(g.records[HOST].load().unwrap(), kept);
    g.settle();
    assert!(g.listed(ONE));
    reaches(&mut g, HOST, ONE);
    g.remove(ONE).unwrap();
    g.settle();
    assert!(!g.listed(ONE));
}

/// Nobody but the host removes a device, and the host not itself.
#[test]
fn only_the_host_removes_a_device_and_another_one() {
    let mut g = managed(&[HOST, ONE, TWO]);
    assert_eq!(g.remove(HOST).unwrap_err().code(), "devices/unknown");
    let (owner, now, two) = (Box::new(g.hand(false)), g.now, g.ids[TWO]);
    assert_eq!(g.member(ONE).remove(now, owner, &[two]).unwrap_err().code(), "rights/not_root");
    assert!(g.listed(TWO));
}

/// One write of the host fails, each in turn. The answer says how far the
/// removal is, and after the owner signed it is done a minute later, or at
/// once when the person asks for it again.
#[test]
fn a_removal_goes_on_after_any_record_that_was_not_written() {
    for again in [false, true] {
        let mut said = Vec::new();
        for after in 0.. {
            let mut g = managed(&[HOST, ONE, TWO]);
            g.records[HOST].slip(after, 28);
            let answer = g.remove(ONE).map_err(|e| e.code());
            if g.records[HOST].slips() {
                break;
            }
            assert_eq!(g.listed(ONE), answer.is_err(), "{after}: {answer:?}");
            let signed = answer != Err("records/full".into());
            if !signed {
                g.pass(2 * MINUTE);
                assert!(g.listed(ONE), "{after}: no record has what was signed");
            }
            if answer.is_err() && (again || !signed) {
                g.remove(ONE).unwrap();
                assert!(!g.listed(ONE), "{after}: {}", g.log(HOST));
            }
            g.pass(MINUTE + 1_000);
            assert!(!g.listed(ONE), "{after}: {}", g.log(HOST));
            assert_eq!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{after}");
            reaches(&mut g, HOST, TWO);
            reaches(&mut g, TWO, HOST);
            // One that starts needs the certificate of the new group state.
            g.start(TWO).unwrap();
            g.pass(MINUTE);
            assert_eq!(g.member(TWO).waiting(), None, "{after}: {}", g.log(HOST));
            reaches(&mut g, TWO, HOST);
            said.push(answer.map_or_else(|code| code, |()| "removed".into()));
        }
        said.dedup();
        assert_eq!(said, ["records/full", "group/unfinished", "removed"]);
    }
}

/// A write fails in one removal, and one in the next, each in turn: whatever is
/// left of the first, the host never says that it removed a device that is in the group.
#[test]
fn a_removal_after_one_that_was_not_all_written_is_told_as_it_is() {
    let mut said = Vec::new();
    for first in 0.. {
        for second in 0.. {
            let mut g = managed(&[HOST, ONE, TWO]);
            g.records[HOST].slip(first, 28);
            let _ = g.remove(ONE);
            if g.records[HOST].slips() {
                assert!(first > 1);
                said.sort_unstable();
                said.dedup();
                assert_eq!(said, ["group/unfinished", "records/full", "removed"]);
                return;
            }
            g.records[HOST].slip(second, 28);
            let answer = g.remove(TWO).map_err(|e| e.code());
            let at = format!("{first}, {second}: {answer:?}: {}", g.log(HOST));
            assert_eq!(g.listed(TWO), answer.is_err(), "{at}");
            if g.records[HOST].slips() {
                break;
            }
            g.pass(2 * MINUTE);
            assert_eq!(g.listed(TWO), answer == Err("records/full".into()), "{at}");
            if g.listed(TWO) {
                g.remove(TWO).unwrap();
            }
            assert!(!g.listed(TWO), "{at}");
            said.push(answer.map_or_else(|code| code, |()| "removed".into()));
        }
    }
}

/// The name of a device goes in a packet of its own, and comes again only with the
/// next session. All packets of one length between two devices that meet are lost,
/// each length in turn and that of the names among them: the two exchange in any case,
/// also while the one that is not the host, which has the names itself, knows none.
#[test]
fn devices_exchange_without_the_name_of_each_other() {
    let (mut lengths, mut tried, mut unnamed) = (BTreeSet::from([0]), BTreeSet::new(), 0);
    while let Some(lost) = lengths.difference(&tried).next().copied() {
        tried.insert(lost);
        let mut g = Group::with(&[HOST]);
        g.net.hold();
        g.start(ONE).unwrap();
        for _ in 0..30 {
            g.pass(100);
            for m in g.net.take_held() {
                let packet = MessageKind::of_message(&m.bytes) == Some(MessageKind::Packet);
                lengths.extend(packet.then_some(m.bytes.len()));
                if !packet || m.bytes.len() != lost {
                    g.net.deliver(&m);
                }
            }
        }
        g.net.release(false);
        reaches(&mut g, HOST, ONE);
        reaches(&mut g, ONE, HOST);
        let name = |g: &mut Group, at: usize| g.member(at).devices()[0].peer.name.clone();
        unnamed += usize::from(name(&mut g, ONE).is_empty());
        assert!(!g.log(ONE).contains("means nothing here"), "{}", g.log(ONE));
        g.start(ONE).unwrap();
        g.pass(MINUTE);
        assert!(!name(&mut g, ONE).is_empty(), "length {lost}: {}", g.log(ONE));
    }
    assert!(unnamed > 0, "no name was lost");
}

/// The power of the host goes at each of its records: after its next start
/// the device is in the group as before, or out of it for all.
#[test]
fn a_removal_is_whole_or_not_at_all_after_the_power_went() {
    let mut ends = Vec::new();
    for (after, kept) in (0..20).flat_map(|n| [(n, false), (n, true)]) {
        let mut g = managed(&[HOST, ONE, TWO]);
        g.records[HOST].cut(after, kept, || {});
        let _ = g.remove(ONE);
        if !g.records[HOST].dark() {
            break;
        }
        g.stop(HOST);
        g.records[HOST].light();
        g.start(HOST).unwrap();
        g.pass(2 * MINUTE);
        let left = !g.listed(ONE);
        let waiting = left.then_some(Waiting::Stopped(StopReason::Removed));
        assert_eq!(g.member(ONE).waiting(), waiting, "{after}, {kept}: {}", g.log(ONE));
        reaches(&mut g, HOST, TWO);
        reaches(&mut g, TWO, HOST);
        ends.push(left);
    }
    assert!(ends.is_sorted() && ends.first() == Some(&false) && ends.len() > 6, "{ends:?}");
    // The first record is the settings of the group as they are after it, which
    // alone change nothing.
    assert_eq!(ends.iter().filter(|left| !**left).count(), 3, "only without the record of the approval: {ends:?}");
}

/// One message between the host and the removed device is lost, each in turn: the
/// device hears of its removal at once or some seconds later, and never only in its
/// next session.
#[test]
fn a_removed_device_learns_it_whatever_message_was_lost() {
    for lost in 0.. {
        let mut g = managed(&[HOST, ONE, TWO]);
        // Its session ends some time after the host's.
        g.pass(10 * MINUTE);
        g.start(ONE).unwrap();
        g.pass(MINUTE);
        g.net.hold();
        g.remove(ONE).unwrap();
        let (host, one, mut between) = (g.ids[HOST], g.ids[ONE], 0);
        loop {
            let now = g.now;
            for d in [HOST, ONE, TWO] {
                g.member(d).drive(now).unwrap();
            }
            let sent = g.net.take_held();
            if sent.is_empty() && !g.net.connect_again() {
                break;
            }
            for m in sent {
                let of_both = [(host, one), (one, host)].contains(&(m.from, m.to));
                if !of_both || between != lost {
                    g.net.deliver(&m);
                }
                between += usize::from(of_both);
            }
        }
        g.net.release(true);
        let removed = Some(Waiting::Stopped(StopReason::Removed));
        let at_once = g.member(ONE).waiting() == removed;
        g.pass(MINUTE);
        assert_eq!(g.member(ONE).waiting(), removed, "message {lost}: {}", g.log(ONE));
        reaches(&mut g, HOST, TWO);
        if between <= lost {
            assert!(at_once, "nothing was lost");
            break;
        }
    }
}

/// The host removes a device while that one opens one more connection and has more
/// for the host than a stranger may say. The first of it goes where the removal
/// closes the connection, and any one of the three messages of the notice with it.
#[test]
fn a_device_removed_while_it_connects_learns_it_at_once() {
    let removed = Some(Waiting::Stopped(StopReason::Removed));
    let notice = [MessageKind::KeyNotInGroup, MessageKind::AnnouncementWithState, MessageKind::HostLine];
    for breaks in [None, Some(notice[0]), Some(notice[1]), Some(notice[2])] {
        let mut g = managed(&[HOST, ONE, TWO]);
        g.pass(MINUTE);
        g.net.hold();
        g.remove(ONE).unwrap();
        g.net.take_held();
        g.net.connect_again();
        let (host, one) = (g.ids[HOST], g.ids[ONE]);
        let (mut breaks, mut said, mut late) = (breaks, 0, Vec::new());
        for n in 0..200 {
            // What it copies before it hears anything goes first.
            if n < 12 {
                g.copy(ONE, &format!("text {n}"));
            }
            g.pass(50);
            let mut now = g.net.take_held();
            if n < 12 {
                late.extend(now.extract_if(.., |m| (m.from, m.to) == (host, one)));
            } else {
                now.append(&mut late);
            }
            for m in now {
                said += usize::from((m.from, m.to) == (one, host));
                if breaks.take_if(|k| m.bytes.get(2) == Some(&k.value())).is_some() {
                    g.net.breaks(host, one);
                }
                g.net.deliver(&m);
            }
            g.net.connect_again();
        }
        assert!(said > 8 && breaks.is_none(), "{said}, {breaks:?}");
        assert_eq!(g.member(ONE).waiting(), removed, "{breaks:?}: {}", g.log(ONE));
        g.net.release(false);
        reaches(&mut g, HOST, TWO);
    }
}

/// A device announces one session with two messages: to everybody, and to the host
/// alone. Whichever the host that removed it hears first, also with a byte wrong that
/// it cannot check, and with the answer lost, the other one is answered.
#[test]
fn a_removed_device_learns_it_from_either_of_its_announcements() {
    let removed = Some(Waiting::Stopped(StopReason::Removed));
    for (first, damaged) in [(0, false), (0, true), (1, false), (1, true)] {
        let mut g = managed(&[HOST, ONE, TWO]);
        g.pass(MINUTE);
        let (host, one) = (g.ids[HOST], g.ids[ONE]);
        g.net.hold();
        g.start(ONE).unwrap();
        let mut both: Vec<Flying> = Vec::new();
        for _ in 0..100 {
            g.pass(50);
            for m in g.net.take_held() {
                let new = both.iter().all(|a| a.bytes != m.bytes);
                if (m.from, m.to) == (one, host) && announces(&m.bytes) && new {
                    both.push(m.clone());
                }
                g.net.deliver(&m);
            }
            g.net.connect_again();
        }
        assert_eq!(both.len(), 2, "to everybody and to the host");
        assert!(both.iter().any(|m| m.all) && both.iter().any(|m| !m.all));

        g.remove(ONE).unwrap();
        g.net.take_held();
        g.net.connect_again();
        g.pass(5_000);
        // It is said again over the connection that they have now.
        let line = g.net.take_held().iter().find(|m| (m.from, m.to) == (one, host)).unwrap().line;
        both.iter_mut().for_each(|m| m.line = line);
        let other = both.remove(1 - first);
        let mut heard = both.remove(0);
        if damaged {
            *heard.bytes.last_mut().unwrap() ^= 1;
        }
        let answers = |g: &mut Group, m: &Flying| {
            g.net.deliver(m);
            g.pass(100);
            let of = |m: &Flying| m.to == one && m.bytes[2] == MessageKind::KeyNotInGroup.value();
            g.net.take_held().iter().filter(|m| of(m)).count()
        };
        assert_eq!(answers(&mut g, &heard), 1, "{first}, {damaged}: {}", g.log(HOST));
        g.pass(5_000);
        g.net.take_held();
        assert_eq!(answers(&mut g, &other), 1, "{first}, {damaged}: {}", g.log(HOST));
        g.net.release(false);
        g.pass(2 * MINUTE);
        assert_eq!(g.member(ONE).waiting(), removed, "{first}, {damaged}: {}", g.log(ONE));
        reaches(&mut g, HOST, TWO);
    }
}

/// Two devices meet for the first time. All packets of one are lost, and the other one
/// asks and asks meanwhile. Among them is the name of the sender, which the bus says once
/// in a session. The answers do not take its place among what goes again.
#[test]
fn answers_do_not_push_out_what_the_bus_says_once() {
    let mut g = Group::with(&[HOST, TWO]);
    g.net.hold();
    g.start(ONE).unwrap();
    let mut answers = 0;
    for n in 0..120 {
        g.now += 500;
        let now = g.now;
        if n % 4 == 0 {
            // It says so to the others, and asks what they are.
            let muted = (n % 8 == 0).then_some(Off { until: None, wall: 0, by: None });
            g.member(TWO).mute(now, muted).unwrap();
        }
        for d in [HOST, ONE, TWO] {
            g.member(d).drive(now).unwrap();
        }
        for m in g.net.take_held() {
            let packet = m.bytes.get(2) == Some(&MessageKind::Packet.value());
            if packet && (m.from, m.to) == (g.ids[ONE], g.ids[TWO]) {
                answers += 1;
            } else {
                g.net.deliver(&m);
            }
        }
    }
    assert!(answers > 50, "{answers} packets");
    g.net.release(false);
    g.pass(2 * MINUTE);
    let one = g.ids[ONE];
    let named = g.member(TWO).devices().iter().any(|d| d.peer.id == one && !d.peer.name.is_empty());
    assert!(named, "the name was not said again: {}", g.log(TWO));
    reaches(&mut g, ONE, TWO);
}

/// Each device starts from the records that version 1.0.0-rc.2 of the bus left after some
/// sessions, goes on in its group and exchanges with the others.
#[test]
fn devices_go_on_from_the_records_of_an_earlier_bus() {
    let kept = group::Made::read(include_bytes!("../../testdata/bus/group-of-four-rc2.bin"));
    let mut g = Group::of(kept);
    for d in 0..4 {
        g.start(d).unwrap_or_else(|e| panic!("device {d}: {e}: {}", e.details()));
    }
    g.pass(MINUTE);
    for d in 0..4 {
        let boots = g.member(d).standing().boots;
        assert_eq!((g.member(d).waiting(), boots), (None, 2), "device {d}: {}", g.log(d));
        reaches(&mut g, d, (d + 1) % 4);
    }
}
