// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Every phone and computer of the group keeps the sealed copy of it, on the
//! real bus (`cbb_core::bus::keeping`). What is done with it is in moving.rs.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::group_copy::{Edition, Fits, Held, Opens, Seals};
use cbb_core::bus::member::{Event, Waiting};
use cbb_core::bus::moving::Copy;
use cbb_core::bus::owner::SEED;
use cbb_core::bus::records::{RecordName, Records as _};
use cpb::device::names::StopReason;
use group::{Group, HOST, ONE, OUTSIDE, TWO};

const KEY: [u8; SEED] = [3; SEED];
const ALL: [usize; 4] = [HOST, ONE, TWO, OUTSIDE];
/// Longer than the host waits before it tells a device again.
const LONG: u64 = 11 * 60_000;

/// The group with `devices` on; its host has a recovery key, or none.
fn group(devices: &[usize], key: Option<&[u8; SEED]>) -> Group<'static> {
    let mut g = Group::new();
    g.change_owner_key(1);
    let copy = g.desk.copies.load().unwrap().pop().unwrap().1;
    g.records[HOST].write(RecordName::GroupCopy, false, &copy).unwrap();
    g.records[HOST].write(RecordName::Seals, true, &Seals::new(key, Vec::new()).keep()).unwrap();
    for d in devices {
        g.start(*d).unwrap();
    }
    g.settle();
    g
}

/// The copy on the disk of a device, which is the one it says it has.
fn copy(g: &mut Group<'_>, device: usize) -> Option<Held> {
    let kept = g.records[device].load().unwrap();
    let held = kept.iter().find(|(n, _)| *n == RecordName::SealedCopy).map(|(_, b)| Held::read(b).unwrap());
    if let Some(m) = &g.members[device] {
        assert_eq!(m.sealed_copy().map(|h| &**h), held.as_ref(), "{device}");
    }
    held
}

/// All of these keep the copy of the group and of its settings as the host has
/// them now.
fn all_have(g: &mut Group<'_>, devices: &[usize]) -> Held {
    let host = g.member(HOST);
    let ((epoch, state), settings) = (host.standing().group, host.settings().number);
    let whole = copy(g, HOST).expect("the host has one");
    assert_eq!(whole.edition, Edition { epoch, state, settings });
    for d in devices {
        assert_eq!(copy(g, *d).as_ref(), Some(&whole), "{d}: {}", g.log(*d));
    }
    whole
}

fn lifetimes(g: &mut Group<'_>, ms: u64) {
    let now = g.now;
    g.member(HOST).set_lifetimes(now, Some(ms), None).unwrap();
}

/// The copy is everywhere a moment after a change, holds the group as its host
/// has it, and at rest nobody speaks of it.
#[test]
fn every_device_keeps_the_copy_of_now() {
    let mut g = group(&ALL, Some(&KEY));
    let first = all_have(&mut g, &ALL);
    assert!(ALL.iter().all(|d| g.events[*d].contains(&Event::SealedCopy)));
    lifetimes(&mut g, 60_000);
    g.settle();
    let second = all_have(&mut g, &ALL);
    assert!(second.edition > first.edition);
    let opens = Opens::of(&KEY);
    let Fits::Opens(sealed) = second.is(&opens) else { panic!("{second:?}") };
    let (opened, made) = opens.open(sealed).unwrap();
    let host = Copy::of(&g.records[HOST].load().unwrap()).unwrap();
    // What each of the two seals is the same.
    let bare = |c: &Copy| Seals::new(Some(&KEY), Vec::new()).seal(second.edition, c, 1).unwrap().record().len();
    assert_eq!(bare(&opened), bare(&host));
    assert_eq!(made, 1_893_456_000_000 + g.now);
    g.pass(1_000);
    let sent = g.net.sent();
    g.start(ONE).unwrap();
    g.settle();
    assert!(g.net.sent() > sent);
    assert_eq!(all_have(&mut g, &ALL), second, "nobody makes a new one of the same group");
}

/// A removed device has no copy of the new group, and the others get it.
#[test]
fn a_removal_makes_a_new_copy() {
    let mut g = group(&ALL, Some(&KEY));
    let first = all_have(&mut g, &ALL);
    g.remove(TWO).unwrap();
    g.pass(60_000);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::Removed)));
    let second = all_have(&mut g, &[ONE, OUTSIDE]);
    assert!(second.edition.state > first.edition.state);
    assert_eq!(copy(&mut g, TWO), Some(first), "it goes with the other records of the group");
}

