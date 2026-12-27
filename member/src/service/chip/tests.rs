// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service that keeps the owner key in the chip of a Mac: the whole way
//! through the agent to a stand-in for cbb-owner-key.

use super::super::engine::tests::Dir;
use super::*;
use crate::control::op;
use crate::ownerkey::tests::Stand;

/// The user of this test, whose session is at the screen.
fn me() -> u32 {
    // SAFETY: geteuid has no preconditions and cannot fail.
    unsafe { libc::geteuid() }
}

struct Mac {
    svc: Arc<Service>,
    lines: Arc<Mutex<Vec<String>>>,
    _dir: Dir,
}

impl Mac {
    /// A Mac with somebody at the screen, and no agent yet.
    fn new(name: &str) -> Mac {
        let dir = Dir::empty(name);
        let (svc, lines) = dir.start();
        *svc.agents.screen.lock().unwrap() = Some(Some(me()));
        Mac { svc, lines, _dir: dir }
    }

    /// A program on the control socket.
    fn conn(&self) -> UnixStream {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let svc = self.svc.clone();
        std::thread::spawn(move || svc.serve(theirs, false));
        ours
    }

    /// The agent of the person at the screen comes, with a program that does what
    /// `says` says.
    fn agent(&self, says: &str) -> Stand {
        let stand = Stand::new(says);
        let mut conn = self.conn();
        control::write(&mut conn, &Message::new(super::super::world::op(op::OWNER_KEY), Vec::new())).unwrap();
        let before = self.svc.agents.links.lock().unwrap().len();
        stand.serves(conn);
        let end = Instant::now() + Duration::from_secs(60);
        while self.svc.agents.links.lock().unwrap().len() == before {
            assert!(Instant::now() < end, "the agent never came");
            std::thread::sleep(Duration::from_millis(5));
        }
        stand
    }

    /// The answer to a request on the control socket, or the error.
    fn ask(&self, h: Header) -> Result<Header, String> {
        let mut conn = self.conn();
        control::write(&mut conn, &Message::new(h, Vec::new())).unwrap();
        let h = control::Reader::new(conn).read().unwrap().unwrap().header;
        if h.error.is_empty() { Ok(h) } else { Err(format!("{} | {}", h.error, h.details)) }
    }

    /// Makes a group here as the person who confirmed that, or says the code of why
    /// not.
    fn makes(&self, sealed: bool) -> Result<Status, String> {
        let run = |h: Header| {
            self.svc.group_request(&Message::new(h, Vec::new())).unwrap().map_err(|e| {
                e.find::<control::EngineError>().map_or_else(|| e.message().to_owned(), |e| e.0.code.clone())
            })
        };
        let made = run(Header { op: op::NEW.into(), consent: true, sealed, ..Default::default() })?.header;
        let kept = Header { op: op::RECOVERY_KEY.into(), name: "saved".into(), code: made.code, ..Default::default() };
        Ok(run(kept)?.header.status.unwrap())
    }

    fn said(&self, what: &str) -> bool {
        self.lines.lock().unwrap().iter().any(|l| l.contains(what))
    }

    fn ttl(&self, copy: &str) -> Result<Header, String> {
        self.ask(Header { op: "ttl".into(), value: format!("{copy} -"), ..Default::default() })
    }
}

impl Drop for Mac {
    fn drop(&mut self) {
        cbb_engine::Engine::close(self.svc.engine());
    }
}

/// The key is born there, each change is confirmed there and nowhere else, and an
/// everyday one may use the confirmation of the last one.
#[test]
fn the_chip_makes_the_owner_key_and_signs_with_it() {
    let mac = Mac::new("chip-signs");
    let stand = mac.agent("yes");
    let made = mac.makes(false).unwrap();
    assert_eq!(made.owner_key, "chip");
    mac.ttl("60000ms").unwrap();
    assert_eq!(mac.svc.status().unwrap().ttl_ms, 60_000);
    let asked: Vec<_> = stand.asked().into_iter().map(|a| (a.what, a.reason, a.ask_again)).collect();
    let change = "change your CBB group\n\ncbb ttl \"60000ms -\"".to_owned();
    assert_eq!(
        asked,
        [
            (Do::Make, String::new(), false),
            (Do::Sign, "make a CBB group on this Mac".into(), true),
            (Do::Sign, change, false),
        ]
    );
    assert!(mac.said(&format!("cbb ttl \"60000ms -\" confirmed by the user {} with the owner key", me())));
}

