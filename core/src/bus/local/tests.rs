// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;
use crate::bus::records::MemoryRecords;

const DAY: u64 = 1_800_000_000_000;
/// The host.
const ME: DeviceId = DeviceId([8; 32]);
const HERE: [DeviceId; 3] = [DeviceId([1; 32]), DeviceId([2; 32]), DeviceId([3; 32])];

fn at(now: u64) -> Time {
    Time { now, wall: Some(DAY + now) }
}

fn given(count: u32, s: u8) -> LocalSecret {
    LocalSecret {
        number: Number { epoch: 2, count },
        secret: Zeroizing::new([s; 32]),
        return_key: Zeroizing::new([0xAA; 32]),
    }
}

/// The device after a new start from what is on its disk.
fn again(records: &MemoryRecords) -> Local {
    let all = records.clone().load().unwrap();
    let of = |name| all.iter().find(|(n, _)| *n == name).map(|(_, b)| b.as_slice());
    Local::restore(of(RecordName::Local), of(RecordName::Devices)).unwrap()
}

fn before(l: &Local) -> Option<u8> {
    l.before.as_ref().filter(|b| b.at.is_some()).map(|b| b.secret[0])
}

fn present(l: &Local) -> Option<u8> {
    l.current.as_ref().map(|(_, s)| s[0])
}

/// A device with the second secret, taken at 0.
fn device() -> (Local, MemoryRecords) {
    let mut records = MemoryRecords::default();
    records.write(RecordName::Local, true, &first(&given(0, 7))).unwrap();
    let mut l = again(&records);
    assert_eq!((present(&l), before(&l)), (Some(7), None));
    assert_eq!(l.take(at(0), &given(1, 8), &mut records), Ok(true));
    (l, records)
}

#[test]
fn the_secret_before_lasts_a_day() {
    let (mut l, mut records) = device();
    assert_eq!((present(&l), before(&l)), (Some(8), Some(7)));
    assert_eq!(l.deadline(), Some(HOUR_MS));
    for hour in 1..24 {
        assert_eq!(l.tick(at(hour * HOUR_MS), &mut records), Ok(false));
        assert_eq!(before(&l), Some(7), "{hour}");
    }
    assert_eq!(l.deadline(), Some(BEFORE_MS));
    assert_eq!(l.tick(at(BEFORE_MS), &mut records), Ok(true));
    assert_eq!((before(&l), l.deadline()), (None, None));
    assert!(again(&records).before.is_none(), "it is gone from the disk");
    assert_eq!(l.tick(at(BEFORE_MS + 1), &mut records), Ok(false));
}

/// The clock a person sets cannot make it last longer, whatever is done to
/// it.
#[test]
fn a_clock_that_is_set_ends_it_early_and_never_late() {
    let moved = |now: u64, by: i64| Time { now, wall: Some((DAY + now).checked_add_signed(by).unwrap()) };
    let minute = 60_000;
    for (by, lasts) in [(-9 * minute, true), (-11 * minute, false), (HOUR_MS as i64, true), (BEFORE_MS as i64, false)] {
        let (mut l, mut records) = device();
        l.tick(moved(1_000, by), &mut records).unwrap();
        assert_eq!(before(&l).is_some(), lasts, "{by} while it runs");
        let mut l = again(&device().1);
        l.tick(moved(1_000, by), &mut records).unwrap();
        assert_eq!(before(&l).is_some(), lasts, "{by} after a start");
    }
    // Set back by a little each hour it lasts no longer than a day.
    let (mut l, mut records) = device();
    for hour in 1..=24u64 {
        l.tick(moved(hour * HOUR_MS, -(9 * minute * hour as i64)), &mut records).unwrap();
    }
    assert_eq!(before(&l), None);
}

