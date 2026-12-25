// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The mailboxes without a network: time, the disk, and what happens at the
//! same moment.

use std::sync::atomic::Ordering;

use proptest::prelude::*;

use super::*;
use crate::boxes::{Boxes, Settings};
use crate::budget::Source;
use crate::disk::Disk;
use crate::fail::{Code, Result};
use crate::gate::{Gate, What};
use crate::limits::{BOX_LIFE, HOUR, KIB, PUT_LEAST, Speed};
use crate::live::Given;
use cbb_core::mailbox::names::Name;

const A: Source = Source::Unknown;

fn try_open(w: &World) -> cbb_core::error::Result<Boxes> {
    let gate = Gate::new(&w.totals, matches!(w.openers, Openers::Anyone));
    let set = Settings { openers: w.openers, tiers: w.tiers.clone() };
    Boxes::open(Disk::open(&w.folder.0)?, gate, w.clock.clone(), set, &w.log())
}

fn boxes(w: &World) -> Boxes {
    try_open(w).unwrap()
}

fn name(o: Owner) -> Name {
    name_of(&o.secret())
}

fn open(b: &Boxes, o: Owner) -> Result<Tier> {
    b.open_box(&name(o), &o.secret(), Some(&Token::new(ENTRY)), A)
}

fn begin(b: &Boxes, o: Owner, life: u64, units: u64) -> Result<crate::boxes::Put<'_>> {
    b.put(&name(o), &o.put_token(), units, life, A, b.now())
}

/// A put of one unit with these bytes.
fn put(b: &Boxes, o: Owner, life: u64, bytes: &[u8]) -> Result<()> {
    begin(b, o, life, 1)?.unit(&unit(bytes))
}

fn unit(bytes: &[u8]) -> [u8; UNIT] {
    whole(bytes).try_into().unwrap()
}

/// The numbers of what lies there; None for a mailbox that is not open.
fn units(b: &Boxes, o: Owner) -> Option<Vec<u64>> {
    b.lies(&name(o))
}

/// The bytes of a unit, as its owner's connection gets them.
fn get(b: &Boxes, o: Owner, n: u64) -> Option<Vec<u8>> {
    match b.give(&name(o), n, n, A).map_err(|(_, f)| f).unwrap() {
        Given::Unit(number, bytes, ..) => {
            assert_eq!(number, n);
            Some(plain(&bytes))
        }
        Given::Nothing => None,
        Given::Unread(_) | Given::Later(_) => panic!("it is not given"),
    }
}

fn bodies(b: &Boxes, o: Owner) -> Option<Vec<Vec<u8>>> {
    Some(units(b, o)?.iter().map(|n| get(b, o, *n).unwrap()).collect())
}

fn erase(b: &Boxes, o: Owner, upto: u64) -> Result<()> {
    b.erase(&name(o), &o.secret(), upto)
}

fn code<T>(r: Result<T>) -> Option<Code> {
    r.err().map(|f| f.code)
}

fn count(b: &Boxes, o: Owner) -> usize {
    units(b, o).unwrap().len()
}

const ME: Owner = Owner(1);

#[test]
fn a_mailbox_ends_after_its_time() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    w.clock.pass(BOX_LIFE * 1000 - 1);
    open(&b, ME).unwrap();
    w.clock.pass(BOX_LIFE * 1000 - 1);
    put(&b, ME, HOUR, b"copy").unwrap();
    assert_eq!(count(&b, ME), 1);
    w.clock.pass(1);
    assert_eq!(code(erase(&b, ME, 0)), Some(Code::Closed));
    assert_eq!(code(put(&b, ME, HOUR, b"x")), Some(Code::Refused));
    b.expire().unwrap();
    assert_eq!(b.counts(), [0; 3]);
    let left = w.folder.files();
    assert!(left.iter().all(|f| ["lock", "clock", "units"].iter().any(|n| f.ends_with(n))), "{left:?}");
    assert_eq!(w.units(), 0);
}

/// An owner who comes back before anybody looked opens a new mailbox, with
/// nothing of the old one in it.
#[test]
fn an_old_mailbox_does_not_come_back() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    w.clock.pass(BOX_LIFE * 1000 - 1);
    put(&b, ME, HOUR, b"copy").unwrap();
    w.clock.pass(1);
    open(&b, ME).unwrap();
    assert_eq!((count(&b, ME), b.counts()), (0, [1, 0, 0]));
}

