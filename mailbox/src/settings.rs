// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The settings file of the server: one setting in a line, its name and its
//! value. The example, `mailbox/cbb-mailbox.conf`, names them all with their
//! defaults. The server reads the file when it starts, and a line that it
//! does not take ends the start: it never goes on with another number.

use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::Duration;

use cbb_core::error::{Error, Result};
use cbb_core::mailbox::address::SecretPath;

use crate::limits::{DAY, MAX_TIERS, Tier, Times, Totals, Wrong, check_tier};
use crate::server::Front;
use crate::tls::Keys;

/// The TCP port of a hub and of cbb-mailbox. The service cbb has 8764 for
/// the local network, on the same computer.
pub const PORT: u16 = 8765;
/// The example, with every setting and its default.
pub const EXAMPLE: &str = include_str!("../cbb-mailbox.conf");
/// The one of a server that lets everybody open mailboxes.
pub const OPEN_EXAMPLE: &str = include_str!("../cbb-mailbox-open.conf");
/// The name of the file. On a hub it lies in the server's folder.
pub const FILE: &str = "cbb-mailbox.conf";

/// Whom the server answers.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Door {
    /// Those who have its link: the path in it is the server's own, which it
    /// makes at its first start.
    Own,
    /// The same, with the first of these paths; the others open it too.
    Named(Vec<SecretPath>),
    /// Everybody.
    Open,
}

/// What the file says, and the defaults for the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub listen: SocketAddr,
    pub folder: Option<PathBuf>,
    pub front: Front,
    pub door: Door,
    pub tiers: Vec<Tier>,
    pub totals: Totals,
    pub times: Times,
}

impl Settings {
    /// The defaults of a server for those who have its link. They are few and
    /// trusted, so nothing bounds a mailbox but the room of the server.
    pub fn own() -> Settings {
        Settings {
            listen: SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), PORT),
            folder: None,
            front: Front::Tls(Keys::Own),
            door: Door::Own,
            tiers: vec![Tier::HUB],
            totals: Totals::HUB,
            times: Times::PAGE,
        }
    }

    /// Those of a server that answers everybody. It has no tier yet.
    pub fn open() -> Settings {
        Settings { door: Door::Open, tiers: Vec::new(), totals: Totals::OTHER, ..Settings::own() }
    }

    /// Those of a hub, whose service says where it listens and what its folder
    /// is.
    pub fn hub() -> Settings {
        Settings { door: Door::Open, ..Settings::own() }
    }

    /// Reads the file of a server; without one the defaults hold, unless
    /// `must` says that a person named the file.
    pub fn read(file: &Path, must: bool) -> Result<Settings> {
        let text = match std::fs::read_to_string(file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !must => return Ok(Settings::own()),
            r => r.map_err(|e| Error::with(cbb_core::en!("cannot read the settings {}", file.display()), e))?,
        };
        parse(&text, false).map_err(|w| at(file, &w))
    }

    /// Reads the file in the folder of a hub's server, if there is one.
    pub fn read_hub(folder: &Path) -> Result<Settings> {
        let file = folder.join(FILE);
        match std::fs::read_to_string(&file) {
            Ok(text) => parse(&text, true).map_err(|w| at(&file, &w)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::hub()),
            Err(e) => Err(Error::with(cbb_core::en!("cannot read the settings {}", file.display()), e)),
        }
    }
}

/// What is wrong, and in which line; none for a number that the file does not
/// name.
#[derive(Debug, PartialEq, Eq)]
struct Bad(Option<usize>, String);

fn at(file: &Path, bad: &Bad) -> Error {
    let file = file.display();
    Error::msg(match bad {
        Bad(Some(line), why) => format!("{file}, line {line}: {why}"),
        Bad(None, why) => format!("{file}: {why}"),
    })
}

/// A number of bytes, or one with K, M or G.
fn size(s: &str) -> Option<u64> {
    let (digits, unit) = match s.bytes().last()? {
        b'K' => (s.get(..s.len() - 1)?, 1 << 10),
        b'M' => (s.get(..s.len() - 1)?, 1 << 20),
        b'G' => (s.get(..s.len() - 1)?, 1 << 30),
        _ => (s, 1u64),
    };
    count(digits)?.checked_mul(unit)
}

