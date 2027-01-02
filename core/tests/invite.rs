// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device joins from another network, over the server of the group
//! (docs/bus-joining.md, "From another network"), on the real bus and a server
//! in memory.

#[allow(dead_code, reason = "the tests of joining.rs use the rest of it")]
mod far;

use cbb_core::bus::error::Error;
use cbb_core::bus::joining::{INVITE_MAX_S, INVITE_S, Invite, Link, Over, Step};
use cbb_core::bus::mail::{Fails, Office};
use cbb_core::bus::memory::{Memory, Plan, Room};
use cbb_core::mailbox::address::Address;
use cpb::device::names::KeyLocation;
use far::home::{HOST, time};
use far::{SECOND, World};
use zeroize::Zeroizing;

const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;

fn world() -> World<'static> {
    at(Office::default())
}

/// Devices whose memory lives as long as the test.
fn at(office: Office) -> World<'static> {
    let plan = Plan::new(Room::group(16), KeyLocation::InLibrary).unwrap();
    World::at(office, Box::new(move || Box::leak(Box::new(Memory::new(plan).unwrap()))))
}

#[test]
fn a_device_joins_from_another_network() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    assert!(line.starts_with("cbb://join#") && line.len() < 1024, "{}", line.len());
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    assert_eq!(id, w.devices[new].id());
    assert_eq!(w.devices[new].steps(), [Step::Waits]);
    assert_eq!(w.doors(), 1, "the person did not decide yet");
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
    assert_eq!(w.doors(), 0);
    // Its mailbox is in the settings that the owner signed once, with the device.
    let settings = w.host().settings().clone();
    assert!(settings.cards.iter().any(|(d, _)| *d == id), "{}", w.said());
}

/// Its own server lies in the invitation with its path.
#[test]
fn a_device_joins_over_the_server_of_the_person() {
    let link = "cbb://server?addr=server.example.org:8765&path=0123456789abcdefghijklmnopqrstuvwxyz";
    let Ok(server) = Address::from_link(link) else { panic!("no such link") };
    let mut w = at(Office::at(server.clone()));
    let line = w.invite(INVITE_S);
    let Ok(Link::Invite(i)) = Link::read(&line) else { panic!("no invitation") };
    assert_eq!(i.server, server);
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
    // The log says nothing of what opens the server or the group.
    let said = w.said();
    assert!(!said.contains("0123456789abcdef"), "the log has the path of the server");
    assert!(!said.contains("cbb://"), "the log has a link");
    assert!(!said.contains(&line["cbb://join#".len()..][..20]), "the log has the invitation");
}

/// The host hears the new device whenever it comes back to the server, as long as
/// the invitation is good.
#[test]
fn an_invitation_waits_for_a_host_that_sleeps() {
    let mut w = world();
    let line = w.invite(INVITE_MAX_S);
    w.connects(HOST, false);
    let new = w.joins(&line).unwrap();
    w.wait(20 * HOUR);
    assert_eq!(w.devices[new].steps(), []);
    let name = w.door().unwrap();
    let (put, _) = w.office.put();
    assert!(put < 40, "it says the same {put} times in 20 hours");
    assert!((1..=4).contains(&w.office.lie(name)), "{} units lie there", w.office.lie(name));
    w.connects(HOST, true);
    w.wait(5 * SECOND);
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
}

/// A phone is away from the screen while the person decides.
#[test]
fn a_new_device_may_sleep_while_it_waits() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    w.connects(new, false);
    w.wait(30 * MINUTE);
    w.admit(id);
    w.wait(30 * MINUTE);
    assert_eq!(w.devices[new].steps(), [Step::Waits]);
    w.connects(new, true);
    w.wait(5 * SECOND);
    w.is_in(new);
}

#[test]
fn a_refused_device_hears_it_and_the_door_closes() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    let new = w.joins(&line).unwrap();
    w.run();
    w.asks();
    let now = w.now;
    w.host().refuse(now).unwrap();
    w.run();
    assert_eq!(w.devices[new].steps(), [Step::Waits, Step::Refused], "{}", w.said());
    assert_eq!(w.doors(), 0);
    // The invitation is over whole: the one it was for needs another.
    let right = w.joins(&line).unwrap();
    w.wait(SECOND);
    assert_eq!(w.devices[right].steps(), [Step::Over(Over::Closed)]);
    assert_eq!(w.devices[HOST].steps(), []);
}

