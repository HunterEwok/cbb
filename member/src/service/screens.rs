// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The screens of an app (`screens/`) on this computer, over the service's own
//! socket: its words, its events and its gate stand between the screens and
//! the engine. The engine alone is tried in `engine/tests/cpb/screens.rs`.

use std::collections::BTreeMap;

use cbb_api::v1::screen::Content;
use cbb_api::v1::screen_input::Input;
use cbb_api::v1::screen_press::{DeviceChoice, Mute, OfNotice, Paste as Pastes, With};
use cbb_api::v1::{self as api, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::command::{Order, Outcome, Paste, What};
use cbb_core::bus::message::{Carries, Text};
use cbb_screens::{Screens, names};
use prost::Message as _;
use zeroize::Zeroizing;

use super::api::tests::App;
use super::group::tests::{SECRET, own_server};
use super::world::{HOST, ONE, World};
use super::*;

/// The app: its screens, the service's events, and the requests that wait.
struct Hand {
    screens: Screens,
    shown: BTreeMap<String, api::Screen>,
    events: mpsc::Receiver<api::Event>,
    answers: (mpsc::Sender<api::Response>, mpsc::Receiver<api::Response>),
    /// What the system asked the person to confirm.
    confirmed: Arc<Mutex<Vec<String>>>,
    /// How the other devices end what this one asks of them.
    others: Outcome,
}

impl Hand {
    fn new(w: &World, opens: impl IntoIterator<Item = api::ScreenOpen>) -> Hand {
        let mut hand = Hand {
            screens: Screens::default(),
            shown: BTreeMap::new(),
            events: App::events(&w.svc),
            answers: mpsc::channel(),
            confirmed: Arc::default(),
            others: Outcome::Done,
        };
        let R::State(s) = App::new(&w.svc, false).ok(Op::StateGet(Default::default())) else { panic!("no state") };
        hand.takes(w, Input::Event(api::Event { event: Some(E::StateChanged(s)) }));
        opens.into_iter().for_each(|o| hand.takes(w, Input::Open(o)));
        hand
    }

    /// Hands the input on, and the service what follows, which answers in its
    /// own time. As the app does, it asks first what the person has to confirm;
    /// the admin socket stands for the confirmed request.
    fn takes(&mut self, w: &World, input: Input) {
        let out = self.screens.take(api::ScreenInput { input: Some(input) });
        assert_eq!(out.bug, None);
        self.shown.extend(out.screens.into_iter().map(|s| (s.name.clone(), s)));
        for r in out.requests {
            let (svc, says, confirmed) = (w.svc.clone(), self.answers.0.clone(), self.confirmed.clone());
            std::thread::spawn(move || {
                let ask = api::HostAdminConfirm { request: r.encode_to_vec() };
                let R::HostAdminConfirm(c) = App::new(&svc, false).ok(Op::HostAdminConfirm(ask)) else { panic!() };
                let asks = c.answer != "none";
                if asks {
                    confirmed.lock().unwrap().push(c.action);
                }
                let result = App::new(&svc, asks).send(r.op.unwrap()).result;
                let _ = says.send(api::Response { id: r.id, result });
            });
        }
    }

    /// Lets the others work until the screen shows what `f` looks for.
    fn until<T>(&mut self, w: &mut World, screen: &str, what: &str, f: impl Fn(&api::Screen) -> Option<T>) -> T {
        w.until(what, |w| {
            while let Ok(e) = self.events.try_recv() {
                self.takes(w, Input::Event(e));
            }
            while let Ok(a) = self.answers.1.try_recv() {
                self.takes(w, Input::Answer(a));
            }
            w.end_orders(&self.others);
            f(&self.shown[screen])
        })
    }

    /// Presses the button once it can be pressed.
    fn presses(&mut self, w: &mut World, screen: &str, button: &str, with: Option<With>) {
        let version = self.until(w, screen, button, |s| can(s, button).then_some(s.version));
        let (screen, button) = (screen.into(), button.into());
        self.takes(w, Input::Press(api::ScreenPress { screen, version, button, with }));
    }
}

fn opens(screen: &str) -> api::ScreenOpen {
    api::ScreenOpen { screen: screen.into(), ..Default::default() }
}

fn can(s: &api::Screen, button: &str) -> bool {
    s.buttons.iter().any(|b| b.name == button && b.can)
}

fn code(s: &api::Screen) -> &str {
    s.problem.as_ref().map_or("", |p| &p.code)
}

/// What a screen shows; the test fails on another one.
macro_rules! shows {
    ($screen:expr, $kind:ident) => {
        match $screen.content.as_ref().unwrap() {
            Content::$kind(c) => c,
            other => panic!("{other:?}"),
        }
    };
}

/// The card of a device, its tile and the paste into it: what the device did, and
/// why it did not.
#[test]
fn the_card_of_a_device_goes_over_the_service() {
    let mut w = World::with("screen-card", ONE, &[HOST]);
    let now = w.group.now;
    w.group.member(HOST).carries_out(now, Carries { paste: true, actions: true });
    let of = |screen| api::ScreenOpen { device: w.id(HOST), ..opens(screen) };
    let (cards, pastes) = ([of(names::DC), opens(names::NT), opens(names::HM)], of(names::PS));
    let mut hand = Hand::new(&w, cards);
    let dc = names::DC;
    let who = hand.until(&mut w, dc, "the device", |s| shows!(s, Device).device.clone());
    assert_eq!((who.id, who.name.as_str(), who.online), (w.id(HOST), "device 0", true));

    hand.presses(&mut w, dc, names::dc::MUTE, Some(With::ForMs(60_000)));
    hand.until(&mut w, dc, "it is muted", |s| can(s, names::dc::UNMUTE).then_some(()));
    let off = Mute { device: w.id(HOST), on: false, for_ms: 0 };
    hand.presses(&mut w, names::HM, names::hm::MUTE, Some(With::Mute(off)));
    hand.until(&mut w, dc, "it is no longer", |s| can(s, names::dc::MUTE).then_some(()));

    hand.presses(&mut w, dc, names::dc::ACTION, Some(With::Action("lock".into())));
    hand.until(&mut w, dc, "it locked", |s| (shows!(s, Device).done == names::dc::ACTION).then_some(()));
    hand.others = Outcome::Refused { word: "locked".into(), reason: String::new() };
    hand.presses(&mut w, dc, names::dc::ACTION, Some(With::Action("sleep".into())));
    hand.until(&mut w, dc, "why it did not", |s| (code(s) == "command/locked" && s.wait.is_none()).then_some(()));
    assert!(shows!(hand.shown[names::NT], Notices).notices.is_empty(), "the open card says it");

    hand.takes(&w, Input::Open(pastes));
    let text = || Some(With::Paste(Pastes { text: "ls".into(), ..Default::default() }));
    hand.presses(&mut w, names::PS, names::ps::PASTE, text());
    hand.until(&mut w, names::PS, "why it is not there", |s| (code(s) == "command/locked").then_some(()));
    hand.others = Outcome::Done;
    hand.presses(&mut w, names::PS, names::ps::PASTE, text());
    hand.until(&mut w, names::PS, "it is there", |s| shows!(s, Paste).done.then_some(()));
    let pasted =
        |o: &&Order| matches!(o, Order::Paste(p) if matches!(&p.what, What::Text(Text::Here(t)) if **t == "ls"));
    assert_eq!(w.orders.iter().filter(pasted).count(), 2);

    w.group.stop(HOST);
    hand.until(&mut w, dc, "the host is away", |s| {
        let grey = &shows!(s, Device).grey;
        grey.iter().any(|g| g.button == names::dc::ACTION && g.why == "offline").then_some(())
    });
    let confirmed = hand.confirmed.lock().unwrap().clone();
    assert_eq!(confirmed.len(), 6, "{confirmed:?}");
}

/// A notice of the service's own, which the engine does not know: the person closes
/// it, sees the next one of the same kind, and it goes once its switch is on.
#[test]
fn the_services_own_notices_come_to_the_screen_each_time() {
    let mut w = World::with("screen-notices", ONE, &[HOST]);
    let mut hand = Hand::new(&w, [opens(names::NT)]);
    let nt = names::NT;
    let paste = || {
        let what = What::Text(Text::Here(Zeroizing::new("ls".into())));
        Order::Paste(Paste { what, hidden: false, typed: false, enter: false })
    };
    let none = |s: &api::Screen| shows!(s, Notices).notices.is_empty().then_some(());
    for turn in 0..2 {
        assert!(matches!(w.told(HOST, paste()), Outcome::Refused { word, .. } if word == "paste_off"));
        let n = hand.until(&mut w, nt, "the refusal", |s| shows!(s, Notices).notices.first()?.notice.clone());
        assert_eq!(
            (n.kind.as_str(), n.args["why"].as_str(), n.args["by"].as_str()),
            ("refused", "paste_off", "device 0")
        );
        if turn == 0 {
            hand.presses(&mut w, nt, names::nt::CLOSE, Some(With::Notice(OfNotice { id: n.id, card: None })));
            hand.until(&mut w, nt, "it is closed", none);
            w.until("the service dropped it", |w| w.svc.refusals.notices(uptime::wall_ms()).is_empty().then_some(()));
        } else {
            let on = api::ComputerPasteReceive { on: true, ..Default::default() };
            App::new(&w.svc, true).ok(Op::ComputerPasteReceive(on));
            hand.until(&mut w, nt, "its switch is on", none);
        }
    }
}

/// The copies of the group, and its server: the person confirms each change, and the
/// screens hear what came of it.
#[test]
fn the_main_device_changes_the_group_over_the_service() {
    let mut w = World::with("screen-group", HOST, &[ONE]);
    let (_runs, at, link) = own_server(&w);
    let (gc, sv) = (names::GC, names::SV);
    let mut hand = Hand::new(&w, [opens(gc), opens(sv), opens(names::HM)]);
    let one = w.id(ONE);
    for (button, on) in [(names::gc::DROP, false), (names::gc::KEEP, true)] {
        let it = DeviceChoice { device: one.clone(), ..Default::default() };
        hand.presses(&mut w, gc, button, Some(With::Device(it)));
        hand.until(&mut w, gc, button, |s| {
            let rows = &shows!(s, Copies).devices;
            (rows.iter().any(|r| r.keeps == on) && s.wait.is_none()).then_some(())
        });
    }

    hand.presses(&mut w, sv, names::sv::LINK, Some(With::Code(link)));
    for (address, project) in [(at.as_str(), false), ("cbb.tools:443", true)] {
        if project {
            hand.presses(&mut w, sv, names::sv::PROJECT, None);
        }
        hand.presses(&mut w, sv, names::sv::CHANGE, None);
        hand.until(&mut w, sv, "the group has it", |s| {
            let it = shows!(s, Server);
            let server = it.server.as_ref()?;
            (it.changed && server.project == project && server.endpoint == address && s.wait.is_none()).then_some(())
        });
        w.until("the other device hears of it", |w| {
            (w.group.member(ONE).settings().server().to_string() == address).then_some(())
        });
    }
    let secret = format!("{:?}{:?}", hand.shown, hand.confirmed).contains(SECRET);
    assert!(!secret && !w.said(SECRET), "the secret path shows nowhere");
    assert_eq!(hand.confirmed.lock().unwrap().len(), 4, "{:?}", hand.confirmed);
}