#[test]
fn a_start_goes_on_with_what_was_left() {
    let (mut l, mut records) = device();
    l.tick(at(20 * HOUR_MS), &mut records).unwrap();
    drop(l);
    let start = |wall: Option<u64>| {
        let mut l = again(&records);
        assert_eq!(before(&l), None, "not before the time is known");
        let changed = l.tick(Time { now: 0, wall }, &mut records.clone()).unwrap();
        (l, changed)
    };
    let (l, changed) = start(Some(DAY + 23 * HOUR_MS));
    assert!(changed && before(&l) == Some(7));
    assert_eq!(l.deadline(), Some(HOUR_MS));
    let (l, changed) = start(None);
    assert!(!changed && before(&l).is_none() && l.deadline().is_none(), "a device without a clock waits");
    let (l, _) = start(Some(DAY + 7 * BEFORE_MS));
    assert_eq!(before(&l), None, "a week switched off");
}

/// A device that never knew the time counts by its own clock and forgets at
/// the next start.
#[test]
fn without_a_clock_it_lasts_until_the_next_start() {
    let mut records = MemoryRecords::default();
    records.write(RecordName::Local, true, &first(&given(0, 7))).unwrap();
    let mut l = again(&records);
    l.take(Time { now: 0, wall: None }, &given(1, 8), &mut records).unwrap();
    assert_eq!(before(&l), Some(7));
    l.tick(Time { now: HOUR_MS, wall: None }, &mut records).unwrap();
    assert_eq!(before(&l), Some(7));
    let mut l = again(&records);
    l.tick(at(2 * HOUR_MS), &mut records).unwrap();
    assert_eq!(before(&l), None);
}

#[test]
fn an_older_secret_is_refused_and_the_same_is_no_change() {
    let (mut l, mut records) = device();
    assert_eq!(l.take(at(5), &given(0, 9), &mut records), Ok(false));
    assert_eq!(l.take(at(5), &given(1, 8), &mut records), Ok(true));
    assert_eq!((present(&l), before(&l)), (Some(8), Some(7)));
    // A new host has another return secret and gives the key made from it.
    let mut m = given(1, 8);
    m.return_key = Zeroizing::new([0xBB; 32]);
    assert_eq!(l.take(at(5), &m, &mut records), Ok(true));
    assert_eq!((before(&l), again(&records).own), (Some(7), Some(m.return_key)));
}

#[test]
fn what_does_not_get_to_the_disk_changes_nothing() {
    let (mut l, mut records) = device();
    records.fail(Some(28));
    assert!(matches!(l.take(at(5), &given(2, 9), &mut records), Err(Error::Record { .. })));
    assert_eq!((present(&l), before(&l), l.number()), (Some(8), Some(7), Some(Number { epoch: 2, count: 1 })));
    let (mut h, mut records) = host();
    records.fail(Some(28));
    let number = h.number();
    assert!(h.hosts(at(5), ME, (2, 5), &HERE[..2], &mut records).is_err());
    assert_eq!((h.number(), h.state()), (number, Some((2, 4))));
    records.fail(None);
    assert_eq!(h.hosts(at(6), ME, (2, 5), &HERE[..2], &mut records), Ok(true));
    assert!(h.number() > number);
}

/// A host in the state 4 of epoch 2, with the devices of `HERE`.
fn host() -> (Local, MemoryRecords) {
    let mut records = MemoryRecords::default();
    let mut l = again(&records);
    assert_eq!(l.hosts(at(0), ME, (2, 4), &HERE, &mut records), Ok(true));
    (l, records)
}

fn all_answer(l: &mut Local, records: &mut MemoryRecords) {
    let n = l.number().unwrap();
    assert!(HERE.iter().all(|d| l.has(*d, n)));
    l.note(records).unwrap();
}

#[test]
fn the_host_gives_each_device_the_secret_once() {
    let (mut l, mut records) = host();
    assert_eq!(l.given(), Some((3, 0)));
    let [a, b, _] = HERE.map(|d| l.for_device(d).unwrap());
    assert_eq!((a.number, &a.secret), (b.number, &b.secret));
    assert_ne!(a.return_key, b.return_key);
    assert_eq!(l.for_device(DeviceId([9; 32])), None, "a stranger");
    assert_eq!(l.shared().lock().away(), 3);
    assert!(!l.has(HERE[0], Number { epoch: 2, count: 77 }), "an answer for another one");
    assert!(l.has(HERE[0], a.number) && !l.has(HERE[0], a.number));
    assert_eq!((l.for_device(HERE[0]), l.shared().lock().away()), (None, 2));
    // Before it is written a start asks once more.
    assert_eq!(again(&records).given(), Some((3, 0)));
    l.note(&mut records).unwrap();
    let l = again(&records);
    assert_eq!((l.given(), l.number()), (Some((3, 1)), Some(a.number)));
    assert!(l.for_device(HERE[0]).is_none() && l.for_device(HERE[1]).is_some());
}

