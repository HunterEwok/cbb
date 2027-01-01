// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files between the devices of the test group: a device offers them
//! to one other device, which asks for them, and each comes in one transfer.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use cbb_core::bus::clip::Content;
use cbb_core::bus::command::{End, Order, Outcome, Paste, What};
use cbb_core::bus::content::{Contents, Item, Sink, read_list, write_list};
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::member::Event;
use cbb_core::bus::message::{Arrived, Id, Object, Purpose, Release};
use cbb_core::bus::records::RecordError;
use cbb_core::bus::switch::Off;
use cbb_core::bytes::sha256;
use cbb_core::mailbox::tiers::Tier;
use cbb_core::media::{Manifest, Part};
use cbb_core::refusal::{NO_FILES, NO_ROOM, SYNC_OFF, TOO_LARGE};
use group::{Group, HOST, ONE, OUTSIDE, TWO, plain};
use zeroize::Zeroizing;

/// What a device has to give, by its SHA-256, and how often it was asked.
#[derive(Clone, Default)]
struct Shelf(Arc<Mutex<BTreeMap<[u8; 32], Vec<u8>>>>, Arc<Mutex<usize>>);

const BROKEN: RecordError = RecordError { code: 5, doing: "read" };

impl Contents for Shelf {
    fn read(&mut self, sha: &[u8; 32], offset: u64, length: usize) -> Result<Option<Zeroizing<Vec<u8>>>, RecordError> {
        *self.1.lock().unwrap() += 1;
        let shelf = self.0.lock().unwrap();
        let Some(whole) = shelf.get(sha) else { return Ok(None) };
        if whole.is_empty() {
            return Err(BROKEN);
        }
        let from = whole.len().min(offset as usize);
        Ok(Some(Zeroizing::new(whole[from..whole.len().min(from + length)].to_vec())))
    }
}

type Came = (Vec<Vec<u8>>, Option<Result<(), Error>>);

/// What came, item after item, and how it ended; and how much it holds.
#[derive(Clone, Default)]
struct Basket(Arc<Mutex<Came>>, Option<usize>);

impl Sink for Basket {
    fn write(&mut self, item: usize, bytes: &[u8]) -> Result<(), RecordError> {
        let mut b = self.0.lock().unwrap();
        assert!(b.1.is_none(), "it ended");
        assert!(item + 1 >= b.0.len(), "an item comes after the one before it");
        if b.0.len() <= item {
            b.0.push(Vec::new());
        }
        b.0[item].extend_from_slice(bytes);
        let full = self.1.is_some_and(|most| b.0.iter().map(Vec::len).sum::<usize>() > most);
        if full { Err(RecordError { code: 28, doing: "write" }) } else { Ok(()) }
    }

    fn end(&mut self, result: Result<(), Error>) {
        assert!(self.0.lock().unwrap().1.replace(result).is_none(), "it ends once");
    }
}

impl Basket {
    fn ended(&self) -> Option<Result<(), Error>> {
        self.0.lock().unwrap().1.clone()
    }

    /// How many bytes came.
    fn length(&self) -> usize {
        self.0.lock().unwrap().0.iter().map(Vec::len).sum()
    }

    /// The code of the error it ended with.
    fn code(&self) -> String {
        self.ended().expect("it ended").unwrap_err().code()
    }
}

/// `length` bytes that differ from place to place.
fn bytes(length: usize, seed: u32) -> Vec<u8> {
    let mut x = seed | 1;
    let mut next = || {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (x >> 24) as u8
    };
    (0..length).map(|_| next()).collect()
}

type Ends = Arc<Mutex<Vec<Outcome>>>;

/// How something ended, once at most.
fn ends(e: &Ends) -> Option<Outcome> {
    let all = e.lock().unwrap();
    assert!(all.len() < 2, "it ends once: {all:?}");
    all.first().cloned()
}

fn end() -> (Ends, End) {
    let ends = Ends::default();
    let hears = ends.clone();
    (ends, Box::new(move |o| hears.lock().unwrap().push(o)))
}

struct Folder {
    g: Group<'static>,
    shelves: [Shelf; 4],
    files: Vec<Vec<u8>>,
    media: Arc<Manifest>,
}

impl Folder {
    /// The group, with files of these lengths on the device ONE.
    fn new(lengths: &[usize]) -> Folder {
        Folder::of(Group::with(&[HOST, ONE, TWO]), lengths)
    }

