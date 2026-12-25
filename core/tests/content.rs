// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files between the devices of the test group: a copy lists them,
//! and a device that wants them asks for one range after another.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use cbb_core::bus::content::{Contents, Item, Sink};
use cbb_core::bus::error::{Error, Kind};
use cbb_core::bus::member::Event;
use cbb_core::bus::message::{Id, MAX_ALT_TEXT};
use cbb_core::bus::records::RecordError;
use cbb_core::bus::switch::Off;
use cbb_core::bytes::sha256;
use cbb_core::media::{Manifest, Part};
use group::{Group, HOST, ONE, TWO};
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

struct Folder {
    g: Group<'static>,
    shelves: [Shelf; 4],
    files: Vec<Vec<u8>>,
    media: Arc<Manifest>,
}

impl Folder {
    /// The group, with files of these lengths on the device ONE.
    fn new(lengths: &[usize]) -> Folder {
        let mut g = Group::with(&[HOST, ONE, TWO]);
        let shelves: [Shelf; 4] = Default::default();
        for d in [HOST, ONE, TWO] {
            g.member(d).gives(Box::new(shelves[d].clone()));
        }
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

    fn copy(&mut self) -> Id {
        self.has(ONE);
        let now = self.g.now;
        self.g.member(ONE).media(now, Zeroizing::default(), self.media.clone()).unwrap()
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
fn files_are_listed_and_come_when_a_device_asks() {
    let mut f = Folder::new(&[3 << 20, 1, 255 << 10, (255 << 10) + 1, 300]);
    let id = f.copy();
    f.g.settle();
    assert_eq!(f.g.arrived(TWO), [id]);
    let held = f.g.member(TWO).current().unwrap().clone();
    assert_eq!((held.media.as_ref(), held.text.as_ref().map(|t| t.len())), (Some(&f.media), Some(0)));
    let shown = format!("{held:?}");
    assert!(shown.contains("parts: 6") && !shown.contains("file 0"), "no name of a file is printed: {shown}");
    assert_eq!(f.asked(ONE), 0, "the content comes only when asked for");

    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    f.whole(&basket);
    assert_eq!((f.asked(ONE), f.asked(HOST)), (13 + 1 + 1 + 2 + 1, 0));

    // After its lifetime nothing of it is left in the core.
    f.g.pass(300_000);
    assert!(f.g.member(TWO).current().unwrap().media.is_none());
}

/// Ten thousand small files do not wait for each other.
#[test]
fn many_small_files_come_together() {
    let mut f = Folder::new(&[40; 900]);
    f.copy();
    f.g.settle();
    assert_eq!(f.g.member(TWO).current().unwrap().media.as_ref(), Some(&f.media));
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    f.whole(&basket);
}

/// Many programs asking at once wait for each other, and all get it.
#[test]
fn a_device_gives_only_so_much_at_once() {
    let mut f = Folder::new(&[40; 100]);
    f.copy();
    f.g.settle();
    let baskets: Vec<Basket> = (0..6).map(|_| f.fetch(TWO, Basket::default())).collect();
    f.g.pass(100_000);
    baskets.iter().for_each(|b| f.whole(b));
    // Nothing has no ranges, so a device that asks for one is refused.
    f.files = vec![Vec::new()];
    f.has(ONE);
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!(basket.code(), "clip/away");
}

/// A list too long for a short message goes on the protocol of the content.
#[test]
fn a_long_list_goes_whole() {
    let mut f = Folder::new(&[0; 9_000]);
    let mut media = (*f.media).clone();
    for p in &mut media.parts {
        p.path = p.path.replacen("a folder", &"x".repeat(150), 1);
    }
    f.media = Arc::new(media);
    let id = f.copy();
    f.g.settle();
    assert_eq!(f.g.arrived(HOST), [id]);
    assert_eq!(f.g.member(HOST).current().unwrap().media.as_ref(), Some(&f.media));
}

#[test]
fn another_device_gives_what_the_source_no_longer_can() {
    let mut f = Folder::new(&[600 << 10, 5_000]);
    f.copy();
    f.g.settle();
    f.g.path(ONE, false);
    f.g.settle();
    // The host has the list alone, and says so. The source may come back.
    let basket = f.fetch(TWO, Basket::default());
    f.g.pass(29_000);
    assert_eq!(basket.ended(), None);
    f.g.pass(2_000);
    let e = basket.ended().unwrap().unwrap_err();
    assert_eq!((e.code().as_str(), e.kind()), ("clip/away", Kind::Failed));

    f.has(HOST);
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    f.whole(&basket);
    assert!(f.asked(HOST) >= 4);

    // The source comes back while it is waited for.
    f.shelves[HOST].0.lock().unwrap().clear();
    let basket = f.fetch(TWO, Basket::default());
    f.g.pass(10_000);
    f.g.path(ONE, true);
    f.g.pass(1_000);
    f.whole(&basket);
}

/// Loss, a source that goes and comes, one that starts again: what came stays,
/// and the rest is asked for again.
#[test]
fn troubles_on_the_way_cost_only_what_was_on_it() {
    let mut f = Folder::new(&[12 << 20]);
    f.copy();
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    let mut before = 0;
    for lost in [1, 40, 300] {
        f.steps();
        let came = basket.length();
        assert!(came > before && basket.ended().is_none(), "{lost}: {came} after {before}");
        before = came;
        // Then nothing more comes until it is asked for again.
        f.g.net.lose(lost);
        f.g.settle();
        f.g.net.lose(0);
        assert_eq!(basket.ended(), None, "{lost}");
        f.g.now += 5_000;
    }
    f.g.pass(6_000);
    f.whole(&basket);

    let basket = f.fetch(TWO, Basket::default());
    f.steps();
    let before = basket.length();
    assert!(before > 0 && basket.ended().is_none(), "it began: {before}");
    f.g.start(ONE).unwrap();
    f.g.member(ONE).gives(Box::new(f.shelves[ONE].clone()));
    let asked = f.asked(ONE);
    f.g.pass(10_000);
    f.whole(&basket);
    assert!(f.asked(ONE) - asked < 49, "what came is not asked for again");
}

#[test]
fn what_is_not_the_file_is_not_taken() {
    let mut f = Folder::new(&[600 << 10]);
    f.copy();
    f.g.settle();
    let sum = sha256(&f.files[0]);
    // The bytes are others, of the same length.
    f.shelves[ONE].0.lock().unwrap().insert(sum, bytes(600 << 10, 77));
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!(basket.code(), "clip/damaged");
    // Too few: the device does not have it.
    f.shelves[ONE].0.lock().unwrap().insert(sum, bytes(1_000, 77));
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!(basket.code(), "clip/away");
    // It cannot read it, and says so in its log.
    f.shelves[ONE].0.lock().unwrap().insert(sum, Vec::new());
    let basket = f.fetch(TWO, Basket::default());
    f.g.settle();
    assert_eq!(basket.code(), "clip/away");
    assert!(f.g.log(ONE).contains("clip/keep") && f.g.log(ONE).contains("read, code 5"), "{}", f.g.log(ONE));
    // This device has no room for it.
    f.has(ONE);
    let basket = f.fetch(TWO, Basket(Arc::default(), Some(300 << 10)));
    f.g.settle();
    assert_eq!(basket.code(), "records/full");
}

/// A device with its exchange off gives nothing, and one that stays silent is
/// given up after three times.
#[test]
fn a_source_that_does_not_answer_is_not_waited_for_for_ever() {
    let mut f = Folder::new(&[300 << 10]);
    f.copy();
    f.g.settle();
    let basket = f.fetch(TWO, Basket::default());
    f.g.members[ONE] = None;
    f.g.pass(14_000);
    assert_eq!(basket.ended(), None);
    f.g.pass(2_000);
    assert_eq!(basket.code(), "clip/away");

    let mut f = Folder::new(&[300 << 10]);
    f.copy();
    f.g.settle();
    let now = f.g.now;
    let basket = f.fetch(TWO, Basket::default());
    f.g.member(TWO).drive(now).unwrap();
    f.g.member(ONE).turn(now, Some(Off::default())).unwrap();
    f.g.pass(31_000);
    assert_eq!(basket.code(), "clip/away");
}

#[test]
fn a_list_the_others_cannot_save_is_refused() {
    let mut f = Folder::new(&[10]);
    let now = f.g.now;
    let image = |kind: &str| Part {
        kind: kind.into(),
        size: 10,
        sha256: Some(sha256(&f.files[0]).to_vec()),
        ..Default::default()
    };
    let png = Arc::new(Manifest { size: 10, parts: vec![image("image/png")] });
    let bad = [
        Manifest { size: 10, parts: vec![image("image/x-other")] },
        Manifest { size: 11, parts: vec![image("image/png")] },
        Manifest { size: 0, parts: vec![Part { path: "CON".into(), dir: true, ..Default::default() }] },
        Manifest { size: 0, parts: vec![Part { path: "a/../b".into(), dir: true, ..Default::default() }] },
        Manifest::default(),
    ];
    for media in bad {
        let e = f.g.member(ONE).media(now, Zeroizing::default(), Arc::new(media)).unwrap_err();
        assert_eq!((e.code().as_str(), e.kind()), ("clip/names", Kind::Refused));
    }
    let long = Zeroizing::new("x".repeat(MAX_ALT_TEXT + 1));
    assert_eq!(f.g.member(ONE).media(now, long, png.clone()).unwrap_err().code(), "clip/too_long");
    let text = Zeroizing::new("what it shows".to_owned());
    f.g.member(ONE).media(now, text.clone(), png.clone()).unwrap();
    f.g.settle();
    let held = f.g.member(HOST).current().unwrap();
    assert_eq!((held.text.as_ref(), held.media.as_ref()), (Some(&text), Some(&png)));
    assert!(f.g.events[HOST].iter().any(|e| matches!(e, Event::Arrived(_))));
}
