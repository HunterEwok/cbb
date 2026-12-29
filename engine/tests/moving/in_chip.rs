// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! An owner key that is born in the chip of the host (docs/bus-owner.md, "An
//! owner key born in the chip").

use cbb_api::v1::process_open::CreateGroup;
use cbb_engine::cpb::chip::Purpose;

use super::devices::chip::{FakeChip, Says};
use super::*;

const MAKES: Kind = Kind::CreateGroup(CreateGroup { name: String::new(), keys_in_file: true, owner_key_sealed: false });

/// Where the device says its owner key is.
fn place(d: &Device) -> String {
    let R::GroupSnapshot(g) = d.engine.call(Op::GroupSnapshot(Default::default())).unwrap() else { panic!() };
    g.owner_key
}

fn is_alone(d: &Device) -> bool {
    let R::GroupSnapshot(g) = d.engine.call(Op::GroupSnapshot(Default::default())).unwrap() else { panic!() };
    g.admins_alone
}

/// The host of a group whose owner key is in the chip, and its recovery key.
fn host(tag: &str) -> (Device, FakeChip, String) {
    let (d, chip) = Device::with_owner_chip(tag, "Mac");
    let (process, state) = d.open_process(MAKES).unwrap();
    let State::ShowRecovery(r) = state else { panic!("{state:?}") };
    d.answer(&process, 1, A::Saved(true)).unwrap();
    assert_eq!(chip.asked(), [Purpose::Create]);
    (d, chip, r.text.join("\n"))
}

/// Why the log says that the owner key is not in the chip.
fn why(d: &Device) -> Option<String> {
    let lines = d.lines.lock().unwrap();
    lines
        .iter()
        .find_map(|l| l.strip_prefix("the owner key is sealed, and not in the security chip: "))
        .map(str::to_owned)
}

/// The person is asked once to sign and once to seal the closure, and the private
/// key is in no record.
#[test]
fn a_group_is_made_with_a_key_of_the_chip() {
    let (mut d, chip, _) = host("chip-made");
    assert_eq!((place(&d).as_str(), d.person.asked(), chip.keys(), why(&d)), ("chip", 1, 1, None));
    let private = chip.private().remove(0);
    for (name, bytes) in records(&d) {
        assert!(!bytes.windows(32).any(|w| w == &private[..32]), "the key is in the {name}");
    }
    d.restart();
    assert_eq!((place(&d).as_str(), d.person.asked(), chip.keys()), ("chip", 1, 1));
    assert_eq!(chip.asked(), [], "a start asks nobody");
}

/// What each answer of the chip leads to.
#[test]
fn the_chip_says_how_the_key_of_a_new_group_is_kept() {
    // It makes no such key, or signs with none, or its signature does not hold.
    for (n, (makes, says, asked, line)) in [
        (Says::Never, Says::Yes, 0, "the chip is old"),
        (Says::Yes, Says::Never, 1, "the chip is old"),
        (Says::Yes, Says::Bad, 1, "its signature does not hold"),
    ]
    .into_iter()
    .enumerate()
    {
        let (d, chip) = Device::with_owner_chip(&format!("chip-sealed-{n}"), "Mac");
        chip.makes(makes);
        chip.says(says);
        let (process, _) = d.open_process(MAKES).unwrap();
        d.answer(&process, 1, A::Saved(true)).unwrap();
        assert_eq!((place(&d).as_str(), chip.asked().len(), chip.keys()), ("sealed", asked, 0), "case {n}");
        assert_eq!((d.person.asked(), why(&d).as_deref()), (1, Some(line)), "case {n}");
        // The group is a good one.
        d.engine.call(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(60_000), secret_ms: None })).unwrap();
    }
    // Everything else is an error, and no group.
    for (n, (makes, says, code)) in [
        (Says::Now, Says::Yes, "owner/chip"),
        (Says::Yes, Says::Now, "owner/chip"),
        (Says::Yes, Says::No, "owner/declined"),
        (Says::Yes, Says::Lost, "records/key_lost"),
    ]
    .into_iter()
    .enumerate()
    {
        let (d, chip) = Device::with_owner_chip(&format!("chip-none-{n}"), "Mac");
        chip.makes(makes);
        chip.says(says);
        refused(d.open_process(MAKES).map(drop), code);
        assert_eq!((d.hello().in_group, chip.keys(), d.person.asked(), why(&d)), (false, 0, 0, None), "case {n}");
        // It may come again.
        chip.makes(Says::Yes);
        chip.says(Says::Yes);
        d.open_process(MAKES).unwrap();
        assert_eq!(chip.keys(), 1);
    }
}

