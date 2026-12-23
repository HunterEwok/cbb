// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The mailboxes without a network: time, the disk, and what happens at the
//! same moment.

use std::io::Read;
use std::sync::atomic::Ordering;

use proptest::prelude::*;

use super::*;
use crate::boxes::{Boxes, Settings, Wish};
use crate::budget::Source;
use crate::disk::Disk;
use crate::fail::{Code, Result};
use crate::gate::{Gate, What};
use crate::limits::{BOX_LIFE, HOUR, KIB};
use cbb_core::mailbox::names::{Id, Name, Tag};
use cbb_core::mailbox::place::Entry;

const A: Source = Source::Unknown;

fn try_open(w: &World) -> cbb_core::error::Result<Boxes> {
    let gate = Gate::new(&w.totals, matches!(w.openers, Openers::Anyone));
    let set = Settings { openers: w.openers, tiers: w.tiers.clone(), others: w.totals.others, group: w.totals.group };
    Boxes::open(Disk::open(&w.folder.0)?, gate, w.clock.clone(), set, w.log())
}

fn boxes(w: &World) -> Boxes {
    try_open(w).unwrap()
}

fn name(o: Owner) -> Name {
    name_of(&o.secret())
}

fn open(b: &Boxes, o: Owner) -> Result<Tier> {
    b.open_box(&name(o), &o.secret(), Some(&Entry::Group(Token::new(ENTRY))), A)
}

fn wish(slot: Slot, tag: u8, size: u64, life: u64) -> Wish {
    Wish { slot, tag: Tag([tag; 16]), size, life }
}

fn put(b: &Boxes, o: Owner, slot: Slot, tag: u8, life: u64, body: &[u8]) -> Result<Id> {
    let n = body.len() as u64;
    let mut p = b.put(&name(o), &o.put_token(), wish(slot, tag, n, life), A, b.arrive())?;
    p.write(body)?;
    Ok(p.done()?.0)
}

fn get(b: &Boxes, o: Owner, slot: Slot, tag: u8) -> Result<Vec<u8>> {
    let (i, _) = b.item(&name(o), &o.secret(), slot, &Tag([tag; 16]))?;
    let mut out = Vec::new();
    b.read(&name(o), slot, &Tag([tag; 16]), &i.id, 0)?.read_to_end(&mut out).unwrap();
    Ok(out)
}

fn code<T>(r: Result<T>) -> Option<Code> {
    r.err().map(|f| f.code)
}

fn count(b: &Boxes, o: Owner) -> usize {
    b.list(&name(o), &o.secret()).unwrap().0.len()
}

const ME: Owner = Owner(1);

#[test]
fn a_mailbox_ends_after_its_time() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    put(&b, ME, Slot::State, 1, BOX_LIFE, b"state").unwrap();
    put(&b, ME, Slot::Copy, 1, HOUR, b"copy").unwrap();
    w.clock.pass(BOX_LIFE * 1000 - 1);
    assert_eq!(count(&b, ME), 1, "it was put later than the mailbox was opened, by nothing");
    open(&b, ME).unwrap();
    w.clock.pass(BOX_LIFE * 1000 - 1);
    assert_eq!(count(&b, ME), 0);
    w.clock.pass(1);
    assert_eq!(code(b.list(&name(ME), &ME.secret())), Some(Code::Closed));
    assert_eq!(code(put(&b, ME, Slot::State, 1, 60, b"x")), Some(Code::Refused));
    b.expire().unwrap();
    assert_eq!(b.counts(), [0; 3]);
    let left = w.folder.files();
    assert!(left.iter().all(|f| f.ends_with("lock") || f.ends_with("clock")), "{left:?}");
}

