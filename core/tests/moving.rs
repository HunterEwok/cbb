// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Another device takes the group with the recovery key, on the real bus
//! (`cbb_core::bus::moving`).

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::group::{Recovery, create};
use cbb_core::bus::group_copy::{Edition, Held, NAME, Opens, Recoveries};
use cbb_core::bus::local::Local;
use cbb_core::bus::mark::{self, KeyPlace};
use cbb_core::bus::member::Waiting;
use cbb_core::bus::moving::{Key, Means, Moved, Offer, Refused, look, tag};
use cbb_core::bus::node::{Diagnostics, Parts, Role, Signer};
use cbb_core::bus::owner::{OwnerKey, SEED, Seed};
use cbb_core::bus::records::{MemoryRecords, RecordName, Records as _, Stored};
use cbb_core::bus::settings::Settings;
use cbb_core::bus::transport::{Nowhere, announces};
use cbb_core::sheet::secret;
use cbb_core::sheet::yubikey::Place;
use cpb::codec::MessageKind;
use cpb::device::names::{RecordKind, StopReason};
use group::{Group, HOST, ONE, OUTSIDE, Owner, Says, TWO};
use zeroize::Zeroizing;

const OWNER: &[u8] = b"the keys of the group owner, sealed";

/// What a device says of itself that takes the group.
const PHONE: mark::Says = mark::Says { key: KeyPlace::Hardware, kind: mark::DeviceKind::Phone };

/// The group with `devices` on, in an epoch whose host made a copy of it, and
/// the recovery key.
fn group(devices: &[usize]) -> (Group<'static>, Seed) {
    let mut g = Group::new();
    g.change_owner_key(1);
    let copy = g.desk.copies.load().unwrap().pop().unwrap().1;
    g.records[HOST].write(RecordName::GroupCopy, false, &copy).unwrap();
    g.records[HOST].write(RecordName::Owner, true, OWNER).unwrap();
    let key = Owner::recovery(group::EPOCH + 1).seed();
    let first = g.copy_of_host(1, &Recoveries::new(Some(&key))).unwrap();
    g.records[HOST].write(RecordName::KeptCopy, false, first.record()).unwrap();
    for d in devices {
        g.start(*d).unwrap();
    }
    g.settle();
    (g, key)
}

fn means(g: &Group<'_>, device: usize) -> Means {
    let Parts { key, log, .. } = g.parts(device);
    Means { key, log, diagnostics: Diagnostics::Debug, says: PHONE }
}

fn kept(records: &MemoryRecords) -> Vec<Stored> {
    records.clone().load().unwrap()
}

/// A recovery key that was typed from its sheet.
fn paper(seed: &Seed) -> Key {
    Key { seed: seed.clone(), place: None }
}

fn offer(g: &Group<'_>, device: usize, copy: Held, key: &Seed) -> Result<Offer, Error> {
    look(g.now, means(g, device), &kept(&g.records[device]), copy, paper(key))
}

/// Some new owner key.
fn any() -> Box<OwnerKey> {
    Box::new(OwnerKey::random().unwrap())
}

/// What the owner has after a move.
struct New {
    owner: OwnerKey,
    recovery: Recovery,
}

/// Everything of a move but the last step.
fn sign(g: &Group<'_>, device: usize, offer: &Offer, without: &[usize]) -> Result<(Moved, New), Error> {
    sign_again(g, device, offer, &[], without)
}

/// The same when lost devices moved the group before and made the recovery keys
/// `again`.
fn sign_again(
    g: &Group<'_>,
    device: usize,
    offer: &Offer,
    again: &[&Seed],
    without: &[usize],
) -> Result<(Moved, New), Error> {
    let (recovery, _) = Recovery::random().unwrap();
    let without: Vec<_> = without.iter().map(|d| g.ids[*d]).collect();
    let kept = kept(&g.records[device]);
    let again: Vec<_> = again.iter().map(|k| paper(k)).collect();
    let owner = OwnerKey::random().unwrap();
    let signs = Box::new(OwnerKey::of(owner.private(), owner.public_key()).unwrap());
    let moved = offer.take(g.now, means(g, device), &kept, &again, signs, &recovery, &without, "Phone")?;
    Ok((moved, New { owner, recovery }))
}

/// Moves the group of `from` to `device`, which starts as the host.
fn take(g: &mut Group<'_>, from: usize, device: usize, key: &Seed, without: &[usize]) -> New {
    let copy = held(g, from);
    take_copy(g, copy, device, key, without)
}

/// The same with this copy.
fn take_copy(g: &mut Group<'_>, copy: Held, device: usize, key: &Seed, without: &[usize]) -> New {
    take_again(g, copy, device, key, &[], without)
}

/// The same when lost devices moved the group before and made the recovery keys
/// `again`.
fn take_again(g: &mut Group<'_>, copy: Held, device: usize, key: &Seed, again: &[&Seed], without: &[usize]) -> New {
    let on = g.members[device].is_some();
    g.members[device] = None;
    let offer = offer(g, device, copy, key).unwrap();
    let (moved, new) = sign_again(g, device, &offer, again, without).unwrap();
    moved.keep(&mut g.records[device], OWNER).unwrap();
    if on {
        g.start(device).unwrap();
        g.settle();
    }
    new
}

/// The copy of the group that a device keeps on its disk.
fn held(g: &Group<'_>, device: usize) -> Held {
    let kept = kept(&g.records[device]);
    let (_, record) = kept.iter().find(|(n, _)| *n == RecordName::KeptCopy).expect("it keeps a copy");
    Held::read(record).unwrap()
}

/// Whether the copy knows this recovery key, and whether as a used one.
fn knows(held: &Held, key: &Seed) -> (bool, bool) {
    let name = Opens::of(key).name();
    (held.knows(&name), held.is_used(&name))
}

/// The former recovery keys in the copy, and where they are.
fn former(held: &Held) -> Vec<([u8; NAME], Option<Place>)> {
    held.recoveries.former().iter().map(|f| (f.name, f.place)).collect()
}

const PRESENT: (bool, bool) = (true, false);
const USED: (bool, bool) = (true, true);

/// The names of the records of a device.
fn names(g: &Group<'_>, device: usize) -> Vec<RecordName> {
    kept(&g.records[device]).iter().map(|(n, _)| *n).collect()
}

/// The devices are in the same state of a group, `host` as its host, and
/// exchange.
fn together(g: &mut Group<'_>, host: usize, devices: &[usize]) {
    let is = g.member(host).standing();
    assert_eq!(is.role, Role::Host);
    for d in devices.iter().filter(|d| **d != host) {
        let s = g.member(*d).standing();
        assert_eq!((s.role, s.group, s.ready), (Role::Member, is.group, true), "{d}: {}", g.log(*d));
        for gone in [RecordName::Owner, RecordName::GroupCopy, RecordName::Devices, RecordName::NextSettings] {
            assert!(!names(g, *d).contains(&gone), "{d} has the {gone}");
        }
    }
    exchanges(g, devices);
}

fn refused(r: Result<impl Sized, Error>, why: Refused) -> Error {
    let e = r.err().expect("the group is not taken");
    assert!(matches!(&e, Error::NotMoved { why: w, .. } if *w == why), "{e:?}");
    assert_eq!((e.code().as_str(), e.kind()), (why.code(), Kind::Refused));
    e
}

/// Each device that is on gets what the others copy.
fn exchanges(g: &mut Group<'_>, devices: &[usize]) {
    for from in devices {
        let text = format!("from {from} at {}", g.now);
        g.copy(*from, &text);
        g.settle();
        for to in devices {
            assert_eq!(g.shown(*to).as_deref(), Some(text.as_str()), "{to} from {from}: {}", g.log(*to));
        }
        g.now += 2_000;
    }
}

const ALL: [usize; 4] = [HOST, ONE, TWO, OUTSIDE];
const HOUR: u64 = 3_600_000;
const DAY: u64 = 24 * HOUR;

