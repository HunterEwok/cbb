// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

mod door;

use alloc::vec;
use core::net::Ipv4Addr;

use cpb::codec::MessageKind;

use super::*;
use crate::bus::recognition::{MARK, MARKS, Secret, return_key};

const A: DeviceId = DeviceId([1; 32]);
const B: DeviceId = DeviceId([2; 32]);
const C: DeviceId = DeviceId([3; 32]);

fn ip(last: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(192, 168, 0, last))
}

fn place(last: u8) -> Vec<SocketAddr> {
    vec![SocketAddr::new(ip(last), 8764)]
}

/// A message as the bus has it, for the kind it reads: the version, the kind
/// and what else.
fn message(kind: MessageKind, rest: &[u8]) -> Vec<u8> {
    [&[1, 0, kind.value()], rest].concat()
}

fn announcement(d: DeviceId) -> Vec<u8> {
    message(MessageKind::AnnouncementWithLine, &d.0)
}

fn acts(l: &mut Links) -> Vec<Act> {
    core::iter::from_fn(|| l.act()).collect()
}

fn frame(m: &[u8]) -> Vec<u8> {
    [&u32::try_from(m.len()).unwrap().to_be_bytes(), m].concat()
}

fn received(l: &mut Links) -> Vec<Vec<u8>> {
    core::iter::from_fn(|| l.receive(0)).map(|(_, m)| m).collect()
}

fn secret(n: u8) -> Secret {
    Secret::new([n; 32])
}

fn knows(current: Option<u8>, before: Option<u8>, own: Option<Secret>) -> Shared {
    let by = Shared::default();
    by.lock().know(current.map(secret).as_ref(), before.map(secret).as_ref(), own.as_ref());
    by
}

/// The rules of a device of the group.
fn device() -> Links {
    let mut l = Links::default();
    l.recognize(&knows(Some(1), None, None));
    l
}

/// What the TLS of the connection `tag` gave at both ends.
fn exported(tag: Tag) -> Exported {
    Exported::new(tag)
}

/// What a device of the group sends first and answers on the connection
/// `tag`.
fn dial(tag: Tag) -> Vec<u8> {
    knows(Some(1), None, None).lock().dial(&exported(tag), None).to_vec()
}

fn answer(tag: Tag, l: &mut Links, now: u64, c: Conn) {
    let [Act::Write(to, sent)] = &acts(l)[..] else { panic!("no proof") };
    assert_eq!(*to, c);
    let sent = sent[HEAD..].try_into().unwrap();
    let (answer, _) = knows(Some(1), None, None).lock().answer(sent, &exported(tag)).unwrap();
    l.came(now, c, &frame(&answer));
}

/// The other end of `c`, which it made, proves to be of the group.
fn proves(l: &mut Links, now: u64, c: Conn, tag: Tag) {
    assert!(l.opened(now, c, tag, exported(tag), Way::Group));
    let before = acts(l);
    l.came(now, c, &frame(&dial(tag)));
    let after = acts(l);
    let [Act::Write(to, m)] = &after[..] else { panic!("no answer: {after:?}") };
    assert_eq!((*to, m.len()), (c, HEAD + PROOF));
    l.written(c, m.len());
    l.acts.extend(before);
}

/// A connection another device of the group made.
fn taken(l: &mut Links, now: u64, tag: u8) -> Conn {
    let c = l.accepted(ip(9)).unwrap();
    proves(l, now, c, [tag; 32]);
    c
}

fn by_hand(l: &mut Links, now: u64, name: &str, last: u8) -> bool {
    l.found(now, name, place(last), None)
}

/// The place `n` of many, each at a port of its own.
fn one_of_many(l: &mut Links, now: u64, n: usize) -> bool {
    let at = SocketAddr::new(ip(2), u16::try_from(1_000 + n).unwrap());
    l.found(now, &alloc::format!("{n}"), vec![at], None)
}

fn whose(l: &mut Links, now: u64, c: Conn, d: DeviceId, proven: bool) -> bool {
    l.whose(now, &address(c).unwrap(), d, proven)
}

fn path(device: DeviceId, proven: bool) -> Vec<Path> {
    vec![Path { device, proven }]
}

/// Whoever connects hears nothing until the bus took its announcement; whom
/// this device dials hears the announcement at once.
#[test]
fn the_end_that_was_dialed_says_nothing_first() {
    let mut l = device();
    let hello = announcement(A);
    l.send(0, To::All, &hello).unwrap();
    let c = taken(&mut l, 0, 1);
    l.send(1, To::All, &hello).unwrap();
    l.send(1, To::Device(B, None), b"packet").unwrap();
    assert_eq!(acts(&mut l), []);
    assert!(whose(&mut l, 2, c, B, false));
    l.send(3, To::Device(B, None), b"packet").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(c, frame(&hello)), Act::Write(c, frame(b"packet"))]);

    // An answer to what it sent goes out all the same: a device that was
    // removed learns of it so.
    let stranger = taken(&mut l, 3, 2);
    l.send(4, To::Reply(address(stranger).unwrap()), b"removed").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(stranger, frame(b"removed"))]);

    let mut l = device();
    l.send(0, To::All, &hello).unwrap();
    assert!(by_hand(&mut l, 0, "b", 2));
    l.tick(0);
    let [Act::Dial(c, to, _)] = &acts(&mut l)[..] else { panic!("no dial") };
    assert_eq!(*to, place(2));
    let c = *c;
    assert!(l.opened(5, c, [1; 32], exported([1; 32]), Way::Group));
    l.send(5, To::All, &hello).unwrap();
    answer([1; 32], &mut l, 6, c);
    assert_eq!(acts(&mut l), [Act::Write(c, frame(&hello))], "once, and only after the answer");
}

/// Frames come whole, in any pieces.
#[test]
fn frames() {
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    let bytes = [frame(b"one"), frame(b""), frame(b"two")].concat();
    for b in &bytes {
        l.came(1, c, &[*b]);
    }
    assert_eq!(received(&mut l), [b"one".to_vec(), b"two".to_vec()]);
    l.came(2, c, &bytes);
    assert_eq!(received(&mut l), [b"one".to_vec(), b"two".to_vec()]);
    assert_eq!(acts(&mut l), []);
}

/// A stranger has few messages, no more bytes than anybody unproven, and little
/// time.
#[test]
fn what_a_stranger_may_do() {
    let long = u32::try_from(MAX_MESSAGE + 1).unwrap().to_be_bytes();
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    l.came(1, c, &long);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Broken)]);

    // The way of a new host to a former one, which does not know it.
    let c = taken(&mut l, 0, 1);
    let way = vec![1; 180 << 10];
    for _ in 0..2 {
        l.came(1, c, &frame(&way));
        assert_eq!(received(&mut l), std::slice::from_ref(&way));
    }
    assert_eq!(acts(&mut l), []);
    l.came(1, c, &frame(&way));
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Broken)]);

    let c = taken(&mut l, 0, 1);
    for _ in 0..=MAX_STRANGE_MESSAGES {
        l.came(1, c, &frame(b"x"));
    }
    assert_eq!(received(&mut l).len(), MAX_STRANGE_MESSAGES);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Broken)]);

    let c = taken(&mut l, 0, 1);
    for at in (1_000..STRANGER_MS).step_by(1_000) {
        l.came(at, c, &frame(b""));
        l.tick(at);
    }
    assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Close(..))));
    l.tick(STRANGER_MS);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Stranger)]);

    // A device may send what a stranger may not.
    let c = taken(&mut l, 0, 1);
    whose(&mut l, 0, c, B, false);
    l.came(1, c, &frame(&vec![0; MAX_MESSAGE]));
    assert_eq!(received(&mut l).len(), 1);
    l.came(1, c, &u32::MAX.to_be_bytes());
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Broken)]);
}