fn count(s: &str) -> Option<u64> {
    s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse().ok())?
}

fn address(s: &str) -> Option<SocketAddr> {
    match s.strip_prefix(':') {
        Some(port) => Some(SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), port.parse().ok()?)),
        None => s.parse().ok(),
    }
}

/// How a number is written.
type Number = fn(&str) -> Option<u64>;

/// A number of the whole server by its name.
fn total<'t>(t: &'t mut Totals, name: &str) -> Option<(&'t mut u64, Number)> {
    Some(match name {
        "mailboxes" => (&mut t.boxes, count),
        "connections" => (&mut t.live, count),
        "handshakes" => (&mut t.handshakes, count),
        "bodies" => (&mut t.bodies, count),
        "memory" => (&mut t.waiting, size),
        "disk" => (&mut t.disk, size),
        _ => return None,
    })
}

/// A number of a tier by its name.
fn of_tier<'t>(t: &'t mut Tier, name: &str) -> Option<(&'t mut u64, Number)> {
    Some(match name {
        "packets" => (&mut t.packets, count),
        "room" => (&mut t.room, size),
        "speed" => (&mut t.kept.rate, size),
        "burst" => (&mut t.kept.burst, size),
        "relay-speed" => (&mut t.relay.rate, size),
        "relay-burst" => (&mut t.relay.burst, size),
        _ => return None,
    })
}

/// How long the server waits, by the name of the setting: seconds from 1 to a
/// day. With 0 whoever holds a connection and says nothing would keep it.
fn wait<'t>(t: &'t mut Times, name: &str) -> Option<&'t mut Duration> {
    Some(match name {
        "greeting-seconds" => &mut t.greeting,
        "idle-seconds" => &mut t.idle,
        "upload-seconds" => &mut t.window,
        _ => return None,
    })
}

fn seconds(s: &str) -> Option<Duration> {
    count(s).filter(|n| (1..=DAY).contains(n)).map(Duration::from_secs)
}

/// Three shares, each written as one of so many parts: 1/64. None is over the
/// whole, and none is nothing.
fn shares(s: &str) -> Option<[u64; 3]> {
    let part = |s: &str| count(s.strip_prefix("1/")?).filter(|n| *n > 0);
    let all: Option<Vec<u64>> = s.split_whitespace().map(part).collect();
    all?.try_into().ok()
}

/// The line without its comment, which begins where it does or after a space.
fn bare(line: &str) -> &str {
    let from = line.char_indices().find(|(i, c)| {
        *c == '#' && line.get(..*i).is_some_and(|before| before.is_empty() || before.ends_with(char::is_whitespace))
    });
    from.and_then(|(i, _)| line.get(..i)).unwrap_or(line).trim()
}

/// Whether the file says that the server answers everybody. It changes what
/// the other settings mean, so it is read before them.
fn is_open(text: &str) -> bool {
    text.lines()
        .map(bare)
        .take_while(|l| !l.starts_with('['))
        .any(|l| l.split_once('=').is_some_and(|(n, v)| (n.trim(), v.trim()) == ("path", "none")))
}

