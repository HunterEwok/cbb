// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use alloc::vec;
use core::net::Ipv4Addr;

use cpb::codec::MessageKind;

use super::*;

const A: DeviceId = DeviceId([1; 32]);
const B: DeviceId = DeviceId([2; 32]);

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
    core::iter::from_fn(|| l.receive()).map(|(_, m)| m).collect()
}

/// A connection another end made, with its TLS up.
fn taken(l: &mut Links, now: u64, tag: u8) -> Conn {
    let c = l.accepted(ip(9)).unwrap();
    assert!(l.opened(now, c, [tag; 32]));
    c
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
    let mut l = Links::default();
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

    let mut l = Links::default();
    l.send(0, To::All, &hello).unwrap();
    assert!(l.found(0, "b", place(2)));
    l.tick(0);
    let [Act::Dial(c, to)] = &acts(&mut l)[..] else { panic!("no dial") };
    assert_eq!(*to, place(2));
    assert!(l.opened(5, *c, [1; 32]));
    assert_eq!(acts(&mut l), [Act::Write(*c, frame(&hello))]);
}

/// Frames come whole, in any pieces.
#[test]
fn frames() {
    let mut l = Links::default();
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

/// A stranger has few messages, short ones, and little time.
#[test]
fn what_a_stranger_may_do() {
    let long = u32::try_from(MAX_STRANGE_MESSAGE + 1).unwrap().to_be_bytes();
    let mut l = Links::default();
    let c = taken(&mut l, 0, 1);
    l.came(1, c, &long);
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Broken)]);

    let c = taken(&mut l, 0, 1);
    for _ in 0..=MAX_STRANGE_MESSAGES {
        l.came(1, c, &frame(b"x"));
    }
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Broken)]);
    assert_eq!(received(&mut l), [] as [Vec<u8>; 0]);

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
    let mut l = Links::default();
    let of_one: Vec<Conn> = core::iter::from_fn(|| l.accepted(ip(9))).collect();
    assert_eq!(of_one.len(), MAX_STRANGERS_OF_ONE);
    let local = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let rest = core::iter::from_fn(|| l.accepted(local)).count();
    assert_eq!(rest, MAX_STRANGERS - MAX_STRANGERS_OF_ONE);
    assert_eq!(l.accepted(ip(8)), None);
    assert!(l.opened(0, of_one[0], [1; 32]));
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
    let mut l = Links::default();
    l.found(0, "b", place(2));
    let (mut now, mut pauses) = (0, Vec::new());
    for _ in 0..9 {
        l.tick(now);
        let [Act::Dial(c, _)] = &acts(&mut l)[..] else { panic!("no dial") };
        l.closed(now, *c);
        let next = l.tick(now).unwrap();
        pauses.push((next - now) / 1_000);
        now = next;
    }
    assert_eq!(pauses, [1, 2, 4, 8, 16, 32, 60, 60, 60]);
    // At another address it is asked at once.
    l.found(now - 1, "b", place(3));
    l.tick(now - 1);
    assert_eq!(acts(&mut l).len(), 1);

    let mut l = Links::default();
    for i in 0..MAX_FOUND {
        assert!(l.found(0, &alloc::format!("{i}"), place(2)));
    }
    assert!(!l.found(0, "more", place(2)));
    assert!(l.found(0, "1", place(2)));
    l.tick(0);
    assert_eq!(acts(&mut l).len(), MAX_DIALS);
}

/// Two connections to one device: messages go over the one that proved to be
/// it, and of two that did over the one both ends choose; the other ends once what was on its way came.
#[test]
fn one_connection_stays() {
    let mut l = Links::default();
    let (high, low) = (taken(&mut l, 0, 9), taken(&mut l, 0, 3));
    whose(&mut l, 1, high, B, false);
    l.send(1, To::Device(B, None), b"1").unwrap();
    whose(&mut l, 2, low, B, false);
    l.send(2, To::Device(B, None), b"2").unwrap();
    whose(&mut l, 3, high, B, true);
    l.send(3, To::Device(B, None), b"3").unwrap();
    whose(&mut l, 4, low, B, true);
    l.send(4, To::Device(B, None), b"4").unwrap();
    let went: Vec<Conn> = acts(&mut l).iter().map(|a| if let Act::Write(c, _) = a { *c } else { 0 }).collect();
    assert_eq!(went, [high, high, low, high, low], "over both while neither is proven");
    assert_eq!(l.reached(), path(B, true));
    l.came(5, high, &frame(b"late"));
    l.tick(4 + LEAVE_MS);
    assert_eq!(acts(&mut l), [Act::Close(high, Why::Double)]);
    assert_eq!(received(&mut l), [b"late".to_vec()]);
}

/// Somebody who only repeats the announcement of a device takes nothing from
/// its connection, and ends.
#[test]
fn a_repeated_announcement_takes_no_place() {
    let mut l = Links::default();
    let real = taken(&mut l, 0, 9);
    whose(&mut l, 0, real, B, true);
    let liar = taken(&mut l, 0, 1);
    whose(&mut l, 1, liar, B, false);
    l.send(1, To::Device(B, None), b"for b").unwrap();
    assert_eq!(acts(&mut l), [Act::Write(real, frame(b"for b"))]);
    for at in (1_000..=DOUBLE_MS + 1_000).step_by(1_000) {
        l.came(at, real, &frame(b""));
        l.came(at, liar, &frame(b""));
        l.tick(at);
    }
    assert!(acts(&mut l).contains(&Act::Close(liar, Why::Double)));
    assert_eq!(l.reached(), path(B, true));

    // Nor does it get another device's name for its connection.
    assert!(!whose(&mut l, 0, real, A, false));
    assert_eq!(l.reached(), path(B, true));
}

