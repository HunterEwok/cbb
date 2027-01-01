// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! An admin carries the code of a new device to the host
//! (docs/bus-joining.md, "An admin carries the code").

mod home;
#[path = "carried/locks.rs"]
mod locks;

use cbb_core::bus::DeviceId;
use cbb_core::bus::carried::{Carried, Code, NotTaken, Stands, Why};
use cbb_core::bus::error::Error;
use cbb_core::bus::group::Came;
use cbb_core::bus::joining::{CODE_S, Link, Over, Step};
use cbb_core::bus::limits::COMMAND_MS;
use cbb_core::bus::member::Event;
use cbb_core::bus::message::Id;
use cbb_core::bus::node::joining::Shown;
use cbb_core::bus::records::Records as _;
use cbb_core::bus::transport::{Door, Flying};
use home::*;

/// The host says that digits are wrong once it looked for their device so long.
const LOOKS: u64 = 5_500;
const LIVES: u64 = CODE_S as u64 * 1_000;
const OPEN: Carried = Carried::Stands(Stands::Open { wrong: false });
const WRONG: Carried = Carried::Stands(Stands::Open { wrong: true });

fn asks(name: &str) -> Carried {
    Carried::Stands(Stands::Asks { name: name.into() })
}

fn is_in(name: &str, device: DeviceId) -> Carried {
    Carried::Stands(Stands::In { name: name.into(), device })
}

impl Device<'_> {
    fn carried(&mut self) -> Vec<Carried> {
        std::mem::take(&mut self.carried)
    }
}

impl Home {
    /// The device `at` of the group begins again from its records.
    fn restart(&mut self, at: usize, name: &'static str) {
        let records = self.devices[at].records.clone();
        let id = self.devices[at].id();
        self.net.set(id, false);
        self.net.set(id, true);
        self.devices[at] = self.start(&records, name);
    }

    /// A group with its host and so many admins.
    fn with_admins(names: &[&'static str]) -> Home {
        let mut home = Home::new();
        for name in names {
            let at = home.member(name);
            let (now, owner, id) = (home.now, home.owner(), home.devices[at].id());
            home.host().set_admin(now, owner, id, true).unwrap();
        }
        home.run();
        home.devices.iter_mut().for_each(|d| drop((d.steps(), d.carried())));
        home
    }

    /// Another device of the group.
    fn member(&mut self, name: &'static str) -> usize {
        let (at, shown) = self.new_device(name, None);
        self.devices[HOST].steps();
        self.take(Came::Link(&shown.link));
        let (id, _) = self.asks();
        self.admit(id, name);
        self.wait(1_000);
        at
    }

    fn carry(&mut self, admin: usize, code: &Came<'_>) -> Result<(), Error> {
        let now = self.now;
        let done = self.devices[admin].member.carry(now, code, None);
        self.run();
        done
    }

    /// Everything the admin heard, a while later.
    fn heard(&mut self, admin: usize) -> Vec<Carried> {
        self.wait(1_500);
        self.devices[admin].carried()
    }

    /// The device the host asks about, and who brought its code.
    fn asked(&mut self) -> (DeviceId, Option<DeviceId>) {
        let steps = self.devices[HOST].steps();
        match steps.last() {
            Some(Step::Asks { device, by, .. }) => (*device, *by),
            _ => panic!("{steps:?}\n{}", self.said()),
        }
    }

    fn refuse(&mut self) {
        let now = self.now;
        self.host().refuse(now).unwrap();
        self.run();
    }

    /// The core of `from` gives the host `text` as a code, whatever it may, and
    /// hears how that ended.
    fn gives(&mut self, from: usize, text: &str) -> Carried {
        let now = self.now;
        self.devices[from].carried();
        self.devices[from].member.gives_code(now, text).unwrap();
        self.run();
        self.devices[from].carried().pop().expect("it ended")
    }

    /// The messages from `from` to `to` that are on their way.
    fn on_the_way(&mut self, from: usize, to: usize) -> Vec<Flying> {
        let (from, to) = (self.devices[from].id(), self.devices[to].id());
        let (mine, others): (Vec<_>, Vec<_>) =
            self.net.take_held().into_iter().partition(|m| (m.from, m.to) == (from, to));
        others.iter().for_each(|m| self.net.deliver(m));
        mine
    }
}

/// The line of a QR code with other addresses.
fn leads_to(line: &str, port: usize) -> String {
    let Ok(Link::Joiner { code, .. }) = Link::read(line) else { panic!("{line}") };
    let addrs = vec![([127, 0, 0, 1], u16::try_from(port).unwrap()).into()];
    Link::Joiner { code, addrs }.text().to_string()
}

fn link(shown: &Shown) -> Came<'_> {
    Came::Link(&shown.link)
}

