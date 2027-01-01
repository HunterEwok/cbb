// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-bug, the receiver of bug reports at `https://bug.cbb.tools/`
//! (docs/core-api.md, "Bug reports"), behind nginx, which ends TLS, keeps
//! no client address in its log and passes each POST to a loopback port.
//! It checks that a body is a sealed report, keeps it in a folder of the
//! day and the break, and answers `{"fixed_in"}` from `fixed.json` (the
//! fingerprints the robot knows a fixing version for). It cannot read a
//! report: cbb-digest (src/digestd) takes them sealed from its feed on
//! another loopback port and opens them with the robot's secret.
//!
//! The robot's safeguards: a body larger than twice the largest report an
//! app builds is refused; past `PER_BREAK` reports of one break and
//! version in a day, `PER_DAY` reports in a day or `MAX_TOTAL` bytes in
//! all it answers 503, so that the apps keep theirs and send them later; one source takes at most its share of
//! the day (`PER_SOURCE` for an IPv4 address or an IPv6 /64, `PER_WIDE`
//! for an IPv6 /48), past which it answers 503 too, so that no one source
//! fills the day; and a day's reports go after `KEEP_DAYS`. The source is
//! the prefix nginx names in `X-CBB-Source` and `X-CBB-Source-Wide`, and
//! every report without it shares one source; it is counted in memory for
//! the day only, never written or logged.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cbb_core::bug;

use crate::error::{Context, Error, Result};

/// The largest body taken: twice the largest an app posts. nginx's
/// `client_max_body_size` in packaging/linux/nginx-bug.conf is the same.
pub const MAX_BODY: usize = 2 * bug::MAX_POST;
/// The reports of one break and version kept in a day.
pub const PER_BREAK: usize = 20;
/// The reports kept in a day, in all.
pub const PER_DAY: usize = 5000;
/// The reports one IPv4 address or IPv6 /64 may have kept in a day.
pub const PER_SOURCE: usize = PER_DAY / 50;
/// The reports one IPv6 /48 may have kept in a day.
pub const PER_WIDE: usize = PER_DAY / 10;
/// The longest source name taken from nginx.
const MAX_SOURCE: usize = 64;
/// The bytes of reports kept in all; past them it takes no more.
pub const MAX_TOTAL: u64 = 2 << 30;
/// The days a day's reports are kept.
pub const KEEP_DAYS: i64 = 30;
/// The connections served at once.
const CONNECTIONS: usize = 64;
/// How long a connection may take.
const TIMEOUT: Duration = Duration::from_secs(20);
/// How long a closing connection reads what its client still sends.
const LINGER: Duration = Duration::from_secs(2);
/// The most bytes of the request line and headers.
const MAX_HEAD: usize = 8 * 1024;
/// The most reports the feed gives in one answer.
pub const FEED_MAX: usize = 500;
/// The bytes of posts past which the feed's answer stops.
pub const FEED_BYTES: usize = 8 << 20;

/// What the receiver counts within a day.
#[derive(Default)]
struct Day {
    day: String,
    all: usize,
    breaks: HashMap<String, usize>,
    /// The bytes of every report kept, of all days.
    total: u64,
    /// The reports kept today from each source, by its prefix.
    sources: HashMap<String, usize>,
}

/// Where a request came from, as nginx names it: an IPv4 address or an
/// IPv6 /64, and an IPv4 address or an IPv6 /48; empty when not named.
#[derive(Default, Debug, PartialEq)]
pub struct Source {
    pub narrow: String,
    pub wide: String,
}

/// The receiver: where it keeps the reports, and today's counts.
pub struct Receiver {
    dir: PathBuf,
    day: Mutex<Day>,
}

/// The answer to a request: its status and body.
#[derive(Debug, PartialEq)]
pub struct Answer {
    pub status: u16,
    pub body: String,
}

impl Answer {
    fn error(status: u16, why: &str) -> Answer {
        Answer { status, body: serde_json::json!({ "error": why }).to_string() }
    }
}

/// Whether s is a version as the apps name theirs: digits, letters, dots,
/// pluses and dashes.
fn version_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
        && !s.contains("..")
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-'))
}

/// Whether name is a day's folder, `YYYY-MM-DD`.
fn day_folder(name: &str) -> bool {
    name.len() == 10
        && name.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

/// The bytes of the files under dir.
fn bytes(dir: &Path) -> u64 {
    let mut total = 0u64;
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(meta) = std::fs::symlink_metadata(e.path()) else { continue };
        total = total.saturating_add(if meta.is_dir() { bytes(&e.path()) } else { meta.len() });
    }
    total
}

/// How many files each folder in dir holds, by its name.
fn files_in_each(dir: &Path) -> HashMap<String, usize> {
    let mut out = HashMap::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let n = std::fs::read_dir(e.path())
            .into_iter()
            .flatten()
            .flatten()
            .filter(|f| f.file_type().is_ok_and(|t| t.is_file()))
            .count();
        out.insert(e.file_name().to_string_lossy().into_owned(), n);
    }
    out
}

impl Receiver {
    pub fn new(dir: &Path) -> Result<Receiver> {
        std::fs::create_dir_all(dir).context(format!("cannot make {}", dir.display()))?;
        Ok(Receiver { dir: dir.to_path_buf(), day: Mutex::new(Day::default()) })
    }

