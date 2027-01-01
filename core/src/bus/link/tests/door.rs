// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The door of a joining (docs/bus-joining.md).

use super::*;

/// The other end of a connection it made is at the door.
fn comes(l: &mut Links, now: u64, tag: u8) -> Option<Conn> {
    let c = l.accepted(ip(tag)).unwrap();
    l.opened(now, c, [tag; 32], exported([tag; 32]), Way::Door).then_some(c)
}

/// The one place this device goes to now.
fn visited(l: &mut Links, now: u64) -> Option<(Conn, Vec<SocketAddr>)> {
    l.tick(now);
    match &acts(l)[..] {
        [] => None,
        [Act::Dial(c, addrs, Way::Door)] => Some((*c, addrs.clone())),
        all => panic!("{all:?}"),
    }
}

fn is_there(l: &mut Links, now: u64, c: Conn, tag: u8) {
    assert!(l.opened(now, c, [tag; 32], exported([tag; 32]), Way::Door));
}

fn guests(l: &Links) -> Vec<(Conn, bool)> {
    l.guests().iter().map(|g| (conn(&g.address).unwrap(), g.visited)).collect()
}

/// Nobody comes to a door that is not open, whoever opened a connection for
/// it, and those who came leave with the code.
#[test]
fn the_door_is_closed_without_a_code() {
    for door in [Door::Closed, Door::Search, Door::To(place(2))] {
        let mut l = device();
        l.set_door(0, door);
        assert_eq!(comes(&mut l, 0, 1), None);
        assert_eq!(l.links.len(), 0);
    }
    let mut l = device();
    l.set_door(0, Door::Open);
    let c = comes(&mut l, 0, 1).unwrap();
    l.came(1, c, &frame(b"word"));
    assert_eq!(guests(&l), [(c, false)]);
    l.set_door(2, Door::Closed);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Door)]);
    assert_eq!((received(&mut l), guests(&l)), (vec![], vec![]), "what it said is gone with it");
    assert_eq!(comes(&mut l, 3, 1), None);
    // A new code is a new door.
    l.set_door(4, Door::Open);
    assert!(comes(&mut l, 4, 1).is_some());
}

/// A guest hears only what is said to it, and only for a while; it says
/// little.
#[test]
fn a_guest_is_no_device_of_the_group() {
    let mut l = device();
    l.set_door(0, Door::Open);
    let c = comes(&mut l, 0, 1).unwrap();
    l.send(0, To::All, &announcement(A)).unwrap();
    assert!(l.send(0, To::Device(B, None), b"packet").is_err() || acts(&mut l).is_empty());
    assert_eq!((acts(&mut l), l.reached()), (vec![], vec![]));
    l.send(0, To::Reply(address(c).unwrap()), b"word").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(c, frame(b"word"))]);
    l.tick(STRANGER_MS);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Stranger)]);

    let c = comes(&mut l, STRANGER_MS, 1).unwrap();
    for _ in 0..MAX_STRANGE_MESSAGES {
        l.came(STRANGER_MS, c, &frame(b"word"));
    }
    assert_eq!((received(&mut l).len(), acts(&mut l)), (MAX_STRANGE_MESSAGES, vec![]));
    l.came(STRANGER_MS, c, &frame(b"word"));
    assert!(matches!(acts(&mut l)[..], [Act::Close(..)]));

    let c = comes(&mut l, STRANGER_MS, 1).unwrap();
    l.came(STRANGER_MS, c, &frame(&vec![1; MAX_STRANGE_MESSAGE + 1]));
    assert!(matches!(acts(&mut l)[..], [Act::Close(..)]));
}

/// The guest that the bus named is a device like any other: the door closes
/// behind it.
#[test]
fn a_named_guest_stays() {
    let mut l = device();
    l.set_door(0, Door::Open);
    let (c, other) = (comes(&mut l, 0, 1).unwrap(), comes(&mut l, 0, 2).unwrap());
    l.send(0, To::All, &announcement(A)).unwrap();
    assert!(whose(&mut l, 1, c, B, true));
    assert_eq!(guests(&l), [(other, false)]);
    assert_eq!(l.reached(), path(B, true));
    assert_eq!(acts(&mut l), [], "its session is there already");
    l.send(1, To::Device(B, None), b"packet").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(c, frame(b"packet"))]);
    l.set_door(2, Door::Closed);
    assert_eq!(acts(&mut l), [Act::Close(other, Why::Door)]);
    // The person thinks longer than a stranger may stay.
    for at in (0..MAX_VISIT_MS * 20).step_by(5_000) {
        l.came(at, c, &frame(b""));
        l.tick(at);
    }
    assert_eq!(l.reached(), path(B, true));
    l.end(200_000, B);
    assert!(acts(&mut l).contains(&Act::Close(c, Why::Removed)));
}