    /// The same in this group.
    fn of(mut g: Group<'static>, lengths: &[usize]) -> Folder {
        let shelves: [Shelf; 4] = Default::default();
        for d in [HOST, ONE, TWO] {
            let now = g.now;
            g.member(d).gives(Box::new(shelves[d].clone()));
            g.member(d).takes_files(now, true);
        }
        g.settle();
        let files: Vec<Vec<u8>> = lengths.iter().zip(1..).map(|(l, seed)| bytes(*l, seed)).collect();
        let part = |(i, f): (usize, &Vec<u8>)| Part {
            path: format!("a folder/file {i}"),
            size: f.len() as i64,
            sha256: Some(sha256(f).to_vec()),
            ..Default::default()
        };
        let folder = Part { path: "a folder".into(), dir: true, ..Default::default() };
        let parts: Vec<Part> = std::iter::once(folder).chain(files.iter().enumerate().map(part)).collect();
        let media = Arc::new(Manifest { size: parts.iter().map(|p| p.size).sum(), parts });
        Folder { g, shelves, files, media }
    }

    /// Puts the files on the shelf of `device`.
    fn has(&self, device: usize) {
        let mut shelf = self.shelves[device].0.lock().unwrap();
        shelf.extend(self.files.iter().map(|f| (sha256(f), f.clone())));
    }

    /// ONE sends the files to `to`.
    fn send(&mut self, to: usize) -> (Id, Ends) {
        self.has(ONE);
        let (ends, end) = end();
        let (now, to, media) = (self.g.now, self.g.ids[to], self.media.clone());
        (self.g.member(ONE).send_files(now, to, &media, end).unwrap(), ends)
    }

    /// The offers that came to `device` since the last look.
    fn offers(&mut self, device: usize) -> Vec<(Id, Purpose, Arc<Manifest>)> {
        let source = self.g.ids[ONE];
        let offer = |e| match e {
            Event::Offer { from, id, purpose, media } => {
                assert_eq!(from, source);
                Some((id, purpose, media))
            }
            _ => None,
        };
        std::mem::take(&mut self.g.events[device]).into_iter().filter_map(offer).collect()
    }

    fn says(&mut self, device: usize, id: Id, how: Arrived) {
        let (now, source) = (self.g.now, self.g.ids[ONE]);
        self.g.member(device).arrived(now, source, id, how).unwrap();
    }

    /// The device asks for all files.
    fn fetch(&mut self, device: usize, basket: Basket) -> Basket {
        let items = self.files.iter().map(|f| Item { sha256: sha256(f), size: f.len() as u64 }).collect();
        let (now, source) = (self.g.now, self.g.ids[ONE]);
        self.g.member(device).fetch(now, source, items, Box::new(basket.clone()));
        basket
    }

    fn whole(&self, basket: &Basket) {
        assert_eq!(basket.ended(), Some(Ok(())), "{}", self.g.log(TWO));
        assert!(basket.0.lock().unwrap().0 == self.files);
    }

    /// The source and the device that asks do a little.
    fn steps(&mut self) {
        let now = self.g.now;
        for _ in 0..4 {
            for d in [TWO, ONE] {
                self.g.member(d).drive(now).unwrap();
            }
        }
    }

    fn asked(&self, device: usize) -> usize {
        *self.shelves[device].1.lock().unwrap()
    }
}

#[test]
fn files_are_offered_and_come_when_the_device_asks() {
    let mut f = Folder::new(&[3 << 20, 1, 63 << 10, (63 << 10) + 1, 300]);
    let (id, e) = f.send(TWO);
    f.g.settle();
    assert_eq!(f.offers(TWO), [(id, Purpose::Files, f.media.clone())]);
    assert_eq!(f.offers(HOST), [], "they are for one device");
    assert_eq!((f.asked(ONE), ends(&e)), (0, None), "the content comes only when asked for");

    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    f.whole(&basket);
    // It reads 64 KiB at a time, and the last packet of a file on its own.
    assert!((52..=60).contains(&f.asked(ONE)), "{}", f.asked(ONE));
    assert_eq!(f.asked(HOST), 0);
    assert_eq!(ends(&e), None, "nobody said yet that they are saved");
    f.says(TWO, id, Arrived::Saved);
    f.g.settle();
    assert_eq!(ends(&e), Some(Outcome::Done));

    // Once it ended, nothing of it is given any more, and nothing at any time to
    // a device that it is not for.
    let asked = f.asked(ONE);
    for d in [TWO, HOST] {
        let basket = f.fetch(d, Basket::default());
        f.g.settle();
        assert_eq!(basket.code(), "clip/away", "device {d}");
    }
    assert_eq!(f.asked(ONE), asked);
}

/// The one that they are for gets them; another device that knows their
/// SHA-256 does not, while the offer lives.
#[test]
fn files_are_given_to_nobody_else() {
    let mut f = Folder::new(&[300]);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(HOST, Basket::default());
    f.g.settle();
    assert_eq!((basket.code().as_str(), f.asked(ONE)), ("clip/away", 0));
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    f.whole(&basket);
}

