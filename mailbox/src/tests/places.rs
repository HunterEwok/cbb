// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The copies of groups: rights, notes, the next place, and what a stop
//! leaves.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use proptest::prelude::*;

use super::*;
use crate::gate::What;
use crate::limits::{NOTE_MAX, PLACE_CHARGE, PLACE_LIFE};

/// A place with its two tokens.
#[derive(Clone, Copy)]
struct At(u8);

impl At {
    fn put(self) -> Token {
        Token::new([self.0 ^ 0x55; 32])
    }

    fn mover(self) -> Token {
        Token::new([self.0 ^ 0xaa; 32])
    }

    fn path(self, note: &str) -> String {
        format!("/cbb/1/group/{}{note}", hex(&[self.0; 32]))
    }

    /// The place in place of the entry, with one of its tokens.
    fn entry(self, t: &Token) -> String {
        format!("{}.{}", hex(&[self.0; 32]), hex(&**t))
    }
}

/// What a get says: the copy, `began` and `used`, each with its ID.
#[derive(Debug, Default, PartialEq, Eq, Clone)]
struct Seen {
    copy: Option<(Vec<u8>, String)>,
    lay: Option<u64>,
    began: Option<(Vec<u8>, String)>,
    used: Option<(Vec<u8>, String)>,
}

impl Seen {
    fn of(r: &Reply) -> Seen {
        let v = r.cbor();
        let part = |k| {
            let b = v.get(k)?.as_bytes()?.to_vec();
            Some((b, tag(v.get(k + 1).unwrap().as_bytes().unwrap())))
        };
        Seen { copy: part(0), lay: r.number(2), began: part(3), used: part(5) }
    }
}

fn tag(id: &[u8]) -> String {
    format!("\"{}\"", hex(id))
}

/// The ID that a put answers with, or the code.
#[track_caller]
fn id(r: Reply) -> String {
    tag(r.ok().cbor().get(0).unwrap().as_bytes().unwrap())
}

const NEW: (&str, &str) = ("If-None-Match", "*");

/// How many files the server has whose path has this in it.
fn files(w: &World, what: &str) -> usize {
    let dir = w.folder.0.display().to_string();
    w.folder.files().iter().filter(|f| f.trim_start_matches(&dir).contains(what)).count()
}

impl Client {
    /// Asks, and connects anew if the server ends the connection: it does
    /// after a refusal that comes before the body.
    fn req(&mut self, line: &str, token: Option<&Token>, headers: Headers<'_>, body: &[u8]) -> Reply {
        let r = self.ask(line, token, headers, body);
        if r.header("connection") == Some("close") {
            self.tcp = TcpStream::connect(self.tcp.peer_addr().unwrap()).unwrap();
            self.buf.clear();
            self.tls = self.tls.as_ref().map(|_| session(b"http/1.1"));
            assert!(self.tls.is_none() || self.shake());
        }
        r
    }

    fn copy(&mut self, at: At, headers: Headers<'_>, body: &[u8]) -> Reply {
        let mut all = vec![("CBB-Other", hex(&sha256(&*at.mover())))];
        all.extend(headers.iter().map(|(n, v)| (*n, v.to_string())));
        let all: Vec<_> = all.iter().map(|(n, v)| (*n, v.as_str())).collect();
        self.req(&format!("PUT {}", at.path("")), Some(&at.put()), &all, body)
    }

    /// Puts a copy with the entry of the hub.
    fn first(&mut self, at: At, body: &[u8]) -> Reply {
        self.copy(at, &[("CBB-Entry", &hex(&ENTRY))], body)
    }

    fn note(&mut self, at: At, note: &str, on: (&str, &str), body: &[u8]) -> Reply {
        let (other, entry) = (hex(&sha256(&*at.put())), hex(&ENTRY));
        let headers = [("CBB-Other", other.as_str()), ("CBB-Entry", &entry), on];
        self.req(&format!("PUT {}", at.path(note)), Some(&at.mover()), &headers, body)
    }

