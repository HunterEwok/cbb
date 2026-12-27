// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Requests and answers over TLS: rights, forms and limits.

use std::io::Write;

use super::*;
use crate::fail::Code;
use crate::limits::{HOUR, KIB, PUT_LEAST, REQUEST_MAX};

#[test]
fn units_go_in_and_out() {
    let w = World::hub();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    let r = c.open(me).ok();
    assert_eq!(Tier::decode(&r.cbor()), Some(Tier::HUB));
    let body: Vec<u8> = (0..REQUEST_MAX as u32).map(|i| ((i * 7) >> 3) as u8).collect();
    let put = c.put(me, HOUR, &body).ok();
    assert_eq!(put.body, [0xa0], "nobody is connected, and there is nothing else to say");
    assert_eq!(put.header("content-type"), Some("application/cbor"));
    c.put(me, 60, b"small").ok();
    let mut l = Client::to(&s).live(me).begun();
    let all = l.lies();
    let (small, long) = all.split_last().unwrap();
    assert!(long.iter().map(|u| u.1.clone()).eq(body.chunks(UNIT).map(plain)) && small.1 == b"small");
    assert!(all.is_sorted_by(|a, b| a.0 < b.0), "the numbers grow");
    assert_eq!(c.erase(me, long[long.len() - 1].0).status, 204);
    assert_eq!(lies(&s, me), [b"small"]);
    assert_eq!(c.close(me).status, 204);
    assert_eq!(c.erase(me, small.0).code(), "mailbox/closed");
    until("it is forgotten", || s.counts() == [0, 0, 0]);
}