/// Admission and renaming keep the secret; a removal and a new owner key do
/// not.
#[test]
fn a_new_secret_comes_when_a_device_left() {
    let (mut l, mut records) = host();
    all_answer(&mut l, &mut records);
    let made = l.number().unwrap();
    let admitted = [&HERE[..], &[DeviceId([4; 32])]].concat();
    assert_eq!(l.hosts(at(1), ME, (2, 4), &HERE, &mut records), Ok(false), "the same state");
    assert_eq!(l.hosts(at(1), ME, (2, 5), &admitted, &mut records), Ok(true));
    assert_eq!((l.number(), l.given()), (Some(made), Some((4, 3))));
    l.hosts(at(2), ME, (2, 6), &HERE, &mut records).unwrap();
    assert_eq!(l.number(), Some(Number { count: made.count + 1, ..made }));
    assert_eq!((l.given(), before(&l).is_some()), (Some((3, 0)), true));
    assert!(l.for_device(DeviceId([4; 32])).is_none(), "nothing for the one that left");
    l.hosts(at(3), ME, (3, 0), &HERE, &mut records).unwrap();
    assert_eq!(l.number(), Some(Number { epoch: 3, count: 0 }));
}

/// A removed device may come by its return key as long as the secret before is
/// taken: once another one was removed too, it knows neither secret.
#[test]
fn a_removed_device_is_found_for_a_day() {
    let known = |l: &Local, d: usize| {
        let (shared, key) = (l.shared(), return_key(l.returns.own.as_ref().unwrap(), HERE[d]));
        let device = Shared::default();
        device.lock().know(None, None, Some(&key));
        let exported = Zeroizing::new([4; 32]);
        let dial = device.lock().dial(&exported, None);
        shared.lock().finds(&dial, &exported, (HERE[d], 0)).is_some()
    };
    let (mut l, mut records) = host();
    all_answer(&mut l, &mut records);
    assert!(!known(&l, 0));
    l.hosts(at(1), ME, (2, 5), &HERE[1..], &mut records).unwrap();
    assert!(l.has(HERE[1], l.number().unwrap()));
    assert!(known(&l, 0) && !known(&l, 1));
    l.hosts(at(2), ME, (2, 6), &HERE[2..], &mut records).unwrap();
    assert!(known(&l, 0) && known(&l, 1));
    // It waits for the time of day after a start, as the secret before does.
    let mut l = again(&records);
    assert!(!known(&l, 0) && known(&l, 2));
    l.tick(at(HOUR_MS), &mut records).unwrap();
    assert!(known(&l, 0) && known(&l, 1));
    // One that is in the group again is no removed one.
    let mut back = again(&records);
    back.hosts(at(HOUR_MS), ME, (2, 7), &[HERE[0], HERE[2]], &mut records.clone()).unwrap();
    assert_eq!(back.host.as_ref().unwrap().gone, BTreeSet::from([HERE[1]]));
    assert_eq!(l.tick(at(2 + BEFORE_MS), &mut records), Ok(true));
    assert!(!known(&l, 0) && !known(&l, 1) && known(&l, 2));
    // A start forgets them by itself: what is on the disk is read here.
    let kept = records.load().unwrap().into_iter().find(|(n, _)| *n == RecordName::Devices).unwrap().1;
    assert!(read_devices(&kept).unwrap().gone.is_empty(), "it is gone from the disk");
}