    fn not_begun(&mut self, at: At, id: &str) -> Reply {
        self.req(&format!("DELETE {}", at.path("/began")), Some(&at.mover()), &[("If-Match", id)], &[])
    }

    fn see(&mut self, at: At) -> Reply {
        self.req(&format!("GET {}", at.path("")), None, &[], &[])
    }

    #[track_caller]
    fn seen(&mut self, at: At) -> Seen {
        Seen::of(&self.see(at).ok())
    }

    fn open_by(&mut self, o: Owner, entry: &str) -> Reply {
        self.req(&format!("PUT {}", o.path()), Some(&o.secret()), &[("CBB-Entry", entry)], &[])
    }
}

#[test]
fn a_copy_goes_in_and_out() {
    let w = World::hub();
    let s = w.start();
    let (at, mut c) = (At(1), Client::to(&s));
    assert_eq!(c.see(at).code(), "group/none");
    let about = c.ask("GET /cbb/1/server", None, &[], &[]).ok();
    assert_eq!(about.number(2), Some(w.totals.group));
    let one = id(c.first(at, b"one"));
    w.clock.pass(5000);
    let seen = Seen { copy: Some((b"one".to_vec(), one.clone())), lay: Some(5), ..Seen::default() };
    assert_eq!(c.seen(at), seen);
    // From now on the token alone gives the right, and each put replaces.
    let two = id(c.req(&format!("PUT {}", at.path("")), Some(&at.put()), &[], b"two"));
    assert_eq!(c.copy(at, &[("If-Match", &one)], b"late").code(), "group/changed");
    assert_eq!(c.copy(at, &[NEW], b"late").code(), "group/changed");
    let three = id(c.copy(at, &[("If-Match", &two)], b"three"));
    assert_eq!(c.seen(at).copy, Some((b"three".to_vec(), three)));
    assert_eq!(s.counts(), [0, PLACE_CHARGE + 5, 0]);
    assert_eq!(files(&w, "copy-"), 1);
}

/// The copy goes out between the parts of a map, whatever its length.
#[test]
fn a_copy_of_any_length() {
    let w = World::hub();
    let s = w.start();
    let (at, mut c) = (At(1), Client::to(&s));
    let bytes: Vec<u8> = (0..200_000u32).map(|i| ((i * 7) >> 3) as u8).collect();
    c.first(at, b"x").ok();
    c.note(at, "/began", NEW, &bytes[..300]).ok();
    for n in [1, 23, 24, 255, 256, 65_535, 65_536, 200_000] {
        w.clock.pass(1000);
        c.copy(at, &[], &bytes[..n]).ok();
        let seen = c.seen(at);
        assert!(seen.copy.unwrap().0 == bytes[..n] && seen.began.unwrap().0 == bytes[..300], "{n}");
    }
}

#[test]
fn a_new_place_needs_its_right() {
    let w = World::hub();
    let s = w.start();
    let (at, mut c) = (At(1), Client::to(&s));
    let put = format!("PUT {}", at.path(""));
    let (entry, other) = (hex(&ENTRY), hex(&sha256(&*at.mover())));
    assert_eq!(c.copy(at, &[], b"x").code(), "access/entry");
    assert_eq!(c.copy(at, &[("CBB-Entry", &hex(&[9; 32]))], b"x").code(), "access/entry");
    assert_eq!(c.req(&put, Some(&at.put()), &[("CBB-Entry", &entry)], b"x").code(), "request/malformed");
    let unknown = [("CBB-Entry", entry.as_str()), ("CBB-Other", &other), ("If-Match", &tag(&[0; 16]))];
    assert_eq!(c.req(&put, Some(&at.put()), &unknown, b"x").code(), "group/none");
    assert_eq!((s.counts(), files(&w, "groups")), ([0; 3], 0));
    // A note makes it too, and names the token of the host.
    let began = id(c.note(at, "/began", NEW, b"began"));
    c.copy(at, &[], b"copy").ok();
    // Without a copy and a note nothing is there.
    c.not_begun(at, &began).ok();
    assert_eq!(c.seen(at).began, None);
    let other = At(2);
    let began = id(c.note(other, "/began", NEW, b"began"));
    c.not_begun(other, &began).ok();
    assert_eq!(c.see(other).code(), "group/none");
}