    /// The version that fixes fingerprint, from fixed.json; empty when the
    /// robot knows none.
    fn fixed_in(&self, fingerprint: &str) -> String {
        std::fs::read(self.dir.join("fixed.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<HashMap<String, String>>(&b).ok())
            .and_then(|m| m.get(fingerprint).cloned())
            .filter(|v| version_ok(v))
            .unwrap_or_default()
    }

    /// The counts at the start of today, or at the receiver's start on a
    /// day: the days older than KEEP_DAYS removed, the bytes of the rest,
    /// and today's reports as its folder holds them.
    fn new_day(&self, today: &str, now_ms: i64) -> Day {
        let oldest = bug::day(now_ms.saturating_sub(KEEP_DAYS.saturating_mul(86_400_000)));
        for e in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if day_folder(&name)
                && name < oldest
                && let Err(err) = std::fs::remove_dir_all(e.path())
            {
                eprintln!("cbb-bug: cannot remove the old reports in {}: {err}", e.path().display());
            }
        }
        let total = bytes(&self.dir);
        let breaks = files_in_each(&self.dir.join(today));
        let all = breaks.values().sum();
        Day { day: today.to_string(), all, breaks, total, sources: HashMap::new() }
    }

    /// Takes a posted body at now_ms: keeps it when the day's counts allow,
    /// and answers.
    pub fn take(&self, body: &[u8], now_ms: i64) -> Answer {
        self.take_from(body, now_ms, &Source::default())
    }

    /// take, counting the report against the shares of from.
    pub fn take_from(&self, body: &[u8], now_ms: i64, from: &Source) -> Answer {
        use base64::Engine as _;
        if body.len() > MAX_BODY {
            return Answer::error(413, "the report is too large");
        }
        let Ok(p) = serde_json::from_slice::<bug::Post>(body) else {
            return Answer::error(400, "this is not a report");
        };
        let sealed = base64::engine::general_purpose::STANDARD.decode(&p.sealed).unwrap_or_default();
        if p.v != 1
            || p.fingerprint.len() != 16
            || !p.fingerprint.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            || !version_ok(&p.version)
            || sealed.len() <= cbb_core::seal::OVERHEAD
        {
            return Answer::error(400, "this is not a report");
        }
        let answer =
            Answer { status: 200, body: serde_json::json!({ "fixed_in": self.fixed_in(&p.fingerprint) }).to_string() };
        let today = bug::day(now_ms);
        let key = format!("{}-{}", p.fingerprint, p.version);
        let n = {
            let mut d = self.day.lock().unwrap();
            if d.day != today {
                *d = self.new_day(&today, now_ms);
            }
            let seen = d.breaks.get(&key).copied().unwrap_or(0);
            // Past a break's count it answers 503 too: an app keeps its
            // report for later, so that posts of a break's fingerprint by
            // anyone else never drop the reports of that break.
            if seen >= PER_BREAK {
                return Answer::error(503, "no more reports of this break are taken today");
            }
            if d.all >= PER_DAY || d.total.saturating_add(body.len() as u64) > MAX_TOTAL {
                return Answer::error(503, "no more reports are taken now");
            }
            // A report whose source nginx did not name counts against one
            // shared share, never against none.
            let narrow =
                Some(if from.narrow.is_empty() { "unknown".to_string() } else { format!("n {}", from.narrow) });
            let wide = (!from.wide.is_empty() && from.wide != from.narrow).then(|| format!("w {}", from.wide));
            let over = |k: &Option<String>, max: usize| {
                k.as_ref().is_some_and(|k| d.sources.get(k).copied().unwrap_or(0) >= max)
            };
            if over(&narrow, PER_SOURCE) || over(&wide, PER_WIDE) {
                return Answer::error(503, "no more reports are taken from here today");
            }
            for k in [narrow, wide].into_iter().flatten() {
                *d.sources.entry(k).or_insert(0) += 1;
            }
            d.all += 1;
            d.total = d.total.saturating_add(body.len() as u64);
            d.breaks.insert(key.clone(), seen + 1);
            seen
        };
        let folder = self.dir.join(&today).join(&key);
        let kept = std::fs::create_dir_all(&folder).and_then(|()| {
            let path = folder.join(format!("{n:02}-{now_ms}.json"));
            let tmp = path.with_extension("tmp");
            std::fs::write(&tmp, body)?;
            std::fs::rename(&tmp, &path)
        });
        if let Err(e) = kept {
            eprintln!("cbb-bug: cannot keep a report in {}: {e}", folder.display());
            return Answer::error(503, "the report cannot be kept now");
        }
        answer
    }

    /// The sealed reports kept at or after since_ms, oldest first, at most
    /// FEED_MAX of them or FEED_BYTES of posts: `{"reports": [{"id",
    /// "at_ms", "post"}], "more"}`, for cbb-digest, which holds the
    /// robot's secret. They are as sealed as the apps posted them.
    pub fn feed(&self, since_ms: i64) -> Answer {
        let mut found: Vec<(i64, String, PathBuf)> = Vec::new();
        for day in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let d = day.file_name().to_string_lossy().into_owned();
            // A day's folder before since's day holds nothing as new.
            if !day_folder(&d) || d < bug::day(since_ms.max(1)) {
                continue;
            }
            for brk in std::fs::read_dir(day.path()).into_iter().flatten().flatten() {
                let b = brk.file_name().to_string_lossy().into_owned();
                for f in std::fs::read_dir(brk.path()).into_iter().flatten().flatten() {
                    let name = f.file_name().to_string_lossy().into_owned();
                    let Some(ms) = name
                        .strip_suffix(".json")
                        .and_then(|n| n.split_once('-'))
                        .and_then(|(_, ms)| ms.parse::<i64>().ok())
                    else {
                        continue;
                    };
                    if ms >= since_ms {
                        found.push((ms, format!("{d}/{b}/{name}"), f.path()));
                    }
                }
            }
        }
        found.sort();
        let (mut reports, mut bytes, mut more) = (Vec::new(), 0usize, false);
        for (ms, id, path) in found {
            if reports.len() >= FEED_MAX || bytes >= FEED_BYTES {
                more = true;
                break;
            }
            let Ok(post) = std::fs::read_to_string(&path) else { continue };
            bytes += post.len();
            reports.push(serde_json::json!({ "id": id, "at_ms": ms, "post": post }));
        }
        Answer { status: 200, body: serde_json::json!({ "reports": reports, "more": more }).to_string() }
    }

    /// Serves one connection of the feed: `GET /reports?since=MS`.
    fn serve_feed(&self, stream: TcpStream) -> Result<()> {
        stream.set_read_timeout(Some(TIMEOUT)).context("a connection")?;
        stream.set_write_timeout(Some(TIMEOUT)).context("a connection")?;
        let mut r = BufReader::new(stream.try_clone().context("a connection")?);
        let answer = match read_request_up_to(&mut r, 0) {
            Ok(q) if q.method == "GET" => match q.path.strip_prefix("/reports?since=").map(str::parse::<i64>) {
                Some(Ok(since)) => self.feed(since),
                _ => Answer::error(404, "ask for /reports?since=MS"),
            },
            Ok(_) => Answer::error(405, "get the reports"),
            Err(_) => Answer::error(400, "the request does not read"),
        };
        write_answer(&stream, &answer)
    }

