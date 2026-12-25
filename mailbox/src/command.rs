// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The program cbb-mailbox: its flags and its life. On a hub the service
//! passes the same settings in a frame ([`crate::beside`]).

use std::io::Write;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use cbb_core::bytes::hex;
use cbb_core::error::{Error, Result, Wrap};

use crate::boxes::Openers;
use crate::clock::System;
use crate::limits::{MAX_TIERS, Tier, Times, Totals};
use crate::server::{Config, Front, Server};
use crate::tls::{Keys, Tls};

/// The TCP port of a hub and of cbb-mailbox. The service cbb has 8764 for
/// the local network, on the same computer.
pub const PORT: u16 = 8765;

const USAGE: &str = "\
cbb-mailbox is the server with mailboxes of cbb.

  cbb-mailbox -tier NUMBER[:NAME=VALUE,...] [flags]
  cbb-mailbox -show-key [-dir FOLDER]
  cbb-mailbox version

  -tier T            a tier of mailboxes; give it once for each, 8 at most.
                     Tier 0 is for whoever has no pass: without it opening is off.
                     item=SIZE     the largest item in copy
                     room=SIZE     the room of one mailbox for copy
                     life=SECONDS  the longest life in copy
                     message=SIZE  the largest message to send
                     rate=SIZE     bytes a second, in and out; 0 for no bound
                     burst=SIZE    bytes at full speed before that
                     What is not named is as in tier 0 without a pass:
                     item=128K,room=4M,life=3600,message=256K,rate=64K,burst=4M
  -listen ADDRESS    the address and TCP port (:8765)
  -dir FOLDER        mailboxes and the server's own key
                     ($STATE_DIRECTORY, else /var/lib/cbb-mailbox)
  -cert FILE         the certificate chain of a public CA, PEM
  -cert-key FILE     its P-256 key, PEM with PKCS #8
  -behind HEADER     behind a web server on this machine: plain HTTP, the
                     client's address in HEADER; -listen must be a loopback address
  -copies SIZE       disk for copies (32G)
  -items SIZE        disk for the other slots (8G)
  -box-items SIZE    room of one mailbox beside copy (8M)
  -groups SIZE       disk for the copies of groups (8G)
  -group SIZE        the largest copy of a group (16M)
  -mailboxes N       open mailboxes (100000)
  -places N          places for the copies of groups (100000)
  -live N            live connections (16384)
  -waiting SIZE      memory for messages that wait (512M)
  -show-key          print the server's key and end

A SIZE is a number of bytes, or one with K, M or G.
CBB_DEBUG=1 shows the details of errors and logs each request; 0 does not.
";

/// Whether the details show: as the variable CBB_DEBUG says, else as the
/// build.
pub fn debug(var: Option<&str>) -> bool {
    match var {
        Some("1") => true,
        Some("0") => false,
        _ => cfg!(debug_assertions),
    }
}

fn size(s: &str) -> Option<u64> {
    let (digits, unit) = match s.bytes().last()? {
        b'K' => (s.get(..s.len() - 1)?, 1 << 10),
        b'M' => (s.get(..s.len() - 1)?, 1 << 20),
        b'G' => (s.get(..s.len() - 1)?, 1 << 30),
        _ => (s, 1u64),
    };
    digits.bytes().all(|b| b.is_ascii_digit()).then_some(())?;
    digits.parse::<u64>().ok()?.checked_mul(unit)
}

fn tier(s: &str) -> Option<Tier> {
    let (number, rest) = s.split_once(':').unwrap_or((s, ""));
    let mut t = Tier { number: number.parse().ok()?, ..Tier::NO_PASS };
    for one in rest.split(',').filter(|_| !rest.is_empty()) {
        let (name, value) = one.split_once('=')?;
        let to = match name {
            "item" => &mut t.item,
            "room" => &mut t.room,
            "life" => &mut t.life,
            "message" => &mut t.message,
            "rate" => &mut t.rate,
            "burst" => &mut t.burst,
            _ => return None,
        };
        *to = if name == "life" { value.parse().ok()? } else { size(value)? };
    }
    Some(t)
}

fn address(s: &str) -> Option<SocketAddr> {
    match s.strip_prefix(':') {
        Some(port) => Some(SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), port.parse().ok()?)),
        None => s.parse().ok(),
    }
}

/// What the command line asks for.
struct Asked {
    show_key: bool,
    listen: SocketAddr,
    dir: PathBuf,
    front: Front,
    tiers: Vec<Tier>,
    totals: Totals,
}