/// Strangers have few places, one address fewer still; a known device leaves
/// its place to the next.
#[test]
fn strangers_are_few() {
    let mut l = device();
    let of_one: Vec<Conn> = core::iter::from_fn(|| l.accepted(ip(9))).collect();
    assert_eq!(of_one.len(), MAX_STRANGERS_OF_ONE);
    let local = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let rest = core::iter::from_fn(|| l.accepted(local)).count();
    assert_eq!(rest, MAX_STRANGERS - MAX_STRANGERS_OF_ONE);
    assert_eq!(l.accepted(ip(8)), None);
    proves(&mut l, 0, of_one[0], [1; 32]);
    whose(&mut l, 0, of_one[0], B, false);
    assert!(l.accepted(ip(9)).is_some());
    assert_eq!(l.accepted(ip(9)), None);
    l.closed(0, of_one[1]);
    assert!(l.accepted(ip(9)).is_some());
}

/// A place that does not answer is asked less and less; there are only so
/// many places and dials at once.
#[test]
fn dials_grow_rare() {
    let mut l = device();
    by_hand(&mut l, 0, "b", 2);
    let (mut now, mut pauses) = (0, Vec::new());
    for _ in 0..9 {
        l.tick(now);
        let [Act::Dial(c, ..)] = &acts(&mut l)[..] else { panic!("no dial") };
        l.closed(now, *c);
        let next = l.tick(now).unwrap();
        pauses.push((next - now) / 1_000);
        now = next;
    }
    assert_eq!(pauses, [1, 2, 4, 8, 16, 32, 60, 60, 60]);
    // At another address it is asked at once.
    by_hand(&mut l, now - 1, "b", 3);
    l.tick(now - 1);
    assert_eq!(acts(&mut l).len(), 1);

    let mut l = device();
    for i in 0..MAX_FOUND {
        assert!(one_of_many(&mut l, 0, i));
    }
    assert!(!by_hand(&mut l, 0, "more", 2));
    assert!(one_of_many(&mut l, 0, 1));
    l.tick(0);
    assert_eq!(acts(&mut l).len(), MAX_DIALS);
}

/// The addresses `last` of the network, of one place.
fn addrs(last: &[u8]) -> Vec<SocketAddr> {
    last.iter().map(|n| SocketAddr::new(ip(*n), 8764)).collect()
}

/// What is dialed now.
fn dialed(l: &mut Links, now: u64) -> Vec<(Conn, Vec<SocketAddr>)> {
    l.tick(now);
    let dial = |a| if let Act::Dial(c, to, _) = a { Some((c, to)) } else { None };
    acts(l).into_iter().filter_map(dial).collect()
}

/// Somebody else answers at the first address of a place, or nothing comes after
/// the connection: the next time the device goes to the next one, without waiting
/// longer than for the first. Once all had their turn it waits longer, as for a
/// place that does not answer.
#[test]
fn every_address_of_a_place_has_its_turn() {
    let mut l = device();
    let all = addrs(&[2, 3, 4]);
    l.found(0, "b", all.clone(), None);
    let (mut now, mut turns) = (0, Vec::new());
    for _ in 0..7 {
        let [(c, to)] = &dialed(&mut l, now)[..] else { panic!("no dial at {now}") };
        assert_eq!(to.len(), 3, "the others are tried when it does not answer at all");
        l.answered(*c, to[0]);
        l.closed(now, *c);
        let next = l.tick(now).unwrap();
        turns.push((to[0], (next - now) / 1_000));
        now = next;
    }
    let first: Vec<SocketAddr> = turns.iter().map(|t| t.0).collect();
    assert_eq!(first, [&all[..], &all[..], &all[..1]].concat());
    assert_eq!(turns.iter().map(|t| t.1).collect::<Vec<_>>(), [1, 1, 1, 1, 1, 2, 1]);

    // Where nobody answered, none of them had its turn.
    let mut l = device();
    l.found(0, "b", all.clone(), None);
    let (c, _) = dialed(&mut l, 0).remove(0);
    l.closed(0, c);
    let (c, to) = dialed(&mut l, 1_000).remove(0);
    assert_eq!(to, all);

    // The one that proves nothing by its answer is another one too; and the address
    // where the device was stays the first one.
    l.answered(c, to[0]);
    l.opened(1_000, c, [1; 32], exported([1; 32]), Way::Group);
    acts(&mut l);
    l.came(1_000, c, &frame(&[1; PROOF]));
    assert_eq!(acts(&mut l), [Act::Close(c, Why::NoProof)]);
    let (c, to) = dialed(&mut l, 2_000).remove(0);
    assert_eq!(to, [all[1], all[2], all[0]]);
    l.answered(c, to[0]);
    l.opened(2_000, c, [2; 32], exported([2; 32]), Way::Group);
    answer([2; 32], &mut l, 2_000, c);
    whose(&mut l, 2_000, c, B, true);
    l.closed(3_000, c);
    let next = l.tick(3_000).unwrap();
    let (c, to) = dialed(&mut l, next).remove(0);
    assert_eq!(to[0], all[1]);

    // One that is only too many beside a better connection does not lose its place.
    l.answered(c, to[0]);
    l.opened(next, c, [3; 32], exported([3; 32]), Way::Group);
    answer([3; 32], &mut l, next, c);
    whose(&mut l, next, c, B, false);
    let other = taken(&mut l, next, 1);
    whose(&mut l, next, other, B, true);
    l.closed(next, c);
    l.closed(next, other);
    let next = l.tick(next).unwrap();
    assert_eq!(dialed(&mut l, next).remove(0).1[0], all[1]);
}

/// Whoever looks for the copies of the group asks every place that is known: those
/// that were found, of whatever group, and those that this device has a connection with,
/// also one that nobody announced.
#[test]
fn the_places_known_are_told() {
    let mut l = device();
    assert!(l.places(Some(8_764)).is_empty());
    by_hand(&mut l, 0, "b", 2);
    assert_eq!(l.places(None), [place(2)]);
    l.accepted(ip(9)).unwrap();
    assert_eq!(l.places(None), [place(2)], "nobody knows its port");
    let port = Some(8_764);
    assert_eq!(l.places(port), [vec![SocketAddr::new(ip(9), 8_764)], place(2)]);
    // The network has the name no more, and the connection is there.
    l.tick(0);
    l.lost("b");
    assert_eq!(l.places(port), [vec![SocketAddr::new(ip(9), 8_764)], place(2)]);
}

