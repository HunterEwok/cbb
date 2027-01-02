// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_open::{AddDevice, CreateGroup};

use super::super::api::tests::App;
use super::super::newcomer::Newcomer;
use super::super::world::{HOST, ONE, PATIENCE, World, op};
use super::*;

/// The main device of a group with nobody else, which reaches new devices.
fn host(name: &str) -> World {
    let w = World::alone(name);
    let made = w.ask(Header { consent: true, ..op(control::op::NEW) }).unwrap().header.code;
    w.ask(Header { code: made, name: "saved".into(), ..op(control::op::RECOVERY_KEY) }).unwrap();
    w
}

fn open(kind: Kind, replaces: &str) -> Op {
    Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), replaces: replaces.into() })
}

fn answer(process: &str, version: u64, answer: A) -> Op {
    Op::ProcessAnswer(api::ProcessAnswer { process: process.into(), version, answer: Some(answer) })
}

fn close(process: &str) -> Op {
    Op::ProcessClose(api::ProcessClose { process: process.into() })
}

fn next(app: &mut App, process: &str, version: u64) -> api::ProcessState {
    let n = api::ProcessNext { process: process.into(), version, timeout_ms: 1000 };
    let R::ProcessState(s) = app.ok(Op::ProcessNext(n)) else { panic!() };
    s
}

fn begins(app: &mut App, kind: Kind) -> String {
    let R::ProcessOpen(p) = app.ok(open(kind, "")) else { panic!() };
    p.process
}

/// A program that hears the events.
fn listens(w: &World) -> App {
    let mut app = App::new(&w.svc, false);
    assert!(matches!(app.ok(Op::EventsSubscribe(Default::default())), R::Done(_)));
    app
}

/// The next state of a process that a program hears of.
fn heard(app: &mut App) -> api::ProcessState {
    loop {
        if let Some(E::Process(s)) = app.event().event {
            return s;
        }
    }
}

/// The question about the new device, as a program that listens hears it.
fn hears_the_question(app: &mut App) -> (api::ProcessState, Confirm) {
    loop {
        let s = heard(app);
        if let Some(State::Confirm(c)) = s.state.clone() {
            return (s, c);
        }
        assert!(!ended(&s), "{s:?}");
    }
}

fn in_group(w: &World) -> usize {
    w.svc.devices().unwrap().len()
}

/// Another program of the user hears each state, also when it comes late, and may
/// say no. It lets the device in only once the person confirmed that.
#[test]
fn another_program_follows_a_process_and_lets_nobody_in_by_itself() {
    let (w, new) = (host("follows"), Newcomer::new("Pixel"));
    let (mut opener, mut other) = (App::new(&w.svc, true), App::new(&w.svc, false));
    let mut early = listens(&w);
    let mine = begins(&mut opener, new.is_added());
    let first = heard(&mut early);
    assert!(matches!(first.state, Some(State::Connecting(_))), "{first:?}");
    let (asks, c) = hears_the_question(&mut early);
    assert_eq!((asks.process.as_str(), c.name.as_str()), (first.process.as_str(), "Pixel"));
    let name = asks.process.clone();
    assert!(mine.starts_with(&format!("{name}.")), "its own process tells the program that began it");

    let mut late = listens(&w);
    assert_eq!(heard(&mut late), asks);
    assert_eq!(next(&mut other, &name, 0), asks);

    let yes = |version| answer(&name, version, A::Confirm(true));
    let e = other.error(yes(asks.version));
    assert_eq!((e.code.as_str(), e.kind()), ("host/authorize", api::error::Kind::Refused));
    assert_eq!(other.error(yes(asks.version - 1)).code, "process/stale");
    assert_eq!(other.error(open(new.is_added(), &name)).code, "host/authorize");
    assert_eq!(next(&mut other, &name, 0), asks, "the question stands");
    assert_eq!(in_group(&w), 1);

    // The person is asked about the device by its name.
    let mut confirm = |op: Op| {
        let request = api::Request { api: cbb_api::API, op: Some(op), ..Default::default() };
        let request = prost::Message::encode_to_vec(&request);
        let R::HostAdminConfirm(c) = other.ok(Op::HostAdminConfirm(api::HostAdminConfirm { request })) else {
            panic!()
        };
        (c.answer != "none", c.action)
    };
    assert_eq!(confirm(yes(asks.version)), (true, "cbb pair \"Pixel\"".into()));
    assert!(confirm(open(new.is_added(), &name)).0);
    for free in [
        answer(&name, asks.version, A::Confirm(false)),
        answer(&mine, asks.version, A::Confirm(true)),
        open(new.is_added(), &mine),
    ] {
        assert!(!confirm(free.clone()).0, "{free:?}");
    }

    other.ok(answer(&name, asks.version, A::Confirm(false)));
    for app in [&mut early, &mut late] {
        let s = heard(app);
        assert!(matches!(&s.state, Some(State::Closed(c)) if c.reason == "refused"), "{s:?}");
    }
    let s = next(&mut opener, &mine, asks.version);
    assert!(matches!(s.state, Some(State::Closed(_))) && s.process == mine, "{s:?}");
    assert_eq!(in_group(&w), 1);
}