fn parse(text: &str, hub: bool) -> std::result::Result<Settings, Bad> {
    let open = !hub && is_open(text);
    let mut s = match (hub, open) {
        (true, _) => Settings::hub(),
        (_, true) => Settings::open(),
        _ => Settings::own(),
    };
    // Where each setting stands, for what is wrong only together.
    let mut lines: Vec<(Option<u8>, String, usize)> = Vec::new();
    let mut named: Vec<u8> = Vec::new();
    let mut section = None;
    let (mut cert, mut key, mut header) = (None, None, None);
    for (i, line) in text.lines().enumerate() {
        let (n, line) = (i + 1, bare(line));
        let bad = |why: String| Bad(Some(n), why);
        if line.is_empty() {
            continue;
        }
        if let Some(title) = line.strip_prefix('[') {
            let number =
                title.strip_suffix(']').and_then(|t| t.strip_prefix("tier ")).and_then(|t| t.trim().parse().ok());
            let number: u8 = number.ok_or_else(|| bad(format!("{line} is no section; a tier is [tier 0]")))?;
            if !open && number != 0 {
                return Err(bad("only a server with path = none has other tiers than 0".into()));
            }
            if named.contains(&number) || named.len() == MAX_TIERS {
                return Err(bad(format!("each tier has one section, and there are {MAX_TIERS} at most")));
            }
            named.push(number);
            if open {
                s.tiers.push(Tier { number, ..Tier::NO_PASS });
            }
            section = Some(number);
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            return Err(bad(format!("{line} is no setting; one is NAME = VALUE")));
        };
        let (name, value) = (name.trim(), value.trim());
        if lines.iter().any(|(of, was, _)| *of == section && was == name) {
            return Err(bad(format!("{name} stands here a second time")));
        }
        lines.push((section, name.into(), n));
        // The path is a secret, and this goes into a log.
        let wrong = || match name {
            "path" => bad("path is 8 to 64 letters, digits, - or _, or the word none".into()),
            _ => bad(format!("{name} does not take the value {value:?}")),
        };
        let number = match section {
            None => total(&mut s.totals, name),
            Some(of) => s.tiers.iter_mut().find(|t| t.number == of).and_then(|t| of_tier(t, name)),
        };
        if let Some((to, read)) = number {
            *to = read(value).ok_or_else(wrong)?;
            continue;
        }
        if section.is_none() {
            if let Some(to) = wait(&mut s.times, name) {
                *to = seconds(value).ok_or_else(wrong)?;
                continue;
            }
            match name {
                "upload-piece" => {
                    s.times.piece = size(value).filter(|n| *n > 0).ok_or_else(wrong)?;
                    continue;
                }
                "shares" if open => {
                    s.totals.shares = shares(value).ok_or_else(wrong)?;
                    continue;
                }
                "shares" => {
                    return Err(bad(
                        "only a server with path = none has shares: whoever has the link of another is trusted".into(),
                    ));
                }
                "busy-shares" => {
                    s.totals.busy_shares = shares(value).ok_or_else(wrong)?;
                    continue;
                }
                _ => {}
            }
        }
        let known = section.is_none()
            && ["listen", "folder", "path", "certificate", "certificate-key", "client-header"].contains(&name);
        if !known {
            let place = section.map(|n| format!(" of tier {n}")).unwrap_or_default();
            return Err(bad(format!("there is no setting {name}{place}")));
        }
        if hub {
            return Err(bad(format!("on a hub the service of cbb sets {name}")));
        }
        if value.is_empty() {
            return Err(wrong());
        }
        match name {
            "listen" => s.listen = address(value).ok_or_else(wrong)?,
            "folder" => s.folder = Some(value.into()),
            "path" if open => {}
            "path" => {
                let words: Option<Vec<_>> = value.split_whitespace().map(SecretPath::read).collect();
                s.door = Door::Named(words.ok_or_else(wrong)?);
            }
            "certificate" => cert = Some(PathBuf::from(value)),
            "certificate-key" => key = Some(PathBuf::from(value)),
            _ => header = Some(value.to_ascii_lowercase()),
        }
    }
    let line = |tier, name: &str| lines.iter().find(|(of, was, _)| *of == tier && was == name).map(|l| l.2);
    if !hub {
        s.front = match (cert, key, header) {
            (None, None, None) => Front::Tls(Keys::Own),
            (Some(c), Some(k), None) => Front::Tls(Keys::Files(c, k)),
            (None, None, Some(h)) => Front::Behind(h),
            (_, _, Some(_)) => {
                let why = "behind a web server there is no certificate here: the web server has it";
                return Err(Bad(line(None, "client-header"), why.into()));
            }
            (c, ..) => {
                let there = if c.is_some() { "certificate" } else { "certificate-key" };
                return Err(Bad(line(None, there), "certificate and certificate-key go together".into()));
            }
        };
    }
    s.tiers.sort_by_key(|t| t.number);
    let shares = open;
    let checked = s.tiers.iter().try_for_each(check_tier).and_then(|()| s.totals.check(&s.tiers, shares));
    checked.map_err(|w: Wrong| Bad(line(w.tier, w.name), Error::from(w).to_string()))?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::{GIB, KIB, MIB, Speed};

    /// The settings of a server that answers everybody.
    fn read(text: &str) -> std::result::Result<Settings, Bad> {
        parse(&format!("path = none\n{text}"), false).map_err(|Bad(n, why)| Bad(n.map(|n| n - 1), why))
    }

    /// Each example says every number as the code has it, and leaves none out.
    #[test]
    fn the_examples_are_the_defaults() {
        assert_eq!(parse("", false).unwrap(), Settings::own());
        example(EXAMPLE, Settings::own(), &[]);
        example(OPEN_EXAMPLE, Settings { tiers: vec![Tier::NO_PASS], ..Settings::open() }, &["shares"]);
    }

    fn example(text: &str, s: Settings, more: &[&str]) {
        assert_eq!(parse(text, false).unwrap(), s);
        let named = |name: &str| text.lines().any(|l| l.trim_start_matches('#').starts_with(&format!("{name} = ")));
        let all = [
            "listen",
            "folder",
            "path",
            "certificate",
            "certificate-key",
            "client-header",
            "mailboxes",
            "connections",
            "handshakes",
            "bodies",
            "memory",
            "disk",
            "greeting-seconds",
            "idle-seconds",
            "upload-piece",
            "upload-seconds",
            "busy-shares",
            "packets",
            "room",
            "speed",
            "burst",
            "relay-speed",
            "relay-burst",
        ];
        for name in all.iter().chain(more) {
            assert!(named(name), "{name}");
        }
        // Each number that the example names counts: another one is heard.
        for (i, l) in text.lines().enumerate().filter(|(_, l)| l.contains(" = ") && !l.starts_with('#')) {
            let (name, _) = l.split_once(" = ").unwrap();
            let other = match name {
                "listen" => "127.0.0.1:1",
                "path" => "none-but-us",
                "packets" => "63",
                "disk" => "100G",
                "greeting-seconds" | "idle-seconds" | "upload-seconds" => "9",
                "shares" | "busy-shares" => "1/9 1/9 1/3",
                "memory" => "1G",
                _ => "2000000",
            };
            let line = format!("{name} = {other}");
            let with: Vec<&str> = text.lines().enumerate().map(|(n, was)| if n == i { &line } else { was }).collect();
            // A speed without a burst is refused, which is heard too.
            assert_ne!(parse(&with.join("\n"), false).as_ref(), Ok(&s), "{name}");
        }
    }

    #[test]
    fn each_setting_goes_where_it_belongs() {
        let s = read(
            "listen=127.0.0.1:1 # a word\n folder = /a b#c\nclient-header = X-Source\r\nmailboxes = 64\n\
             connections = 65\nhandshakes = 16\nbodies=17\nmemory = 9M\ndisk = 1G\ngreeting-seconds = 5\n\
             idle-seconds=1\nupload-piece = 1K\nupload-seconds = 86400\nshares = 1/8 1/4  1/1\n\
             busy-shares = 1/16 1/16 1/3\n\n[tier 2]\npackets = 32\nroom = 50K\nspeed = 0\n\
             burst = 3\nrelay-speed = 1M\nrelay-burst = 2M\n[ tier 1 ]\n"
                .replace("[ tier 1 ]", "[tier 1]")
                .as_str(),
        )
        .unwrap();
        assert_eq!((s.listen.to_string(), s.folder), ("127.0.0.1:1".into(), Some("/a b#c".into())));
        assert_eq!(s.front, Front::Behind("x-source".into()));
        let (kept, relay) = (Speed { rate: 0, burst: 3 }, Speed { rate: MIB, burst: 2 * MIB });
        let two = Tier { number: 2, packets: 32, room: 50 * KIB, kept, relay };
        assert_eq!(s.tiers, [Tier { number: 1, ..Tier::NO_PASS }, two]);
        let want = Totals {
            disk: GIB,
            boxes: 64,
            live: 65,
            waiting: 9 * MIB,
            handshakes: 16,
            bodies: 17,
            shares: [8, 4, 1],
            busy_shares: [16, 16, 3],
        };
        let of = Duration::from_secs;
        let times = Times { greeting: of(5), idle: of(1), piece: KIB, window: of(DAY), ..Times::PAGE };
        assert_eq!(s.times, times);
        assert_eq!(s.totals, want);
        let s = read("certificate = c\ncertificate-key = k").unwrap();
        assert_eq!((s.front, s.tiers), (Front::Tls(Keys::Files("c".into(), "k".into())), Vec::new()));
    }

    /// Whatever is wrong, the line is named, and nothing is put in its place.
    #[test]
    fn a_wrong_line_is_named() {
        let tier = |line: &str| format!("# one\n\n[tier 0]\n{line}\n");
        for (text, line, why) in [
            ("listen".into(), 1, "listen is no setting; one is NAME = VALUE"),
            ("\nlisten = 8765".into(), 2, "listen does not take the value \"8765\""),
            ("folder =".into(), 1, "folder does not take the value \"\""),
            ("mailboxes = 100K".into(), 1, "mailboxes does not take the value \"100K\""),
            ("memory = -1".into(), 1, "memory does not take the value \"-1\""),
            ("memory = 1T".into(), 1, "memory does not take the value \"1T\""),
            ("memory = 99999999999G".into(), 1, "memory does not take the value"),
            ("memory = 1M".into(), 1, "memory: it is 10813440 at least"),
            ("disk = 1M\n[tier 0]".into(), 1, "disk: it is 5570560 at least"),
            ("greeting-seconds = 0".into(), 1, "greeting-seconds does not take the value \"0\""),
            ("idle-seconds = 86401".into(), 1, "idle-seconds does not take the value \"86401\""),
            ("upload-seconds = 1m".into(), 1, "upload-seconds does not take the value \"1m\""),
            ("upload-piece = 0".into(), 1, "upload-piece does not take the value \"0\""),
            ("shares = 1/0 1/16 1/4".into(), 1, "shares does not take the value"),
            ("shares = 2/1 1/1 1/1".into(), 1, "shares does not take the value"),
            ("shares = 1/64 1/16".into(), 1, "shares does not take the value"),
            ("shares = 1/16 1/64 1/4".into(), 1, "shares: each share is as large as the one before it"),
            ("busy-shares = 1/2 1/4 1/8".into(), 1, "busy-shares: each share is as large as the one before it"),
            ("[tier 0]\nshares = 1/64 1/16 1/4".into(), 2, "there is no setting shares of tier 0"),
            ("packets = 64".into(), 1, "there is no setting packets"),
            ("listen = :1\nlisten = :2".into(), 2, "listen stands here a second time"),
            ("[tier]".into(), 1, "[tier] is no section"),
            ("[tier 256]".into(), 1, "[tier 256] is no section"),
            ("[tier 1]\n[tier 1]".into(), 2, "each tier has one section"),
            ((0..9).map(|n| format!("[tier {n}]\n")).collect(), 9, "there are 8 at most"),
            ("certificate = c".into(), 1, "certificate and certificate-key go together"),
            ("\ncertificate-key = c".into(), 2, "certificate and certificate-key go together"),
            ("certificate = c\ncertificate-key = k\nclient-header = h".into(), 3, "behind a web server"),
            (tier("packets = many"), 4, "packets does not take the value \"many\""),
            (tier("packets = 0"), 4, "tier 0: packets: it is from 1 to 128"),
            (tier("packets = 129"), 4, "tier 0: packets: it is from 1 to 128"),
            (tier("room = 70K"), 4, "tier 0: room: it is 87040 at least"),
            (tier("speed = 1"), 4, "tier 0: speed: the longest request would take over 15 minutes"),
            (tier("burst = 0"), 4, "tier 0: burst: "),
            (tier("relay-speed = 1"), 4, "tier 0: relay-speed: the longest request would take over 15 minutes"),
            (tier("relay-burst = 0"), 4, "tier 0: relay-burst: "),
            (tier("item = 32K"), 4, "there is no setting item of tier 0"),
            (tier("mailboxes = 64"), 4, "there is no setting mailboxes of tier 0"),
        ] {
            let text: String = text;
            let Bad(at, said) = read(&text).unwrap_err();
            assert!(at == Some(line) && said.contains(why), "{text:?}: {at:?} {said}");
        }
        // The number that does not fit is a default here.
        let Bad(at, said) = read("[tier 0]\npackets = 128\nroom = 1M\nspeed = 100\n").unwrap_err();
        assert_eq!((at, said.contains("tier 0: speed")), (Some(4), true), "{said}");
        let Bad(at, said) = read("shares = 1/1000000 1/16 1/4").unwrap_err();
        assert_eq!((at, said.contains("memory")), (None, true), "{said}");
    }

    #[test]
    fn a_hub_changes_its_numbers_and_no_more() {
        let hub = |text: &str| parse(text, true);
        assert_eq!(hub("").unwrap(), Settings::hub());
        let s = hub("mailboxes = 9\n[tier 0]\npackets = 32\n").unwrap();
        assert_eq!(s.tiers, [Tier { packets: 32, ..Tier::HUB }]);
        assert_eq!(s.totals, Totals { boxes: 9, ..Totals::HUB });
        for (text, why) in [
            ("listen = :1", "on a hub the service of cbb sets listen"),
            ("folder = /x", "on a hub the service of cbb sets folder"),
            ("shares = 1/64 1/16 1/4", "only a server with path = none has shares"),
            ("path = none", "on a hub the service of cbb sets path"),
            ("[tier 1]", "only a server with path = none has other tiers"),
            ("[tier 0]\n[tier 0]", "each tier has one section"),
        ] {
            assert!(hub(text).unwrap_err().1.contains(why), "{text}");
        }
    }

    #[test]
    fn a_path_shuts_the_door() {
        let of = |text: &str| parse(text, false);
        let word = |s: &str| SecretPath::read(s).unwrap();
        for (text, door) in [
            ("", Door::Own),
            ("path = a_Path-9 # a word", Door::Named(vec![word("a_Path-9")])),
            ("path = a_Path-9  the_old_one", Door::Named(vec![word("a_Path-9"), word("the_old_one")])),
        ] {
            let s = of(text).unwrap();
            assert_eq!(s, Settings { door, ..Settings::own() }, "{text}");
        }
        assert_eq!(of("mailboxes = 100000\npath=none").unwrap(), Settings::open());
        let s = of("[tier 0]\npackets = 32").unwrap();
        assert_eq!(s.tiers, [Tier { packets: 32, ..Tier::HUB }]);
        for text in ["path = 1234567", "path = a_Path-9 none", "path = a/bcdefgh", "path ="] {
            let Bad(at, said) = of(text).unwrap_err();
            let shown = text.split(' ').nth(2).is_some_and(|w| said.contains(w));
            assert!(at == Some(1) && said.starts_with("path is 8 to 64 letters") && !shown, "{said}");
        }
        for text in ["shares = 1/64 1/16 1/4", "[tier 1]", "[tier 0]\npath = none"] {
            assert!(of(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_file_that_a_person_names_is_there() {
        let f = crate::disk::tests::Folder::new();
        let file = f.0.join(FILE);
        let e = Settings::read(&file, true).unwrap_err();
        assert!(
            e.for_log().contains("cannot read the settings") && e.for_log().contains("os error"),
            "{}",
            e.for_log()
        );
        assert_eq!(Settings::read_hub(&f.0).unwrap(), Settings::hub());
        assert_eq!(Settings::read(&file, false).unwrap(), Settings::own());
        std::fs::create_dir_all(&f.0).unwrap();
        std::fs::write(&file, "\nmailboxes = x").unwrap();
        for e in [Settings::read(&file, false).unwrap_err(), Settings::read_hub(&f.0).unwrap_err()] {
            assert_eq!(e.for_log(), format!("{}, line 2: mailboxes does not take the value \"x\"", file.display()));
        }
        // One that is there and does not read is no empty one.
        std::fs::write(&file, b"mailboxes = \xff").unwrap();
        for e in [Settings::read(&file, false).unwrap_err(), Settings::read_hub(&f.0).unwrap_err()] {
            assert!(e.for_log().contains("cannot read the settings"), "{}", e.for_log());
        }
    }
}
