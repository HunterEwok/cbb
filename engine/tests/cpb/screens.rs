// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The screens of files, of a device, of the notices, of Home and of the
//! server (`screens/`) over the real engine: what the person presses, and the
//! engine's own words and events in the order in which they come. The examples
//! of `screens/` have them written by hand.

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender, channel};

use cbb_api::v1::screen::Content;
use cbb_api::v1::screen_input::{EngineBack, EngineGone, Input};
use cbb_api::v1::screen_press::{DeviceChoice, Mute, OfNotice, Paste, With};
use cbb_api::v1::{copies_screen, home_screen::Mark};
use cbb_screens::{Screens, names};

use super::*;

/// The app's screens, with the requests that wait for the engine.
struct Hand {
    screens: Screens,
    shown: BTreeMap<String, api::Screen>,
    /// How many of the engine's events the screens have.
    heard: usize,
    answers: (Sender<api::Response>, Receiver<api::Response>),
    /// How the other devices end what this one asks of them.
    others: Outcome,
}

impl Hand {
    /// The app knows the group and has the screens open.
    fn new(a: &mut App, opens: impl IntoIterator<Item = api::ScreenOpen>) -> Hand {
        let mut hand = Hand {
            screens: Screens::default(),
            shown: BTreeMap::new(),
            heard: 0,
            answers: channel(),
            others: Outcome::Done,
        };
        hand.knows(a);
        for o in opens {
            hand.takes(a, Input::Open(o));
        }
        hand
    }

    fn knows(&mut self, a: &App) {
        let Ok(R::State(s)) = a.call(Op::StateGet(api::StateGet {})) else { panic!("no state") };
        self.takes(a, Input::Event(api::Event { event: Some(E::StateChanged(s)) }));
    }

    /// Hands the input on, and the engine what follows, which answers in its
    /// own time.
    fn takes(&mut self, a: &App, input: Input) {
        let out = self.screens.take(api::ScreenInput { input: Some(input) });
        assert_eq!(out.bug, None);
        self.shown.extend(out.screens.into_iter().map(|s| (s.name.clone(), s)));
        for r in out.requests {
            let (d, says) = (a.d.clone(), self.answers.0.clone());
            std::thread::spawn(move || {
                let result = call(&d, r.op.unwrap()).unwrap_or_else(R::Error);
                let _ = says.send(api::Response { id: r.id, result: Some(result) });
            });
        }
    }

    /// Takes what the engine said meanwhile, its events first.
    fn hears(&mut self, a: &mut App) {
        let new = a.events.lock().unwrap()[self.heard..].to_vec();
        self.heard += new.len();
        for e in new {
            self.takes(a, Input::Event(api::Event { event: Some(e) }));
        }
        while let Ok(answer) = self.answers.1.try_recv() {
            self.takes(a, Input::Answer(answer));
        }
        for d in 0..a.group.events.len() {
            let (mut orders, mut rest) = (Vec::new(), Vec::new());
            for e in std::mem::take(&mut a.group.events[d]) {
                if let Event::Order { request, .. } = e { orders.push(request) } else { rest.push(e) }
            }
            a.group.events[d] = rest;
            let now = a.group.now;
            orders.into_iter().for_each(|r| a.group.member(d).ordered(now, r, &self.others).unwrap());
        }
    }

    /// Lets the others work until the screen shows what `f` looks for.
    fn until<T>(&mut self, a: &mut App, screen: &str, what: &str, f: impl Fn(&api::Screen) -> Option<T>) -> T {
        let end = Instant::now() + PATIENCE;
        loop {
            self.hears(a);
            if let Some(t) = f(&self.shown[screen]) {
                return t;
            }
            assert!(
                Instant::now() < end,
                "never: {what}\n{:?}\n{:?}\n{}",
                self.shown[screen],
                a.lines,
                a.group.log(a.me)
            );
            a.others_work();
        }
    }

    /// Presses the button once it can be pressed.
    fn presses(&mut self, a: &mut App, screen: &str, button: &str, with: Option<With>) {
        let version = self.until(a, screen, button, |s| can(s, button).then_some(s.version));
        let (screen, button) = (screen.into(), button.into());
        self.takes(a, Input::Press(api::ScreenPress { screen, version, button, with }));
    }

