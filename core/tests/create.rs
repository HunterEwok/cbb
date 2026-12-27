// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A group made from nothing on the real bus (`cbb_core::bus::group::create`).

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::sync::{Arc, Mutex};

use cbb_core::bus::DeviceId;
use cbb_core::bus::clip::{Content, Times};
use cbb_core::bus::error::Error;
use cbb_core::bus::group::{Made, create};
use cbb_core::bus::local::Time;
use cbb_core::bus::mail::NoMail;
use cbb_core::bus::mark::{DeviceKind, KeyPlace, Says};
use cbb_core::bus::member::{About, Member};
use cbb_core::bus::memory::Room;
use cbb_core::bus::moving;
use cbb_core::bus::node::{DeviceKey, Diagnostics, Parts, Role, Signer};
use cbb_core::bus::owner::{OwnerKey, new_seed};
use cbb_core::bus::records::{MemoryRecords, RecordName, Records as _};
use cbb_core::bus::transport::{Nowhere, Transport};
use cpb::device::names::RecordKind;

type Lines = Arc<Mutex<Vec<String>>>;

const NOW: u64 = 1_000;
/// What the host says of itself.
const MAC: Says = Says { key: KeyPlace::Hardware, kind: DeviceKind::Computer };

fn parts(records: &MemoryRecords, transport: Box<dyn Transport>, log: &Lines) -> Parts {
    let log = log.clone();
    Parts {
        records: Box::new(records.clone()),
        transport,
        mail: Box::new(NoMail),
        key: DeviceKey::InRecords,
        log: Box::new(move |line| log.lock().unwrap().push(line.to_owned())),
        diagnostics: Diagnostics::Debug,
    }
}

fn make(records: &MemoryRecords, owner: Box<dyn Signer>, log: &Lines) -> Result<Made, Error> {
    create(NOW, parts(records, Box::new(Nowhere), log), owner, "Mac", MAC)
}

fn owner() -> Box<dyn Signer> {
    Box::new(OwnerKey::random().unwrap())
}