fn parse(args: &[String], state_dir: Option<String>) -> Result<Asked> {
    let dir = state_dir.filter(|d| !d.is_empty()).unwrap_or_else(|| "/var/lib/cbb-mailbox".into());
    let mut a = Asked {
        show_key: false,
        listen: SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), PORT),
        dir: dir.into(),
        front: Front::Tls(Keys::Own),
        tiers: Vec::new(),
        totals: Totals::OTHER,
    };
    let (mut cert, mut key, mut behind) = (None, None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let (name, given) = match arg.split_once('=') {
            Some((n, v)) if arg.starts_with('-') => (n, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        if name == "-show-key" && given.is_none() {
            a.show_key = true;
            continue;
        }
        let known = [
            "-tier",
            "-listen",
            "-dir",
            "-cert",
            "-cert-key",
            "-behind",
            "-copies",
            "-items",
            "-box-items",
            "-groups",
            "-group",
            "-mailboxes",
            "-places",
            "-live",
            "-waiting",
        ];
        if !known.contains(&name) {
            return Err(Error::msg(cbb_core::en!("unknown argument {}; see cbb-mailbox -h", arg)));
        }
        let value = given.or_else(|| it.next().cloned());
        let v = value.ok_or_else(|| Error::msg(cbb_core::en!("{} needs a value", name)))?;
        let wrong = || Error::msg(cbb_core::en!("{} does not take the value {}", name, v));
        let bytes = || size(&v).filter(|n| *n > 0).ok_or_else(wrong);
        match name {
            "-tier" => a.tiers.push(tier(&v).ok_or_else(wrong)?),
            "-listen" => a.listen = address(&v).ok_or_else(wrong)?,
            "-dir" => a.dir = v.into(),
            "-cert" => cert = Some(PathBuf::from(v)),
            "-cert-key" => key = Some(PathBuf::from(v)),
            "-behind" => behind = Some(v.to_ascii_lowercase()),
            "-copies" => a.totals.disk[0] = bytes()?,
            "-items" => a.totals.disk[1] = bytes()?,
            "-box-items" => a.totals.others = bytes()?,
            "-groups" => a.totals.groups = bytes()?,
            "-group" => a.totals.group = bytes()?,
            "-mailboxes" => a.totals.boxes = bytes()?,
            "-places" => a.totals.places = bytes()?,
            "-live" => a.totals.live = bytes()?,
            _ => a.totals.waiting = bytes()?,
        }
    }
    a.front = match (cert, key, behind) {
        (None, None, None) => Front::Tls(Keys::Own),
        (Some(c), Some(k), None) => Front::Tls(Keys::Files(c, k)),
        (None, None, Some(h)) => Front::Behind(h),
        (_, _, Some(_)) => {
            return Err(Error::msg(cbb_core::en!("-behind takes no certificate: the web server has it")));
        }
        _ => return Err(Error::msg(cbb_core::en!("-cert and -cert-key go together"))),
    };
    a.tiers.sort_by_key(|t| t.number);
    let twice = a.tiers.windows(2).any(|w| matches!(w, [x, y] if x.number == y.number));
    if twice || a.tiers.len() > MAX_TIERS {
        return Err(Error::msg(cbb_core::en!("give each tier once, and 8 at most")));
    }
    if a.tiers.is_empty() && !a.show_key {
        return Err(Error::msg(cbb_core::en!(
            "no tier is on, so nobody could open a mailbox: give one with -tier; -tier 0 is for whoever has no pass"
        )));
    }
    Ok(a)
}

fn serve(a: Asked, debug: bool, stop: impl FnOnce(&Server) + Send + 'static) -> Result<()> {
    let server = Arc::new(Server::start(Config {
        listen: a.listen,
        dir: a.dir,
        front: a.front,
        openers: Openers::Anyone,
        tiers: a.tiers,
        totals: a.totals,
        times: Times::PAGE,
        debug,
        clock: Arc::new(System),
        log: Arc::new(|s| eprintln!("{s}")),
    })?);
    let s = server.clone();
    std::thread::spawn(move || {
        stop(&s);
        s.stop();
    });
    let r = server.wait().map_or(Ok(()), Err);
    server.stop();
    r
}

/// Runs the program and returns its exit status.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    run(
        args,
        std::env::var("STATE_DIRECTORY").ok(),
        std::env::var("CBB_DEBUG").ok(),
        |_| crate::sys::wait_for_stop(),
        out,
        err,
    )
}

