// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device joins the group of a host, as the two apps see it, over real
//! connections (docs/bus-joining.md).

#[allow(dead_code, reason = "the tests of a move use the rest of it")]
mod devices;

use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_open::{AddDevice, Join, Kind, join};
use cbb_api::v1::process_state::State;
use cbb_api::v1::{self as api, event::Event as E, request::Op, response::Result as R};
use cbb_engine::Engine;
use devices::{Device, exchange, let_in, scanned, until};

fn typed(digits: &str) -> Kind {
    Kind::AddDevice(AddDevice { digits: digits.into(), ..Default::default() })
}

fn by(line: &str) -> Kind {
    Kind::Join(Join { code: Some(join::Code::Qr(line.into())), ..Default::default() })
}

#[test]
fn the_host_scans_the_code_of_a_new_device() {
    let (host, mut new) = (Device::host("scan"), Device::new("scan", "Pixel"));
    host.copy("copied before");
    let (joins, code) = new.shows();
    assert!(code.qr.starts_with("cbb://joiner?") && code.digits.len() == 8 && code.expires_ms > 0, "{code:?}");
    assert!(!new.hello().in_group);

    let (adds, state) = host.open_process(scanned(&code.qr)).unwrap();
    assert!(matches!(state, State::Connecting(_)), "{state:?}");
    let (version, _) = host.asked(&adds);
    assert_eq!(host.answer(&adds, version - 1, A::Confirm(true)).unwrap_err().code, "process/stale");
    let_in((&host, &adds), (&new, &joins));
    until("the copy from before", &[&host, &new], || new.came("copied before") == 1);
    exchange(&host, &new, "first");

    // The group is on the disk of the new device. It has no address of the host
    // but the one that found it.
    new.restart();
    assert!(new.hello().in_group);
    let R::HostListen(l) = new.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
    let found =
        api::HostFound { key: "new".into(), addrs: vec![format!("127.0.0.1:{}", l.port)], ..Default::default() };
    host.engine.call(Op::HostFound(found)).unwrap();
    exchange(&host, &new, "second");

    let ends = |d: &Device| d.events.lock().unwrap().iter().filter(|e| matches!(e, E::Process(_))).count();
    assert_eq!((ends(&host), ends(&new)), (2, 1), "everybody hears how a process ended, and no more");
    let said = format!("{:?}{:?}", new.lines.lock().unwrap(), new.events.lock().unwrap());
    let secret = code.qr.trim_start_matches("cbb://joiner?");
    assert!(!said.contains(&secret[4..40]) && !said.contains(&code.digits), "{said}");
}