/// Everything else that needs the person still asks for the system's prompt.
#[test]
fn the_chip_stands_in_for_the_prompt_only_where_it_signs() {
    let mac = Mac::new("chip-gate");
    let _stand = mac.agent("yes");
    let h = |name: &str| Header { op: name.into(), ..Default::default() };
    for name in ["ttl", "remove", "pair", op::MAKE_ADMIN, op::LEAVE] {
        assert!(!mac.svc.chip_confirms(&h(name)), "{name} before there is a group");
    }
    mac.makes(false).unwrap();
    for name in ["ttl", "remove", "pair", op::MAKE_ADMIN, op::TAKE_ADMIN, op::GROUP_COPY, op::ADMINS_ALONE] {
        assert!(mac.svc.chip_confirms(&h(name)), "{name}");
    }
    for name in [op::LEAVE, op::NEW, op::RECOVER, op::ASK_AGAIN, "paste_receive", "hub_allow", "sync", "rename"] {
        assert!(!mac.svc.chip_confirms(&h(name)), "{name}");
    }
    let long = Header { device: "a".repeat(65), ..h("remove") };
    assert!(mac.ask(long).unwrap_err().contains("longer than a prompt shows whole"));
}

#[test]
fn a_change_that_the_person_declines_changes_nothing() {
    let mac = Mac::new("chip-declines");
    let first = mac.agent("yes");
    let before = mac.makes(false).unwrap().ttl_ms;
    let second = mac.agent("declines");
    assert!(mac.ttl("60000ms").unwrap_err().starts_with(crate::confirm::CANCELLED));
    assert_eq!((first.asked().len(), second.asked().len()), (2, 1), "the last agent asks");
    // A program that asks again at once shows nothing.
    assert!(mac.ttl("60000ms").unwrap_err().contains("try again in a moment"));
    assert_eq!((second.asked().len(), mac.svc.status().unwrap().ttl_ms), (1, before));
}

/// The person hears that the key is gone, and why.
#[test]
fn a_key_that_the_chip_lost_says_so() {
    let mac = Mac::new("chip-lost");
    let _first = mac.agent("yes");
    mac.makes(false).unwrap();
    let _second = mac.agent("lost");
    let e = mac.ttl("60000ms").unwrap_err();
    assert!(e.contains("records/key_lost") && e.contains("CryptoTokenKit -3: a trial key signed"), "{e}");
}

#[test]
fn a_group_whose_chip_makes_no_such_key_has_it_sealed() {
    let mac = Mac::new("chip-old");
    let stand = mac.agent("unsupported");
    assert_ne!(mac.makes(false).unwrap().owner_key, "chip");
    assert_eq!(stand.asked().len(), 1);
    assert!(mac.said("CryptoKit 4: no such chip"));
}

/// Nobody at the screen can confirm: the group is not made, unless the person
/// wants a sealed key.
#[test]
fn with_nobody_at_the_screen_only_a_sealed_key_is_made() {
    let mac = Mac::new("chip-nobody");
    assert_eq!(mac.makes(false).unwrap_err(), "owner/nobody", "no agent");
    let _stand = mac.agent("yes");
    *mac.svc.agents.screen.lock().unwrap() = Some(None);
    assert_eq!(mac.makes(false).unwrap_err(), "owner/nobody", "the login window");
    assert!(!mac.svc.in_group());
    assert_ne!(mac.makes(true).unwrap().owner_key, "chip");
}