/// The life counts from the first line of the put, also when it ends during
/// the upload.
#[test]
fn a_life_counts_from_the_puts_first_line() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    let slow = |life| {
        let mut p = begin(&b, ME, life, 1).unwrap();
        w.clock.pass(10_000);
        p.unit(&unit(b"x"))
    };
    assert_eq!(code(slow(10)), Some(Code::Over));
    assert_eq!((b.counts()[1], b.disk().cells().0), (0, 0));
    slow(11).unwrap();
    let n = units(&b, ME).unwrap()[0];
    w.clock.pass(999);
    assert_eq!(get(&b, ME, n), Some(b"x".to_vec()));
    // Its life ends before anybody deletes it.
    w.clock.pass(1);
    assert_eq!((get(&b, ME, n), count(&b, ME)), (None, 0));
    assert!(b.counts()[1] > 0);
    b.expire().unwrap();
    assert_eq!((b.counts()[1], w.units()), (0, 0));
}

/// Units with different lives go each at its own time, whatever stands around
/// them, and the others keep their order.
#[test]
fn each_unit_goes_at_its_time() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    for (n, life) in [(1, 30), (2, 10), (3, 20), (4, 10), (5, 40)] {
        put(&b, ME, life, &[n]).unwrap();
    }
    for left in [&[1, 3, 5][..], &[1, 5], &[5], &[]] {
        w.clock.pass(10_000);
        b.expire().unwrap();
        assert_eq!(bodies(&b, ME).unwrap().concat(), left);
        assert_eq!((b.counts()[1], b.disk().cells().0), (PUT_LEAST * left.len() as u64, left.len()));
    }
    assert_eq!(b.counts(), [1, 0, 0]);
}

/// Across a restart the date tells how long the server was away; if the date
/// went back, the stop counts nothing, and no mailbox gets younger.
#[test]
fn time_goes_on_across_a_restart() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    let opened = b.now();
    w.clock.pass(5000);
    b.save_clock().unwrap();
    drop(b);
    w.clock.pass(7000);
    let b = boxes(&w);
    assert_eq!(b.now() - opened, 12_000);
    // The date is an hour behind at the next start.
    b.save_clock().unwrap();
    drop(b);
    w.clock.set_date(-3_600_000);
    let b = boxes(&w);
    assert_eq!(b.now() - opened, 12_000);
    w.clock.pass(1000);
    assert_eq!(b.now() - opened, 13_000);
    w.clock.pass(BOX_LIFE * 1000 - 13_001);
    assert!(units(&b, ME).is_some());
    w.clock.pass(1);
    assert!(units(&b, ME).is_none());
}

/// Mailboxes outlive a restart, and units do not. No number comes a second
/// time, so an owner who erases what came before the restart erases nothing
/// that came after it.
#[test]
fn a_restart_keeps_the_mailboxes_alone() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    for (n, life) in [(1, 1), (2, 60), (3, HOUR)] {
        put(&b, ME, life, &[n]).unwrap();
    }
    assert_eq!(bodies(&b, ME).unwrap().concat(), [1, 2, 3]);
    let last = units(&b, ME).unwrap()[2];
    drop(b);
    assert_eq!(w.units(), 3 * UNIT as u64);
    w.clock.pass(1);
    let b = boxes(&w);
    assert_eq!((count(&b, ME), b.counts(), w.units()), (0, [1, 0, 0], 0));
    put(&b, ME, HOUR, &[4]).unwrap();
    erase(&b, ME, last).unwrap();
    assert_eq!(bodies(&b, ME).unwrap().concat(), [4]);
    // The same after a closing.
    let last = units(&b, ME).unwrap()[0];
    b.close_box(&name(ME), &ME.secret()).unwrap();
    w.clock.pass(1);
    open(&b, ME).unwrap();
    put(&b, ME, HOUR, &[5]).unwrap();
    erase(&b, ME, last).unwrap();
    assert_eq!(bodies(&b, ME).unwrap().concat(), [5]);
}