/// The screen of an app on this computer: it has the whole ID of its process, and
/// the events name that by its start.
#[test]
fn the_screen_of_an_app_follows_its_process_by_the_events() {
    use cbb_api::v1::joining_screen::Step;
    use cbb_api::v1::screen::Content;
    use cbb_api::v1::screen_input::Input;
    use cbb_screens::{Screens, names};

    /// Hands `input` on, and the service all that follows from it.
    fn takes(screens: &mut Screens, app: &mut App, shown: &mut api::Screen, input: Input) {
        let out = screens.take(api::ScreenInput { input: Some(input) });
        out.screens.into_iter().for_each(|s| *shown = s);
        for r in out.requests {
            let result = app.send(r.op.unwrap()).result;
            takes(screens, app, shown, Input::Answer(api::Response { id: r.id, result }));
        }
    }

    let (w, new) = (host("screens"), Newcomer::new("Pixel"));
    let (mut app, mut events) = (App::new(&w.svc, true), listens(&w));
    let (mut screens, mut shown) = (Screens::default(), api::Screen::default());
    let R::State(s) = app.ok(Op::StateGet(Default::default())) else { panic!() };
    let Kind::AddDevice(add) = new.is_added() else { panic!() };
    // With a camera: the screen shows no code of its own, which needs a network.
    let camera = api::screen_open::Camera::First.into();
    let open = api::ScreenOpen { screen: names::AD.into(), camera, ..Default::default() };
    let press = |shown: &api::Screen, button: &str, with| {
        assert!(shown.buttons.iter().any(|b| b.name == button && b.can), "{button}: {shown:?}");
        let (screen, version) = (names::AD.into(), shown.version);
        Input::Press(api::ScreenPress { screen, version, button: button.into(), with })
    };
    takes(&mut screens, &mut app, &mut shown, Input::Event(api::Event { event: Some(E::StateChanged(s)) }));
    takes(&mut screens, &mut app, &mut shown, Input::Open(open));
    let code = Some(api::screen_press::With::Code(add.joiner));
    let input = press(&shown, names::ad::CODE, code);
    takes(&mut screens, &mut app, &mut shown, input);
    for (step, button) in [(Step::Asks, names::ad::ADD), (Step::Done, "")] {
        let at = |s: &api::Screen| matches!(&s.content, Some(Content::Joining(j)) if j.step() == step);
        while !at(&shown) {
            let s = heard(&mut events);
            assert!(!s.process.contains('.'), "{s:?}");
            takes(&mut screens, &mut app, &mut shown, Input::Event(api::Event { event: Some(E::Process(s)) }));
        }
        if !button.is_empty() {
            let input = press(&shown, button, None);
            takes(&mut screens, &mut app, &mut shown, input);
        }
    }
    assert_eq!(in_group(&w), 2);
}

