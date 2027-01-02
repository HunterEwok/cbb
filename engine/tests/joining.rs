// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device joins the group of a host, as the two apps see it, over real
//! connections (docs/bus-joining.md).

#[allow(dead_code, reason = "the tests of a move use the rest of it")]
mod devices;
#[path = "joining/locks.rs"]
mod locks;
#[path = "joining/screens.rs"]
mod screens;
#[path = "joining/watch.rs"]
mod watch;

use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_open::{AddDevice, AdmitRequest, Join, Kind, join};
use cbb_api::v1::process_state::{Carried, Confirm, State, carried::Stage};
use cbb_api::v1::{self as api, DeviceKind, KeyLevel, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::joining::CODE_S;
use cbb_engine::Engine;
use devices::{Device, exchange, is_end, let_in, scanned, until};

fn typed(digits: &str) -> Kind {
    Kind::AddDevice(AddDevice { digits: digits.into(), ..Default::default() })
}

fn by(line: &str) -> Kind {
    Kind::Join(Join { code: Some(join::Code::Qr(line.into())), ..Default::default() })
}

/// The system of `host` finds `new` on the local network.
fn finds(host: &Device, new: &Device) {
    let R::HostListen(l) = new.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
    let found =
        api::HostFound { key: "new".into(), addrs: vec![format!("127.0.0.1:{}", l.port)], ..Default::default() };
    host.engine.call(Op::HostFound(found)).unwrap();
}

/// A new device looks for the code of the host for no longer than that.
#[test]
fn a_code_is_good_for_five_minutes_at_most() {
    let host = Device::host("term");
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let most = u64::from(CODE_S);
    for (asked, good) in [(0, most), (60, 60), (300, most), (3600, most), (u32::MAX, most)] {
        let begun = now();
        let (process, state) =
            host.open_process(Kind::AddDevice(AddDevice { expires_s: asked, ..Default::default() })).unwrap();
        let State::ShowCode(code) = state else { panic!("{state:?}") };
        let until = begun + good * 1000..=now() + good * 1000;
        assert!(until.contains(&code.expires_ms), "{asked}: {} is not in {until:?}", code.expires_ms);
        host.close(&process);
    }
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
    exchange(&host, &new, "first");
    assert_eq!(new.came("copied before"), 0, "a copy goes once, to those who are there");

    // The group is on the disk of the new device. It has no address of the host
    // but the one that found it.
    new.restart();
    assert!(new.hello().in_group);
    finds(&host, &new);
    exchange(&host, &new, "second");

    let ends = |d: &Device| d.events.lock().unwrap().iter().filter(|e| is_end(e)).count();
    assert_eq!((ends(&host), ends(&new)), (2, 1), "everybody hears once how a process ended");
    let said = format!("{:?}{:?}", new.lines.lock().unwrap(), new.events.lock().unwrap());
    let secret = code.qr.trim_start_matches("cbb://joiner?");
    assert!(!said.contains(&secret[4..40]) && !said.contains(&code.digits), "{said}");
}

/// An app follows a process by its events alone (docs/api.md, "Processes").
#[test]
fn both_ends_hear_every_state_of_a_joining() {
    let (host, new) = (Device::host("states"), Device::new("states", "Pixel"));
    let (joins, code) = new.shows();
    let first = if code.digits.starts_with('9') { '0' } else { '9' };
    let (wrong, _) = host.open_process(typed(&format!("{first}{}", &code.digits[1..]))).unwrap();
    host.hears_of(&new);
    assert_eq!(host.fails(&wrong), "join/wrong_digits");
    let (adds, _) = host.goes_on(&wrong, scanned(&code.qr)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    for (d, process) in [(&host, &adds), (&new, &joins)] {
        let events = d.events.lock().unwrap();
        let told = events.iter().filter_map(|e| match e {
            E::Process(s) if s.process == *process => Some((s.version, s.state.clone().unwrap())),
            _ => None,
        });
        let mut told: Vec<_> = told.collect();
        // Two threads of the engine may tell of two states at once.
        told.sort_by_key(|(version, _)| *version);
        // The first one came with the answer that opened the process.
        let versions: Vec<_> = told.iter().map(|(version, _)| *version).collect();
        assert_eq!(versions, (2..2 + told.len() as u64).collect::<Vec<_>>(), "{}: {told:?}", d.name);
        assert!(told.len() > 2 && matches!(told.last(), Some((_, State::Done(_)))), "{}: {told:?}", d.name);
    }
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

/// Everything is on once a device is in, the internet too, and no start of the program
/// turns on again what its person turned off. What others may do there is off again
/// once it left. Nothing of that turns on where the group was made.
#[test]
fn a_device_that_joins_allows_everything() {
    let (host, mut new) = (Device::host("allows"), Device::new("allows", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    host.asked(&adds);
    assert!(new.allows.lock().unwrap().is_empty(), "it is in no group yet");
    let_in((&host, &adds), (&new, &joins));
    assert_eq!((&*new.allows.lock().unwrap(), new.away()), (&vec![true], true));
    assert_eq!((&*host.allows.lock().unwrap(), host.away()), (&vec![], false));

    let set = api::AwaySet { on: false, ..Default::default() };
    new.engine.call(Op::AwaySet(set)).unwrap();
    new.restart();
    assert!(new.hello().in_group);
    assert_eq!((&*new.allows.lock().unwrap(), new.away()), (&vec![true], false));
    new.engine.call(Op::GroupLeave(api::GroupLeave::default())).unwrap();
    assert!(!new.hello().in_group);
    assert_eq!(*new.allows.lock().unwrap(), [true, false]);
}

#[test]
fn who_is_not_let_in_keeps_nothing() {
    let (host, new) = (Device::host("refused"), Device::new("refused", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let (version, _) = host.asked(&adds);
    host.answer(&adds, version, A::Confirm(false)).unwrap();
    assert_eq!(new.fails(&joins), "join/refused");
    let own = || Kind::Join(Join { code: Some(join::Code::OwnCode(join::OwnCode::default())), ..Default::default() });
    assert_eq!(new.goes_on(&joins, own()).unwrap_err().code, "process/unknown", "it ended");
    assert_eq!(new.files(), ["lock"]);
    assert!(!new.hello().in_group && new.lan.lock().unwrap().is_none());
    assert_eq!(new.exchanges.lock().unwrap().last(), Some(&false));
    assert!(!new.allows.lock().unwrap().contains(&true), "nothing was turned on");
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

/// Another program begins to add a device: the one before hears so, and not that
/// there is nothing.
#[test]
fn who_another_takes_the_place_of_hears_it() {
    let (host, new) = (Device::host("replaced"), Device::new("replaced", "Pixel"));
    let adds = || Kind::AddDevice(AddDevice::default());
    let replaced = |s: &State| if let State::Closed(c) = s { Some(c.reason.clone()) } else { None };
    let (first, _) = host.open_process(adds()).unwrap();
    std::thread::scope(|s| {
        let waits = s.spawn(|| host.follow(&first, "end", replaced).1);
        let (_, code) = new.shows();
        let (second, _) = host.open_process(scanned(&code.qr)).unwrap();
        assert_eq!(waits.join().unwrap(), "replaced");
        host.asked(&second);
        // The question goes with it, and who asks later hears the same.
        host.open_process(adds()).unwrap();
        assert_eq!(host.follow(&second, "end", replaced).1, "replaced");
    });
    let ends = |e: &E| matches!(e, E::Process(s) if s.state.as_ref().and_then(replaced).is_some());
    assert_eq!(host.events.lock().unwrap().iter().filter(|e| ends(e)).count(), 2);
    let (joins, _) = new.shows();
    new.shows();
    assert_eq!(new.follow(&joins, "end", replaced).1, "replaced");
    // One that its own program closed is gone.
    let (third, _) = host.open_process(adds()).unwrap();
    host.close(&third);
    let gone = host.engine.call(Op::ProcessNext(api::ProcessNext { process: third, ..Default::default() }));
    assert_eq!(gone.unwrap_err().code, "process/unknown");
}

/// The line of a code that is over: the new device stops by itself, and keeps
/// nothing.
#[test]
fn a_new_device_does_not_look_forever() {
    let (host, new) = (Device::host("over"), Device::new("over", "Pixel"));
    let (adds, State::ShowCode(pair)) = host.open_process(Kind::AddDevice(AddDevice::default())).unwrap() else {
        panic!()
    };
    host.close(&adds);
    let (joins, _) = new.open_process(by(&pair.qr)).unwrap();
    new.ahead.store(u64::from(CODE_S) * 1000, Ordering::SeqCst);
    assert_eq!(new.fails(&joins), "join/no_answer");
    assert_eq!(new.files(), ["lock"]);
    assert!(!new.hello().in_group);
}

/// The main device says where its code is of no use, and shows none that is of
/// use nowhere.
#[test]
fn the_code_says_which_networks_it_leaves_out() {
    let host = Device::host("strange");
    let adds = || host.open_process(Kind::AddDevice(AddDevice::default()));
    let strange = || {
        let (_, State::ShowCode(c)) = adds().unwrap() else { panic!() };
        c.strange
    };
    assert_eq!(strange(), Vec::<String>::new());
    *host.strange.lock().unwrap() = (vec!["eth1".into()], false);
    assert_eq!(strange(), ["eth1"]);
    *host.strange.lock().unwrap() = (vec!["eth0".into(), "eth1".into()], true);
    let e = adds().unwrap_err();
    assert_eq!((e.code.as_str(), e.details.as_str()), ("join/strange_network", "eth0, eth1"));
    *host.strange.lock().unwrap() = (Vec::new(), true);
    assert_eq!(adds().unwrap_err().code, "join/no_network");
}

/// The device is gone when the person says yes: the group has it by the name
/// it asked with.
#[test]
fn a_device_that_went_before_the_answer_has_its_name() {
    let (host, new) = (Device::host("gone"), Device::new("gone", "Pixel"));
    let (_, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let (version, _) = host.asked(&adds);
    new.engine.close();
    host.answer(&adds, version, A::Confirm(true)).unwrap();
    let names = || {
        let Ok(R::DevicesList(l)) = host.engine.call(Op::DevicesList(api::DevicesList { offline: true })) else {
            panic!()
        };
        l.devices.into_iter().map(|d| d.name).collect::<Vec<_>>()
    };
    assert_eq!(names(), ["Mac", "Pixel"]);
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

/// The main device noted what the new one is when it let it in, and shows that
/// whatever the device says later.
#[test]
fn what_a_device_is_does_not_change_by_its_word() {
    let (host, mut new) = (Device::host("kind"), Device::new("kind", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let_in((&host, &adds), (&new, &joins));
    exchange(&host, &new, "first");
    *new.form.lock().unwrap() = Some("phone");
    new.restart();
    finds(&host, &new);
    until("they meet again", &[&host, &new], || {
        host.lines.lock().unwrap().iter().any(|l| l.contains("kind: Phone } of itself")) && host.online().len() == 2
    });
    assert_eq!(host.keys(), [(KeyLevel::KeyFiles, DeviceKind::Computer); 2]);
}

/// A host and its admin, which see each other.
fn with_admin(tag: &str) -> (Device, Device) {
    let (host, admin) = (Device::host(tag), Device::new(tag, "Admin"));
    let (joins, code) = admin.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let_in((&host, &adds), (&admin, &joins));
    until("they see each other", &[&host, &admin], || admin.online() == ["Admin", "Mac"]);
    make_admin(&host, &admin, true);
    (host, admin)
}

fn make_admin(host: &Device, admin: &Device, on: bool) {
    let R::EngineStatus(s) = admin.engine.call(Op::EngineStatus(Default::default())).unwrap() else { panic!() };
    let device = s.device.unwrap().id;
    let op = if on { Op::AdminsMake(api::AdminsMake { device }) } else { Op::AdminsTake(api::AdminsTake { device }) };
    host.engine.call(op).unwrap();
    let role = if on { Role::Admin } else { Role::Member };
    until("it knows its rights", &[host, admin], || admin.hello().role() == role);
}

impl Device {
    /// The request of a new device that waits here, as its notice says.
    fn requests(&self) -> Vec<api::Notice> {
        let R::GroupNotices(n) = self.engine.call(Op::GroupNotices(api::GroupNotices {})).unwrap() else { panic!() };
        n.notices.into_iter().filter(|n| n.kind == "asks_to_join").collect()
    }

    /// The person opens the request that waits.
    fn looks(&self) -> (String, u64, Confirm) {
        until("a request", &[self], || !self.requests().is_empty());
        let request = self.requests().remove(0).args["request"].clone();
        let (id, state) = self.open_process(Kind::AdmitRequest(AdmitRequest { request })).unwrap();
        let State::Confirm(c) = state else { panic!("{state:?}") };
        (id, 1, c)
    }

    fn stage(&self, process: &str, stage: Stage) -> Carried {
        let of = |s: &State| if let State::Carried(c) = s { Some(c.clone()) } else { None };
        self.follow(process, "stage", |s| of(s).filter(|c| c.stage() == stage)).1
    }
}

#[test]
fn an_admin_takes_the_digits_of_a_new_device_to_the_host() {
    let ((host, admin), new) = (with_admin("carried"), Device::new("carried", "Pixel"));
    let (joins, code) = new.shows();
    // It has no code of its own to show.
    let (waits, state) = admin.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    assert!(matches!(state, State::NeedCode(_)), "{state:?}");
    let (adds, state) = admin.goes_on(&waits, typed(&code.digits)).unwrap();
    assert!(matches!(state, State::Carried(_)), "{state:?}");
    assert_eq!(admin.stage(&adds, Stage::Looks).main.unwrap().name, "Mac");
    until("the host looks for it", &[&host, &admin], || {
        host.hears_of(&new);
        !host.requests().is_empty()
    });
    assert_eq!(admin.stage(&adds, Stage::Asks).name, "Pixel");
    new.follow(&joins, "word that a person decides", |s| matches!(s, State::SentToRoot(_)).then_some(()));

    let notice = host.requests().remove(0);
    assert_eq!((notice.args["name"].as_str(), notice.args["by"].as_str()), ("Pixel", "Admin"));
    assert!(!notice.dismissable && notice.args.len() == 3, "{notice:?}");
    let heard = |e: &E| matches!(e, E::GroupNotice(n) if *n == notice);
    assert!(host.events.lock().unwrap().iter().any(heard), "a program in the background hears of it");
    let (asks, version, question) = host.looks();
    assert_eq!((question.name.as_str(), question.accepted_by.as_ref().unwrap().name.as_str()), ("Pixel", "Admin"));
    assert_eq!((question.key(), question.kind()), (KeyLevel::KeyFiles, DeviceKind::Computer));
    assert!(!new.hello().in_group, "not before the person decides");
    host.answer(&asks, version, A::Confirm(true)).unwrap();

    let (here, there) = (host.done(&asks), admin.done(&adds));
    assert_eq!((&there.device, there.admitted_by.unwrap().name.as_str()), (&here.device, "Mac"));
    assert_eq!(new.done(&joins).device, here.device);
    assert_eq!(new.hello().role(), Role::Member);
    assert_eq!(host.requests(), []);
    host.copy("to the new device");
    until("the copy", &[&host, &admin, &new], || new.came("to the new device") == 1);

    let secret = &code.qr.trim_start_matches("cbb://joiner?")[4..40];
    for d in [&host, &admin, &new] {
        let said = format!("{:?}{:?}", d.lines.lock().unwrap(), d.events.lock().unwrap());
        assert!(!said.contains(secret) && !said.contains(&code.digits), "{}: {said}", d.name);
    }
}

/// Nobody opened a screen at the host, so a closed one ends nothing there; an
/// answer does.
#[test]
fn a_request_waits_for_an_answer() {
    let ((host, admin), new) = (with_admin("waits"), Device::new("waits", "Pixel"));
    let begins = || {
        let (joins, code) = new.shows();
        let (adds, _) = admin.open_process(typed(&code.digits)).unwrap();
        admin.stage(&adds, Stage::Looks);
        until("a request", &[&host, &admin], || {
            host.hears_of(&new);
            !host.requests().is_empty()
        });
        (joins, adds)
    };
    let (joins, adds) = begins();
    let open = |request: String| host.open_process(Kind::AdmitRequest(AdmitRequest { request }));
    assert_eq!(open("another".into()).unwrap_err().code, "join/request_over");
    let request = host.requests().remove(0).args["request"].clone();
    let (asks, ..) = host.looks();
    host.close(&asks);
    assert_eq!(host.requests().len(), 1);
    // The person at the admin looks again, too.
    admin.stage(&adds, Stage::Asks);
    admin.close(&adds);
    let (adds, state) = admin.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    assert!(matches!(&state, State::Carried(c) if c.name == "Pixel"), "{state:?}");
    let (_, State::Failed(f)) = admin.goes_on(&adds, typed("55667788")).unwrap() else { panic!() };
    assert_eq!(f.error.unwrap().code, "join/carrying");
    let (adds, _) = admin.open_process(Kind::AddDevice(AddDevice::default())).unwrap();

    let (asks, version, _) = host.looks();
    host.answer(&asks, version, A::Confirm(false)).unwrap();
    assert_eq!((admin.fails(&adds).as_str(), new.fails(&joins).as_str()), ("join/main_refused", "join/refused"));
    assert_eq!((host.requests().len(), open(request).unwrap_err().code.as_str()), (0, "join/request_over"));

    // The person at the host adds a device themselves.
    let (joins, adds) = begins();
    let (asks, ..) = host.looks();
    host.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    assert_eq!((admin.fails(&adds).as_str(), new.fails(&joins).as_str()), ("join/main_ended", "join/refused"));
    assert_eq!(host.requests(), []);
    let ended = |s: &State| if let State::Closed(c) = s { Some(c.reason.clone()) } else { None };
    assert_eq!(host.follow(&asks, "end", ended).1, "replaced");
    let (_, code) = new.shows();
    let (adds, _) = admin.goes_on(&adds, typed(&code.digits)).unwrap();
    assert_eq!(admin.fails(&adds), "join/main_busy");
}

#[test]
fn only_an_admin_takes_a_code_to_the_host() {
    let ((host, admin), new) = (with_admin("rights"), Device::new("rights", "Pixel"));
    let (joins, code) = new.shows();
    let (adds, _) = admin.open_process(typed(&code.digits)).unwrap();
    admin.stage(&adds, Stage::Looks);
    until("a request", &[&host, &admin], || {
        host.hears_of(&new);
        !host.requests().is_empty()
    });
    let (asks, ..) = host.looks();
    make_admin(&host, &admin, false);
    assert_eq!(host.fails(&asks), "join/request_over");
    assert_eq!((admin.fails(&adds).as_str(), new.fails(&joins).as_str()), ("rights/not_admin", "join/refused"));
    assert_eq!(admin.open_process(typed(&code.digits)).unwrap_err().code, "rights/not_admin");
    assert_eq!(admin.open_process(Kind::AdmitRequest(AdmitRequest::default())).unwrap_err().code, "rights/not_root");
}

/// An admin whose rights are taken while it asks its person for a code: the
/// question ends at once, as nobody would take the code.
#[test]
fn the_question_for_a_code_ends_with_the_rights() {
    let (host, admin) = with_admin("question");
    let (adds, state) = admin.open_process(Kind::AddDevice(AddDevice::default())).unwrap();
    assert!(matches!(state, State::NeedCode(_)), "{state:?}");
    make_admin(&host, &admin, false);
    let over = |s: &State| if let State::Failed(f) = s { Some(f.clone()) } else { None };
    let (_, f) = admin.follow(&adds, "the end", over);
    assert_eq!((f.error.unwrap().code.as_str(), f.retry), ("rights/not_admin", false));
}

/// Digits that no device has; the right ones go after them.
#[test]
fn an_admin_hears_of_wrong_digits() {
    let ((host, admin), new) = (with_admin("wrong"), Device::new("wrong", "Pixel"));
    let (joins, code) = new.shows();
    let first = if code.digits.starts_with('9') { '0' } else { '9' };
    let (adds, _) = admin.open_process(typed(&format!("{first}{}", &code.digits[1..]))).unwrap();
    admin.stage(&adds, Stage::Looks);
    host.hears_of(&new);
    assert_eq!(admin.fails(&adds), "join/wrong_digits");
    new.answer(&joins, 0, A::Digits(true)).unwrap();
    let fresh = |s: &State| match s {
        State::ShowCode(c) if c.digits_error.is_none() && c.digits != code.digits => Some(c.digits.clone()),
        _ => None,
    };
    let (_, digits) = new.follow(&joins, "other digits", fresh);
    let (adds, _) = admin.goes_on(&adds, typed(&digits)).unwrap();
    let (asks, version, _) = host.looks();
    host.answer(&asks, version, A::Confirm(true)).unwrap();
    assert_eq!(admin.done(&adds).device.unwrap().name, "Pixel");
}