/// The device admitted and removed again before anything else was written had
/// the secret: it counts as known from the moment it could get it.
#[test]
fn a_power_cut_between_the_writes_makes_one_secret_more() {
    let (mut l, mut records) = host();
    all_answer(&mut l, &mut records);
    let devices = |r: &MemoryRecords| r.clone().load().unwrap().into_iter().find(|(n, _)| *n == RecordName::Devices);
    let (_, old) = devices(&records).unwrap();
    l.hosts(at(1), ME, (2, 5), &HERE[..2], &mut records).unwrap();
    let made = l.number().unwrap();
    // The secret is on the disk, the list is not.
    records.write(RecordName::Devices, false, &old).unwrap();
    let mut l = again(&records);
    l.hosts(at(2), ME, (2, 5), &HERE[..2], &mut records).unwrap();
    assert_eq!(l.number(), Some(Number { count: made.count + 1, ..made }));
    assert_eq!(l.given(), Some((2, 0)));
}

/// The host after another one has the secrets it had as a member, and none of
/// what only that one had.
fn moved() -> (Local, MemoryRecords, LocalSecret) {
    let (old, _) = host();
    let had = old.for_device(HERE[0]).unwrap();
    let mut records = MemoryRecords::default();
    records.write(RecordName::Local, true, &first(&had)).unwrap();
    let kept = records.load().unwrap().remove(0).1;
    records.write(RecordName::Local, true, &inherited(Some(&kept), None, &Returns::default()).unwrap()).unwrap();
    let mut l = again(&records);
    l.moved_ms = 35 * DAY_MS;
    l.hosts(at(0), HERE[0], (4, 1), &[ME, HERE[1], HERE[2]], &mut records).unwrap();
    (l, records, had)
}

/// A device that made the group, or took it, with the recovery key `next`, and
/// gave its secret to the others: one of them, as it is on its disk.
fn follows(next: u8, epoch: u16) -> Vec<u8> {
    let mut records = MemoryRecords::default();
    records.write(RecordName::Local, true, &Returns::of(&[next; 32], core::iter::empty()).first()).unwrap();
    let mut l = again(&records);
    l.hosts(at(0), ME, (epoch, 1), &HERE, &mut records).unwrap();
    first(&l.for_device(HERE[1]).unwrap()).to_vec()
}

/// Whether the host finds the device by its return key.
fn finds(host: &Local, device: &[u8]) -> bool {
    let device = Local::restore(Some(device), None).unwrap();
    let exported = Zeroizing::new([4; 32]);
    let dial = device.shared().lock().dial(&exported, None);
    let host = host.shared();
    let host = host.lock();
    assert!(host.answer(&dial, &exported).is_none(), "the present secrets fit");
    let mut last = None;
    (0..host.away()).any(|_| {
        last = host.next_away(last).map(|(w, _)| w);
        last.is_some_and(|w| host.finds(&dial, &exported, w).is_some())
    })
}

/// Who takes the group over finds the devices of the host before by the recovery
/// key it was made with, and those of a lost one by the second. Another recovery
/// key finds nobody. The secrets go with the one from before the move.
#[test]
fn the_recovery_keys_find_the_devices_of_the_hosts_before() {
    let (_, _, had) = moved();
    let with = |given: &[u8]| {
        let given: Vec<_> = given.iter().map(|n| [*n; 32]).collect();
        let mut records = MemoryRecords::default();
        let kept = first(&had);
        let returns = Returns::of(&[9; 32], given.iter());
        records.write(RecordName::Local, true, &inherited(Some(&kept), None, &returns).unwrap()).unwrap();
        let mut l = again(&records);
        l.moved_ms = 35 * DAY_MS;
        l.hosts(at(0), HERE[0], (6, 1), &[ME, HERE[1], HERE[2]], &mut records).unwrap();
        (l, records)
    };
    let (slept, followed) = (follows(1, 3), follows(2, 5));
    let both = |l: &Local| [finds(l, &slept), finds(l, &followed)];
    assert_eq!(both(&with(&[1]).0), [true, false]);
    assert_eq!(both(&with(&[1, 2]).0), [true, true]);
    assert_eq!(both(&with(&[3]).0), [false, false]);
    assert_eq!(both(&with(&[]).0), [false, false]);

    // They are there after a start, once the time is known.
    let (mut l, mut records) = with(&[1, 2]);
    let mut late = again(&records);
    assert_eq!(both(&late), [false, false]);
    late.tick(at(34 * DAY_MS), &mut records.clone()).unwrap();
    assert_eq!(both(&late), [true, true]);
    // A device that got the secret of this host is found by that alone.
    assert!(l.has(HERE[1], l.number().unwrap()));
    assert_eq!(both(&l), [false, false]);
    let kept = |r: &MemoryRecords| again(r).returns.former.len();
    assert_eq!((kept(&records), l.returns.former.len()), (2, 2));
    let mut all = again(&records);
    [ME, HERE[1], HERE[2]].into_iter().for_each(|d| assert!(all.has(d, all.number().unwrap())));
    let mut there = records.clone();
    all.note(&mut there).unwrap();
    assert_eq!((kept(&there), all.returns.former.len()), (0, 0), "every device is here");
    assert_eq!(l.tick(at(35 * DAY_MS), &mut records), Ok(true));
    assert_eq!((kept(&records), l.returns.former.len()), (0, 0), "35 days are over");
    assert_eq!(l.shared().lock().away(), 2, "the two that never came, by the key of this host");
}