#[test]
fn only_the_person_of_the_key_is_asked() {
    let mac = Mac::new("chip-other");
    let stand = mac.agent("yes");
    mac.makes(false).unwrap();
    *mac.svc.agents.screen.lock().unwrap() = Some(Some(me() + 1));
    let e = mac.ttl("60000ms").unwrap_err();
    assert!(e.contains("another user of this Mac") && e.contains("owner/other_person"), "{e}");
    *mac.svc.agents.screen.lock().unwrap() = Some(None);
    assert!(mac.ttl("60000ms").unwrap_err().contains("owner/nobody"));
    assert_eq!(stand.asked().len(), 2);
    *mac.svc.agents.screen.lock().unwrap() = Some(Some(me()));
    mac.ttl("60000ms").unwrap();
}

/// The engine closes while the question is on the screen: it goes, and the
/// request ends.
#[test]
fn a_service_that_stops_takes_its_question_away() {
    let mac = Mac::new("chip-stops");
    let _first = mac.agent("yes");
    mac.makes(false).unwrap();
    let silent = mac.agent("silent");
    std::thread::scope(|s| {
        let asked = s.spawn(|| mac.ttl("60000ms"));
        silent.until(1);
        cbb_engine::Engine::close(mac.svc.engine());
        assert!(asked.join().unwrap().is_err());
    });
    assert_eq!(silent.until(2)[1].what, Do::Cancel);
}

/// An agent that ends leaves nobody waiting.
#[test]
fn an_agent_that_ends_fails_what_it_was_asked() {
    let mac = Mac::new("chip-gone");
    let _first = mac.agent("yes");
    mac.makes(false).unwrap();
    let mut conn = mac.conn();
    let before = mac.svc.agents.links.lock().unwrap().len();
    control::write(&mut conn, &Message::new(super::super::world::op(op::OWNER_KEY), Vec::new())).unwrap();
    while mac.svc.agents.links.lock().unwrap().len() == before {
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::scope(|s| {
        let asked = s.spawn(|| mac.ttl("60000ms"));
        let ask: Ask = ownerkey::read(&mut conn).unwrap().unwrap();
        assert_eq!(ask.what, Do::Sign);
        drop(conn);
        assert!(asked.join().unwrap().unwrap_err().contains("owner/chip"));
    });
    // The other agent goes on.
    mac.ttl("60000ms").unwrap();
}

/// A computer without such a chip takes no agent.
#[test]
fn an_agent_is_refused_where_no_chip_is_used() {
    let mac = Mac::new("chip-none");
    *mac.svc.agents.screen.lock().unwrap() = None;
    let e = mac.ask(super::super::world::op(op::OWNER_KEY)).unwrap_err();
    assert!(e.contains("the owner key is not in a chip here"), "{e}");
}

/// Another program than the one that began it lets a device in: the chip asks the
/// person, about this device, and nobody asks twice.
#[test]
fn the_chip_asks_before_another_program_lets_a_device_in() {
    use cbb_api::v1::{event::Event as E, process_answer, process_state::State};
    let mac = Mac::new("chip-follows");
    let stand = mac.agent("yes");
    mac.makes(false).unwrap();
    let new = super::super::newcomer::Newcomer::new("Pixel");
    let app = |admin| super::super::api::tests::App::new(&mac.svc, admin);
    let (mut opener, mut other, mut events) = (app(true), app(false), app(false));
    events.ok(Op::EventsSubscribe(Default::default()));
    opener.ok(Op::ProcessOpen(api::ProcessOpen { kind: Some(new.is_added()), ..Default::default() }));
    let mut hears = |finds: fn(&State) -> bool| loop {
        if let Some(E::Process(s)) = events.event().event
            && s.state.as_ref().is_some_and(finds)
        {
            return s;
        }
    };
    let asks = hears(|s| matches!(s, State::Confirm(_)));
    let before = stand.asked().len();
    let yes = Some(process_answer::Answer::Confirm(true));
    other.ok(Op::ProcessAnswer(api::ProcessAnswer { process: asks.process, version: asks.version, answer: yes }));
    hears(|s| matches!(s, State::Done(_)));
    let asked: Vec<_> = stand.asked().into_iter().skip(before).map(|a| (a.what, a.reason, a.ask_again)).collect();
    assert_eq!(asked, [(Do::Sign, "change your CBB group\n\ncbb pair \"Pixel\"".into(), true)]);
}
