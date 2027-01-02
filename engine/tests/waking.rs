// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How a closed phone is woken, as the apps see it (docs/bus-exchange.md, "Waking a
//! device"): devices with a disk, real connections and a real server of the group, and a
//! service that wakes phones as the test says. The server does not run on Windows.

#![cfg(not(windows))]

#[allow(dead_code, reason = "the other tests of the engine use the rest of it")]
mod devices;
#[allow(dead_code, reason = "the tests of the mailboxes use the rest of it")]
#[path = "mailbox/front.rs"]
mod front;
#[allow(dead_code, reason = "the tests of the mailboxes use the rest of it")]
#[path = "mailbox/own.rs"]
mod own;

use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::time::Duration;

use cbb_api::v1::command_send::{Command, Mute};
use cbb_api::v1::host_push::{Huawei, Token, UnifiedPush};
use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::bus::limits::{ADDRESS_AGAIN_MS, WAKE_MS};
use cbb_core::cbor::Encoder;
use cbb_core::wake::{self, Platform, Register, Wake, write_address};
use cbb_engine::{Answer, Engine as _};
use devices::{Device, let_in, scanned, until};
use front::{Front, Request};
use own::Own;

/// What the service was asked.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    Address(Register),
    Wake(Wake),
}

/// The service that wakes phones, and the server of the group.
struct Around {
    push: Front,
    server: Own,
}

impl Around {
    fn new() -> Around {
        Around { push: Front::new(b"h2"), server: Own::new() }
    }

    fn read(&self, r: &Request) -> Asked {
        let body = self.push.bodies.recv_timeout(own::LONG).unwrap();
        assert_eq!(r.method, "POST");
        match r.path.as_str() {
            wake::REGISTER => Asked::Address(Register::read(&body).unwrap()),
            wake::WAKE => Asked::Wake(Wake::read(&body).unwrap()),
            p => panic!("{p}"),
        }
    }

    #[track_caller]
    fn asked(&self) -> (Request, Asked) {
        let r = self.push.request();
        let asked = self.read(&r);
        (r, asked)
    }

    /// Nothing more is asked within a moment that is long for this machine alone.
    #[track_caller]
    fn quiet(&self) {
        if let Ok(r) = self.push.requests.recv_timeout(Duration::from_millis(700)) {
            panic!("{:?}", self.read(&r));
        }
    }

    /// The phone asks for its address and gets this one; the register says with what.
    #[track_caller]
    fn gives(&self, address: &[u8]) -> Register {
        let (r, asked) = self.asked();
        self.push.answers(&r, &write_address(address));
        let Asked::Address(a) = asked else { panic!("{asked:?}") };
        a
    }

    /// Somebody wakes this address, and the service does it.
    #[track_caller]
    fn wakes(&self, address: &[u8], loud: bool) {
        let (r, asked) = self.asked();
        assert_eq!(asked, Asked::Wake(Wake { address: address.to_vec(), loud }));
        self.push.says(&r, 204, &[]);
    }

    /// The service refuses it.
    fn refuses(&self, r: &Request, code: wake::Code, wait: Option<u64>) {
        let mut e = Encoder::new();
        e.map(if wait.is_some() { 4 } else { 3 }).uint(0).text(code.text()).uint(1).uint(2).uint(2).text("No.");
        if let Some(s) = wait {
            e.uint(4).uint(s);
        }
        self.push.says(r, code.status(), &e.finish());
    }

    /// The host of a group with this server, and a phone beside it; both use the internet.
    fn group(&self, tag: &str) -> (Device, Device) {
        let host = self.host(tag);
        let phone = self.phone(tag, &host);
        (host, phone)
    }

    fn host(&self, tag: &str) -> Device {
        let host = Device::host(tag);
        let link = self.server.address().link();
        host.engine.call(Op::AwayServer(api::AwayServer { link, consent: true })).unwrap();
        self.goes_out(&host);
        host
    }

    fn phone(&self, tag: &str, host: &Device) -> Device {
        let phone = self.joins(tag, host, "iPhone");
        self.goes_out(&phone);
        phone
    }