/// The secret from before a move lasts longer than any other one: until every
/// device answered the new host, and a day more.
#[test]
fn the_secret_from_before_a_move_waits_for_every_device() {
    let (mut l, mut records, had) = moved();
    let is_there = |l: &Local, had: &LocalSecret| l.before.as_ref().is_some_and(|b| b.secret == had.secret);
    assert!(is_there(&l, &had) && l.number() == Some(Number { epoch: 4, count: 0 }));
    assert_eq!(l.tick(at(34 * DAY_MS), &mut records), Ok(false));
    let later = again(&records);
    assert!(is_there(&l, &had) && later.before.is_some_and(|b| b.left == DAY_MS), "a start goes on with what is left");
    let n = l.number().unwrap();
    assert!(l.has(ME, n) && l.has(HERE[1], n));
    l.note(&mut records).unwrap();
    assert!(l.before.as_ref().is_some_and(|b| b.left == DAY_MS), "one is missing");
    let mut late = again(&records);
    assert_eq!(late.tick(at(35 * DAY_MS), &mut records.clone()), Ok(true));
    assert!(late.before.is_none(), "and it does not wait for ever");
    let (mut l, mut records, had) = moved();
    [ME, HERE[1], HERE[2]].into_iter().for_each(|d| assert!(l.has(d, l.number().unwrap())));
    l.note(&mut records).unwrap();
    assert!(is_there(&l, &had) && again(&records).before.is_some_and(|b| b.left == BEFORE_MS), "all are there");
    assert_eq!(l.tick(at(BEFORE_MS), &mut records), Ok(true));
    assert!(l.before.is_none());
}

/// A removal after a move makes a secret more and leaves the one from before the
/// move in its place: whoever slept through both knows no other one. Who knew the
/// secret in between comes by its return key.
#[test]
fn a_removal_after_a_move_leaves_the_secret_from_before_it() {
    let (mut l, mut records, had) = moved();
    let left = |l: &Local| l.before.as_ref().filter(|b| b.secret == had.secret).map(|b| (b.left, b.at));
    let between = l.number().unwrap();
    l.hosts(at(DAY_MS), HERE[0], (4, 2), &[ME, HERE[1]], &mut records).unwrap();
    assert_eq!(left(&l), Some((34 * DAY_MS, Some(DAY_MS))));
    assert!(l.number() > Some(between) && l.given() == Some((2, 0)) && l.shared().lock().away() == 3);
    // So it is after a start, before the time of day is known and later.
    let mut late = again(&records);
    late.hosts(at(DAY_MS), HERE[0], (4, 3), &[ME], &mut records.clone()).unwrap();
    assert_eq!(left(&late), Some((34 * DAY_MS, None)));
    assert_eq!(late.tick(at(35 * DAY_MS), &mut records.clone()), Ok(true));
    assert!(late.before.is_none());
    // Everybody answered: a removal gives it a day again, for the one removed.
    [ME, HERE[1]].into_iter().for_each(|d| assert!(l.has(d, l.number().unwrap())));
    l.note(&mut records).unwrap();
    assert_eq!(left(&l).unwrap().0, BEFORE_MS);
    l.hosts(at(DAY_MS + HOUR_MS), HERE[0], (4, 3), &[ME], &mut records).unwrap();
    assert_eq!(left(&l), Some((BEFORE_MS, Some(DAY_MS + HOUR_MS))));
    // Once it is over, the next removal keeps the secret of before that removal.
    assert_eq!(l.tick(at(3 * DAY_MS), &mut records), Ok(true));
    let last = l.current.as_ref().unwrap().1.clone();
    l.hosts(at(3 * DAY_MS), HERE[0], (4, 4), &[HERE[1]], &mut records).unwrap();
    assert!(l.before.as_ref().is_some_and(|b| b.secret == last && !b.moved && b.left == BEFORE_MS));
}