/// Whoever comes second learns that somebody else has it.
#[test]
fn an_invitation_serves_one_device() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    let first = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    let second = w.joins(&line).unwrap();
    w.run();
    assert_eq!(w.devices[second].steps(), [Step::Over(Over::Used)], "{}", w.said());
    assert_eq!(w.devices[HOST].steps(), []);
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(first);
}

/// The owner signs something else while an invitation waits, and the owner key changes
/// with it: the invitation is as good as before.
#[test]
fn an_invitation_outlives_another_change_of_the_group() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    let first = w.joins(&line).unwrap();
    w.run();
    let gone = w.asks();
    w.admit(gone);
    w.wait(5 * SECOND);
    w.is_in(first);
    let line = w.invite(INVITE_S);
    let (now, owner) = (w.now, w.owner());
    w.host().set_alone(now, owner, true).unwrap();
    w.wait(5 * SECOND);
    let (now, owner) = (w.now, w.owner());
    w.host().remove(now, owner, &[gone]).unwrap();
    w.wait(5 * SECOND);
    let _ = w.devices[HOST].steps();
    let new = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);
    assert_eq!(w.doors(), 0);
}

/// Two come at the same moment: one of them asks, the other one hears why not.
#[test]
fn two_that_come_at_once_are_told_apart() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    w.connects(HOST, false);
    let (a, b) = (w.joins(&line).unwrap(), w.joins(&line).unwrap());
    w.run();
    w.connects(HOST, true);
    w.wait(MINUTE);
    let id = w.asks();
    let (first, second) = if w.devices[a].id() == id { (a, b) } else { (b, a) };
    assert_eq!(w.devices[second].steps(), [Step::Over(Over::Used)], "{}", w.said());
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(first);
}

#[test]
fn an_invitation_ends_with_its_time() {
    let mut w = world();
    let line = w.invite(60);
    w.wait(61 * SECOND);
    assert_eq!(w.devices[HOST].steps(), [Step::Over(Over::Late)]);
    assert_eq!(w.doors(), 0);
    // The clock of the new device may be a little behind: the server says it.
    let new = w.joins(&line).unwrap();
    w.wait(SECOND);
    assert_eq!(w.devices[new].steps(), [Step::Over(Over::Closed)]);
    w.wait(HOUR);
    let late = w.joins(&line).unwrap_err();
    assert!(matches!(late, Error::Rule { code: "join/invite_late", .. }), "{late}");
}

/// A server that nobody reaches is no closed door.
#[test]
fn a_new_device_waits_for_a_server_that_does_not_answer() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    w.office.up(false);
    let new = w.joins(&line).unwrap();
    w.wait(30 * MINUTE);
    assert_eq!(w.devices[new].steps(), []);
    w.office.up(true);
    w.wait(5 * SECOND);
    let id = w.asks();
    w.admit(id);
    w.wait(5 * SECOND);
    w.is_in(new);

    // Nor does it wait for longer than the invitation is good.
    let line = w.invite(INVITE_S);
    w.office.up(false);
    let new = w.joins(&line).unwrap();
    w.wait(2 * HOUR);
    assert_eq!(w.devices[new].steps(), [Step::Over(Over::Late)]);
}

#[test]
fn the_person_ends_an_invitation() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    let new = w.joins(&line).unwrap();
    w.run();
    w.asks();
    let now = w.now;
    w.host().stop_joining(now).unwrap();
    w.wait(20 * SECOND);
    assert_eq!(w.devices[new].steps(), [Step::Waits, Step::Refused]);
    assert_eq!(w.doors(), 0);
    // So does another one.
    let first = w.invite(INVITE_S);
    let new = w.joins(&first).unwrap();
    w.connects(new, false);
    w.invite(INVITE_S);
    w.connects(new, true);
    w.wait(20 * SECOND);
    assert_eq!(w.devices[new].steps(), [Step::Over(Over::Closed)]);
}