/// Starts the device from its records and gives it to `f`.
fn started<T>(records: &MemoryRecords, transport: Box<dyn Transport>, f: impl FnOnce(&mut Member<'_>) -> T) -> T {
    let parts = parts(records, transport, &Lines::default());
    let mut memory = parts.memory(Room::of(&records.clone().load().unwrap())).unwrap();
    let time = Time { now: NOW, wall: Some(1_893_456_000_000) };
    let mut m = Member::start(time, &mut memory, parts, About::default(), Times::default()).unwrap();
    f(&mut m)
}

fn whole(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn a_new_group_has_its_host_alone_and_goes_on_after_a_start() {
    let (records, log) = (MemoryRecords::default(), Lines::default());
    make(&records, owner(), &log).unwrap();
    for starts in 2..5 {
        started(&records, Box::new(Nowhere), |m| {
            let s = m.standing();
            assert_eq!((s.role, s.group, s.ready, m.waiting()), (Role::Host, (0, 1), true, None));
            assert!(s.boots >= starts, "start {starts} is number {}", s.boots);
            assert_eq!(m.devices(), []);
            m.copy(NOW, Content { text: "a text".to_owned().into(), ..Content::default() }).unwrap();
        });
    }
}

/// A device key held outside takes no random value from the bus, so the names in the
/// new group need the first one. The seed of these values goes to the disk before
/// the group is approved; a disk that does not take it is what the person hears of.
#[test]
fn a_device_whose_key_is_outside_makes_a_group() {
    let make = |records: &MemoryRecords, log: &Lines| {
        let mut parts = parts(records, Box::new(Nowhere), log);
        parts.key = DeviceKey::Outside(Box::new(group::Element::default()));
        create(NOW, parts, owner(), "Phone", MAC)
    };
    let seed = RecordName::Bus { kind: RecordKind::BootCountAndSeed.value(), index: 0 };
    let mut failed = Vec::new();
    for after in 0.. {
        let (records, log) = (MemoryRecords::default(), Lines::default());
        records.slip(after, 28);
        let made = make(&records, &log);
        if records.slips() {
            assert!(made.is_ok(), "{:?} {:?}", made.err(), log.lock().unwrap());
            break;
        }
        match made {
            Err(e @ Error::Record { name, .. }) => {
                assert_eq!(e.code(), "records/full", "{after}");
                failed.push(name);
            }
            other => panic!("{after}: {:?}", other.err()),
        }
    }
    assert!(failed.contains(&seed), "{failed:?}");
}

#[test]
fn the_keys_of_the_group_owner_stay_out_of_the_records_and_the_log() {
    let (records, log) = (MemoryRecords::default(), Lines::default());
    let seed = new_seed().unwrap();
    let key = OwnerKey::of_seed(&seed).unwrap();
    let private = key.private().to_vec();
    let made = make(&records, Box::new(key), &log).unwrap();
    assert_ne!(made.recovery.seed, seed);
    let kept = records.clone().load().unwrap();
    let settings = kept.iter().find(|(n, _)| *n == RecordName::Settings).unwrap();
    assert!(whole(&settings.1, &made.recovery.mark), "the settings name the recovery key");
    assert_eq!(moving::tag(&kept), Some(made.recovery.tag()));
    for (name, bytes) in &kept {
        assert!(!whole(bytes, made.recovery.seed.as_slice()), "the {name} has the recovery key");
        assert!(!whole(bytes, seed.as_slice()) && !whole(bytes, &private), "the {name} has the owner key");
        assert!(!whole(bytes, &made.closure[made.closure.len() - 64..]), "the {name} has the closure");
    }
    assert!(!log.lock().unwrap().iter().any(|l| l.contains("Mac")), "{log:?}");
}

/// The bus gives the copy of the group once for each change, and takes the
/// change only when the copy is kept.
#[test]
fn the_copy_of_a_new_group_is_kept_beside_the_records_of_the_bus() {
    let (records, log) = (MemoryRecords::default(), Lines::default());
    make(&records, owner(), &log).unwrap();
    let names: Vec<RecordName> = records.clone().load().unwrap().iter().map(|(n, _)| *n).collect();
    assert!(names.contains(&RecordName::GroupCopy), "{names:?}");
    let begun = RecordKind::ApprovedChange.value();
    assert!(!names.iter().any(|n| matches!(n, RecordName::Bus { kind, .. } if *kind == begun)), "{names:?}");
}

#[test]
fn the_closure_signed_at_the_start_ends_the_group() {
    let (records, log) = (MemoryRecords::default(), Lines::default());
    let made = make(&records, owner(), &log).unwrap();
    let net = cbb_core::bus::transport::Network::default();
    let (me, other) = (DeviceId([1; 32]), DeviceId([2; 32]));
    let way = net.join(me);
    let mut somebody = net.join(other);
    net.set(me, true);
    net.set(other, true);
    started(&records, Box::new(way), |m| {
        assert_eq!(m.waiting(), None);
        somebody.send(cbb_core::bus::transport::To::Device(me, None), &made.closure).unwrap();
        m.drive(NOW + 1).unwrap();
        assert_eq!(m.standing().role, Role::HostAfterClosure);
    });
    started(&records, Box::new(Nowhere), |m| assert_eq!(m.standing().role, Role::HostAfterClosure));
}

/// The power or the disk fails at each record of a new group. Its maker gets
/// no recovery key then, so nobody takes the group for one that is made.
#[test]
fn a_group_cut_short_at_any_record_gives_no_recovery_key() {
    for kept in [false, true] {
        let mut after = 0;
        loop {
            let (records, log) = (MemoryRecords::default(), Lines::default());
            records.cut(after, kept, || {});
            let made = make(&records, owner(), &log);
            if !records.dark() {
                made.unwrap();
                break;
            }
            let e = made.err().unwrap_or_else(|| panic!("made without the change {after} of a record"));
            assert_eq!(e.code(), "bus/record", "at the change {after} of a record: {e}");
            after += 1;
        }
        assert!(after >= 10, "a new group makes {after} changes of records");
    }
    let (records, log) = (MemoryRecords::default(), Lines::default());
    records.fail(Some(28));
    assert_eq!(make(&records, owner(), &log).err().unwrap().code(), "records/full");
}

/// An owner key that does not sign as it should.
struct Other {
    key: OwnerKey,
    says: Option<Vec<u8>>,
    asked: Vec<u32>,
    silent: bool,
}

impl Signer for Other {
    fn public_key(&self) -> &[u8] {
        self.key.public_key()
    }

    fn begin(&mut self, request: u32, purpose: &'static str, _: &[u8]) {
        assert!(!purpose.is_empty());
        self.asked.push(request);
    }

    fn ready(&mut self) -> Option<(u32, Option<Vec<u8>>)> {
        if self.silent { None } else { self.asked.pop().map(|r| (r, self.says.clone())) }
    }
}

#[test]
fn a_group_the_owner_does_not_sign_is_not_made() {
    let wrong = |says, silent| Other { key: OwnerKey::random().unwrap(), says, asked: Vec::new(), silent };
    for (what, owner) in [
        ("refuses", wrong(None, false)),
        ("signs something else", wrong(Some(vec![7; 4_627]), false)),
        ("signs too little", wrong(Some(vec![7; 12]), false)),
        ("says nothing", wrong(None, true)),
    ] {
        let (records, log) = (MemoryRecords::default(), Lines::default());
        let e = make(&records, Box::new(owner), &log).err().unwrap_or_else(|| panic!("an owner who {what}"));
        assert_eq!(e, Error::Unsigned, "an owner who {what}");
        let state = RecordKind::FullGroupState.value();
        let kept = records.clone().load().unwrap();
        assert!(!kept.iter().any(|(n, _)| matches!(n, RecordName::Bus { kind, .. } if *kind == state)), "{what}");
    }
}

#[test]
fn a_name_the_bus_does_not_take_makes_no_group() {
    for name in [String::new(), "x".repeat(256)] {
        let (records, log) = (MemoryRecords::default(), Lines::default());
        let e = create(NOW, parts(&records, Box::new(Nowhere), &log), owner(), &name, MAC).err().unwrap();
        assert_eq!(e.code(), "bus/invalid_argument", "{e}");
    }
}

#[test]
fn an_owner_key_comes_back_from_its_bytes() {
    let seed = new_seed().unwrap();
    let key = OwnerKey::of_seed(&seed).unwrap();
    for again in [OwnerKey::of(key.private(), key.public_key()).unwrap(), OwnerKey::of_seed(&seed).unwrap()] {
        assert_eq!((again.private(), again.public_key()), (key.private(), key.public_key()));
    }
    assert_ne!(OwnerKey::random().unwrap().public_key(), key.public_key());
    assert!(OwnerKey::of(&key.private()[1..], key.public_key()).is_none());
    assert!(OwnerKey::of(key.private(), &[]).is_none());
}