#[test]
fn a_member_takes_the_group_and_the_host_becomes_a_member() {
    let (mut g, key) = group(&ALL);
    exchanges(&mut g, &ALL);
    let before = g.member(ONE).standing();
    let new = take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    let after = g.member(ONE).standing();
    assert_eq!(after.group, (before.group.0 + 1, 1));
    assert!(after.boots > before.boots + 1, "{} starts after {}", after.boots, before.boots);
    together(&mut g, ONE, &ALL);
    // The owner key is a new one: neither the used recovery key nor the owner key
    // of before changes the group.
    let now = g.now;
    let two = g.ids[TWO];
    for other in [OwnerKey::of_seed(&key).unwrap(), Owner::of(before.group.0).signer()] {
        let e = g.member(ONE).remove(now, Box::new(other), &[two]).unwrap_err();
        assert!(e.details().contains("CPB_CHECK_OWNER_KEY"), "{}", e.details());
    }
    g.member(ONE).remove(now, Box::new(new.owner), &[two]).unwrap();
    g.pass(60_000);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::Removed)));
    together(&mut g, ONE, &[HOST, ONE, OUTSIDE]);
}

#[test]
fn a_device_whose_key_is_outside_takes_the_group() {
    let (mut g, key) = group(&ALL);
    take(&mut g, HOST, OUTSIDE, &key, &[]);
    g.pass(60_000);
    together(&mut g, OUTSIDE, &ALL);
}

/// A device that holds its key outside may refuse to sign, or wait for the
/// person: the move does not need its signature.
#[test]
fn the_move_waits_for_no_signature_of_the_device_key() {
    for says in [Says::No, Says::Nothing, Says::Locked] {
        let (mut g, key) = group(&ALL);
        *g.element.lock().unwrap() = says;
        take(&mut g, HOST, OUTSIDE, &key, &[]);
        *g.element.lock().unwrap() = Says::Again;
        g.pass(11 * 60_000);
        together(&mut g, OUTSIDE, &ALL);
    }
}

/// The device key of the host refuses once, right after the removal: the
/// certificate of the group is made later, and a device that starts gets it.
#[test]
fn a_certificate_the_host_did_not_sign_is_made_later() {
    let certificate = |g: &Group<'_>| {
        let name = RecordName::Bus { kind: RecordKind::GroupStateCertificate.value(), index: 0 };
        kept(&g.records[OUTSIDE]).into_iter().find(|(n, _)| *n == name).unwrap().1
    };
    let (mut g, key) = group(&ALL);
    let new = take(&mut g, HOST, OUTSIDE, &key, &[]);
    g.pass(60_000);
    let (before, now, one) = (certificate(&g), g.now, g.ids[ONE]);
    *g.element.lock().unwrap() = Says::No;
    g.member(OUTSIDE).remove(now, Box::new(new.owner), &[one]).unwrap();
    g.member(OUTSIDE).drive(now).unwrap();
    *g.element.lock().unwrap() = Says::Yes;
    g.settle();
    assert!(certificate(&g) == before, "it was refused");
    g.pass(2 * 60_000);
    assert!(certificate(&g) != before, "{}", g.log(OUTSIDE));
    g.start(TWO).unwrap();
    g.settle();
    assert_eq!(g.member(TWO).waiting(), None, "{}", g.log(TWO));
    exchanges(&mut g, &[OUTSIDE, TWO]);
}

/// The same, and the next session begins before the host makes the certificate again:
/// the record of that session is not the one of the certificate.
#[test]
fn a_certificate_the_host_did_not_sign_outlives_its_session() {
    let (mut g, key) = group(&ALL);
    let new = take(&mut g, HOST, OUTSIDE, &key, &[]);
    let boots = g.member(OUTSIDE).standing().boots;
    g.pass(HOUR - 30_000);
    assert_eq!(g.member(OUTSIDE).standing().boots, boots);
    let (now, one) = (g.now, g.ids[ONE]);
    *g.element.lock().unwrap() = Says::No;
    g.member(OUTSIDE).remove(now, Box::new(new.owner), &[one]).unwrap();
    g.member(OUTSIDE).drive(now).unwrap();
    *g.element.lock().unwrap() = Says::Yes;
    g.pass(3 * 60_000);
    assert!(g.member(OUTSIDE).standing().boots > boots);
    g.start(TWO).unwrap();
    g.settle();
    assert_eq!(g.member(TWO).waiting(), None, "{}", g.log(OUTSIDE));
    exchanges(&mut g, &[OUTSIDE, TWO]);
}

/// The same, and the next change brings the certificate before its time: the host makes
/// no other one.
#[test]
fn a_certificate_that_the_next_change_brought_is_not_made_again() {
    let certificate = |g: &Group<'_>| {
        let name = RecordName::Bus { kind: RecordKind::GroupStateCertificate.value(), index: 0 };
        kept(&g.records[OUTSIDE]).into_iter().find(|(n, _)| *n == name).unwrap().1
    };
    let (mut g, key) = group(&ALL);
    let New { owner, .. } = take(&mut g, HOST, OUTSIDE, &key, &[]);
    g.pass(60_000);
    let before = certificate(&g);
    for (device, says) in [(ONE, Says::No), (TWO, Says::Yes)] {
        let (now, id) = (g.now, g.ids[device]);
        *g.element.lock().unwrap() = says;
        let signs = OwnerKey::of(owner.private(), owner.public_key()).unwrap();
        g.member(OUTSIDE).remove(now, Box::new(signs), &[id]).unwrap();
        g.settle();
        assert_eq!(certificate(&g) == before, says == Says::No);
    }
    let made = certificate(&g);
    g.pass(3 * 60_000);
    assert!(certificate(&g) == made, "{}", g.log(OUTSIDE));
}

/// An owner key whose person refuses. The device key signs what it was asked for
/// before at that moment, and the disk does not take the record of it.
struct Refuses {
    key: OwnerKey,
    element: Arc<Mutex<Says>>,
    records: MemoryRecords,
}

impl Signer for Refuses {
    fn public_key(&self) -> &[u8] {
        self.key.public_key()
    }

    fn begin(&mut self, request: u32, purpose: &'static str, content: &[u8]) {
        self.key.begin(request, purpose, content);
        *self.element.lock().unwrap() = Says::Yes;
        self.records.slip(0, 28);
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        self.key.ready().map(|(request, _)| (request, None))
    }
}

/// A record fails while the person refuses a change, and it is the certificate of
/// the change before: nobody is told that the refused one goes on by itself.
#[test]
fn a_refused_change_is_not_said_to_go_on() {
    let (mut g, key) = group(&ALL);
    let New { owner, .. } = take(&mut g, HOST, OUTSIDE, &key, &[]);
    g.pass(60_000);
    let (now, one, two) = (g.now, g.ids[ONE], g.ids[TWO]);
    *g.element.lock().unwrap() = Says::Nothing;
    let signs = OwnerKey::of(owner.private(), owner.public_key()).unwrap();
    g.member(OUTSIDE).remove(now, Box::new(signs), &[one]).unwrap();
    let refuses = Refuses { key: owner, element: g.element.clone(), records: g.records[OUTSIDE].clone() };
    let e = g.member(OUTSIDE).remove(now, Box::new(refuses), &[two]).unwrap_err();
    assert!(!g.records[OUTSIDE].slips(), "a record failed");
    assert_eq!(e.code(), "records/full", "{e:?}");
    g.pass(2 * 60_000);
    assert_eq!(g.member(TWO).waiting(), None, "{}", g.log(TWO));
    exchanges(&mut g, &[HOST, OUTSIDE, TWO]);
}