/// A device whose old connection died without a word goes on over its new
/// one, sooner than the old one would end by itself.
#[test]
fn a_dead_connection_makes_room() {
    let mut l = Links::default();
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

/// A silent connection is found out, one with nothing to say speaks.
#[test]
fn silence() {
    let mut l = Links::default();
    let c = taken(&mut l, 0, 1);
    whose(&mut l, 0, c, B, true);
    let mut now = 0;
    let mut told = Vec::new();
    while let Some(next) = l.tick(now) {
        now = next;
        told.extend(acts(&mut l).into_iter().map(|a| (now, a)));
    }
    let ping = |at| (at, Act::Write(c, frame(b"")));
    assert_eq!(told[..2], [ping(10_000), ping(SILENT_MS)][..], "{told:?}");
    assert_eq!(acts(&mut l), [Act::Close(c, Why::Silent)]);
    assert_eq!(l.reached(), []);
}

/// A caller that does not write or read as fast as it should.
#[test]
fn slow_ends() {
    let mut l = Links::default();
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
    let mut l = Links::default();
    l.found(0, "b", place(2));
    l.tick(0);
    let c = taken(&mut l, 0, 1);
    l.came(0, c, &frame(b"unread"));
    acts(&mut l);
    l.turn_off(1);
    let closed: Vec<Act> = acts(&mut l);
    assert_eq!(closed.len(), 2);
    assert!(closed.iter().all(|a| matches!(a, Act::Close(_, Why::Off))));
    assert_eq!((l.tick(1), l.receive()), (None, None));
    assert_eq!(l.accepted(ip(9)), None);
    l.turn_on(500);
    l.tick(500);
    assert!(matches!(acts(&mut l)[..], [Act::Dial(..)]));
}

/// What the bus named and nothing proved are few connections, for a short
/// time, whatever comes over them; and they keep nobody out.
#[test]
fn an_unproven_connection_has_little_room() {
    let device = |n: u32| DeviceId([n.to_be_bytes(); 8].concat().try_into().unwrap());
    let mut l = Links::default();
    let connect = |l: &mut Links, now: u64, n: u32, d: DeviceId| {
        let from = IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + n));
        let c = l.accepted(from).unwrap();
        assert!(l.opened(now, c, [n.to_be_bytes(); 8].concat().try_into().unwrap()));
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
        connect(&mut l, 4, 300, device(1000 + n));
    }
    assert!(
        l.links.values().filter(|l| l.from == Some(IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + 300)))).count()
            <= MAX_UNPROVEN_FROM_ONE
    );
    for n in 0..500 {
        connect(&mut l, 5, 1000 + n, device(2000 + n));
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
        l.receive().unwrap();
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
    let mut l = Links::default();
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

/// Places that prove nothing hold up neither the others nor the place where
/// the device was before.
#[test]
fn unproven_places_leave_room() {
    let mut l = Links::default();
    l.found(0, "b", place(2));
    l.tick(0);
    let [Act::Dial(b, _)] = acts(&mut l)[..] else { panic!("no dial") };
    l.opened(0, b, [1; 32]);
    whose(&mut l, 0, b, B, true);
    l.closed(40_000, b);
    // Somebody else repeats what B said.
    let c = taken(&mut l, 40_000, 2);
    whose(&mut l, 40_000, c, B, false);
    l.tick(41_000);
    assert!(matches!(acts(&mut l)[..], [Act::Dial(..)]), "B's own place");

    let mut l = Links::default();
    for n in 0..200 {
        l.found(0, &alloc::format!("{n}"), place(3));
    }
    let (mut now, mut dialed) = (0, 0);
    while now < 10 * PROOF_MS {
        l.tick(now);
        for a in acts(&mut l) {
            if let Act::Dial(c, _) = a {
                dialed += 1;
                l.opened(now, c, [u8::try_from(dialed % 251).unwrap(); 32]);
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
        let mut links = Links::default();
        links.send(0, To::All, &announcement(me)).unwrap();
        links.found(0, "other", place(2));
        End { links, other, sent: 0, seen: Vec::new() }
    }

    fn say(&mut self, now: u64) {
        self.sent += 1;
        let m = message(MessageKind::Packet, &self.sent.to_be_bytes());
        self.links.send(now, To::Device(self.other, None), &m).unwrap();
    }

    /// What the bus would do.
    fn take(&mut self, now: u64) {
        while let Some((from, m)) = self.links.receive() {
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
/// it stays.
#[test]
fn every_order_leaves_one() {
    for seed in 1..400u64 {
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
                        Act::Dial(c, _) => {
                            changed = now;
                            let Some(theirs) = ends[1 - me].links.accepted(ip(9)) else {
                                ends[me].links.closed(now, c);
                                continue;
                            };
                            let mut tag = [0; 32];
                            tag[..8].copy_from_slice(&delay().to_be_bytes());
                            tag[8] = u8::try_from(me).unwrap();
                            ends[1 - me].links.opened(now, theirs, tag);
                            ends[me].links.opened(now, c, tag);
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
        assert!(changed < 30_000, "seed {seed}: the last change at {changed}");
    }
}