/// On the admin socket nobody is asked, so there the program lets the device in. Its
/// close leaves the end for the program that began the process.
#[test]
fn who_began_a_process_hears_its_end_after_another_program_closed_it() {
    let (w, new) = (host("ends"), Newcomer::new("Pixel"));
    let (mut opener, mut other) = (App::new(&w.svc, true), App::new(&w.svc, true));
    let mut events = listens(&w);
    let mine = begins(&mut opener, new.is_added());
    let (asks, _) = hears_the_question(&mut events);
    other.ok(answer(&asks.process, asks.version, A::Confirm(true)));
    let end = loop {
        let s = heard(&mut events);
        if ended(&s) {
            break s;
        }
    };
    let Some(State::Done(done)) = &end.state else { panic!("{end:?}") };
    assert_eq!(done.device.as_ref().unwrap().name, "Pixel");
    other.ok(close(&asks.process));
    assert_eq!(next(&mut opener, &mine, 0).state, end.state);
    opener.ok(close(&mine));
    assert_eq!(other.error(close(&asks.process)).code, "process/unknown");
    assert_eq!(in_group(&w), 2);
    let until = Instant::now() + PATIENCE;
    while !matches!(new.stands(), State::Done(_)) {
        assert!(Instant::now() < until, "{:?}", new.stands());
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Another program closes a process that goes on.
#[test]
fn another_program_closes_a_process() {
    let w = World::with("closes", HOST, &[ONE]);
    let (mut opener, mut other, mut events) = (App::new(&w.svc, true), App::new(&w.svc, false), listens(&w));
    let mine = begins(&mut opener, Kind::AddDevice(AddDevice { digits: "55667788".into(), ..Default::default() }));
    let name = heard(&mut events).process;
    other.ok(close(&name));
    let s = heard(&mut events);
    assert!(matches!(&s.state, Some(State::Closed(c)) if c.reason == "closed"), "{s:?}");
    let next = Op::ProcessNext(api::ProcessNext { process: mine, ..Default::default() });
    assert_eq!(opener.error(next).code, "process/unknown");
}

/// A program of another user hears nothing of a process and finds none, unless it was
/// given the whole ID.
#[test]
fn another_user_has_no_part_in_a_process() {
    let w = World::with("other-user", HOST, &[ONE]);
    let (mut opener, mut events) = (App::new(&w.svc, true), listens(&w));
    let mine = begins(&mut opener, Kind::AddDevice(AddDevice { digits: "55667788".into(), ..Default::default() }));
    let name = heard(&mut events).process;
    let me = peer_of_this_test();
    let other = me.map(|uid| uid + 1);
    let code = |named: &str, who| w.svc.find_process(named, who).map_or_else(|e| e.code, |f| f.own.to_string());
    assert_eq!([code(&mine, me), code(&name, me)], ["true", "false"]);
    assert_eq!(code(&name, other), "process/unknown");
    assert_eq!(code(&name, None), "process/unknown", "nobody knows whose program it is");
    let id = mine.split_once('.').unwrap().1;
    for named in ["", ".", id, &format!("{name}."), &format!("{name}.0"), &format!(".{id}")] {
        assert_eq!([code(named, me), code(named, other)], ["process/unknown"; 2], "{named:?}");
    }

    let (others, unknown) = (w.svc.subscribe(other), w.svc.subscribe(None));
    opener.ok(close(&mine));
    assert!(matches!(heard(&mut events).state, Some(State::Closed(_))));
    for rx in [others, unknown] {
        assert!(!rx.try_iter().any(|e| matches!(e.event, Some(E::Process(_)))));
    }
}

/// The administrator begins a process for a user, as `cbb pair -app` does for the
/// window: from the first word of that user's program on it is that user's.
#[test]
fn a_process_goes_over_to_the_user_it_was_begun_for() {
    let w = World::with("handed", HOST, &[ONE]);
    // The service's own user, as this test is, counts as the administrator.
    let (mut admin, mut events) = (App::new(&w.svc, true), listens(&w));
    let whole = begins(&mut admin, Kind::AddDevice(AddDevice { digits: "55667788".into(), ..Default::default() }));
    let first = heard(&mut events);
    let me = peer_of_this_test();
    let user = me.map(|uid| uid + 1);
    let hears = w.svc.subscribe(user);
    assert!(w.svc.find_process(&whole, user).unwrap().own);
    let told: Vec<_> = hears.try_iter().filter_map(|e| e.event).collect();
    assert_eq!(told, [E::Process(first.clone())]);
    assert!(!w.svc.find_process(&first.process, user).unwrap().own, "another program of that user follows");
    assert_eq!(w.svc.find_process(&first.process, me).err().unwrap().code, "process/unknown");
    // It is that user's for good, and the administrator still ends what was begun.
    w.svc.find_process(&whole, me).unwrap();
    assert!(w.svc.find_process(&first.process, user).is_ok());
    admin.ok(close(&whole));
    let end = hears.recv_timeout(PATIENCE).unwrap().event;
    assert!(matches!(end, Some(E::Process(s)) if ended(&s)));
}

/// Of a process with a recovery key the other programs hear only how it ended.
#[test]
fn a_recovery_key_is_shown_to_who_asked_for_it_alone() {
    let w = World::alone("recovery");
    let (mut opener, mut other) = (App::new(&w.svc, true), App::new(&w.svc, true));
    let mut events = listens(&w);
    let kind = Kind::CreateGroup(CreateGroup { keys_in_file: true, ..Default::default() });
    let mine = begins(&mut opener, kind);
    let name = mine.split_once('.').unwrap().0.to_owned();
    assert!(matches!(next(&mut opener, &mine, 0).state, Some(State::ShowRecovery(_))));
    let looks = Op::ProcessNext(api::ProcessNext { process: name.clone(), ..Default::default() });
    for op in [looks, answer(&name, 1, A::Saved(true)), close(&name)] {
        assert_eq!(other.error(op.clone()).code, "process/unknown", "{op:?}");
    }
    assert!(!w.svc.subscribe(peer_of_this_test()).try_iter().any(|e| matches!(e.event, Some(E::Process(_)))));
    opener.ok(answer(&mine, 1, A::Saved(true)));
    let end = heard(&mut events);
    assert!(end.process == name && matches!(end.state, Some(State::Done(_))), "{end:?}");
}

fn peer_of_this_test() -> Option<peer::Who> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    Some(unsafe { libc::geteuid() })
}

/// The JSON table goes on with a process only by the ID that its answer gave, and
/// the programs of the app API hear of it.
#[test]
fn a_process_of_the_command_line_is_followed() {
    let w = World::with("json", HOST, &[ONE]);
    let mut events = listens(&w);
    let ask = |h: Header, typed: &str| {
        let mut m = Message::new(h, typed.into());
        w.svc.with_process(&mut m, peer_of_this_test, |m| w.svc.request(m))
    };
    let code = |r: Result<Message>| r.unwrap_err().find::<control::EngineError>().unwrap().0.code.clone();
    let mine = ask(op("pair"), "5566 7788").unwrap().header.code;
    let name = heard(&mut events).process;
    let on = |code: &str, name: &str| Header { code: code.into(), name: name.into(), ..op(control::op::PROCESS) };
    assert_eq!(ask(on(&mine, "next"), "").unwrap().header.code, mine);
    assert_eq!(code(ask(on(&name, "next"), "")), "process/unknown");
    // Another code takes its place, in a process that is followed too.
    let other = ask(on(&mine, "typed"), "8877 6655").unwrap().header.code;
    assert_ne!(other, mine);
    let s = heard(&mut events);
    assert!(s.process == name && matches!(&s.state, Some(State::Closed(c)) if c.reason == "replaced"), "{s:?}");
    let s = heard(&mut events);
    assert!(other.starts_with(&format!("{}.", s.process)) && !ended(&s), "{s:?}");
    // Who watches the first one, and is not the one that goes on with it, hears of that
    // one in its place, until it ends too.
    let stands = |code: &str, name: &str| {
        let m = ask(on(code, name), "").unwrap();
        serde_json::from_slice::<control::Process>(&m.payload).unwrap().state
    };
    assert_eq!(stands(&mine, "next"), "closed");
    assert_eq!([stands(&mine, "watch"), stands(&other, "watch")], ["connecting", "connecting"]);
    ask(on(&other, "close"), "").unwrap();
    assert!(ended(&heard(&mut events)));
    assert_eq!(code(ask(on(&mine, "watch"), "")), "process/unknown");
}