/// An owner who comes back before anybody looked opens a new mailbox, with
/// nothing of the old one in it.
#[test]
fn an_old_mailbox_does_not_come_back() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    put(&b, ME, Slot::State, 1, BOX_LIFE, b"state").unwrap();
    w.clock.pass(BOX_LIFE * 1000);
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
    let begin = |life| {
        let mut p = b.put(&name(ME), &ME.put_token(), wish(Slot::Copy, 1, 1, life), A, b.arrive()).unwrap();
        p.write(b"x").unwrap();
        w.clock.pass(10_000);
        p.done()
    };
    assert_eq!(code(begin(10)), Some(Code::Over));
    begin(11).unwrap();
    let (_, _, i) = b.list(&name(ME), &ME.secret()).unwrap().0[0];
    assert_eq!((b.now() - i.arrived, i.until - b.now()), (10_000, 1000));
    // Its life ends before anybody deletes it.
    w.clock.pass(1000);
    assert_eq!(code(get(&b, ME, Slot::Copy, 1)), Some(Code::NoItem));
    assert_eq!(code(b.drop_item(&name(ME), &ME.secret(), Slot::Copy, &Tag([1; 16]), &i.id)), Some(Code::NoItem));
    assert!(b.counts()[1] > 0);
    b.expire().unwrap();
    assert_eq!(b.counts()[1], 0);
    assert!(!w.folder.files().iter().any(|f| f.contains("copies")));
}

/// Across a restart the date tells how long the server was away; if the date
/// went back, the stop counts nothing, and nothing gets younger.
#[test]
fn time_goes_on_across_a_restart() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    w.clock.pass(5000);
    put(&b, ME, Slot::Card, 1, 60, b"card").unwrap();
    b.save_clock().unwrap();
    let lay = |b: &Boxes| b.now() - b.list(&name(ME), &ME.secret()).unwrap().0[0].2.arrived;
    drop(b);
    w.clock.pass(7000);
    let b = boxes(&w);
    assert_eq!(lay(&b), 7000);
    // The date is an hour behind at the next start.
    b.save_clock().unwrap();
    drop(b);
    w.clock.set_date(-3_600_000);
    let b = boxes(&w);
    assert_eq!(lay(&b), 7000);
    w.clock.pass(1000);
    assert_eq!(lay(&b), 8000);
    drop(b);
    // A server that never wrote its clock starts at its newest item.
    std::fs::remove_file(w.folder.0.join("clock")).unwrap();
    assert_eq!(lay(&boxes(&w)), 0);
}

/// Mailboxes, items and the order of the puts outlive a restart; copies do
/// not.
#[test]
fn a_restart_keeps_what_it_should() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    for (slot, tag) in [(Slot::Copy, 1), (Slot::State, 1), (Slot::Card, 2), (Slot::Notice, 3)] {
        put(&b, ME, slot, tag, 60, slot.text().as_bytes()).unwrap();
    }
    let order = |b: &Boxes| b.list(&name(ME), &ME.secret()).unwrap().0.iter().map(|i| i.0).collect::<Vec<_>>();
    assert_eq!(order(&b), [Slot::Notice, Slot::Card, Slot::State, Slot::Copy]);
    drop(b);
    let b = boxes(&w);
    assert_eq!(order(&b), [Slot::Notice, Slot::Card, Slot::State]);
    assert_eq!(get(&b, ME, Slot::State, 1).unwrap(), b"state");
    assert_eq!(b.counts(), [1, 3 * KIB, 0]);
    put(&b, ME, Slot::State, 1, 60, b"newer").unwrap();
    assert_eq!(get(&b, ME, Slot::State, 1).unwrap(), b"newer");
    assert_eq!(order(&b), [Slot::State, Slot::Notice, Slot::Card]);
}