/// A device that started again some times is on the network under all the names it
/// had: this one makes one connection to it, and one after another when the first
/// comes to nothing. An address that only some of them share keeps no other device
/// waiting.
#[test]
fn the_names_of_one_place_get_one_connection() {
    let mut l = device();
    let all = addrs(&[2, 3]);
    for name in ["a", "b", "c", "d"] {
        l.found(0, name, all.clone(), None);
    }
    let [(c, to)] = &dialed(&mut l, 0)[..] else { panic!("more than one") };
    assert_eq!(*to, all);
    l.answered(*c, to[0]);
    assert_eq!(dialed(&mut l, 500), []);
    // What this one learned holds for the others.
    l.closed(600, *c);
    let [(c, to)] = &dialed(&mut l, 600)[..] else { panic!("no other name at once") };
    assert_eq!(to[0], all[1]);
    l.answered(*c, to[0]);
    l.opened(700, *c, [1; 32], exported([1; 32]), Way::Group);
    answer([1; 32], &mut l, 700, *c);
    whose(&mut l, 700, *c, B, true);
    l.came(20_000, *c, &frame(b""));
    assert_eq!(dialed(&mut l, 20_000), []);

    // The network of a virtual machine has the same address on another computer.
    l.found(20_000, "other", addrs(&[3, 9]), None);
    assert_eq!(dialed(&mut l, 20_000).into_iter().map(|d| d.1).collect::<Vec<_>>(), [addrs(&[9])]);
    l.found(20_000, "nothing else", addrs(&[3]), None);
    assert_eq!(dialed(&mut l, 20_000), []);

    // The device started again under one more name: one connection, not five.
    l.closed(21_000, *c);
    l.found(21_000, "e", all.clone(), None);
    let again = dialed(&mut l, 21_000);
    assert_eq!(again.iter().filter(|d| d.1 == [all[1], all[0]] || d.1 == all).count(), 1, "{again:?}");
    whose(&mut l, 21_000, again[0].0, B, true);
}

/// A device that was removed sends first all it had for this one. The packets of it
/// end nothing, and what it answers to the news of its removal still comes.
#[test]
fn the_queue_of_a_removed_device_ends_no_connection() {
    let mut l = device();
    let first = taken(&mut l, 0, 9);
    whose(&mut l, 0, first, B, true);
    let opens = taken(&mut l, 0, 3);
    l.end(1, B);
    acts(&mut l);
    let packet = |n: usize| [message(MessageKind::Packet, &[0; 40]), n.to_be_bytes().to_vec()].concat();
    l.came(1, opens, &frame(&announcement(B)));
    for n in 0..1_000 {
        let whole = frame(&packet(n));
        // Its header may come in two parts.
        l.came(1, opens, &whole[..6]);
        l.came(1, opens, &whole[6..]);
    }
    l.send(1, To::Reply(address(opens).unwrap()), b"removed").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(opens, frame(b"removed"))]);
    let shown = message(MessageKind::AnnouncementWithState, &[]);
    l.came(1, opens, &frame(&shown));
    let got = received(&mut l);
    assert_eq!(got.len(), 1 + MAX_STRANGE_PACKETS + 1);
    assert_eq!((&got[0], got.last()), (&announcement(B), Some(&shown)));
}

/// Two connections to one device: messages go over the one that proved to be
/// it, and of two that did over the one both ends choose; the other ends once what was on its way came.
#[test]
fn one_connection_stays() {
    let mut l = device();
    let (high, low) = (taken(&mut l, 0, 9), taken(&mut l, 0, 3));
    whose(&mut l, 1, high, B, false);
    l.send(1, To::Device(B, None), b"1").unwrap();
    whose(&mut l, 2, low, B, false);
    l.send(2, To::Device(B, None), b"2").unwrap();
    l.came(3, high, &frame(b""));
    whose(&mut l, 3, high, B, true);
    l.send(3, To::Device(B, None), b"3").unwrap();
    l.came(4, low, &frame(b""));
    whose(&mut l, 4, low, B, true);
    l.send(4, To::Device(B, None), b"4").unwrap();
    let went: Vec<Conn> = acts(&mut l).iter().map(|a| if let Act::Write(c, _) = a { *c } else { 0 }).collect();
    assert_eq!(went, [high, low, high, low, high, low], "over both until the one that stays is proven");
    assert_eq!(l.reached(), path(B, true));
    l.came(5, high, &frame(b"late"));
    l.tick(4 + LEAVE_MS);
    assert_eq!(acts(&mut l), [Act::Close(high, Why::Double)]);
    assert_eq!(received(&mut l), [b"late".to_vec()]);
}

/// Every connection of a removed device closes, and what it said there is
/// gone; the others stay, and it may connect again.
#[test]
fn a_removed_device_loses_its_connections() {
    let mut l = device();
    let (first, second, other) = (taken(&mut l, 0, 9), taken(&mut l, 0, 3), taken(&mut l, 0, 5));
    whose(&mut l, 1, first, B, true);
    whose(&mut l, 1, second, B, false);
    whose(&mut l, 1, other, C, true);
    acts(&mut l);
    l.came(2, first, &frame(b"unread"));
    l.came(2, other, &frame(b"stays"));
    l.end(3, B);
    let mut closed = acts(&mut l);
    closed.sort_by_key(|a| format!("{a:?}"));
    assert_eq!(closed, [Act::Close(first, Why::Removed), Act::Close(second, Why::Removed)]);
    assert_eq!(received(&mut l), [b"stays".to_vec()]);
    assert_eq!(l.reached(), path(C, true));
    l.end(3, B);
    assert_eq!(acts(&mut l), []);
    let again = taken(&mut l, 4, 1);
    l.came(4, again, &frame(b"again"));
    assert_eq!(received(&mut l), [b"again".to_vec()]);
}

/// Somebody who only repeats the announcement of a device takes nothing from
/// its connection, and ends: soon when its own is the worse one, and later when
/// it is the better one, which a device keeps in the end. The better one gets what goes to
/// the device for 2 seconds, sealed for it alone; then it had its time to prove itself.
#[test]
fn a_repeated_announcement_takes_no_place() {
    let mut l = device();
    for (real, liar, lives) in [(1, 9, LEAVE_MS), (9, 1, DOUBLE_MS)] {
        l = device();
        let real = taken(&mut l, 0, real);
        whose(&mut l, 0, real, B, true);
        let liar = taken(&mut l, 0, liar);
        whose(&mut l, 0, liar, B, false);
        l.send(1, To::Device(B, None), b"for b").unwrap();
        let both = [liar, real].map(|c| Act::Write(c, frame(b"for b")));
        assert_eq!(acts(&mut l), both[usize::from(lives == LEAVE_MS)..]);
        l.send(LEAVE_MS, To::Device(B, None), b"for b").unwrap();
        assert_eq!(acts(&mut l), both[1..]);
        // The real one says something once a second, and the other as often.
        for at in (1_000..lives).step_by(1_000).chain([lives - 1]) {
            l.came(at, real, &frame(b""));
            l.came(at, liar, &frame(b""));
            l.tick(at);
            assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Close(..))), "at {at}");
        }
        l.tick(lives);
        assert!(acts(&mut l).contains(&Act::Close(liar, Why::Double)));
        assert_eq!(l.reached(), path(B, true));
    }
    let real = 1;

    // Nor does it get another device's name for its connection.
    assert!(!whose(&mut l, 0, real, A, false));
    assert_eq!(l.reached(), path(B, true));
}

