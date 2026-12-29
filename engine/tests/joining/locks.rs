// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The main device takes in what an admin adds without asking its person
//! (docs/bus-owner.md, "The locks of the admins").

use cbb_api::v1::process_answer::{LeaveOut, Sheet, sheet};
use cbb_api::v1::process_open::ChangeRoot;
use cbb_core::bus::recognition::Place;
use cbb_core::bus::records::{RecordName, Records as _};
use cbb_core::bytes::b64;
use cbb_engine::cpb::disk::{Disk, Unopened};
use devices::File;

use super::*;

/// A host and an admin with a chip, which see each other, and the recovery key.
fn with_chip(tag: &str) -> (Device, Device, String) {
    let ((host, key), admin) = (Device::host_and_key(tag), Device::with_chip(tag, "Admin"));
    comes(&host, &admin);
    until("they see each other", &[&host, &admin], || admin.online() == ["Admin", "Mac"]);
    make_admin(&host, &admin, true);
    (host, admin, key)
}

/// The host scans the code of `new`, and its person says yes.
fn comes(host: &Device, new: &Device) {
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let of = |s: &State| if let State::Confirm(c) = s { Some(c.clone()) } else { None };
    let (version, question) = host.follow(&adds, "question", of);
    assert!(!question.then_alone && question.accepted_by.is_none(), "{question:?}");
    host.answer(&adds, version, A::Confirm(true)).unwrap();
    host.done(&adds);
    new.done(&joins);
}

fn set_alone(host: &Device, admin: &Device, on: bool) {
    host.engine.call(Op::AdminsAlone(api::AdminsAlone { on })).unwrap();
    let knows = |d: &Device| {
        let R::GroupSnapshot(g) = d.engine.call(Op::GroupSnapshot(Default::default())).unwrap() else { panic!() };
        g.admins_alone == on
    };
    until("both know it", &[host, admin], || knows(host) && knows(admin));
}

fn device(host: &Device, name: &str) -> api::Device {
    let R::DevicesList(l) = host.engine.call(Op::DevicesList(api::DevicesList { offline: true })).unwrap() else {
        panic!()
    };
    l.devices.into_iter().find(|d| d.name == name).unwrap()
}

/// Whether the host takes in alone what the admin adds, as its app shows it.
fn alone(host: &Device) -> bool {
    let admin = device(host, "Admin");
    assert_eq!(admin.actions.iter().any(|a| a == "ask_again"), admin.adds_alone);
    admin.adds_alone
}

/// The admin brings the digits of `new`, whose process this is, and its own one.
/// The host goes to no address of its own that a QR code names over an admin, and
/// here all have one address.
fn brings(host: &Device, admin: &Device, new: &Device) -> (String, String) {
    let (joins, code) = new.shows();
    let (adds, _) = admin.open_process(typed(&code.digits)).unwrap();
    host.hears_of(new);
    (joins, adds)
}

/// The person at the host is asked about `new`, and says yes.
fn asked(host: &Device, admin: &Device, new: &Device) -> Confirm {
    let (joins, adds) = brings(host, admin, new);
    let (asks, version, question) = host.looks();
    assert_eq!(question.accepted_by.as_ref().unwrap().name, "Admin");
    host.answer(&asks, version, A::Confirm(true)).unwrap();
    host.done(&asks);
    admin.done(&adds);
    new.done(&joins);
    question
}

/// `new` comes in, and nobody at the host is asked.
fn alone_in(host: &Device, admin: &Device, new: &Device) {
    let (before, notices) = (host.person.asked(), host.events.lock().unwrap().len());
    let (joins, adds) = brings(host, admin, new);
    let there = admin.done(&adds);
    assert_eq!(there.device, new.done(&joins).device);
    assert_eq!((new.hello().role(), host.person.asked()), (Role::Member, before), "{:#?}", host.lines);
    let asks = |e: &E| matches!(e, E::GroupNotice(n) if n.kind == "asks_to_join");
    assert!(!host.events.lock().unwrap()[notices..].iter().any(asks));
    assert_eq!(host.requests(), []);
}

