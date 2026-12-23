// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Requests and answers over TLS: rights, forms, put and get.

use std::io::Write;

use super::*;
use crate::fail::Code;
use crate::limits::{HOUR, KIB, LIST_MAX, STATE_MAX};

const DAY_LIFE: u64 = 24 * HOUR;
/// The longest lives of the two rooms.
const LIFE: u64 = HOUR;

#[test]
fn an_item_goes_in_and_out() {
    let w = World::hub();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    let r = c.open(me).ok();
    assert_eq!(
        Tier::NO_PASS.read(&r.cbor()),
        Tier { rate: Tier::NO_PASS.rate, burst: Tier::NO_PASS.burst, ..Tier::HUB }
    );
    let body: Vec<u8> = (0..200_000u32).map(|i| ((i * 7) >> 3) as u8).collect();
    let put = c.put(me, Slot::Copy, 1, LIFE, &body).ok();
    assert_eq!((put.number(1), put.cbor().get(0).unwrap().as_bytes().unwrap().len()), (None, 16));
    w.clock.pass(1234);
    c.put(me, Slot::State, 2, DAY_LIFE, b"state").ok();
    assert_eq!(
        c.list(me),
        [("state".into(), 2, 5, 0, DAY_LIFE * 1000), ("copy".into(), 1, 200_000, 1234, LIFE * 1000 - 1234)]
    );
    let got = c.get(me, Slot::Copy, 1).ok();
    assert!(got.body == body);
    assert_eq!((got.header("cbb-lay"), got.header("content-type")), (Some("1234"), Some("application/octet-stream")));
    assert_eq!(got.etag(), format!("\"{}\"", hex(put.cbor().get(0).unwrap().as_bytes().unwrap())));
    // Taking it does not delete it.
    assert!(c.get(me, Slot::Copy, 1).body == body);
    assert_eq!(c.delete(me, Slot::Copy, 1, &got.etag()).status, 204);
    assert_eq!(c.get(me, Slot::Copy, 1).code(), "item/none");
    assert_eq!(c.close(me).status, 204);
    assert_eq!(c.get(me, Slot::State, 2).code(), "mailbox/closed");
    assert_eq!(s.counts(), [0, 0, 0]);
}