/// A device whose old connection died without a word goes on over its new
/// one, sooner than the old one would end by itself.
#[test]
fn a_dead_connection_makes_room() {
    let mut l = device();
    let old = taken(&mut l, 0, 1);
    whose(&mut l, 0, old, B, true);
    let new = taken(&mut l, 5_000, 2);
    whose(&mut l, 5_000, new, B, false);
    l.tick(SILENT_BESIDE_MS);
    assert!(acts(&mut l).contains(&Act::Close(old, Why::Silent)));
    assert_eq!(l.reached(), path(B, false));
    whose(&mut l, 7_100, new, B, true);
    assert_eq!(l.reached(), path(B, true));
}

/// The same when the bus proves the new one before the old one ends: what goes to
/// the device meanwhile goes over both, and the new one stays, whichever both ends
/// would choose of two that are alive.
#[test]
fn a_dead_connection_takes_nothing_with_it() {
    for (dead, alive) in [(1, 9), (9, 1)] {
        let mut l = device();
        let old = taken(&mut l, 0, dead);
        whose(&mut l, 0, old, B, true);
        let new = taken(&mut l, 1_000, alive);
        whose(&mut l, 1_000, new, B, false);
        l.send(1_050, To::Device(B, None), b"for b").unwrap();
        assert!(acts(&mut l).contains(&Act::Write(new, frame(b"for b"))));
        l.came(1_100, new, &frame(b"proof"));
        whose(&mut l, 1_100, new, B, true);
        l.send(1_200, To::Device(B, None), b"once more").unwrap();
        assert!(acts(&mut l).contains(&Act::Write(new, frame(b"once more"))));
        for at in (2_000..20_000).step_by(1_000) {
            l.came(at, new, &frame(b""));
            l.tick(at);
        }
        let closed: Vec<Act> = acts(&mut l).into_iter().filter(|a| matches!(a, Act::Close(..))).collect();
        assert!(matches!(closed[..], [Act::Close(c, _)] if c == old), "{closed:?}");
        assert_eq!(l.reached(), path(B, true));
    }
}

/// Two devices connect to each other at one moment, and the bus proves the worse
/// connection first. What goes to the device goes over the better one before it, so
/// the other end has its proof over the better one, answers there, and the worse one
/// ends after 2 seconds. Without a proof the better one would end, after 10.
#[test]
fn the_better_of_two_gets_its_proof() {
    let mut l = device();
    assert!(l.is_settled(0, &B), "there is none");
    let worse = taken(&mut l, 0, 9);
    whose(&mut l, 0, worse, B, true);
    assert!(l.is_settled(0, &B), "there is one");
    let better = taken(&mut l, 10, 1);
    whose(&mut l, 10, better, B, false);
    assert!(!l.is_settled(20, &B), "nobody knows which one stays");
    l.came(20, worse, &frame(b""));
    acts(&mut l);
    l.send(30, To::Device(B, None), b"for b").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(better, frame(b"for b")), Act::Write(worse, frame(b"for b"))]);
    l.came(40, better, &frame(b"the answer"));
    whose(&mut l, 40, better, B, true);
    assert!(l.is_settled(40, &B) && l.way(&B) == Some(better));
    l.send(50, To::Device(B, None), b"next").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(better, frame(b"next"))]);
    let due = l.tick(1_000).unwrap();
    assert!(due <= 2_040);
    l.tick(2_040);
    assert!(acts(&mut l).contains(&Act::Close(worse, Why::Double)));
}

/// Two connections of one device: each has a sign of life every second, so
/// both ends soon know which one is alive. One alone is left in peace.
#[test]
fn two_connections_speak_often() {
    let mut l = device();
    let old = taken(&mut l, 0, 1);
    whose(&mut l, 0, old, B, true);
    assert_eq!(l.tick(0), Some(PING_MS));
    let new = taken(&mut l, 0, 2);
    whose(&mut l, 0, new, B, false);
    acts(&mut l);
    assert_eq!(l.tick(0), Some(PING_BESIDE_MS));
    l.tick(PING_BESIDE_MS);
    let mut told = acts(&mut l);
    told.sort_by_key(|a| format!("{a:?}"));
    assert_eq!(told, [Act::Write(old, frame(b"")), Act::Write(new, frame(b""))]);
}

/// A proven connection that said nothing since the other one came may be dead:
/// the other one stays until that shows.
#[test]
fn a_silent_connection_ends_no_other_one() {
    let mut l = device();
    let old = taken(&mut l, 0, 1);
    whose(&mut l, 0, old, B, true);
    let new = taken(&mut l, 5_000, 2);
    whose(&mut l, 5_000, new, B, false);
    // What was on its way when the old one broke off says nothing.
    l.came(5_000 + LEAVE_MS / 2, old, &frame(b""));
    acts(&mut l);
    l.tick(5_000 + LEAVE_MS);
    assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Close(..))));
}

/// A silent connection is found out, one with nothing to say speaks.
#[test]
fn silence() {
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    whose(&mut l, 0, c, B, true);
    let mut now = 0;
    let mut told = Vec::new();
    while let Some(next) = l.tick(now) {
        told.extend(acts(&mut l).into_iter().map(|a| (now, a)));
        now = next;
    }
    let ping = |at| (at, Act::Write(c, frame(b"")));
    assert_eq!(told[..], [ping(PING_MS), ping(2 * PING_MS)][..]);
    assert_eq!(now, SILENT_MS);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Silent)]);
    assert_eq!(l.reached(), []);
}

/// An end that lives speaks every five seconds. One silent for longer is no way to its
/// device: nobody sees it as connected and nothing is sent to it, long before its
/// connection ends. Its first bytes bring it back.
#[test]
fn a_silent_end_is_not_reached() {
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    whose(&mut l, 0, c, B, true);
    assert_eq!(l.tick(0), Some(PING_MS));
    assert_eq!(l.tick(PING_MS), Some(QUIET_MS), "it looks when the end counts as silent");
    assert!(!l.turned());
    assert_eq!(l.reached(), path(B, true));
    l.tick(QUIET_MS);
    assert!(l.turned() && !l.turned(), "told once");
    assert_eq!(l.reached(), []);
    assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Close(..))), "it may come back");
    l.came(QUIET_MS + 1, c, &frame(b""));
    assert!(l.turned());
    assert_eq!(l.reached(), path(B, true));
}

/// The device of a silent end is dialed anew at once, beside the silent connection. The
/// new one carries what is sent, and the silent one ends as soon as the new one is there.
#[test]
fn a_silent_end_is_dialed_beside() {
    let mut l = device();
    by_hand(&mut l, 0, "b", 2);
    l.tick(0);
    let Some(Act::Dial(old, ..)) = acts(&mut l).pop() else { panic!("no dial") };
    assert!(l.opened(0, old, [1; 32], exported([1; 32]), Way::Group));
    answer([1; 32], &mut l, 0, old);
    whose(&mut l, 0, old, B, true);
    l.tick(PING_MS);
    acts(&mut l);
    l.tick(QUIET_MS);
    let dialed: Vec<Act> = acts(&mut l).into_iter().filter(|a| matches!(a, Act::Dial(..))).collect();
    let [Act::Dial(new, to, _)] = &dialed[..] else { panic!("no dial beside it: {dialed:?}") };
    assert_eq!(*to, place(2));
    let at = QUIET_MS + 100;
    l.tick(at);
    assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Dial(..))), "one is enough");
    assert!(l.opened(at, *new, [2; 32], exported([2; 32]), Way::Group));
    answer([2; 32], &mut l, at, *new);
    whose(&mut l, at, *new, B, true);
    assert_eq!(l.reached(), path(B, true));
    l.tick(at);
    let after = acts(&mut l);
    assert!(after.contains(&Act::Close(old, Why::Silent)), "{after:?}");
    l.closed(at, old);
    l.tick(at + 1);
    assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Dial(..))), "the new one serves its place");
}