#[test]
fn after_one_yes_the_devices_of_an_admin_come_in_alone() {
    let (host, admin, _) = with_chip("alone");
    // Until the group owner allows it, a yes is for one device.
    assert!(!asked(&host, &admin, &Device::new("alone", "One")).then_alone);
    assert!(!alone(&host));

    let before = host.person.asked();
    set_alone(&host, &admin, true);
    assert_eq!(host.person.asked(), before + 1, "it takes the group owner");
    assert_eq!(admin.engine.call(Op::AdminsAlone(api::AdminsAlone { on: false })).unwrap_err().code, "rights/not_root");
    assert!(!alone(&host), "the person decides about the first one");

    let confirmed = admin.person.asked();
    assert!(asked(&host, &admin, &Device::new("alone", "Two")).then_alone);
    assert!(admin.person.asked() > confirmed, "the person at the admin confirms it");
    until("the lock", &[&host, &admin], || alone(&host));
    let confirmed = admin.person.asked();
    alone_in(&host, &admin, &Device::new("alone", "Three"));
    assert_eq!(admin.person.asked(), confirmed + 1, "once for each device");
    alone_in(&host, &admin, &Device::new("alone", "Four"));

    // The host asks again about this admin, and the next yes is good for the
    // ones after it.
    let ask_again = || {
        let device = device(&host, "Admin").id;
        host.engine.call(Op::AdminsAskAgain(api::AdminsAskAgain { device }))
    };
    let before = host.person.asked();
    ask_again().unwrap();
    assert_eq!((alone(&host), host.person.asked()), (false, before), "to erase a lock takes no key");
    assert_eq!(ask_again().unwrap_err().code, "rights/asks");
    assert!(asked(&host, &admin, &Device::new("alone", "Five")).then_alone);
    until("the lock", &[&host, &admin], || alone(&host));
    alone_in(&host, &admin, &Device::new("alone", "Six"));

    set_alone(&host, &admin, false);
    assert!(!alone(&host));
    assert!(!asked(&host, &admin, &Device::new("alone", "Seven")).then_alone);
}

/// The secret of an admin is in no record of the others, and nobody writes it
/// in the log.
#[test]
fn the_secret_of_an_admin_is_nowhere_on_the_host() {
    let (host, admin, _) = with_chip("nowhere");
    set_alone(&host, &admin, true);
    let kept = admin.person.2.clone();
    kept.lock().unwrap().clear();
    asked(&host, &admin, &Device::new("nowhere", "One"));
    until("the lock", &[&host, &admin], || alone(&host));
    let new = Device::new("nowhere", "Two");
    alone_in(&host, &admin, &new);
    let [secret] = &kept.lock().unwrap()[..] else { panic!("the admin made more than one") };
    let text = b64::encode(secret);
    for d in [&host, &admin, &new] {
        let said = format!("{:?}{:?}", d.lines.lock().unwrap(), d.events.lock().unwrap());
        assert!(!said.contains(&text) && !said.contains(&format!("{secret:?}")), "{}", d.name);
    }
    for d in [&host, &new] {
        d.engine.close();
        for (name, record) in Disk::open(&d.dir, &File).unwrap().unwrap().load().unwrap() {
            for bytes in [&secret[..], text.as_bytes()] {
                assert!(!record.windows(bytes.len()).any(|w| w == bytes), "{}: {name:?}", d.name);
            }
        }
    }
}

/// An admin whose secret is another one than its lock is for, or whose person
/// does not confirm it.
#[test]
fn another_secret_does_not_open_a_lock() {
    let (host, mut admin, _) = with_chip("another");
    set_alone(&host, &admin, true);
    asked(&host, &admin, &Device::new("another", "One"));
    until("the lock", &[&host, &admin], || alone(&host));

    // The person at the admin says no: nothing goes to the host.
    let new = Device::new("another", "Two");
    let (joins, code) = new.shows();
    admin.person.says(Some(Unopened::Declined));
    assert_eq!(admin.open_process(scanned(&code.qr)).unwrap_err().code, "owner/declined");
    admin.person.says(None);
    new.close(&joins);
    assert_eq!(host.requests(), []);

    // Its chip does not know its secret any more, so it makes another one: the
    // person at the host is asked, and the lock is made anew.
    admin.person.says_once(Unopened::Lost("another chip".into()));
    let new = Device::new("another", "Three");
    assert!(asked(&host, &admin, &new).then_alone);
    assert!(host.lines.lock().unwrap().iter().any(|l| l.contains("did not let Three in")), "{:#?}", host.lines);
    alone_in(&host, &admin, &Device::new("another", "Four"));

    // Both know it after a start.
    admin.restart();
    until("they meet again", &[&host, &admin], || {
        finds(&host, &admin);
        admin.online() == ["Admin", "Mac"]
    });
    alone_in(&host, &admin, &Device::new("another", "Five"));
}