/// The room takes what it holds, with what is on its way in, and what goes
/// gives its part back.
#[test]
fn a_room_comes_out_even() {
    let mut w = World::hub();
    w.tiers = vec![Tier { room: 8 * UNIT as u64, packets: 4, ..Tier::HUB }];
    let b = boxes(&w);
    open(&b, ME).unwrap();
    for round in 0..2 {
        let mut puts: Vec<_> = (0..4).map(|_| begin(&b, ME, HOUR, 2).unwrap()).collect();
        assert_eq!(code(begin(&b, ME, HOUR, 1)), Some(Code::BoxFull), "{round}");
        // One breaks off, and one that comes instead has its room.
        drop(puts.pop());
        puts.push(begin(&b, ME, HOUR, 2).unwrap());
        for mut p in puts {
            p.unit(&unit(b"x")).unwrap();
            p.unit(&unit(b"y")).unwrap();
            assert_eq!(code(p.unit(&unit(b"z"))), Some(Code::Malformed), "one more than was said");
        }
        assert_eq!(code(begin(&b, ME, HOUR, 1)), Some(Code::BoxFull), "{round}");
        assert_eq!((count(&b, ME), w.units()), (8, 8 * UNIT as u64));
        erase(&b, ME, u64::MAX).unwrap();
        assert_eq!((count(&b, ME), b.counts()[1], w.units()), (0, 0, 0));
    }
}

/// A put that breaks off leaves what came of it, and gives back the room of the
/// rest. The sender puts it all again.
#[test]
fn what_came_of_a_broken_put_stays() {
    let mut w = World::hub();
    w.tiers = vec![Tier { room: 8 * UNIT as u64, packets: 4, ..Tier::HUB }];
    let b = boxes(&w);
    open(&b, ME).unwrap();
    let mut p = begin(&b, ME, HOUR, 5).unwrap();
    [b"1", b"2"].iter().for_each(|n| p.unit(&unit(*n)).unwrap());
    assert_eq!(code(begin(&b, ME, HOUR, 4)), Some(Code::BoxFull));
    drop(p);
    assert_eq!(bodies(&b, ME).unwrap().concat(), b"12");
    let mut p = begin(&b, ME, HOUR, 6).unwrap();
    (0..6).for_each(|_| p.unit(&unit(b"3")).unwrap());
    drop(p);
    assert_eq!(count(&b, ME), 8);
    erase(&b, ME, u64::MAX).unwrap();
    assert_eq!(b.counts(), [1, 0, 0]);
}

/// Erasing takes everything up to the number that it names, and once is as good
/// as twice.
#[test]
fn erased_units_are_gone() {
    let w = World::hub();
    let b = boxes(&w);
    w.clock.pass(1000);
    open(&b, ME).unwrap();
    for n in 1..=5 {
        put(&b, ME, HOUR, &[n]).unwrap();
    }
    let all = units(&b, ME).unwrap();
    assert!(all.is_sorted_by(|a, b| a < b));
    erase(&b, ME, all[0] - 1).unwrap();
    assert_eq!(count(&b, ME), 5, "there is nothing before the first one");
    for _ in 0..2 {
        erase(&b, ME, all[2]).unwrap();
        assert_eq!((get(&b, ME, all[2]), bodies(&b, ME).unwrap().concat()), (None, vec![4, 5]));
    }
    assert_eq!(code(b.erase(&name(ME), &ME.put_token(), all[4])), Some(Code::Refused));
    assert_eq!(code(b.erase(&name(ME), &Owner(2).secret(), all[4])), Some(Code::Refused));
    open(&b, Owner(2)).unwrap();
    erase(&b, Owner(2), all[4]).unwrap();
    assert_eq!(count(&b, ME), 2, "they are not in that mailbox");
    // Their cells take the next ones, which nobody else finds there.
    put(&b, Owner(2), HOUR, b"new").unwrap();
    assert_eq!((b.disk().cells(), bodies(&b, ME).unwrap().concat()), ((3, 5), vec![4, 5]));
}

/// Without memory for its bytes a unit waits; it does not go.
#[test]
fn a_unit_waits_for_memory() {
    let mut w = World::hub();
    w.totals.waiting = 256 * KIB;
    let gate = Gate::new(&w.totals, false);
    let set = Settings { openers: w.openers, tiers: w.tiers.clone() };
    let b = Boxes::open(Disk::open(&w.folder.0).unwrap(), gate.clone(), w.clock.clone(), set, &w.log()).unwrap();
    open(&b, ME).unwrap();
    put(&b, ME, 60, &[7; 1000]).unwrap();
    let held = gate.take(What::Waiting, A, 256 * KIB - UNIT as u64 + 1).unwrap();
    let give = || b.give(&name(ME), 0, u64::MAX, A);
    assert!(matches!(give(), Ok(Given::Later(d)) if d == Duration::from_secs(1)));
    drop(held);
    let given = give();
    assert!(matches!(&given, Ok(Given::Unit(_, b, ..)) if plain(b) == [7; 1000]));
    assert_eq!(gate.held(What::Waiting), UNIT as u64);
    drop(given);
    assert_eq!(gate.held(What::Waiting), 0);
}