    fn joins(&self, tag: &str, host: &Device, name: &'static str) -> Device {
        let new = Device::new(tag, name);
        for d in [host, &new] {
            *d.push.lock().unwrap() = Some(self.push.address.clone());
        }
        self.joins_again(host, &new);
        new
    }

    fn joins_again(&self, host: &Device, new: &Device) {
        let (joins, code) = new.shows();
        let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
        let_in((host, &adds), (new, &joins));
    }

    fn goes_out(&self, d: &Device) {
        d.engine.call(Op::AwaySet(api::AwaySet { on: true, consent: true })).unwrap();
        until("it is at the server", &[d], || {
            let Ok(R::Away(a)) = d.engine.call(Op::AwayStatus(api::AwayStatus {})) else { panic!() };
            a.server.is_some_and(|s| s.connected)
        });
    }
}

const TOKEN: [u8; 32] = [7; 32];

/// Calls `op` on a thread of its own: it waits for somebody.
fn begins(d: &Device, op: Op) -> JoinHandle<Answer> {
    let engine = d.engine.clone();
    std::thread::spawn(move || engine.call(op))
}

fn token(t: Option<Token>) -> Op {
    Op::HostPush(api::HostPush { token: t })
}

fn apple(t: &[u8]) -> Op {
    token(Some(Token::Apple(t.to_vec())))
}

/// The phone gets this address.
fn reached(a: &Around, phone: &Device, token: &[u8], address: &[u8]) -> Register {
    let asks = begins(phone, apple(token));
    let asked = a.gives(address);
    asks.join().unwrap().unwrap();
    asked
}

fn devices(d: &Device) -> Vec<api::Device> {
    let list = d.engine.call(Op::DevicesList(api::DevicesList { offline: true }));
    let Ok(R::DevicesList(l)) = list else { panic!("{list:?}") };
    l.devices
}

fn device(d: &Device, name: &str) -> api::Device {
    devices(d).into_iter().find(|d| d.name == name).expect(name)
}

/// The phone's app closes, and this is what the person may have it do then, as `host` shows
/// it. The last word of the phone may come over the server after its connection ended.
#[track_caller]
fn closes(host: &Device, phone: &Device, may: &[&str]) {
    phone.engine.close();
    until("only a push would reach it", &[host], || {
        let d = device(host, "iPhone");
        let of = ["mute", "unmute", "paste", "actions", "send_files"];
        !d.online && d.actions.iter().map(|a| &**a).filter(|a| of.contains(a)).eq(may.iter().copied())
    });
}

fn mute(host: &Device) -> Op {
    let command = Some(Command::Mute(Mute::default()));
    Op::CommandSend(api::CommandSend { device: device(host, "iPhone").id, command })
}

/// So much time passes at this device.
fn passes(d: &Device, ms: u64) {
    d.ahead.fetch_add(ms, Ordering::SeqCst);
    d.engine.call(Op::HostResume(api::HostResume {})).unwrap();
}

/// The phone tells the service its token; what is for it alone wakes it once, and comes
/// when its app runs again.
#[test]
fn a_closed_phone_is_woken_and_does_what_waited() {
    let a = Around::new();
    let (host, mut phone) = a.group("woken");
    let asked = reached(&a, &phone, &TOKEN, b"its address");
    assert_eq!(asked, Register { platform: Platform::Apple, token: TOKEN.to_vec(), voids: true });
    // The app says it at each start: the address is there.
    phone.engine.call(apple(&TOKEN)).unwrap();
    closes(&host, &phone, &["mute"]);

    let waits = begins(&host, mute(&host));
    a.wakes(b"its address", true);
    a.quiet();
    assert!(!waits.is_finished());
    phone.restart();
    phone.engine.call(apple(&TOKEN)).unwrap();
    waits.join().unwrap().unwrap();
    until("it is muted", &[&host, &phone], || device(&phone, "iPhone").standing.is_some_and(|s| s.muted));
    a.quiet();
}