/// The person wants no key in the chip.
#[test]
fn a_sealed_key_is_taken_when_it_is_asked_for() {
    let (d, chip) = Device::with_owner_chip("chip-flag", "Mac");
    let kind = Kind::CreateGroup(CreateGroup { keys_in_file: true, owner_key_sealed: true, ..Default::default() });
    let (process, _) = d.open_process(kind).unwrap();
    d.answer(&process, 1, A::Saved(true)).unwrap();
    assert_eq!((place(&d).as_str(), chip.asked().len(), chip.keys()), ("sealed", 0, 0));
}

/// Who leaves the screen of a new group, or does not confirm the closure, leaves
/// no key in the chip.
#[test]
fn a_group_that_does_not_stay_leaves_no_key() {
    let (mut d, chip) = Device::with_owner_chip("chip-left", "Mac");
    let (process, _) = d.open_process(MAKES).unwrap();
    assert_eq!(chip.keys(), 1);
    d.close(&process);
    assert_eq!(chip.keys(), 0);
    d.person.says_once(Unopened::Declined);
    refused(d.open_process(MAKES).map(drop), "owner/declined");
    assert_eq!(chip.keys(), 0);
    d.open_process(MAKES).unwrap();
    d.restart();
    assert_eq!((d.hello().in_group, chip.keys()), (false, 0));
}

/// Every change asks the person once. While they think, the group goes on and no
/// other change begins; a refusal, an error or a bad signature changes nothing.
#[test]
fn each_change_waits_for_the_person() {
    let (host, chip, _) = host("chip-change");
    let one = Device::new("chip-change", "Pixel");
    let (joining, code) = one.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    // The new device waits with the person.
    let (version, _) = host.asked(&adds);
    chip.says(Says::No);
    refused(host.answer(&adds, version, A::Confirm(true)), "owner/declined");
    assert!(!one.hello().in_group);
    chip.says(Says::Yes);
    let_in((&host, &adds), (&one, &joining));
    assert_eq!(chip.asked(), [Purpose::Change; 2]);
    exchange(&host, &one, "before");

    let id = me(&one);
    let make = |on: bool| {
        let op = if on {
            Op::AdminsMake(api::AdminsMake { device: id.clone() })
        } else {
            Op::AdminsTake(api::AdminsTake { device: id.clone() })
        };
        host.engine.call(op).map(drop)
    };
    for (says, code) in [
        (Says::No, "owner/declined"),
        (Says::Lost, "records/key_lost"),
        (Says::Now, "owner/chip"),
        (Says::Never, "owner/chip"),
        (Says::Bad, "group/unsigned"),
    ] {
        chip.says(says);
        refused(make(true), code);
        assert_eq!((chip.asked(), chip.keys()), (vec![Purpose::Change], 1), "{says:?}");
        assert_eq!(one.hello().role(), Role::Member);
    }

    chip.says(Says::Waits);
    std::thread::scope(|s| {
        let change = s.spawn(|| make(true));
        until("the question", &[&host], || chip.waits());
        exchange(&host, &one, "meanwhile");
        refused(remove(&host, id.clone()), "owner/asking");
        assert_eq!(one.hello().role(), Role::Member);
        chip.says(Says::Yes);
        change.join().unwrap().unwrap();
    });
    assert_eq!(chip.asked(), [Purpose::Change]);
    until("it is an admin", &[&host, &one], || one.hello().role() == Role::Admin);
    let before = host.person.asked();
    make(false).unwrap();
    remove(&host, id).unwrap();
    assert_eq!((chip.asked(), host.person.asked()), (vec![Purpose::Change; 2], before));
    found(&one, &host);
    until("the device is out", &[&host, &one], || !one.hello().in_group);
}