/// A unit goes while its bytes are read, and its cell is another mailbox's at
/// once: the owner does not get what is not theirs.
#[test]
fn nobody_reads_the_cell_of_another() {
    let w = World::hub();
    let b = Arc::new(boxes(&w));
    open(&b, ME).unwrap();
    open(&b, Owner(2)).unwrap();
    for n in 1..=2 {
        put(&b, ME, HOUR, &[n]).unwrap();
    }
    let first = units(&b, ME).unwrap()[0];
    let c = b.clone();
    b.disk().at_step(0, move || {
        erase(&c, ME, first).unwrap();
        put(&c, Owner(2), HOUR, b"theirs").unwrap();
    });
    let Ok(Given::Unit(n, bytes, ..)) = b.give(&name(ME), 0, u64::MAX, A) else { panic!("no unit") };
    assert!(n > first && plain(&bytes) == [2]);
    assert_eq!(bodies(&b, Owner(2)).unwrap(), [b"theirs"]);
}

/// A tier that the settings do not have any more is the lowest there is.
#[test]
fn the_tier_is_that_of_the_settings_now() {
    let mut w = World::open();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    drop(b);
    w.tiers = vec![Tier { number: 4, packets: 1, ..Tier::NO_PASS }];
    let b = boxes(&w);
    assert_eq!(code(begin(&b, ME, 60, 6)), Some(Code::TooLarge));
    drop(begin(&b, ME, 60, 5).unwrap());
    assert_eq!(code(open(&b, ME)), Some(Code::Pass));
}

/// An entry that changed while the disk wrote opens nothing, and leaves
/// nothing.
#[test]
fn an_opening_under_way_is_checked_again() {
    let w = World::hub();
    let s = Arc::new(boxes(&w));
    let files = w.folder.files();
    let (b, new) = (s.clone(), sha256(&[9; 32]));
    s.disk().at_step(1, move || b.set_entry(new));
    assert_eq!(code(open(&s, ME)), Some(Code::Entry));
    assert_eq!((s.counts(), w.folder.files()), ([0; 3], files));
}

/// A mailbox that closed during a put, and opened anew, does not take it.
#[test]
fn a_put_ends_with_its_mailbox() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    let mut p = begin(&b, ME, HOUR, 2).unwrap();
    p.unit(&unit(b"x")).unwrap();
    b.close_box(&name(ME), &ME.secret()).unwrap();
    open(&b, ME).unwrap();
    let mut other = begin(&b, ME, HOUR, 1).unwrap();
    assert_eq!(code(p.unit(&unit(b"x"))), Some(Code::Refused));
    drop(p);
    other.unit(&unit(b"y")).unwrap();
    drop(other);
    assert_eq!((bodies(&b, ME).unwrap(), b.counts()[1]), (vec![b"y".to_vec()], PUT_LEAST));
    assert_eq!(b.disk().cells().0, 1);
}

/// Units that are passed on come to a mailbox that closed meanwhile.
#[test]
fn passed_units_meet_the_mailbox_of_their_end() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    assert_eq!(code(b.may_pass(&name(ME), &ME.put_token(), 1).map(|_| ())), Some(Code::Away));
    let gate = Gate::new(&w.totals, false);
    let held = |n| gate.take(What::Waiting, A, n).unwrap();
    assert_eq!(code(b.pass(&name(ME), &ME.put_token(), vec![1], held(1))), Some(Code::Away));
    b.close_box(&name(ME), &ME.secret()).unwrap();
    assert_eq!(code(b.pass(&name(ME), &ME.put_token(), vec![1], held(1))), Some(Code::Refused));
    assert_eq!(gate.held(What::Waiting), 0);
}

/// The disk fails while a mailbox ends: it counts as closed all the same, and
/// goes when the disk is back.
#[test]
fn a_mailbox_that_cannot_go_is_closed() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    w.clock.pass(BOX_LIFE * 1000);
    b.disk().steps.store(0, Ordering::SeqCst);
    assert_eq!(code(b.expire()), Some(Code::Broken));
    assert_eq!(code(erase(&b, ME, 0)), Some(Code::Closed));
    b.expire().unwrap();
    b.disk().steps.store(i64::MAX, Ordering::SeqCst);
    assert_eq!(b.counts()[0], 1);
    w.clock.pass(60_000);
    b.expire().unwrap();
    assert_eq!(b.counts()[0], 0);
}

