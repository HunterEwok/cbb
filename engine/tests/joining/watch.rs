// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A watch joins through its phone: it has no network, and the two apps carry the
//! bytes between the engines (docs/bus-joining.md, "A watch").

use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use cbb_api::v1::host_wire::Says;
use cbb_api::v1::host_wire_open::Dials;
use cbb_api::v1::joining_screen::Step;
use cbb_api::v1::screen_open::Camera;
use cbb_api::v1::screen_press::With;
use cbb_core::bus::joining::Link as Code;
use cbb_engine::cpb::Cpb;
use cbb_screens::names::{self, ad};

use super::devices::app::App;
use super::*;

/// The link of the system between the apps of a phone and of its watch.
struct Link {
    over: Arc<AtomicBool>,
    runs: Option<JoinHandle<usize>>,
}

/// An engine at one end of the carried connection, with the events it told of.
type End = (Arc<Cpb>, Arc<Mutex<Vec<E>>>);

/// What the apps at the two ends do with what their engines say, until the link is
/// gone or the connection over: at most `most` pieces arrive.
fn carries(ends: [End; 2], wire: &str, over: &AtomicBool, most: usize) -> usize {
    let mut heard = ends.each_ref().map(|(_, events)| events.lock().unwrap().len());
    let close = |n: usize| {
        let close = Op::HostWireClose(api::HostWireClose { wire: wire.into() });
        ends[n].0.call(close).unwrap();
    };
    let (engine, wire) = (&ends[0].0, wire.to_owned());
    let open = |engine: &Cpb, dials: Dials| {
        let open = api::HostWireOpen { wire: wire.clone(), dials: dials as i32 };
        engine.call(Op::HostWireOpen(open)).map(drop)
    };
    // The phone may have to wait until its engine lets somebody in.
    let dials = if ends[1].0.hello(&api::EngineHello::default()).in_group { Dials::Group } else { Dials::New };
    if open(&ends[1].0, Dials::No).is_err() {
        return 0;
    }
    if open(engine, dials).is_err() {
        close(1);
        return 0;
    }
    let mut pieces = 0;
    while !over.load(Ordering::SeqCst) {
        for from in [0, 1] {
            let to = 1 - from;
            let new = ends[from].1.lock().unwrap()[heard[from]..].to_vec();
            heard[from] += new.len();
            let of_it = new.into_iter().filter_map(|e| match e {
                E::HostWire(w) if w.wire == wire => w.says,
                _ => None,
            });
            for says in of_it {
                let Says::Bytes(bytes) = says else {
                    close(to);
                    return pieces;
                };
                if pieces == most {
                    close(0);
                    close(1);
                    return pieces;
                }
                pieces += 1;
                let came = api::HostWireCame { wire: wire.clone(), bytes };
                match ends[to].0.call(Op::HostWireCame(came)) {
                    Ok(_) => {
                        let took = Op::HostWireTook(api::HostWireTook { wire: wire.clone() });
                        drop(ends[from].0.call(took));
                    }
                    // Nothing else refuses a piece: the connection would stand still.
                    Err(e) => assert_eq!(e.code, "host/wire", "{e:?}"),
                }
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    close(0);
    close(1);
    pieces
}

impl Link {
    /// The phone and the watch are near each other. The link breaks once, after
    /// `most` pieces, and every connection that ends is made anew.
    fn between(phone: &Device, watch: &Device, most: usize) -> Link {
        let over = Arc::new(AtomicBool::new(false));
        let ends = [phone, watch].map(|d| (d.engine.clone(), d.events.clone()));
        let gone = over.clone();
        let run = move || {
            let (mut n, mut left, mut all) = (0, most, 0);
            while !gone.load(Ordering::SeqCst) {
                let pieces = carries(ends.clone(), &format!("watch {n}"), &gone, left);
                all += pieces;
                left = if pieces == left { usize::MAX } else { left - pieces };
                n += 1;
                std::thread::sleep(Duration::from_millis(20));
            }
            all
        };
        Link { over, runs: Some(std::thread::spawn(run)) }
    }

    /// How many pieces went in all, once the link is gone.
    fn ends(mut self) -> usize {
        self.over.store(true, Ordering::SeqCst);
        self.runs.take().unwrap().join().unwrap()
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.over.store(true, Ordering::SeqCst);
        self.runs.take().into_iter().for_each(|r| drop(r.join()));
    }
}

/// A watch in no group. It is on no network.
fn watch(tag: &str, name: &'static str) -> Device {
    let d = Device::new(tag, name);
    *d.strange.lock().unwrap() = (Vec::new(), true);
    d
}

/// It shows its code, for the app beside it alone.
fn shows(watch: &Device) -> (String, String) {
    let code = Some(join::Code::OwnCode(join::OwnCode { carried: true }));
    let (process, state) = watch.open_process(Kind::Join(Join { code, ..Default::default() })).unwrap();
    let State::ShowCode(c) = state else { panic!("{state:?}") };
    (process, c.qr)
}

/// The person at the phone gives the code `line` on the screen AD.
fn given(phone: &Device, line: &str) -> App {
    let open =
        api::ScreenOpen { screen: names::AD.into(), camera: Camera::First.into(), carries: true, ..Default::default() };
    let mut app = App::opens(phone, open);
    app.presses(phone, ad::CODE, Some(With::Code(line.into())));
    app
}

/// The app carries on with what the screen says until the watch is in the group: the
/// one answer that it gives is the one that the screen has it give.
fn adds(phone: &Device, app: &mut App) {
    app.sees(phone, "the question", |a| a.joining().step() == Step::Asks);
    assert_eq!(app.shown.as_ref().unwrap().now, ad::ADD);
    assert!(app.joining().carries);
    app.presses(phone, ad::ADD, None);
    app.sees(phone, "the end", |a| {
        let j = a.joining();
        assert!(j.step() != Step::Waits || j.carries, "its records come over the same link");
        matches!(j.step(), Step::Done | Step::Over)
    });
    assert_eq!((app.joining().step(), app.problem()), (Step::Done, ""));
    assert!(!app.joining().carries);
}

#[test]
fn a_watch_joins_over_the_link_of_its_phone() {
    let (phone, watch) = (Device::host("watch"), watch("watch", "Watch"));
    assert_eq!(
        watch
            .open_process(Kind::Join(Join {
                code: Some(join::Code::OwnCode(join::OwnCode::default())),
                ..Default::default()
            }))
            .unwrap_err()
            .code,
        "join/no_network"
    );
    let (joins, line) = shows(&watch);
    assert!(line.starts_with("cbb://watch?"), "{line}");
    // Another program of the phone, and every other device, reaches no watch.
    assert_eq!(phone.open_process(scanned(&line)).unwrap_err().code, "join/watch");

    let mut app = given(&phone, &line);
    app.sees(&phone, "that it carries", |a| a.joining().carries);
    let _link = Link::between(&phone, &watch, usize::MAX);
    adds(&phone, &mut app);
    assert!(!watch.done(&joins).group.is_empty());
    exchange(&phone, &watch, "watch");
    assert!(watch.lan.lock().unwrap().as_ref().unwrap().port().is_none(), "it opened no port");
}

/// The link of the phone leads to another watch than the one whose code the person
/// gave: nobody is asked about it, and nobody says yes to it, whatever it calls
/// itself.
#[test]
fn another_watch_does_not_come_in_for_the_one_of_the_code() {
    let phone = Device::host("other-watch");
    let (mine, other) = (watch("other-watch-1", "Watch"), watch("other-watch-2", "Watch"));
    let ((joins, line), (others, _)) = (shows(&mine), shows(&other));
    let mut app = given(&phone, &line);
    let wrong = Link::between(&phone, &other, usize::MAX);
    let end = std::time::Instant::now() + Duration::from_secs(3);
    while std::time::Instant::now() < end {
        app.hears(&phone);
        assert_eq!(app.joining().step(), Step::Waits, "{:?}", app.shown);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(wrong.ends() > 0, "the two engines spoke");
    assert!(!other.hello().in_group);
    other.close(&others);

    let _link = Link::between(&phone, &mine, usize::MAX);
    adds(&phone, &mut app);
    mine.done(&joins);
    assert_eq!(app.joining().name, "Watch");
    let id = Code::watch(&line).unwrap().0.to_vec();
    let R::DevicesList(l) = phone.engine.call(Op::DevicesList(api::DevicesList { offline: true })).unwrap() else {
        panic!()
    };
    assert!(l.devices.len() == 2 && l.devices.iter().any(|d| d.id == id), "{l:?}");
}

/// The code of a watch is a yes to this watch alone: the phone that took one asks the
/// person about the next device, which came by a code of its own.
#[test]
fn a_device_that_is_no_watch_is_asked_about_beside_one() {
    let (phone, new) = (Device::host("beside-watch"), Device::new("beside-watch", "Pixel"));
    let mine = watch("beside-watch-1", "Watch");
    let (_, line) = shows(&mine);
    let mut app = given(&phone, &line);
    app.sees(&phone, "that it carries", |a| a.joining().carries);
    app.closes(&phone);

    let (joins, code) = new.shows();
    let mut app = given(&phone, &code.qr);
    app.sees(&phone, "the question", |a| a.joining().step() == Step::Asks);
    let shown = app.shown.as_ref().unwrap();
    assert_eq!((shown.now.as_str(), app.joining().carries), ("", false), "{shown:?}");
    assert!(!app.joining().asks.as_ref().unwrap().agreed);
    assert!(!new.hello().in_group);
    app.presses(&phone, ad::ADD, None);
    new.done(&joins);
}

/// The link breaks after any of the pieces of a joining, and comes back: the watch
/// joins all the same.
#[test]
fn a_link_that_breaks_at_any_step_delays_a_watch_only() {
    let (next, whole) = (AtomicUsize::new(0), AtomicUsize::new(usize::MAX));
    let joins = || {
        loop {
            let most = next.fetch_add(1, Ordering::SeqCst);
            if most >= whole.load(Ordering::SeqCst) {
                return;
            }
            let tag = format!("cut-{most}");
            let (phone, watch) = (Device::host(&tag), watch(&tag, "Watch"));
            let (joins, line) = shows(&watch);
            let mut app = given(&phone, &line);
            let link = Link::between(&phone, &watch, most);
            adds(&phone, &mut app);
            watch.done(&joins);
            if link.ends() <= most {
                // It did not break: a joining has no more steps than these.
                whole.fetch_min(most, Ordering::SeqCst);
            }
        }
    };
    std::thread::scope(|s| (0..8).for_each(|_| drop(s.spawn(joins))));
    assert!(whole.into_inner() > 10);
}