/// The host puts the copy, whoever holds the recovery key the notes, and
/// nobody else does anything.
#[test]
fn each_token_of_a_place_has_its_right() {
    let w = World::hub();
    let s = w.start();
    let (at, mut c) = (At(1), Client::to(&s));
    c.first(at, b"copy").ok();
    let began = id(c.note(at, "/began", NEW, b"began"));
    let before = c.seen(at);
    let stranger = At(2);
    let put = |note: &str| format!("PUT {}", at.path(note));
    let began = began.as_str();
    let wrong: [(String, Option<Token>, (&str, &str)); 8] = [
        (put(""), Some(at.mover()), ("CBB-Entry", "")),
        (put(""), Some(stranger.put()), ("CBB-Entry", "")),
        (put(""), None, ("CBB-Entry", "")),
        (put("/began"), Some(at.put()), ("If-Match", began)),
        (put("/used"), Some(at.put()), NEW),
        (put("/used"), Some(stranger.mover()), NEW),
        (format!("DELETE {}", at.path("/began")), Some(at.put()), ("If-Match", began)),
        (format!("DELETE {}", at.path("/began")), None, ("If-Match", began)),
    ];
    for (line, token, header) in wrong {
        let body: &[u8] = if line.starts_with("PUT") { b"x" } else { b"" };
        assert_eq!(Client::to(&s).ask(&line, token.as_ref(), &[header], body).code(), "access/refused", "{line}");
    }
    for line in
        [format!("DELETE {}", at.path("")), format!("DELETE {}", at.path("/used")), format!("POST {}", at.path(""))]
    {
        assert!(Client::to(&s).ask(&line, Some(&at.mover()), &[("If-Match", began)], b"").status >= 400, "{line}");
    }
    assert_eq!(c.seen(at), before);
}

/// Of two devices that begin at once one learns of the other, and nobody
/// hides that the recovery key was used.
#[test]
fn the_notes_beside_a_copy() {
    let w = World::hub();
    let s = w.start();
    let (at, mut c) = (At(1), Client::to(&s));
    c.first(at, b"copy").ok();
    assert_eq!(c.note(at, "/began", ("X-None", ""), b"one").code(), "request/malformed");
    let one = id(c.note(at, "/began", NEW, b"one"));
    assert_eq!(c.note(at, "/began", NEW, b"two").code(), "group/changed");
    let two = id(c.note(at, "/began", ("If-Match", &one), b"two"));
    assert_eq!(c.not_begun(at, &one).code(), "group/changed");
    assert_eq!(c.seen(at).began, Some((b"two".to_vec(), two.clone())));
    c.not_begun(at, &two).ok();
    assert_eq!(c.not_begun(at, &two).code(), "group/changed");
    c.note(at, "/began", NEW, b"three").ok();

    let used = id(c.note(at, "/used", NEW, b"used"));
    let seen = Seen { used: Some((b"used".to_vec(), used.clone())), ..Seen::default() };
    assert_eq!(c.seen(at), seen);
    assert_eq!(c.copy(at, &[], b"late").code(), "group/used");
    assert_eq!(c.note(at, "/began", NEW, b"late").code(), "group/used");
    assert_eq!(c.not_begun(at, &two).code(), "group/used");
    assert_eq!(c.note(at, "/used", NEW, b"again").code(), "group/changed");
    let again = id(c.note(at, "/used", ("If-Match", &used), b"again"));
    assert_eq!(c.seen(at).used, Some((b"again".to_vec(), again)));
    assert_eq!(s.counts(), [0, PLACE_CHARGE, 0]);
}