/// Over a slow line one record takes longer than an end may be silent. Its bytes come
/// all the time, so the end lives.
#[test]
fn a_slow_line_is_not_silent() {
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    whose(&mut l, 0, c, B, true);
    for at in (0..SILENT_MS).step_by(1_000) {
        l.feeds(at, c);
        l.tick(at);
        assert_eq!(l.reached(), path(B, true), "at {at}");
    }
}

/// A busy device looks late, and what came meanwhile lies unread. It reads first, and
/// calls nobody silent before that.
#[test]
fn a_late_look_calls_nobody_silent() {
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    whose(&mut l, 0, c, B, true);
    l.tick(0);
    let late = QUIET_MS + 1_000;
    assert_eq!(l.tick(late), Some(late + READ_MS));
    assert_eq!(l.reached(), path(B, true));
    l.tick(late + READ_MS);
    assert_eq!(l.reached(), [], "nothing was there to read");
}

/// The network of this device changed. A connection on which nothing comes is over
/// soon, one that lives stays, and the places are dialed at once.
#[test]
fn another_network() {
    let mut l = device();
    let (dead, lives) = (taken(&mut l, 0, 1), taken(&mut l, 0, 2));
    whose(&mut l, 0, dead, A, true);
    whose(&mut l, 0, lives, B, true);
    assert!(by_hand(&mut l, 0, "c", 3));
    l.tick(0);
    let Some(Act::Dial(c, ..)) = acts(&mut l).pop() else { panic!("no dial") };
    l.closed(0, c);
    for ms in 100..120 {
        l.network_changed(ms);
        l.tick(ms);
    }
    let ping = |c| Act::Write(c, frame(b""));
    let mut said = acts(&mut l);
    let dial = said.iter().position(|a| matches!(a, Act::Dial(..))).expect("no dial");
    said.remove(dial);
    said.sort_by_key(|a| format!("{a:?}"));
    assert_eq!(said, [ping(dead), ping(lives)], "once each");
    l.came(5_000, lives, &frame(b""));
    l.tick(100 + SILENT_CHANGED_MS - 1);
    assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Close(..))));
    l.tick(100 + SILENT_CHANGED_MS);
    let ends: Vec<_> = acts(&mut l).into_iter().filter(|a| matches!(a, Act::Close(..))).collect();
    assert_eq!(ends, [Act::Close(dead, Why::Silent)]);
}

/// A caller that does not write or read as fast as it should.
#[test]
fn slow_ends() {
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    whose(&mut l, 0, c, B, true);
    let m = vec![0; MAX_MESSAGE];
    let sent = (0..100).take_while(|_| l.send(1, To::Device(B, None), &m).is_ok()).count();
    assert_eq!(sent, MAX_UNWRITTEN / MAX_MESSAGE);
    l.written(c, m.len() + HEAD);
    assert!(l.send(1, To::Device(B, None), &m).is_ok());
    assert!(l.send(1, To::Device(B, None), &vec![0; MAX_MESSAGE + 1]).is_err());

    while !l.is_full(c) {
        l.came(1, c, &frame(&m));
    }
    assert_eq!(received(&mut l).len(), MAX_UNREAD / MAX_MESSAGE);
    assert!(!l.is_full(c));
}

/// Off closes everything and takes nothing; on again, the known places are
/// dialed at once.
#[test]
fn off_and_on() {
    let mut l = device();
    by_hand(&mut l, 0, "b", 2);
    l.tick(0);
    let c = taken(&mut l, 0, 1);
    l.came(0, c, &frame(b"unread"));
    acts(&mut l);
    l.turn_off(1);
    let closed: Vec<Act> = acts(&mut l);
    assert_eq!(closed.len(), 2);
    assert!(closed.iter().all(|a| matches!(a, Act::Close(_, Why::Off))));
    assert_eq!((l.tick(1), l.receive(1)), (None, None));
    assert_eq!(l.accepted(ip(9)), None);
    l.turn_on(500);
    l.tick(500);
    assert!(matches!(acts(&mut l)[..], [Act::Dial(..)]));
}

/// What the bus named and nothing proved are few connections, for a short
/// time, whatever comes over them; and they keep nobody out.
#[test]
fn an_unproven_connection_has_little_room() {
    let other = |n: u32| DeviceId([n.to_be_bytes(); 8].concat().try_into().unwrap());
    let mut l = device();
    let connect = |l: &mut Links, now: u64, n: u32, d: DeviceId| {
        let from = IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + n));
        let c = l.accepted(from).unwrap();
        proves(l, now, c, [n.to_be_bytes(); 8].concat().try_into().unwrap());
        whose(l, now, c, d, false);
        c
    };
    let live = |l: &Links| l.links.len();
    // One device: from an address each, then from one address.
    let first = connect(&mut l, 0, 1, B);
    for n in 2..200 {
        connect(&mut l, 1, n, B);
        assert!(live(&l) <= MAX_UNPROVEN_OF_ONE);
    }
    assert!(!l.links.contains_key(&first), "the oldest one goes");
    let honest = connect(&mut l, 2, 200, B);
    for _ in 0..50 {
        connect(&mut l, 3, 201, B);
    }
    assert!(l.links.contains_key(&honest), "one address takes only its own places");
    // Many devices from one address, then from as many.
    for n in 0..50 {
        connect(&mut l, 4, 300, other(1000 + n));
    }
    assert!(
        l.links.values().filter(|l| l.from == Some(IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + 300)))).count()
            <= MAX_UNPROVEN_FROM_ONE
    );
    for n in 0..500 {
        connect(&mut l, 5, 1000 + n, other(2000 + n));
        assert!(live(&l) <= MAX_UNPROVEN);
    }
    // A sign of life every second keeps none of them.
    let last = connect(&mut l, 6, 5000, B);
    for second in 0..PROOF_MS / 1000 {
        let now = second * 1000 + 5;
        let all: Vec<Conn> = l.links.keys().copied().collect();
        all.into_iter().for_each(|c| l.came(now, c, &frame(b"")));
        l.tick(now);
        assert!(l.links.contains_key(&last), "at {now}");
    }
    l.tick(PROOF_MS + 6);
    assert_eq!(live(&l), 0);
    assert!(acts(&mut l).contains(&Act::Close(last, Why::Stranger)));

    // The proof lifts all of it.
    let c = connect(&mut l, 100_000, 1, B);
    assert!(!whose(&mut l, 100_001, c, B, true));
    for n in 0..200 {
        l.came(100_002 + n * 5_000, c, &frame(&vec![1; 10_000]));
        l.receive(0).unwrap();
        l.tick(100_002 + n * 5_000);
    }
    assert_eq!(live(&l), 1);
}