#[test]
fn a_code_goes_over_an_admin_and_the_host_decides() {
    for by_digits in [false, true] {
        let mut home = Home::with_admins(&["Admin"]);
        let (new, shown) = home.new_device("Phone", None);
        home.run();
        let code = if by_digits { Came::Digits(&shown.digits) } else { link(&shown) };
        home.carry(1, &code).unwrap();
        let (id, by) = home.asked();
        assert_eq!((id, by), (home.devices[new].id(), Some(home.devices[1].id())), "the host knows who brought it");
        assert_eq!(home.heard(1), [Carried::Waits, Carried::Goes, OPEN, asks("Phone")]);
        assert_eq!(home.devices[new].steps(), [Step::Waits]);
        assert_eq!(home.host().devices().len(), 1, "it is nobody's before the owner said so");
        home.admit(id, "My phone");
        home.is_in(new);
        assert_eq!(home.heard(1), [is_in("My phone", id)]);
        // The admin does not ask any more, nor does it have the code.
        let sent = home.net.sent();
        home.devices[1].member.drive(home.now).unwrap();
        assert_eq!(home.net.sent(), sent);
        assert!(!home.said().contains(&*shown.digits) && !home.said().contains(&*shown.link));
    }
}

#[test]
fn the_person_at_the_host_refuses() {
    let mut home = Home::with_admins(&["Admin"]);
    let (new, shown) = home.new_device("Phone", None);
    home.carry(1, &link(&shown)).unwrap();
    home.asked();
    home.refuse();
    assert_eq!(home.heard(1).last(), Some(&Carried::Stands(Stands::Refused)));
    assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Refused]);
    assert_eq!(home.host().devices().len(), 1);
    // The next one goes.
    let (_, shown) = home.new_device("Watch", None);
    home.carry(1, &link(&shown)).unwrap();
    home.asked();
}

/// The host checks the rights itself when the code comes: whatever the sender
/// thinks, and also when they went while the code was on its way.
#[test]
fn only_an_admin_brings_a_code() {
    let mut home = Home::with_admins(&["Admin"]);
    let plain = home.member("Tablet");
    home.devices[HOST].steps();
    let (_, shown) = home.new_device("Phone", None);
    let e = home.carry(plain, &link(&shown)).unwrap_err();
    assert_eq!(e.code(), "rights/not_admin");
    assert_eq!(home.gives(plain, &shown.link), Carried::NotTaken(NotTaken::NotAllowed));
    assert!(home.said().contains("brings a code and is no admin"), "{}", home.said());

    // The code goes, and the rights are gone.
    let (now, owner, admin) = (home.now, home.owner(), home.devices[1].id());
    home.net.hold();
    home.devices[1].member.carry(now, &link(&shown), None).unwrap();
    home.devices[1].drive(now);
    let code = home.on_the_way(1, HOST);
    assert!(!code.is_empty());
    home.host().set_admin(now, owner, admin, false).unwrap();
    code.iter().for_each(|m| home.net.deliver(m));
    home.net.release(true);
    // The change of the group may end the code on its way, which goes once: then the
    // question how it stands gets the same answer.
    home.wait(10_000);
    assert_eq!(home.heard(1).last(), Some(&Carried::NotTaken(NotTaken::NotAllowed)));
    assert_eq!(home.devices[HOST].steps(), []);
}