/// The host is told to remove a device, starts again, and its key waits for the person
/// before it signs its announcement. The question of the removed device comes meanwhile,
/// and is answered after that. The answer is lost: the next question is answered too.
#[test]
fn a_question_that_comes_before_the_host_announced_itself_is_answered_again() {
    let (mut g, key) = group(&ALL);
    let new = take(&mut g, HOST, OUTSIDE, &key, &[]);
    g.pass(60_000);
    together(&mut g, OUTSIDE, &ALL);
    let (now, host, one) = (g.now, g.ids[OUTSIDE], g.ids[ONE]);
    g.net.part(host, one, true);
    g.member(OUTSIDE).remove(now, Box::new(new.owner), &[one]).unwrap();
    g.pass(1_000);

    g.stop(OUTSIDE);
    *g.element.lock().unwrap() = Says::Nothing;
    g.start(OUTSIDE).unwrap();
    g.net.hold();
    g.net.part(host, one, false);
    let (mut asked, mut answered) = (0, 0);
    for n in 0..100 {
        if n == 50 {
            assert!(asked > 0 && answered == 0, "{asked}, {answered}: {}", g.log(OUTSIDE));
            *g.element.lock().unwrap() = Says::Yes;
        }
        g.net.greets(one, host);
        g.pass(100);
        for m in g.net.take_held() {
            asked += usize::from((m.from, m.to) == (one, host) && announces(&m.bytes));
            if (m.from, m.to) == (host, one) && m.bytes[2] == MessageKind::KeyNotInGroup.value() {
                answered += 1;
                if answered == 1 {
                    continue;
                }
            }
            g.net.deliver(&m);
        }
    }
    assert!(answered > 0, "{}", g.log(OUTSIDE));
    g.net.release(false);
    g.pass(2 * 60_000);
    assert_eq!(g.member(ONE).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{}", g.log(OUTSIDE));
}

/// The message that brings a device into the moved group is lost on the way.
/// The bus makes it once for each session of the device, and a session lasts a
/// day.
#[test]
fn a_device_hears_of_the_move_although_the_word_of_it_was_lost() {
    let (mut g, key) = group(&ALL);
    g.stop(ONE);
    take(&mut g, HOST, ONE, &key, &[]);
    g.net.hold();
    g.start(ONE).unwrap();
    let mut lost = Vec::new();
    for _ in 0..60 {
        for m in g.members.iter_mut().flatten() {
            m.drive(g.now).unwrap();
        }
        for m in g.net.take_held() {
            let line = m.from == g.ids[ONE] && m.bytes[2] == MessageKind::HostLine.value();
            if line && !lost.contains(&m.to) {
                lost.push(m.to);
            } else {
                g.net.deliver(&m);
            }
        }
        g.now += 100;
    }
    assert_eq!(lost.len(), 3);
    g.net.release(false);
    g.pass(60_000);
    together(&mut g, ONE, &ALL);
}

/// The main device is lost, and the person takes it out of the group. When it
/// is found, it hears that it was removed.
#[test]
fn a_lost_host_that_is_taken_out_hears_so_when_it_is_found() {
    let (mut g, key) = group(&ALL);
    g.stop(HOST);
    take(&mut g, HOST, ONE, &key, &[HOST]);
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO, OUTSIDE]);
    g.pass(30 * DAY);
    g.start(HOST).unwrap();
    g.pass(11 * 60_000);
    assert_eq!(g.member(HOST).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{}", g.log(HOST));
    together(&mut g, ONE, &[ONE, TWO, OUTSIDE]);
}

/// The same when its disk is full from some record on of what it hears, for longer than
/// a session lasts: it goes on, and hears it once the disk takes the rest.
#[test]
fn a_lost_host_whose_disk_is_full_hears_that_it_was_taken_out() {
    for at in 0.. {
        let (mut g, key) = group(&[HOST, ONE]);
        g.stop(HOST);
        take(&mut g, HOST, ONE, &key, &[HOST]);
        g.pass(60_000);
        g.start(HOST).unwrap();
        g.records[HOST].slip(at, 28);
        for _ in 0..600 {
            if g.records[HOST].slips() {
                g.pass(100);
            }
        }
        if g.records[HOST].slips() {
            assert!(at > 3, "it makes {at} changes of records");
            return;
        }
        g.records[HOST].fail(Some(28));
        g.pass(2 * HOUR);
        g.records[HOST].fail(None);
        g.pass(11 * 60_000);
        assert_eq!(g.member(HOST).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{at}: {}", g.log(HOST));
    }
}

/// A main device that was off during the move comes back a month later as a
/// member.
#[test]
fn a_host_that_was_off_comes_back_as_a_member() {
    let (mut g, key) = group(&ALL);
    g.stop(HOST);
    take(&mut g, HOST, ONE, &key, &[]);
    g.pass(30 * DAY);
    g.start(HOST).unwrap();
    g.pass(11 * 60_000);
    together(&mut g, ONE, &ALL);
}

/// Two moves in a row, and a device and the first main device that slept
/// through both.
#[test]
fn devices_that_slept_through_two_moves_come_along() {
    let (mut g, key) = group(&ALL);
    g.stop(HOST);
    g.stop(OUTSIDE);
    let first = take(&mut g, HOST, ONE, &key, &[]);
    g.pass(2 * DAY);
    take(&mut g, ONE, TWO, &first.recovery.seed, &[]);
    g.pass(2 * DAY);
    together(&mut g, TWO, &[ONE, TWO]);
    g.start(HOST).unwrap();
    g.start(OUTSIDE).unwrap();
    g.pass(11 * 60_000);
    together(&mut g, TWO, &ALL);
}

/// The group goes to a second device and back to the first main device.
#[test]
fn the_group_comes_back_to_its_first_host() {
    let (mut g, key) = group(&ALL);
    let first = take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    take(&mut g, ONE, HOST, &first.recovery.seed, &[]);
    g.pass(60_000);
    together(&mut g, HOST, &ALL);
}

/// The person sees who is in the copy before anything is signed, and exactly
/// that is signed.
#[test]
fn the_person_sees_the_devices_that_are_signed() {
    let (mut g, key) = group(&ALL);
    let copy = || held(&g, HOST);
    let offer = offer(&g, ONE, copy(), &key).unwrap();
    let devices = offer.devices();
    assert_eq!(devices.iter().map(|d| d.id).collect::<Vec<_>>(), g.ids);
    assert_eq!(devices.iter().map(|d| d.me).collect::<Vec<_>>(), [false, true, false, false]);
    assert_eq!(devices.iter().map(|d| d.host).collect::<Vec<_>>(), [true, false, false, false]);
    assert!(devices.iter().all(|d| !d.name.is_empty()) && !offer.older());
    // Neither this device nor one that is not there goes.
    for id in [g.ids[ONE], DeviceId([9; 32])] {
        let (recovery, _) = Recovery::random().unwrap();
        let taken = offer.take(1, means(&g, ONE), &kept(&g.records[ONE]), &[], any(), &recovery, &[id], "");
        assert_eq!(taken.err().unwrap().code(), "devices/unknown");
    }
    let (moved, _) = sign(&g, ONE, &offer, &[TWO, TWO]).unwrap();
    moved.keep(&mut g.records[ONE], OWNER).unwrap();
    g.start(ONE).unwrap();
    let names = |g: &mut Group<'_>| {
        let mut names: Vec<_> = g.member(ONE).devices().into_iter().map(|d| (d.peer.id, d.peer.name)).collect();
        names.sort_unstable();
        names
    };
    let mut signed: Vec<_> =
        devices.iter().filter(|d| !d.me && d.id != g.ids[TWO]).map(|d| (d.id, d.name.clone())).collect();
    signed.sort_unstable();
    assert_eq!(names(&mut g), signed);
}