/// The digits do not say whose they are: the host goes to one new device after
/// the other, and back to the one the bus named.
#[test]
fn the_host_looks_for_the_device_of_the_digits() {
    let mut l = device();
    assert!(l.found_new(0, "x", place(2)) && l.found_new(0, "y", place(3)));
    let t = GATHER_MS;
    assert_eq!(visited(&mut l, t), None, "nobody typed digits");
    l.set_door(t + 1, Door::Search);
    let (x, at) = visited(&mut l, t + 1).unwrap();
    assert_eq!((at, visited(&mut l, t + 1)), (place(2), None), "one at a time");
    assert!(l.searches());
    is_there(&mut l, t + 2, x, 1);
    assert_eq!((guests(&l), visited(&mut l, t + 2)), (vec![(x, true)], None));
    l.dismiss(t + 3, &address(x).unwrap());
    assert_eq!(l.act(), Some(Act::Close(x, Why::Door)));
    let (y, at) = visited(&mut l, t + 3).unwrap();
    assert_eq!(at, place(3));
    is_there(&mut l, t + 4, y, 2);
    whose(&mut l, t + 4, y, B, true);
    l.closed(t + 5, y);
    // Somebody else announces itself meanwhile.
    assert!(l.found_new(t + 5, "z", place(4)));
    assert_eq!(visited(&mut l, t + 5), None);
    let (y, at) = visited(&mut l, t + 5 + AGAIN_MS).unwrap();
    assert_eq!(at, place(3), "it was there");
    assert!(l.searches(), "z had no turn");
    l.closed(t + 2_000, y);
    // Other digits may be of the device the first ones were not of.
    l.set_door(t + 2_000, Door::Closed);
    l.set_door(t + 2_000, Door::Search);
    assert_eq!(visited(&mut l, t + 2_000).unwrap().1, place(2));
}

/// The network tells two hosts of the same new devices in another order, and with
/// another address later. Both go to the same one first: else each would use up
/// the digits that the other one was given.
#[test]
fn every_host_begins_at_the_same_device() {
    let first = |found: &[(u64, &str, u8)], door: u64| {
        let mut l = device();
        let mut found = found.iter().peekable();
        for at in 0..10_000 {
            while let Some((_, name, last)) = found.next_if(|(when, ..)| *when == at) {
                assert!(l.found_new(at, name, place(*last)));
            }
            if at == door {
                l.set_door(at, Door::Search);
            }
            if let Some((_, addrs)) = visited(&mut l, at) {
                return (at, addrs);
            }
        }
        panic!("it went nowhere");
    };
    let begins = 500 + GATHER_MS;
    assert_eq!(first(&[(500, "a", 2), (510, "b", 3)], 520), (begins + 10, place(2)));
    assert_eq!(first(&[(500, "b", 3), (900, "a", 2)], 510), (begins + 10, place(2)));
    assert_eq!(first(&[(500, "a", 2), (501, "b", 3), (900, "a", 4)], 510), (begins + 1, place(4)));
    // Nobody waits for those that were there before.
    assert_eq!(first(&[(0, "b", 3), (1, "a", 2)], 2_000), (2_000, place(2)));
    // Nor when the first comes while the person waits.
    assert_eq!(first(&[(5_000, "b", 3)], 1_000), (5_000, place(3)));
}

/// A new device had its turn once its digits did not fit, or once it did not
/// answer: the person is not kept waiting for one that is gone.
#[test]
fn every_new_device_has_its_turn() {
    let mut l = device();
    let t = GATHER_MS;
    assert!(l.found_new(0, "x", place(2)) && l.found_new(0, "y", place(3)));
    assert!(!l.searches(), "nobody typed digits");
    l.set_door(t + 1, Door::Search);
    let (x, _) = visited(&mut l, t + 1).unwrap();
    is_there(&mut l, t + 2, x, 1);
    l.dismiss(t + 3, &address(x).unwrap());
    acts(&mut l);
    assert!(l.searches());
    let (y, _) = visited(&mut l, t + 3).unwrap();
    assert!(l.searches());
    l.closed(t + 4, y);
    assert!(!l.searches());
}