    /// Serves one connection: one request, then it closes.
    fn serve_one(&self, stream: TcpStream) -> Result<()> {
        stream.set_read_timeout(Some(TIMEOUT)).context("a connection")?;
        stream.set_write_timeout(Some(TIMEOUT)).context("a connection")?;
        let mut r = BufReader::new(stream.try_clone().context("a connection")?);
        let answer = match read_request(&mut r) {
            Ok((method, body, from)) if method == "POST" => self.take_from(&body, crate::uptime::wall_ms(), &from),
            Ok(_) => Answer::error(405, "post a report"),
            Err(e) => {
                let status = if e.to_string().contains("too large") { 413 } else { 400 };
                Answer::error(status, "the request does not read")
            }
        };
        write_answer(&stream, &answer)?;
        linger(&stream, r, MAX_HEAD + MAX_BODY);
        Ok(())
    }
}

/// Closes the connection that `r` reads, which got its answer. What the client
/// still sends, at most `most` bytes of it, is read and dropped for a moment: closing
/// with unread bytes resets the connection, and some systems (macOS) then drop the
/// answer the client has not read yet.
pub(crate) fn linger(stream: &TcpStream, r: impl Read, most: usize) {
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let _ = stream.set_read_timeout(Some(LINGER));
    let _ = std::io::copy(&mut r.take(most as u64), &mut std::io::sink());
}

/// Whether s is a source as nginx names it: an address or a prefix.
fn source_ok(s: &str) -> bool {
    s.len() <= MAX_SOURCE && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'.' || b == b':')
}

/// A request as the receivers read it: one per connection.
#[derive(Default, Debug)]
pub(crate) struct Request {
    pub method: String,
    pub path: String,
    pub body: Vec<u8>,
    pub from: Source,
    /// The token of an `Authorization: Bearer` header, if any.
    pub bearer: String,
}

/// Reads a request's method, body and source, the body at most MAX_BODY.
fn read_request(r: &mut impl BufRead) -> Result<(String, Vec<u8>, Source)> {
    let q = read_request_up_to(r, MAX_BODY)?;
    Ok((q.method, q.body, q.from))
}

/// Reads a request: the head at most MAX_HEAD bytes, the body as long as
/// its Content-Length and at most max_body.
pub(crate) fn read_request_up_to(r: &mut impl BufRead, max_body: usize) -> Result<Request> {
    let mut head = 0usize;
    let mut line = String::new();
    let mut next = |r: &mut dyn BufRead, line: &mut String| -> Result<()> {
        line.clear();
        let n = r.take((MAX_HEAD - head.min(MAX_HEAD)) as u64).read_line(line).context("the request does not read")?;
        head += n;
        if n == 0 || !line.ends_with('\n') {
            return Err(Error::msg("the request's head is too large or cut short"));
        }
        Ok(())
    };
    next(r, &mut line)?;
    let mut words = line.split(' ');
    let method = words.next().unwrap_or_default().to_string();
    let path = words.next().unwrap_or_default().to_string();
    let mut len: Option<usize> = None;
    let mut from = Source::default();
    let mut bearer = String::new();
    loop {
        next(r, &mut line)?;
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                len = Some(v.trim().parse().map_err(|_| Error::msg("the content length does not read"))?);
            } else if k.trim().eq_ignore_ascii_case("x-cbb-source") && source_ok(v.trim()) {
                from.narrow = v.trim().to_string();
            } else if k.trim().eq_ignore_ascii_case("x-cbb-source-wide") && source_ok(v.trim()) {
                from.wide = v.trim().to_string();
            } else if k.trim().eq_ignore_ascii_case("authorization") {
                bearer = v.trim().strip_prefix("Bearer ").unwrap_or_default().trim().to_string();
            } else if k.trim().eq_ignore_ascii_case("transfer-encoding") {
                return Err(Error::msg("a request without a content length"));
            }
        }
    }
    let len = len.unwrap_or(0);
    if len > max_body {
        return Err(Error::msg("the request is too large"));
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body).context("the request is cut short")?;
    Ok(Request { method, path, body, from, bearer })
}

pub(crate) fn write_answer(mut w: impl Write, a: &Answer) -> Result<()> {
    let reason = match a.status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        _ => "Service Unavailable",
    };
    write!(
        w,
        "HTTP/1.1 {} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        a.status,
        a.body.len(),
        a.body
    )
    .context("cannot answer")?;
    w.flush().context("cannot answer")?;
    Ok(())
}

/// Serves on listen until the process ends, and the feed of the sealed
/// reports on feed, if any.
pub fn serve(listen: SocketAddr, dir: &Path, feed: Option<SocketAddr>) -> Result<()> {
    let rx = Arc::new(Receiver::new(dir)?);
    let ln = TcpListener::bind(listen).context(format!("cannot listen on {listen}"))?;
    eprintln!("cbb-bug: taking reports on {listen} into {}", dir.display());
    if let Some(feed) = feed {
        let fl = TcpListener::bind(feed).context(format!("cannot listen on {feed}"))?;
        eprintln!("cbb-bug: giving the sealed reports on {feed}");
        let rx = rx.clone();
        // One at a time: cbb-digest asks now and then.
        std::thread::spawn(move || {
            for s in fl.incoming().flatten() {
                let _ = rx.serve_feed(s);
            }
        });
    }
    let busy = Arc::new(AtomicUsize::new(0));
    for s in ln.incoming() {
        let Ok(s) = s else { continue };
        if busy.load(Ordering::SeqCst) >= CONNECTIONS {
            let _ = write_answer(s, &Answer::error(503, "busy"));
            continue;
        }
        busy.fetch_add(1, Ordering::SeqCst);
        let (rx, busy) = (rx.clone(), busy.clone());
        std::thread::spawn(move || {
            let _ = rx.serve_one(s);
            busy.fetch_sub(1, Ordering::SeqCst);
        });
    }
    Ok(())
}

/// Makes the robot's key: writes the secret to `secret` (readable by its
/// owner only; the collector gets it as a systemd credential) and returns
/// the public key in base64, for `cbb_core::bug::ROBOT_KEY_B64`.
pub fn keygen(secret: &Path) -> Result<String> {
    use base64::Engine as _;
    if secret.exists() {
        return Err(Error::msg(format!("{} is there already: the robot keeps one key", secret.display())));
    }
    let s = cbb_core::seal::generate_secret().map_err(|e| e.context("cannot make a secret"))?;
    let public = cbb_core::seal::public_key(&s).map_err(|e| e.context("cannot make the public key"))?;
    crate::files::write_atomic(secret, base64::engine::general_purpose::STANDARD.encode(s).as_bytes(), 0o600)
        .map_err(|e| e.context(format!("cannot write {}", secret.display())))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(public))
}