/// Every device knows by its records which recovery key on a YubiKey is the
/// one of its group.
#[test]
fn the_records_name_the_recovery_key() {
    let (mut g, key) = group(&ALL);
    let named = |g: &Group<'_>| ALL.map(|d| tag(&kept(&g.records[d])));
    let first = take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    together(&mut g, ONE, &ALL);
    assert_eq!(first.recovery.tag().len(), 16);
    assert_eq!(named(&g), ALL.map(|_| Some(first.recovery.tag())));
    let new = take(&mut g, ONE, TWO, &first.recovery.seed, &[]);
    g.pass(60_000);
    together(&mut g, TWO, &ALL);
    assert_ne!(new.recovery.tag(), first.recovery.tag());
    assert_eq!(named(&g), ALL.map(|_| Some(new.recovery.tag())));
    assert_eq!(tag(&[]), None);
}

/// Until the last step nobody and nothing knows of the move: not the network,
/// the disk or the log, and the device goes on as it was.
#[test]
fn a_move_that_is_given_up_leaves_no_trace() {
    let (mut g, key) = group(&ALL);
    let before = kept(&g.records[ONE]);
    let boots = g.member(ONE).standing().boots;
    let (sent, said) = (g.net.sent(), g.logs[ONE].lock().unwrap().len());
    let offer = offer(&g, ONE, held(&g, HOST), &key).unwrap();
    let (moved, new) = sign(&g, ONE, &offer, &[HOST]).unwrap();
    assert_eq!((g.net.sent(), kept(&g.records[ONE])), (sent, before));
    for line in &g.logs[ONE].lock().unwrap()[said..] {
        assert!(line.starts_with("move: "), "{line}");
        let hex = line.split(|c: char| !c.is_ascii_hexdigit()).map(str::len).max();
        assert!(hex.unwrap_or_default() <= 16, "{line}");
    }
    drop(moved);
    drop(new);
    // It went on all the time, and also starts again.
    exchanges(&mut g, &ALL);
    g.start(ONE).unwrap();
    g.settle();
    assert!(g.member(ONE).standing().boots > boots);
    together(&mut g, HOST, &ALL);
    // The recovery key is good still, on another device.
    take(&mut g, HOST, TWO, &key, &[]);
    g.pass(60_000);
    together(&mut g, TWO, &ALL);
}

/// The device went on after the group was signed: what is signed does not
/// follow from where it is.
#[test]
fn what_is_signed_does_not_replace_records_that_changed_since() {
    let (mut g, key) = group(&ALL);
    let offer = offer(&g, ONE, held(&g, HOST), &key).unwrap();
    let (moved, _) = sign(&g, ONE, &offer, &[]).unwrap();
    // One start more is enough.
    g.start(ONE).unwrap();
    g.settle();
    let now = kept(&g.records[ONE]);
    refused(moved.keep(&mut g.records[ONE], OWNER), Refused::Changed);
    assert_eq!(kept(&g.records[ONE]), now);
    let (moved, _) = sign(&g, ONE, &offer, &[]).unwrap();
    moved.keep(&mut g.records[ONE], OWNER).unwrap();
    g.start(ONE).unwrap();
    g.pass(60_000);
    together(&mut g, ONE, &ALL);
}

/// The host changes the group while the person looks at its devices.
#[test]
fn a_group_that_changes_meanwhile_is_shown_again() {
    let (mut g, key) = group(&ALL);
    let before = held(&g, HOST);
    let shown = offer(&g, ONE, before.clone(), &key).unwrap();
    g.remove(TWO).unwrap();
    g.pass(60_000);
    refused(sign(&g, ONE, &shown, &[]), Refused::Changed);
    // The copy of before says so, and that of the live host has the change.
    assert!(offer(&g, ONE, before, &key).unwrap().older());
    let fresh = offer(&g, ONE, held(&g, HOST), &key).unwrap();
    assert!(!fresh.older() && fresh.devices().iter().all(|d| d.id != g.ids[TWO]));
    let (moved, _) = sign(&g, ONE, &fresh, &[]).unwrap();
    moved.keep(&mut g.records[ONE], OWNER).unwrap();
    g.start(ONE).unwrap();
    g.pass(60_000);
    together(&mut g, ONE, &[HOST, ONE, OUTSIDE]);
}

#[test]
fn a_wrong_key_or_copy_changes_nothing() {
    let (mut g, key) = group(&ALL);
    let before: Vec<_> = g.records.iter().map(kept).collect();
    let copy = |g: &Group<'_>| held(g, HOST);
    let owner = Owner::of(group::EPOCH + 1).seed();
    for wrong in [secret(&[7; SEED]), owner] {
        let e = refused(offer(&g, ONE, copy(&g), &wrong), Refused::Key);
        assert!(e.details().contains("CPB_CHECK_RECOVERY_KEY"), "{}", e.details());
    }
    // The main device takes no copy, with or without its key.
    refused(offer(&g, HOST, copy(&g), &key), Refused::Host);
    // A copy with one bit turned, wherever that is.
    let whole = held(&g, HOST);
    let length = whole.group().len();
    for at in (0..length).step_by(length / 60) {
        let mut turned = whole.group().to_vec();
        turned[at] ^= 1;
        let turned = Held::new(whole.edition, 1, &whole.settings, &whole.recoveries, &turned).unwrap();
        let e = offer(&g, ONE, turned, &key).err().unwrap_or_else(|| panic!("the bit at {at}"));
        assert!(matches!(e, Error::NotMoved { .. }), "the bit at {at}: {e:?}");
    }
    // A group of somebody else.
    let theirs = MemoryRecords::default();
    let parts = Parts { records: Box::new(theirs.clone()), transport: Box::new(Nowhere), ..g.parts(ONE) };
    let made = create(1, parts, Box::new(OwnerKey::random().unwrap()), "theirs", PHONE).unwrap();
    let known = Recoveries::new(Some(&made.recovery.seed));
    let copy = Held::of_host(&kept(&theirs), made.state.into(), 0, &known).unwrap().unwrap();
    refused(offer(&g, ONE, copy, &made.recovery.seed), Refused::Other);
    assert_eq!(g.records.iter().map(kept).collect::<Vec<_>>(), before);
    together(&mut g, HOST, &ALL);
}

/// After a move the recovery key of before opens the group nowhere, and
/// neither does its old copy on a device that heard of the move.
#[test]
fn a_used_recovery_key_opens_nothing() {
    let (mut g, key) = group(&ALL);
    let old = held(&g, HOST);
    let new = take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    let copy = || held(&g, ONE);
    refused(offer(&g, TWO, copy(), &key), Refused::Key);
    refused(offer(&g, TWO, old, &key), Refused::Other);
    refused(offer(&g, ONE, copy(), &new.recovery.seed), Refused::Host);
    assert!(offer(&g, TWO, copy(), &new.recovery.seed).is_ok());
    // The copy of the new main device says of the key that it was used.
    assert_eq!((knows(&copy(), &key), knows(&copy(), &new.recovery.seed)), (USED, PRESENT));
}

/// The new main device is lost before another device has its copy of the group,
/// and the used recovery key alone moves the group once more with an old copy, on
/// a device that did not hear of the first move. Nothing can stop it. Who heard
/// of the first move does not follow, also when the lost one is found; who did
/// not is in the group again.
#[test]
fn a_second_move_with_a_used_key_leaves_out_who_heard_of_the_first() {
    let (mut g, key) = group(&ALL);
    let old = held(&g, HOST);
    g.stop(HOST);
    g.stop(OUTSIDE);
    take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO]);
    g.stop(ONE);

    take_copy(&mut g, old, OUTSIDE, &key, &[]);
    g.start(OUTSIDE).unwrap();
    g.start(HOST).unwrap();
    g.pass(60_000);
    together(&mut g, OUTSIDE, &[HOST, OUTSIDE]);
    // The one left behind has the old host still, and says for how long it did
    // not meet it.
    g.pass(4 * DAY);
    let now = g.now;
    let two = g.member(TWO);
    let host = two.devices().into_iter().find(|d| d.peer.host).map(|d| (d.peer.id, d.near));
    assert_eq!(two.waiting(), Some(Waiting::Host));
    assert!(two.met(now).unwrap().1 >= 3, "{:?}", two.met(now));
    assert_eq!(host, Some((g.ids[ONE], false)));

    // The lost one comes back, and there are two groups.
    g.start(ONE).unwrap();
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO]);
    together(&mut g, OUTSIDE, &[HOST, OUTSIDE]);
}