#[test]
fn the_new_device_scans_the_code_of_the_host() {
    let (host, new) = (Device::host("pair"), Device::new("pair", "Pixel"));
    let (adds, state) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    let State::ShowCode(code) = state else { panic!("{state:?}") };
    assert!(code.qr.starts_with("cbb://pair?") && code.digits.is_empty(), "{code:?}");
    let (joins, _) = new.open_process(by(&code.qr)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    exchange(&host, &new, "pair");
}

#[test]
fn a_person_types_the_digits_of_the_new_device() {
    let (host, new) = (Device::host("digits"), Device::new("digits", "Pixel"));
    let (joins, code) = new.shows();
    let first = if code.digits.starts_with('9') { '0' } else { '9' };
    let (adds, _) = host.open_process(typed(&format!("{first}{}", &code.digits[1..]))).unwrap();
    host.hears_of(&new);
    assert_eq!(host.fails(&adds), "join/wrong_digits");
    let error = |s: &State| match s {
        State::ShowCode(c) => c.digits_error.as_ref().map(|e| (e.code.clone(), c.digits.clone())),
        _ => None,
    };
    let (_, (why, still)) = new.follow(&joins, "word of the wrong digits", error);
    assert_eq!((why.as_str(), still), ("join/digits_wrong", code.digits.clone()));

    // Only the person has it show other digits.
    new.answer(&joins, 0, A::Digits(true)).unwrap();
    let fresh = |s: &State| match s {
        State::ShowCode(c) if c.digits_error.is_none() && c.digits != code.digits => Some(c.clone()),
        _ => None,
    };
    let (_, other) = new.follow(&joins, "other digits", fresh);
    assert_eq!(other.qr, code.qr);
    let spaced = format!("{} {}", &other.digits[..4], &other.digits[4..]);
    let (adds, _) = host.open_process(typed(&spaced)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    exchange(&host, &new, "digits");
}

#[test]
fn who_is_not_let_in_keeps_nothing() {
    let (host, new) = (Device::host("refused"), Device::new("refused", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let (version, _) = host.asked(&adds);
    host.answer(&adds, version, A::Confirm(false)).unwrap();
    assert_eq!(new.fails(&joins), "join/refused");
    let own = || Kind::Join(Join { code: Some(join::Code::OwnCode(join::OwnCode {})), ..Default::default() });
    assert_eq!(new.goes_on(&joins, own()).unwrap_err().code, "process/unknown", "it ended");
    assert_eq!(new.files(), ["lock"]);
    assert!(!new.hello().in_group && new.lan.lock().unwrap().is_none());
    assert_eq!(new.exchanges.lock().unwrap().last(), Some(&false));
    host.follow(&adds, "end", |s| matches!(s, State::Closed(_)).then_some(()));
    let again = Kind::AddDevice(AddDevice::default());
    assert_eq!(host.goes_on(&adds, again).unwrap_err().code, "process/unknown", "it ended");

    // It may begin again, and the person at it may go away.
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    host.asked(&adds);
    new.close(&joins);
    assert_eq!(new.files(), ["lock"]);
    // Or the person at the host.
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    host.asked(&adds);
    host.close(&adds);
    assert_eq!(new.fails(&joins), "join/refused");

    // The end of the program ends it too.
    let (joins, _) = new.shows();
    new.engine.close();
    let gone = new.engine.call(Op::ProcessNext(api::ProcessNext { process: joins, ..Default::default() }));
    assert_eq!(gone.unwrap_err().code, "engine/closed");
    assert_eq!(new.files(), ["lock"]);
    assert_eq!(host.online(), ["Mac"]);
}

/// The person closes the group while another device waits for the answer: the
/// one that is in erases the group, and the one that waits is refused.
#[test]
fn a_group_that_is_closed_lets_nobody_in() {
    let (mut host, new) = (Device::host("closed"), Device::new("closed", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    exchange(&host, &new, "closed");

    let late = Device::new("closed", "Tablet");
    let (waits, code) = late.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    host.asked(&adds);
    let leave = |d: &Device, close| d.engine.call(Op::GroupLeave(api::GroupLeave { close, ..Default::default() }));
    let done = |closed| Ok(R::GroupLeave(api::GroupLeaveResult { closed }));
    assert_eq!(leave(&host, true), done(true));
    assert_eq!(host.fails(&adds), "group/closed");
    assert_eq!(late.fails(&waits), "join/refused");
    until("it erases the group", &[&host, &new], || !new.hello().in_group);
    assert!(late.engine.call(Op::GroupLeave(api::GroupLeave { close: false, ..Default::default() })).is_err());

    host.restart();
    let refused = |kind| host.open_process(kind).unwrap_err().code;
    assert_eq!(refused(scanned(&late.shows().1.qr)), "group/closed");
    assert_eq!(refused(Kind::AddDevice(AddDevice::default())), "group/closed");
    assert_eq!(leave(&host, false), done(false));
    assert!(!host.hello().in_group);
}

/// The person types while this device shows its own code: another process
/// takes the place of that one, and what is no code is a state of it.
#[test]
fn a_person_types_beside_the_code() {
    let (host, new) = (Device::host("beside"), Device::new("beside", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    let refused = |d: &Device, id: &str, kind| d.goes_on(id, kind).unwrap_err().code;
    assert_eq!(refused(&host, "another", typed(&code.digits)), "process/unknown");
    assert_eq!(refused(&host, &adds, Kind::Invite(Default::default())), "process/unknown");

    let (wrong, State::Failed(f)) = host.goes_on(&adds, typed("12345678")).unwrap() else { panic!() };
    assert!(f.retry && f.error.unwrap().code == "join/digits" && wrong != adds);
    assert_eq!(refused(&host, &adds, typed(&code.digits)), "process/unknown");
    // What the person cannot put right with another code is an error of the call.
    let unnamed = Kind::Join(Join { name: "\n".into(), ..Default::default() });
    assert_eq!(refused(&new, &joins, unnamed), "devices/name");
    let (adds, _) = host.goes_on(&wrong, typed(&code.digits)).unwrap();
    host.hears_of(&new);
    let_in((&host, &adds), (&new, &joins));

    // One that ended keeps no place.
    assert_eq!(refused(&host, &adds, Kind::AddDevice(AddDevice::default())), "process/unknown");
    let other = Device::new("beside", "Tablet");
    let (joins, own) = other.shows();
    let (joins, State::Failed(f)) = other.goes_on(&joins, by(&own.qr)).unwrap() else { panic!() };
    assert!(f.retry && f.error.unwrap().code == "join/own_code");
    let (adds, State::ShowCode(pair)) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap() else {
        panic!()
    };
    let (joins, _) = other.goes_on(&joins, by(&pair.qr)).unwrap();
    let_in((&host, &adds), (&other, &joins));
    assert!(other.hello().in_group);
}

#[test]
fn what_is_no_code_begins_nothing() {
    let (host, new) = (Device::host("codes"), Device::new("codes", "Pixel"));
    let code = |d: &Device, kind| d.open_process(kind).unwrap_err().code;
    let (joins, own) = new.shows();
    assert_eq!(code(&host, scanned("https://cbb.tools")), "join/not_code");
    for no in ["12a", "1234567", "12345678"] {
        assert_eq!(code(&host, typed(no)), "join/digits", "{no}");
    }
    let (_, State::ShowCode(pair)) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap() else {
        panic!()
    };
    assert_eq!(code(&host, scanned(&pair.qr)), "join/group_code");
    assert_eq!(code(&host, by(&own.qr)), "group/already");
    assert_eq!(new.answer(&joins, 1, A::Confirm(true)).unwrap_err().code, "process/answer");

    assert_eq!(code(&new, by(&own.qr)), "join/own_code");
    assert_eq!(code(&new, by("cbb://pair?")), "join/not_code");
    let digits = join::Code::Digits("12345678".into());
    assert_eq!(code(&new, Kind::Join(Join { code: Some(digits), ..Default::default() })), "join/host_digits");
    assert_eq!(code(&new, Kind::AddDevice(AddDevice::default())), "group/none");
    assert_eq!(new.files(), ["lock"]);
}