/// One device at a time: a code of another admin, and a second one of the same,
/// wait until the first is over.
#[test]
fn the_host_takes_one_code_at_a_time() {
    let mut home = Home::with_admins(&["Admin", "Other"]);
    let (_, shown) = home.new_device("Phone", None);
    let (_, second) = home.new_device("Watch", None);
    home.carry(1, &link(&shown)).unwrap();
    home.carry(2, &link(&second)).unwrap();
    assert_eq!(home.heard(2).last(), Some(&Carried::NotTaken(NotTaken::Busy)));
    let e = home.carry(1, &link(&second)).unwrap_err();
    assert_eq!(e.code(), "join/carrying");
    // The host says it too, to an admin that gives it nevertheless.
    assert_eq!(home.gives(1, &second.link), Carried::NotTaken(NotTaken::Busy));

    let (id, by) = home.asked();
    assert_eq!(by, Some(home.devices[1].id()));
    home.admit(id, "Phone");
    home.wait(3_000);
    home.carry(2, &link(&second)).unwrap();
    assert_eq!(home.asked().1, Some(home.devices[2].id()));
}

/// The person at the admin closed the screen, so the admin does not hear that
/// the code is over. Once the host cannot have it any more, another one goes.
#[test]
fn a_code_nobody_looked_at_ends_too() {
    let mut home = Home::with_admins(&["Admin"]);
    let (_, shown) = home.new_device("Phone", None);
    home.carry(1, &link(&shown)).unwrap();
    home.asked();
    let now = home.now;
    home.devices[1].member.watch_carried(now, false).unwrap();
    home.run();
    let (_, second) = home.new_device("Watch", None);
    home.wait(9 * 60_000);
    assert_eq!(home.carry(1, &link(&second)).unwrap_err().code(), "join/carrying");
    home.wait(60_000);
    home.carry(1, &link(&second)).unwrap();
    assert_eq!(home.asked().1, Some(home.devices[1].id()));
}

/// The person at the host adds a device themselves: nobody's code gets in their
/// way, and theirs ends one that an admin brought.
#[test]
fn the_screen_of_the_host_goes_first() {
    let mut home = Home::with_admins(&["Admin"]);
    let (_, shown) = home.new_device("Phone", None);
    let now = home.now;
    home.host().make_code(now, CODE_S, vec![([127, 0, 0, 1], 0).into()]).unwrap();
    home.carry(1, &link(&shown)).unwrap();
    assert_eq!(home.heard(1).last(), Some(&Carried::NotTaken(NotTaken::Busy)));
    let now = home.now;
    home.host().stop_joining(now).unwrap();
    home.carry(1, &link(&shown)).unwrap();
    home.asked();
    let now = home.now;
    home.host().make_code(now, CODE_S, vec![([127, 0, 0, 1], 0).into()]).unwrap();
    assert_eq!(home.heard(1).last(), Some(&Carried::Stands(Stands::Closed(Why::Ended))));
}

/// The rights go while the person is asked: the question is gone, and the new
/// device hears that it is refused.
#[test]
fn a_code_ends_with_the_rights_of_who_brought_it() {
    let mut home = Home::with_admins(&["Admin"]);
    let (new, shown) = home.new_device("Phone", None);
    home.carry(1, &link(&shown)).unwrap();
    let (id, _) = home.asked();
    let (now, owner, admin) = (home.now, home.owner(), home.devices[1].id());
    home.host().set_admin(now, owner, admin, false).unwrap();
    home.run();
    assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Late)]);
    assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Refused]);
    assert_eq!(home.heard(1).last(), Some(&Carried::NotTaken(NotTaken::NotAllowed)));
    let (now, owner) = (home.now, home.owner());
    assert_eq!(home.host().admit(now, owner, id, "Phone").unwrap_err().code(), "join/gone");
}