/// The same with both recovery keys: the one that moved the group and the one
/// that the lost device made. Every device is in one group again, whether it
/// heard of the first move or not, and the lost one comes back as a member.
#[test]
fn a_move_is_repeated_with_both_recovery_keys() {
    let (mut g, key) = group(&ALL);
    let old = held(&g, HOST);
    g.stop(HOST);
    g.stop(OUTSIDE);
    let first = take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO]);
    g.stop(ONE);
    // Who heard of the first move cannot repeat it with the copy of before.
    refused(offer(&g, TWO, old.clone(), &key), Refused::Other);

    let again = first.recovery.seed;
    let before = old.edition.epoch;
    let second = take_again(&mut g, old, OUTSIDE, &key, &[&again], &[]);
    g.start(OUTSIDE).unwrap();
    g.pass(60_000);
    assert_eq!(g.member(OUTSIDE).standing().group, (before + 2, 1), "one epoch for each owner key update");
    together(&mut g, OUTSIDE, &[TWO, OUTSIDE]);
    g.start(HOST).unwrap();
    g.start(ONE).unwrap();
    g.pass(60_000);
    together(&mut g, OUTSIDE, &ALL);

    // Both keys are used, and the next move is with the newest one.
    let copy = held(&g, TWO);
    let newest = &second.recovery.seed;
    assert_eq!((knows(&copy, &key), knows(&copy, &again), knows(&copy, newest)), (USED, USED, PRESENT));
    assert_eq!(former(&copy), [&key, &again].map(|k| (Opens::of(k).name(), None)));
    take(&mut g, TWO, ONE, newest, &[]);
    g.pass(60_000);
    together(&mut g, ONE, &ALL);
}

/// Two hosts in a row are lost before another device had their copies: the
/// third makes both moves again and then its own. Every device comes along, the
/// one that knows of one of them as well as the one that knows of both, and so
/// do the lost ones when they are found.
#[test]
fn a_move_is_repeated_after_two_lost_hosts() {
    for slept in [false, true] {
        let (mut g, key) = group(&ALL);
        let old = held(&g, HOST);
        g.stop(HOST);
        g.stop(OUTSIDE);
        let first = take(&mut g, HOST, ONE, &key, &[]).recovery.seed;
        g.pass(60_000);
        together(&mut g, ONE, &[ONE, TWO]);
        g.stop(ONE);
        if slept {
            g.stop(TWO);
        }
        let second = take_again(&mut g, old.clone(), OUTSIDE, &key, &[&first], &[]).recovery.seed;
        g.start(OUTSIDE).unwrap();
        g.pass(60_000);
        if !slept {
            together(&mut g, OUTSIDE, &[TWO, OUTSIDE]);
        }
        g.stop(OUTSIDE);

        // A new device, which none of them knows.
        g.records[HOST] = MemoryRecords::default();
        let before = old.edition.epoch;
        let third = take_again(&mut g, old, HOST, &key, &[&first, &second], &[HOST]);
        g.start(HOST).unwrap();
        g.ids[HOST] = g.member(HOST).standing().me.unwrap();
        g.start(HOST).unwrap();
        if slept {
            g.start(TWO).unwrap();
        }
        g.pass(60_000);
        assert_eq!(g.member(HOST).standing().group, (before + 3, 1));
        together(&mut g, HOST, &[HOST, TWO]);
        g.start(ONE).unwrap();
        g.start(OUTSIDE).unwrap();
        g.pass(60_000);
        together(&mut g, HOST, &ALL);
        let copy = held(&g, TWO);
        let used = [&key, &first, &second].map(|k| knows(&copy, k));
        assert_eq!((used, knows(&copy, &third.recovery.seed)), ([USED; 3], PRESENT));
    }
}

/// A move that did not get to its end is made again on another device, whether the
/// used recovery key confirmed an owner key in it or signed the owner key update
/// alone. Nothing of it left the device, so the group does not need the key that
/// it made, and takes it all the same.
#[test]
fn a_move_that_was_not_finished_is_made_again() {
    for (confirmed, again) in [(false, false), (false, true), (true, false), (true, true)] {
        let (mut g, key) = group(&ALL);
        let old = held(&g, HOST);
        let first = offer(&g, ONE, old.clone(), &key).unwrap();
        let (made, _) = Recovery::random().unwrap();
        // The recovery key that begins an epoch is no owner key of it: the bus says
        // so when the update is signed and before the owner key is confirmed.
        let owner = if confirmed { OwnerKey::random() } else { OwnerKey::of_seed(&key) };
        let (owner, before) = (Box::new(owner.unwrap()), kept(&g.records[ONE]));
        let signed = first.take(g.now, means(&g, ONE), &before, &[], owner, &made, &[], "Phone");
        match signed {
            Ok(moved) if confirmed => drop(moved),
            Err(e) if !confirmed => assert!(e.details().contains("CPB_CHECK_OWNER_KEY"), "{}", e.details()),
            other => panic!("{:?}", other.err()),
        }
        assert_eq!(kept(&g.records[ONE]), before);
        together(&mut g, HOST, &ALL);

        let more = [&made.seed];
        let next = take_again(&mut g, old, OUTSIDE, &key, if again { &more } else { &[] }, &[]);
        g.pass(60_000);
        together(&mut g, OUTSIDE, &ALL);
        let (now, two) = (g.now, g.ids[TWO]);
        g.member(OUTSIDE).remove(now, Box::new(next.owner), &[two]).unwrap();
        g.pass(60_000);
        together(&mut g, OUTSIDE, &[HOST, ONE, OUTSIDE]);
    }
}

/// What the lost host changed is in no copy of before: a device that it removed
/// is in the list again, as one that it let in is not.
#[test]
fn a_repeated_move_knows_nothing_of_what_the_lost_host_changed() {
    let (mut g, key) = group(&ALL);
    let old = held(&g, HOST);
    g.stop(HOST);
    g.stop(OUTSIDE);
    let first = take(&mut g, HOST, ONE, &key, &[]);
    let (now, two) = (g.now, g.ids[TWO]);
    g.member(ONE).remove(now, Box::new(first.owner), &[two]).unwrap();
    g.pass(60_000);
    g.stop(ONE);
    let offer = offer(&g, OUTSIDE, old, &key).unwrap();
    assert!(offer.devices().iter().any(|l| l.id == two));
}

/// The recovery key that is on a YubiKey, and the ones before it, until the
/// person is rid of them.
#[test]
fn the_copy_knows_where_the_recovery_keys_are() {
    let place = |slot| Some(Place { serial: 11, slot, key: [slot; 32] });
    let [a, b, c] = [1, 2, 3].map(|n| secret(&[n; SEED]));
    let of = |known: &Recoveries| {
        let copy = Held::new(Edition { epoch: 1, state: 2 }, 3, &Settings::default(), known, b"the group").unwrap();
        assert_eq!(Held::read(copy.record()).unwrap(), copy);
        former(&copy)
    };
    let name = |k: &Seed| Opens::of(k).name();
    let known = Recoveries::new(Some(&a)).on_yubikey(place(0x95));
    assert_eq!(of(&known), []);
    // The first one was typed from its sheet, and is on the YubiKey as well.
    let known = known.moved(&a, None, Some(&b)).on_yubikey(place(0x94));
    assert_eq!(of(&known), [(name(&a), place(0x95))]);
    let known = known.moved(&b, None, Some(&c));
    assert_eq!(of(&known), [(name(&a), place(0x95)), (name(&b), place(0x94))]);
    let left = known.gone(&name(&a)).unwrap();
    assert_eq!(of(&left), [(name(&b), place(0x94))]);
    assert_eq!((left.gone(&name(&a)), left.gone(&name(&c))), (None, None));
}