/// How the files arrived there is what the person hears.
#[test]
fn the_sender_hears_how_the_files_arrived() {
    let other = |word: &str, reason: &str| Outcome::Refused { word: word.into(), reason: reason.into() };
    for (how, ended) in [
        (Arrived::Damaged, other("", "the files did not come whole")),
        (Arrived::Failed, other("", "the device could not get or save the files")),
        (Arrived::NoRoom, other(NO_ROOM, "")),
    ] {
        let mut f = Folder::new(&[300]);
        let (id, e) = f.send(TWO);
        f.g.settle();
        f.says(TWO, id, how);
        f.g.settle();
        assert_eq!(ends(&e), Some(ended));
    }
    // Each word goes once: one that is lost does not come, and nobody knows.
    let mut f = Folder::new(&[300]);
    let (id, e) = f.send(TWO);
    f.g.settle();
    f.g.net.lose(2);
    f.says(TWO, id, Arrived::Saved);
    f.g.pass(61_000);
    assert_eq!(ends(&e), Some(Outcome::Unknown));
    // A device that says nothing is waited for a minute from the last part.
    let (_, e) = f.send(TWO);
    f.g.settle();
    f.g.pass(50_000);
    let basket = f.fetch(TWO, Basket::default());
    f.g.pass(59_000);
    f.whole(&basket);
    assert_eq!(ends(&e), None);
    f.g.pass(2_000);
    assert_eq!(ends(&e), Some(Outcome::Unknown));
}

/// A device that does not save files, has its exchange off, or takes no so
/// large ones, refuses with the reason. One that is not there is not reached.
#[test]
fn a_device_that_takes_no_files_says_why() {
    let word = |e: &Ends| match ends(e) {
        Some(Outcome::Refused { word, .. }) => word,
        other => panic!("{other:?}"),
    };
    let mut f = Folder::new(&[300, 800]);
    let now = f.g.now;
    f.g.member(TWO).most_files(1_099, 0);
    let (_, large) = f.send(TWO);
    f.g.settle();
    f.g.member(TWO).most_files(1_100, 0);
    let (_, fits) = f.send(TWO);
    f.g.settle();
    assert_eq!((word(&large).as_str(), ends(&fits), f.offers(TWO).len()), (TOO_LARGE, None, 1));
    f.g.member(TWO).takes_files(now, false);
    let (_, none) = f.send(TWO);
    f.g.settle();
    assert_eq!(word(&none), NO_FILES);
    f.g.member(TWO).takes_files(now, true);
    f.g.member(TWO).turn(now, Some(Off::default())).unwrap();
    let (_, off) = f.send(TWO);
    f.g.settle();
    assert_eq!((word(&off).as_str(), f.offers(TWO).len()), (SYNC_OFF, 0));
    f.g.stop(HOST);
    let (_, away) = f.send(HOST);
    f.g.pass(8_000);
    assert_eq!(ends(&away), Some(Outcome::Away));
}

/// An image or files that a person copies stay on the device.
#[test]
fn a_copy_of_files_goes_to_nobody() {
    let mut f = Folder::new(&[300]);
    let now = f.g.now;
    f.g.copy(HOST, "a text");
    f.g.settle();
    f.g.now += 1_000;
    let copy = Content { media: Some(f.media.clone()), ..plain("file 0") };
    f.g.member(ONE).copy(now + 1_000, copy).unwrap();
    f.g.pass(60_000);
    assert_eq!(f.g.shown(TWO).as_deref(), Some("a text"));
    assert!(!f.g.member(ONE).unsent(), "nobody missed it");
    let held = format!("{:?}", f.g.member(ONE).current().unwrap());
    assert!(held.contains("parts: 2") && !held.contains("file 0"), "no name of a file is printed: {held}");
    f.g.pass(300_000);
    assert!(f.g.member(ONE).current().unwrap().media.is_none(), "after its lifetime it is gone");
}

/// The files of a paste come first. The command follows once they are there, and
/// its answer says how the paste ended.
#[test]
fn files_are_pasted_once_they_are_there() {
    let mut f = Folder::new(&[300, 100 << 10]);
    f.has(ONE);
    let (e, end) = end();
    let (now, two, media) = (f.g.now, f.g.ids[TWO], f.media.clone());
    // It is no file sent to this device: one that saves none pastes it.
    f.g.member(TWO).takes_files(now, false);
    f.g.settle();
    let id = f.g.member(ONE).paste_files(now, two, &media, true, end).unwrap();
    f.g.settle();
    assert_eq!(f.offers(TWO), [(id, Purpose::Paste, media)]);
    let basket = f.fetch(TWO, Basket::default());
    // They take longer than a command may be under way.
    f.g.pass(20_000);
    f.whole(&basket);
    assert!(!f.g.events[TWO].iter().any(|e| matches!(e, Event::Order { .. })), "nobody said that they are there");
    f.says(TWO, id, Arrived::Saved);
    f.g.settle();
    let events = std::mem::take(&mut f.g.events[TWO]);
    let [Event::Order { request, order, .. }] = events.as_slice() else { panic!("{events:?}") };
    assert_eq!(*order, Order::Paste(Paste { what: What::Offer(id), hidden: false, typed: false, enter: true }));
    assert_eq!(ends(&e), None);
    let now = f.g.now;
    f.g.member(TWO).ordered(now, *request, &Outcome::Done).unwrap();
    f.g.settle();
    assert_eq!(ends(&e), Some(Outcome::Done));
}