/// Nobody but the admin that brought a code hears how it stands, and nobody
/// hears that there is one.
#[test]
fn the_state_of_a_code_is_for_the_one_that_brought_it() {
    let mut home = Home::with_admins(&["Admin", "Other"]);
    let plain = home.member("Tablet");
    let (_, shown) = home.new_device("Phone", None);
    home.carry(1, &link(&shown)).unwrap();
    let (host, number) = home.devices[1].member.carried_number().unwrap();
    let mut state = |from: usize, number| {
        let now = home.now;
        home.devices[from].member.asks_for_code(now, host, number);
        home.devices[from].carried();
        home.wait(60_000);
        home.devices[from].carried()
    };
    assert_eq!(state(1, number), [asks("Phone")]);
    let none = state(2, Id([9; 16]));
    assert_eq!(none, [Carried::NotTaken(NotTaken::Lost)]);
    assert_eq!(state(2, number), none, "the same as of a code that never was");
    assert_eq!(state(plain, number), [Carried::NotTaken(NotTaken::NotAllowed)]);
}

/// Wrong digits are said to the admin while the right device may come still, and
/// the admin may give other ones.
#[test]
fn wrong_digits_make_room_for_other_ones() {
    let mut home = Home::with_admins(&["Admin", "Other"]);
    let (new, shown) = home.new_device("Phone", None);
    home.carry(1, &Came::Digits(&wrong(&shown.digits))).unwrap();
    home.wait(LOOKS);
    assert_eq!(home.heard(1).last(), Some(&WRONG));
    home.carry(2, &Came::Digits(&shown.digits)).unwrap();
    assert_eq!(home.heard(2).last(), Some(&Carried::NotTaken(NotTaken::Busy)), "not for another admin");
    let now = home.now;
    let digits = home.devices[new].member.show_digits(now).unwrap();
    home.carry(1, &Came::Digits(&digits)).unwrap();
    assert_eq!(home.asked().0, home.devices[new].id());
    assert_eq!(home.heard(1).last(), Some(&asks("Phone")));
}

/// Two devices join, and the wrong one answers first.
#[test]
fn the_right_device_comes_after_a_wrong_one() {
    let mut home = Home::with_admins(&["Admin"]);
    home.new_device("Other", None);
    let (new, shown) = home.new_device("Phone", None);
    home.carry(1, &Came::Digits(&shown.digits)).unwrap();
    assert_eq!(home.asked().0, home.devices[new].id());
    assert_eq!(home.heard(1).last(), Some(&asks("Phone")));
}

/// Digits over an admin are digits like any other: one try for each time that
/// the person of the new device shows some.
#[test]
fn an_admin_gets_no_more_tries_with_digits() {
    let mut home = Home::with_admins(&["Admin"]);
    let (_, shown) = home.new_device("Phone", None);
    home.count_windows();
    home.carry(1, &Came::Digits(&wrong(&shown.digits))).unwrap();
    home.wait(LOOKS);
    assert_eq!(home.heard(1).last(), Some(&Carried::Stands(Stands::Open { wrong: true })));
    // The right ones come too late, and the same ones once more.
    for _ in 0..2 {
        home.carry(1, &Came::Digits(&shown.digits)).unwrap();
        home.wait(LIVES + 11_000);
        assert_eq!(home.devices[1].carried().last(), Some(&Carried::Stands(Stands::Closed(Why::Late))));
    }
    let steps = home.devices[HOST].steps();
    assert!(!steps.iter().any(|s| matches!(s, Step::Asks { .. })), "{steps:?}");
    assert_eq!(home.windows.take().unwrap().len(), 1, "only a person opens another window");
}