/// What one step of a test does to the mailbox.
#[derive(Clone, Debug)]
enum Do {
    Open,
    /// The life and the bytes.
    Put(u64, Vec<u8>),
    /// Everything up to the unit at this place, if there is one.
    Erase(usize),
    Close,
}

fn some_do() -> impl Strategy<Value = Do> {
    let life = prop_oneof![Just(600), Just(HOUR)];
    let bytes = proptest::collection::vec(1u8.., 1..40);
    prop_oneof![
        1 => Just(Do::Open),
        6 => (life, bytes).prop_map(|(life, b)| Do::Put(life, b)),
        2 => (0usize..5).prop_map(Do::Erase),
        1 => Just(Do::Close),
    ]
}

/// The units with their lives; None for a mailbox that is not open.
type Lies = Option<Vec<(u64, Vec<u8>)>>;

fn does(b: &Boxes, d: &Do) -> bool {
    match d {
        Do::Open => open(b, ME).is_ok(),
        Do::Put(life, body) => put(b, ME, *life, body).is_ok(),
        Do::Erase(n) => {
            let upto = units(b, ME).and_then(|all| all.get(*n).copied());
            upto.is_none_or(|n| erase(b, ME, n).is_ok())
        }
        Do::Close => b.close_box(&name(ME), &ME.secret()).is_ok(),
    }
}

fn after(k: &Lies, d: &Do) -> Lies {
    let mut k = k.clone();
    match (d, &mut k) {
        (Do::Open, k) => drop(k.get_or_insert_default()),
        (Do::Close, k) => *k = None,
        (Do::Put(life, b), Some(k)) => k.push((*life, b.clone())),
        (Do::Erase(n), Some(k)) if *n < k.len() => drop(k.drain(..=*n)),
        _ => {}
    }
    k
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// The machine stops at any step of any change: until then everything is
    /// there, afterwards the mailbox is open or closed as before the change or
    /// after it, and nothing else is on the disk.
    #[test]
    fn a_stop_leaves_the_old_or_the_new(all in proptest::collection::vec(some_do(), 1..12), at in 0i64..80) {
        let w = World::hub();
        let b = boxes(&w);
        prop_assert!(open(&b, ME).is_ok());
        b.disk().steps.store(at, Ordering::SeqCst);
        let mut before: Lies = Some(Vec::new());
        let mut maybe = None;
        for d in &all {
            let done = does(&b, d);
            let next = after(&before, d);
            if b.disk().steps.load(Ordering::SeqCst) < 0 {
                maybe = Some(next);
                break;
            }
            if done {
                before = next;
                // The next step may be the one at which the machine stops.
                let lies = units(&b, ME).map(|all| all.len());
                prop_assert_eq!(lies, before.as_ref().map(Vec::len));
            }
        }
        drop(b);
        let b = boxes(&w);
        let now = bodies(&b, ME);
        let either = now.is_some() == before.is_some() || maybe.as_ref().is_some_and(|m| now.is_some() == m.is_some());
        prop_assert!(either, "{:?} is neither {:?} nor {:?}", now, before, maybe);
        prop_assert!(now.as_ref().is_none_or(Vec::is_empty));
        prop_assert_eq!(b.counts(), [u64::from(now.is_some()), 0, 0]);
        let files = w.folder.files();
        prop_assert_eq!(files.iter().filter(|f| f.contains("boxes")).count(), usize::from(now.is_some()));
        prop_assert_eq!(w.units(), 0);
        // It works on.
        prop_assert!(open(&b, ME).is_ok() && put(&b, ME, HOUR, b"on").is_ok());
    }
}

