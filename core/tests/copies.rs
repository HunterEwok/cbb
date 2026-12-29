// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The phones and computers of the group keep the copy of it, on the real bus
//! (`cbb_core::bus::keeping`). What is done with it is in moving.rs.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use cbb_core::bus::error::Error;
use cbb_core::bus::group_copy::{Edition, Held, Recoveries};
use cbb_core::bus::member::{Event, Waiting};
use cbb_core::bus::owner::SEED;
use cbb_core::bus::records::{RecordName, Records as _};
use cpb::device::names::{RecordKind, StopReason};
use group::{Change, EPOCH, Group, HOST, ONE, OUTSIDE, TWO};

const KEY: [u8; SEED] = [3; SEED];
const ALL: [usize; 4] = [HOST, ONE, TWO, OUTSIDE];
/// Longer than the host waits before it tells a device again.
const LONG: u64 = 11 * 60_000;

/// The group with `devices` on, whose host has a copy of it.
fn group(devices: &[usize]) -> Group<'static> {
    let mut g = Group::new();
    g.change_owner_key(1);
    let copy = g.desk.copies.load().unwrap().pop().unwrap().1;
    g.records[HOST].write(RecordName::GroupCopy, false, &copy).unwrap();
    let first = g.copy_of_host(1, &Recoveries::new(Some(&KEY))).unwrap();
    g.records[HOST].write(RecordName::KeptCopy, false, first.record()).unwrap();
    for d in devices {
        g.start(*d).unwrap();
    }
    g.settle();
    g
}

/// The copy on the disk of a device, which is the one it says it has.
fn copy(g: &mut Group<'_>, device: usize) -> Option<Held> {
    let kept = g.records[device].load().unwrap();
    let held = kept.iter().find(|(n, _)| *n == RecordName::KeptCopy).map(|(_, b)| Held::read(b).unwrap());
    if let Some(m) = &g.members[device] {
        assert_eq!(m.group_copy().map(|h| &**h), held.as_ref(), "{device}");
    }
    held
}

/// Whether the person sees on the host that a device has the present copy; None
/// for one that keeps none.
fn shown(g: &mut Group<'_>, device: usize) -> Option<bool> {
    let id = g.ids[device];
    g.member(HOST).devices().into_iter().find(|d| d.peer.id == id).unwrap().copy
}

/// All of these keep the copy of the group and of its settings as the host has
/// them now, and the person sees so.
fn all_have(g: &mut Group<'_>, devices: &[usize]) -> Held {
    let host = g.member(HOST);
    let ((epoch, state), settings) = (host.standing().group, host.settings().clone());
    let whole = copy(g, HOST).expect("the host has one");
    assert_eq!((whole.edition, &whole.settings), (Edition { epoch, state }, &settings), "{}", g.log(HOST));
    for d in devices.iter().filter(|d| **d != HOST) {
        assert_eq!(copy(g, *d).as_ref(), Some(&whole), "{d}: {}", g.log(*d));
        assert_eq!(shown(g, *d), Some(true), "{d}");
    }
    whole
}

fn lifetimes(g: &mut Group<'_>, ms: u64) {
    g.set_lifetimes(Some(ms), None).unwrap();
}

/// The copy is everywhere a moment after a change, holds the group and its
/// settings as the host has them, and at rest nobody speaks of it.
#[test]
fn every_device_keeps_the_copy_of_now() {
    let mut g = group(&ALL);
    let first = all_have(&mut g, &ALL);
    assert!(first.edition > Edition::default());
    lifetimes(&mut g, 60_000);
    g.settle();
    let second = all_have(&mut g, &ALL);
    assert!(second.edition > first.edition && second.group() != first.group());
    assert_eq!(second.made_ms, 1_893_456_000_000 + g.now);
    assert_eq!(second.recoveries, Recoveries::new(Some(&KEY)));
    let bus = g.records[HOST].load().unwrap().into_iter().find(|(n, _)| *n == RecordName::GroupCopy).unwrap().1;
    assert_eq!(second.group(), &bus[..]);
    g.pass(1_000);
    let sent = g.net.sent();
    g.start(ONE).unwrap();
    g.settle();
    assert!(g.net.sent() > sent);
    assert_eq!(all_have(&mut g, &ALL), second, "nobody makes a new one of the same group");
}