/// Whatever the host met at the addresses in a code, the admin hears nothing of
/// it before the time of the code is up, and then the same.
#[test]
fn an_admin_learns_nothing_of_the_addresses_it_names() {
    let mut heard = Vec::new();
    for what in ["nobody", "a device of the group", "another new device", "its digits do not fit", "it is gone"] {
        let mut home = Home::with_admins(&["Admin", "Other"]);
        let (new, shown) = home.new_device("Phone", None);
        home.run();
        let line = match what {
            "it is gone" => {
                home.part(new, true);
                shown.link.to_string()
            }
            _ => {
                let at = match what {
                    "nobody" => 99,
                    "a device of the group" => 2,
                    "another new device" => home.new_device("Watch", None).0,
                    _ => {
                        let now = home.now;
                        home.devices[new].member.show_digits(now).unwrap();
                        home.new_device("Watch", None).0
                    }
                };
                leads_to(&shown.link, at)
            }
        };
        let (begun, mut all) = (home.now, Vec::new());
        home.carry(1, &Came::Link(&line)).unwrap();
        for _ in 0..70 {
            home.wait(5_000);
            all.extend(home.devices[1].carried().into_iter().map(|c| ((home.now - begun) / 5_000, c)));
        }
        let (at, last) = all.last().unwrap().clone();
        assert_eq!(last, Carried::Stands(Stands::Closed(Why::Late)), "{what}: {all:?}");
        assert!(at * 5_000 >= LIVES, "{what}: {all:?}");
        heard.push(all);
    }
    assert!(heard.windows(2).all(|w| w[0] == w[1]), "{heard:?}");
}

/// The host does not go to itself for an admin.
#[test]
fn addresses_that_an_admin_names_are_told_apart() {
    let mut home = Home::with_admins(&["Admin"]);
    let (new, shown) = home.new_device("Phone", None);
    home.part(new, true);
    home.carry(1, &link(&shown)).unwrap();
    let id = home.devices[HOST].id();
    assert!(matches!(home.net.door(id), Some(Door::Named(addrs)) if addrs.len() == 1));
    let now = home.now;
    home.host().take_code(now, CODE_S, link(&shown)).unwrap();
    assert!(matches!(home.net.door(id), Some(Door::To(_))));
}

/// The host is away: the code waits on the admin for as long as it lives.
#[test]
fn a_code_waits_for_the_host() {
    let mut home = Home::with_admins(&["Admin"]);
    let (new, shown) = home.new_device("Phone", None);
    home.part(1, true);
    home.carry(1, &link(&shown)).unwrap();
    home.wait(60_000);
    assert_eq!(home.devices[1].carried(), [Carried::Waits]);
    home.part(1, false);
    home.wait(5_000);
    assert_eq!(home.asked().0, home.devices[new].id());
    home.refuse();
    home.wait(20_000);
    home.devices[1].carried();

    home.part(1, true);
    home.run();
    home.carry(1, &link(&shown)).unwrap();
    home.wait(LIVES + 1_000);
    assert_eq!(home.devices[1].carried(), [Carried::Waits, Carried::NotTaken(NotTaken::Away)]);
    home.part(1, false);
    home.wait(60_000);
    assert_eq!(home.devices[HOST].steps(), [], "a code that is over goes nowhere");
}

/// The person closes the screen: a code that did not go out is gone, and of one
/// that did the end shows at the next look.
#[test]
fn a_closed_screen_asks_nothing() {
    let mut home = Home::with_admins(&["Admin"]);
    let (new, shown) = home.new_device("Phone", None);
    let look = |home: &mut Home, on| {
        let now = home.now;
        let seen = home.devices[1].member.watch_carried(now, on).unwrap();
        home.run();
        seen
    };
    home.part(1, true);
    home.carry(1, &link(&shown)).unwrap();
    assert_eq!(look(&mut home, false), None);
    home.part(1, false);
    home.wait(30_000);
    assert_eq!((home.devices[HOST].steps(), look(&mut home, true)), (vec![], None));

    home.carry(1, &link(&shown)).unwrap();
    home.heard(1);
    assert_eq!(look(&mut home, false), Some(asks("Phone")));
    let (id, _) = home.asked();
    home.admit(id, "Phone");
    home.wait(60_000);
    assert_eq!(home.devices[1].carried(), [], "nobody looks");
    assert_eq!(look(&mut home, true), Some(asks("Phone")));
    assert_eq!(home.heard(1), [is_in("Phone", home.devices[new].id())]);
    assert_eq!((look(&mut home, false), look(&mut home, true)), (None, None), "they saw it");
}