impl Folder {
    /// How much of what ONE sends is there, of each offer.
    fn going(&mut self) -> Vec<(Id, u64, u64)> {
        self.g.member(ONE).going().map(|g| (g.id, g.done, g.total)).collect()
    }
}

/// While files go, the sender knows how much of them is there: never more than the
/// device has, never less than before, and all of it only when it has all.
#[test]
fn the_sender_knows_how_far_its_files_are() {
    let mut f = Folder::new(&[3 << 20, 5_000, 0]);
    assert_eq!(f.going(), []);
    // The same content twice goes once.
    let mut again = Manifest::clone(&f.media);
    again.parts.push(Part { path: "the same.bin".into(), ..again.parts[1].clone() });
    again.size += 3 << 20;
    f.media = Arc::new(again);
    let (id, e) = f.send(TWO);
    let total = (3 << 20) + 5_000;
    f.g.settle();
    assert_eq!(f.going(), [(id, 0, total)], "it asked for nothing yet");
    let items = f.files[..2].iter().map(|f| Item { sha256: sha256(f), size: f.len() as u64 }).collect();
    let (now, source, basket) = (f.g.now, f.g.ids[ONE], Basket::default());
    f.g.member(TWO).fetch(now, source, items, Box::new(basket.clone()));
    let mut seen = vec![0];
    while basket.ended().is_none() {
        // One that goes away for a while still has what it had.
        if seen.len() == 6 {
            f.g.path(ONE, false);
            f.g.pass(5_000);
            f.g.path(ONE, true);
            f.g.settle();
        }
        f.g.now += 1;
        for d in [TWO, ONE] {
            let now = f.g.now;
            f.g.member(d).drive(now).unwrap();
        }
        let [(_, done, _)] = f.going()[..] else { panic!("{:?}", f.going()) };
        assert!(done >= *seen.last().unwrap(), "it fell: {seen:?}, {done}");
        // The short one goes in the answer, and waits there for the one before it.
        let came = basket.length() as u64;
        assert!(done <= came + 5_000, "{done} of {came} that came");
        if done > *seen.last().unwrap() {
            seen.push(done);
        }
        assert!(f.g.now < now + 60_000, "it does not end: {seen:?}");
    }
    assert!(seen.len() > 5, "{seen:?}");
    f.g.settle();
    assert_eq!(f.going(), [(id, total, total)]);
    f.says(TWO, id, Arrived::Saved);
    f.g.settle();
    assert_eq!((f.going(), ends(&e)), (vec![], Some(Outcome::Done)));
}

/// What goes to one device says nothing of what goes to another, and what another asks
/// for anew does not go back.
#[test]
fn each_offer_has_its_own_count() {
    let mut f = Folder::new(&[20_000, 300]);
    let (to_two, _) = f.send(TWO);
    let (to_host, _) = f.send(HOST);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.g.pass(1_000);
    f.whole(&basket);
    assert_eq!(f.going(), [(to_two, 20_300, 20_300), (to_host, 0, 20_300)]);
    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    assert_eq!(f.going()[0].1, 20_300);
    f.g.pass(1_000);
    f.whole(&basket);
    f.says(TWO, to_two, Arrived::Failed);
    f.g.settle();
    assert_eq!(f.going(), [(to_host, 0, 20_300)]);
}

/// The same files go to two devices: what either has counts for it alone, whichever
/// offer was first.
#[test]
fn the_same_files_count_for_the_device_that_has_them() {
    let mut f = Folder::new(&[20_000, 300]);
    let (to_two, _) = f.send(TWO);
    let (to_host, _) = f.send(HOST);
    f.g.settle();
    let basket = f.fetch(HOST, Basket::default());
    f.g.pass(1_000);
    f.whole(&basket);
    assert_eq!(f.going(), [(to_two, 0, 20_300), (to_host, 20_300, 20_300)]);
    // The second device takes only the short one.
    let item = Item { sha256: sha256(&f.files[1]), size: 300 };
    let (now, source) = (f.g.now, f.g.ids[ONE]);
    f.g.member(TWO).fetch(now, source, vec![item], Box::new(Basket::default()));
    f.g.pass(1_000);
    assert_eq!(f.going(), [(to_two, 300, 20_300), (to_host, 20_300, 20_300)]);
}