    /// The engine goes and is there again, as after a restart of the service.
    fn loses(&mut self, a: &App) {
        self.takes(a, Input::EngineGone(EngineGone {}));
        self.answers = channel();
        self.knows(a);
        self.takes(a, Input::EngineBack(EngineBack {}));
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

/// Files of another device show on their way, wait, open and go once the person
/// has them; a start of the engine anew loses none that wait.
#[test]
fn files_come_to_the_screen() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    let (at, out, there) = (folder(), folder(), folder());
    *a.around.5.lock().unwrap() = Some((at.to_path_buf(), 100 << 20));
    a.engine.carries_changed();
    a.meet(2);
    let shelf = Shelf::new(there.to_path_buf());
    a.group.member(TWO).gives(Box::new(shelf.clone()));
    let mut hand = Hand::new(&mut a, [opens(names::FL)]);

    // Another film each time: one that is here yet would not be on its way again.
    for (lost, size) in [(false, 6 << 20), (true, 7 << 20)] {
        let film = picture(size);
        let mut picked = shelf.outgoing(u64::MAX).unwrap();
        picked.part("", "film.mp4").unwrap();
        film.chunks(1 << 20).for_each(|c| picked.write(c).unwrap());
        let media = shelf.put(picked).unwrap();
        let ended = offers(&mut a, TWO, false, &media);
        let total =
            hand.until(&mut a, names::FL, "they are on their way", |s| Some(shows!(s, Files).coming.first()?.total));
        assert_eq!(total, film.len() as u64);
        let id = hand.until(&mut a, names::FL, "they are here", |s| {
            let fl = shows!(s, Files);
            fl.coming.is_empty().then(|| Some(fl.came.first()?.id.clone()))?
        });
        a.until("the other one knows", |_| (*ended.lock().unwrap() == Some(Outcome::Done)).then_some(()));
        if lost {
            hand.loses(&a);
        }
        let into = out.join(format!("{lost}")).display().to_string();
        let media = api::ClipMedia { copy: id.clone(), into, max: 0 };
        hand.presses(&mut a, names::FL, names::fl::OPEN, Some(With::Media(media)));
        let file = hand.until(&mut a, names::FL, "they are open", |s| {
            let opened = shows!(s, Files).opened.as_ref()?;
            assert_eq!(opened.id, id);
            Some(opened.parts[0].file.clone())
        });
        assert!(std::fs::read(file).unwrap() == film);
        assert!(can(&hand.shown[names::FL], names::fl::PHOTOS), "a film goes to the photos too");
        hand.presses(&mut a, names::FL, names::fl::SAVED, None);
        hand.until(&mut a, names::FL, "nothing waits", |s| {
            let fl = shows!(s, Files);
            (fl.came.is_empty() && fl.opened.is_none() && s.wait.is_none()).then_some(())
        });
        assert_eq!(a.engine.files(), []);
    }
}

/// The person chooses a device for the files of another app: FL shows them on
/// their way, why they did not go, and nothing once the device has them.
#[test]
fn files_go_from_the_screen() {
    let mut a = App::start(ONE, &[HOST, TWO]);
    a.meet(2);
    let now = a.group.now;
    a.group.member(HOST).takes_files(now, true);
    let at = folder();
    let long = picture(300_000);
    std::fs::write(at.join("photo.jpg"), &long).unwrap();
    let file = at.join("photo.jpg").display().to_string();
    let parts = vec![api::MediaPart { file, size: long.len() as u64, ..part("", "photo.jpg", b"") }];
    let files = api::ScreenFiles { parts, ..Default::default() };
    let shares = api::ScreenOpen { files: Some(files), ..opens(names::SF) };
    let mut hand = Hand::new(&mut a, [shares]);
    let host = a.id(HOST);
    hand.until(&mut a, names::SF, "the host takes files", |s| {
        let rows = &shows!(s, Send).devices;
        let names: Vec<_> = rows.iter().map(|r| (r.device.as_ref().unwrap().id.clone(), r.can)).collect();
        (names == [(host.clone(), true)]).then_some(())
    });
    let to = With::Device(DeviceChoice { device: host, ..Default::default() });
    hand.presses(&mut a, names::SF, names::sf::DEVICE, Some(to));

    for how in [Arrived::NoRoom, Arrived::Saved] {
        let offered = loop {
            hand.until(&mut a, names::FL, "they are on their way", |s| {
                (shows!(s, Files).going.first()?.total == long.len() as u64).then_some(())
            });
            let offer = |e| if let Event::Offer { id, .. } = e { Some(id) } else { None };
            if let Some(id) = a.group.events[HOST].drain(..).find_map(offer) {
                break id;
            }
            a.others_work();
        };
        let (now, source) = (a.group.now, a.group.ids[ONE]);
        a.group.member(HOST).arrived(now, source, offered, how).unwrap();
        if how == Arrived::Saved {
            hand.until(&mut a, names::FL, "they went", |s| shows!(s, Files).going.is_empty().then_some(()));
            break;
        }
        let number = hand.until(&mut a, names::FL, "why they did not go", |s| {
            let g = shows!(s, Files).going.first()?;
            (g.problem.as_ref()?.code == "command/no_room").then_some(g.number)
        });
        hand.presses(&mut a, names::FL, names::fl::SEND_AGAIN, Some(With::Going(number)));
    }
}

/// The card of a device and the paste into it: what it did, and why it did not.
#[test]
fn the_card_of_a_device_follows_the_device() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let (host, now) = (a.id(HOST), a.group.now);
    a.group.member(HOST).carries_out(now, Carries { paste: true, actions: true });
    let of = |screen| api::ScreenOpen { device: a.id(HOST), ..opens(screen) };
    let cards = [of(names::DC), opens(names::NT)];
    let pastes = of(names::PS);
    let mut hand = Hand::new(&mut a, cards);
    let dc = names::DC;