/// Who may do what: the owner, a putter, a stranger with a token of their
/// own, and one without any.
#[test]
fn each_right_has_its_token() {
    let w = World::hub();
    let s = w.start();
    let (me, other) = (Owner(1), Owner(2));
    let mut c = Client::to(&s);
    let (path, item, entry) = (me.path(), me.item(Slot::Card, 1), hex(&ENTRY));
    let tokens = [Some(me.secret()), Some(me.put_token()), Some(other.secret()), Some(other.put_token()), None];
    let life = ("CBB-Life", "60");
    let id = format!("\"{}\"", "00".repeat(16));
    // What each gets while the mailbox is open; the owner's own requests
    // answer about the item, which is not there.
    let ops: [(String, Headers<'_>, &[u8], [&str; 5]); 7] = [
        (format!("GET {path}/items"), &[], b"", ["", "R", "R", "R", "R"]),
        (format!("GET {item}"), &[], b"", ["item/none", "R", "R", "R", "R"]),
        (format!("DELETE {item}"), &[("If-Match", &id)], b"", ["item/none", "R", "R", "R", "R"]),
        (format!("POST {path}/live"), &[], b"x", ["R", "mailbox/away", "R", "R", "R"]),
        (format!("PUT {}", me.item(Slot::Copy, 9)), &[life], b"x", ["R", "", "R", "R", "R"]),
        (format!("PUT {path}"), &[("CBB-Entry", &entry)], b"", ["", "R", "R", "R", "R"]),
        (format!("DELETE {path}"), &[], b"", ["", "R", "R", "R", "R"]),
    ];
    c.open(me).ok();
    for (line, headers, body, want) in &ops {
        for (t, want) in tokens.iter().zip(want).rev() {
            let got = Client::to(&s).ask(line, t.as_ref(), headers, body);
            assert_eq!(got.code(), if *want == "R" { "access/refused" } else { want }, "{line}");
        }
    }
    // It is closed now. Only its owner learns that: a putter gets the answer
    // that a stranger gets.
    for (line, headers, body, _) in ops.iter().filter(|(l, ..)| !l.starts_with(&format!("PUT {path} "))).take(5) {
        for (i, t) in tokens.iter().enumerate() {
            let got = Client::to(&s).ask(line, t.as_ref(), headers, body);
            let put = !body.is_empty();
            assert_eq!(got.code(), if i == 0 && !put { "mailbox/closed" } else { "access/refused" }, "{line} {i}");
        }
    }
}

/// A put never replaces what arrived after it, and a delete drops no newer
/// item.
#[test]
fn the_newer_item_stays() {
    let w = World::hub();
    let s = w.start();
    let me = Owner(1);
    let (mut c, mut slow) = (Client::to(&s), Client::to(&s));
    c.open(me).ok();
    let token = format!("Bearer {}", hex(&*me.put_token()));
    let headers = [("Authorization", token.as_str()), ("CBB-Life", "60"), ("Content-Length", "3")];
    slow.head(&format!("PUT {}", me.item(Slot::State, 1)), &headers).unwrap();
    slow.raw(b"ol").unwrap();
    until("the slow put began", || s.gate().held(crate::gate::What::Bodies) == 1);
    c.put(me, Slot::State, 1, 60, b"new").ok();
    let first = c.get(me, Slot::State, 1).ok();
    slow.raw(b"d").unwrap();
    assert_eq!(slow.reply().unwrap().code(), "item/older");
    assert_eq!(c.get(me, Slot::State, 1).body, b"new");
    c.put(me, Slot::State, 1, 60, b"newest").ok();
    assert_eq!(c.delete(me, Slot::State, 1, &first.etag()).code(), "item/changed");
    assert_eq!(c.get(me, Slot::State, 1).body, b"newest");
    assert_eq!(c.list(me).len(), 1);
}

/// After a broken connection the rest comes, or the whole newer item.
#[test]
fn the_rest_of_an_item() {
    let w = World::hub();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    c.put(me, Slot::Card, 1, 60, b"0123456789").ok();
    let etag = c.get(me, Slot::Card, 1).etag();
    let line = format!("GET {}", me.item(Slot::Card, 1));
    let mut ask = |range: &str, tag: &str| {
        let r = c.ask(&line, Some(&me.secret()), &[("Range", range), ("If-Range", tag)], &[]).ok();
        (r.status, r.header("content-range").map(str::to_string), String::from_utf8(r.body).unwrap())
    };
    let whole = (200, None, "0123456789".to_string());
    assert_eq!(ask("bytes=7-", &etag), (206, Some("bytes 7-9/10".into()), "789".into()));
    assert_eq!(ask("bytes=0-", &etag).0, 206);
    for (range, tag) in [("bytes=10-", &etag), ("bytes=1-3", &etag), ("bytes=7-", &format!("\"{}\"", "00".repeat(16)))]
    {
        assert_eq!(ask(range, tag), whole, "{range}");
    }
}

/// Each limit of an item takes exactly what it says.
#[test]
fn the_largest_and_one_more() {
    let mut w = World::hub();
    w.tiers = vec![Tier { item: 100 * KIB, room: 200 * KIB, ..Tier::HUB }];
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let days = 35 * DAY_LIFE;
    for (slot, most, life) in [
        (Slot::Copy, 100 * KIB, HOUR),
        (Slot::State, STATE_MAX, days),
        (Slot::Card, 64 * KIB, days),
        (Slot::Notice, 4 * KIB, days),
    ] {
        let mut c = Client::to(&s);
        let b = vec![7; most as usize + 1];
        assert_eq!(c.put(me, slot, 1, life, &b[1..]).code(), "", "{}", slot.text());
        assert_eq!(c.put(me, slot, 1, life + 1, &b[1..]).code(), "request/malformed", "{}", slot.text());
        assert_eq!(Client::to(&s).put(me, slot, 1, life, &b).code(), "request/too_large", "{}", slot.text());
    }
    assert_eq!(Client::to(&s).send(me, &vec![0; 256 * KIB as usize + 1]).code(), "request/too_large");
}

/// A tier names the lowest one that allows what it does not.
#[test]
fn a_tier_bounds_its_mailboxes() {
    let mut w = World::open();
    let higher = Tier { number: 3, item: 256 * KIB, life: 2 * HOUR, ..Tier::NO_PASS };
    w.tiers = vec![Tier::NO_PASS, higher, Tier { number: 5, message: 512 * KIB, ..higher }];
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    assert_eq!(c.open(me).ok().number(0), Some(0));
    let about = c.ask("GET /cbb/1/server", None, &[], &[]).ok();
    let v = about.cbor();
    let tiers: Vec<_> = v.get(1).unwrap().as_array().unwrap().iter().map(|t| t.get(0).unwrap().as_uint()).collect();
    assert_eq!((v.get(0), tiers), (None, vec![Some(0), Some(3), Some(5)]));
    let put = |slot, life, n: u64| {
        let r = Client::to(&s).put(me, slot, 1, life, &vec![0; n as usize]);
        (r.code().to_string(), if r.status < 400 { None } else { r.number(6) })
    };
    assert_eq!(put(Slot::Copy, HOUR, 128 * KIB), (String::new(), None));
    assert_eq!(put(Slot::Copy, HOUR, 128 * KIB + 1), ("tier/refused".into(), Some(3)));
    assert_eq!(put(Slot::Copy, HOUR + 1, 1), ("tier/refused".into(), Some(3)));
    assert_eq!(put(Slot::Copy, HOUR, 256 * KIB + 1), ("request/too_large".into(), None));
    // The slots that hold the group together are the same in every tier.
    assert_eq!(put(Slot::Card, HOUR, 64 * KIB + 1), ("request/too_large".into(), None));
    let r = Client::to(&s).send(me, &vec![0; 256 * KIB as usize + 1]);
    assert_eq!((r.code(), r.number(6)), ("tier/refused", Some(5)));
    drop(s);

    // Without tier 0 nobody opens a mailbox before there are passes.
    w.tiers.remove(0);
    let s = w.start();
    assert_eq!(Client::to(&s).open(Owner(2)).code(), "access/pass");
}

/// The answer to each request that does not have the page's form.
#[test]
fn what_has_no_form_is_refused() {
    let w = World::hub();
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let (put, live) = (format!("PUT {}", me.item(Slot::Card, 1)), format!("POST {}/live", me.path()));
    let token = format!("Bearer {}", hex(&*me.put_token()));
    let auth = ("Authorization", token.as_str());
    let life = ("CBB-Life", "60");
    let cases: [(&str, Headers<'_>, &str); 13] = [
        ("GET /", &[], "request/unknown"),
        ("GET /cbb/2/server", &[], "request/unknown"),
        ("POST /cbb/1/server", &[], "request/unknown"),
        ("HEAD /cbb/1/server", &[], "request/unknown"),
        ("GET /cbb/1/box/ABCD", &[], "request/malformed"),
        ("GET /cbb/1/server", &[("Content-Length", "1")], "request/malformed"),
        ("GET /cbb/1/server", &[("Transfer-Encoding", "chunked")], "request/malformed"),
        ("GET /cbb/1/server", &[("Host", "another")], "request/malformed"),
        (&put, &[auth, life], "request/no_length"),
        (&put, &[auth, life, ("Content-Length", "0")], "request/malformed"),
        (&put, &[auth, ("Content-Length", "1")], "request/malformed"),
        (&live, &[auth], "request/no_length"),
        (&live, &[auth, auth, ("Content-Length", "1")], "request/malformed"),
    ];
    for (line, headers, code) in cases {
        let mut c = Client::to(&s);
        c.head(line, headers).unwrap();
        assert_eq!(c.reply().unwrap().code(), code, "{line} {headers:?}");
    }
    let mut c = Client::to(&s);
    let d = c.ask(&format!("DELETE {}", me.item(Slot::Card, 1)), Some(&me.secret()), &[], &[]);
    assert_eq!(d.code(), "request/malformed", "no If-Match");
    let mut c = Client::to(&s);
    let _ = c.raw(&vec![b'a'; 9000]);
    assert_eq!(c.reply().unwrap().code(), "request/malformed");
}

/// A refusal comes before the body, and ends the connection.
#[test]
fn a_refusal_comes_before_the_body() {
    let w = World::hub();
    let s = w.start();
    let me = Owner(1);
    let mut c = Client::to(&s);
    c.open(me).ok();
    let token = format!("Bearer {}", hex(&*me.put_token()));
    let line = format!("PUT {}", me.item(Slot::Card, 1));
    let mut headers = vec![("Authorization", token.as_str()), ("Content-Length", "99999"), ("CBB-Life", "60")];
    headers.push(("Expect", "100-continue"));
    c.head(&line, &headers).unwrap();
    let r = c.reply().unwrap();
    assert_eq!((r.status, r.code(), r.header("connection")), (413, "request/too_large", Some("close")));
    c.tcp.shutdown(std::net::Shutdown::Write).unwrap();
    assert!(c.rest().is_empty());
    // With a body that is taken there is a word first.
    let mut c = Client::to(&s);
    headers[1].1 = "3";
    c.head(&line, &headers).unwrap();
    assert_eq!(c.reply_head().unwrap().status, 100);
    c.raw(b"abc").unwrap();
    assert_eq!(c.reply().unwrap().status, 200);
}

/// Two requests in one piece get two answers, and Connection: close ends it.
#[test]
fn requests_follow_one_another() {
    let w = World::hub();
    let s = w.start();
    let mut c = Client::to(&s);
    let one = "GET /cbb/1/server HTTP/1.1\r\nHost: a\r\n";
    c.raw(format!("{one}\r\n{one}Connection: close\r\n\r\n").as_bytes()).unwrap();
    let first = c.reply().unwrap().ok();
    assert_eq!((first.number(0), first.header("connection")), (Some(1), None));
    assert!(first.header("date").unwrap().ends_with("GMT"));
    assert_eq!(c.reply().unwrap().ok().header("connection"), Some("close"));
    assert!(c.rest().is_empty());
}

/// The name follows from the secret, so nobody takes it first, and a server
/// that lost its disk still knows the owner.
#[test]
fn a_name_belongs_to_its_secret() {
    let w = World::hub();
    let (me, thief) = (Owner(1), Owner(2));
    let steal = |s: &Server| {
        let headers = [("CBB-Entry", hex(&ENTRY))];
        let headers: Vec<(&str, &str)> = headers.iter().map(|(n, v)| (*n, v.as_str())).collect();
        for t in [thief.secret(), me.put_token()] {
            for method in ["PUT", "DELETE"] {
                let r = Client::to(s).ask(&format!("{method} {}", me.path()), Some(&t), &headers, &[]);
                assert_eq!(r.code(), "access/refused");
            }
        }
    };
    let s = w.start();
    steal(&s);
    Client::to(&s).open(me).ok();
    steal(&s);
    Client::to(&s).close(me).ok();
    steal(&s);
    drop(s);
    std::fs::remove_dir_all(&w.folder.0).unwrap();
    let s = w.start();
    steal(&s);
    Client::to(&s).open(me).ok();
}

/// The three ways into a hub that are none: no entry, the old one, and one
/// that a stranger made. None of them leaves anything behind.
#[test]
fn the_hub_remembers_one_entry() {
    let mut w = World::hub();
    w.times.idle = Duration::from_secs(600);
    let s = w.start();
    let files = w.folder.files();
    let mut c = Client::to(&s);
    for n in 0..1000u32 {
        // An address may do only so much in a moment.
        w.clock.pass(1000);
        let o = Owner((n % 251) as u8);
        assert_eq!(c.open_with(o, &sha256(&n.to_be_bytes())).code(), "access/entry");
    }
    assert_eq!(c.ask(&format!("PUT {}", Owner(1).path()), Some(&Owner(1).secret()), &[], &[]).code(), "access/entry");
    assert_eq!((s.counts(), s.gate().payers(crate::gate::What::Boxes)), ([0; 3], 0));
    assert_eq!(w.folder.files(), files);
    c.open(Owner(1)).ok();
}

/// From the moment that the new entry holds, the old one opens and prolongs
/// nothing; what is open stays and works.
#[test]
fn an_old_entry_opens_nothing() {
    let w = World::hub();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    s.set_entry(sha256(&[9; 32]));
    assert_eq!(c.open(Owner(2)).code(), "access/entry");
    assert_eq!(c.open(me).code(), "access/entry", "an old entry prolongs nothing");
    c.put(me, Slot::Card, 1, 60, b"card").ok();
    assert_eq!(c.list(me).len(), 1);
    c.open_with(me, &[9; 32]).ok();
}

/// Nothing that comes over the network changes the entry.
#[test]
fn only_the_service_changes_the_entry() {
    let w = World::hub();
    let s = w.start();
    let entry = hex(&[9; 32]);
    for line in ["PUT /cbb/1/server", "PUT /cbb/1/entry", "POST /cbb/1/server", "PUT /cbb/1/box/entry"] {
        let r = Client::to(&s).ask(line, Some(&Owner(1).secret()), &[("CBB-Entry", &entry)], &[]);
        assert!(r.status >= 400, "{line}");
    }
    assert_eq!(Client::to(&s).open_with(Owner(1), &[9; 32]).code(), "access/entry");
    Client::to(&s).open(Owner(1)).ok();
}

/// The header that names the source counts only where a web server stands in
/// front, and then only over loopback.
#[test]
fn the_source_header_counts_from_loopback_only() {
    let mut w = World::open();
    w.totals = Totals { boxes: 64, ..Totals::OTHER };
    let mut cfg = w.config();
    cfg.listen = "0.0.0.0:0".parse().unwrap();
    let e = Server::start(cfg).err().unwrap();
    assert!(e.message().contains("loopback"), "{}", e.message());
    // One mailbox is a network's share here, so each open shows who paid.
    let s = w.start();
    let open = |n, from: &str| Client::to(&s).from(from).open(Owner(n)).code().to_string();
    assert_eq!(open(1, "192.0.2.1"), "");
    assert_eq!(open(2, "192.0.2.2"), "share/full");
    assert_eq!(open(3, "2001:db8::1"), "");
    // Whoever has no address that can be read pays with all the others.
    assert_eq!(open(4, "unknown"), "");
    assert_eq!(open(5, "192.0.2.9, 198.51.100.1"), "share/full");
    drop(s);

    // A server that ends TLS itself takes the address of the connection.
    w.front = Front::Tls(Keys::Own);
    w.folder = Folder::new();
    let s = w.start();
    assert_eq!(Client::to(&s).from("203.0.113.1").open(Owner(1)).code(), "");
    assert_eq!(Client::to(&s).from("203.0.113.99").open(Owner(2)).code(), "share/full");
}

/// A source that has its share leaves room for another, and what it closes
/// is free again.
#[test]
fn a_refused_request_charges_nothing() {
    let mut w = World::open();
    w.totals = Totals { disk: [Totals::OTHER.disk[0], 64 * 256 * KIB], ..Totals::OTHER };
    let s = w.start();
    let me = Owner(1);
    let mut c = Client::to(&s).from("198.51.100.7");
    c.open(me).ok();
    let big = vec![1; 200 << 10];
    c.put(me, Slot::State, 1, 60, &big).ok();
    let before = s.counts();
    for _ in 0..20 {
        let mut c = Client::to(&s).from("198.51.100.8");
        let r = c.put(me, Slot::State, 2, 60, &big);
        assert_eq!((r.status, r.code(), r.header("retry-after")), (429, "share/full", Some("600")));
    }
    assert_eq!(s.counts(), before);
    Client::to(&s).from("192.0.2.1").put(me, Slot::State, 2, 60, &big).ok();
    let etag = c.get(me, Slot::State, 1).etag();
    c.delete(me, Slot::State, 1, &etag).ok();
    Client::to(&s).from("198.51.100.8").put(me, Slot::State, 3, 60, &big).ok();
}

/// Everything that has a limit in the whole server says so when it is full.
#[test]
fn a_full_server_refuses_the_new() {
    let mut w = World::hub();
    w.totals.boxes = 2;
    w.totals.disk[1] = 300 * KIB;
    let s = w.start();
    let mut c = Client::to(&s);
    c.open(Owner(1)).ok();
    c.open(Owner(2)).ok();
    let r = c.open(Owner(3));
    assert_eq!((r.status, r.code(), r.number(4)), (503, "server/full", Some(600)));
    c.open(Owner(1)).ok();
    c.put(Owner(1), Slot::State, 1, 60, &vec![0; 200 << 10]).ok();
    assert_eq!(Client::to(&s).put(Owner(2), Slot::State, 1, 60, &vec![0; 200 << 10]).code(), "server/full");
    // The rooms on the disk are apart.
    c.put(Owner(2), Slot::Copy, 1, 60, &vec![0; 200 << 10]).ok();
    assert_eq!(c.list(Owner(1)).len(), 1);
}

/// The mailbox's own room: a newer item counts in place of the older, and
/// four large copies fit into a hub's mailbox.
#[test]
fn a_mailbox_has_its_room() {
    let mut w = World::hub();
    w.tiers = vec![Tier { item: 256 * KIB, room: 1024 * KIB, ..Tier::HUB }];
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let big = vec![5; 256 << 10];
    for tag in 0..4 {
        c.put(me, Slot::Copy, tag, 60, &big).ok();
    }
    assert_eq!(Client::to(&s).put(me, Slot::Copy, 9, 60, b"x").code(), "mailbox/full");
    c.put(me, Slot::Copy, 2, 60, &big).ok();
    c.put(me, Slot::Card, 9, 60, b"another room").ok();
    // Small items count for more than they are, and there may be more of
    // them than a group had devices once. They live past the time this
    // takes, so that none goes and gives its room to another.
    for tag in 0..4 {
        c.put(me, Slot::Copy, tag, 600, b"small").ok();
    }
    let o = me.path();
    let life = [("CBB-Life", "600")];
    let mut n = 4;
    loop {
        w.clock.pass(1000);
        let line = format!("PUT {o}/items/copy/{:032x}", (1u128 << 64) + n);
        if c.ask(&line, Some(&me.put_token()), &life, b"small").code() == "mailbox/full" {
            break;
        }
        n += 1;
    }
    assert_eq!(n, 64);
}

/// An unexpected error keeps its code and a number that finds it in the log,
/// and shows its cause in debug mode only.
#[test]
fn a_broken_disk_is_told_as_it_is() {
    for debug in [true, false] {
        let mut w = World::hub();
        w.debug = debug;
        let s = w.start();
        let (me, mut c) = (Owner(1), Client::to(&s));
        c.open(me).ok();
        s.boxes().disk().steps.store(0, std::sync::atomic::Ordering::SeqCst);
        let r = c.put(me, Slot::Card, 1, 60, b"card");
        assert_eq!((r.status, r.code(), r.number(1)), (500, "server/broken", Some(4)));
        let v = r.cbor();
        let details = v.get(3).map(|d| d.as_text().unwrap().to_string());
        assert_eq!(details.is_some_and(|d| d.contains("the disk stopped")), debug);
        let report = r.number(5).unwrap().to_string();
        let said = lock(&w.said).clone();
        let line = said.iter().find(|l| l.contains(&report)).expect("a line with the number");
        assert!(line.contains("boxes.rs:") && line.contains("the disk stopped"), "{line}");
        s.boxes().disk().steps.store(i64::MAX, std::sync::atomic::Ordering::SeqCst);
        Client::to(&s).put(me, Slot::Card, 1, 60, b"card").ok();
        assert_eq!(s.counts()[1], KIB);
    }
}

/// A disk without room answers like a limit that is reached, so the log says
/// which it was, in a release too, and once an hour.
#[test]
fn a_full_disk_is_in_the_log() {
    let mut w = World::hub();
    w.debug = false;
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    s.boxes().disk().full.store(true, std::sync::atomic::Ordering::SeqCst);
    let lines = || lock(&w.said).iter().filter(|l| l.contains("the disk has no room")).cloned().collect::<Vec<_>>();
    for said in [1, 1, 2] {
        if said == 2 {
            s.hourly();
        }
        let r = Client::to(&s).put(me, Slot::Card, 1, 60, b"card");
        assert_eq!((r.code(), r.cbor().get(3).is_none()), ("server/full", true));
        assert_eq!(lines().len(), said);
    }
    assert!(lines()[0].contains("boxes.rs:") && lines()[0].contains("cannot write an item: "), "{:?}", lines());
}

/// Whatever is asked, in debug mode too, the log names nobody and nothing.
#[test]
fn the_log_names_nobody() {
    let mut w = World::open();
    w.totals.boxes = 64;
    let s = w.start();
    let me = Owner(0xa7);
    let mut c = Client::to(&s).from("198.51.100.77");
    c.open(me).ok();
    let id =
        c.put(me, Slot::Copy, 0xb8, 60, b"some secret words").ok().cbor().get(0).unwrap().as_bytes().unwrap().to_vec();
    c.get(me, Slot::Copy, 0xb8).ok();
    c.list(me);
    assert_eq!(c.send(me, b"some secret words").code(), "mailbox/away");
    let mut c = Client::to(&s).from("198.51.100.77");
    let _live = Client::to(&s).from("198.51.100.77").live(me).ready();
    Client::to(&s).from("198.51.100.77").send(me, b"some secret words").ok();
    assert_eq!(c.open(Owner(3)).code(), "share/full");
    s.boxes().disk().steps.store(0, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(c.get(me, Slot::Copy, 0xb8).code(), "server/broken");
    s.boxes().disk().steps.store(i64::MAX, std::sync::atomic::Ordering::SeqCst);
    c.delete(me, Slot::Copy, 0xb8, &format!("\"{}\"", hex(&id))).ok();
    c.close(me).ok();
    let place = format!("/cbb/1/group/{}", hex(&[0xc9; 32]));
    let headers =
        [("CBB-Other", hex(&[0xda; 32])), ("CBB-Entry", format!("{}.{}", hex(&[0xeb; 32]), hex(&[0xfc; 32])))];
    let headers = headers.each_ref().map(|(n, v)| (*n, v.as_str()));
    let token = Token::new([0x9d; 32]);
    assert_eq!(c.ask(&format!("PUT {place}"), Some(&token), &headers, b"some secret words").code(), "access/entry");
    let mut c = Client::to(&s).from("198.51.100.77");
    c.ask(&format!("PUT {place}"), Some(&token), &headers[..1], b"some secret words").ok();
    c.ask(&format!("GET {place}"), None, &[], &[]).ok();
    s.hourly();
    s.stop();
    let said = lock(&w.said).join("\n");
    for (what, never) in [
        ("an address", "198.51".to_string()),
        ("a name", hex(&name_of(&me.secret()).0)),
        ("a secret", hex(&*me.secret())),
        ("a put token", hex(&*me.put_token())),
        ("a tag", hex(&[0xb8; 16])),
        ("an ID", hex(&id)),
        ("an entry", hex(&ENTRY)),
        ("a place", hex(&[0xc9; 32])),
        ("the hash of a token", hex(&[0xda; 32])),
        ("an old place", hex(&[0xeb; 32])),
        ("its token", hex(&[0xfc; 32])),
        ("the token of a place", hex(&*token)),
        ("a body", "secret words".to_string()),
    ] {
        assert!(!said.contains(&never), "{what} is in the log:\n{said}");
        assert!(!said.contains(&never.chars().take(12).collect::<String>()), "{what} is in the log:\n{said}");
    }
    for must in [
        "mailbox: put copy, 17 bytes: 200 in ",
        "mailbox: open, 0 bytes: 429 in ",
        "mailbox: group put, 17 bytes: 200 in ",
        "mailbox: group get, ",
        "mailbox: 0 mailboxes, 16401 bytes on the disk, 0 live connections",
        "mailbox: refused in the last hour: ",
        "share/full 1",
        "mailbox: stopped",
    ] {
        assert!(said.contains(must), "{must} is not in the log:\n{said}");
    }
}

/// Every code of the page is the answer to something in these tests or in
/// those of the times; a new one needs a test and a line here.
#[test]
fn each_code_has_a_test() {
    let all = [
        include_str!("requests.rs"),
        include_str!("live.rs"),
        include_str!("times.rs"),
        include_str!("boxes.rs"),
        include_str!("places.rs"),
    ];
    for c in Code::ALL {
        let text = format!("\"{}\"", c.text());
        let name = format!("Code::{c:?})");
        assert!(all.iter().any(|t| t.contains(&text) || t.contains(&name)), "no test meets {}", c.text());
    }
}

/// TLS as the page has it: the group of the key exchange aside, version 1.3,
/// http/1.1 and nothing else.
#[test]
fn another_protocol_gets_no_connection() {
    let w = World::hub();
    let s = w.start();
    let mut c = Client {
        tcp: TcpStream::connect(("127.0.0.1", s.port())).unwrap(),
        tls: Some(session(b"cbb-relay/3")),
        buf: Vec::new(),
        source: None,
    };
    assert!(!c.shake(), "the server took another protocol");
    // Plain HTTP on the port of TLS is no handshake.
    let mut tcp = TcpStream::connect(("127.0.0.1", s.port())).unwrap();
    tcp.write_all(b"GET /cbb/1/server HTTP/1.1\r\nHost: a\r\n\r\n").unwrap();
    let mut all = Vec::new();
    let _ = tcp.read_to_end(&mut all);
    assert!(!all.starts_with(b"HTTP"));
}

/// A sender can fill a mailbox with more items than one answer may hold: the
/// owner reads the newest, drops them, and then sees the rest.
#[test]
fn a_long_list_comes_in_parts() {
    let (w, me) = (World::hub(), Owner(1));
    let s = w.start();
    let mut c = Client::to(&s);
    c.open(me).ok();
    let tag = |i: usize| hex(&(i as u128).to_be_bytes());
    let put = |c: &mut Client, i: usize| {
        let line = format!("PUT {}/items/copy/{}", me.path(), tag(i));
        // Work has a price: the address has earned it by the next request.
        w.clock.pass(20);
        c.ask(&line, Some(&me.put_token()), &[("CBB-Life", "3600")], b"x").ok();
    };
    (0..LIST_MAX).for_each(|i| put(&mut c, i));
    let list = |c: &mut Client| {
        let r = c.ask(&format!("GET {}/items", me.path()), Some(&me.secret()), &[], &[]).ok();
        cbb_core::mailbox::answer::list(&r.body).unwrap()
    };
    let l = list(&mut c);
    assert_eq!((l.items.len(), l.more), (LIST_MAX, false));
    put(&mut c, LIST_MAX);
    let l = list(&mut c);
    assert_eq!((l.items.len(), l.more, hex(&l.items[0].tag.0)), (LIST_MAX, true, tag(LIST_MAX)));
    let line = format!("DELETE {}/items/copy/{}", me.path(), tag(LIST_MAX));
    c.ask(&line, Some(&me.secret()), &[("If-Match", &format!("\"{}\"", hex(&l.items[0].id.0)))], &[]).ok();
    let l = list(&mut c);
    assert_eq!((l.items.len(), l.more, hex(&l.items[LIST_MAX - 1].tag.0)), (LIST_MAX, false, tag(0)));
}