/// Many small files do not wait for each other.
#[test]
fn many_small_files_come_together() {
    let mut f = Folder::new(&[40; 700]);
    f.send(TWO);
    f.g.settle();
    assert_eq!(f.offers(TWO)[0].2, f.media);
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    f.whole(&basket);
}

/// Many programs asking at once wait for each other, and all get it.
#[test]
fn a_device_gives_only_so_much_at_once() {
    let mut f = Folder::new(&[40; 100]);
    f.send(TWO);
    f.g.settle();
    let baskets: Vec<Basket> = (0..6).map(|_| f.fetch(TWO, Basket::default())).collect();
    f.g.pass(50_000);
    baskets.iter().for_each(|b| f.whole(b));
}

/// The longest list there is, of 10,000 files with long names, comes whole; one
/// more is refused where it is sent.
#[test]
fn ten_thousand_files_go_at_once() {
    let mut f = Folder::new(&[0; 9_999]);
    let mut media = (*f.media).clone();
    for p in &mut media.parts {
        p.path = p.path.replacen("a folder", &"x".repeat(100), 1);
    }
    f.media = Arc::new(media);
    let (id, e) = f.send(HOST);
    f.g.settle();
    assert_eq!(f.offers(HOST), [(id, Purpose::Files, f.media.clone())]);
    assert_eq!(ends(&e), None);
    let mut media = (*f.media).clone();
    media.parts.push(Part { path: "one more".into(), sha256: Some(sha256(b"").to_vec()), ..Default::default() });
    let (now, to, (_, end)) = (f.g.now, f.g.ids[HOST], end());
    let e = f.g.member(ONE).send_files(now, to, &media, end).unwrap_err();
    assert_eq!((e.code().as_str(), e.kind()), ("clip/names", Kind::Refused));
}

/// A list names each file in a document of its own; whatever else comes is no
/// list, and what no device can save is none either.
#[test]
fn a_list_reads_as_it_was_written() {
    let f = Folder::new(&[10, 0, 300]);
    let list = write_list(&f.media).unwrap();
    assert_eq!(read_list(&list).as_ref(), Some(&*f.media));
    for at in 0..list.len() {
        let mut other = list.clone();
        other[at] ^= 0x41;
        // It reads as another list, or not at all.
        assert_ne!(read_list(&other).as_ref(), Some(&*f.media), "byte {at}");
        assert_eq!(read_list(&list[..at]), None, "{at} bytes");
    }
}

#[test]
fn a_source_that_goes_is_waited_for() {
    let mut f = Folder::new(&[600 << 10, 5_000]);
    f.send(TWO);
    f.g.settle();
    f.g.path(ONE, false);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.g.pass(10_000);
    f.g.path(ONE, true);
    f.g.pass(1_000);
    f.whole(&basket);
    // For so long and no longer.
    f.g.path(ONE, false);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.g.pass(29_000);
    assert_eq!(basket.ended(), None);
    f.g.pass(2_000);
    let e = basket.ended().unwrap().unwrap_err();
    assert_eq!((e.code().as_str(), e.kind()), ("clip/away", Kind::Failed));
}

/// Lost packets go again in the same transfer, and nothing else does.
#[test]
fn only_the_lost_packets_go_again() {
    let mut f = Folder::new(&[12 << 20]);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    let before = f.g.net.sent();
    for lost in [1, 7, 40] {
        f.steps();
        assert_eq!(basket.ended(), None);
        f.g.net.lose(lost);
        f.steps();
        f.g.net.lose(0);
    }
    // A transfer that is quiet for 5 seconds begins anew, which is not needed here.
    f.g.pass(4_000);
    f.whole(&basket);
    let sent = f.g.net.sent() - before;
    // 12,288 packets of the file, a word on every 64, what was lost, and the few
    // messages around it. The bus has two messages for each such word.
    assert!((12_288..12_288 + 2 * 192 + 48 + 200).contains(&sent), "{sent} messages");
}

/// The last packet of a transfer ends it, so it goes when all the others are
/// there: wherever one of them was lost, it goes again alone.
#[test]
fn the_last_packet_waits_for_all_the_others() {
    for (lost, at) in [("the first", 0), ("one in the middle", 20), ("the last that went", 28)] {
        let mut f = Folder::new(&[30 << 10]);
        f.send(TWO);
        f.g.settle();
        let basket = f.fetch(TWO, Basket::default());
        // The question, the transfer in which the file comes, and that it is known.
        for d in [TWO, ONE, TWO] {
            let now = f.g.now;
            f.g.member(d).drive(now).unwrap();
        }
        f.g.net.hold();
        let now = f.g.now;
        f.g.member(ONE).drive(now).unwrap();
        let sent = f.g.net.take_held();
        assert_eq!(sent.len(), 29, "{lost}: the 30 packets of the file without the last");
        f.g.net.release(false);
        sent.iter().enumerate().filter(|(i, _)| *i != at).for_each(|(_, m)| f.g.net.deliver(m));
        let before = f.g.net.sent();
        // Sooner than a transfer that is quiet begins anew.
        f.g.pass(4_000);
        f.whole(&basket);
        // The lost one, the last one, and what the device says about them.
        let again = f.g.net.sent() - before;
        assert!(again < 12, "{lost}: {again} messages");
    }
}