/// A tier that the settings do not have any more is the lowest there is.
#[test]
fn the_tier_is_that_of_the_settings_now() {
    let mut w = World::open();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    drop(b);
    w.tiers = vec![Tier { number: 4, item: 7, ..Tier::NO_PASS }];
    let b = boxes(&w);
    assert_eq!(code(put(&b, ME, Slot::Copy, 1, 60, b"12345678")), Some(Code::TooLarge));
    put(&b, ME, Slot::Copy, 1, 60, b"1234567").unwrap();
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
    let begin = || b.put(&name(ME), &ME.put_token(), wish(Slot::Card, 1, 1, 60), A, b.arrive()).unwrap();
    let mut p = begin();
    p.write(b"x").unwrap();
    b.close_box(&name(ME), &ME.secret()).unwrap();
    open(&b, ME).unwrap();
    let mut other = begin();
    assert_eq!(code(p.done()), Some(Code::Refused));
    other.write(b"y").unwrap();
    other.done().unwrap();
    assert_eq!(get(&b, ME, Slot::Card, 1).unwrap(), b"y");
}

/// An item that was dropped does not come back with an older put.
#[test]
fn a_dropped_item_stays_dropped() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    let mut old = b.put(&name(ME), &ME.put_token(), wish(Slot::Card, 1, 1, 60), A, b.arrive()).unwrap();
    old.write(b"x").unwrap();
    let id = put(&b, ME, Slot::Card, 1, 60, b"new").unwrap();
    b.drop_item(&name(ME), &ME.secret(), Slot::Card, &Tag([1; 16]), &id).unwrap();
    assert_eq!(code(old.done()), Some(Code::Older));
    assert_eq!((count(&b, ME), b.counts()[1]), (0, 0));
    drop(b);
    assert_eq!(count(&boxes(&w), ME), 0);
}

/// Another server may give the message to a mailbox that closed meanwhile.
#[test]
fn a_message_meets_the_mailbox_of_its_end() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    assert_eq!(code(b.may_send(&name(ME), &ME.put_token(), 1).map(|_| ())), Some(Code::Away));
    let gate = Gate::new(&w.totals, false);
    let held = |n| gate.take(What::Waiting, A, n).unwrap();
    assert_eq!(code(b.send(&name(ME), &ME.put_token(), vec![1], held(1))), Some(Code::Away));
    b.close_box(&name(ME), &ME.secret()).unwrap();
    assert_eq!(code(b.send(&name(ME), &ME.put_token(), vec![1], held(1))), Some(Code::Refused));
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
    assert_eq!(code(b.list(&name(ME), &ME.secret())), Some(Code::Closed));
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
    Put(Slot, u8, Vec<u8>),
    Drop(Slot, u8),
    Close,
}

fn some_do() -> impl Strategy<Value = Do> {
    let slot = prop_oneof![Just(Slot::Copy), Just(Slot::State), Just(Slot::Card)];
    let bytes = proptest::collection::vec(any::<u8>(), 1..40);
    prop_oneof![
        1 => Just(Do::Open),
        6 => (slot.clone(), 0u8..3, bytes).prop_map(|(s, t, b)| Do::Put(s, t, b)),
        2 => (slot, 0u8..3).prop_map(|(s, t)| Do::Drop(s, t)),
        1 => Just(Do::Close),
    ]
}

/// The items beside copies; None for a mailbox that is not open.
type Kept = Option<std::collections::BTreeMap<(Slot, u8), Vec<u8>>>;

fn does(b: &Boxes, d: &Do) -> bool {
    match d {
        Do::Open => open(b, ME).is_ok(),
        Do::Put(s, t, body) => put(b, ME, *s, *t, 600, body).is_ok(),
        Do::Drop(s, t) => {
            let i = b.item(&name(ME), &ME.secret(), *s, &Tag([*t; 16]));
            i.and_then(|(i, _)| b.drop_item(&name(ME), &ME.secret(), *s, &Tag([*t; 16]), &i.id)).is_ok()
        }
        Do::Close => b.close_box(&name(ME), &ME.secret()).is_ok(),
    }
}

fn after(k: &Kept, d: &Do) -> Kept {
    let mut k = k.clone();
    match d {
        Do::Open => drop(k.get_or_insert_default()),
        Do::Close => k = None,
        Do::Put(s, t, b) => drop(k.as_mut().map(|m| m.insert((*s, *t), b.clone()))),
        Do::Drop(s, t) => drop(k.as_mut().map(|m| m.remove(&(*s, *t)))),
    }
    k.map(|m| m.into_iter().filter(|((s, _), _)| *s != Slot::Copy).collect())
}