/// Everybody else is off: whatever the group owner signs is in force at once
/// and stays so after a start. The devices hear of it when they are back.
#[test]
fn a_change_waits_for_nobody() {
    let mut g = group(&[HOST]);
    g.remove(TWO).unwrap();
    assert!(!g.listed(TWO));
    lifetimes(&mut g, 60_000);
    g.set_admin(ONE, true).unwrap();
    g.remove(OUTSIDE).unwrap();
    g.settle();
    let made = all_have(&mut g, &[HOST]);
    assert_eq!((shown(&mut g, ONE), g.member(HOST).settings().copy_ms), (Some(false), 60_000));
    g.start(HOST).unwrap();
    g.pass(LONG);
    let one = g.ids[ONE];
    assert!(!g.listed(TWO) && !g.listed(OUTSIDE) && g.member(HOST).settings().is_admin(one));
    g.start(ONE).unwrap();
    g.settle();
    assert_eq!(all_have(&mut g, &[ONE]), made);
    for d in [TWO, OUTSIDE] {
        g.start(d).unwrap();
        g.pass(60_000);
        assert_eq!(g.member(d).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{d}: {}", g.log(d));
    }
}

/// A removed device has no copy of the new group, and the others get it.
#[test]
fn a_removal_makes_a_new_copy() {
    let mut g = group(&ALL);
    let first = all_have(&mut g, &ALL);
    g.remove(TWO).unwrap();
    g.pass(60_000);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::Removed)));
    let second = all_have(&mut g, &[ONE, OUTSIDE]);
    assert!(second.edition.state > first.edition.state);
    assert_eq!(copy(&mut g, TWO), Some(first), "it goes with the other records of the group");
}

/// A device that was off gets the copy of now, and no other, when it meets the
/// host. Until then the person sees that it has an older one.
#[test]
fn a_device_that_was_off_gets_it_when_it_meets_the_host() {
    let mut g = group(&[HOST, ONE]);
    assert_eq!((copy(&mut g, TWO), shown(&mut g, TWO)), (None, Some(false)));
    for ms in [60_000, 120_000, 180_000] {
        lifetimes(&mut g, ms);
        g.pass(1_000);
    }
    g.start(TWO).unwrap();
    g.settle();
    all_have(&mut g, &[ONE, TWO]);
    g.stop(TWO);
    g.pass(60_000);
    assert_eq!(shown(&mut g, TWO), Some(true), "it was there a moment ago");
    lifetimes(&mut g, 60_000);
    g.settle();
    assert_eq!((shown(&mut g, ONE), shown(&mut g, TWO)), (Some(true), Some(false)));
    // The host knows it after its own start as well.
    g.pass(60_000);
    g.stop(ONE);
    g.start(HOST).unwrap();
    g.settle();
    assert_eq!((shown(&mut g, ONE), shown(&mut g, TWO)), (Some(true), Some(false)));
    // Without the host nobody gives it: only the host knows which one is the
    // last.
    g.stop(HOST);
    g.start(ONE).unwrap();
    g.start(OUTSIDE).unwrap();
    g.pass(LONG);
    assert_eq!(copy(&mut g, OUTSIDE), None);
    g.start(HOST).unwrap();
    g.start(TWO).unwrap();
    g.pass(LONG);
    all_have(&mut g, &ALL);
}

/// A watch and a small device keep none.
#[test]
fn a_watch_and_a_small_device_keep_none() {
    for form in ["watch", "board"] {
        let mut g = group(&[HOST, ONE]);
        g.about.form = form.into();
        g.start(TWO).unwrap();
        g.pass(1_000);
        all_have(&mut g, &[ONE]);
        assert_eq!(copy(&mut g, TWO), None, "{form}");
        lifetimes(&mut g, 60_000);
        g.pass(LONG);
        assert_eq!(copy(&mut g, TWO), None, "{form}");
        assert_eq!(g.member(TWO).settings().copy_ms, 60_000);
    }
}

/// The person takes a device off those that keep a copy: it erases its own, also
/// when it was off. Let again, it gets the present one.
#[test]
fn a_device_keeps_a_copy_as_long_as_the_person_lets_it() {
    for on in [true, false] {
        let mut g = group(&ALL);
        all_have(&mut g, &ALL);
        if !on {
            g.stop(TWO);
        }
        g.set_copy(TWO, false).unwrap();
        g.settle();
        assert_eq!(shown(&mut g, TWO), None);
        g.start(TWO).unwrap();
        g.pass(1_000);
        assert_eq!(copy(&mut g, TWO), None, "{}", g.log(TWO));
        lifetimes(&mut g, 60_000);
        g.pass(LONG);
        assert_eq!((copy(&mut g, TWO), shown(&mut g, TWO)), (None, None));
        all_have(&mut g, &[ONE, OUTSIDE]);
        g.set_copy(TWO, true).unwrap();
        g.settle();
        all_have(&mut g, &ALL);
    }
}

/// The erasing fails once: the device tries it again, and says that it has a copy
/// no longer than that.
#[test]
fn a_copy_that_cannot_be_erased_goes_later() {
    let mut g = group(&ALL);
    g.set_copy(TWO, false).unwrap();
    g.records[TWO].fail(Some(28));
    g.settle();
    assert!(copy(&mut g, TWO).is_some());
    g.records[TWO].fail(None);
    g.pass(LONG);
    assert_eq!(copy(&mut g, TWO), None, "{}", g.log(TWO));
}

