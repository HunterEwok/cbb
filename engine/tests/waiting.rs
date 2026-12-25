// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What an app sees while a change of the group waits for another device to have
//! the copy of the group (docs/bus-owner.md, "The copy of the group").

#[allow(dead_code, reason = "the other tests of the engine use the rest of it")]
mod devices;

use std::net::{Ipv4Addr, SocketAddr};

use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_state::State;
use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_engine::Engine as _;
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

/// The only other device is away: the person hears that the removal waits and
/// for what, and it is done once that device comes back.
#[test]
fn a_removal_waits_for_another_device() {
    let (mut host, mut others) = group("wait", &["Pixel", "iPad"]);
    others.iter().for_each(|d| d.engine.close());
    until("they are gone", &[&host], || host.online() == ["Mac"]);
    let e = remove(&host, &["iPad"]).unwrap_err();
    assert_eq!((e.code.as_str(), e.kind()), ("group/waits", api::error::Kind::Failed));
    assert!(e.message.contains("Turn one of them on"), "{e:?}");
    assert_eq!(names(&host), ["Mac", "Pixel", "iPad"]);
    let said = notices(&host);
    assert_eq!(said.iter().map(|n| (n.kind.as_str(), n.dismissable)).collect::<Vec<_>>(), [("change_waits", false)]);
    let id = said[0].id.clone();
    let _ = host.engine.call(Op::GroupDismiss(api::GroupDismiss { id }));
    assert_eq!(notices(&host), said, "it stays for as long as it is true");
    assert_eq!(remove(&host, &["Pixel"]).unwrap_err().code, "group/waits", "one change at a time");

    host.restart();
    until("it is known after a restart", &[&host], || !notices(&host).is_empty());
    comes_back(&host, &mut others[0]);
    until("the removal is done", &[&host, &others[0]], || names(&host) == ["Mac", "Pixel"]);
    until("nothing waits", &[&host], || notices(&host).is_empty());
}

/// Two lost devices go in one removal, which waits for neither of them.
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

/// The person adds a device while the other one is away: the state of the
/// process says what it waits for, on the way to its end.
#[test]
fn a_new_device_waits_for_another_one() {
    let (host, mut others) = group("adds", &["Pixel"]);
    others[0].engine.close();
    until("it is gone", &[&host], || host.online() == ["Mac"]);
    let new = Device::new("adds", "iPad");
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let (version, _) = host.asked(&adds);
    host.answer(&adds, version, A::Confirm(true)).unwrap();
    let waits = |s: &State| matches!(s, State::Connecting(c) if c.waits && c.name == "iPad").then_some(());
    host.follow(&adds, "word that it waits", waits);
    assert!(!new.hello().in_group);
    assert_eq!(names(&host), ["Mac", "Pixel"]);

    comes_back(&host, &mut others[0]);
    assert_eq!(host.done(&adds).device.unwrap().name, "iPad");
    new.done(&joins);
    assert_eq!(names(&host), ["Mac", "Pixel", "iPad"]);
}