/// Before the proof a host may send one long message, and nobody much.
#[test]
fn what_an_unproven_end_may_send() {
    let named = |l: &mut Links| {
        let c = taken(l, 0, 1);
        whose(l, 0, c, B, false);
        c
    };
    let mut l = device();
    let c = named(&mut l);
    l.came(1, c, &frame(&vec![1; MAX_MESSAGE]));
    assert!(l.is_full(c));
    assert_eq!(received(&mut l).len(), 1);
    assert!(!l.is_full(c));
    l.came(2, c, &frame(&vec![1; MAX_MESSAGE]));
    assert_eq!(received(&mut l).len(), 1);
    l.came(3, c, &1u32.to_be_bytes());
    assert!(acts(&mut l).contains(&Act::Close(c, Why::Broken)));

    let c = named(&mut l);
    for _ in 0..MAX_UNPROVEN_MESSAGES {
        l.came(1, c, &frame(b"m"));
    }
    assert_eq!(received(&mut l).len(), MAX_UNPROVEN_MESSAGES);
    l.came(1, c, &frame(b"m"));
    assert!(acts(&mut l).contains(&Act::Close(c, Why::Broken)));
}

/// A device that comes back and sends all it has at once, before the bus
/// looked at the first of it: the rest waits until the bus is done with that.
#[test]
fn who_proves_itself_in_time_may_send_much_at_once() {
    let mut l = device();
    let c = taken(&mut l, 0, 1);
    let many: Vec<Vec<u8>> = (0..200u32).map(|n| n.to_be_bytes().repeat(100)).collect();
    let all: Vec<u8> = many.iter().flat_map(|m| frame(m)).collect();
    let mut pieces = all.chunks(3_000);
    let mut got: Vec<Vec<u8>> = Vec::new();
    loop {
        while !l.is_full(c) {
            let Some(piece) = pieces.next() else { break };
            l.came(1, c, piece);
        }
        let Some((from, m)) = l.receive(1) else { break };
        got.push(m);
        // The first message names the device, and one of the later ones
        // proves it, each at the last moment.
        l.whose(1, &from, B, got.len() >= MAX_UNPROVEN_MESSAGES);
        if got.len() < MAX_STRANGE_MESSAGES {
            l.links.get_mut(&c).unwrap().device = None;
        }
    }
    assert_eq!(got, many);
    assert!(!acts(&mut l).iter().any(|a| matches!(a, Act::Close(..))));
}

/// Places that prove nothing hold up neither the others nor the place where
/// the device was before.
#[test]
fn unproven_places_leave_room() {
    let mut l = device();
    by_hand(&mut l, 0, "b", 2);
    l.tick(0);
    let [Act::Dial(b, ..)] = acts(&mut l)[..] else { panic!("no dial") };
    l.opened(0, b, [1; 32], exported([1; 32]), Way::Group);
    answer([1; 32], &mut l, 0, b);
    whose(&mut l, 0, b, B, true);
    l.closed(40_000, b);
    // Somebody else repeats what B said.
    let c = taken(&mut l, 40_000, 2);
    whose(&mut l, 40_000, c, B, false);
    l.tick(41_000);
    assert!(matches!(acts(&mut l)[..], [Act::Dial(..)]), "B's own place");

    let mut l = device();
    for n in 0..200 {
        one_of_many(&mut l, 0, n);
    }
    let (mut now, mut dialed) = (0, 0);
    while now < 10 * PROOF_MS {
        l.tick(now);
        for a in acts(&mut l) {
            if let Act::Dial(c, ..) = a {
                dialed += 1;
                let tag = [u8::try_from(dialed % 251).unwrap(); 32];
                l.opened(now, c, tag, exported(tag), Way::Group);
                answer(tag, &mut l, now, c);
                whose(&mut l, now, c, DeviceId([u8::try_from(dialed % 199).unwrap(); 32]), false);
            }
        }
        assert!(l.links.len() <= MAX_UNPROVEN);
        now += 500;
    }
    assert!(dialed >= 200, "every place had its turn");
}

/// One end of a pair in [`every_order_leaves_one`].
struct End {
    links: Links,
    other: DeviceId,
    sent: u64,
    seen: Vec<Vec<u8>>,
}

impl End {
    fn new(me: DeviceId, other: DeviceId) -> End {
        let mut links = device();
        links.send(0, To::All, &announcement(me)).unwrap();
        by_hand(&mut links, 0, "other", 2);
        End { links, other, sent: 0, seen: Vec::new() }
    }

    fn say(&mut self, now: u64) {
        self.sent += 1;
        let m = message(MessageKind::Packet, &self.sent.to_be_bytes());
        self.links.send(now, To::Device(self.other, None), &m).unwrap();
    }

    /// What the bus would do.
    fn take(&mut self, now: u64) {
        while let Some((from, m)) = self.links.receive(0) {
            let packet = !announces(&m);
            if packet && self.seen.contains(&m) {
                continue;
            }
            self.links.whose(now, &from, self.other, packet);
            if packet {
                self.seen.push(m);
            } else {
                self.say(now);
            }
        }
    }
}

/// To which end over which of its connections: the bytes, or None for the
/// end of it.
type OnTheWay = (usize, Conn, Option<Vec<u8>>);

/// Two devices dial each other at once, over a network with any delays. In
/// the end they have one connection, the same one, proven at both ends, and
/// it stays. A message takes up to 3 seconds here, and with bad luck each new
/// connection is the better one, so a few in a thousand need over 30 seconds.
#[test]
fn every_order_leaves_one() {
    let mut late = 0;
    for seed in 1..2_000u64 {
        let mut random = seed;
        let mut delay = move || {
            // xorshift: the runs are the same each time.
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            random % 3_000
        };
        let mut ends = [End::new(A, B), End::new(B, A)];
        // What is on its way: when it comes, in which order, to whom.
        let mut way: BTreeMap<(u64, u64), OnTheWay> = BTreeMap::new();
        // The other end's number of each connection, and when the last thing
        // sent over it comes: TCP keeps the order.
        let mut pair: BTreeMap<(usize, Conn), (Conn, u64)> = BTreeMap::new();
        let (mut now, mut order) = (0, 0);
        let mut changed = 0;
        while now < 60_000 {
            for me in 0..2 {
                ends[me].take(now);
                if now % 4_000 == 0 {
                    ends[me].say(now);
                }
                ends[me].links.tick(now);
                while let Some(a) = ends[me].links.act() {
                    order += 1;
                    match a {
                        Act::Dial(c, ..) => {
                            changed = now;
                            let Some(theirs) = ends[1 - me].links.accepted(ip(9)) else {
                                ends[me].links.closed(now, c);
                                continue;
                            };
                            let mut tag = [0; 32];
                            tag[..8].copy_from_slice(&delay().to_be_bytes());
                            tag[8] = u8::try_from(me).unwrap();
                            ends[1 - me].links.opened(now, theirs, tag, exported(tag), Way::Group);
                            ends[me].links.opened(now, c, tag, exported(tag), Way::Group);
                            pair.insert((me, c), (theirs, now));
                            pair.insert((1 - me, theirs), (c, now));
                        }
                        Act::Write(c, bytes) => {
                            ends[me].links.written(c, bytes.len());
                            if let Some((theirs, last)) = pair.get_mut(&(me, c)) {
                                *last = (*last).max(now + delay());
                                way.insert((*last, order), (1 - me, *theirs, Some(bytes)));
                            }
                        }
                        Act::Close(c, _) => {
                            changed = now;
                            if let Some((theirs, last)) = pair.remove(&(me, c)) {
                                way.insert((last.max(now), order), (1 - me, theirs, None));
                            }
                        }
                    }
                }
            }
            now += 50;
            while let Some(e) = way.first_entry().filter(|e| e.key().0 <= now) {
                let (to, c, what) = e.remove();
                match what {
                    Some(bytes) => ends[to].links.came(now, c, &bytes),
                    None => ends[to].links.closed(now, c),
                }
            }
        }
        for e in &ends {
            assert_eq!(e.links.links.len(), 1, "seed {seed}");
            assert_eq!(e.links.reached(), path(e.other, true), "seed {seed}");
        }
        let tags = ends.map(|e| e.links.links.values().next().unwrap().tag);
        assert_eq!(tags[0], tags[1], "seed {seed}");
        assert!(changed < 45_000, "seed {seed}: the last change at {changed}");
        late += u32::from(changed >= 30_000);
    }
    assert!(late < 10, "{late} of 2,000 took over 30 seconds");
}