/// A put that arrived earlier hides neither a newer copy nor the note.
#[test]
fn a_late_copy_hides_nothing() {
    let w = World::hub();
    let s = w.start();
    let (at, mut c) = (At(1), Client::to(&s));
    c.first(at, b"copy").ok();
    let token = format!("Bearer {}", hex(&*at.put()));
    let slow = || {
        let mut slow = Client::to(&s);
        let headers = [("Authorization", token.as_str()), ("Content-Length", "3")];
        slow.head(&format!("PUT {}", at.path("")), &headers).unwrap();
        slow.raw(b"ol").unwrap();
        until("the slow put began", || s.gate().held(What::Bodies) == 1);
        slow
    };
    let mut late = slow();
    c.copy(at, &[], b"new").ok();
    late.raw(b"d").unwrap();
    assert_eq!(late.reply().unwrap().code(), "group/changed");
    assert_eq!(c.seen(at).copy.unwrap().0, b"new");
    until("the slow put ended", || s.gate().held(What::Bodies) == 0);
    let mut late = slow();
    c.note(at, "/used", NEW, b"used").ok();
    late.raw(b"d").unwrap();
    assert_eq!(late.reply().unwrap().code(), "group/used");
    assert_eq!(c.seen(at).copy, None);
    until("the charges went", || s.counts() == [0, PLACE_CHARGE, 0]);
}

/// A new host that never met the hub makes the place for the new recovery
/// key; the old place is closed in the same step.
#[test]
fn a_place_makes_the_next_one() {
    let w = World::hub();
    let s = w.start();
    let (old, new, mut c) = (At(1), At(2), Client::to(&s));
    c.first(old, b"old").ok();
    for wrong in [old.entry(&old.put()), At(7).entry(&old.mover()), new.entry(&new.mover())] {
        assert_eq!(c.copy(new, &[("CBB-Entry", &wrong)], b"new").code(), "access/entry");
    }
    let right = old.entry(&old.mover());
    c.copy(new, &[("CBB-Entry", &right)], b"new").ok();
    // The answer was lost: the client puts it again.
    c.copy(new, &[("CBB-Entry", &right)], b"new").ok();
    assert_eq!(c.seen(new).copy.unwrap().0, b"new");
    let closed = |c: &mut Client| {
        assert_eq!(c.copy(old, &[], b"late").code(), "group/used");
        assert_eq!(c.note(old, "/began", NEW, b"late").code(), "group/used");
        assert_eq!(c.copy(At(3), &[("CBB-Entry", &right)], b"third").code(), "access/entry");
        assert_eq!(c.open_by(Owner(1), &old.entry(&old.put())).code(), "access/entry");
    };
    closed(&mut c);
    drop(s);
    let s = w.start();
    let mut c = Client::to(&s);
    closed(&mut c);
    c.note(old, "/used", NEW, b"used").ok();
    assert_eq!(c.seen(old).used.unwrap().0, b"used");
    closed(&mut c);
}

/// A server for everybody takes a place without an entry; the old one, if it
/// is named, has to be right.
#[test]
fn a_server_for_everybody_keeps_places_too() {
    let w = World::open();
    let s = w.start();
    let (old, new, mut c) = (At(1), At(2), Client::to(&s));
    c.copy(old, &[], b"old").ok();
    assert_eq!(c.copy(new, &[("CBB-Entry", &old.entry(&old.put()))], b"new").code(), "access/entry");
    c.copy(new, &[("CBB-Entry", &old.entry(&old.mover()))], b"new").ok();
    assert_eq!(c.copy(old, &[], b"late").code(), "group/used");
    // Nobody needs an entry for a mailbox there.
    c.open_by(Owner(1), &new.entry(&new.put())).ok();
    c.open_by(Owner(2), &new.entry(&new.put())).ok();
}