fn run(
    args: &[String],
    state_dir: Option<String>,
    debug_var: Option<String>,
    stop: impl FnOnce(&Server) + Send + 'static,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match args.first().map(String::as_str) {
        Some("version" | "-version" | "--version") => {
            let _ = writeln!(out, "cbb-mailbox {}", version());
            return 0;
        }
        Some("-h" | "-help" | "--help" | "help") => {
            let _ = write!(out, "{USAGE}");
            return 0;
        }
        _ => {}
    }
    let debug = debug(debug_var.as_deref());
    // The standard error is this program's log, so the cause is there in a
    // release too: whoever reads it runs the server.
    let mut tell = |e: Error| {
        let _ = writeln!(err, "cbb-mailbox: {}", e.for_log());
    };
    let a = match parse(args, state_dir) {
        Ok(a) => a,
        Err(e) => {
            tell(e);
            return 2;
        }
    };
    let done = if a.show_key { show_key(&a).map(|k| drop(writeln!(out, "{k}"))) } else { serve(a, debug, stop) };
    match done {
        Ok(()) => 0,
        Err(e) => {
            tell(e);
            1
        }
    }
}

/// The key of the server, which is made if there is none yet.
fn show_key(a: &Asked) -> Result<String> {
    let Front::Tls(keys) = &a.front else {
        return Err(Error::msg(cbb_core::en!("behind a web server the server has no key of its own")));
    };
    crate::disk::private_dir(&a.dir).map_err(|e| Error::with(cbb_core::en!("cannot make {}", a.dir.display()), e))?;
    Ok(hex(&Tls::load(keys.clone(), &a.dir).wrap(cbb_core::en!("cannot show the server's key"))?.key()))
}

