// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The person changes the group while its other devices are off, and sees which
//! of them have the copy of the group (docs/bus-owner.md, "The copy of the
//! group").

#[allow(dead_code, reason = "the other tests of the engine use the rest of it")]
mod devices;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::bus::group_copy::{Answered, Opens};
use cbb_core::sheet;
use cbb_engine::Engine as _;
use cbb_engine::cpb::lan::copies;
use devices::{Device, let_in, scanned, until};

/// A new device comes into the group of the host.
fn joins(host: &Device, new: &Device) {
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let_in((host, &adds), (new, &joins));
}

/// The group of these devices, all of which have the copy of it as it is.
fn group(tag: &str, others: &[&'static str]) -> (Device, Vec<Device>) {
    let host = Device::host(tag);
    let others: Vec<_> = others
        .iter()
        .map(|name| {
            let d = Device::new(tag, name);
            joins(&host, &d);
            d
        })
        .collect();
    (host, others)
}

/// A device that ran anew is found on the network again.
fn comes_back(host: &Device, d: &mut Device) {
    d.restart();
    let R::HostListen(l) = d.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
    let at: SocketAddr = (Ipv4Addr::LOCALHOST, u16::try_from(l.port).unwrap()).into();
    let found = api::HostFound { key: d.name.into(), addrs: vec![at.to_string()], ..Default::default() };
    host.engine.call(Op::HostFound(found)).unwrap();
}

fn all(d: &Device) -> Vec<api::Device> {
    let list = d.engine.call(Op::DevicesList(api::DevicesList { offline: true }));
    let Ok(R::DevicesList(l)) = list else { panic!("{list:?}") };
    l.devices
}

fn names(d: &Device) -> Vec<String> {
    let mut names: Vec<_> = all(d).into_iter().map(|d| d.name).collect();
    names.sort_unstable();
    names
}

fn notices(d: &Device) -> Vec<api::Notice> {
    let R::GroupNotices(n) = d.engine.call(Op::GroupNotices(api::GroupNotices {})).unwrap() else { panic!() };
    n.notices
}

fn remove(d: &Device, gone: &[&str]) -> Result<api::MembersRemoveResult, api::Error> {
    let devices = all(d);
    let mut ids = gone.iter().map(|n| devices.iter().find(|d| d.name == *n).expect(n).id.clone());
    let device = ids.next().unwrap();
    match d.engine.call(Op::MembersRemove(api::MembersRemove { device, others: ids.collect() }))? {
        R::MembersRemove(r) => Ok(r),
        r => panic!("{r:?}"),
    }
}

/// What a device outside with the recovery key hears from this one.
fn gives(d: &Device, key: &str) -> Option<Answered> {
    let R::HostListen(l) = d.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
    let at = (Ipv4Addr::LOCALHOST, u16::try_from(l.port).unwrap()).into();
    copies::ask(at, &Opens::of(&sheet::read(key).unwrap().secret)).unwrap()
}

/// What the host says of the copy on each of the others.
fn copies(d: &Device) -> Vec<(String, Option<bool>)> {
    let mut all: Vec<_> = all(d).into_iter().filter(|d| !d.self_).map(|d| (d.name, d.group_copy)).collect();
    all.sort_unstable();
    all
}

/// The other devices are off: a removal is done at once, and the person sees who
/// has the copy of the group as it is now once each of them is back.
#[test]
fn a_removal_waits_for_nobody() {
    let (host, mut others) = group("removes", &["Pixel", "iPad"]);
    until("all have the copy", &[&host], || copies(&host).iter().all(|(_, has)| *has == Some(true)));
    others.iter().for_each(|d| d.engine.close());
    until("they are gone", &[&host], || host.online() == ["Mac"]);
    assert_eq!(remove(&host, &["iPad"]).unwrap().device.unwrap().name, "iPad");
    assert_eq!(names(&host), ["Mac", "Pixel"]);
    assert_eq!((copies(&host), notices(&host)), (vec![("Pixel".to_owned(), Some(false))], vec![]));

    comes_back(&host, &mut others[0]);
    until("it has the copy too", &[&host, &others[0]], || copies(&host)[0].1 == Some(true));
    assert_eq!(names(&others[0]), ["Mac", "Pixel"]);
}

/// Two lost devices go in one removal.
#[test]
fn two_lost_devices_go_together() {
    let (host, others) = group("both", &["Pixel", "iPad"]);
    others.iter().for_each(|d| d.engine.close());
    let r = remove(&host, &["iPad", "Pixel"]).unwrap();
    assert_eq!(r.device.unwrap().name, "iPad");
    assert_eq!(r.others.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Pixel"]);
    assert_eq!(names(&host), ["Mac"]);
    assert_eq!(notices(&host), []);
}

/// The person adds a device while the other one is off: it is in at once.
#[test]
fn a_new_device_waits_for_nobody() {
    let (host, mut others) = group("adds", &["Pixel"]);
    others[0].engine.close();
    until("it is gone", &[&host], || host.online() == ["Mac"]);
    let new = Device::new("adds", "iPad");
    joins(&host, &new);
    assert_eq!(names(&host), ["Mac", "Pixel", "iPad"]);
    until("the new one has the copy", &[&host, &new], || copies(&host)[1] == ("iPad".to_owned(), Some(true)));
    assert_eq!(copies(&host)[0], ("Pixel".to_owned(), Some(false)));

    comes_back(&host, &mut others[0]);
    until("the other one has the new copy", &[&host, &others[0]], || copies(&host)[0].1 == Some(true));
}

/// The person has a device keep no copy, and lets it again.
#[test]
fn the_person_says_who_keeps_a_copy() {
    let (host, key) = Device::host_and_key("keeps");
    let one = Device::new("keeps", "Pixel");
    joins(&host, &one);
    let pixel = all(&host).into_iter().find(|d| d.name == "Pixel").unwrap().id;
    let set = |d: &Device, on| {
        let op = Op::MembersKeepCopy(api::MembersKeepCopy { device: pixel.clone(), on });
        d.engine.call(op)
    };
    let of = |d: &Device| all(d).into_iter().find(|d| d.name == "Pixel").unwrap();
    let offers = |action: &str| of(&host).actions.iter().any(|a| a == action);
    until("it has the copy", &[&host], || of(&host).group_copy == Some(true));
    assert!(offers("drop_copy") && !offers("keep_copy"));
    assert_eq!(set(&one, false).unwrap_err().code, "rights/not_root");
    set(&host, false).unwrap();
    until("it has none", &[&host], || of(&host).group_copy.is_none());
    until("it gives none", &[&host], || gives(&one, &key).is_none());
    assert!(matches!(gives(&host, &key), Some(Answered::Copy { .. })), "the main device keeps one always");
    assert!(offers("keep_copy") && !offers("drop_copy"));
    set(&host, true).unwrap();
    until("it has one again", &[&host], || of(&host).group_copy == Some(true));
    assert!(matches!(gives(&one, &key), Some(Answered::Copy { .. })));
    let mac = all(&host).into_iter().find(|d| d.self_).unwrap().id;
    let own = Op::MembersKeepCopy(api::MembersKeepCopy { device: mac, on: false });
    assert_eq!(host.engine.call(own).unwrap_err().code, "devices/unknown");
}

/// The records of a device that is off.
fn files(d: &Device) -> Vec<(PathBuf, Vec<u8>)> {
    let all = std::fs::read_dir(d.dir.join("bus")).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file());
    all.map(|f| (f.clone(), std::fs::read(f).unwrap())).collect()
}

fn put_back(d: &Device, before: &[(PathBuf, Vec<u8>)]) {
    for (f, _) in files(d) {
        std::fs::remove_file(f).unwrap();
    }
    for (f, bytes) in before {
        std::fs::write(f, bytes).unwrap();
    }
}

/// A laptop is put back to a day before, records and all: its key is in use
/// twice, as far as the group sees. The host says which device it is, also
/// after it ran anew, until the person takes it out.
#[test]
fn the_host_names_a_device_whose_key_is_copied() {
    let (mut host, mut others) = group("copied", &["MacBook"]);
    let mut laptop = others.remove(0);
    let device = all(&host).iter().find(|d| d.name == "MacBook").map(|d| cbb_core::bytes::hex(&d.id)).unwrap();
    laptop.engine.close();
    let before = files(&laptop);
    comes_back(&host, &mut laptop);
    until("the laptop is back", &[&host, &laptop], || all(&host).iter().any(|d| d.name == "MacBook" && d.online));
    assert_eq!(notices(&host).iter().filter(|n| n.kind == "device_key_copied").count(), 0);

    laptop.engine.close();
    put_back(&laptop, &before);
    comes_back(&host, &mut laptop);
    let says = |d: &Device| notices(d).into_iter().find(|n| n.kind == "device_key_copied");
    until("the host names it", &[&host, &laptop], || says(&host).is_some());
    let n = says(&host).unwrap();
    assert_eq!((n.args["device"].as_str(), n.args["name"].as_str(), n.dismissable), (&*device, "MacBook", false));
    host.restart();
    until("the host names it after it ran anew", &[&host], || says(&host).is_some());
    remove(&host, &["MacBook"]).unwrap();
    assert!(says(&host).is_none());
}

/// The main device is put back to a day before, records and all, and changes
/// the group anew. The owner key signed two states with one number then, and
/// the phone, which has the first one, says so, also after it ran anew.
#[test]
fn a_phone_says_that_the_owner_key_signed_twice() {
    let (mut host, mut others) = group("twice", &["Pixel", "iPad"]);
    until("all have the copy", &[&host], || copies(&host).iter().all(|(_, has)| *has == Some(true)));
    host.engine.close();
    let before = files(&host);
    host.restart();
    comes_back(&host, &mut others[0]);
    until("the phone is back", &[&host, &others[0]], || host.online().contains(&"Pixel".to_owned()));
    let ipad = all(&host).into_iter().find(|d| d.name == "iPad").unwrap().id;
    host.engine.call(Op::MembersKeepCopy(api::MembersKeepCopy { device: ipad, on: false })).unwrap();
    until("the phone has the change", &[&host, &others[0]], || copies(&host)[0] == ("Pixel".to_owned(), Some(true)));
    let says = |d: &Device| notices(d).into_iter().find(|n| n.kind == "group_conflict");
    assert_eq!(says(&others[0]), None);

    others.iter().for_each(|d| d.engine.close());
    host.engine.close();
    put_back(&host, &before);
    host.restart();
    remove(&host, &["iPad"]).unwrap();
    // The second session since then is one more than the phone knows of.
    host.restart();
    comes_back(&host, &mut others[0]);
    until("the phone says so", &[&host, &others[0]], || says(&others[0]).is_some());
    let n = says(&others[0]).unwrap();
    assert!(!n.dismissable && n.id.starts_with("group_conflict/"), "{n:?}");
    others[0].restart();
    assert_eq!(says(&others[0]), Some(n), "after it ran anew");
}