/// The host forgets a former key that is gone, at once and for good, and the
/// next change takes that to the others.
#[test]
fn a_former_recovery_key_is_gone() {
    let (mut g, key) = group(&ALL);
    let new = take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    let name = Opens::of(&key).name();
    assert_eq!((former(&held(&g, ONE)), former(&held(&g, TWO))), (vec![(name, None)], vec![(name, None)]));
    let m = g.member(ONE);
    assert_eq!(m.recovery_key_gone(&[7; NAME]), Ok(false));
    assert_eq!((m.recovery_key_gone(&name), m.recovery_key_gone(&name)), (Ok(true), Ok(false)));
    assert_eq!(former(&held(&g, ONE)), []);
    assert_eq!(knows(&held(&g, ONE), &key), USED, "it opens no copy all the same");
    let (now, out) = (g.now, g.ids[OUTSIDE]);
    g.member(ONE).remove(now, Box::new(new.owner), &[out]).unwrap();
    g.pass(60_000);
    assert_eq!(former(&held(&g, TWO)), []);
}

/// The host is lost: a member takes the group with the copy that another
/// member keeps, and the old copies on all devices give way to a new one.
#[test]
fn a_member_takes_the_group_with_the_copy_of_another_one() {
    let (mut g, key) = group(&ALL);
    let old = held(&g, TWO);
    assert!(ALL.iter().all(|d| held(&g, *d) == old), "every device keeps the same one");
    g.stop(HOST);
    let new = take_copy(&mut g, old.clone(), ONE, &key, &[HOST]);
    g.pass(60_000);
    let there = [ONE, TWO, OUTSIDE];
    together(&mut g, ONE, &there);
    let now = held(&g, ONE);
    assert!(now.edition > old.edition);
    for d in there {
        assert_eq!(held(&g, d), now, "{d}");
        assert_eq!((knows(&now, &key), knows(&now, &new.recovery.seed)), (USED, PRESENT));
        assert!(d == ONE || offer(&g, d, held(&g, TWO), &new.recovery.seed).is_ok());
    }
}

/// Every move leaves its copy everywhere, also on a device that was off: it
/// gets the one of now when it meets the host.
#[test]
fn each_move_replaces_the_copy_everywhere() {
    let (mut g, mut key) = group(&ALL);
    let mut used = Vec::new();
    let mut before = held(&g, HOST).edition;
    for (from, to) in [(HOST, ONE), (ONE, OUTSIDE), (OUTSIDE, HOST)] {
        g.stop(TWO);
        let copy = held(&g, TWO);
        let next = take_copy(&mut g, copy, to, &key, &[]).recovery.seed;
        used.push(std::mem::replace(&mut key, next));
        g.pass(60_000);
        assert_eq!(held(&g, TWO).edition, before, "it is off");
        g.start(TWO).unwrap();
        g.pass(60_000);
        together(&mut g, to, &ALL);
        let now = held(&g, to);
        assert!(now.edition > before, "{from} to {to}");
        assert!(now.made_ms > 0);
        assert!(used.iter().all(|u| knows(&now, u) == USED) && knows(&now, &key) == PRESENT);
        before = now.edition;
        for d in ALL {
            assert_eq!(held(&g, d), now, "{d}");
        }
    }
}

/// The host is lost right after it removed a device, and nobody else heard of
/// it: with the copy of before that device is in the group again, and nothing
/// can say so. The new main device removes it once more.
#[test]
fn a_copy_of_before_a_removal_brings_the_device_back() {
    let (mut g, key) = group(&ALL);
    for d in [ONE, TWO, OUTSIDE] {
        g.path(d, false);
    }
    g.remove(TWO).unwrap();
    g.pass(1_000);
    assert!(!g.listed(TWO));
    let old = held(&g, ONE);
    assert!(held(&g, HOST).edition > old.edition, "the host has the new one at once");
    g.stop(HOST);
    let offer = offer(&g, ONE, old.clone(), &key).unwrap();
    assert!(offer.devices().iter().any(|l| l.id == g.ids[TWO]) && !offer.older());
    for d in [ONE, TWO, OUTSIDE] {
        g.path(d, true);
    }
    let new = take_copy(&mut g, old.clone(), ONE, &key, &[HOST]);
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO, OUTSIDE]);
    let (now, two) = (g.now, g.ids[TWO]);
    g.member(ONE).remove(now, Box::new(new.owner), &[two]).unwrap();
    g.pass(60_000);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::Removed)));
    together(&mut g, ONE, &[ONE, OUTSIDE]);
}

/// The same when one device heard of the removal: it knows that the copy is of
/// before.
#[test]
fn a_device_that_heard_of_a_removal_knows_the_copy_is_older() {
    let (mut g, key) = group(&ALL);
    let old = held(&g, OUTSIDE);
    g.path(OUTSIDE, false);
    g.remove(TWO).unwrap();
    g.pass(1_000);
    let of = |g: &Group<'_>, d: usize| offer(g, d, old.clone(), &key).unwrap().older();
    assert_eq!((of(&g, ONE), of(&g, OUTSIDE)), (true, false));
}

/// A device that was removed cannot take the group back with the last copy,
/// whether it heard of it or not.
#[test]
fn a_removed_device_does_not_take_the_group() {
    let (mut g, key) = group(&[HOST, ONE, OUTSIDE]);
    g.start(TWO).unwrap();
    g.settle();
    g.stop(TWO);
    g.remove(TWO).unwrap();
    g.pass(60_000);
    let copy = |g: &Group<'_>| held(g, HOST);
    refused(offer(&g, TWO, copy(&g), &key), Refused::Removed);
    g.start(TWO).unwrap();
    g.pass(60_000);
    assert_eq!(g.member(TWO).waiting(), Some(Waiting::Stopped(StopReason::Removed)));
    refused(offer(&g, TWO, copy(&g), &key), Refused::Removed);
}

/// A new phone, in no group before, takes the group: it comes in by its name,
/// and every other device stays.
#[test]
fn a_device_in_no_group_takes_the_group() {
    let (mut g, key) = group(&[HOST, ONE, OUTSIDE]);
    g.remove(TWO).unwrap();
    g.settle();
    g.records[TWO] = MemoryRecords::default();
    let copy = held(&g, HOST);
    let offer = offer(&g, TWO, copy, &key).unwrap();
    let listed = offer.devices();
    let ids: Vec<_> = listed.iter().map(|l| l.id).collect();
    assert_eq!(ids.len(), 3);
    assert!([HOST, ONE, OUTSIDE].iter().all(|d| ids.contains(&g.ids[*d])) && !listed.iter().any(|l| l.me));
    assert!(!offer.older() && names(&g, TWO).is_empty(), "nothing is kept yet");
    let (moved, _) = sign(&g, TWO, &offer, &[]).unwrap();
    assert!(names(&g, TWO).is_empty());
    moved.keep(&mut g.records[TWO], OWNER).unwrap();

    // The network knows a device by its ID.
    g.start(TWO).unwrap();
    g.ids[TWO] = g.member(TWO).standing().me.unwrap();
    assert!(!ids.contains(&g.ids[TWO]));
    g.start(TWO).unwrap();
    g.settle();
    together(&mut g, TWO, &ALL);
    let is = g.ids[TWO];
    assert_eq!(g.member(TWO).devices().len(), 3);
    assert!(g.member(HOST).devices().iter().any(|d| d.peer.id == is && d.peer.name == "Phone"));
}