/// Who closes the engine, or the screen of the new device, waits for no person.
#[test]
fn an_end_takes_the_question_away() {
    let (host, chip, _) = host("chip-end");
    let one = Device::new("chip-end", "Pixel");
    let (_, code) = one.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let (version, _) = host.asked(&adds);
    chip.says(Says::Waits);
    std::thread::scope(|s| {
        let yes = s.spawn(|| host.answer(&adds, version, A::Confirm(true)));
        until("the question", &[&host], || chip.waits());
        host.close(&adds);
        refused(yes.join().unwrap(), "owner/declined");
    });
    chip.asked();
    let times = api::GroupLifetimes { copy_ms: Some(60_000), secret_ms: None };
    std::thread::scope(|s| {
        let change = s.spawn(|| host.engine.call(Op::GroupLifetimes(times)).map(drop));
        until("the question", &[&host], || chip.waits());
        host.engine.close();
        assert!(change.join().unwrap().is_err());
    });
    assert_eq!(chip.keys(), 1);
}

/// A group whose admins add devices alone moves to a device with a chip: that ends,
/// since nothing opens the key but the person, who hears it.
#[test]
fn no_admin_adds_devices_alone_where_the_key_is_in_the_chip() {
    let (host, key) = Device::host_and_key("chip-alone");
    let (one, chip) = Device::with_owner_chip("chip-alone", "Pixel");
    joins(&host, &one);
    host.engine.call(Op::AdminsAlone(api::AdminsAlone { on: true })).unwrap();
    until("the member knows it", &[&host, &one], || is_alone(&one));
    keeps(&host, &one);
    finds(&one, &[(&records(&host), 7, "Mac")]);
    moves(&one, &key);
    assert_eq!((chip.asked(), one.person.asked()), (vec![Purpose::Move], 1));
    assert_eq!((place(&one).as_str(), is_alone(&one)), ("chip", false));
    let said = notices(&one).into_iter().find(|n| n.kind == "admins_chip_key").unwrap();
    one.engine.call(Op::GroupDismiss(api::GroupDismiss { id: said.id })).unwrap();
    assert!(!kinds(&one).contains(&"admins_chip_key".to_owned()));
    let alone = |on| one.engine.call(Op::AdminsAlone(api::AdminsAlone { on })).map(drop);
    refused(alone(true), "admins/chip_key");
    assert_eq!(chip.asked(), []);
    alone(false).unwrap();

    // The former host erased what it had, and takes the group back. Its key is
    // sealed, so the chip of the other one has no key any more.
    found(&host, &one);
    until("the former main device is a member", &[&host, &one], || host.hello().role() == Role::Member);
    assert_eq!((place(&host).as_str(), place(&one).as_str()), ("", "chip"));
}