    hand.presses(&mut a, dc, names::dc::MUTE, Some(With::ForMs(60_000)));
    hand.until(&mut a, dc, "it is muted", |s| can(s, names::dc::UNMUTE).then_some(()));
    hand.presses(&mut a, dc, names::dc::UNMUTE, None);
    hand.until(&mut a, dc, "it is no longer", |s| can(s, names::dc::MUTE).then_some(()));

    hand.presses(&mut a, dc, names::dc::ACTION, Some(With::Action("lock".into())));
    hand.until(&mut a, dc, "it locked", |s| (shows!(s, Device).done == names::dc::ACTION).then_some(()));
    hand.others = Outcome::Refused { word: "locked".into(), reason: String::new() };
    hand.presses(&mut a, dc, names::dc::ACTION, Some(With::Action("sleep".into())));
    hand.until(&mut a, dc, "why it did not", |s| (code(s) == "command/locked" && s.wait.is_none()).then_some(()));
    assert!(shows!(hand.shown[names::NT], Notices).notices.is_empty(), "the open card says it");

    hand.takes(&a, Input::Open(pastes));
    let text = |text: &str| Some(With::Paste(Paste { text: text.into(), ..Default::default() }));
    hand.presses(&mut a, names::PS, names::ps::PASTE, text("ls"));
    hand.until(&mut a, names::PS, "why it is not there", |s| (code(s) == "command/locked").then_some(()));
    hand.others = Outcome::Done;
    hand.presses(&mut a, names::PS, names::ps::PASTE, text("ls"));
    hand.until(&mut a, names::PS, "it is there", |s| shows!(s, Paste).done.then_some(()));
    assert_eq!(shows!(hand.shown[dc], Device).done, names::dc::PASTE);

    a.group.stop(HOST);
    hand.until(&mut a, dc, "the host is away", |s| {
        let grey = &shows!(s, Device).grey;
        grey.iter().any(|g| g.button == names::dc::ACTION && g.why == "offline").then_some(())
    });
    assert!(a.devices().iter().any(|d| d.id == host && !d.online));
}

/// Home's switches, the mute on a tile, and the reasons behind the mark.
#[test]
fn home_follows_the_engine() {
    let mut a = App::start(ONE, &[HOST]);
    a.meet(1);
    let host = a.id(HOST);
    let mut hand = Hand::new(&mut a, [opens(names::HM), opens(names::WH)]);
    let (hm, wh) = (names::HM, names::WH);
    let mark = |m: Mark| move |s: &api::Screen| (shows!(s, Home).mark() == m && s.wait.is_none()).then_some(());
    hand.until(&mut a, hm, "it syncs at home", mark(Mark::Local));

    hand.presses(&mut a, hm, names::hm::OFF, Some(With::ForMs(3_600_000)));
    assert_eq!(shows!(hand.shown[hm], Home).mark(), Mark::Off, "the switch turns at once");
    hand.until(&mut a, hm, "until when", |s| (shows!(s, Home).off_until_ms > 0).then_some(()));
    hand.presses(&mut a, wh, names::wh::ON, None);
    hand.until(&mut a, hm, "it syncs again", mark(Mark::Local));
    hand.until(&mut a, wh, "nothing is in the way", |s| shows!(s, Why).over.then_some(()));

    hand.presses(&mut a, hm, names::hm::INTERNET_ON, None);
    assert!(shows!(hand.shown[hm], Home).asks);
    hand.presses(&mut a, hm, names::hm::AGREE, None);
    hand.until(&mut a, hm, "the internet is on", |s| {
        let home = shows!(s, Home);
        (home.internet && home.agreed && s.wait.is_none()).then_some(())
    });
    assert!(a.status().away_on);
    hand.presses(&mut a, hm, names::hm::INTERNET_OFF, None);
    hand.until(&mut a, hm, "the internet is off", mark(Mark::Local));
    assert!(!a.status().away_on);

    hand.presses(&mut a, hm, names::hm::MUTE, Some(With::Mute(Mute { device: host.clone(), on: true, for_ms: 0 })));
    a.until("the host is asked", |a| {
        hand.hears(a);
        a.devices().iter().any(|d| d.id == host && d.standing.as_ref().is_some_and(|s| s.muted)).then_some(())
    });
    assert_eq!(code(&hand.shown[hm]), "");
}