/// A member keeps its own secrets when it becomes the host: the devices that
/// have not heard of it yet know it by them.
#[test]
fn a_member_that_becomes_the_host_is_known_by_the_secret_before() {
    let (old, _) = host();
    let mut member = MemoryRecords::default();
    member.write(RecordName::Local, true, &first(&old.for_device(HERE[0]).unwrap())).unwrap();
    let kept = member.load().unwrap().remove(0).1;
    member.write(RecordName::Local, true, &inherited(Some(&kept), None, &Returns::default()).unwrap()).unwrap();
    let mut l = again(&member);
    l.hosts(at(0), HERE[0], (4, 1), &[ME, HERE[1]], &mut member).unwrap();
    assert_eq!(l.before.as_ref().map(|b| &b.secret), old.current.as_ref().map(|(_, s)| s));
}

#[test]
fn a_host_that_is_one_no_longer_forgets_what_it_kept() {
    let (mut l, mut records) = host();
    l.serves(&mut records).unwrap();
    assert!(l.given().is_none() && l.returns.own.is_none() && l.shared().lock().away() == 0);
    let l = again(&records);
    assert!(l.given().is_none() && l.returns.own.is_none() && l.number().is_some());
}

#[test]
fn the_records_read_back_or_say_what_is_broken() {
    let (l, records) = host();
    assert_eq!(records.secret(), [RecordName::Local]);
    let state = again(&records);
    assert_eq!((state.state(), state.number()), (l.state(), l.number()));
    let broken = |kept: Option<&[u8]>, devices: Option<&[u8]>| match Local::restore(kept, devices) {
        Err(Error::Broken(rule)) => rule,
        _ => panic!("it reads"),
    };
    let map = |fields: Vec<(u16, Value<'_>)>| Value::Map(fields).encode();
    let of = |fields| broken(Some(&map(fields)), None);
    let short = Value::Bytes(&[1; 31]);
    assert_eq!(broken(Some(b"\xff"), None), "local/cbor");
    assert_eq!(of(vec![(0, Value::Uint(2))]), "local/version");
    assert_eq!(of(vec![(0, Value::Uint(1)), (3, Value::Bytes(&[1; 32]))]), "local/number");
    assert_eq!(
        of(vec![(0, Value::Uint(1)), (4, Value::Bytes(&[1; 32])), (5, Value::Uint(LONGEST_MS + 1))]),
        "local/left"
    );
    assert_eq!(of(vec![(0, Value::Uint(1)), (7, short.clone())]), "local/secret");
    assert_eq!(of(vec![(0, Value::Uint(1)), (8, short.clone())]), "local/secret");
    let list = |ids: &[u8], up: &[u8]| {
        let n = |k| (k, Value::Uint(1));
        broken(None, Some(&map(vec![n(0), n(1), n(2), (3, Value::Bytes(ids)), (4, Value::Bytes(up))])))
    };
    assert_eq!(list(&[1; 33], &[1]), "local/devices");
    assert_eq!(list(&[1; 32], &[]), "local/devices");
    let gone = [(0, 1), (1, 1), (2, 1)].map(|(k, n)| (k, Value::Uint(n)));
    let gone = [gone.to_vec(), vec![(3, Value::Bytes(&[])), (4, Value::Bytes(&[])), (5, short.clone())]].concat();
    assert_eq!(broken(None, Some(&map(gone))), "local/devices");
    assert_eq!(broken(None, Some(b"\xff")), "local/devices");
}