/// A device that is in no group has to have a name that others can show.
#[test]
fn a_new_device_without_a_name_takes_nothing() {
    let (mut g, key) = group(&[HOST]);
    g.remove(TWO).unwrap();
    g.records[TWO] = MemoryRecords::default();
    let copy = held(&g, HOST);
    let offer = offer(&g, TWO, copy, &key).unwrap();
    let (recovery, _) = Recovery::random().unwrap();
    let e = offer.take(g.now, means(&g, TWO), &[], &[], any(), &recovery, &[], "").err().unwrap();
    assert_eq!(e.code().as_str(), "devices/name");
    assert!(names(&g, TWO).is_empty());
}

/// The settings of the group go along, and the new host is no admin.
#[test]
fn the_settings_of_the_group_go_along() {
    let (mut g, key) = group(&ALL);
    let two = g.ids[TWO];
    g.set_lifetimes(Some(600_000), None).unwrap();
    g.set_admin(ONE, true).unwrap();
    g.set_admin(TWO, true).unwrap();
    g.set_copy(OUTSIDE, false).unwrap();
    g.settle();
    take(&mut g, HOST, ONE, &key, &[]);
    g.pass(60_000);
    for d in ALL {
        let s = g.member(d).settings().clone();
        assert_eq!((s.copy_ms, s.admins().collect()), (600_000, vec![two]), "{d}: {}", g.log(d));
        assert_eq!((s.says(g.ids[ONE]), s.lets_keep(g.ids[OUTSIDE])), (PHONE, false));
    }
}

/// The settings that belong to the copy go along, wherever they are: in the
/// copy, or on the device that takes the group. Others are taken from nobody.
#[test]
fn the_settings_that_were_signed_with_the_copy_go_along() {
    let (mut g, key) = group(&ALL);
    g.set_lifetimes(Some(600_000), None).unwrap();
    g.set_admin(TWO, true).unwrap();
    g.settle();
    let whole = held(&g, HOST);
    let others = Settings { number: u64::MAX >> 11, copy_ms: 60_000, ..whole.settings.clone() };
    let forged = Held::new(whole.edition, 1, &others, &whole.recoveries, whole.group()).unwrap();
    let takes = |g: &Group<'_>, copy: &Held| {
        let offer = offer(g, ONE, copy.clone(), &key).unwrap();
        let mut records = g.records[ONE].clone();
        let before = kept(&records);
        sign(g, ONE, &offer, &[]).unwrap().0.keep(&mut records, OWNER).unwrap();
        let settings = kept(&records).into_iter().find(|(n, _)| *n == RecordName::Settings).unwrap().1;
        records.replace(&before).unwrap();
        let settings = Settings::restore(&settings).unwrap();
        (offer.has_settings(), settings.copy_ms, settings.admins().count())
    };
    g.stop(ONE);
    let mine = kept(&g.records[ONE]).into_iter().find(|(n, _)| *n == RecordName::Settings).unwrap().1;
    assert_eq!(takes(&g, &forged), (true, 600_000, 1), "its own fit");
    for other in [others.keep(), b"broken".to_vec().into()] {
        g.records[ONE].write(RecordName::Settings, false, &other).unwrap();
        assert_eq!(takes(&g, &whole), (true, 600_000, 1), "those of the copy fit");
        // Without any the group is taken all the same.
        assert_eq!(takes(&g, &forged), (false, 300_000, 0));
    }
    g.records[ONE].write(RecordName::Settings, false, &mine).unwrap();
}

/// The person changed them after the copy was made, and the device that takes the
/// group heard of it: it knows a later state than the copy has, and says so.
#[test]
fn a_copy_from_before_a_change_of_the_settings_is_older() {
    let (mut g, key) = group(&ALL);
    let before = held(&g, HOST);
    g.set_lifetimes(Some(600_000), None).unwrap();
    g.settle();
    assert!(offer(&g, ONE, before, &key).unwrap().older());
    assert!(!offer(&g, ONE, held(&g, TWO), &key).unwrap().older());
}

/// By the secret from before the move the new host finds a device on the local
/// network that slept through it, up to 35 days later: the last thing that both
/// know.
#[test]
fn the_new_host_takes_the_secret_from_before_the_move_for_35_days() {
    let recognizes = |g: &Group<'_>, host: usize, device: usize| {
        let of = |d: usize| {
            let kept = kept(&g.records[d]);
            let of = |name| kept.iter().find(|(n, _)| *n == name).map(|(_, b)| b.to_vec());
            (of(RecordName::Local), of(RecordName::Devices))
        };
        let (local, devices) = of(host);
        let mut host = Local::restore(local.as_deref(), devices.as_deref()).unwrap();
        // A start takes it once the time of day is known.
        host.tick(g.time(HOST), &mut MemoryRecords::default()).unwrap();
        let device = Local::restore(of(device).0.as_deref(), None).unwrap();
        let exported = Zeroizing::new([7; 32]);
        let dial = device.shared().lock().dial(&exported, None);
        host.shared().lock().answer(&dial, &exported).is_some()
    };
    let (mut g, key) = group(&ALL);
    g.pass(60_000);
    g.stop(TWO);
    take(&mut g, HOST, ONE, &key, &[HOST]);
    // OUTSIDE is there and TWO is not: it is waited for.
    g.pass(34 * DAY);
    assert!(recognizes(&g, ONE, TWO));
    g.start(TWO).unwrap();
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO, OUTSIDE]);

    let (mut g, key) = group(&ALL);
    g.pass(60_000);
    g.stop(TWO);
    take(&mut g, HOST, ONE, &key, &[HOST]);
    g.pass(36 * DAY);
    assert!(!recognizes(&g, ONE, TWO), "it has to be added again");
    // Removals after the move change nothing of that, nor for the former host.
    let (mut g, key) = group(&ALL);
    g.pass(60_000);
    g.stop(TWO);
    g.stop(HOST);
    let new = take(&mut g, HOST, ONE, &key, &[HOST]);
    g.pass(60_000);
    let (now, outside) = (g.now, g.ids[OUTSIDE]);
    g.member(ONE).remove(now, Box::new(new.owner), &[outside]).unwrap();
    g.pass(20 * DAY);
    assert!(recognizes(&g, ONE, TWO) && recognizes(&g, ONE, HOST));
    g.start(TWO).unwrap();
    g.start(HOST).unwrap();
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO]);
    let over = Some(Waiting::Stopped(StopReason::Removed));
    assert_eq!(g.member(HOST).waiting(), over, "the former host hears that it is out");
}

/// A device that slept through a repeated move, and knew only a host that is lost
/// since, is found by the return key that this one gave it: the new host makes it
/// from the recovery key of that host.
#[test]
fn a_repeated_move_finds_who_knew_only_the_lost_host() {
    let (mut g, key) = group(&ALL);
    let old = held(&g, HOST);
    g.stop(HOST);
    g.stop(OUTSIDE);
    let first = take(&mut g, HOST, ONE, &key, &[]).recovery.seed;
    // No secret from before the first move is left at the device.
    g.pass(36 * DAY);
    together(&mut g, ONE, &[ONE, TWO]);
    g.stop(ONE);
    g.stop(TWO);
    take_again(&mut g, old, OUTSIDE, &key, &[&first], &[]);
    g.start(OUTSIDE).unwrap();
    g.pass(60_000);

    let of = |name| kept(&g.records[OUTSIDE]).into_iter().find(|(n, _)| *n == name).map(|(_, b)| b.to_vec());
    let devices = of(RecordName::Devices);
    let mut host = Local::restore(of(RecordName::Local).as_deref(), devices.as_deref()).unwrap();
    host.tick(g.time(OUTSIDE), &mut MemoryRecords::default()).unwrap();
    let records = kept(&g.records[TWO]);
    let local = records.iter().find(|(n, _)| *n == RecordName::Local).map(|(_, b)| b.as_slice());
    let device = Local::restore(local, None).unwrap();
    let exported = Zeroizing::new([7; 32]);
    let (host, device) = (host.shared(), device.shared());
    let (host, device) = (host.lock(), device.lock());
    let mut waited = None;
    let found = (0..host.away()).any(|_| {
        waited = host.next_away(waited).map(|(w, _)| w);
        waited.is_some_and(|(d, _)| d == g.ids[TWO])
            && device.answer(&host.dial(&exported, waited), &exported).is_some()
    });
    assert!(found);
}