/// Opens the reports under each folder or file with the robot's secret
/// and writes each as readable JSON, with the file it came from; a report
/// that does not open is named on err.
pub fn read(secret: &Path, paths: &[PathBuf], out: &mut impl Write, err: &mut impl Write) -> Result<usize> {
    use base64::Engine as _;
    let text = std::fs::read_to_string(secret).context(format!("cannot read {}", secret.display()))?;
    let s = base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .map_err(|_| Error::msg("the secret does not decode"))?;
    let mut files = Vec::new();
    let mut todo: Vec<PathBuf> = paths.to_vec();
    while let Some(p) = todo.pop() {
        if p.is_dir() {
            for e in std::fs::read_dir(&p).context(format!("cannot read {}", p.display()))? {
                todo.push(e.context("cannot read a folder")?.path());
            }
        } else if p.extension().is_some_and(|e| e == "json") {
            files.push(p);
        }
    }
    files.sort();
    let mut opened = 0;
    for f in files {
        let body = std::fs::read(&f).context(format!("cannot read {}", f.display()))?;
        match bug::open(&s, &body) {
            Ok((_, r)) => {
                let pretty = serde_json::to_string_pretty(&r).context("cannot encode a report")?;
                writeln!(out, "# {}\n{pretty}", f.display()).context("cannot write")?;
                opened += 1;
            }
            Err(e) => {
                let _ = writeln!(err, "cbb-bug: {}: {e}", f.display());
            }
        }
    }
    Ok(opened)
}

const SERVES: &str =
    "usage: cbb-bug [-listen 127.0.0.1:8791] [-dir /var/lib/cbb-bug] [-feed 127.0.0.1:8792] [-not-loopback]";
const BY_HAND: &str = "usage: cbb-bug keygen SECRET | cbb-bug read SECRET FOLDER...";