/// Without a token nobody can wake the phone; a new token, and a device that leaves the
/// group, bring another address, and those of before count no more.
#[test]
fn another_token_or_group_brings_another_address() {
    let a = Around::new();
    let host = a.host("renewed");
    // The phone never meets it, and it hears of the address all the same.
    let tablet = a.joins("renewed", &host, "Tablet");
    let mut phone = a.phone("renewed", &host);
    assert!(reached(&a, &phone, &TOKEN, b"one").voids);
    // Of Huawei and of UnifiedPush it is a map, as the service reads it.
    let kit = Huawei { token: "a-token".into(), language: "zh".into() };
    let asks = begins(&phone, token(Some(Token::Huawei(kit))));
    let form = wake::huawei("a-token", "zh");
    assert_eq!(a.gives(b"kit"), Register { platform: Platform::Huawei, token: form, voids: true });
    asks.join().unwrap().unwrap();
    let (key, secret) = ([4; 65], [5; 16]);
    let up = UnifiedPush { url: "https://push.example/a".into(), p256dh: key.to_vec(), auth: secret.to_vec() };
    let asks = begins(&phone, token(Some(Token::Unifiedpush(up))));
    let form = wake::unified_push("https://push.example/a", &key, &secret);
    assert_eq!(a.gives(b"two"), Register { platform: Platform::UnifiedPush, token: form, voids: true });
    asks.join().unwrap().unwrap();
    assert!(reached(&a, &phone, &TOKEN, b"three").voids);

    let remove = api::MembersRemove { device: device(&host, "Tablet").id, others: Vec::new() };
    host.engine.call(Op::MembersRemove(remove)).unwrap();
    assert_eq!(a.gives(b"four"), Register { platform: Platform::Apple, token: TOKEN.to_vec(), voids: true });
    drop(tablet);

    // The person turns pushes off.
    phone.engine.call(token(None)).unwrap();
    closes(&host, &phone, &[]);
    // The command lies in its mailbox for a moment, and that is all.
    let waits = begins(&host, mute(&host));
    until("it went", &[&host], || {
        passes(&host, 1_000);
        waits.is_finished()
    });
    assert_eq!(waits.join().unwrap().unwrap_err().code, "command/no_answer");
    phone.restart();
    a.quiet();
}

/// Why the phone has no address is the answer to its app, and the service is asked again
/// later; why a phone was not woken stands with what did not reach it.
#[test]
fn what_the_service_refuses_is_said_with_its_cause() {
    let a = Around::new();
    let (host, phone) = a.group("refused");
    let asks = begins(&phone, apple(&TOKEN));
    let (r, _) = a.asked();
    a.refuses(&r, wake::Code::NoWay, None);
    assert_eq!(asks.join().unwrap().unwrap_err().code, "wake/no_way");
    let said = || phone.lines.lock().unwrap().iter().filter(|l| l.contains("wake/no_way")).count();
    assert_eq!(said(), 1, "{:?}", phone.lines);
    a.quiet();
    passes(&phone, ADDRESS_AGAIN_MS);
    let (r, _) = a.asked();
    // The time that the service names counts when it is the longer one.
    a.refuses(&r, wake::Code::Often, Some(1_000));
    until("it heard that", &[&phone], || phone.lines.lock().unwrap().iter().any(|l| l.contains("wake/often")));
    passes(&phone, 2 * ADDRESS_AGAIN_MS);
    a.quiet();
    passes(&phone, 1_000_000);
    a.gives(b"its address");

    until("the host knows it", &[&host], || {
        // It shows only once the phone is closed.
        phone.lines.lock().unwrap().len() > 2 && !device(&host, "iPhone").id.is_empty()
    });
    closes(&host, &phone, &["mute"]);
    let waits = begins(&host, mute(&host));
    let (r, _) = a.asked();
    a.refuses(&r, wake::Code::Gone, None);
    until("the host heard that", &[&host], || host.lines.lock().unwrap().iter().any(|l| l.contains("wake/gone")));
    passes(&host, WAKE_MS);
    let e = waits.join().unwrap().unwrap_err();
    assert!(e.details.contains("it was not woken: wake/gone"), "{e:?}");
}