/// The disk fails at any write of a change, on the host or on a member: the
/// copy comes later, and until then the old one is there.
#[test]
fn a_copy_that_cannot_be_written_comes_later() {
    let mut met = 0;
    for device in [HOST, ONE] {
        for after in 0..12 {
            let mut g = group(&ALL);
            let first = all_have(&mut g, &ALL);
            g.records[device].slip(after, 28);
            if g.set_lifetimes(Some(60_000), None).is_err() {
                continue;
            }
            g.settle();
            let late = copy(&mut g, device).unwrap();
            if late == first {
                met += 1;
            }
            g.pass(LONG);
            let second = all_have(&mut g, &ALL);
            assert!(second.edition > first.edition);
        }
    }
    assert!(met >= 2, "the write of the copy failed {met} times");
}

/// The write of a change fails on the host after the owner approved it, before the
/// bus's copy of it is on the disk or behind that: nobody knows then of which state
/// that copy is. The host keeps the one it has, and rests until the change is in
/// force.
#[test]
fn a_copy_of_the_state_before_is_waited_out() {
    let mut met = [0; 2];
    for after in 0.. {
        let mut g = group(&ALL);
        let first = all_have(&mut g, &ALL);
        let bus = |g: &Group<'_>| g.records[HOST].get(RecordName::GroupCopy).unwrap();
        let before = bus(&g);
        g.records[HOST].slip(after, 28);
        let _ = g.set_lifetimes(Some(60_000), None);
        g.settle();
        if g.records[HOST].slips() {
            break;
        }
        let waits = RecordName::Bus { kind: RecordKind::ApprovedChange.value(), index: 0 };
        if g.records[HOST].get(waits).is_none() {
            continue;
        }
        met[usize::from(bus(&g) != before)] += 1;
        // It fails where a device wants to be looked at without end.
        g.pass(1_000);
        let now = g.now;
        assert!(g.member(HOST).drive(now).unwrap().is_none_or(|due| due > now), "{after}: {}", g.log(HOST));
        assert_eq!(copy(&mut g, HOST).as_ref(), Some(&first), "{after}: {}", g.log(HOST));
        g.pass(LONG);
        assert!(all_have(&mut g, &ALL).edition > first.edition, "{after}: {}", g.log(HOST));
    }
    assert!(met.iter().all(|n| *n > 0), "{met:?}");
}

/// The same settings are signed with another state of the group: the copy of
/// the state before is none of now, and the host takes the new one.
#[test]
fn a_new_state_with_the_settings_of_before_gets_its_copy() {
    let mut g = group(&ALL);
    let first = all_have(&mut g, &ALL);
    g.stop(HOST);
    assert_eq!(g.owner(Change::Sessions(80_000)), Ok(true));
    let made = g.desk.copies.load().unwrap().pop().unwrap().1;
    g.records[HOST].write(RecordName::GroupCopy, false, &made).unwrap();
    g.start(HOST).unwrap();
    g.settle();
    let second = all_have(&mut g, &ALL);
    assert_eq!((second.group(), &second.settings), (&made[..], &first.settings));
    assert!(second.edition > first.edition);
}

/// The write failed, and then the person closes the group: there is nothing to
/// keep any more, and the host comes to rest.
#[test]
fn a_copy_of_a_closed_group_is_not_written_again() {
    let mut met = 0;
    for after in 0..12 {
        let mut g = group(&ALL);
        let first = all_have(&mut g, &ALL);
        g.records[HOST].slip(after, 28);
        if g.set_lifetimes(Some(60_000), None).is_err() || copy(&mut g, HOST).as_ref() != Some(&first) {
            continue;
        }
        met += 1;
        let closure = g.closure_in(EPOCH + 1);
        g.close(&closure).unwrap();
        // It fails where a device wants to be looked at without end.
        g.pass(LONG);
        assert_eq!(g.member(HOST).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)));
    }
    assert!(met > 0, "the write of the copy never failed");
}

/// A lost message is said again.
#[test]
fn a_copy_comes_through_a_bad_network() {
    let mut g = group(&ALL);
    for lost in 1..8 {
        g.net.lose(lost);
        lifetimes(&mut g, 60_000 + u64::try_from(lost).unwrap() * 1_000);
        g.pass(LONG);
        all_have(&mut g, &ALL);
    }
}