/// The device of the last joining is in the group, over the same connection;
/// the host goes to the next one.
#[test]
fn who_was_let_in_keeps_nobody_out() {
    let mut l = device();
    l.set_door(0, Door::To(place(2)));
    let (x, _) = visited(&mut l, 0).unwrap();
    is_there(&mut l, 1, x, 1);
    whose(&mut l, 1, x, B, true);
    l.set_door(2, Door::Closed);
    l.set_door(2, Door::To(place(3)));
    let (y, at) = visited(&mut l, 2).unwrap();
    assert_eq!(at, place(3));
    is_there(&mut l, 3, y, 2);
    assert_eq!(guests(&l), [(y, true)]);
    whose(&mut l, 3, y, C, true);
    assert_eq!(visited(&mut l, 4), None, "one at a time, also when it has a name");
}

/// Where the code leads the device goes again and again, and ever more rarely.
#[test]
fn a_named_place_is_visited_until_somebody_answers() {
    let mut l = device();
    l.set_door(0, Door::To(place(2)));
    let (mut now, mut pauses) = (0, Vec::new());
    for _ in 0..6 {
        let (c, at) = visited(&mut l, now).unwrap();
        assert_eq!(at, place(2));
        l.closed(now, c);
        let next = l.tick(now).unwrap();
        pauses.push((next - now) / 1_000);
        now = next;
    }
    assert_eq!(pauses, [1, 2, 4, 8, 8, 8]);
    let (c, _) = visited(&mut l, now).unwrap();
    assert!(!l.opened(now, c, [1; 32], exported([1; 32]), Way::Group), "a device of a group answers");
    l.set_door(now, Door::Closed);
    assert_eq!(visited(&mut l, now + 60_000), None);
}

/// Another computer answers at the first address of the new device.
#[test]
fn every_address_of_a_new_device_has_its_turn() {
    let mut l = device();
    let all = addrs(&[2, 3]);
    l.set_door(0, Door::To(all.clone()));
    let (c, to) = visited(&mut l, 0).unwrap();
    assert_eq!(to, all);
    l.answered(c, to[0]);
    l.closed(0, c);
    let (c, to) = visited(&mut l, AGAIN_MS).unwrap();
    assert_eq!(to, [all[1], all[0]]);
    l.answered(c, to[0]);
    is_there(&mut l, AGAIN_MS, c, 1);
    assert_eq!(guests(&l), [(c, true)]);

    // The one the host looks for has had no turn before all of its addresses had.
    let mut l = device();
    assert!(l.found_new(0, "x", all.clone()));
    l.set_door(GATHER_MS, Door::Search);
    for (now, waits) in [(GATHER_MS, true), (GATHER_MS + AGAIN_MS, false)] {
        let (c, to) = visited(&mut l, now).unwrap();
        l.answered(c, to[0]);
        l.closed(now, c);
        assert_eq!(l.searches(), waits);
    }
}

/// The network may be full of devices that say they are new.
#[test]
fn new_devices_are_few() {
    let mut l = device();
    for i in 0..MAX_FOUND {
        assert!(l.found_new(0, &alloc::format!("{i}"), place(2)));
    }
    assert!(!l.found_new(0, "more", place(2)));
    assert!(l.found_new(0, "1", place(3)));
    l.lost("1");
    assert!(l.found_new(0, "more", place(2)));
}

/// A connection that the app carries to a new device without an address: this device
/// dials it only while a person lets one in, and it makes no second one itself.
#[test]
fn the_app_carries_a_connection_to_the_door() {
    for door in [Door::Closed, Door::Open, Door::Search] {
        let mut l = device();
        l.set_door(0, door);
        assert_eq!(l.carried(Some(Way::Door)), None);
    }
    let mut l = device();
    l.set_door(0, Door::To(Vec::new()));
    assert_eq!(visited(&mut l, 0), None, "there is no address to go to");
    let c = l.carried(Some(Way::Door)).unwrap();
    is_there(&mut l, 1, c, 1);
    assert_eq!(guests(&l), [(c, true)]);
    l.closed(2, c);
    assert_eq!(visited(&mut l, 200_000), None);
    let c = l.carried(Some(Way::Door)).unwrap();
    is_there(&mut l, 200_001, c, 2);
    l.set_door(200_002, Door::Closed);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Door)]);

    // The other end is a new device.
    let mut l = device();
    let c = l.carried(None).unwrap();
    assert!(!l.opened(0, c, [3; 32], exported([3; 32]), Way::Door), "nobody waits there");
    l.set_door(1, Door::Open);
    let c = l.carried(None).unwrap();
    is_there(&mut l, 1, c, 3);
    assert_eq!(guests(&l), [(c, false)]);
}