/// A device that was off gets the copy of now, and no other, when it meets the
/// host.
#[test]
fn a_device_that_was_off_gets_it_when_it_meets_the_host() {
    let mut g = group(&[HOST, ONE], Some(&KEY));
    assert_eq!(copy(&mut g, TWO), None);
    for ms in [60_000, 120_000, 180_000] {
        lifetimes(&mut g, ms);
        g.pass(1_000);
    }
    g.start(TWO).unwrap();
    g.settle();
    all_have(&mut g, &[ONE, TWO]);
    assert_eq!(g.events[TWO].iter().filter(|e| **e == Event::SealedCopy).count(), 1);
    // Without the host nobody gives it: only the host knows which one is the
    // last.
    g.stop(HOST);
    g.start(OUTSIDE).unwrap();
    g.pass(LONG);
    assert_eq!(copy(&mut g, OUTSIDE), None);
    g.start(HOST).unwrap();
    g.pass(LONG);
    all_have(&mut g, &ALL);
}

/// A watch and a small device keep none, and the host leaves them alone.
#[test]
fn a_watch_and_a_small_device_keep_none() {
    for form in ["watch", "board"] {
        let mut g = group(&[HOST, ONE], Some(&KEY));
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

/// The person kept no recovery key: the copy that everybody has is empty.
#[test]
fn a_group_without_a_recovery_key_has_an_empty_copy() {
    let mut g = group(&ALL, None);
    let held = all_have(&mut g, &ALL);
    assert!(held.record().len() < 100, "{held:?}");
    assert_eq!(held.is(&Opens::of(&KEY)), Fits::Nothing);
}

/// The disk fails at any write of a change, on the host or on a member: the
/// copy comes later, and until then the old one is there.
#[test]
fn a_copy_that_cannot_be_written_comes_later() {
    let mut met = 0;
    for device in [HOST, ONE] {
        for after in 0..4 {
            let mut g = group(&ALL, Some(&KEY));
            let first = all_have(&mut g, &ALL);
            g.records[device].slip(after, 28);
            let now = g.now;
            if g.member(HOST).set_lifetimes(now, Some(60_000), None).is_err() {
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

/// A lost message is said again.
#[test]
fn a_copy_comes_through_a_bad_network() {
    let mut g = group(&ALL, Some(&KEY));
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
    let mut g = group(&ALL, Some(&KEY));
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
    assert_eq!(g.member(ONE).settings().copy_ms, 89_000);
    assert_eq!(held.edition.settings, g.member(ONE).settings().number);
}

/// Its host asked the group owner to remove `devices`, who signed.
fn removes(g: &mut Group<'_>, devices: &[usize]) -> Result<(), Error> {
    let (owner, now) = (g.hand(false), g.now);
    let devices: Vec<_> = devices.iter().map(|d| g.ids[*d]).collect();
    g.member(HOST).remove(now, Box::new(owner), &devices)
}

/// Whether the change that the owner signed is not in force yet, and whether the
/// person hears of it.
fn waits(g: &mut Group<'_>) -> (bool, bool) {
    let host = g.member(HOST);
    (host.change_waits(), host.change_waits_long())
}

fn removed(g: &mut Group<'_>, device: usize) -> bool {
    g.member(device).waiting() == Some(Waiting::Stopped(StopReason::Removed))
}

/// Nobody else is there: what the owner signed is not in force, and the device
/// that goes has no part in it. Another phone or computer of the group ends that.
#[test]
fn a_change_waits_for_another_device_to_have_the_copy() {
    let mut g = group(&[HOST], Some(&KEY));
    let first = all_have(&mut g, &[]);
    removes(&mut g, &[TWO]).unwrap();
    g.settle();
    assert_eq!(waits(&mut g), (true, false));
    assert!(g.listed(TWO));
    let sealed = copy(&mut g, HOST).unwrap();
    assert_eq!((sealed.edition.epoch, sealed.edition.state), (first.edition.epoch, first.edition.state + 1));
    g.events[HOST].clear();
    g.pass(5_000);
    assert_eq!(waits(&mut g), (true, true));
    assert_eq!(g.events[HOST].iter().filter(|e| **e == Event::Devices).count(), 1, "the person hears it once");

    g.start(TWO).unwrap();
    g.pass(LONG);
    assert_eq!(waits(&mut g), (true, true));
    assert!(g.listed(TWO) && !removed(&mut g, TWO));
    assert_eq!(copy(&mut g, TWO), None, "the device that goes gets no copy");

    g.events[HOST].clear();
    g.start(ONE).unwrap();
    g.pass(1_000);
    assert_eq!(waits(&mut g), (false, false), "{}", g.log(HOST));
    assert!(!g.listed(TWO) && removed(&mut g, TWO));
    assert!(g.events[HOST].contains(&Event::Devices));
    all_have(&mut g, &[ONE]);
}

/// The host starts again while the change waits: nothing of it is lost, and the
/// owner signs nothing twice.
#[test]
fn a_change_waits_through_a_restart() {
    let mut g = group(&[HOST], Some(&KEY));
    removes(&mut g, &[TWO]).unwrap();
    for _ in 0..3 {
        g.start(HOST).unwrap();
        g.pass(60_000);
        assert_eq!(waits(&mut g), (true, true), "{}", g.log(HOST));
        assert!(g.listed(TWO));
    }
    g.start(ONE).unwrap();
    g.pass(1_000);
    assert_eq!(waits(&mut g), (false, false), "{}", g.log(HOST));
    assert!(!g.listed(TWO));
    all_have(&mut g, &[ONE]);
}

/// While one change waits, nobody signs another one; the same one again is no
/// other.
#[test]
fn one_change_waits_at_a_time() {
    let mut g = group(&[HOST], Some(&KEY));
    removes(&mut g, &[TWO]).unwrap();
    let e = removes(&mut g, &[OUTSIDE]).unwrap_err();
    assert_eq!((e.code().as_str(), e.kind()), ("group/waits", Kind::Failed));
    assert_eq!(removes(&mut g, &[TWO, OUTSIDE]).unwrap_err(), Error::Waits, "it is half another one");
    removes(&mut g, &[TWO]).unwrap();
    assert!(g.listed(OUTSIDE) && g.listed(TWO));
    // The settings are no change of the group.
    lifetimes(&mut g, 60_000);
    g.start(ONE).unwrap();
    g.pass(1_000);
    assert!(g.listed(OUTSIDE) && !g.listed(TWO));
    assert_eq!(g.member(ONE).settings().copy_ms, 60_000);
    removes(&mut g, &[OUTSIDE]).unwrap();
    g.pass(1_000);
    assert!(!g.listed(OUTSIDE));
    all_have(&mut g, &[ONE]);
}

/// Two lost devices go in one change, which waits for neither of them.
#[test]
fn several_devices_go_together() {
    let mut g = group(&[HOST, ONE], Some(&KEY));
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
        assert!(removed(&mut g, d), "{d}: {}", g.log(d));
    }
}

/// Nobody could open a copy, or there is nobody to keep one: the change is in
/// force at once.
#[test]
fn a_change_without_a_keeper_does_not_wait() {
    let mut g = group(&[HOST], None);
    removes(&mut g, &[TWO]).unwrap();
    assert!(!g.listed(TWO) && !waits(&mut g).0, "nobody has a recovery key");

    let mut g = group(&[HOST], Some(&KEY));
    removes(&mut g, &[ONE, TWO, OUTSIDE]).unwrap();
    assert!(!g.listed(ONE) && !waits(&mut g).0, "the host is alone");
    g.settle();
    all_have(&mut g, &[]);
}

/// The disk of the host fails at each write of a change in turn: it is in
/// force in the end or was never signed, and the copy is of the group as it is.
#[test]
fn a_change_with_its_copy_survives_any_record_that_fails_once() {
    let mut said = Vec::new();
    for after in 0.. {
        let mut g = group(&[HOST, ONE], Some(&KEY));
        g.records[HOST].slip(after, 28);
        let answer = removes(&mut g, &[TWO]).map_err(|e| e.code());
        g.pass(LONG);
        if g.records[HOST].slips() {
            break;
        }
        if g.listed(TWO) {
            assert_eq!(answer, Err("bus/record".into()), "{after}: {}", g.log(HOST));
            removes(&mut g, &[TWO]).unwrap();
            g.pass(LONG);
        }
        assert!(!g.listed(TWO) && !waits(&mut g).0, "{after}: {}", g.log(HOST));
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
        let mut g = group(&[HOST, ONE], Some(&KEY));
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
        assert!(!waits(&mut g).0, "{after}, {kept}: {}", g.log(HOST));
        ends[usize::from(g.listed(TWO))] += 1;
        all_have(&mut g, &[ONE]);
    }
    assert!(ends.iter().all(|n| *n > 0), "{ends:?}");
}

/// After a move the recovery key of before opens the copies of the others until
/// one of them has a copy for the new key.
#[test]
fn the_key_of_before_is_needed_until_another_device_has_the_new_copy() {
    let moved = |devices: &[usize]| {
        let mut g = group(&[], Some(&KEY));
        let seals = Seals::new(Some(&KEY), vec![*Opens::of(&[9; SEED]).tag()]);
        g.records[HOST].write(RecordName::Seals, true, &seals.keep()).unwrap();
        devices.iter().for_each(|d| g.start(*d).unwrap());
        g.settle();
        g
    };
    let mut g = moved(&[HOST]);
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
    g.stop(ONE);
    lifetimes(&mut g, 60_000);
    g.start(HOST).unwrap();
    g.settle();
    assert!(!g.member(HOST).needs_last_key());

    // The host is alone: no copy of before is anywhere.
    let mut g = moved(&[HOST]);
    removes(&mut g, &[ONE, TWO, OUTSIDE]).unwrap();
    g.pass(1_000);
    assert!(!g.member(HOST).needs_last_key());
    // A group that never moved has no key of before.
    assert!(!group(&[HOST], Some(&KEY)).member(HOST).needs_last_key());
}