/// The host opens one mailbox with its place, also after a restart.
#[test]
fn a_place_opens_one_mailbox() {
    let w = World::hub();
    let s = w.start();
    let (at, mut c) = (At(1), Client::to(&s));
    let right = at.entry(&at.put());
    assert_eq!(c.open_by(Owner(1), &right).code(), "access/entry");
    c.first(at, b"copy").ok();
    assert_eq!(c.open_by(Owner(1), &at.entry(&at.mover())).code(), "access/entry");
    c.open_by(Owner(1), &right).ok();
    c.open_by(Owner(1), &right).ok();
    assert_eq!(c.open_by(Owner(2), &right).code(), "access/entry");
    drop(s);
    let s = w.start();
    let mut c = Client::to(&s);
    assert_eq!(c.open_by(Owner(2), &right).code(), "access/entry");
    c.open_by(Owner(1), &right).ok();
    c.close(Owner(1)).ok();
    c.open_by(Owner(2), &right).ok();
    assert_eq!(c.open_by(Owner(1), &right).code(), "access/entry");
    c.note(at, "/used", NEW, b"used").ok();
    assert_eq!(c.open_by(Owner(2), &right).code(), "access/entry");
}

#[test]
fn places_are_bounded() {
    let mut w = World::hub();
    (w.totals.group, w.totals.places) = (1000, 2);
    let s = w.start();
    let mut c = Client::to(&s);
    let big = vec![1; NOTE_MAX as usize + 1];
    c.first(At(1), &big[..1000]).ok();
    assert_eq!(Client::to(&s).copy(At(1), &[], &big[..1001]).code(), "request/too_large");
    assert_eq!(Client::to(&s).note(At(1), "/began", NEW, &big).code(), "request/too_large");
    c.note(At(1), "/began", NEW, &big[1..]).ok();
    c.first(At(2), b"copy").ok();
    assert_eq!(c.first(At(3), b"copy").code(), "server/full");
    assert_eq!(s.counts(), [0, 2 * PLACE_CHARGE + 1004, 0]);
    // A refused request leaves nothing.
    assert_eq!(files(&w, "tmp"), 0);
}

/// A year after it was last used a place goes, and each get counts.
#[test]
fn a_place_ends_after_its_time() {
    let w = World::hub();
    let s = w.start();
    let year = PLACE_LIFE * 1000;
    let (at, mut c) = (At(1), Client::to(&s));
    c.first(at, b"copy").ok();
    c.first(At(2), b"copy").ok();
    w.clock.pass(year - 1000);
    c.see(at).ok();
    w.clock.pass(1000);
    assert_eq!(c.see(At(2)).code(), "group/none");
    // Someone looks for such places once an hour.
    w.clock.pass(3_600_000);
    until("the place went", || s.counts()[1] == PLACE_CHARGE + 4);
    drop(s);
    let s = w.start();
    let mut c = Client::to(&s);
    c.see(at).ok();
    // Its name is free again, for whoever has the right, at once.
    w.clock.pass(year);
    c.first(at, b"again").ok();
    assert_eq!(c.seen(at).copy.unwrap().0, b"again");
    assert_eq!(s.counts()[1], PLACE_CHARGE + 5);
}

/// A disk without room does not keep the copy from a new host.
#[test]
fn a_full_disk_still_gives_the_copy() {
    let w = World::hub();
    let s = Arc::new(w.start());
    let (at, mut c) = (At(1), Client::to(&s));
    c.first(at, b"copy").ok();
    w.clock.pass(2 * 86_400_000);
    let server = s.clone();
    // It reads the state and the copy, and then writes.
    s.boxes().disk().at_step(2, move || server.boxes().disk().full.store(true, Ordering::SeqCst));
    assert_eq!(c.seen(at).copy.unwrap().0, b"copy");
    assert!(lock(&w.said).iter().any(|l| l.contains("cannot prolong the life of a place: ")), "{:?}", lock(&w.said));
    s.boxes().disk().full.store(false, Ordering::SeqCst);
    c.see(at).ok();
}