/// Nine in the morning, 100 seconds after a step began.
const UNIX: u64 = 600 * 3_000_000 + 100;

fn at(name: u8) -> Place {
    Place { name: [name; 8], port: 8764 }
}

fn dials(l: &mut Links) -> Vec<Conn> {
    let dial = |a| if let Act::Dial(c, ..) = a { Some(c) } else { None };
    acts(l).into_iter().filter_map(dial).collect()
}

/// Whoever proves nothing hears nothing, whatever they send.
#[test]
fn who_proves_nothing_hears_nothing() {
    let mut l = device();
    l.send(0, To::All, &announcement(A)).unwrap();
    let c = l.accepted(ip(9)).unwrap();
    assert!(l.opened(0, c, [1; 32], exported([1; 32]), Way::Group));
    // What fits another connection fits not this one.
    l.came(1, c, &frame(&dial([2; 32])));
    l.send(2, To::All, &announcement(A)).unwrap();
    l.tick(STRANGER_MS - 1);
    assert_eq!(acts(&mut l), []);
    assert_eq!(received(&mut l), [] as [Vec<u8>; 0]);
    l.tick(STRANGER_MS);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Stranger)]);

    for bytes in [frame(&[1; DIAL - 1]), frame(&[1; DIAL + 1]), [frame(&[1; DIAL]), frame(b"more")].concat()] {
        let c = l.accepted(ip(9)).unwrap();
        l.opened(0, c, [1; 32], exported([1; 32]), Way::Group);
        l.came(1, c, &bytes);
        assert_eq!(acts(&mut l), [Act::Close(c, Why::Broken)]);
    }
}

/// A place a person named has to prove it too, and it is said when it does
/// not.
#[test]
fn a_named_place_that_proves_nothing_is_told() {
    let mut l = device();
    l.send(0, To::All, &announcement(A)).unwrap();
    by_hand(&mut l, 0, "b", 2);
    l.tick(0);
    let c = dials(&mut l)[0];
    l.closed(1, c);
    assert!(l.unproven().is_empty(), "nobody answered there");
    l.tick(1_001);
    let c = dials(&mut l)[0];
    l.opened(1_001, c, [1; 32], exported([1; 32]), Way::Group);
    let [Act::Write(_, sent)] = &acts(&mut l)[..] else { panic!("no proof") };
    // Its own words come back.
    l.came(1_002, c, &frame(&sent[HEAD..HEAD + PROOF]));
    assert_eq!(acts(&mut l), [Act::Close(c, Why::NoProof)]);
    assert_eq!(l.unproven(), ["b"]);
    let now = l.tick(1_002).unwrap();
    l.tick(now);
    let c = dials(&mut l)[0];
    l.opened(now, c, [2; 32], exported([2; 32]), Way::Group);
    assert_eq!(l.unproven(), ["b"]);
    answer([2; 32], &mut l, now, c);
    assert!(l.unproven().is_empty());
}

/// Only a place with a mark of the group is dialed, and only for as long as
/// the mark serves.
#[test]
fn only_marked_places_are_dialed() {
    let theirs =
        |by: &Shared, name: u8, step_after: u64| Some((at(name), by.lock().marks(&at(name), step(UNIX) + step_after)));
    let ours = knows(Some(1), None, None);
    let mut l = device();
    l.found(0, "ours", place(2), theirs(&ours, 1, 0));
    l.tick(0);
    assert_eq!(acts(&mut l), [], "without the time nobody knows a mark");
    l.time_of_day(0, Some(UNIX));
    l.found(0, "strange", place(3), theirs(&knows(Some(7), Some(8), None), 2, 0));
    l.found(0, "taken from another place", place(4), Some((at(3), ours.lock().marks(&at(4), step(UNIX)))));
    l.found(0, "of the next step", place(5), theirs(&ours, 5, 1));
    l.found(0, "of a wrong clock", place(6), theirs(&ours, 6, 6));
    let next = l.tick(0);
    let c = dials(&mut l);
    assert_eq!((c.len(), l.strange()), (2, 3));
    assert_eq!(l.clock_off(), Some(("of a wrong clock", 60)));
    c.into_iter().for_each(|c| l.closed(0, c));
    assert!(next.unwrap() <= 500_000, "it looks again at the next step");
    // The announcements stay as they are while the time goes on.
    let steps = |n: u64| n * 600_000;
    l.tick(steps(1));
    assert_eq!((dials(&mut l).len(), l.strange()), (2, 3));
    l.links.clear();
    l.found.values_mut().for_each(|f| (f.conn, f.next) = (None, 0));
    l.tick(steps(2));
    assert_eq!((dials(&mut l).len(), l.strange()), (1, 4));
    // A new announcement at the same place.
    l.links.clear();
    l.found.values_mut().for_each(|f| f.conn = None);
    l.found(steps(2), "ours", place(2), theirs(&ours, 1, 2));
    l.tick(steps(2));
    assert_eq!((dials(&mut l).len(), l.strange()), (2, 3));
    // Another secret, and nobody is known any longer.
    ours.lock().know(Some(&secret(5)), None, None);
    l.recognize(&ours);
    l.tick(steps(2));
    assert_eq!(l.strange(), 5);
    assert_eq!(l.clock_off(), None);
}

#[test]
fn an_announcement_is_new_with_the_step_and_the_secret() {
    let mut l = device();
    assert!(l.marks(0, &at(1)).is_none() && l.marks_of(0).is_none(), "without the time");
    l.time_of_day(0, Some(UNIX));
    let (of, marks) = l.marks(0, &at(1)).unwrap();
    assert_eq!((l.marks_of(499_999), l.marks(499_999, &at(1)).unwrap().1.0[0]), (Some(of), marks.0[0]));
    assert_ne!(l.marks_of(500_000), Some(of));
    assert_ne!(l.marks(500_000, &at(1)).unwrap().1.0[0], marks.0[0]);
    l.by.lock().know(Some(&secret(2)), None, None);
    assert_ne!(l.marks_of(0), Some(of));
}