/// The person turns pushes off while the service still makes the address: nobody gets it.
#[test]
fn a_token_that_is_taken_back_counts_no_more() {
    let a = Around::new();
    let (host, phone) = a.group("back");
    let asks = begins(&phone, apple(&TOKEN));
    let (r, _) = a.asked();
    phone.engine.call(token(None)).unwrap();
    a.push.answers(&r, &write_address(b"too late"));
    asks.join().unwrap().unwrap();
    // What the phone said before this has come to the host.
    host.engine.call(mute(&host)).unwrap();
    closes(&host, &phone, &[]);
}

/// The phone asks again after longer and longer times, until it gets an address or the app
/// says its token once more.
#[test]
fn what_failed_before_is_forgotten_with_the_address() {
    let a = Around::new();
    let host = a.host("failed");
    let tablet = a.joins("failed", &host, "Tablet");
    let phone = a.phone("failed", &host);
    let refused = |r: &Request, n: usize| {
        a.refuses(r, wake::Code::NoWay, None);
        let said = || phone.lines.lock().unwrap().iter().filter(|l| l.contains("wake/no_way")).count();
        until("it heard that", &[&phone], || said() == n);
    };
    let asks = begins(&phone, apple(&TOKEN));
    refused(&a.asked().0, 1);
    asks.join().unwrap().unwrap_err();
    // The app says it again, and hears how that ends.
    let asks = begins(&phone, apple(&TOKEN));
    refused(&a.asked().0, 2);
    asks.join().unwrap().unwrap_err();
    passes(&phone, ADDRESS_AGAIN_MS);
    refused(&a.asked().0, 3);
    passes(&phone, ADDRESS_AGAIN_MS);
    a.quiet();
    passes(&phone, ADDRESS_AGAIN_MS);
    a.gives(b"one");

    // Another address is due, and the first time is the short one again.
    let remove = api::MembersRemove { device: device(&host, "Tablet").id, others: Vec::new() };
    host.engine.call(Op::MembersRemove(remove)).unwrap();
    drop(tablet);
    refused(&a.asked().0, 4);
    passes(&phone, ADDRESS_AGAIN_MS);
    a.gives(b"two");
}

/// An answer that comes after the phone went to another group is not for that one.
#[test]
fn the_answer_to_an_old_question_counts_no_more() {
    let a = Around::new();
    let (host, phone) = a.group("old");
    let asks = begins(&phone, apple(&TOKEN));
    let (old, _) = a.asked();
    let remove = api::MembersRemove { device: device(&host, "iPhone").id, others: Vec::new() };
    host.engine.call(Op::MembersRemove(remove)).unwrap();
    // Its group is over: nobody asks any more.
    asks.join().unwrap().unwrap();
    let out = "erased it";
    until("it is out of the group", &[&phone], || phone.lines.lock().unwrap().iter().any(|l| l.contains(out)));
    a.joins_again(&host, &phone);
    a.goes_out(&phone);
    a.gives(b"its address");
    a.push.answers(&old, &write_address(b"too late"));
    a.quiet();
    closes(&host, &phone, &["mute"]);
    let waits = begins(&host, mute(&host));
    a.wakes(b"its address", true);
    drop((waits, host));
}

/// Without the way over the internet no one asks the service for anything, and a token that
/// is none is refused.
#[test]
fn a_phone_that_stays_at_home_gives_its_token_to_nobody() {
    let a = Around::new();
    let host = Device::host("home");
    let phone = a.joins("home", &host, "iPhone");
    phone.engine.call(Op::AwaySet(api::AwaySet { on: false, consent: false })).unwrap();
    phone.engine.call(apple(&TOKEN)).unwrap();
    for bad in [
        Token::Apple(Vec::new()),
        Token::Google("x".repeat(475)),
        Token::Unifiedpush(UnifiedPush::default()),
        Token::Huawei(Huawei { token: "a-token".into(), ..Huawei::default() }),
        Token::Huawei(Huawei { language: "zh".into(), ..Huawei::default() }),
    ] {
        assert_eq!(phone.engine.call(token(Some(bad))).unwrap_err().code, "api/args");
    }
    a.quiet();
    let link = a.server.address().link();
    host.engine.call(Op::AwayServer(api::AwayServer { link, consent: true })).unwrap();
    a.goes_out(&phone);
    a.gives(b"its address");
}