/// Nobody answers the person's question on the host: the new device hears no in
/// the end, and the admin that the time is up.
#[test]
fn a_question_nobody_answers_is_over() {
    let mut home = Home::with_admins(&["Admin"]);
    let (new, shown) = home.new_device("Phone", None);
    home.carry(1, &link(&shown)).unwrap();
    home.asked();
    home.wait(LIVES - 10_000);
    assert_eq!(home.devices[1].carried().last(), Some(&asks("Phone")));
    home.wait(30_000);
    assert_eq!(home.devices[1].carried(), [Carried::Stands(Stands::Closed(Why::Late))]);
    assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Refused]);
    assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Late)]);
}

/// Every message of it is lost once, and then every one comes twice: the code is
/// taken once, or the admin hears that it was not.
#[test]
fn a_lost_message_loses_nothing_else() {
    for lost in 0..12 {
        for twice in [false, true] {
            let mut home = Home::with_admins(&["Admin"]);
            let (new, shown) = home.new_device("Phone", None);
            home.run();
            let (host, admin) = (home.devices[HOST].id(), home.devices[1].id());
            home.net.hold();
            home.carry(1, &link(&shown)).unwrap();
            let (until, mut seen) = (home.now + 60_000, 0);
            while home.now < until {
                let due = home.run();
                let flying = home.net.take_held();
                let moves = !flying.is_empty();
                for m in flying {
                    let ours = [(host, admin), (admin, host)].contains(&(m.from, m.to));
                    seen += usize::from(ours);
                    if ours && seen == lost + 1 {
                        if twice {
                            home.net.deliver(&m);
                            home.net.deliver(&m);
                        }
                        continue;
                    }
                    home.net.deliver(&m);
                }
                if !moves {
                    home.now = due.unwrap_or(until).clamp(home.now + 1, until);
                }
            }
            home.net.release(true);
            home.run();
            let (steps, carried) = (home.devices[HOST].steps(), home.devices[1].carried());
            let asked = steps.iter().filter(|s| matches!(s, Step::Asks { .. })).count();
            match carried.last() {
                Some(c) if *c == asks("Phone") => assert_eq!(asked, 1, "{lost} {twice}: {steps:?}"),
                Some(Carried::NotTaken(NotTaken::Lost)) => assert_eq!(asked, 0, "{lost} {twice}: {steps:?}"),
                _ => panic!("{lost} {twice}: {carried:?}\n{}", home.said()),
            }
            assert!(home.devices[new].steps().len() <= 1);
        }
    }
}

/// The question how the code stands may come before the code: "no such code" is
/// final only when the host would not begin the code any more.
#[test]
fn a_question_before_the_code_ends_nothing() {
    for comes in [true, false] {
        let mut home = Home::with_admins(&["Admin"]);
        let (_, shown) = home.new_device("Phone", None);
        home.run();
        home.net.hold();
        let now = home.now;
        home.devices[1].member.carry(now, &link(&shown), None).unwrap();
        home.devices[1].drive(now);
        let code = home.on_the_way(1, HOST);
        assert_eq!(code.len(), 2, "the code goes once: the packet that begins a transfer, and the code");
        home.net.release(true);
        home.wait(COMMAND_MS - 5_000);
        assert_eq!(home.devices[1].carried().last(), Some(&Carried::Goes), "{}", home.said());
        if comes {
            code.iter().for_each(|m| home.net.deliver(m));
            home.wait(11_000);
            home.asked();
            assert_eq!(home.devices[1].carried().last(), Some(&asks("Phone")));
        } else {
            home.wait(25_000);
            assert_eq!(home.devices[1].carried(), [Carried::NotTaken(NotTaken::Lost)]);
            // What comes now is too late.
            code.iter().for_each(|m| home.net.deliver(m));
            home.wait(11_000);
            assert_eq!(home.devices[HOST].steps(), []);
        }
    }
}