/// A unit counts for the speed of what lies in the mailbox on its way in and on
/// its way out. What is only passed on has its own.
#[test]
fn a_unit_counts_in_and_out() {
    let mut w = World::hub();
    let slow = |burst| Speed { rate: UNIT as u64, burst };
    w.tiers = vec![Tier { kept: slow(2 * UNIT as u64), relay: slow(1), ..Tier::HUB }];
    let b = boxes(&w);
    open(&b, ME).unwrap();
    let now = || crate::clock::Clock::boot(&*w.clock);
    let mut p = begin(&b, ME, 60, 1).unwrap();
    assert!(p.meter().pass(UNIT as u64, now()).is_zero());
    p.unit(&unit(b"x")).unwrap();
    let wait = || match b.give(&name(ME), 0, u64::MAX, A) {
        Ok(Given::Unit(_, _, _, wait)) => wait,
        _ => panic!("no unit"),
    };
    assert_eq!([wait(), wait()], [Duration::ZERO, Duration::from_secs(1)]);
    let gate = Gate::new(&w.totals, false);
    let lives = crate::live::Lives::start(1, Times::PAGE, &w.log()).unwrap();
    b.attach(&name(ME), &ME.secret(), A, &lives.queue()).unwrap();
    let relay = b.may_pass(&name(ME), &ME.put_token(), UNIT as u64).unwrap();
    assert_eq!(relay.pass(UNIT as u64 + 1, now()), Duration::from_secs(1));
    drop((gate, lives.stop()));
}

/// Many at once on one mailbox: nothing is lost, nothing comes back, and the
/// counts come out even.
#[test]
fn many_at_once_leave_the_counts_even() {
    let w = World::hub();
    let b = boxes(&w);
    let all = [1, 2, 3, 4].map(Owner);
    all.iter().for_each(|o| {
        open(&b, *o).unwrap();
    });
    std::thread::scope(|s| {
        for t in 0..4u8 {
            let b = &b;
            s.spawn(move || {
                for n in 1..=60u8 {
                    let (o, body) = (all[usize::from((t + n) % 4)], [t + 1, n]);
                    let mut p = begin(b, o, if n % 2 == 0 { 60 } else { HOUR }, 2).unwrap();
                    p.unit(&unit(&body)).unwrap();
                    // Half of them break off.
                    if n % 4 < 2 {
                        p.unit(&unit(&body)).unwrap();
                    }
                    drop(p);
                    let lies = units(b, o).unwrap();
                    // Each cell has what was written there, and no other bytes.
                    let got = lies.iter().filter_map(|n| get(b, o, *n));
                    got.for_each(|b| assert!(b.len() == 2 && (1..=4).contains(&b[0]) && b[1] <= 60, "{b:?}"));
                    if n % 3 == 0 {
                        erase(b, o, lies.last().copied().unwrap_or(0)).unwrap();
                        assert!(lies.iter().all(|n| get(b, o, *n).is_none()));
                    }
                    b.expire().unwrap();
                }
            });
        }
    });
    let left: usize = all.iter().map(|o| count(&b, *o)).sum();
    assert_eq!(b.disk().cells().0, left);
    all.iter().for_each(|o| erase(&b, *o, u64::MAX).unwrap());
    assert_eq!((b.counts(), w.units()), ([4, 0, 0], 0));
    // All the room is free again.
    let whole = Tier::HUB.room / Tier::HUB.most();
    let puts: Vec<_> = (0..whole).map(|_| begin(&b, ME, 60, 132).unwrap()).collect();
    assert_eq!(code(begin(&b, ME, 60, 132)), Some(Code::BoxFull));
    drop(puts);
}

/// Two owners' devices open the same mailbox at the same moment.
#[test]
fn openings_at_once_make_one_mailbox() {
    let w = World::hub();
    let b = boxes(&w);
    for _ in 0..20 {
        std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(|| open(&b, ME).unwrap()))));
        assert_eq!(b.counts()[0], 1);
        std::thread::scope(|s| {
            s.spawn(|| b.close_box(&name(ME), &ME.secret()));
            s.spawn(|| open(&b, ME).unwrap());
        });
        assert!(b.counts()[0] <= 1);
    }
    open(&b, ME).unwrap();
    drop(b);
    assert_eq!(boxes(&w).counts()[0], 1);
}

/// A folder whose files cannot be read does not start empty.
#[cfg(unix)]
#[test]
fn a_disk_that_does_not_read_stops_the_start() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    drop(b);
    // A link to itself fails to be read, for root too.
    let meta = w.folder.files().into_iter().find(|f| f.contains("boxes")).unwrap();
    std::fs::remove_file(&meta).unwrap();
    std::os::unix::fs::symlink(&meta, &meta).unwrap();
    let e = try_open(&w).err().unwrap();
    assert!(e.message().contains("cannot read the mailboxes"), "{}", e.message());
    assert!(std::path::Path::new(&meta).is_symlink(), "it stays as it lies");
}