/// Where the key of an admin is in a file, its host asks about each device.
#[test]
fn an_admin_without_a_chip_has_each_device_asked_about() {
    let (host, admin) = (Device::host("file"), Device::in_files("file", "Admin"));
    comes(&host, &admin);
    until("they see each other", &[&host, &admin], || admin.online() == ["Admin", "Mac"]);
    make_admin(&host, &admin, true);
    set_alone(&host, &admin, true);
    for name in ["One", "Two"] {
        assert!(!asked(&host, &admin, &Device::new("file", name)).then_alone);
        assert!(!alone(&host));
    }
    // It made no secret, so none went to the host.
    let line = "this admin sends no secret, so the main device asks its person: locks/in_file";
    assert_eq!(admin.lines.lock().unwrap().iter().filter(|l| l.contains(line)).count(), 2);
    admin.engine.close();
    let records = Disk::open(&admin.dir, &File).unwrap().unwrap().load().unwrap();
    assert!(!records.iter().any(|(name, _)| *name == RecordName::AdminSecret));
}

/// The locks stay behind when the group moves: the person at the new main
/// device lets each admin in once more.
#[test]
fn the_locks_do_not_move_with_the_group() {
    let (host, admin, key) = with_chip("moves");
    set_alone(&host, &admin, true);
    let tab = Device::new("moves", "iPad");
    asked(&host, &admin, &tab);
    until("the lock", &[&host, &admin], || alone(&host));
    until("the copy of the group", &[&host, &tab], || device(&host, "iPad").group_copy());
    host.engine.close();

    let (moves, _) =
        tab.open_process(Kind::ChangeRoot(ChangeRoot { keys_in_file: true, ..Default::default() })).unwrap();
    tab.answer(&moves, 0, A::Sheet(Sheet { sheet: Some(sheet::Sheet::Text(key)) })).unwrap();
    let list = |s: &State| if let State::Preview(p) = s { Some(p.clone()) } else { None };
    let (_, p) = tab.follow(&moves, "list", list);
    let mac = p.rows.iter().filter_map(|r| r.device.clone()).find(|d| d.name == "Mac").unwrap();
    tab.answer(&moves, 0, A::LeaveOut(LeaveOut { devices: vec![mac.id] })).unwrap();
    let (version, _) = tab.follow(&moves, "list", list);
    tab.answer(&moves, version, A::Confirm(true)).unwrap();
    tab.answer(&moves, 0, A::Saved(true)).unwrap();
    until("the admin knows its new main device", &[&tab, &admin], || {
        announced(&admin, &tab);
        admin.online() == ["Admin", "iPad"]
    });

    assert!(!alone(&tab));
    assert!(asked(&tab, &admin, &Device::new("moves", "One")).then_alone);
    until("the lock", &[&tab, &admin], || alone(&tab));
    alone_in(&tab, &admin, &Device::new("moves", "Two"));
}

/// `d` announces itself on the network, and `by` hears of it.
fn announced(by: &Device, d: &Device) {
    let R::HostListen(l) = d.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
    let port = u16::try_from(l.port).unwrap();
    let place = Place { name: std::array::from_fn(|i| *d.name.as_bytes().get(i).unwrap_or(&0)), port };
    let lan = |d: &Device| d.lan.lock().unwrap().clone().unwrap();
    let (_, marks) = lan(d).marks(&place).expect("the time is known");
    lan(by).announced(d.name, &[(std::net::Ipv4Addr::LOCALHOST, port).into()], place, marks);
}