/// After a restart the host knows no code of before, and lets nobody in by it.
#[test]
fn a_restart_of_the_host_forgets_the_code() {
    let mut home = Home::with_admins(&["Admin"]);
    let (_, shown) = home.new_device("Phone", None);
    home.carry(1, &link(&shown)).unwrap();
    home.asked();
    home.heard(1);
    home.restart(HOST, "host");
    home.wait(30_000);
    assert_eq!(home.devices[1].carried(), [Carried::Forgotten], "{}", home.said());
    assert_eq!(home.host().devices().len(), 1);
    // The person begins again, with a code that the new device shows still.
    let (_, shown) = home.new_device("Watch", None);
    home.carry(1, &link(&shown)).unwrap();
    home.wait(5_000);
    home.asked();
}

/// After a restart the admin knows nothing of the code, and the host goes on.
#[test]
fn a_restart_of_the_admin_leaves_the_question() {
    let mut home = Home::with_admins(&["Admin"]);
    let (new, shown) = home.new_device("Phone", None);
    home.carry(1, &link(&shown)).unwrap();
    let (id, _) = home.asked();
    home.restart(1, "Admin");
    home.wait(10_000);
    let now = home.now;
    assert_eq!(home.devices[1].member.watch_carried(now, true).unwrap(), None);
    home.admit(id, "Phone");
    home.is_in(new);
}

/// What is no code of a new device stays on the admin.
#[test]
fn an_admin_gives_away_nothing_but_codes_of_new_devices() {
    let mut home = Home::with_admins(&["Admin"]);
    let (_, shown) = home.new_device("Watch", None);
    let Ok(Link::Joiner { code, .. }) = Link::read(&shown.link) else { panic!() };
    let watch = Link::Joiner { code, addrs: Vec::new() }.text();
    let now = home.now;
    let own = home.host().make_code(now, CODE_S, vec![([127, 0, 0, 1], 0).into()]).unwrap();
    home.run();
    let sent = home.net.sent();
    for (came, code) in [
        (Came::Link(&own), "join/group_code"),
        (Came::Link(&watch), "join/watch_main"),
        (Came::Link("https://example.org"), "join/not_code"),
        (Came::Digits("one"), "join/digits"),
    ] {
        assert_eq!(home.carry(1, &came).unwrap_err().code(), code);
    }
    assert_eq!(home.net.sent(), sent);
    // The host reads it again.
    let now = home.now;
    home.host().stop_joining(now).unwrap();
    for text in ["cbb://joiner?AA", "1", "one", &own, &watch] {
        assert_eq!(home.gives(1, text), Carried::NotTaken(NotTaken::NotCode), "{text}");
    }
}

/// No record and no line of the log has the code, on none of the three.
#[test]
fn a_code_is_written_nowhere() {
    let mut home = Home::with_admins(&["Admin"]);
    let (_, shown) = home.new_device("Phone", None);
    home.net.hold();
    let now = home.now;
    home.devices[1].member.carry(now, &link(&shown), None).unwrap();
    let text = shown.link.strip_prefix("cbb://joiner?").unwrap();
    let has = |bytes: &[u8]| bytes.windows(24).any(|w| w == &text.as_bytes()[8..32]);
    loop {
        home.run();
        let flying = home.net.take_held();
        if flying.is_empty() {
            break;
        }
        for m in flying {
            assert!(!has(&m.bytes), "it is on the network");
            home.net.deliver(&m);
        }
    }
    home.net.release(true);
    let (id, _) = home.asked();
    home.admit(id, "Phone");
    for d in &home.devices {
        let kept = d.records.clone().load().unwrap();
        assert!(!kept.iter().any(|(_, r)| has(r)));
    }
    assert!(!home.said().contains(text));
    let code = Code::of(&link(&shown)).unwrap();
    assert!(!format!("{code:?} {:?}", Event::Carried(OPEN)).contains(&text[8..32]));
}