/// After the end of a transfer the next one brings only what is missing: the
/// group changes, the source goes and comes, or it begins again.
#[test]
fn after_the_end_of_a_transfer_only_the_rest_comes() {
    let mut f = Folder::new(&[12 << 20]);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    let came = basket.length();
    assert!(came > 0 && basket.ended().is_none(), "{came}");
    f.g.path(ONE, false);
    f.g.pass(5_000);
    assert_eq!(basket.ended(), None);
    let (asked, came) = (f.asked(ONE), basket.length());
    assert!(came < 12 << 20);
    f.g.path(ONE, true);
    f.g.pass(6_000);
    f.whole(&basket);
    let rest = ((12 << 20) - came).div_ceil(64 << 10);
    assert!(f.asked(ONE) - asked <= rest + 2, "{} reads for {rest} times 64 KiB", f.asked(ONE) - asked);
}

/// The network is cut in the middle of a file, and for 15 seconds nobody knows:
/// the way is still there, and nothing comes.
#[test]
fn a_file_goes_on_after_the_network_was_cut() {
    let mut f = Folder::new(&[12 << 20]);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    f.g.net.lose(usize::MAX);
    f.g.pass(15_500);
    f.g.path(ONE, false);
    f.g.net.lose(0);
    f.g.pass(3_000);
    assert_eq!(basket.ended(), None);
    f.g.path(ONE, true);
    f.g.pass(10_000);
    f.whole(&basket);
}

/// The group owner removes another device while a file goes: the transfers of
/// the group before are over, and the file comes whole all the same.
#[test]
fn a_file_outlives_a_change_of_the_group() {
    let mut g = Group::with(&[HOST, ONE, TWO]);
    g.change_owner_key(1);
    g.start(HOST).unwrap();
    g.pass(60_000);
    let mut f = Folder::of(g, &[12 << 20]);
    let (id, e) = f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    let (asked, came) = (f.asked(ONE), basket.length());
    assert!(came > 0 && basket.ended().is_none(), "{came}");
    f.g.remove(OUTSIDE).unwrap();
    f.g.pass(20_000);
    assert!(!f.g.listed(OUTSIDE));
    f.whole(&basket);
    let rest = ((12 << 20) - came).div_ceil(64 << 10);
    assert!(f.asked(ONE) - asked <= rest + 9, "{} reads for {rest} times 64 KiB", f.asked(ONE) - asked);
    f.says(TWO, id, Arrived::Saved);
    f.g.settle();
    assert_eq!(ends(&e), Some(Outcome::Done));
}

/// The device that sends begins again: it offers nothing any more, and the
/// other one hears soon that the files do not come.
#[test]
fn a_source_that_begins_again_gives_nothing() {
    let mut f = Folder::new(&[12 << 20]);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    assert_eq!(basket.ended(), None);
    f.g.start(ONE).unwrap();
    let (now, shelf) = (f.g.now, f.shelves[ONE].clone());
    f.g.member(ONE).gives(Box::new(shelf));
    f.g.member(ONE).takes_files(now, true);
    f.g.pass(15_000);
    assert_eq!(basket.code(), "clip/away");
}

/// The devices are in different networks.
fn over_servers(f: &mut Folder, tier: Tier) {
    f.g.office.takes(tier);
    for d in [HOST, ONE, TWO] {
        f.g.internet(d);
    }
    f.g.pass(5_000);
    for d in [HOST, ONE, TWO] {
        f.g.away(d, true);
    }
    f.g.pass(180_000);
}

/// A server without a limit passes files on and keeps nothing of them.
#[test]
fn files_go_over_a_server_without_a_limit() {
    let mut f = Folder::new(&[3 << 20, 300]);
    over_servers(&mut f, Tier::OWN);
    let (id, e) = f.send(TWO);
    f.g.settle();
    assert_eq!(f.offers(TWO).len(), 1, "{}", f.g.log(ONE));
    let (_, kept) = f.g.office.put();
    let basket = f.fetch(TWO, Basket::default());
    f.g.pass(20_000);
    f.whole(&basket);
    f.says(TWO, id, Arrived::Saved);
    f.g.settle();
    assert_eq!((ends(&e), f.g.office.put().1), (Some(Outcome::Done), kept));
}