/// The code does not outlive a restart: the door closes as soon as the host is
/// back, and the new device hears it.
#[test]
fn a_restart_of_the_host_ends_the_invitation() {
    for asked in [false, true] {
        let mut w = world();
        let line = w.invite(INVITE_S);
        let mut new = None;
        if asked {
            new = Some(w.joins(&line).unwrap());
            w.run();
            w.asks();
        }
        w.restart(HOST);
        w.run();
        assert_eq!(w.doors(), 0);
        let new = new.unwrap_or_else(|| w.joins(&line).unwrap());
        w.wait(MINUTE);
        assert_eq!(w.devices[new].steps().last(), Some(&Step::Over(Over::Closed)), "asked {asked}: {}", w.said());
        assert_eq!(w.devices[HOST].steps(), []);
    }
}

/// Without the internet nobody invites, and turning it off ends what goes on.
#[test]
fn an_invitation_needs_the_internet() {
    let mut w = world();
    w.invite(INVITE_S);
    let now = w.now;
    w.host().internet(now, false).unwrap();
    w.run();
    assert_eq!(w.devices[HOST].steps(), [Step::Over(Over::Closed)]);
    let e = w.host().open_door(now).unwrap_err();
    assert!(matches!(e, Error::Rule { code: "away/off", .. }), "{e}");
    assert_eq!(w.doors(), 1, "nobody reaches the server to close it");
    w.host().internet(now, true).unwrap();
    w.run();
    assert_eq!(w.doors(), 0);
}

/// The group goes to another server: nobody meets at the one before.
#[test]
fn another_server_ends_the_invitation() {
    let mut w = world();
    w.invite(INVITE_S);
    let (now, owner) = (w.now, w.owner());
    let other = Address::typed("server.example.org:8765").unwrap();
    w.host().set_server(now, owner, other).unwrap();
    w.run();
    assert_eq!(w.devices[HOST].steps(), [Step::Over(Over::Closed)]);
}

/// Each thing that goes over the server is lost once, comes twice, or its answer is
/// lost: the device comes in all the same.
#[test]
fn whatever_is_lost_on_the_way() {
    let mut at = 0;
    loop {
        let mut most = 0;
        for how in [Fails::Lost, Fails::Unsaid, Fails::Twice] {
            let mut w = world();
            let line = w.invite(INVITE_S);
            let (before, _) = w.office.put();
            w.office.fails(before + at, how);
            let new = w.joins(&line).unwrap();
            w.wait(MINUTE);
            let id = w.asks();
            w.admit(id);
            w.wait(3 * MINUTE);
            assert!(w.devices[HOST].steps.last() == Some(&Step::In(id)), "{how:?} of {at}: {}", w.said());
            most = w.office.put().0 - before;
            w.is_in(new);
        }
        at += 1;
        if at >= most.min(40) {
            break;
        }
    }
}

/// An invitation says all that a device needs, in one form.
#[test]
fn an_invitation_reads_as_it_was_written() {
    let mut w = world();
    let line = w.invite(INVITE_S);
    let Ok(Link::Invite(i)) = Link::read(&format!(" {}\n", *line)) else { panic!("no invitation") };
    assert_eq!(*Link::Invite(i.clone()).text(), *line);
    assert_eq!(i.server, Address::project());
    for cut in ["cbb://join#".len(), line.len() - 1, 40] {
        assert!(Link::read(&line[..cut]).is_err(), "{cut}");
    }
    let wall = |ms| time(ms).wall.unwrap();
    assert!(Invite::read(&line, wall(HOUR)).is_ok());
    let code = |text: &str, ms| match Invite::read(text, wall(ms)) {
        Err(Error::Rule { code, .. }) => code,
        Err(e) => panic!("{e}"),
        Ok(_) => "read",
    };
    assert_eq!(code(&line, 2 * HOUR), "join/invite_late");
    assert_eq!(code("cbb://join#AQ", 0), "join/not_invite");
    let mut later = Zeroizing::new(line.to_string());
    later.replace_range("cbb://join#".len().."cbb://join#".len() + 2, "Ag");
    assert_eq!(code(&later, 0), "join/newer");
}