/// cbb-bug's command line: `cbb-bug [-listen ADDRESS:PORT] [-dir FOLDER]
/// [-feed ADDRESS:PORT] [-not-loopback]` serves, and gives the sealed
/// reports to cbb-digest on the loopback address of `-feed`; on a loopback address unless `-not-loopback`
/// allows another (nginx in front gives the source of each report); `cbb-bug keygen SECRET` makes the robot's key and
/// `cbb-bug read SECRET FOLDER...` opens the reports by hand.
pub fn command(args: &[String], err: &mut impl Write) -> i32 {
    match args.first().map(String::as_str) {
        Some(a) if crate::help::is_flag(a) => {
            println!("{SERVES}\n{BY_HAND}");
            return 0;
        }
        Some("keygen") if args.len() == 2 => {
            return match keygen(Path::new(&args[1])) {
                Ok(public) => {
                    println!("{public}");
                    0
                }
                Err(e) => {
                    let _ = writeln!(err, "cbb-bug: {e:#}");
                    1
                }
            };
        }
        Some("read") if args.len() >= 3 => {
            let paths: Vec<PathBuf> = args[2..].iter().map(PathBuf::from).collect();
            return match read(Path::new(&args[1]), &paths, &mut std::io::stdout(), err) {
                Ok(_) => 0,
                Err(e) => {
                    let _ = writeln!(err, "cbb-bug: {e:#}");
                    1
                }
            };
        }
        Some("keygen" | "read") => {
            let _ = writeln!(err, "{BY_HAND}");
            return 2;
        }
        _ => {}
    }
    let mut listen: SocketAddr = ([127, 0, 0, 1], 8791).into();
    let mut dir = PathBuf::from("/var/lib/cbb-bug");
    let mut not_loopback = false;
    let mut feed: Option<SocketAddr> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let flag = a.trim_start_matches('-');
        if flag == "not-loopback" {
            not_loopback = true;
            continue;
        }
        let value = it.next();
        match (flag, value) {
            ("listen", Some(v)) => match v.parse() {
                Ok(l) => listen = l,
                Err(_) => {
                    let _ = writeln!(err, "cbb-bug: -listen takes address:port, not {v}");
                    return 2;
                }
            },
            ("dir", Some(v)) => dir = PathBuf::from(v),
            ("feed", Some(v)) => match v.parse::<SocketAddr>() {
                Ok(l) if l.ip().is_loopback() => feed = Some(l),
                _ => {
                    let _ = writeln!(err, "cbb-bug: -feed takes a loopback address:port, not {v}");
                    return 2;
                }
            },
            _ => {
                let _ = writeln!(err, "{SERVES}");
                return 2;
            }
        }
    }
    if !listen.ip().is_loopback() && !not_loopback {
        let _ = writeln!(
            err,
            "cbb-bug: {listen} is not a loopback address: it takes reports only from nginx on this host, which names their source; -not-loopback allows another"
        );
        return 2;
    }
    match serve(listen, &dir, feed) {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(err, "cbb-bug: {e:#}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(fp: &str, version: &str) -> Vec<u8> {
        use base64::Engine as _;
        let sealed = base64::engine::general_purpose::STANDARD.encode(vec![7u8; cbb_core::seal::OVERHEAD + 10]);
        serde_json::json!({"v": 1, "fingerprint": fp, "version": version, "sealed": sealed}).to_string().into_bytes()
    }

    #[test]
    fn keeps_reports_within_the_days_limits() {
        let tmp = std::env::temp_dir().join(format!("cbb-bugd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        struct Gone(PathBuf);
        impl Drop for Gone {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let dir = Gone(tmp.clone());
        let rx = Receiver::new(&tmp).unwrap();
        let day = 1_762_646_400_000;
        let a = rx.take(&post("0123456789abcdef", "0.6.0"), day);
        assert_eq!(a, Answer { status: 200, body: r#"{"fixed_in":""}"#.into() });
        let kept = dir.0.join("2025-11-09").join("0123456789abcdef-0.6.0");
        assert_eq!(std::fs::read_dir(&kept).unwrap().count(), 1);
        // The robot says which version fixes it.
        std::fs::write(dir.0.join("fixed.json"), r#"{"0123456789abcdef":"0.6.1"}"#).unwrap();
        assert_eq!(rx.take(&post("0123456789abcdef", "0.6.0"), day).body, r#"{"fixed_in":"0.6.1"}"#);
        // Two taken so far; past PER_BREAK the app is told to keep its own.
        for i in 2..PER_BREAK + 5 {
            let want = if i < PER_BREAK { 200 } else { 503 };
            assert_eq!(rx.take(&post("0123456789abcdef", "0.6.0"), day).status, want, "report {i}");
        }
        assert_eq!(std::fs::read_dir(&kept).unwrap().count(), PER_BREAK, "no more than PER_BREAK of one break a day");
        // A new day counts again.
        rx.take(&post("0123456789abcdef", "0.6.0"), day + 86_400_000);
        assert!(dir.0.join("2025-11-10").exists());
        // What is not a report.
        for bad in [
            b"{}".to_vec(),
            post("0123456789ABCDEF", "0.6.0"),
            post("0123", "0.6.0"),
            post("0123456789abcdef", "0.6.0/../x"),
            br#"{"v":1,"fingerprint":"0123456789abcdef","version":"1","sealed":"AAAA"}"#.to_vec(),
        ] {
            assert_eq!(rx.take(&bad, day).status, 400, "{}", String::from_utf8_lossy(&bad));
        }
        assert_eq!(rx.take(&vec![b' '; MAX_BODY + 1], day).status, 413);
        for bad in [".", "..", "-1", "0.6..1"] {
            assert_eq!(rx.take(&post("0123456789abcdef", bad), day).status, 400, "{bad}");
        }
    }

    /// Past the day's count or the bytes in all it answers 503, so that the
    /// apps keep their reports; a restart keeps the day's count; old days go.
    /// Reports without a source share one share; cbb-bug listens only on a
    /// loopback address unless told otherwise.
    #[test]
    fn unknown_sources_share_one_share() {
        let tmp = std::env::temp_dir().join(format!("cbb-bugd-unknown-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let rx = Receiver::new(&tmp).unwrap();
        let day = 1_762_646_400_000;
        let fp = |i: usize| format!("{:016x}", 0x3000_0000_0000_0000u64 + i as u64);
        for i in 0..PER_SOURCE {
            assert_eq!(rx.take(&post(&fp(i), "0.6.0"), day).status, 200);
        }
        assert_eq!(rx.take(&post(&fp(PER_SOURCE), "0.6.0"), day).status, 503);
        let known = Source { narrow: "198.51.100.7".into(), wide: "198.51.100.7".into() };
        assert_eq!(rx.take_from(&post(&fp(PER_SOURCE + 1), "0.6.0"), day, &known).status, 200);
        let _ = std::fs::remove_dir_all(&tmp);

        let mut err = Vec::new();
        assert_eq!(command(&["-listen".into(), "0.0.0.0:8791".into()], &mut err), 2);
        assert!(String::from_utf8_lossy(&err).contains("not a loopback address"));
    }

    #[test]
    fn full_store_asks_to_send_later() {
        let tmp = std::env::temp_dir().join(format!("cbb-bugd-full-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let day = 1_762_646_400_000;
        let rx = Receiver::new(&tmp).unwrap();
        // A day older than KEEP_DAYS, and one within.
        let old = tmp.join(bug::day(day - (KEEP_DAYS + 1) * 86_400_000)).join("0123456789abcdef-0.5.0");
        let recent = tmp.join(bug::day(day - 86_400_000)).join("0123456789abcdef-0.5.0");
        for d in [&old, &recent] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join("00-1.json"), "x").unwrap();
        }
        assert_eq!(rx.take(&post("0123456789abcdef", "0.6.0"), day).status, 200);
        assert!(!old.exists(), "a day older than KEEP_DAYS stays");
        assert!(recent.exists());
        {
            let mut d = rx.day.lock().unwrap();
            d.all = PER_DAY;
        }
        assert_eq!(rx.take(&post("1123456789abcdef", "0.6.0"), day).status, 503);
        {
            let mut d = rx.day.lock().unwrap();
            d.all = 0;
            d.total = MAX_TOTAL;
        }
        assert_eq!(rx.take(&post("1123456789abcdef", "0.6.0"), day).status, 503);
        {
            let mut d = rx.day.lock().unwrap();
            d.total = 0;
        }
        // One source takes at most its share of the day, and others still go.
        let fp = |i: usize| format!("{:016x}", 0x2000_0000_0000_0000u64 + i as u64);
        let home = Source { narrow: "2001:db8:1:2".into(), wide: "2001:db8:1".into() };
        for i in 0..PER_SOURCE {
            assert_eq!(rx.take_from(&post(&fp(i), "0.6.0"), day, &home).status, 200);
        }
        assert_eq!(rx.take_from(&post(&fp(PER_SOURCE), "0.6.0"), day, &home).status, 503);
        // The rest of its /48 up to the wider share.
        let mut n = PER_SOURCE;
        for k in 0.. {
            let next = Source { narrow: format!("2001:db8:1:{k:x}0"), wide: "2001:db8:1".into() };
            let a = rx.take_from(&post(&fp(1000 + k), "0.6.0"), day, &next);
            if a.status == 503 {
                break;
            }
            n += 1;
        }
        assert_eq!(n, PER_WIDE, "a /48 takes its share and no more");
        let other = Source { narrow: "198.51.100.7".into(), wide: "198.51.100.7".into() };
        assert_eq!(rx.take_from(&post(&fp(9999), "0.6.0"), day, &other).status, 200);
        // A new receiver on the same day counts what the folder holds.
        let again = Receiver::new(&tmp).unwrap();
        let d = again.new_day(&bug::day(day), day);
        assert_eq!(d.all, 1 + PER_WIDE + 1);
        assert_eq!(d.breaks.get("0123456789abcdef-0.6.0"), Some(&1));
        assert!(d.total > 0);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn the_robot_opens_what_an_app_sealed() {
        let tmp = std::env::temp_dir().join(format!("cbb-bugd-robot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("2025-11-09/f-0.6.0")).unwrap();
        struct Gone(PathBuf);
        impl Drop for Gone {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _gone = Gone(tmp.clone());
        let secret = tmp.join("robot.key");
        let public = keygen(&secret).unwrap();
        assert!(keygen(&secret).is_err(), "a second key must not replace the first");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(std::fs::metadata(&secret).unwrap().permissions().mode() & 0o777, 0o600);
        }
        use base64::Engine as _;
        let key = base64::engine::general_purpose::STANDARD.decode(&public).unwrap();
        let input = bug::Input {
            kind: "panic".into(),
            name: "panic".into(),
            message: "Something in CBB broke.".into(),
            details: "panic: boom at member/src/x.rs:1:2".into(),
            app: "cbb".into(),
            version: "0.6.0".into(),
            ..Default::default()
        };
        let built = bug::build_for(&input, &key).unwrap();
        std::fs::write(tmp.join("2025-11-09/f-0.6.0/01-1.json"), &built.post).unwrap();
        std::fs::write(tmp.join("2025-11-09/f-0.6.0/02-2.json"), post("f", "0.6.0")).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(read(&secret, &[tmp.join("2025-11-09")], &mut out, &mut err).unwrap(), 1);
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("member/src/x.rs:1:2"), "{out}");
        assert!(String::from_utf8(err).unwrap().contains("02-2.json"));
    }

    #[test]
    fn reads_requests() {
        let body = post("0123456789abcdef", "0.6.0");
        let req = [
            format!("POST / HTTP/1.1\r\nHost: bug.cbb.tools\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes(),
            &body,
        ]
        .concat();
        let (m, b, from) = read_request(&mut &req[..]).unwrap();
        assert_eq!((m.as_str(), b), ("POST", body.clone()));
        assert_eq!(from, Source::default());
        let req = [
            format!(
                "POST / HTTP/1.1\r\nX-CBB-Source: 2001:db8:1:2\r\nX-CBB-Source-Wide: 2001:db8:1\r\nContent-Length: {}\r\n\r\n",
                body.len()
            )
            .as_bytes(),
            &body,
        ]
        .concat();
        let (_, _, from) = read_request(&mut &req[..]).unwrap();
        assert_eq!(from, Source { narrow: "2001:db8:1:2".into(), wide: "2001:db8:1".into() });
        let big = format!("POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n", MAX_BODY + 1);
        assert!(read_request(&mut big.as_bytes()).unwrap_err().to_string().contains("too large"));
        let long = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(MAX_HEAD));
        assert!(read_request(&mut long.as_bytes()).is_err());
        assert!(read_request(&mut &b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n"[..]).is_err());
    }

    /// nginx takes what the receiver takes: twice the largest report an
    /// app can build (bug::MAX_POST, checked against the largest report in
    /// cbb_core's tests).
    #[test]
    fn nginx_takes_twice_the_largest_report() {
        let conf = include_str!("../../packaging/linux/nginx-bug.conf");
        let size = conf
            .lines()
            .find_map(|l| l.trim().strip_prefix("client_max_body_size "))
            .and_then(|v| v.trim_end_matches(';').parse::<usize>().ok())
            .expect("client_max_body_size in nginx-bug.conf");
        assert_eq!(size, MAX_BODY, "set client_max_body_size {MAX_BODY}; in packaging/linux/nginx-bug.conf");
        assert!(conf.contains("access_log off;"), "nginx keeps no client address for bug reports");
    }

    /// One request a connection: a POST is taken, any other method, a head
    /// that does not read, a body too large or without a length is
    /// answered with its status.
    #[test]
    fn answers_each_connection() {
        let tmp = std::env::temp_dir().join(format!("cbb-bugd-http-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let rx = Arc::new(Receiver::new(&tmp).unwrap());
        let ln = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = ln.local_addr().unwrap();
        let ask = |request: Vec<u8>| -> String {
            let mut c = TcpStream::connect(addr).unwrap();
            let (s, _) = ln.accept().unwrap();
            let rx = rx.clone();
            let t = std::thread::spawn(move || rx.serve_one(s));
            c.write_all(&request).unwrap();
            c.shutdown(std::net::Shutdown::Write).unwrap();
            let mut out = String::new();
            let _ = c.read_to_string(&mut out);
            let _ = t.join().unwrap();
            out
        };
        let body = post("0123456789abcdef", "0.6.0");
        let mut req = format!("POST / HTTP/1.1\r\nHost: bug\r\nContent-Length: {}\r\n\r\n", body.len()).into_bytes();
        req.extend_from_slice(&body);
        let a = ask(req);
        assert!(a.starts_with("HTTP/1.1 200 OK\r\n") && a.ends_with(r#"{"fixed_in":""}"#), "{a}");
        assert!(ask(b"GET / HTTP/1.1\r\n\r\n".to_vec()).starts_with("HTTP/1.1 405 "));
        for bad in [
            b"POST / HTTP/1.1\r\nContent-Length: x\r\n\r\n".to_vec(),
            b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec(),
            b"POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\nshort".to_vec(),
        ] {
            let a = ask(bad.clone());
            assert!(a.starts_with("HTTP/1.1 400 "), "{}: {a}", String::from_utf8_lossy(&bad[..bad.len().min(60)]));
        }
        let big = format!("POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n", MAX_BODY + 1).into_bytes();
        assert!(ask(big).starts_with("HTTP/1.1 413 Payload Too Large"));
        let long_head = format!("POST / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(MAX_HEAD)).into_bytes();
        assert!(ask(long_head).starts_with("HTTP/1.1 413 "));
        // A head cut short reads as one too large.
        assert!(ask(b"POST / HTTP/1.1".to_vec()).starts_with("HTTP/1.1 413 "));
        let mut out = Vec::new();
        write_answer(&mut out, &Answer::error(503, "busy")).unwrap();
        assert!(String::from_utf8(out).unwrap().starts_with("HTTP/1.1 503 Service Unavailable"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// cbb-bug's command line refuses what it does not take.
    #[test]
    fn its_command_line() {
        let tmp = std::env::temp_dir().join(format!("cbb-bugd-cli-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let run = |args: &[&str]| -> (i32, String) {
            let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            let mut err = Vec::new();
            let code = command(&args, &mut err);
            (code, String::from_utf8(err).unwrap())
        };
        let secret = tmp.join("robot.key");
        let s = secret.to_str().unwrap();
        assert_eq!(run(&["keygen", s]).0, 0);
        assert_eq!(run(&["keygen", s]).0, 1);
        assert_eq!(run(&["keygen"]).0, 2);
        assert_eq!(run(&["read", s]).0, 2);
        assert_eq!(run(&["read", s, tmp.to_str().unwrap()]).0, 0);
        let none = tmp.join("none");
        let (code, err) = run(&["read", none.to_str().unwrap(), tmp.to_str().unwrap()]);
        assert!(code == 1 && err.contains("cannot read"), "{err}");
        std::fs::write(tmp.join("bad.key"), "not base64!").unwrap();
        assert_eq!(run(&["read", tmp.join("bad.key").to_str().unwrap(), tmp.to_str().unwrap()]).0, 1);
        // A report that does not open is named, and the rest go on.
        std::fs::write(tmp.join("x.json"), "{}").unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(read(&secret, std::slice::from_ref(&tmp), &mut out, &mut err).unwrap(), 0);
        assert!(String::from_utf8(err).unwrap().contains("x.json"));
        assert_eq!(run(&["-listen", "nowhere"]).0, 2);
        assert_eq!(run(&["-bogus", "1"]).0, 2);
        assert_eq!(run(&["-dir"]).0, 2);
        // A port taken already: serve fails at once.
        let ln = TcpListener::bind("127.0.0.1:0").unwrap();
        let taken = ln.local_addr().unwrap().to_string();
        let (code, err) = run(&["-listen", &taken, "-dir", tmp.to_str().unwrap()]);
        assert!(code == 1 && err.contains("cannot listen"), "{err}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// cbb-bug as its unit starts it: it takes a report on its port and
    /// gives it on the feed's loopback port to whoever asks for
    /// `/reports?since=MS`; the feed refuses another path (404), another
    /// method (405) and a request that does not read (400), and its address
    /// must be loopback. It serves until the tests end.
    #[test]
    fn it_takes_reports_and_gives_them_on_its_feed() {
        let tmp = std::env::temp_dir().join(format!("cbb-bugd-serve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let held = [(); 2].map(|()| crate::testport::Port::held());
        let [listen, feed] = held.each_ref().map(|p| p.at);
        let mut err = Vec::new();
        let bad_feed = ["-feed".to_string(), "192.0.2.1:8792".to_string()];
        assert_eq!(command(&bad_feed, &mut err), 2);
        assert!(String::from_utf8_lossy(&err).contains("loopback"));
        let args: Vec<String> = ["-not-loopback", "-listen", &listen.to_string(), "-dir", tmp.to_str().unwrap()]
            .into_iter()
            .chain(["-feed", &feed.to_string()])
            .map(str::to_string)
            .collect();
        std::thread::spawn(move || command(&args, &mut std::io::sink()));
        // The answer to one request once the port is open.
        let ask = |to: SocketAddr, request: &[u8]| -> String {
            let until = std::time::Instant::now() + Duration::from_secs(60);
            let mut c = loop {
                match TcpStream::connect(to) {
                    Ok(c) => break c,
                    Err(e) if std::time::Instant::now() > until => panic!("{to}: {e}"),
                    Err(_) => std::thread::sleep(Duration::from_millis(20)),
                }
            };
            c.write_all(request).unwrap();
            let mut out = String::new();
            let _ = c.read_to_string(&mut out);
            out
        };
        let body = post("4567456745674567", "0.7.0");
        let mut req = format!("POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n", body.len()).into_bytes();
        req.extend_from_slice(&body);
        let a = ask(listen, &req);
        assert!(a.starts_with("HTTP/1.1 200 "), "{a}");
        let a = ask(feed, b"GET /reports?since=0 HTTP/1.1\r\n\r\n");
        assert!(a.starts_with("HTTP/1.1 200 "), "{a}");
        let v: serde_json::Value = serde_json::from_str(a.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        let reports = v["reports"].as_array().unwrap();
        assert_eq!(reports.len(), 1, "{v}");
        assert_eq!(reports[0]["post"], serde_json::Value::String(String::from_utf8(body).unwrap()));
        assert!(ask(feed, b"GET /all HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404 "));
        assert!(ask(feed, b"GET /reports?since=x HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404 "));
        assert!(ask(feed, b"POST /reports?since=0 HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405 "));
        assert!(
            ask(feed, b"GET /reports?since=0 HTTP/1.1\r\nContent-Length: 5\r\n\r\nabcde").starts_with("HTTP/1.1 400 ")
        );
    }

    /// A fresh folder for one test, gone when the test ends.
    struct Fresh(PathBuf);
    impl Fresh {
        fn new(name: &str) -> Fresh {
            let d = std::env::temp_dir().join(format!("cbb-bugd-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Fresh(d)
        }
    }
    impl Drop for Fresh {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A day's folder is YYYY-MM-DD and nothing else; the bytes of a
    /// folder are those of every file under it.
    #[test]
    fn days_folders_and_their_bytes() {
        assert!(day_folder("2025-11-09"));
        for not in ["2025-11-9", "2025/11/09", "2025-1109x", "20251109ab", "abcd-ef-gh", "fixed.json", ""] {
            assert!(!day_folder(not), "{not}");
        }
        let t = Fresh::new("bytes");
        std::fs::create_dir_all(t.0.join("a/b")).unwrap();
        std::fs::write(t.0.join("a/x"), b"abc").unwrap();
        std::fs::write(t.0.join("a/b/y"), b"defgh").unwrap();
        assert_eq!(bytes(&t.0), 8);
    }

    /// The day KEEP_DAYS back is kept still; only older days go.
    #[test]
    fn the_oldest_day_kept_stays() {
        let t = Fresh::new("oldest");
        let day = 1_762_646_400_000;
        let oldest = t.0.join(bug::day(day - KEEP_DAYS * 86_400_000));
        let older = t.0.join(bug::day(day - (KEEP_DAYS + 1) * 86_400_000));
        for d in [&oldest, &older] {
            std::fs::create_dir_all(d).unwrap();
        }
        Receiver::new(&t.0).unwrap().new_day(&bug::day(day), day);
        assert!(oldest.exists() && !older.exists());
    }

    /// The limits are inclusive: a body of MAX_BODY is read (and refused
    /// only as no report), and a report that fills MAX_TOTAL exactly is
    /// kept. Each kept report counts once in the day, its bytes too, and a
    /// source's wide share only when it names one apart from its narrow.
    #[test]
    fn the_days_counts_and_limits() {
        let t = Fresh::new("counts");
        let rx = Receiver::new(&t.0).unwrap();
        let day = 1_762_646_400_000;
        assert_eq!(rx.take(&vec![b' '; MAX_BODY], day).status, 400);
        let a = post("0123456789abcdef", "0.6.0");
        let b = post("1123456789abcdef", "0.6.0");
        let narrow = Source { narrow: "198.51.100.7".into(), wide: String::new() };
        let same = Source { narrow: "198.51.100.8".into(), wide: "198.51.100.8".into() };
        assert_eq!(rx.take_from(&a, day, &narrow).status, 200);
        assert_eq!(rx.take_from(&b, day, &same).status, 200);
        {
            let d = rx.day.lock().unwrap();
            assert_eq!((d.all, d.total), (2, (a.len() + b.len()) as u64));
            assert!(d.sources.keys().all(|k| k.starts_with("n ")), "{:?}", d.sources.keys());
        }
        rx.day.lock().unwrap().total = MAX_TOTAL - a.len() as u64;
        assert_eq!(rx.take(&post("2123456789abcdef", "0.6.0"), day).status, 200, "up to MAX_TOTAL itself");
        assert_eq!(rx.take(&post("3123456789abcdef", "0.6.0"), day).status, 503);
    }

    /// The feed gives the reports from since on, its day's folder too, and
    /// nothing from a folder that is not a day's; at most FEED_MAX reports
    /// or FEED_BYTES of posts in one answer, then more.
    #[test]
    fn the_feed_gives_days_folders_and_stops_at_its_limits() {
        let t = Fresh::new("feed");
        let rx = Receiver::new(&t.0).unwrap();
        let since = 1_762_646_400_000 + 3_600_000;
        let put = |folder: &str, name: &str, body: &[u8]| {
            let d = t.0.join(folder).join("0123456789abcdef-0.6.0");
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(name), body).unwrap();
        };
        let today = bug::day(since);
        put(&today, &format!("00-{}.json", since + 1), b"r");
        put("not-a-day", &format!("00-{}.json", since + 2), b"x");
        let v: serde_json::Value = serde_json::from_str(&rx.feed(since).body).unwrap();
        let ids: Vec<&str> = v["reports"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
        assert_eq!(ids, [format!("{today}/0123456789abcdef-0.6.0/00-{}.json", since + 1)]);
        assert_eq!(v["more"], false);
        for i in 0..FEED_MAX {
            put(&today, &format!("{:02}-{}.json", i % 100, since + 10 + i as i64), b"r");
        }
        let v: serde_json::Value = serde_json::from_str(&rx.feed(since).body).unwrap();
        assert_eq!((v["reports"].as_array().unwrap().len(), v["more"].as_bool()), (FEED_MAX, Some(true)));
        // Large posts stop it at FEED_BYTES.
        let t2 = Fresh::new("feed-bytes");
        let rx = Receiver::new(&t2.0).unwrap();
        let big = vec![b'p'; FEED_BYTES / 3 + 1];
        let d = t2.0.join(&today).join("0123456789abcdef-0.6.0");
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..4 {
            std::fs::write(d.join(format!("0{i}-{}.json", since + i)), &big).unwrap();
        }
        let v: serde_json::Value = serde_json::from_str(&rx.feed(since).body).unwrap();
        assert_eq!((v["reports"].as_array().unwrap().len(), v["more"].as_bool()), (3, Some(true)));
    }

    /// A source nginx names is an address or a prefix of up to MAX_SOURCE
    /// bytes; another header never sets it.
    #[test]
    fn sources_as_nginx_names_them() {
        for ok in ["198.51.100.7", "2001:db8:1:2", "::1", &"1".repeat(MAX_SOURCE)] {
            assert!(source_ok(ok), "{ok}");
        }
        for not in ["a b", "host.example", "198.51.100.7/24", &"1".repeat(MAX_SOURCE + 1)] {
            assert!(!source_ok(not), "{not}");
        }
        let req = b"POST / HTTP/1.1\r\nHost: bug\r\nX-CBB-Source: 198.51.100.7\r\nX-CBB-Source-Wide: not one\r\nContent-Length: 0\r\n\r\n";
        let (_, _, from) = read_request(&mut &req[..]).unwrap();
        assert_eq!(from, Source { narrow: "198.51.100.7".into(), wide: String::new() });
        let req = b"POST / HTTP/1.1\r\nX-CBB-Source: not one\r\nContent-Length: 0\r\n\r\n";
        assert_eq!(read_request(&mut &req[..]).unwrap().2, Source::default());
    }

    /// The head counts all its lines against MAX_HEAD, and a line cut
    /// short does not read.
    #[test]
    fn the_head_is_bounded_in_all() {
        let line = format!("X: {}\r\n", "a".repeat(100));
        let many = format!("GET / HTTP/1.1\r\n{}\r\n", line.repeat(MAX_HEAD / line.len() + 1));
        assert!(read_request(&mut many.as_bytes()).unwrap_err().to_string().contains("too large or cut short"));
        let fits = format!("GET / HTTP/1.1\r\n{}\r\n", line.repeat(MAX_HEAD / line.len() / 2));
        assert!(read_request(&mut fits.as_bytes()).is_ok());
        assert!(read_request(&mut &b"POST / HTTP/1.1"[..]).unwrap_err().to_string().contains("cut short"));
        assert!(read_request(&mut &b"POST / HTTP/1.1\r\nHost: bug"[..]).is_err());
        // A blank line cut before its newline does not end the head.
        assert!(read_request(&mut &b"GET / HTTP/1.1\r\n\r"[..]).unwrap_err().to_string().contains("cut short"));
    }

    /// Each status goes with its reason phrase.
    #[test]
    fn answers_name_their_status() {
        for (status, reason) in [
            (200, "OK"),
            (400, "Bad Request"),
            (401, "Unauthorized"),
            (404, "Not Found"),
            (405, "Method Not Allowed"),
            (413, "Payload Too Large"),
            (503, "Service Unavailable"),
        ] {
            let mut out = Vec::new();
            write_answer(&mut out, &Answer::error(status, "x")).unwrap();
            let out = String::from_utf8(out).unwrap();
            assert!(out.starts_with(&format!("HTTP/1.1 {status} {reason}\r\n")), "{out}");
        }
    }

    /// Who asks for help gets it on the standard output, and no error.
    #[test]
    fn help_is_no_error() {
        for asks in ["-h", "--help"] {
            let mut err = Vec::new();
            assert_eq!((command(&[asks.to_string()], &mut err), err.len()), (0, 0), "{asks}");
        }
    }

    /// keygen and read without their arguments say how to use them.
    #[test]
    fn keygen_and_read_say_their_usage() {
        for args in [vec!["keygen".to_string()], vec!["read".to_string(), "secret".to_string()]] {
            let mut err = Vec::new();
            assert_eq!(command(&args, &mut err), 2);
            let err = String::from_utf8(err).unwrap();
            assert!(err.starts_with("usage: cbb-bug keygen SECRET | cbb-bug read SECRET FOLDER..."), "{err}");
        }
    }
}