/// A server with a limit takes no files, and the person hears so at once.
#[test]
fn files_do_not_go_over_a_server_with_a_limit() {
    let mut f = Folder::new(&[300]);
    over_servers(&mut f, Tier::NO_PASS);
    f.has(ONE);
    let (e, end) = end();
    let (now, two, media) = (f.g.now, f.g.ids[TWO], f.media.clone());
    let sent = f.g.member(ONE).send_files(now, two, &media, end);
    f.g.settle();
    match (sent, ends(&e)) {
        (Err(Error::NoFiles), None) | (Ok(_), Some(Outcome::NoFiles)) => {}
        other => panic!("{other:?}"),
    }
    assert_eq!(f.offers(TWO), []);
}

/// A device leaves home while a file comes, and its server has a limit: nothing
/// of the file goes there, and the rest comes once it is home again.
#[test]
fn a_file_waits_for_a_way_that_takes_files() {
    let mut f = Folder::new(&[12 << 20]);
    for d in [HOST, ONE, TWO] {
        f.g.internet(d);
    }
    f.g.pass(5_000);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    f.g.away(TWO, true);
    let units = f.g.office.units();
    f.g.pass(15_000);
    assert_eq!(basket.ended(), None, "{}", f.g.log(TWO));
    // The announcements of all, and no file: 12 MiB are 12,288 packets.
    assert!(f.g.office.units() - units < 400, "{} units", f.g.office.units() - units);
    f.g.path(TWO, true);
    f.g.pass(10_000);
    f.whole(&basket);
}

/// A long file does not hold up what else goes between the two.
#[test]
fn other_things_go_beside_a_long_file() {
    let mut f = Folder::new(&[12 << 20]);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    f.g.copy(ONE, "beside it");
    f.steps();
    assert_eq!((f.g.shown(TWO).as_deref(), basket.ended()), (Some("beside it"), None));
    f.g.settle();
    f.whole(&basket);
}

#[test]
fn what_is_not_the_file_is_not_taken() {
    let mut f = Folder::new(&[600 << 10]);
    f.send(TWO);
    f.g.settle();
    let sum = sha256(&f.files[0]);
    // The bytes are others, of the same length.
    f.shelves[ONE].0.lock().unwrap().insert(sum, bytes(600 << 10, 77));
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!(basket.code(), "clip/damaged");
    // Too few.
    f.shelves[ONE].0.lock().unwrap().insert(sum, bytes(1_000, 77));
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!(basket.code(), "clip/away");
    // It is gone.
    let whole = f.shelves[ONE].0.lock().unwrap().remove(&sum).unwrap();
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!(basket.code(), "clip/away");
    // It cannot read it, and says so in its log.
    f.shelves[ONE].0.lock().unwrap().insert(sum, Vec::new());
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!((basket.code().as_str(), whole.len()), ("clip/away", 1_000));
    assert!(f.g.log(ONE).contains("clip/keep") && f.g.log(ONE).contains("read, code 5"), "{}", f.g.log(ONE));
    // This device has no room for it.
    f.has(ONE);
    let basket = f.fetch(TWO, Basket(Arc::default(), Some(300 << 10)));
    f.g.settle();
    assert_eq!(basket.code(), "records/full");
}

/// A device that is there and stays silent is given up after six times.
#[test]
fn a_source_that_does_not_answer_is_not_waited_for_for_ever() {
    let mut f = Folder::new(&[300 << 10]);
    f.send(TWO);
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.g.members[ONE] = None;
    f.g.pass(29_000);
    assert_eq!(basket.ended(), None);
    f.g.pass(2_000);
    assert_eq!(basket.code(), "clip/away");
}

#[test]
fn a_list_the_others_cannot_save_is_refused() {
    let mut f = Folder::new(&[10]);
    let (now, two) = (f.g.now, f.g.ids[TWO]);
    let image = |kind: &str| Part {
        kind: kind.into(),
        size: 10,
        sha256: Some(sha256(&f.files[0]).to_vec()),
        ..Default::default()
    };
    let bad = [
        Manifest { size: 10, parts: vec![image("image/x-other")] },
        Manifest { size: 11, parts: vec![image("image/png")] },
        Manifest { size: 0, parts: vec![Part { path: "CON".into(), dir: true, ..Default::default() }] },
        Manifest { size: 0, parts: vec![Part { path: "a/../b".into(), dir: true, ..Default::default() }] },
        Manifest::default(),
    ];
    for media in bad {
        let e = f.g.member(ONE).send_files(now, two, &media, end().1).unwrap_err();
        assert_eq!((e.code().as_str(), e.kind()), ("clip/names", Kind::Refused));
        let copy = Content { media: Some(Arc::new(media)), ..plain("") };
        assert_eq!(f.g.member(ONE).copy(now, copy).unwrap_err().code(), "clip/names");
    }
    let png = Manifest { size: 10, parts: vec![image("image/png")] };
    f.g.member(ONE).send_files(now, two, &png, end().1).unwrap();
    f.g.settle();
    assert_eq!(*f.offers(TWO)[0].2, png);
}