/// A host that is on a network too, a device that joined over the server, and one
/// that joined on that network, where it did not get to the server: the two never met. `sleeps`
/// is whether the first one was away while the second one joined.
fn two_that_never_met(sleeps: bool) -> (World<'static>, usize, usize) {
    let mut w = world();
    w.host_is_near();
    let line = w.invite(INVITE_S);
    let far = w.joins(&line).unwrap();
    w.run();
    let id = w.asks();
    w.admit(id);
    w.wait(10 * SECOND);
    w.is_in(far);
    w.sleeps(far, sleeps);
    let near = w.joins_near(false);
    w.sleeps(HOST, true);
    w.sleeps(far, false);
    (w, far, near)
}

/// The settings signed for its admission told a new device where the other one is.
/// So the two find each other as soon as it gets to the server, without the host.
#[test]
fn a_device_that_joined_at_home_reaches_one_it_never_met() {
    let (mut w, far, near) = two_that_never_met(false);
    w.wait(MINUTE);
    assert!(!w.meets(near, far) && !w.meets(far, near), "{}", w.said());
    w.connects(near, true);
    w.wait(SECOND);
    w.copied(near, far, "from the new one");
    w.copied(far, near, "to the new one");
}

/// A device uses the internet from the moment it joined, however it did. So two that
/// came in on the network of the host, one after the other, go on over the server when
/// they leave it, without the host and without a word of their person.
#[test]
fn devices_that_joined_at_home_go_on_over_the_internet() {
    let mut w = world();
    w.host_is_near();
    let one = w.joins_near(true);
    let first = w.devices[one].id();
    w.net.set(first, false);
    let two = w.joins_near(true);
    let second = w.devices[two].id();
    w.net.set(second, false);
    for d in [one, two] {
        assert!(w.devices[d].member.away().on() && w.devices[d].member.away().mailbox().is_some(), "{}", w.said());
    }
    w.sleeps(HOST, true);
    w.wait(MINUTE);
    w.copied(one, two, "from one");
    w.copied(two, one, "from two");
}

/// Who was away while a device joined does not know it. It hears of it from the
/// host alone, however long the two have been on the server.
#[test]
fn a_device_that_missed_an_admission_hears_of_it_from_the_host() {
    let (mut w, far, near) = two_that_never_met(true);
    w.connects(near, true);
    w.wait(10 * MINUTE);
    assert!(!w.meets(near, far) && !w.meets(far, near), "{}", w.said());
    w.sleeps(HOST, false);
    w.wait(5 * MINUTE);
    w.sleeps(HOST, true);
    w.copied(near, far, "from the new one");
    w.copied(far, near, "to the new one");
}

/// Two devices got to the server after the last change of the group only, on
/// networks of their own: the host knows where both are, and the others hear it
/// with what the owner signs next.
#[test]
fn two_that_came_to_the_server_later_wait_for_the_next_change() {
    let mut w = world();
    w.host_is_near();
    let one = w.joins_near(false);
    let first = w.devices[one].id();
    w.net.set(first, false);
    let two = w.joins_near(false);
    let second = w.devices[two].id();
    w.net.set(second, false);
    for d in [one, two] {
        w.connects(d, true);
    }
    w.wait(10 * MINUTE);
    assert!(w.meets(one, HOST) && w.meets(two, HOST), "{}", w.said());
    assert!(!w.meets(one, two) && !w.meets(two, one), "{}", w.said());
    let (now, owner) = (w.now, w.owner());
    w.host().set_admin(now, owner, second, true).unwrap();
    w.wait(5 * MINUTE);
    w.sleeps(HOST, true);
    w.copied(one, two, "from one");
    w.copied(two, one, "from two");
}

/// The new device is on the network of the host after all: it stays there.
#[test]
fn a_device_that_came_over_the_server_is_met_on_the_network() {
    let mut w = world();
    w.host_is_near();
    let line = w.invite(INVITE_S);
    let place = Box::new(w.net.join_new());
    let new = w.joins_over(&line, place).unwrap();
    w.run();
    let id = w.asks();
    w.admit(id);
    w.run();
    w.net.admitted(id);
    w.wait(10 * SECOND);
    w.is_in(new);
    assert!(w.host().devices()[0].near, "{}", w.said());
    assert_eq!(w.doors(), 0);
}