/// The copies of the group and its notices on the main device.
#[test]
fn the_main_device_sees_copies_and_notices() {
    let mut a = App::hosts(&[ONE, TWO], Chip::default());
    a.meet(2);
    a.around.keep_arrangement(b"x").unwrap();
    let one = a.id(ONE);
    let mut hand = Hand::new(&mut a, [opens(names::GC), opens(names::NT)]);
    let now = a.group.now;
    a.group.member(TWO).leave(now, |_| Box::new(|_| {})).unwrap();
    // That one, the program's own and that nobody kept the recovery key: one
    // shows at a time.
    for _ in 0..3 {
        let id = hand.until(&mut a, names::NT, "a notice that closes", |s| {
            let rows = &shows!(s, Notices).notices;
            let row = rows.iter().find(|r| r.buttons.iter().any(|b| b == names::nt::CLOSE))?;
            Some(row.notice.as_ref().unwrap().id.clone())
        });
        hand.presses(&mut a, names::NT, names::nt::CLOSE, Some(With::Notice(OfNotice { id, card: None })));
    }
    a.until("the engine dropped them", |a| {
        hand.hears(a);
        let Ok(R::GroupNotices(n)) = a.call(Op::GroupNotices(api::GroupNotices {})) else { panic!() };
        n.notices.iter().all(|n| !n.dismissable).then_some(())
    });

    let keeps = |on: bool| {
        let one = one.clone();
        move |s: &api::Screen| {
            let is = |r: &&copies_screen::Row| r.device.as_ref().is_some_and(|d| d.id == one);
            let row = shows!(s, Copies).devices.iter().find(is)?;
            (row.keeps == on && s.wait.is_none()).then_some(())
        }
    };
    let it = || Some(With::Device(DeviceChoice { device: one.clone(), ..Default::default() }));
    hand.until(&mut a, names::GC, "the device keeps one", keeps(true));
    hand.presses(&mut a, names::GC, names::gc::DROP, it());
    hand.until(&mut a, names::GC, "it keeps none", keeps(false));
    hand.presses(&mut a, names::GC, names::gc::KEEP, it());
    hand.until(&mut a, names::GC, "it keeps one again", keeps(true));
}

/// The person gives the link of a server, which the group then uses, and goes
/// back to that of the project.
#[cfg(not(windows))]
#[test]
fn the_screen_of_the_server_changes_it() {
    let mut a = App::hosts(&[ONE], Chip::default());
    a.meet(1);
    let server = Server::new();
    let (sv, link) = (names::SV, server.address().link());
    let bare = Where { path: None, ..server.address() }.link();
    let mut hand = Hand::new(&mut a, [api::ScreenOpen { link: bare, ..opens(sv) }]);
    hand.presses(&mut a, sv, names::sv::CHANGE, None);
    hand.until(&mut a, sv, "the server is none without its path", |s| (code(s) == "server/between").then_some(()));
    hand.presses(&mut a, sv, names::sv::STAY, None);
    hand.presses(&mut a, sv, names::sv::LINK, Some(With::Code(link)));
    let next = shows!(hand.shown[sv], Server).next.clone().unwrap();
    assert_eq!((next.address, next.project), (server.address().to_string(), false));
    for project in [false, true] {
        hand.presses(&mut a, sv, names::sv::CHANGE, None);
        hand.until(&mut a, sv, "the group has it", |s| {
            let it = shows!(s, Server);
            (it.changed && it.server.as_ref()?.project == project && s.wait.is_none()).then_some(())
        });
        assert_eq!(a.at_server().project, project);
        if !project {
            hand.presses(&mut a, sv, names::sv::PROJECT, None);
        }
    }
}