/// Who may do what: the owner, a putter, a stranger with a token of their
/// own, and one without any.
#[test]
fn each_right_has_its_token() {
    let w = World::hub();
    let s = w.start();
    let (me, other) = (Owner(1), Owner(2));
    let mut c = Client::to(&s);
    let (path, upto, entry) = (me.path(), me.upto(1), hex(&ENTRY));
    let tokens = [Some(me.secret()), Some(me.put_token()), Some(other.secret()), Some(other.put_token()), None];
    let (units, one) = (format!("POST {path}/units"), whole(b"x"));
    // What each gets while the mailbox is open. The owner erases what is not
    // there, which is as good as erased.
    let ops: [(String, Headers<'_>, &[u8], [&str; 5]); 5] = [
        (format!("DELETE {upto}"), &[], b"", ["", "R", "R", "R", "R"]),
        (units.clone(), &[("CBB-Life", "0")], &one, ["R", "mailbox/away", "R", "R", "R"]),
        (units, &[("CBB-Life", "60")], &one, ["R", "", "R", "R", "R"]),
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
    for (line, headers, body, _) in ops.iter().take(3) {
        for (i, t) in tokens.iter().enumerate() {
            let got = Client::to(&s).ask(line, t.as_ref(), headers, body);
            let put = !body.is_empty();
            assert_eq!(got.code(), if i == 0 && !put { "mailbox/closed" } else { "access/refused" }, "{line} {i}");
        }
    }
}

/// Whoever does not name the path of a server learns nothing of it: whatever
/// they ask, and however wrong, no answer has a word of the format.
#[test]
fn a_stranger_finds_no_server_of_cbb() {
    let mut w = World::hub();
    (w.front, w.openers) = (Front::Tls(Keys::Own), Openers::Anyone);
    w.paths = ["a_Path-9", "the_old_one"].iter().map(|p| SecretPath::read(p).unwrap()).collect();
    let s = w.start();
    let me = Owner(1);
    for word in ["a_Path-9", "the_old_one"] {
        Client::to(&s).through(word).open(me).ok();
        assert_eq!(Client::to(&s).through(word).ask("GET /cbb/2/server", None, &[], &[]).code(), "request/unknown");
    }
    let bare = |r: Reply, status: u16| {
        let names: Vec<_> = r.headers.iter().map(|(n, _)| n.as_str()).filter(|n| *n != "Connection").collect();
        assert_eq!((r.status, names), (status, vec!["Date", "Cache-Control", "Content-Length"]));
        assert!(r.body.is_empty());
    };
    let (path, secret) = (me.path(), me.secret());
    for line in ["GET /", "GET /cbb/1/server", &format!("PUT {path}"), "GET /a_Path-9", "GET /a_Path-90/cbb/1/server"] {
        bare(Client::to(&s).ask(line, Some(&secret), &[], &[]), 404);
    }
    bare(Client::to(&s).through("A_Path-9").put(me, 60, b"x"), 404);
    let mut c = Client::to(&s);
    c.raw(b"nonsense\r\n\r\n").unwrap();
    bare(c.reply().unwrap(), 400);
    assert_eq!(Client::to(&s).through("a_Path-9").live(me).begun().lies(), []);
    let said = lock(&w.said).join("\n");
    assert!(!said.contains("Path-9") && !said.contains("the_old_one"), "{said}");
}

/// The server knows three things of a unit: its mailbox, its life and its
/// bytes. The disk has the bytes alone, and the log the same line for each,
/// whatever they are and whatever else their request says.
#[test]
fn the_server_tells_no_units_apart() {
    let w = World::hub();
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let things = ["a copy ", "a press", "a state"];
    let line = format!("POST {}/units", me.path());
    let files = w.folder.files();
    for life in [10, 60, HOUR] {
        for body in things {
            let life = life.to_string();
            let more = [("CBB-Life", life.as_str()), ("CBB-Kind", body.trim()), ("CBB-Label", "0a0a")];
            c.ask(&line, Some(&me.put_token()), &more, &whole(body.as_bytes())).ok();
        }
        let units = s.boxes().lies(&name_of(&me.secret())).unwrap();
        assert!(units.is_sorted_by(|a, b| a + 1 == *b) && units.len() == 3, "{units:?}");
        // The files are those of an empty mailbox, and one of them has the bytes.
        assert_eq!(w.folder.files(), files);
        let kept = std::fs::read(w.folder.0.join("units")).unwrap();
        let mut kept: Vec<_> = kept.chunks(UNIT).map(plain).collect();
        kept.sort();
        assert!(kept.iter().map(Vec::as_slice).eq(things.map(str::as_bytes)), "{kept:?}");
        c.erase(me, units[2]).ok();
    }
    let said = lock(&w.said).clone();
    let puts: Vec<_> = said.iter().filter_map(|l| l.strip_prefix("mailbox: put")?.split(" in ").next()).collect();
    assert_eq!(puts, [", 1280 bytes: 200"; 9]);
    // Nor does the address of a put have room for anything.
    for (more, code) in [("/copy", "request/malformed"), ("/copy/1", "request/unknown"), ("?copy", "request/unknown")] {
        let line = format!("{line}{more}");
        let r = Client::to(&s).ask(&line, Some(&me.put_token()), &[("CBB-Life", "10")], &whole(b"x"));
        assert_eq!(r.code(), code, "{more}");
    }
}

/// Each limit of a put takes exactly what it says.
#[test]
fn the_largest_and_one_more() {
    let mut w = World::hub();
    w.tiers = vec![Tier { packets: 20, room: 200 * KIB, ..Tier::HUB }];
    let s = w.start();
    let me = Owner(1);
    Client::to(&s).open(me).ok();
    let _l = Client::to(&s).live(me).ready();
    for (most, life) in [(REQUEST_MAX, 0), (24 * UNIT as u64, 1), (24 * UNIT as u64, HOUR)] {
        let b = vec![7; most as usize + UNIT];
        assert_eq!(Client::to(&s).post(me, life, &b[UNIT..]).code(), "", "{life}");
        assert_eq!(Client::to(&s).post(me, life, &b).code(), "request/too_large", "{life}");
        assert_eq!(Client::to(&s).post(me, life, &b[UNIT + 1..]).code(), "request/malformed", "{life}");
    }
    assert_eq!(Client::to(&s).put(me, HOUR + 1, b"x").code(), "request/malformed");
}

/// A tier names the lowest one that allows what it does not.
#[test]
fn a_tier_bounds_its_mailboxes() {
    let mut w = World::open();
    let higher = Tier { number: 3, packets: 100, ..Tier::NO_PASS };
    let one = UNIT as u64;
    w.tiers = vec![Tier::NO_PASS, higher, Tier { number: 5, packets: 128, ..higher }];
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    assert_eq!(c.open(me).ok().number(0), Some(0));
    let about = c.ask("GET /cbb/1/server", None, &[], &[]).ok();
    let v = about.cbor();
    let tiers: Vec<_> = v.get(1).unwrap().as_array().unwrap().iter().map(|t| t.get(0).unwrap().as_uint()).collect();
    assert_eq!((v.get(0), tiers), (None, vec![Some(0), Some(3), Some(5)]));
    let put = |life, n: u64| {
        let r = Client::to(&s).post(me, life, &vec![0; n as usize]);
        (r.code().to_string(), if r.status < 400 { None } else { r.number(6) })
    };
    let most = Tier::NO_PASS.most();
    assert_eq!(put(HOUR, most), (String::new(), None));
    assert_eq!(put(HOUR, most + one), ("tier/refused".into(), Some(3)));
    assert_eq!(put(HOUR, higher.most() + one), ("tier/refused".into(), Some(5)));
    assert_eq!(put(HOUR, w.tiers[2].most() + one), ("request/too_large".into(), None));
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
    let put = format!("POST {}/units", me.path());
    let token = format!("Bearer {}", hex(&*me.put_token()));
    let auth = ("Authorization", token.as_str());
    let life = ("CBB-Life", "60");
    let live = format!("POST {}/live", me.path());
    let gets = format!("GET {}/units", me.path());
    let one = ("Content-Length", "1280");
    let cases: [(&str, Headers<'_>, &str); 16] = [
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
        (&put, &[auth, life, ("Content-Length", "1279")], "request/malformed"),
        (&put, &[auth, life, ("Content-Length", "2561")], "request/malformed"),
        (&put, &[auth, one], "request/malformed"),
        (&put, &[auth, auth, life, one], "request/malformed"),
        (&live, &[auth, ("Content-Length", "1")], "request/malformed"),
        (&gets, &[auth], "request/unknown"),
    ];
    for (line, headers, code) in cases {
        let mut c = Client::to(&s);
        c.head(line, headers).unwrap();
        assert_eq!(c.reply().unwrap().code(), code, "{line} {headers:?}");
    }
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
    let line = format!("POST {}/units", me.path());
    let mut headers = vec![("Authorization", token.as_str()), ("Content-Length", "1280000"), ("CBB-Life", "3600")];
    headers.push(("Expect", "100-continue"));
    c.head(&line, &headers).unwrap();
    let r = c.reply().unwrap();
    assert_eq!((r.status, r.code(), r.header("connection")), (413, "request/too_large", Some("close")));
    c.tcp.shutdown(std::net::Shutdown::Write).unwrap();
    assert!(c.rest().is_empty());
    // With a body that is taken there is a word first.
    let mut c = Client::to(&s);
    headers[1].1 = "1280";
    c.head(&line, &headers).unwrap();
    assert_eq!(c.reply_head().unwrap().status, 100);
    c.raw(&whole(b"abc")).unwrap();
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
    c.put(me, HOUR, b"card").ok();
    assert_eq!(lies(&s, me), [b"card"]);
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
    w.totals = Totals { disk: 64 * 100 * KIB, ..Totals::OTHER };
    let s = w.start();
    let me = Owner(1);
    let mut c = Client::to(&s).from("198.51.100.7");
    c.open(me).ok();
    let big = vec![1; 64 * UNIT];
    c.put(me, HOUR, &big).ok();
    let before = s.counts();
    for _ in 0..20 {
        let mut c = Client::to(&s).from("198.51.100.8");
        let r = c.put(me, HOUR, &big);
        assert_eq!((r.status, r.code(), r.header("retry-after")), (429, "share/full", Some("600")));
    }
    assert_eq!(s.counts(), before);
    Client::to(&s).from("192.0.2.1").put(me, HOUR, &big).ok();
    let units = s.boxes().lies(&name_of(&me.secret())).unwrap();
    // The room of a put is free when its last unit is gone.
    c.erase(me, units[62]).ok();
    assert_eq!(Client::to(&s).from("198.51.100.8").put(me, HOUR, &big).code(), "share/full");
    let mut c = Client::to(&s).from("198.51.100.7");
    c.erase(me, units[63]).ok();
    Client::to(&s).from("198.51.100.8").put(me, HOUR, &big).ok();
}

/// Everything that has a limit in the whole server says so when it is full.
#[test]
fn a_full_server_refuses_the_new() {
    let mut w = World::hub();
    w.totals.boxes = 2;
    w.totals.disk = 200 * KIB;
    let s = w.start();
    let mut c = Client::to(&s);
    c.open(Owner(1)).ok();
    c.open(Owner(2)).ok();
    let r = c.open(Owner(3));
    assert_eq!((r.status, r.code(), r.number(4)), (503, "server/full", Some(600)));
    c.open(Owner(1)).ok();
    c.put(Owner(1), HOUR, &vec![0; 100 * UNIT]).ok();
    assert_eq!(Client::to(&s).put(Owner(2), HOUR, &vec![0; 61 * UNIT]).code(), "server/full");
    c.put(Owner(2), HOUR, &vec![0; 60 * UNIT]).ok();
    assert_eq!((lies(&s, Owner(1)).len(), lies(&s, Owner(2)).len()), (100, 60));
}

/// The mailbox's own room: what is full refuses the new until something goes.
#[test]
fn a_mailbox_has_its_room() {
    let mut w = World::hub();
    w.tiers = vec![Tier { room: 640 * KIB, ..Tier::HUB }];
    let s = w.start();
    let (me, mut c) = (Owner(1), Client::to(&s));
    c.open(me).ok();
    let big = vec![5; 128 * UNIT];
    (0..4).for_each(|_| drop(c.put(me, 60, &big).ok()));
    let r = Client::to(&s).put(me, 60, b"x");
    assert_eq!((r.status, r.code(), r.number(4)), (507, "mailbox/full", Some(600)));
    // The end of their lives gives the room back.
    w.clock.pass(60_000);
    until("their room is free", || s.counts()[1] == 0);
    let mut n = 0;
    while c.put(me, 600, b"small").code() != "mailbox/full" {
        n += 1;
        w.clock.pass(1000);
    }
    assert_eq!(n, 512);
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
        let r = c.put(me, HOUR, b"card");
        assert_eq!((r.status, r.code(), r.number(1)), (500, "server/broken", Some(4)));
        let v = r.cbor();
        let details = v.get(3).map(|d| d.as_text().unwrap().to_string());
        assert_eq!(details.is_some_and(|d| d.contains("the disk stopped")), debug);
        let report = r.number(5).unwrap().to_string();
        let said = lock(&w.said).clone();
        let line = said.iter().find(|l| l.contains(&report)).expect("a line with the number");
        assert!(line.contains("boxes.rs:") && line.contains("the disk stopped"), "{line}");
        s.boxes().disk().steps.store(i64::MAX, std::sync::atomic::Ordering::SeqCst);
        Client::to(&s).put(me, HOUR, b"card").ok();
        assert_eq!(s.counts()[1], PUT_LEAST);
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
        let r = Client::to(&s).put(me, HOUR, b"card");
        assert_eq!((r.code(), r.cbor().get(3).is_none()), ("server/full", true));
        assert_eq!(lines().len(), said);
    }
    assert!(lines()[0].contains("boxes.rs:") && lines()[0].contains("cannot write a unit: "), "{:?}", lines());
}

/// Whatever is asked, in debug mode too, the log names nobody and nothing.
#[test]
fn the_log_names_nobody() {
    let mut w = World::open();
    w.totals.boxes = 64;
    let s = w.start();
    // The numbers of units come from the server's clock.
    w.clock.pass(7_654_321);
    let me = Owner(0xa7);
    let mut c = Client::to(&s).from("198.51.100.77");
    c.open(me).ok();
    c.put(me, 60, b"some secret words").ok();
    assert_eq!(c.put(me, 0, b"some secret words").code(), "mailbox/away");
    let mut c = Client::to(&s).from("198.51.100.77");
    let mut live = Client::to(&s).from("198.51.100.77").live(me).begun();
    let number = live.lies()[0].0;
    Client::to(&s).from("198.51.100.77").put(me, 0, b"some secret words").ok();
    assert_eq!(c.open(Owner(3)).code(), "share/full");
    s.boxes().disk().steps.store(0, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(c.put(me, 60, b"some secret words").code(), "server/broken");
    s.boxes().disk().steps.store(i64::MAX, std::sync::atomic::Ordering::SeqCst);
    let mut c = Client::to(&s).from("198.51.100.77");
    c.erase(me, number).ok();
    c.close(me).ok();
    s.hourly();
    s.stop();
    let said = lock(&w.said).join("\n");
    for (what, never) in [
        ("an address", "198.51".to_string()),
        ("a name", hex(&name_of(&me.secret()).0)),
        ("a secret", hex(&*me.secret())),
        ("a put token", hex(&*me.put_token())),
        ("the number of a unit", number.to_string()),
        ("an entry", hex(&ENTRY)),
        ("a body", "secret words".to_string()),
    ] {
        assert!(!said.contains(&never), "{what} is in the log:\n{said}");
        assert!(!said.contains(&never.chars().take(12).collect::<String>()), "{what} is in the log:\n{said}");
    }
    for must in [
        "mailbox: put, 1280 bytes: 200 in ",
        "mailbox: open, 0 bytes: 429 in ",
        "mailbox: 0 mailboxes, 0 bytes on the disk, 0 live connections",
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
        include_str!("program.rs"),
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
        word: None,
    };
    assert!(!c.shake(), "the server took another protocol");
    // Plain HTTP on the port of TLS is no handshake.
    let mut tcp = TcpStream::connect(("127.0.0.1", s.port())).unwrap();
    tcp.write_all(b"GET /cbb/1/server HTTP/1.1\r\nHost: a\r\n\r\n").unwrap();
    let mut all = Vec::new();
    let _ = tcp.read_to_end(&mut all);
    assert!(!all.starts_with(b"HTTP"));
}