/// The group changes while the copy of before is on its way.
#[test]
fn the_last_of_many_changes_holds() {
    let mut g = group(&ALL);
    for n in 0..30 {
        lifetimes(&mut g, 60_000 + n * 1_000);
        let now = g.now;
        g.member(HOST).drive(now).unwrap();
        if n % 7 == 0 {
            g.member(ONE).drive(now).unwrap();
        }
    }
    g.pass(LONG);
    let held = all_have(&mut g, &ALL);
    assert_eq!((g.member(ONE).settings().copy_ms, held.settings.copy_ms), (89_000, 89_000));
}

/// Its host asked the group owner to remove `devices`, who signed.
fn removes(g: &mut Group<'_>, devices: &[usize]) -> Result<(), Error> {
    let (owner, now) = (g.hand(false), g.now);
    let devices: Vec<_> = devices.iter().map(|d| g.ids[*d]).collect();
    g.member(HOST).remove(now, Box::new(owner), &devices)
}

/// Two lost devices go in one change, which waits for neither of them.
#[test]
fn several_devices_go_together() {
    let mut g = group(&[HOST, ONE]);
    let before = g.member(HOST).standing().group;
    for wrong in [&[][..], &[TWO, HOST]] {
        assert_eq!(removes(&mut g, wrong).unwrap_err().code(), "devices/unknown");
    }
    removes(&mut g, &[TWO, OUTSIDE, TWO]).unwrap();
    g.pass(1_000);
    assert!(!g.listed(TWO) && !g.listed(OUTSIDE) && g.listed(ONE));
    assert_eq!(g.member(HOST).standing().group, (before.0, before.1 + 1), "one change");
    all_have(&mut g, &[ONE]);
    for d in [TWO, OUTSIDE] {
        g.start(d).unwrap();
        g.pass(60_000);
        assert_eq!(g.member(d).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{d}: {}", g.log(d));
    }
}

/// The disk of the host fails at each write of a change in turn: it is in
/// force in the end or was never signed, and the copy is of the group as it is.
#[test]
fn a_change_with_its_copy_survives_any_record_that_fails_once() {
    let mut said = Vec::new();
    for after in 0.. {
        let mut g = group(&[HOST, ONE]);
        g.records[HOST].slip(after, 28);
        let answer = removes(&mut g, &[TWO]).map_err(|e| e.code());
        g.pass(LONG);
        if g.records[HOST].slips() {
            break;
        }
        if g.listed(TWO) {
            assert_eq!(answer, Err("records/full".into()), "{after}: {}", g.log(HOST));
            removes(&mut g, &[TWO]).unwrap();
            g.pass(LONG);
        }
        assert!(!g.listed(TWO), "{after}: {}", g.log(HOST));
        all_have(&mut g, &[ONE]);
        said.push(answer);
    }
    assert!(said.contains(&Ok(())) && said.iter().any(Result::is_err), "{said:?}");
}

/// The power of the host goes at each write of a change in turn.
#[test]
fn a_change_with_its_copy_is_whole_or_not_at_all_after_the_power_went() {
    let mut ends = [0; 2];
    for (after, kept) in (0..).flat_map(|n| [(n, false), (n, true)]) {
        let mut g = group(&[HOST, ONE]);
        g.records[HOST].cut(after, kept, || {});
        let _ = removes(&mut g, &[TWO]);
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
        g.pass(LONG);
        ends[usize::from(g.listed(TWO))] += 1;
        all_have(&mut g, &[ONE]);
    }
    assert!(ends.iter().all(|n| *n > 0), "{ends:?}");
}

/// After a move the recovery key of before opens the copies of the others until
/// one of them has a copy for the new key.
#[test]
fn the_key_of_before_is_needed_until_another_device_has_the_new_copy() {
    let mut g = group(&[HOST]);
    assert!(g.member(HOST).needs_last_key());
    g.start(HOST).unwrap();
    g.pass(LONG);
    assert!(g.member(HOST).needs_last_key());
    g.events[HOST].clear();
    g.start(ONE).unwrap();
    g.pass(1_000);
    assert!(!g.member(HOST).needs_last_key() && !g.member(ONE).needs_last_key(), "{}", g.log(HOST));
    assert!(g.events[HOST].contains(&Event::Devices));
    // It stays so, whoever is there and whatever changes.
    g.pass(60_000);
    g.stop(ONE);
    lifetimes(&mut g, 60_000);
    g.start(HOST).unwrap();
    g.settle();
    assert!(!g.member(HOST).needs_last_key());

    // The host is alone, or no other device may keep a copy: there is none of
    // before that a device would give.
    for removed in [true, false] {
        let mut g = group(&[HOST]);
        if removed {
            removes(&mut g, &[ONE, TWO, OUTSIDE]).unwrap();
        } else {
            [ONE, TWO, OUTSIDE].into_iter().for_each(|d| g.set_copy(d, false).unwrap());
        }
        g.pass(1_000);
        assert!(!g.member(HOST).needs_last_key(), "{removed}");
    }
}