fn slept(n: u16) -> DeviceId {
    let mut id = [0; 32];
    id[..2].copy_from_slice(&n.to_be_bytes());
    DeviceId(id)
}

/// A host that waits for the devices `0..count`.
fn host(count: u16) -> Links {
    let by = knows(Some(1), None, None);
    let keys = |n| (slept(n), return_key(&secret(9), slept(n)));
    by.lock().wait_for((0..count).map(keys));
    let mut l = Links::default();
    l.recognize(&by);
    l.time_of_day(0, Some(UNIX));
    l
}

/// The host finds a device that slept by its return key, however many there
/// are, a part of them at a time; it calls, and the device says first who it
/// is.
#[test]
fn the_host_finds_a_device_that_slept() {
    let mut l = host(3_000);
    l.send(0, To::All, &announcement(A)).unwrap();
    let theirs = knows(Some(6), None, Some(return_key(&secret(9), slept(2_500))));
    let marks = |step_after| Some((at(1), theirs.lock().marks(&at(1), step(UNIX) + step_after)));
    l.found(0, "slept", place(2), marks(0));
    l.found(0, "strange", place(3), Some((at(2), Marks([[1; MARK]; MARKS]))));
    let some = |l: &mut Links, now: u64, count: usize| {
        let mut tried = 0;
        l.search(now, &mut || {
            tried += 1;
            tried < count
        })
    };
    assert!(some(&mut l, 0, 1_000));
    assert_eq!((l.tick(0).is_some(), dials(&mut l).len(), l.strange()), (true, 0, 2));
    // The next step goes on with the devices after them.
    l.found(600_000, "slept", place(2), marks(1));
    l.tick(600_000);
    assert!(some(&mut l, 600_000, 1_501), "the other place may be of those that are left");
    assert_eq!(l.strange(), 1);
    assert!(!some(&mut l, 600_000, usize::MAX));
    assert!(!some(&mut l, 600_000, usize::MAX), "nothing is left to try");
    l.tick(600_000);
    let c = dials(&mut l)[0];
    l.opened(600_000, c, [1; 32], exported([1; 32]), Way::Group);
    let [Act::Write(_, sent)] = &acts(&mut l)[..] else { panic!("no proof") };
    let dial = sent[HEAD..].try_into().unwrap();
    let (answer, first) = theirs.lock().answer(dial, &exported([1; 32])).unwrap();
    assert_eq!(first, First::This);
    l.came(600_001, c, &frame(&answer));
    l.send(600_002, To::All, &announcement(A)).unwrap();
    assert_eq!(acts(&mut l), [], "the host waits for the device to say who it is");
    assert!(whose(&mut l, 600_003, c, slept(2_500), false));
    assert_eq!(acts(&mut l), [Act::Write(c, frame(&announcement(A)))]);
    // It keeps the place at the next step without a search.
    l.found(1_200_000, "slept", place(2), marks(2));
    l.tick(1_200_000);
    assert_eq!(l.strange(), 1);
}

/// A device that slept and has the address of the host is known after a few
/// tries; whoever else tries costs the host no more than so many keys.
#[test]
fn a_device_that_slept_calls_the_host() {
    let mut l = host(3_000);
    let theirs = knows(Some(6), None, Some(return_key(&secret(9), slept(2_500))));
    let mut answered = 0;
    for n in 1..=3 {
        let c = l.accepted(ip(9)).unwrap();
        l.opened(0, c, [n; 32], exported([n; 32]), Way::Group);
        let dial = theirs.lock().dial(&exported([n; 32]), None);
        l.came(0, c, &frame(&dial));
        let acts = acts(&mut l);
        assert!(acts.len() <= 1);
        answered += acts.len();
        l.closed(0, c);
    }
    assert_eq!(answered, 1);
    assert_eq!(l.tried, Some((slept(2_500), 0)));
}

/// The end that was dialed goes first when its secret is the older one, and
/// the other one waits for it.
#[test]
fn the_end_with_the_older_secret_goes_first() {
    let mut new = Links::default();
    new.recognize(&knows(Some(2), Some(1), None));
    let mut old = device();
    new.send(0, To::All, &announcement(A)).unwrap();
    old.send(0, To::All, &announcement(B)).unwrap();
    by_hand(&mut new, 0, "old", 2);
    new.tick(0);
    let c = dials(&mut new)[0];
    let there = old.accepted(ip(9)).unwrap();
    old.opened(0, there, [1; 32], exported([1; 32]), Way::Group);
    new.opened(0, c, [1; 32], exported([1; 32]), Way::Group);
    let pass = |from: &mut Links, to: &mut Links, over: Conn| {
        for a in acts(from) {
            let Act::Write(_, bytes) = a else { panic!("{a:?}") };
            to.came(1, over, &bytes);
        }
    };
    pass(&mut new, &mut old, there);
    pass(&mut old, &mut new, c);
    assert_eq!(received(&mut new), [announcement(B)]);
    assert_eq!(acts(&mut new), [], "it waits until the bus took it");
    assert!(whose(&mut new, 2, c, B, false));
    pass(&mut new, &mut old, there);
    assert_eq!(received(&mut old), [announcement(A)]);
}

/// A connection that the app carries has no address. What it has to prove is the same,
/// and when it ends the app alone makes another one.
#[test]
fn a_connection_that_the_app_carries() {
    let (mut a, mut b) = (device(), device());
    let (to, from) = (a.carried(Some(Way::Group)).unwrap(), b.carried(None).unwrap());
    let tag = [7; 32];
    assert!(a.opened(0, to, tag, exported(tag), Way::Group) && b.opened(0, from, tag, exported(tag), Way::Group));
    for _ in 0..2 {
        for act in acts(&mut a) {
            let Act::Write(_, m) = act else { panic!("{act:?}") };
            b.came(0, from, &m);
        }
        for act in acts(&mut b) {
            let Act::Write(_, m) = act else { panic!("{act:?}") };
            a.came(0, to, &m);
        }
    }
    assert!(whose(&mut a, 1, to, B, true) && whose(&mut b, 1, from, A, true));
    assert_eq!((a.reached(), b.reached()), (path(B, true), path(A, true)));
    assert!(a.places(Some(1)).is_empty() && b.places(Some(1)).is_empty(), "nobody else can go there");
    a.closed(2, to);
    a.tick(200_000);
    assert_eq!((acts(&mut a), a.reached()), (vec![], vec![]));

    // Who knows nothing of the group stays nobody, and there are few of them.
    let mut l = device();
    let strangers: Vec<Conn> = core::iter::from_fn(|| l.carried(None)).take(100).collect();
    assert_eq!(strangers.len(), MAX_STRANGERS_OF_ONE);
    assert!(l.opened(0, strangers[0], tag, exported(tag), Way::Group));
    l.came(0, strangers[0], &frame(&[0; DIAL]));
    assert_eq!(acts(&mut l), []);
    l.turn_off(1);
    assert!(l.carried(None).is_none() && l.carried(Some(Way::Group)).is_none());
}