/// What the disk spoiled goes, and what is whole stays.
#[test]
fn a_restart_keeps_the_places() {
    let w = World::hub();
    let s = w.start();
    let mut c = Client::to(&s);
    for n in 1..=3 {
        c.first(At(n), b"copy").ok();
        c.note(At(n), "/began", NEW, b"began").ok();
    }
    let whole = c.seen(At(1));
    drop(s);
    let file = |n: u8, what: &str| {
        let of = |f: &&String| f.contains(&hex(&[n; 32])) && f.contains(what);
        w.folder.files().iter().find(of).unwrap().clone()
    };
    let spoil = |f: String| {
        let mut b = std::fs::read(&f).unwrap();
        b[12] ^= 1;
        std::fs::write(&f, b).unwrap();
    };
    std::fs::write(file(1, "state").replace("state", "copy-00"), b"left by a stop").unwrap();
    std::fs::write(file(2, "copy-"), b"short").unwrap();
    spoil(file(3, "state"));
    let s = w.start();
    let mut c = Client::to(&s);
    assert_eq!(c.seen(At(1)), whole);
    let seen = c.seen(At(2));
    assert!(seen.copy.is_none() && seen.began.is_some());
    assert_eq!(c.see(At(3)).code(), "group/none");
    assert!(lock(&w.said).iter().any(|l| l.contains("2 ")), "{:?}", lock(&w.said));
    assert_eq!(files(&w, "groups"), 3);
    assert_eq!(s.counts()[1], 2 * PLACE_CHARGE + 4);
}

/// What one step of a test does to the places.
#[derive(Clone, Debug)]
enum Do {
    Copy(u8, u8),
    Next(u8, u8, u8),
    Began(u8, u8),
    NotBegun(u8),
    Used(u8, u8),
}

/// The copy, `began`, `used` and whether it is closed.
type State = (Option<u8>, Option<u8>, Option<u8>, bool);
type Kept = BTreeMap<u8, State>;

fn some_do() -> impl Strategy<Value = Do> {
    let p = || 1u8..5;
    prop_oneof![
        4 => (p(), any::<u8>()).prop_map(|(p, b)| Do::Copy(p, b)),
        3 => (p(), p(), any::<u8>()).prop_map(|(old, new, b)| Do::Next(old, new, b)),
        3 => (p(), any::<u8>()).prop_map(|(p, b)| Do::Began(p, b)),
        1 => p().prop_map(Do::NotBegun),
        1 => (p(), any::<u8>()).prop_map(|(p, b)| Do::Used(p, b)),
    ]
}

/// The page in a few lines: what a request does, or nothing when it is
/// refused.
fn after(k: &Kept, d: &Do) -> Option<Kept> {
    let mut k = k.clone();
    let open = |k: &Kept, p: &u8| k.get(p).is_none_or(|s| s.2.is_none() && !s.3);
    match d {
        Do::Copy(p, b) if open(&k, p) => k.entry(*p).or_default().0 = Some(*b),
        Do::Next(old, new, b) if k.contains_key(new) && open(&k, new) => {
            let _ = old;
            k.entry(*new).or_default().0 = Some(*b);
        }
        Do::Next(old, new, b) if !k.contains_key(new) && k.contains_key(old) && open(&k, old) => {
            k.entry(*new).or_default().0 = Some(*b);
            k.entry(*old).or_default().3 = true;
        }
        Do::Began(p, b) if open(&k, p) && k.get(p).is_none_or(|s| s.1.is_none()) => {
            k.entry(*p).or_default().1 = Some(*b);
        }
        Do::NotBegun(p) if open(&k, p) && k.get(p).is_some_and(|s| s.1.is_some()) => k.entry(*p).or_default().1 = None,
        Do::Used(p, b) if k.get(p).is_none_or(|s| s.2.is_none()) => {
            let s = k.entry(*p).or_default();
            *s = (None, None, Some(*b), s.3);
        }
        _ => return None,
    }
    Some(k)
}