/// The power goes or the disk fails at the one write of the move: the device
/// is the member it was, or the host.
#[test]
fn a_cut_at_the_write_gives_the_old_group_or_the_new_one() {
    for (fails, written) in [(None, false), (None, true), (Some(28), false)] {
        let (mut g, key) = group(&ALL);
        g.stop(ONE);
        let offer = offer(&g, ONE, held(&g, HOST), &key).unwrap();
        let (moved, _) = sign(&g, ONE, &offer, &[]).unwrap();
        let before = kept(&g.records[ONE]);
        match fails {
            None => g.records[ONE].cut(0, written, || {}),
            Some(code) => g.records[ONE].slip(0, code),
        }
        let done = moved.keep(&mut g.records[ONE], OWNER);
        g.records[ONE].light();
        assert_eq!(done.is_ok(), written, "{done:?}");
        assert_eq!(kept(&g.records[ONE]) == before, !written);
        g.start(ONE).unwrap();
        g.pass(60_000);
        together(&mut g, if written { ONE } else { HOST }, &ALL);
    }
}

/// The disk fails and the person tries again: the same group is written, also
/// when it was there already.
#[test]
fn the_write_can_be_tried_again() {
    let (mut g, key) = group(&ALL);
    g.stop(ONE);
    let offer = offer(&g, ONE, held(&g, HOST), &key).unwrap();
    let (moved, _) = sign(&g, ONE, &offer, &[]).unwrap();
    g.records[ONE].slip(0, 28);
    let e = moved.keep(&mut g.records[ONE], OWNER).unwrap_err();
    assert_eq!(e.code(), "records/full");
    moved.keep(&mut g.records[ONE], OWNER).unwrap();
    let there = kept(&g.records[ONE]);
    moved.keep(&mut g.records[ONE], OWNER).unwrap();
    assert_eq!(kept(&g.records[ONE]), there);
}

/// The person gives the same recovery key twice.
#[test]
fn a_move_with_one_key_twice_changes_nothing() {
    let (mut g, key) = group(&ALL);
    let offer = offer(&g, ONE, held(&g, HOST), &key).unwrap();
    let before = kept(&g.records[ONE]);
    let (other, _) = Recovery::random().unwrap();
    for again in [&[&key][..], &[&other.seed, &key], &[&other.seed, &other.seed]] {
        let e = sign_again(&g, ONE, &offer, again, &[]).err().unwrap();
        assert_eq!(e.code(), "move/same_key");
    }
    assert_eq!(kept(&g.records[ONE]), before);
    exchanges(&mut g, &ALL);
}

/// The closure signed with the move ends the group, and the one of before
/// does not.
#[test]
fn the_new_closure_ends_the_group_and_the_old_one_does_not() {
    let (mut g, key) = group(&ALL);
    let old = g.closure_in(group::EPOCH + 1);
    let offer = offer(&g, ONE, held(&g, HOST), &key).unwrap();
    let (moved, _) = sign(&g, ONE, &offer, &[]).unwrap();
    moved.keep(&mut g.records[ONE], OWNER).unwrap();
    g.start(ONE).unwrap();
    g.pass(60_000);
    for d in ALL {
        g.give(d, &old);
    }
    g.settle();
    together(&mut g, ONE, &ALL);
    let now = g.now;
    g.member(ONE).close(now, &moved.closure).unwrap();
    g.pass(60_000);
    for d in [HOST, TWO, OUTSIDE] {
        assert_eq!(g.member(d).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)), "{d}");
    }
}

/// The word that the group is closed is lost, once. A host whose device key
/// is held outside answers a session later than it says so.
#[test]
fn a_lost_closure_comes_again_from_a_host_whose_key_is_outside() {
    let (mut g, key) = group(&[HOST, OUTSIDE]);
    let offer = offer(&g, OUTSIDE, held(&g, HOST), &key).unwrap();
    let (moved, _) = sign(&g, OUTSIDE, &offer, &[]).unwrap();
    moved.keep(&mut g.records[OUTSIDE], OWNER).unwrap();
    g.start(OUTSIDE).unwrap();
    g.pass(60_000);
    g.stop(HOST);
    let now = g.now;
    g.member(OUTSIDE).close(now, &moved.closure).unwrap();
    g.pass(60_000);
    g.net.hold();
    g.start(HOST).unwrap();
    let mut lost = false;
    for _ in 0..60 {
        for m in g.members.iter_mut().flatten() {
            m.drive(g.now).unwrap();
        }
        for m in g.net.take_held() {
            if !lost && m.to == g.ids[HOST] && m.bytes[2] == MessageKind::GroupClosure.value() {
                lost = true;
            } else {
                g.net.deliver(&m);
            }
        }
        g.now += 100;
    }
    assert!(lost);
    g.net.release(false);
    g.pass(5 * 60_000);
    assert_eq!(g.member(HOST).waiting(), Some(Waiting::Stopped(StopReason::GroupClosed)), "{}", g.log(HOST));
}

/// Something happens at each record of a former host that hears of the move,
/// once in every run: it ends as a member that has nothing of a host.
fn a_former_host_lets_go(trouble: impl Fn(&MemoryRecords, usize)) {
    for at in 0.. {
        let (mut g, key) = group(&[HOST, ONE]);
        g.stop(HOST);
        take(&mut g, HOST, ONE, &key, &[]);
        trouble(&g.records[HOST], at);
        // It may not even start.
        let _ = g.start(HOST).map(|()| g.pass(60_000));
        let has = names(&g, HOST);
        let (owner, copy) = (has.contains(&RecordName::Owner), has.contains(&RecordName::GroupCopy));
        assert!(copy || !owner, "the owner keys outlive the copy of the group, at {at}");
        if g.records[HOST].slips() || g.records[HOST].cuts() {
            assert!(at >= 8, "a former host makes {at} changes of records");
            return;
        }
        if g.records[HOST].dark() || g.members[HOST].is_none() {
            g.records[HOST].light();
            g.start(HOST).unwrap();
        }
        g.pass(11 * 60_000);
        together(&mut g, ONE, &[HOST, ONE]);
    }
}

#[test]
fn a_former_host_lets_go_of_the_owner_key_when_the_power_goes_before_a_record() {
    a_former_host_lets_go(|records, at| records.cut(at, false, || {}));
}

#[test]
fn a_former_host_lets_go_of_the_owner_key_when_the_power_goes_after_a_record() {
    a_former_host_lets_go(|records, at| records.cut(at, true, || {}));
}

#[test]
fn a_former_host_lets_go_of_the_owner_key_when_its_disk_fails() {
    a_former_host_lets_go(|records, at| records.slip(at, 28));
}

/// The host is lost right after a change that one device heard of: whoever takes
/// the group with its copy takes it with the change.
#[test]
fn a_change_whose_host_was_lost_goes_along() {
    let (mut g, key) = group(&[HOST, ONE]);
    g.remove(OUTSIDE).unwrap();
    g.settle();
    g.stop(HOST);
    let copy = held(&g, ONE);
    take_copy(&mut g, copy, ONE, &key, &[HOST]);
    g.start(TWO).unwrap();
    g.start(OUTSIDE).unwrap();
    g.pass(60_000);
    together(&mut g, ONE, &[ONE, TWO]);
    assert_eq!(g.member(OUTSIDE).waiting(), Some(Waiting::Stopped(StopReason::Removed)), "{}", g.log(OUTSIDE));
}