fn kept(b: &Boxes) -> Kept {
    let (all, _) = b.list(&name(ME), &ME.secret()).ok()?;
    let of = |(s, t, _): &(Slot, Tag, crate::disk::Item)| ((*s, t.0[0]), get(b, ME, *s, t.0[0]).unwrap());
    Some(all.iter().map(of).collect())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// The machine stops at any step of any change: afterwards the change is
    /// there whole or not at all, everything before it is there, and nothing
    /// else is on the disk.
    #[test]
    fn a_stop_leaves_the_old_or_the_new(all in proptest::collection::vec(some_do(), 1..12), at in 0i64..80) {
        let w = World::hub();
        let b = boxes(&w);
        prop_assert!(open(&b, ME).is_ok());
        b.disk().steps.store(at, Ordering::SeqCst);
        let mut before: Kept = Some(Default::default());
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
            }
        }
        drop(b);
        let b = boxes(&w);
        let now = kept(&b);
        prop_assert!(now == before || Some(&now) == maybe.as_ref(), "{:?} is neither {:?} nor {:?}", now, before, maybe);
        let items = now.as_ref().map_or(0, |m| m.len());
        prop_assert_eq!(b.counts(), [u64::from(now.is_some()), items as u64 * KIB, 0]);
        let files = w.folder.files().iter().filter(|f| f.contains("boxes")).count();
        prop_assert_eq!(files, items + usize::from(now.is_some()));
        // It works on.
        prop_assert!(open(&b, ME).is_ok() && put(&b, ME, Slot::State, 1, 60, b"on").is_ok());
    }
}

/// Many at once on one mailbox: the counts come out even, and the item that
/// arrived last is the one that stays.
#[test]
fn many_at_once_leave_the_counts_even() {
    let w = World::hub();
    let b = boxes(&w);
    open(&b, ME).unwrap();
    let last = Mutex::new((0, Vec::new()));
    std::thread::scope(|s| {
        for t in 0..4u8 {
            let (b, last) = (&b, &last);
            s.spawn(move || {
                for n in 0..60u8 {
                    let at = b.arrive();
                    let body = [t, n];
                    let p = b.put(&name(ME), &ME.put_token(), wish(Slot::Card, 1, 2, 60), A, at);
                    let mut p = p.unwrap();
                    p.write(&body).unwrap();
                    match p.done() {
                        Ok(_) => {
                            let mut l = lock(last);
                            if at.order > l.0 {
                                *l = (at.order, body.to_vec());
                            }
                        }
                        Err(f) => assert_eq!(f.code, Code::Older),
                    }
                    let _ = put(b, ME, Slot::Notice, t, 60, b"n");
                    let _ = get(b, ME, Slot::Notice, (t + 1) % 4);
                    let i = b.item(&name(ME), &ME.secret(), Slot::Notice, &Tag([t; 16])).unwrap().0;
                    b.drop_item(&name(ME), &ME.secret(), Slot::Notice, &Tag([t; 16]), &i.id).unwrap();
                    b.expire().unwrap();
                }
            });
        }
    });
    assert_eq!(get(&b, ME, Slot::Card, 1).unwrap(), lock(&last).1);
    assert_eq!(b.counts(), [1, KIB, 0]);
    assert_eq!(w.folder.files().iter().filter(|f| f.contains("card-")).count(), 1);
    b.close_box(&name(ME), &ME.secret()).unwrap();
    assert_eq!(b.counts(), [0; 3]);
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
    // A folder in place of a file fails to be read, for root too.
    let meta = w.folder.files().into_iter().find(|f| f.ends_with("meta")).unwrap();
    std::fs::remove_file(&meta).unwrap();
    std::fs::create_dir(&meta).unwrap();
    let e = try_open(&w).err().unwrap();
    assert!(e.message().contains("cannot read the mailboxes"), "{}", e.message());
}