fn does(c: &mut Client, d: &Do) -> bool {
    let r = match d {
        Do::Copy(p, b) => c.first(At(*p), &[*b]),
        Do::Next(old, new, b) => {
            let old = At(*old);
            c.copy(At(*new), &[("CBB-Entry", &old.entry(&old.mover()))], &[*b])
        }
        Do::Began(p, b) => c.note(At(*p), "/began", NEW, &[*b]),
        Do::NotBegun(p) => {
            let r = c.see(At(*p));
            let id = (r.status == 200).then(|| Seen::of(&r).began).flatten().map_or(tag(&[0; 16]), |b| b.1);
            c.not_begun(At(*p), &id)
        }
        Do::Used(p, b) => c.note(At(*p), "/used", NEW, &[*b]),
    };
    r.status < 300
}

fn kept(c: &mut Client) -> Kept {
    let mut all = Kept::new();
    for p in 1..5u8 {
        let r = c.see(At(p));
        let there = r.status == 200;
        let s = if there { Seen::of(&r) } else { Seen::default() };
        let one = |n: Option<(Vec<u8>, String)>| n.map(|n| n.0[0]);
        // A closed place takes no copy, and that changes nothing.
        let none = tag(&[0; 16]);
        let closed = s.used.is_none() && c.copy(At(p), &[("If-Match", &none)], b"x").code() == "group/used";
        if there || closed {
            all.insert(p, (one(s.copy), one(s.began), one(s.used), closed));
        }
    }
    all
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// The machine stops at any step of any change: afterwards the change is
    /// there whole or not at all, and nothing else is on the disk. A next
    /// place never stands beside an open old one.
    #[test]
    fn a_stop_leaves_the_old_place_or_the_new(all in proptest::collection::vec(some_do(), 1..12), at in 0i64..90) {
        // An empty place and one that was never there read the same.
        let clean = |k: &Kept| -> Kept {
            let some = |s: &State| s.3 || s.0.or(s.1).or(s.2).is_some();
            // What a used place was before is not to be seen.
            let of = |(p, s): (&u8, &State)| (*p, (s.0, s.1, s.2, s.3 && s.2.is_none()));
            k.iter().filter(|(_, s)| some(s)).map(of).collect()
        };
        // Without TLS, which would take most of the time.
        let w = World { front: Front::Behind("x-source".into()), ..World::hub() };
        let s = w.start();
        let mut c = Client::to(&s);
        s.boxes().disk().steps.store(at, Ordering::SeqCst);
        let (mut before, mut maybe) = (Kept::new(), None);
        for d in &all {
            w.clock.pass(10_000);
            let done = does(&mut c, d);
            let next = after(&before, d);
            if s.boxes().disk().steps.load(Ordering::SeqCst) < 0 {
                maybe = next;
                break;
            }
            prop_assert_eq!(done, next.is_some(), "{:?} on {:?}", d, before);
            before = next.unwrap_or(before);
        }
        drop(s);
        let s = w.start();
        let (states, copies, left) = (files(&w, "state"), files(&w, "copy-"), files(&w, "tmp"));
        let mut c = Client::to(&s);
        w.clock.pass(60_000);
        let now = kept(&mut c);
        let maybe = maybe.map(|m| clean(&m));
        prop_assert!(now == clean(&before) || Some(&now) == maybe.as_ref(), "{:?} is neither {:?} nor {:?}", now, before, maybe);
        prop_assert_eq!((now.values().filter(|s| s.0.is_some()).count(), left), (copies, 0));
        prop_assert_eq!(s.counts()[1], states as u64 * PLACE_CHARGE + copies as u64);
        // It works on.
        c.first(At(9), b"on").ok();
    }
}