impl Folder {
    /// `device` has a release: the first file is its signed files, and those that
    /// `archives` names are here.
    fn releases(&mut self, device: usize, channel: u64, archives: &[usize]) -> Release {
        self.has(device);
        let object = |f: &Vec<u8>| Object { sha256: sha256(f), length: f.len() as u64 };
        let archives = archives.iter().map(|n| sha256(&self.files[*n])).collect();
        let release = Release { keys: 1, channel, set: object(&self.files[0]), archives };
        let now = self.g.now;
        self.g.member(device).has_release(now, Some(release.clone()));
        release
    }

    /// The releases that `device` can ask for, and how often it was told of new ones.
    fn told(&mut self, device: usize) -> (Vec<(usize, Release)>, usize) {
        let ids = self.g.ids;
        let place = |id| ids.iter().position(|d| *d == id).unwrap();
        let all = self.g.member(device).releases().into_iter().map(|(d, r)| (place(d), r)).collect();
        (all, std::mem::take(&mut self.g.events[device]).iter().filter(|e| **e == Event::Release).count())
    }

    /// `device` asks ONE for the file `n`.
    fn fetch_one(&mut self, device: usize, n: usize) -> Basket {
        let (basket, now, source) = (Basket::default(), self.g.now, self.g.ids[ONE]);
        let item = Item { sha256: sha256(&self.files[n]), size: self.files[n].len() as u64 };
        self.g.member(device).fetch(now, source, vec![item], Box::new(basket.clone()));
        basket
    }
}

/// Every device hears which release another one has, and gets what that one
/// named, and nothing else that lies there.
#[test]
fn a_release_is_given_to_whoever_asks_and_nothing_beside_it() {
    let mut f = Folder::new(&[8_000, 700_000, 500]);
    assert_eq!(f.told(TWO), (vec![], 0));
    let release = f.releases(ONE, 7, &[1]);
    f.g.settle();
    for d in [HOST, TWO] {
        assert_eq!(f.told(d), (vec![(ONE, release.clone())], 1), "device {d}");
        for (n, whole) in [(0, true), (1, true), (2, false)] {
            let basket = f.fetch_one(d, n);
            f.g.settle();
            match whole {
                true => assert!(basket.0.lock().unwrap().0 == f.files[n..=n], "{n}: {:?}", basket.ended()),
                false => assert_eq!(basket.code(), "clip/away", "{n}"),
            }
        }
    }
    // The same again is no news, and a newer one is; the older one is given no more.
    f.releases(ONE, 7, &[1]);
    f.g.pass(5_000);
    assert_eq!(f.told(TWO).1, 0);
    let release = f.releases(ONE, 8, &[]);
    f.g.settle();
    assert_eq!(f.told(TWO), (vec![(ONE, release)], 1));
    let basket = f.fetch_one(TWO, 1);
    f.g.settle();
    assert_eq!(basket.code(), "clip/away");
    let now = f.g.now;
    f.g.member(ONE).has_release(now, None);
    f.g.settle();
    assert_eq!(f.told(TWO), (vec![], 0));
}

/// A device that goes is not asked, and what it has is news again once it is back.
#[test]
fn a_release_comes_only_from_a_device_that_is_there() {
    let mut f = Folder::new(&[8_000]);
    let release = f.releases(ONE, 7, &[]);
    f.g.settle();
    assert_eq!(f.told(TWO).1, 1);
    f.g.path(ONE, false);
    f.g.pass(5_000);
    assert_eq!(f.told(TWO), (vec![], 0));
    f.g.path(ONE, true);
    f.g.pass(5_000);
    assert_eq!(f.told(TWO), (vec![(ONE, release)], 1), "{}", f.g.log(TWO));
}

/// A release goes over the servers that files go over, and over no other.
#[test]
fn a_release_goes_over_a_server_without_a_limit_only() {
    for (tier, goes) in [(Tier::OWN, true), (Tier::NO_PASS, false)] {
        let mut f = Folder::new(&[8_000, 300_000]);
        over_servers(&mut f, tier);
        let release = f.releases(ONE, 7, &[1]);
        f.g.pass(5_000);
        let want = if goes { (vec![(ONE, release)], 1) } else { (vec![], 0) };
        assert_eq!(f.told(TWO), want, "{tier:?}: {}", f.g.log(TWO));
        let asked = f.asked(ONE);
        let basket = f.fetch_one(TWO, 1);
        f.g.pass(20_000);
        assert_eq!((basket.length() > 0, f.asked(ONE) > asked), (goes, goes), "{tier:?}");
    }
}