/// A chip that cannot sign leaves the move with a sealed key, and the admins with
/// what they may.
#[test]
fn a_move_goes_on_with_a_sealed_key_where_the_chip_cannot() {
    let (host, key) = Device::host_and_key("chip-cannot");
    let (one, chip) = Device::with_owner_chip("chip-cannot", "Pixel");
    joins(&host, &one);
    host.engine.call(Op::AdminsAlone(api::AdminsAlone { on: true })).unwrap();
    until("the member knows it", &[&host, &one], || is_alone(&one));
    keeps(&host, &one);
    finds(&one, &[(&records(&host), 7, "Mac")]);
    // First the person does not confirm it: the device is the member it was.
    chip.says(Says::No);
    let (process, _) = agreed(&one, &key);
    refused(one.answer(&process, 0, A::Saved(true)), "owner/declined");
    member(&one);
    assert_eq!((chip.asked(), chip.keys(), one.person.asked()), (vec![Purpose::Move], 0, 0));
    chip.says(Says::Bad);
    one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
    assert_eq!((chip.asked(), chip.keys(), one.person.asked()), (vec![Purpose::Move], 0, 1));
    assert_eq!((place(&one).as_str(), is_alone(&one)), ("sealed", true));
    assert!(!kinds(&one).contains(&"admins_chip_key".to_owned()));
    assert_eq!(why(&one).as_deref(), Some("its signature does not hold"));
}

/// The key goes from the chip once the group is over here, or has another host.
#[test]
fn the_key_goes_with_the_group() {
    let (first, chip, key) = host("chip-over");
    let one = Device::new("chip-over", "Pixel");
    joins(&first, &one);
    keeps(&first, &one);
    finds(&one, &[(&records(&first), 7, "Mac")]);
    moves(&one, &key);
    assert_eq!(chip.keys(), 1, "it did not hear of it");
    found(&first, &one);
    until("the former main device has no key", &[&first, &one], || chip.keys() == 0);
    assert_eq!(first.hello().role(), Role::Member);
    assert!(!records(&first).iter().any(|(n, _)| *n == RecordName::Owner));

    // The closure is not in the chip: the group ends with one yes, and the key goes
    // when the host leaves.
    let (last, chip, _) = host("chip-close");
    joins(&last, &Device::new("chip-close", "Pixel"));
    let asked = (last.person.asked(), chip.asked().len());
    let leave = |close| last.engine.call(Op::GroupLeave(api::GroupLeave { close, without_closing: false })).unwrap();
    leave(true);
    assert_eq!((last.person.asked(), chip.asked().len()), (asked.0 + 1, 0));
    leave(false);
    assert_eq!((last.hello().in_group, chip.keys()), (false, 0));
}

/// A record of the group owner that does not read names no key, and none is erased.
#[test]
fn a_record_that_does_not_read_costs_no_key() {
    let (mut d, chip, _) = host("chip-damaged");
    d.engine.close();
    let writes = |d: &Device, bytes: &[u8]| {
        let mut disk = Disk::open(&d.dir, &File).unwrap().unwrap();
        let all = disk.load().unwrap();
        disk.write(RecordName::Owner, true, bytes).unwrap();
        all.into_iter().find(|(n, _)| *n == RecordName::Owner).unwrap().1.to_vec()
    };
    let good = writes(&d, b"{");
    d.restart();
    refused(d.engine.call(Op::DevicesList(api::DevicesList { offline: true })).map(drop), "records/damaged");
    assert_eq!(chip.keys(), 1);
    d.engine.close();
    writes(&d, &good);
    d.restart();
    assert_eq!((place(&d).as_str(), chip.keys()), ("chip", 1));
}

/// The power goes at a step of what the creation writes: the group is here with its
/// key, or neither is.
#[test]
fn a_cut_leaves_the_key_that_the_record_names() {
    let (mut taken, mut not) = (0, 0);
    for step in (0..).step_by(1009) {
        let (mut d, chip) = Device::with_owner_chip("chip-cut", "Mac");
        let (process, _) = d.open_process(MAKES).unwrap();
        faults::at(step, How::Dies);
        let _ = d.answer(&process, 1, A::Saved(true));
        let never = faults::off();
        d.restart();
        let inside = d.hello().in_group;
        assert_eq!(chip.keys(), usize::from(inside), "step {step}");
        if inside {
            d.engine.call(Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(60_000), secret_ms: None })).unwrap();
            taken += 1;
        } else {
            not += 1;
        }
        if never {
            break;
        }
    }
    assert!(not > 3 && taken > 0, "{not} cut, {taken} taken");
}