/// The version of the release that built it, as the other programs say it.
fn version() -> &'static str {
    option_env!("CBB_VERSION").unwrap_or("dev")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::tests::Folder;
    use crate::limits::{GIB, KIB, MIB};

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    fn says(s: &str, dir: &Folder, debug: &str) -> (i32, String, String) {
        says_until(s, dir, debug, |_| {})
    }

    fn says_until(
        s: &str,
        dir: &Folder,
        debug: &str,
        stop: impl FnOnce(&Server) + Send + 'static,
    ) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let state = Some(dir.0.display().to_string());
        let status = run(&args(s), state, Some(debug.into()), stop, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn the_flags_say_what_they_do() {
        let a = parse(&args("-tier 0"), None).unwrap();
        assert_eq!((a.tiers, a.totals, a.listen.to_string()), (vec![Tier::NO_PASS], Totals::OTHER, "[::]:8765".into()));
        assert_eq!((a.dir, a.front), ("/var/lib/cbb-mailbox".into(), Front::Tls(Keys::Own)));
        let line = "-tier 2:item=1M,room=2M,life=60,message=1K,rate=0,burst=3 -tier=1 -listen 127.0.0.1:1 -dir=d \
                    -copies 1G -items 2G -box-items 3M -groups 7G -group 8M -mailboxes 4 -places 9 -live 5 -waiting 6K -behind X-Source";
        let a = parse(&args(&line.replace('\\', "")), Some("s".into())).unwrap();
        let two = Tier { number: 2, item: MIB, room: 2 * MIB, life: 60, message: KIB, rate: 0, burst: 3 };
        assert_eq!(a.tiers, [Tier { number: 1, ..Tier::NO_PASS }, two]);
        let (disk, waiting) = ([GIB, 2 * GIB], 6 * KIB);
        let want =
            Totals { others: 3 * MIB, disk, groups: 7 * GIB, group: 8 * MIB, boxes: 4, places: 9, live: 5, waiting };
        assert_eq!(a.totals, want);
        assert_eq!((a.dir, a.front), ("d".into(), Front::Behind("x-source".into())));
        let a = parse(&args("-tier 0 -cert c -cert-key k"), Some("s".into())).unwrap();
        assert_eq!((a.dir, a.front), ("s".into(), Front::Tls(Keys::Files("c".into(), "k".into()))));
        // The defaults of the help are those of the code.
        let t = Tier::NO_PASS;
        let k = |n: u64| if n.is_multiple_of(MIB) { format!("{}M", n / MIB) } else { format!("{}K", n / KIB) };
        let said = format!(
            "item={},room={},life={},message={},rate={},burst={}",
            k(t.item),
            k(t.room),
            t.life,
            k(t.message),
            k(t.rate),
            k(t.burst)
        );
        assert!(USAGE.contains(&said), "{said}");
        let o = Totals::OTHER;
        for (flag, d) in [
            ("-copies SIZE", format!("({}G)", o.disk[0] / GIB)),
            ("-items SIZE", format!("({}G)", o.disk[1] / GIB)),
            ("-box-items SIZE", format!("({}M)", o.others / MIB)),
            ("-groups SIZE", format!("({}G)", o.groups / GIB)),
            ("-group SIZE", format!("({}M)", o.group / MIB)),
            ("-mailboxes N", format!("({})", o.boxes)),
            ("-places N", format!("({})", o.places)),
            ("-live N", format!("({})", o.live)),
            ("-waiting SIZE", format!("({}M)", o.waiting / MIB)),
            ("-listen ADDRESS", format!("(:{PORT})")),
        ] {
            let line = USAGE.lines().find(|l| l.contains(flag)).unwrap();
            assert!(line.contains(&d), "{line}");
        }
    }

    #[test]
    fn a_wrong_line_is_refused() {
        let f = Folder::new();
        for bad in [
            "",
            "serve",
            "-tier",
            "-tier x",
            "-tier 0:item",
            "-tier 0:thing=1",
            "-tier 0:item=1T",
            "-tier 0:item=-1",
            "-tier 256",
            "-tier 1 -tier 1",
            "-tier 0 -tier 1 -tier 2 -tier 3 -tier 4 -tier 5 -tier 6 -tier 7 -tier 8",
            "-tier 0 -listen 8765",
            "-tier 0 -copies 0",
            "-tier 0 -copies 99999999999999999999G",
            "-tier 0 -cert c",
            "-tier 0 -cert c -cert-key k -behind H",
            "-tier 0 -show-key=1",
            "-open",
        ] {
            let (status, out, err) = says(bad, &f, "0");
            assert_eq!((status, out.as_str()), (2, ""), "{bad}");
            assert!(err.starts_with("cbb-mailbox: "), "{bad}: {err}");
        }
        assert!(!f.0.exists(), "nothing was made");
    }

    #[test]
    fn it_serves_until_it_is_stopped() {
        let f = Folder::new();
        assert_eq!(says("-tier 0 -listen 127.0.0.1:0", &f, "0"), (0, String::new(), String::new()));
        let (status, key, _) = says("-show-key", &f, "0");
        assert_eq!((status, key.trim().len()), (0, 64));
        assert_eq!(says("-show-key", &f, "0").1, key);
        assert_eq!(says("-show-key -behind X", &f, "0").0, 1);
    }

    /// The log has the message and the cause, in a release too.
    #[test]
    fn a_failed_start_says_why() {
        let f = Folder::new();
        std::fs::write(&f.0, b"a file where the folder should be").unwrap();
        for debug in ["1", "0"] {
            let (status, _, err) = says("-tier 0 -listen 127.0.0.1:0", &f, debug);
            assert_eq!(status, 1);
            assert!(err.contains("cannot make the folder") && err.contains("os error"), "{err}");
        }
        std::fs::remove_file(&f.0).unwrap();
        let (status, _, err) = says("-tier 0:item=9M -listen 127.0.0.1:0", &f, "0");
        assert_eq!(status, 1);
        assert!(err.contains("tier 0: the room must hold the largest item"), "{err}");
        assert_eq!((debug(None), debug(Some("x"))), (cfg!(debug_assertions), cfg!(debug_assertions)));
    }

    /// A server that ends by an error of its own says the cause in both
    /// modes: a new start with CBB_DEBUG=1 would not bring the error back.
    #[test]
    fn an_end_by_an_error_says_why() {
        for debug in ["1", "0"] {
            let f = Folder::new();
            let (status, _, err) = says_until("-tier 0 -listen 127.0.0.1:0", &f, debug, |s| {
                assert!(!s.accept_from(|| Err(std::io::Error::other("the listener is gone"))));
            });
            assert_eq!(status, 1);
            assert!(err.contains("cannot accept connections any more: the listener is gone"), "{err}");
        }
    }

    #[test]
    fn it_says_its_version_and_its_flags() {
        let f = Folder::new();
        for asks in ["version", "--version"] {
            assert_eq!(says(asks, &f, "0"), (0, format!("cbb-mailbox {}\n", version()), String::new()));
        }
        for asks in ["-h", "--help"] {
            assert_eq!(says(asks, &f, "0"), (0, USAGE.to_string(), String::new()));
        }
    }
}
