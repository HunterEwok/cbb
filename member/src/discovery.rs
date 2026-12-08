// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Finding the members and dialing them, and taking the connections of
//! those that dial this one (docs/protocol.md, sections 3 and 4). A member
//! that does not dial publishes itself with `r=listen`, one that dials
//! without it, and either listens on the member port, so that phones reach
//! it without a computer; a member that dials dials those with `r=listen`
//! and, of the others, those whose device ID is greater than its own.
//! Members can also be given by address, for a network where multicast
//! does not reach.

use std::collections::HashMap;
use std::io::Write as _;
use std::net::{IpAddr, SocketAddr, SocketAddrV6, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::certs::DeviceId;
use crate::interfaces;
use crate::networks::Networks;
use crate::pair::home_address;

/// What discovery needs of the member it finds and dials peers for: the
/// old member (`node::Node`) and the member of 0.6 (`live::Live`) both
/// give it, so that browsing, dialing and listening are one code.
pub trait Peers: Send + Sync + 'static {
    /// This device.
    fn me(&self) -> DeviceId;
    /// The service is stopping.
    fn is_closed(&self) -> bool;
    /// The member is paused: it neither dials nor takes connections.
    fn is_paused(&self) -> bool;
    /// How many times the dial loops were asked to try at once.
    fn redials(&self) -> usize;
    /// Waits up to d, or until kick; reports whether it was kicked.
    fn nap(&self, d: Duration) -> bool;
    /// Wakes whatever waits in nap.
    fn kick(&self);
    /// A connection to the device is up.
    fn connected(&self, id: &DeviceId) -> bool;
    /// A connection to the device is up that a dial to addr would not
    /// replace.
    fn connected_for(&self, id: &DeviceId, addr: &SocketAddr) -> bool;
    /// Marks whether the member did not dial this one, so that this one
    /// dials it.
    fn set_unreached(&self, id: &DeviceId, unreached: bool);
    /// Connects to the member at addr and runs the connection until it
    /// ends, telling how the dial ended.
    fn dial_ended(&self, addr: SocketAddr, peer: Option<DeviceId>) -> crate::error::Result<Dialed>;
    /// Runs a connection that came to the member port until it ends;
    /// handshaken is called once the handshake is over, and admit checks
    /// the peer before it is served.
    fn accept_checked(
        &self,
        sock: TcpStream,
        addr: SocketAddr,
        handshaken: &mut dyn FnMut(),
        admit: Option<&Admit>,
    ) -> crate::error::Result<()>;
    /// The member port takes a connection that came to the local address
    /// from the address from.
    fn takes_on(&self, local: SocketAddr, from: SocketAddr) -> bool;
    /// Writes a line to the log.
    fn logf(&self, s: &str);
    /// This device dials the members it finds (its record gives it the
    /// capability).
    fn can_dial(&self) -> bool;
    /// The device may be dialed: it is a device of the group, or this
    /// member knows of no group to judge it by. A removed device is not, so
    /// the dial loops leave it alone while the app still finds it.
    fn may_dial(&self, _id: &DeviceId) -> bool {
        true
    }
    /// The known networks, on a computer's service.
    fn networks(&self) -> Option<Arc<Networks>>;
    /// A pairing window is open.
    fn window_open(&self) -> bool;
    /// What a pairing window announces as `f` beside `p=1`: the hex of
    /// the member key's hash, which the new device checks the TLS key by
    /// (docs/protocol.md, section 3); empty for none.
    fn window_fingerprint(&self) -> String {
        String::new()
    }
    /// What a home window announces as `i` beside `p=1`: the hex of its ID,
    /// by which the new device finds the window whose six digits its person
    /// types (docs/protocol.md, "Pairing in 0.6"); never the digits. Empty
    /// for none.
    fn window_id(&self) -> String {
        String::new()
    }
    /// Discovery found the device on the local network, or lost it.
    fn found(&self, id: &DeviceId, here: bool);
    /// The devices of the group as their IDs show, sorted.
    fn known(&self) -> Vec<String>;
}

/// How a dial ended (`Peers::dial_ended`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialed {
    /// The connection came up (or one to the peer stayed in its place).
    pub up: bool,
    /// This member ended it to connect again: dial at once.
    pub again: bool,
    /// The device the handshake found at the address, when it got that far:
    /// a dial loop given only an address learns which member is there.
    pub id: Option<DeviceId>,
}

/// Checks a connection a listener took, by the source port of its loopback
/// connection and the device its certificate names, before it is served:
/// a blind relay's calls only from the device the relay announced.
pub type Admit = Arc<dyn Fn(u16, &DeviceId) -> bool + Send + Sync>;

const SERVICE: &str = "_cbb._tcp.local.";

/// The file CBB_MDNS_TRACE names, for the tests: every event browsing
/// sees and mdns-sd's own debug log (the packets it sends and takes, its
/// cache), with the time, so that a member that does not find another on
/// CI can be told from what mDNS did.
fn trace_file() -> Option<&'static Mutex<std::fs::File>> {
    static FILE: std::sync::OnceLock<Option<Mutex<std::fs::File>>> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        let path = std::env::var_os("CBB_MDNS_TRACE")?;
        let f = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        Some(Mutex::new(f))
    })
    .as_ref()
}

/// Writes a line to the trace, after the time of day in UTC.
fn trace(line: &str) {
    let Some(f) = trace_file() else { return };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let (s, ms) = (now.as_secs() % 86400, now.subsec_millis());
    let mut f = f.lock().unwrap_or_else(|e| e.into_inner());
    let _ = writeln!(f, "{:02}:{:02}:{:02}.{ms:03} {line}", s / 3600, s / 60 % 60, s % 60);
}

/// Hands mdns-sd's debug log to the trace.
struct TraceLog;

impl log::Log for TraceLog {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Debug && m.target().starts_with("mdns_sd")
    }

    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            trace(&format!("mdns-sd {}: {}", r.level(), r.args()));
        }
    }

    fn flush(&self) {}
}

/// Starts the trace when CBB_MDNS_TRACE names a file.
fn start_trace() {
    if trace_file().is_some() && log::set_logger(&TraceLog).is_ok() {
        log::set_max_level(log::LevelFilter::Debug);
    }
}

/// Announces a phone's open home window of 0.6 (docs/protocol.md,
/// "Pairing in 0.6"): the phone's device ID, as text, as the instance, its
/// member port, and TXT `v=1`, `g=<tag>`, `p=1`, the hash of its member key
/// `f` and the window's ID `i` (hex), never the digits, for a joiner
/// without a camera, as a computer's window is announced. Dropping the
/// announcement sends the goodbyes.
pub fn announce_window(id: &str, port: u16, tag: &str, fingerprint: &str, window_id: &str) -> Option<Announcement> {
    let daemon = mdns_sd::ServiceDaemon::new().ok()?;
    let _ = daemon.disable_interface(vec![mdns_sd::IfKind::LoopbackV4, mdns_sd::IfKind::LoopbackV6]);
    let only = interfaces::only();
    if !only.is_empty() {
        let _ = daemon.disable_interface(mdns_sd::IfKind::All);
        let _ = daemon.enable_interface(only.iter().map(|n| mdns_sd::IfKind::Name(n.clone())).collect::<Vec<_>>());
    }
    let txt = [("v", "1"), ("g", tag), ("p", "1"), ("f", fingerprint), ("i", window_id)];
    let info =
        mdns_sd::ServiceInfo::new(SERVICE, id, &format!("cb-{id}.local."), "", port, &txt[..]).ok()?.enable_addr_auto();
    daemon.register(info).ok()?;
    Some(Announcement(daemon))
}

/// An announcement of announce_window: dropping it shuts the mDNS daemon
/// down, which sends the goodbyes.
pub struct Announcement(mdns_sd::ServiceDaemon);

impl Drop for Announcement {
    fn drop(&mut self) {
        let _ = self.0.shutdown();
    }
}

/// How long a joiner browses for a member with an open pairing window, as
/// Go's service does, and how long it waits after the first for others.
pub const PAIRING_BROWSE: Duration = Duration::from_secs(5);
const PAIRING_SETTLE: Duration = Duration::from_secs(2);

/// A home window that mDNS finds (TXT `p=1` with `i`, docs/protocol.md,
/// "Pairing in 0.6"): its addresses, its ID and the hash of the member's
/// key (`f`), which the joiner checks the TLS key by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub addrs: Vec<SocketAddr>,
    pub id: [u8; 16],
    pub fp: Option<cbb_core::format::KeyHash>,
}

/// The home window to join with six digits: browsed for up to wait, then
/// a moment more for the others. `at`, when given, is the address cbb pair
/// -code was given: the window that announces it. More than one window is
/// refused: the digits fit one, and each other would be one more guess.
pub fn find_window(wait: Duration, at: Option<SocketAddr>) -> crate::error::Result<Window> {
    use cbb_core::join::invitation::hex_bytes;

    use crate::error::Error;
    let open = browse_txt(wait, |info| {
        let id = info.get_property_val_str("i").and_then(hex_bytes::<16>)?;
        let fp = info.get_property_val_str("f").and_then(hex_bytes::<32>).map(cbb_core::format::KeyHash);
        (info.get_property_val_str("p") == Some("1")).then_some((id, fp))
    })?;
    let mut found: Vec<Window> = open
        .into_values()
        .map(|(addrs, (id, fp))| Window { addrs, id, fp })
        .filter(|w| at.is_none_or(|a| w.addrs.iter().any(|x| x.ip().to_canonical() == a.ip().to_canonical())))
        .collect();
    match found.len() {
        0 if at.is_some() => Err(Error::msg(cbb_core::en!(
            "no pairing window announces itself at that address; give the link of the window's QR code instead (cbb pair -code 'cbb://pair?...')"
        ))),
        0 => Err(Error::msg(cbb_core::en!(
            "no member with an open pairing window found; run cbb pair on the group's root or an admin, or give its address"
        ))),
        1 => {
            let mut w = found.remove(0);
            if let Some(a) = at {
                w.addrs = vec![a];
            }
            Ok(w)
        }
        n => Err(Error::msg(cbb_core::en!(
            "{} devices announce a pairing window; give the address that cbb pair showed, or the link of its QR code",
            n
        ))),
    }
}

/// The home window that this device's own code opened (D-154), found by
/// its ID among the announcements: browsed in rounds of
/// [`PAIRING_BROWSE`] until the window announces itself, `stop` says to
/// give up, or `wait` passed. The ID comes from the code's secret, so no
/// other window has it.
pub fn find_window_by_id(id: [u8; 16], wait: Duration, stop: &dyn Fn() -> bool) -> crate::error::Result<Window> {
    use crate::error::Error;
    let until = std::time::Instant::now() + wait;
    loop {
        if stop() {
            return Err(Error::msg(cbb_core::en!("joining was cancelled")));
        }
        if let Some(w) = window_by_id(id)? {
            return Ok(w);
        }
        if std::time::Instant::now() >= until {
            return Err(Error::msg(cbb_core::en!(
                "no device scanned this device's code in time; show the code again, or type the digits of a pairing window"
            )));
        }
    }
}

/// One round of [`find_window_by_id`]: the window with that ID, if one
/// announced itself within [`PAIRING_BROWSE`].
pub fn window_by_id(id: [u8; 16]) -> crate::error::Result<Option<Window>> {
    use cbb_core::join::invitation::hex_bytes;
    let open = browse_txt(PAIRING_BROWSE, |info| {
        let i = info.get_property_val_str("i").and_then(hex_bytes::<16>)?;
        let fp = info.get_property_val_str("f").and_then(hex_bytes::<32>).map(cbb_core::format::KeyHash);
        (i == id && info.get_property_val_str("p") == Some("1")).then_some(fp)
    })?;
    Ok(open.into_iter().next().map(|(_, (addrs, fp))| Window { addrs, id, fp }))
}

/// The members of a group announced on the local network, for a device that restores
/// the group with its recovery key: each one's addresses, browsed for up
/// to wait. `tag`, when the sheet named the group, is the group's tag
/// (`g`); without it every member found is given, and the dial tells the
/// group by its answer.
pub fn find_members(wait: Duration, tag: Option<&str>) -> crate::error::Result<Vec<Vec<SocketAddr>>> {
    let found = browse_txt(wait, |info| {
        let g = info.get_property_val_str("g")?;
        (info.get_property_val_str("p") != Some("1") && tag.is_none_or(|t| t == g)).then_some(())
    })?;
    Ok(found.into_values().map(|(addrs, ())| addrs).collect())
}

/// Browses for up to wait for the members whose TXT pick takes, then a
/// moment more for the others; by instance name, their addresses and what
/// pick made of them.
fn browse_txt<T>(
    wait: Duration,
    pick: impl Fn(&mdns_sd::ResolvedService) -> Option<T>,
) -> crate::error::Result<std::collections::BTreeMap<String, (Vec<SocketAddr>, T)>> {
    use crate::error::Error;
    let daemon = mdns_sd::ServiceDaemon::new().map_err(|e| Error::with(cbb_core::en!("cannot browse with mDNS"), e))?;
    set_interfaces(&daemon);
    start_trace();
    let rx = daemon.browse(SERVICE).map_err(|e| Error::with(cbb_core::en!("cannot browse with mDNS"), e))?;
    let mut found = std::collections::BTreeMap::new();
    let full = std::time::Instant::now() + wait;
    let mut deadline = full;
    let mut settled = false;
    let mut checked = std::time::Instant::now();
    let mut flood = Flood::default();
    while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
        if checked.elapsed() >= CACHE_CHECK {
            checked = std::time::Instant::now();
            if flood.check(cached(&daemon)) {
                break;
            }
        }
        let Ok(ev) = rx.recv_timeout(left.min(CACHE_CHECK)) else { continue };
        trace(&format!("pairing browse: {ev:?}"));
        let info = match ev {
            mdns_sd::ServiceEvent::ServiceResolved(info) => info,
            // A device that leaves, or no longer announces what is looked
            // for, drops out: a member that just closed its window may
            // answer with its old TXT while its new one is in a probe,
            // and the new one follows within the settle time.
            mdns_sd::ServiceEvent::ServiceRemoved(_, fullname) => {
                drop_found(&mut found, &instance(&fullname), &mut settled, &mut deadline, full);
                continue;
            }
            _ => continue,
        };
        let Some(v) = pick(&info) else {
            drop_found(&mut found, &instance(&info.fullname), &mut settled, &mut deadline, full);
            continue;
        };
        let addrs = order(dial_addrs(&info).into_iter());
        if addrs.is_empty() {
            continue;
        }
        let name = instance(&info.fullname);
        if found.len() >= MAX_FOUND && !found.contains_key(&name) {
            continue;
        }
        found.insert(name, (addrs, v));
        if !settled {
            settled = true;
            deadline = std::time::Instant::now() + PAIRING_SETTLE;
        }
    }
    let _ = daemon.shutdown();
    Ok(found)
}

/// Drops a device from what a browse found; when none is left, the browse
/// waits again for the first, up to its whole time.
fn drop_found<T>(
    found: &mut std::collections::BTreeMap<String, T>,
    name: &str,
    settled: &mut bool,
    deadline: &mut std::time::Instant,
    full: std::time::Instant,
) {
    if found.remove(name).is_some() && found.is_empty() {
        *settled = false;
        *deadline = (*deadline).max(full);
    }
}

/// The device a found service is: its instance name without the " (n)"
/// that mDNS adds when a name conflicts, as when one daemon announces the
/// same device again.
fn instance(fullname: &str) -> String {
    let name = fullname.split('.').next().unwrap_or(fullname);
    match name.rsplit_once(" (") {
        Some((base, n))
            if n.strip_suffix(')').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) =>
        {
            base.to_string()
        }
        _ => name.to_string(),
    }
}

/// Whether the tests put this device on another network: the folder
/// CBB_TEST_ELSEWHERE names holds a file named by its device ID. It then
/// neither publishes itself nor dials what browsing finds, as the Go
/// service's tests' hidden members.
fn elsewhere(me: &DeviceId) -> bool {
    crate::testbuild::env_os("CBB_TEST_ELSEWHERE").is_some_and(|d| std::path::Path::new(&d).join(me.as_str()).exists())
}

const MAX_WAIT: Duration = Duration::from_secs(30);
/// How long a member that dials waits for one with a lower device ID to
/// dial it before it dials that one itself, as Go's fallbackDial.
const FALLBACK: Duration = Duration::from_secs(30);

/// The fallback test's wait, in milliseconds from CBB_TEST_FALLBACK, as
/// Go's fallbackAfter: with it set, this member also dials the members with
/// a greater device ID at port 1, as if a firewall there dropped the member
/// port, so that only their fallback dials connect.
fn test_fallback() -> Option<Duration> {
    static AFTER: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *AFTER.get_or_init(|| crate::testbuild::env("CBB_TEST_FALLBACK")?.parse().ok().map(Duration::from_millis))
}
/// How long a member waits for another to dial it before it dials that
/// one itself: FALLBACK, or the fallback test's wait.
pub fn fallback() -> Duration {
    test_fallback().unwrap_or(FALLBACK)
}

/// Whether the fallback test runs, in which the members with a greater
/// device ID cannot be dialed (test_fallback).
pub fn greater_unreachable() -> bool {
    test_fallback().is_some()
}

/// At most this many connections may be in their TLS handshake at once.
const MAX_HANDSHAKES: usize = 16;
/// At most this many of them from one source (crate::pair::source), other
/// than the loopback address, which the tunnels' and relays' ports share.
const MAX_HANDSHAKES_PER_SOURCE: usize = 4;
/// How long a connection from another device has to start its TLS
/// handshake: a member sends its client hello as soon as it connects.
pub(crate) const HELLO_TIMEOUT: Duration = Duration::from_secs(3);

/// The connections in their handshake, in all and by source.
#[derive(Default)]
struct Handshakes {
    all: usize,
    by_source: HashMap<IpAddr, usize>,
}

impl Handshakes {
    /// Takes a slot for a connection from ip, if one is free.
    fn take(&mut self, ip: IpAddr) -> bool {
        if self.all >= MAX_HANDSHAKES {
            return false;
        }
        if !ip.to_canonical().is_loopback() {
            let n = self.by_source.entry(crate::pair::source(ip)).or_default();
            if *n >= MAX_HANDSHAKES_PER_SOURCE {
                return false;
            }
            *n += 1;
        }
        self.all += 1;
        true
    }

    /// Gives back the slot of a connection from ip.
    fn give(&mut self, ip: IpAddr) {
        self.all = self.all.saturating_sub(1);
        if !ip.to_canonical().is_loopback() {
            let k = crate::pair::source(ip);
            if let Some(n) = self.by_source.get_mut(&k) {
                *n -= 1;
                if *n == 0 {
                    self.by_source.remove(&k);
                }
            }
        }
    }
}

/// Whether a connection from another device starts its TLS handshake
/// within HELLO_TIMEOUT; a loopback one has the handshake's whole time,
/// since it may come from far through a tunnel or a relay.
fn hello_comes(sock: &TcpStream, from: IpAddr) -> bool {
    if from.to_canonical().is_loopback() {
        return true;
    }
    if sock.set_read_timeout(Some(HELLO_TIMEOUT)).is_err() {
        return false;
    }
    matches!(sock.peek(&mut [0u8; 1]), Ok(n) if n > 0)
}
/// The members found by browsing that are dialed at once, as Go's mDNS
/// cache reports at most.
const MAX_FOUND: usize = 64;
/// How often the networks where this device publishes itself are checked
/// again: an interface may have come up or moved to another network.
const RECHECK: Duration = Duration::from_secs(5);
/// The least time between two changes of this device's registration. A
/// change of its TXT record is probed for about a second before mdns-sd
/// announces it; a second change in that time, as a pairing window that
/// closes and opens again for the next device, had mdns-sd hear its own
/// announcement as another device's, rename this one ("ID (2)", "ID (3)",
/// ...) and answer for none of the names until the renames stopped.
const REPUBLISH_GAP: Duration = Duration::from_millis(1500);

/// The addresses of a found member; None once it is gone.
type Addrs = Arc<Mutex<Option<Vec<SocketAddr>>>>;

/// A member the app found: its addresses, and the device ID the records
/// may name it by, when the app knows it.
struct Found {
    addrs: Addrs,
    id: Option<String>,
}

/// Keeps the addresses of a member the app found, as browsing does: anyone
/// on the network may announce a member, so a member found again adds the
/// new addresses to those known (merge_addrs), and a connected one keeps
/// its own; a new one is kept while fewer than MAX_FOUND are, or in the
/// place of one the records do not name when the records (known, sorted)
/// name it, and returned to be dialed. A member past MAX_FOUND is not
/// dialed. connected says whether the member of an ID is connected now.
fn remember(
    found: &mut HashMap<String, Found>,
    key: String,
    id: Option<String>,
    addrs: Vec<SocketAddr>,
    known: &[String],
    connected: impl Fn(&str) -> bool,
) -> Option<Addrs> {
    let names = |d: &Option<String>| d.as_ref().is_some_and(|d| known.binary_search(d).is_ok());
    if let Some(f) = found.get_mut(&key) {
        if f.id.is_none() {
            f.id = id;
        }
        if f.id.as_deref().is_some_and(&connected) {
            return None;
        }
        let mut cur = f.addrs.lock().unwrap();
        let merged = merge_addrs(&addrs, cur.as_deref().unwrap_or_default());
        *cur = Some(merged);
        return None;
    }
    if found.len() >= MAX_FOUND {
        if !names(&id) {
            return None;
        }
        let k = found.iter().find(|(_, f)| !names(&f.id)).map(|(k, _)| k.clone())?;
        if let Some(f) = found.remove(&k) {
            *f.addrs.lock().unwrap() = None;
        }
    }
    let a: Addrs = Arc::new(Mutex::new(Some(addrs)));
    found.insert(key, Found { addrs: a.clone(), id });
    Some(a)
}

/// Whether the app's loss of the member it knows as key stops its dial
/// loop, and takes it out of found: only for a member the records (known,
/// sorted) do not name. Anyone may send an mDNS goodbye, so a member of
/// the group stops being dialed only as its own connection says.
fn forget(found: &mut HashMap<String, Found>, key: &str, known: &[String]) -> bool {
    let named = found.get(key).and_then(|f| f.id.as_ref()).is_some_and(|d| known.binary_search(d).is_ok());
    if named {
        return false;
    }
    match found.remove(key) {
        Some(f) => {
            *f.addrs.lock().unwrap() = None;
            true
        }
        None => false,
    }
}

/// Dials the member at addrs again and again: at once after this member
/// ended the connection to connect again (a new hello), a second after a
/// connection that came up ended, and after a round of failures 1 s,
/// doubling to 30 s.
fn dial_loop<P: Peers>(node: Arc<P>, addrs: Addrs, peer: Option<DeviceId>) {
    dial_loop_as(node, addrs, peer, false)
}

/// As dial_loop; later, for a member that dials with a lower device ID,
/// which dials this one (docs/protocol.md, section 4, "Who dials whom"):
/// it dials only once no connection to it has been up for
/// FALLBACK, a firewall may stop that member's dials, or at once on
/// a redial (`Peers::redials`), as Go's later dialer.
fn dial_loop_as<P: Peers>(node: Arc<P>, addrs: Addrs, peer: Option<DeviceId>, later: bool) {
    let mut wait = FIRST_WAIT;
    let mut redials = node.redials();
    let mut since = std::time::Instant::now();
    let mut last_failure = String::new();
    // The device last found at an address given by hand (-peer), whose
    // connection, while it is up, is left alone as one to peer is.
    let mut found: Option<DeviceId> = None;
    loop {
        if node.is_closed() {
            return;
        }
        let Some(list) = addrs.lock().unwrap().clone() else { return };
        if let (true, Some(p)) = (later, &peer) {
            let r = node.redials();
            if node.connected(p) {
                // It dialed this one: this loop dials only below.
                node.set_unreached(p, false);
                (since, redials) = (std::time::Instant::now(), r);
                node.nap(Duration::from_secs(1));
                continue;
            }
            if r == redials && since.elapsed() < test_fallback().unwrap_or(FALLBACK) {
                node.nap(Duration::from_secs(1));
                continue;
            }
            // A redial (a new network, the app resumed) is no sign that it
            // could not dial this one.
            if r == redials {
                node.set_unreached(p, true);
            }
            redials = r;
        }
        // A connection up to the peer is left alone; a loopback address
        // (the tunnel's, a relay's) replaces one on the local network (`Peers::connected_for`).
        // Dialed again, the lower device ID's new connection would replace
        // it every time.
        let known = peer.as_ref().or(found.as_ref());
        if known.is_some_and(|p| !node.may_dial(p)) {
            if last_failure != NOT_A_DEVICE {
                let who = known.map(ToString::to_string).unwrap_or_default();
                node.logf(&cbb_core::said!("cbb: stops dialing {who}: it is no device of the group"));
                last_failure = NOT_A_DEVICE.to_string();
            }
            node.nap(NOT_A_DEVICE_WAIT);
            continue;
        }
        if node.is_paused() || known.is_some_and(|p| list.first().is_some_and(|a| node.connected_for(p, a))) {
            node.nap(Duration::from_secs(1));
            continue;
        }
        let mut up = false;
        let mut again = false;
        let mut failed = Vec::new();
        for a in list {
            match node.dial_ended(a, peer.clone()) {
                Ok(d) => {
                    (up, again) = (d.up, d.again);
                    if peer.is_none() && d.id.is_some() {
                        found = d.id;
                    }
                    failed.clear();
                    break;
                }
                Err(e) => failed.push(format!("{a}: {e:#}")),
            }
        }
        // Why a member cannot be reached is logged once, until it changes.
        let why = failed.join("; ");
        if why != last_failure {
            if !why.is_empty() && !node.is_closed() {
                let who = peer.as_ref().map_or_else(|| "the member".to_string(), ToString::to_string);
                node.logf(&cbb_core::said!("cbb: cannot reach {who}: {why}"));
            }
            last_failure = why;
        }
        wait = next_wait(wait, up, again);
        if wait.is_zero() {
            wait = FIRST_WAIT;
            continue;
        }
        if later {
            // The next try waits for FALLBACK again, or a redial.
            since = std::time::Instant::now();
            continue;
        }
        // A kick (the app resumed, or handed in new addresses) tries again
        // at once.
        if node.nap(wait) {
            wait = FIRST_WAIT;
        }
    }
}

/// Why a dial loop waits, logged once: the device it dials is no device of
/// the group (removed), and how long it waits before it looks again, since
/// the records may still bring it back (a newer set, a change of root).
const NOT_A_DEVICE: &str = cbb_core::en!("no device of the group");
const NOT_A_DEVICE_WAIT: Duration = Duration::from_secs(30);

/// The first wait before dialing again, after a connection ended.
const FIRST_WAIT: Duration = Duration::from_secs(1);

/// The wait before the next dial, after one whose connection came up (up)
/// and that this member ended to connect again (again), from the wait
/// before it: none, the first wait, or the last doubled for a failure.
fn next_wait(last: Duration, up: bool, again: bool) -> Duration {
    match (up, again) {
        (true, true) => Duration::ZERO,
        (true, false) => FIRST_WAIT,
        (false, _) => (last * 2).min(MAX_WAIT),
    }
}

/// Listens on the member port, on all addresses, for the members that dial
/// this one; only local network addresses may connect. It returns the port,
/// or None when it cannot listen: the member then only dials.
pub fn listen<P: Peers>(node: Arc<P>, port: u16, log: Arc<dyn Fn(&str) + Send + Sync>) -> Option<u16> {
    listen_until(node, port, false, None, Arc::new(AtomicBool::new(false)), log)
}

/// As listen, until stop is set and a connection wakes the listener
/// (Listener::stop).
/// With loopback it listens on 127.0.0.1 only, for the connections a
/// phone's tunnel or relay link makes there; admit checks each connection
/// before it is served.
pub fn listen_until<P: Peers>(
    node: Arc<P>,
    port: u16,
    loopback: bool,
    admit: Option<Admit>,
    stop: Arc<AtomicBool>,
    log: Arc<dyn Fn(&str) + Send + Sync>,
) -> Option<u16> {
    let bound = if loopback {
        TcpListener::bind(("127.0.0.1", port))
    } else {
        TcpListener::bind(("::", port)).or_else(|_| TcpListener::bind(("0.0.0.0", port)))
    };
    let ln = match bound {
        Ok(ln) => ln,
        Err(e) => {
            log(&cbb_core::said!(
                "cbb: cannot listen on port {port}: {e}; phones reach this device only through a computer \
                 until the port is free (-port to change it)"
            ));
            return None;
        }
    };
    let port = ln.local_addr().map(|a| a.port()).unwrap_or(port);
    let busy = Arc::new(Mutex::new(Handshakes::default()));
    let quiet = Arc::new(Mutex::new(Repeats::default()));
    std::thread::spawn(move || {
        for conn in ln.incoming() {
            if node.is_closed() || stop.load(Ordering::SeqCst) {
                return;
            }
            let Ok(sock) = conn else { continue };
            let Ok(addr) = sock.peer_addr() else { continue };
            if !home_address(addr.ip()) || !interfaces::arrived(&sock) {
                continue; // dropping the socket closes it
            }
            if let Ok(local) = sock.local_addr()
                && !node.takes_on(local, addr)
            {
                log(&cbb_core::said!(
                    "cbb: a connection from {} to {local}, on a network this device has not met its group on; closed",
                    addr.ip()
                ));
                continue;
            }
            if !busy.lock().unwrap().take(addr.ip()) {
                continue;
            }
            let (node, busy, log, admit, quiet) =
                (node.clone(), busy.clone(), log.clone(), admit.clone(), quiet.clone());
            std::thread::spawn(move || {
                let mut slot = Some(busy);
                let mut release = || {
                    if let Some(b) = slot.take() {
                        b.lock().unwrap().give(addr.ip());
                    }
                };
                if !hello_comes(&sock, addr.ip()) {
                    release();
                    return;
                }
                let res = node.accept_checked(sock, addr, &mut release, admit.as_ref());
                release();
                if let Err(e) = res {
                    // A device of another group that keeps knocking says
                    // the same each time: once in REPEAT_QUIET per address.
                    let why = e.for_log();
                    match quiet.lock().unwrap().note(addr.ip(), &why, Instant::now()) {
                        Some(0) => log(&cbb_core::said!("cbb: connection from {addr}: {}", why)),
                        Some(n) => log(&cbb_core::said!(
                            "cbb: connection from {addr}: {} ({n} more like it since it was last said)",
                            why
                        )),
                        None => {}
                    }
                }
            });
        }
    });
    Some(port)
}

/// How long the same refusal of a connection from one address stays out
/// of the log after it was said.
const REPEAT_QUIET: Duration = Duration::from_secs(600);

/// The refusals of connections said lately, by address and reason, with
/// how many more came since; at most [`MAX_REPEATS`] kept.
#[derive(Default)]
struct Repeats(HashMap<(IpAddr, String), (Instant, u32)>);

const MAX_REPEATS: usize = 256;

impl Repeats {
    /// Notes a refusal at now: Some(n) when it is to be said, n the times
    /// it came unsaid since it was last said; None while it stays quiet.
    fn note(&mut self, ip: IpAddr, why: &str, now: Instant) -> Option<u32> {
        let key = (ip, why.to_string());
        if let Some((at, n)) = self.0.get_mut(&key) {
            if now.duration_since(*at) < REPEAT_QUIET {
                *n += 1;
                return None;
            }
            let more = *n;
            (*at, *n) = (now, 0);
            return Some(more);
        }
        if self.0.len() >= MAX_REPEATS {
            self.0.retain(|_, (at, _)| now.duration_since(*at) < REPEAT_QUIET);
            if self.0.len() >= MAX_REPEATS {
                return Some(0);
            }
        }
        self.0.insert(key, (now, 0));
        Some(0)
    }
}

/// A member port a phone's app opened while it is in the front, so that
/// members reach it as the group's hub on the local network or through its tunnel; it
/// closes on stop or drop.
pub struct Listener {
    pub port: u16,
    stop: Arc<AtomicBool>,
}

impl Listener {
    /// Listens on port (0: any free one), or None when it cannot.
    pub fn open<P: Peers>(node: Arc<P>, port: u16, log: Arc<dyn Fn(&str) + Send + Sync>) -> Option<Listener> {
        Self::open_with(node, port, false, None, log)
    }

    /// As open, on the loopback address only with loopback, each connection
    /// checked by admit before it is served.
    pub fn open_with<P: Peers>(
        node: Arc<P>,
        port: u16,
        loopback: bool,
        admit: Option<Admit>,
        log: Arc<dyn Fn(&str) + Send + Sync>,
    ) -> Option<Listener> {
        let stop = Arc::new(AtomicBool::new(false));
        listen_until(node, port, loopback, admit, stop.clone(), log).map(|port| Listener { port, stop })
    }

    /// Closes the port: the listener's thread sees the flag at the
    /// connection this makes to it.
    pub fn stop(&self) {
        if self.stop.swap(true, Ordering::SeqCst) {
            return;
        }
        for host in [IpAddr::from([127, 0, 0, 1]), IpAddr::from(std::net::Ipv6Addr::LOCALHOST)] {
            if std::net::TcpStream::connect_timeout(&SocketAddr::new(host, self.port), Duration::from_secs(1)).is_ok() {
                return;
            }
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The members a phone's app finds itself (Bonjour, NSD, its tunnel's
/// loopback port) and hands in by address, each dialed again and again
/// until it is lost.
#[derive(Default)]
pub struct Dialers {
    found: Mutex<HashMap<String, Found>>,
}

impl Dialers {
    /// Dials the member the app knows as key at addrs; peer is its device
    /// ID when the app knows it, else key is read as one. A key found
    /// again adds the new addresses to those known (remember).
    pub fn found<P: Peers>(&self, node: &Arc<P>, key: &str, addrs: Vec<SocketAddr>, peer: Option<DeviceId>) {
        // The loopback address too: the tunnel's port to the hub is there.
        let mut addrs: Vec<SocketAddr> = addrs.into_iter().filter(|a| home_address(a.ip())).collect();
        addrs.sort_by_key(|a| (a.ip().is_ipv6(), a.ip().is_loopback()));
        addrs.dedup();
        let id = peer.clone().or_else(|| DeviceId::parse(key).ok());
        let known = node.known();
        let connected = |d: &str| DeviceId::parse(d).is_ok_and(|d| node.connected(&d));
        let a = remember(
            &mut self.found.lock().unwrap(),
            key.to_string(),
            id.map(|d| d.to_string()),
            addrs,
            &known,
            connected,
        );
        if let Some(a) = a {
            let node = node.clone();
            std::thread::spawn(move || dial_loop(node, a, peer));
        }
        node.kick();
    }

    /// Stops dialing the member the app lost, unless the records name it
    /// (forget).
    pub fn lost(&self, node: &dyn Peers, key: &str) {
        if forget(&mut self.found.lock().unwrap(), key, &node.known()) {
            node.kick();
        }
    }
}

/// The mDNS sockets opened before the service gave up root (cbb service
/// -user), which browsing takes when it starts.
static PREOPENED: Mutex<Option<mdns_sd::ServiceDaemon>> = Mutex::new(None);

/// Opens the mDNS sockets now, as Go's mdns.Preopen: on FreeBSD a socket on
/// port 5353 shares it with avahi or another user's responder only when
/// root opened it, and cbb service -user gives up root right after.
pub fn preopen() -> Result<(), mdns_sd::Error> {
    *PREOPENED.lock().unwrap_or_else(|e| e.into_inner()) = Some(mdns_sd::ServiceDaemon::new()?);
    Ok(())
}

/// Starts dialing: the members at the given addresses, and, with mdns, the
/// members of the group tag that browsing finds. With a port, it also
/// publishes this member there.
pub fn start<P: Peers>(
    node: Arc<P>,
    tag: String,
    statics: Vec<SocketAddr>,
    mdns: bool,
    port: Option<u16>,
    log: Arc<dyn Fn(&str) + Send + Sync>,
) {
    for a in statics {
        let node = node.clone();
        std::thread::spawn(move || dial_loop(node, Arc::new(Mutex::new(Some(vec![a]))), None));
    }
    if !mdns {
        return;
    }
    std::thread::spawn(move || {
        if let Err(e) = browse(node, &tag, port, false, &*log) {
            log(&cbb_core::said!("cbb: finding the members failed: {e}; give them with -peer"));
        }
    });
}

/// Starts dialing as a phone does: it publishes nothing and listens on no
/// port, so it dials every member that browsing finds, those with `r=listen` too,
/// whatever their device IDs.
pub fn start_as_phone<P: Peers>(node: Arc<P>, tag: String, log: Arc<dyn Fn(&str) + Send + Sync>) {
    std::thread::spawn(move || {
        if let Err(e) = browse(node, &tag, None, true, &*log) {
            log(&cbb_core::said!("cbb: finding the members failed: {e}"));
        }
    });
}

/// The most records an mDNS daemon of the service may cache. mdns-sd
/// bounds its cache by nothing but the senders' TTLs, so any device on the
/// network could grow it without end; past this many, the daemon is
/// replaced by a new one, whose cache is empty, as Go's responder kept at
/// most 1024 entries.
const MAX_CACHED: i64 = 1024;
/// How often the cache's size is checked, and how long the daemon has to
/// answer.
const CACHE_CHECK: Duration = Duration::from_millis(100);
/// How many checks in a row the daemon may leave unanswered: one too busy
/// to answer for that long is flooded.
const MAX_MISSES: u32 = 10;
/// After a flood, how long browsing pauses before a new daemon: nothing
/// after the first, then twice as long after each one that comes within
/// CALM of the last, up to MAX_PAUSE, so that a lasting flood does not have
/// the daemon replaced, and this device announced again, every moment.
const FIRST_PAUSE: Duration = Duration::from_secs(5);
const MAX_PAUSE: Duration = Duration::from_secs(60);
const CALM: Duration = Duration::from_secs(120);

/// How many records the daemon caches, and the timers it keeps for them;
/// None when it does not answer within CACHE_CHECK.
fn cached(daemon: &mdns_sd::ServiceDaemon) -> Option<i64> {
    let m = daemon.get_metrics().ok()?.recv_timeout(CACHE_CHECK).ok()?;
    Some(sum_cached(&m))
}

/// The checks of the daemon's cache and the floods so far.
#[derive(Default)]
struct Flood {
    misses: u32,
    pause: Duration,
    last: Option<Instant>,
}

impl Flood {
    /// Whether a check that found cached records (None: no answer) shows
    /// the daemon flooded.
    fn check(&mut self, cached: Option<i64>) -> bool {
        match cached {
            Some(n) => {
                self.misses = 0;
                n > MAX_CACHED
            }
            None => {
                self.misses += 1;
                self.misses >= MAX_MISSES
            }
        }
    }

    /// How long browsing pauses after a flood at now.
    fn pause(&mut self, now: Instant) -> Duration {
        self.misses = 0;
        let again = self.last.is_some_and(|t| now.duration_since(t) < CALM + self.pause);
        self.pause = match (again, self.pause.is_zero()) {
            (false, _) => Duration::ZERO,
            (true, true) => FIRST_PAUSE,
            (true, false) => (self.pause * 2).min(MAX_PAUSE),
        };
        self.last = Some(now);
        self.pause
    }
}

/// The records and timers among an mDNS daemon's metrics.
fn sum_cached(m: &mdns_sd::Metrics) -> i64 {
    m.iter().filter(|(k, _)| k.starts_with("cached-") || k.as_str() == "timer").map(|(_, v)| *v).sum()
}

/// Sets the interfaces a daemon uses: as Go's responder, no loopback
/// interfaces, and on a router only the devices of the interface list.
fn set_interfaces(daemon: &mdns_sd::ServiceDaemon) {
    let _ = daemon.disable_interface(vec![mdns_sd::IfKind::LoopbackV4, mdns_sd::IfKind::LoopbackV6]);
    let only = interfaces::only();
    if !only.is_empty() {
        let _ = daemon.disable_interface(mdns_sd::IfKind::All);
        let _ = daemon.enable_interface(only.iter().map(|n| mdns_sd::IfKind::Name(n.clone())).collect::<Vec<_>>());
    }
}

/// How long after the first member found without its TXT record browsing
/// asks for it, past the second in which mdns-sd's responder sends a record
/// it has just multicast no more.
const ASK_FIRST: Duration = Duration::from_millis(1500);

/// The wait between later asks, doubled each time up to ASK_MAX; longer
/// than ASK_FOR, so that one asker runs at a time.
const ASK_GAP: Duration = Duration::from_secs(5);
const ASK_MAX: Duration = Duration::from_secs(60);

/// How long an asker browses.
const ASK_FOR: Duration = Duration::from_secs(3);

/// The members browsing found without their TXT record, and when to ask
/// for it again.
///
/// mdns-sd resolves a member from its SRV and address records alone. A
/// responder that multicast its TXT record within the last second leaves it
/// out of its answer (mdns-sd's rate limit), so a daemon that started
/// browsing just then resolves the member with no TXT, no group tag and no
/// role. It never asks for the TXT again: it asks only for what has no SRV,
/// and its own browse queries carry the PTR as a known answer, which the
/// responders do not answer again; the TXT lives 75 minutes, and a member
/// that dials never found the other.
#[derive(Default)]
struct Untold {
    names: std::collections::HashSet<String>,
    next: Option<Instant>,
    gap: Duration,
}

impl Untold {
    /// Notes a member resolved with no TXT record; true when it is new.
    /// Anyone on the network can announce names, so they are bounded as
    /// the members dialed are.
    fn add(&mut self, fullname: &str, now: Instant) -> bool {
        if self.names.len() >= MAX_FOUND && !self.names.contains(fullname) {
            return false;
        }
        if self.names.is_empty() {
            self.next = Some(now + ASK_FIRST);
            self.gap = ASK_GAP;
        }
        self.names.insert(fullname.to_string())
    }

    /// Notes a member resolved with its TXT record, or gone.
    fn remove(&mut self, fullname: &str) {
        self.names.remove(fullname);
        if self.names.is_empty() {
            self.next = None;
        }
    }

    /// Reports whether to ask now, and if so when to ask next.
    fn due(&mut self, now: Instant) -> bool {
        match self.next {
            Some(t) if now >= t => {
                self.next = Some(now + self.gap);
                self.gap = (self.gap * 2).min(ASK_MAX);
                true
            }
            _ => false,
        }
    }
}

/// Asks the members for their records again, from a daemon of its own:
/// its first browse query carries no known answers, so every member answers
/// it with its PTR, SRV, TXT and address records, multicast, which the
/// browsing daemon takes too and resolves the members again with their TXT.
fn ask_again() {
    std::thread::spawn(|| {
        let daemon = match mdns_sd::ServiceDaemon::new() {
            Ok(d) => d,
            Err(e) => return trace(&format!("asking for the TXT records: {e}")),
        };
        set_interfaces(&daemon);
        match daemon.browse(SERVICE) {
            Ok(rx) => {
                let end = Instant::now() + ASK_FOR;
                while let Some(left) = end.checked_duration_since(Instant::now()) {
                    let Ok(ev) = rx.recv_timeout(left) else { break };
                    trace(&format!("asking for the TXT records: {ev:?}"));
                }
            }
            Err(e) => trace(&format!("asking for the TXT records: {e}")),
        }
        let _ = daemon.shutdown();
    });
}

fn browse<P: Peers>(
    node: Arc<P>,
    tag: &str,
    port: Option<u16>,
    as_phone: bool,
    log: &(dyn Fn(&str) + Send + Sync),
) -> Result<(), mdns_sd::Error> {
    let preopened = PREOPENED.lock().unwrap_or_else(|e| e.into_inner()).take();
    let mut daemon = match preopened {
        Some(d) => d,
        None => mdns_sd::ServiceDaemon::new()?,
    };
    // The members found, whose dial loops outlive a daemon that is replaced.
    let mut found: HashMap<DeviceId, Addrs> = HashMap::new();
    let mut said = false;
    let mut flood = Flood::default();
    // After a flood: the new daemon's browse, started before the old daemon
    // said goodbye, and when this device is announced again at the latest.
    let mut next: Option<Held> = None;
    loop {
        if !browse_with(&node, tag, port, as_phone, log, &daemon, next.take(), &mut found, &mut flood)? {
            let _ = daemon.shutdown();
            return Ok(());
        }
        if !said {
            log(&cbb_core::said!(
                "cbb: the mDNS cache holds more than {MAX_CACHED} records, or mDNS is too busy to answer, which \
                 another device on the network causes; it starts again empty, and pauses while that lasts (said once)"
            ));
            said = true;
        }
        // The new daemon browses before the old one goes, so that it hears
        // the old one's goodbye for this device and can tell when the
        // members have forgotten it (browse_with). The members found are
        // still dialed meanwhile.
        let new = loop {
            if node.is_closed() {
                let _ = daemon.shutdown();
                return Ok(());
            }
            match mdns_sd::ServiceDaemon::new() {
                Ok(d) => break d,
                Err(e) => {
                    log(&cbb_core::said!("cbb: cannot start mDNS again: {e}; trying again in 10 s"));
                    node.nap(Duration::from_secs(10));
                }
            }
        };
        let pause = flood.pause(Instant::now());
        // A pause outlasts the goodbye anyway; the browse is left for later,
        // as its events would pile up meanwhile.
        let events = if pause < GOODBYE_WAIT { new.browse(SERVICE).ok() } else { None };
        if let Ok(done) = daemon.shutdown() {
            let _ = done.recv_timeout(GOODBYE_WAIT);
        }
        daemon = new;
        if !pause.is_zero() {
            node.nap(pause);
        }
        next = events.map(|events| Held { events, until: Instant::now() + GOODBYE_WAIT });
    }
}

/// Whether a device held back after a flood is announced now: once the
/// new daemon saw the goodbye for it go, or at the latest at until.
fn announce_now(hold: Option<Instant>, gone: bool, now: Instant) -> bool {
    hold.is_some_and(|until| gone || now >= until)
}

/// A new daemon's browse after a flood, and when this device is announced
/// at the latest.
struct Held {
    events: mdns_sd::Receiver<mdns_sd::ServiceEvent>,
    until: Instant,
}

/// The old daemon's goodbye for this device leaves its records in each
/// member's cache for a second (RFC 6762, section 10.1): an announcement
/// in that second only renews them, and the members never learn that this
/// device is back. So the new daemon announces it once its own cache has
/// let the goodbye go (a ServiceRemoved for this device), or, if it never
/// heard it, after this long.
const GOODBYE_WAIT: Duration = Duration::from_secs(3);

/// Publishes and browses with daemon until the node closes (false) or the
/// daemon's cache is flooded (true), which the caller answers with a new
/// daemon.
#[allow(clippy::too_many_arguments)]
fn browse_with<P: Peers>(
    node: &Arc<P>,
    tag: &str,
    port: Option<u16>,
    as_phone: bool,
    log: &(dyn Fn(&str) + Send + Sync),
    daemon: &mdns_sd::ServiceDaemon,
    held: Option<Held>,
    found: &mut HashMap<DeviceId, Addrs>,
    flood: &mut Flood,
) -> Result<bool, mdns_sd::Error> {
    set_interfaces(daemon);
    start_trace();
    let me = node.me();
    if let Ok(events) = daemon.monitor() {
        let n = node.clone();
        std::thread::spawn(move || {
            while let Ok(ev) = events.recv() {
                trace(&format!("daemon: {ev:?}"));
                if let mdns_sd::DaemonEvent::NameChange(c) = ev {
                    n.logf(&cbb_core::said!(
                        "cbb: mDNS renamed {} to {}: another device answers for the name",
                        c.original,
                        c.new_name
                    ));
                }
            }
        });
    }
    // A member that dials publishes itself without a role; one that does
    // not says so, and every other member dials it.
    let dials = node.can_dial();
    // The protocol version, the group tag, r=listen on a member that does
    // not dial, and p=1 while a pairing window is open, which a joiner
    // looks for.
    // With known networks (a computer's service), only the addresses of
    // the interfaces on them are published, or every address while a
    // pairing window is open, as Go's responder with Publish; None for all.
    let where_ = || -> Option<Vec<IpAddr>> {
        if elsewhere(&me) {
            return Some(Vec::new());
        }
        let mut out: Vec<IpAddr> = match node.networks() {
            Some(n) if !node.window_open() => {
                n.published().into_iter().flat_map(|f| f.prefixes.into_iter().map(|(a, _)| a)).collect()
            }
            // Every address, listed here rather than by mdns-sd's
            // enable_addr_auto: a registration updated in place from a
            // list of addresses to automatic ones answered with none.
            _ => if_addrs::get_if_addrs()
                .unwrap_or_default()
                .into_iter()
                .filter(|f| !f.is_loopback() && interfaces::allowed(&f.name))
                .map(|f| f.ip())
                .collect(),
        };
        out.sort();
        out.dedup();
        Some(out)
    };
    let mut registered: Option<String> = None;
    let mut publish = |window: bool, at: &Option<Vec<IpAddr>>| -> Result<(), mdns_sd::Error> {
        let Some(port) = port else { return Ok(()) };
        if at.as_ref().is_some_and(Vec::is_empty) {
            // On no known network: browse only.
            if let Some(name) = registered.take() {
                log(
                    "cbb: on no known network now: this device stops publishing itself by mDNS and only looks for the members",
                );
                let _ = daemon.unregister(&name);
            }
            return Ok(());
        }
        // A registration of the same name is updated in place below: taking
        // it back first would have the new one probe against the old one's
        // records, which mdns-sd takes for another device's and renames this
        // one ("ID (2)"), which nobody finds by its ID.
        let fp = if window { node.window_fingerprint() } else { String::new() };
        let wid = if window { node.window_id() } else { String::new() };
        let mut txt = vec![("v", "1"), ("g", tag)];
        if !dials && !as_phone {
            txt.push(("r", "listen"));
        }
        if window {
            txt.push(("p", "1"));
            if !fp.is_empty() {
                txt.push(("f", &fp));
            }
            if !wid.is_empty() {
                txt.push(("i", &wid));
            }
        }
        let host = format!("{}.", me.host_name());
        let info = match at {
            Some(addrs) => mdns_sd::ServiceInfo::new(SERVICE, me.as_str(), &host, &addrs[..], port, &txt[..])?,
            None => mdns_sd::ServiceInfo::new(SERVICE, me.as_str(), &host, "", port, &txt[..])?.enable_addr_auto(),
        };
        registered = Some(info.get_fullname().to_string());
        // Each change of what is published, so that a member nobody finds
        // can be told from its log.
        log(&cbb_core::said!(
            "cbb: publishing this device by mDNS at {}{}",
            match at {
                Some(a) => a.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "),
                None => "every address".into(),
            },
            if window { ", with the pairing window open" } else { "" }
        ));
        daemon.register(info)
    };
    let mut window = node.window_open();
    // The window's ID too: a window that closes and another that opens
    // between two looks would otherwise keep announcing the old ID.
    let mut wid = node.window_id();
    let mut at = where_();
    // After a flood, this device is announced once the members have let
    // the old daemon's goodbye go (GOODBYE_WAIT).
    let mut hold = held.as_ref().map(|h| h.until);
    let events = match held {
        Some(h) => h.events,
        None => {
            publish(window, &at)?;
            daemon.browse(SERVICE)?
        }
    };
    let mut checked = Instant::now();
    let mut published = Instant::now();
    let mut cache_checked = Instant::now();
    let mut untold = Untold::default();
    loop {
        let ev = events.recv_timeout(CACHE_CHECK);
        if node.is_closed() {
            break;
        }
        let gone = match &ev {
            Ok(mdns_sd::ServiceEvent::ServiceRemoved(_, name)) => instance_id(name).as_ref() == Some(&me),
            _ => false,
        };
        if announce_now(hold, gone, Instant::now()) {
            hold = None;
            (window, wid, at) = (node.window_open(), node.window_id(), where_());
            published = Instant::now();
            checked = Instant::now();
            publish(window, &at)?;
        }
        if cache_checked.elapsed() >= CACHE_CHECK {
            cache_checked = Instant::now();
            if flood.check(cached(daemon)) {
                return Ok(true);
            }
        }
        let away = elsewhere(&me);
        if !away && untold.due(Instant::now()) {
            ask_again();
        }
        if away && !found.is_empty() {
            for (_, a) in found.drain() {
                *a.lock().unwrap() = None;
            }
        }
        let changed = node.window_open() != window || node.window_id() != wid;
        if hold.is_none()
            && (changed || checked.elapsed() >= RECHECK || away != at.as_ref().is_some_and(Vec::is_empty))
            && published.elapsed() >= REPUBLISH_GAP
        {
            checked = Instant::now();
            let now = where_();
            if node.window_open() != window || node.window_id() != wid || now != at {
                (window, wid, at) = (node.window_open(), node.window_id(), now);
                published = Instant::now();
                if let Err(e) = publish(window, &at) {
                    log(&cbb_core::said!("cbb: announcing this device failed: {e}"));
                }
            }
        }
        let Ok(ev) = ev else {
            if events.is_disconnected() {
                log(&cbb_core::said!(
                    "cbb: looking for the members by mDNS ended: the mDNS daemon stopped sending what it finds"
                ));
                break;
            }
            continue;
        };
        trace(&format!("{me}: {ev:?}"));
        match ev {
            mdns_sd::ServiceEvent::ServiceResolved(info) => {
                let Some(id) = instance_id(&info.fullname) else { continue };
                if away {
                    continue;
                }
                // One resolved without its TXT record is asked for it
                // again rather than taken for another group's.
                if info.get_properties().is_empty() {
                    if id != me && untold.add(&info.fullname, Instant::now()) {
                        log(&cbb_core::said!("cbb: found {id} by mDNS without its TXT record; asking for it again"));
                    }
                    continue;
                }
                untold.remove(&info.fullname);
                // Members of another group, or of a replaced CA, are ignored.
                let r = info.get_property_val_str("r");
                if id == me || info.get_property_val_str("g") != Some(tag) {
                    continue;
                }
                // A phone listens for no member: one that publishes itself
                // dials this member, as every phone does.
                if phone(r) {
                    if !as_phone {
                        node.found(&id, true);
                    }
                    continue;
                }
                // A phone dials every member, and a member that dials
                // every member that does not; of two members that dial, the
                // lower ID dials, and the other later. A member that does
                // not dial waits.
                if !as_phone && !dials {
                    continue;
                }
                let later = dials_later(as_phone, port.is_some(), r, &id, &me);
                let addrs = order(dial_addrs(&info).into_iter());
                if addrs.is_empty() {
                    log(&cbb_core::said!(
                        "cbb: found {id} by mDNS with no address of the local network ({}); not dialed",
                        info.get_addresses().iter().map(|a| a.to_ip_addr().to_string()).collect::<Vec<_>>().join(", ")
                    ));
                    continue;
                }
                let addrs = if test_fallback().is_some() && id > me {
                    addrs.into_iter().map(|a| SocketAddr::new(a.ip(), 1)).collect()
                } else {
                    addrs
                };
                // Anyone on the network can announce the group's tag, so
                // the members dialed are bounded, as in Go; a device the
                // records name takes the place of one they do not.
                if !found.contains_key(&id) && found.len() >= MAX_FOUND {
                    let known = node.known();
                    match evicts(found.keys(), &known, &id) {
                        Some(k) => {
                            if let Some(a) = found.remove(&k) {
                                *a.lock().unwrap() = None;
                            }
                        }
                        None => continue,
                    }
                }
                match found.get(&id) {
                    Some(cur) => {
                        node.found(&id, true);
                        // mDNS may first resolve a member with only some of
                        // its addresses (a link-local one from the interface
                        // the answer came on, which another interface's scope
                        // can make unreachable); its dial loop, maybe backing
                        // off after failing those, tries the new ones at once.
                        // Anyone may answer for the member's name, so the new
                        // addresses join those known rather than replace them,
                        // and a connected member's stay as they are.
                        if node.connected(&id) {
                            continue;
                        }
                        let mut cur = cur.lock().unwrap();
                        let merged = merge_addrs(&addrs, cur.as_deref().unwrap_or_default());
                        if cur.as_ref() != Some(&merged) {
                            *cur = Some(merged);
                            node.kick();
                        }
                    }
                    None => {
                        node.found(&id, true);
                        log(&cbb_core::said!("cbb: found {id} at {}", addrs[0]));
                        let cur: Addrs = Arc::new(Mutex::new(Some(addrs)));
                        found.insert(id.clone(), cur.clone());
                        let node = node.clone();
                        std::thread::spawn(move || dial_loop_as(node, cur, Some(id), later));
                    }
                }
            }
            mdns_sd::ServiceEvent::ServiceRemoved(_, fullname) => {
                untold.remove(&fullname);
                // Anyone may say goodbye for a member: a device the records
                // name keeps its dial loop, which its own connection and
                // the loop's back-off pace. It no longer counts as on the local network,
                // though, so that sync over the internet may reach it through
                // the relay meanwhile (a false goodbye costs a call there).
                let Some(id) = instance_id(&fullname) else { continue };
                if id == me {
                    continue;
                }
                node.found(&id, false);
                let known = node.known();
                if goodbye_stops(&known, &id)
                    && let Some(cur) = found.remove(&id)
                {
                    *cur.lock().unwrap() = None;
                }
            }
            _ => {}
        }
    }
    Ok(false)
}

/// The most addresses kept for one member found by mDNS.
const MAX_ADDRS: usize = 8;

/// The addresses of a member resolved again: up to half of MAX_ADDRS new
/// ones first, then those known before, then the other new ones, at most
/// MAX_ADDRS; anyone may answer for a member, so new addresses never push
/// out all of those known.
fn merge_addrs(new: &[SocketAddr], known: &[SocketAddr]) -> Vec<SocketAddr> {
    let first = new.len().min(MAX_ADDRS / 2);
    let mut out: Vec<SocketAddr> = Vec::new();
    for a in new[..first].iter().chain(known).chain(&new[first..]) {
        if !out.contains(a) {
            out.push(*a);
        }
    }
    out.truncate(MAX_ADDRS);
    out
}

/// Which member found by mDNS gives its place to id when MAX_FOUND are
/// found: one the records do not name, and only to one they name (known,
/// sorted); None leaves id out.
fn evicts<'a>(found: impl Iterator<Item = &'a DeviceId>, known: &[String], id: &DeviceId) -> Option<DeviceId> {
    let names = |d: &DeviceId| known.binary_search(&d.to_string()).is_ok();
    if !names(id) {
        return None;
    }
    let mut found = found;
    found.find(|d| !names(d)).cloned()
}

/// Whether an mDNS goodbye for id stops its dial loop: only for a device
/// the records (known, sorted) do not name. Anyone may send one, so a
/// member of the group stops being dialed only as its own connection says.
fn goodbye_stops(known: &[String], id: &DeviceId) -> bool {
    known.binary_search(&id.to_string()).is_err()
}

/// Reports whether a TXT `r` value names a member that does not dial,
/// which every other member dials; keys and values are compared without
/// regard to case.
/// Reports whether a member dials one it found with the TXT `r` and the
/// device ID `id` only after FALLBACK: when that one also dials and has the
/// lower ID, so that it is the one to dial. A phone dials everyone at once,
/// and so does a member that does not listen (-no-listen), which no one
/// else can reach.
fn dials_later(as_phone: bool, listening: bool, r: Option<&str>, id: &DeviceId, me: &DeviceId) -> bool {
    !as_phone && listening && !listens_only(r) && id < me
}

fn listens_only(r: Option<&str>) -> bool {
    r.is_some_and(|v| v.eq_ignore_ascii_case("listen"))
}

/// Reports whether a TXT `r` value names a phone, which no member dials.
fn phone(r: Option<&str>) -> bool {
    r.is_some_and(|v| v.eq_ignore_ascii_case("phone"))
}

/// The device ID in an instance name, <device ID>._cbb._tcp.local.
fn instance_id(fullname: &str) -> Option<DeviceId> {
    let label = fullname.strip_suffix(SERVICE)?.strip_suffix('.')?;
    // Without the " (n)" that mDNS adds when the name conflicts, as when
    // the device's own registration answered for it before an update.
    DeviceId::parse(&instance(label)).ok()
}

/// The addresses a resolved member is dialed at. A link-local address
/// takes the scope of the interface the answer came on, except one of this
/// device's own (another member on the same device, as in tests), which is
/// reached only through the interface that has it.
fn dial_addrs(info: &mdns_sd::ResolvedService) -> Vec<SocketAddr> {
    let own = std::sync::OnceLock::new();
    info.get_addresses()
        .iter()
        .map(|ip| match ip {
            mdns_sd::ScopedIp::V6(v6) if v6.addr().is_unicast_link_local() => {
                let ifs: &Vec<interfaces::Iface> = own.get_or_init(interfaces::system);
                let scope = link_scope(*v6.addr(), v6.scope_id().index, ifs);
                SocketAddr::V6(SocketAddrV6::new(*v6.addr(), info.port, 0, scope))
            }
            other => SocketAddr::new(other.to_ip_addr(), info.port),
        })
        .collect()
}

/// The scope of a link-local address that came on the interface arrived:
/// that interface's, or, for an address of this device's own, the index of
/// the interface that has it.
fn link_scope(a: std::net::Ipv6Addr, arrived: u32, own: &[interfaces::Iface]) -> u32 {
    own.iter().find(|i| i.ip == IpAddr::V6(a)).and_then(|i| i.index).unwrap_or(arrived)
}

/// The addresses that would be published, IPv4 first, then routable IPv6,
/// then link-local IPv6. An IPv4 address written as IPv6 (::ffff:a.b.c.d)
/// is taken as the IPv4 address it is, so every test here sees one form and
/// one host is dialed once.
fn order(addrs: impl Iterator<Item = SocketAddr>) -> Vec<SocketAddr> {
    let mut out: Vec<SocketAddr> = Vec::new();
    for a in addrs {
        let a = match a.ip().to_canonical() {
            ip @ IpAddr::V4(_) => SocketAddr::new(ip, a.port()),
            IpAddr::V6(_) => a,
        };
        if home_address(a.ip()) && !a.ip().is_loopback() && !out.contains(&a) {
            out.push(a);
        }
    }
    out.sort_by_key(|a| match a.ip() {
        IpAddr::V4(_) => 0,
        IpAddr::V6(v6) if !v6.is_unicast_link_local() => 1,
        IpAddr::V6(_) => 2,
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same refusal from one address is said once in REPEAT_QUIET,
    /// then with how many came meanwhile; another reason or address is
    /// said at once.
    #[test]
    fn a_knocking_device_is_said_once_in_a_while() {
        let mut r = Repeats::default();
        let (a, b): (IpAddr, IpAddr) = ("192.0.2.1".parse().unwrap(), "192.0.2.2".parse().unwrap());
        let t = Instant::now();
        assert_eq!(r.note(a, "the handshake failed", t), Some(0));
        assert_eq!(r.note(a, "the handshake failed", t + Duration::from_secs(5)), None);
        assert_eq!(r.note(a, "the handshake failed", t + Duration::from_secs(9)), None);
        assert_eq!(r.note(a, "another reason", t + Duration::from_secs(9)), Some(0));
        assert_eq!(r.note(b, "the handshake failed", t + Duration::from_secs(9)), Some(0));
        assert_eq!(r.note(a, "the handshake failed", t + REPEAT_QUIET + Duration::from_secs(1)), Some(2));
        assert_eq!(r.note(a, "the handshake failed", t + REPEAT_QUIET + Duration::from_secs(2)), None);
        // Full: old entries go to make room.
        let mut r = Repeats::default();
        for n in 0..MAX_REPEATS {
            r.note(a, &n.to_string(), t);
        }
        assert_eq!(r.note(a, "new", t + REPEAT_QUIET), Some(0));
        assert!(r.0.len() <= 1 + MAX_REPEATS);
    }

    /// The tests that browse and announce by mDNS on the network take turns,
    /// across processes too (nextest runs each test in its own): one that
    /// counts the windows announced, or times a TXT record left out, sees
    /// none of another's.
    #[cfg(target_os = "linux")]
    fn mdns_turn() -> std::fs::File {
        use std::os::fd::AsRawFd;
        let f = std::fs::File::create(std::env::temp_dir().join("cbb-mdns-tests.lock")).unwrap();
        // SAFETY: flock on a descriptor this function owns; it is released
        // when the file returned is dropped.
        assert_eq!(unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX) }, 0);
        f
    }

    /// A code alone admits only when one device waits: two would give a
    /// device that only pretends to wait a guess at the code.
    /// One source holds at most MAX_HANDSHAKES_PER_SOURCE of the
    /// handshake slots, so idle connections from one device leave the
    /// others room; loopback connections only count in all.
    #[test]
    fn handshakes_by_source() {
        let mut h = Handshakes::default();
        let a: IpAddr = "192.168.1.7".parse().unwrap();
        let a6: IpAddr = "2001:db8:2:3::1".parse().unwrap();
        for _ in 0..MAX_HANDSHAKES_PER_SOURCE {
            assert!(h.take(a));
            assert!(h.take(a6));
        }
        assert!(!h.take(a));
        // Another address of the same global IPv6 /64 is the same source;
        // the devices of the local network's unique-local /64 are not.
        assert!(!h.take("2001:db8:2:3::99".parse().unwrap()));
        assert!(h.take("fd00:1:2:3::1".parse().unwrap()));
        assert!(h.take("fd00:1:2:3::2".parse().unwrap()));
        h.give("fd00:1:2:3::1".parse().unwrap());
        h.give("fd00:1:2:3::2".parse().unwrap());
        h.give(a);
        assert!(h.take(a));
        let lo: IpAddr = "127.0.0.1".parse().unwrap();
        while h.take(lo) {}
        assert_eq!(h.all, MAX_HANDSHAKES);
        assert!(!h.take("192.168.1.8".parse().unwrap()));
        for _ in 0..MAX_HANDSHAKES_PER_SOURCE {
            h.give(a6);
        }
        assert!(!h.by_source.contains_key(&crate::pair::source(a6)));
        assert!(h.take("192.168.1.8".parse().unwrap()));
    }

    /// A connection that sends nothing gives its slot back after
    /// HELLO_TIMEOUT, not after the handshake's whole time.
    #[test]
    fn a_silent_connection_is_closed_soon() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let _silent = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (sock, _) = l.accept().unwrap();
        let other: IpAddr = "192.168.1.7".parse().unwrap();
        let t = Instant::now();
        assert!(!hello_comes(&sock, other));
        assert!(t.elapsed() < HELLO_TIMEOUT + Duration::from_secs(2));
        // From the loopback address it waits for the handshake instead.
        assert!(hello_comes(&sock, "127.0.0.1".parse().unwrap()));
    }

    /// A device held back after a flood is announced when the goodbye for it
    /// has gone, or at the latest once every member has dropped it, which
    /// takes a second; one not held back is announced as usual.
    #[test]
    fn announced_after_the_goodbye() {
        let t = Instant::now();
        let until = t + GOODBYE_WAIT;
        assert!(!announce_now(None, true, t));
        assert!(!announce_now(Some(until), false, t));
        assert!(announce_now(Some(until), true, t));
        assert!(announce_now(Some(until), false, until));
        assert!(GOODBYE_WAIT > Duration::from_secs(1), "a goodbye's records live a second (RFC 6762, 10.1)");
        assert!(GOODBYE_WAIT < FIRST_PAUSE);
    }

    /// The cache is checked often; a daemon too busy to answer counts as
    /// flooded after MAX_MISSES checks; floods that keep coming pause
    /// browsing longer each time, and a calm spell starts again.
    #[test]
    fn floods_of_the_mdns_cache() {
        let mut f = Flood::default();
        assert!(!f.check(Some(10)));
        assert!(f.check(Some(MAX_CACHED + 1)));
        for _ in 1..MAX_MISSES {
            assert!(!f.check(None));
        }
        assert!(!f.check(Some(10)), "an answer starts the count again");
        for _ in 1..MAX_MISSES {
            assert!(!f.check(None));
        }
        assert!(f.check(None));
        assert!(CACHE_CHECK * MAX_MISSES <= Duration::from_secs(1));

        let t = Instant::now();
        assert_eq!(f.pause(t), Duration::ZERO);
        assert_eq!(f.misses, 0);
        let mut at = t + Duration::from_secs(1);
        let mut want = FIRST_PAUSE;
        for _ in 0..8 {
            assert_eq!(f.pause(at), want);
            at += want + Duration::from_secs(1);
            want = (want * 2).min(MAX_PAUSE);
        }
        assert_eq!(f.pause, MAX_PAUSE);
        assert_eq!(f.pause(at + MAX_PAUSE + CALM), Duration::ZERO);
    }

    /// Anyone may answer for a member: its new addresses never push out all
    /// of those known, and the list stays bounded.
    #[test]
    fn new_addresses_join_those_known() {
        let a = |n: u8| SocketAddr::from(([192, 168, 1, n], 8764));
        let known: Vec<_> = (1..=4).map(a).collect();
        let forged: Vec<_> = (100..120).map(a).collect();
        let merged = merge_addrs(&forged, &known);
        assert_eq!(merged.len(), MAX_ADDRS);
        assert!(known.iter().all(|k| merged.contains(k)), "{merged:?}");
        assert_eq!(&merged[..MAX_ADDRS / 2], &forged[..MAX_ADDRS / 2]);
        // A member that moved is tried at its new address first.
        assert_eq!(merge_addrs(&[a(9)], &known), [a(9), a(1), a(2), a(3), a(4)]);
        assert_eq!(merge_addrs(&[a(2)], &known), [a(2), a(1), a(3), a(4)]);
    }

    /// An mDNS goodbye stops dialing only a device the records do not
    /// name; when MAX_FOUND are found, one the records name takes the place
    /// of one they do not, and no other.
    #[test]
    fn goodbyes_and_places_of_found_members() {
        let ids: Vec<DeviceId> = (0..4).map(|_| DeviceId::random()).collect();
        let mut known: Vec<String> = ids[..2].iter().map(|d| d.to_string()).collect();
        known.sort();
        assert!(!goodbye_stops(&known, &ids[0]));
        assert!(goodbye_stops(&known, &ids[2]));

        let found = [ids[0].clone(), ids[2].clone()];
        assert_eq!(evicts(found.iter(), &known, &ids[1]), Some(ids[2].clone()));
        assert_eq!(evicts(found.iter(), &known, &ids[3]), None, "an unknown device takes no place");
        assert_eq!(evicts(found[..1].iter(), &known, &ids[1]), None, "only known devices found");
    }

    /// A link-local address of this device's own is dialed through the
    /// interface that has it, whichever interface mDNS heard it on; another
    /// device's through the interface it was heard on.
    #[test]
    fn own_link_local_takes_its_interface() {
        let own = vec![
            interfaces::Iface { name: "end0".into(), ip: "fe80::9e13".parse().unwrap(), prefix: 64, index: Some(2) },
            interfaces::Iface { name: "veth1".into(), ip: "fe80::280e".parse().unwrap(), prefix: 64, index: Some(12) },
        ];
        assert_eq!(link_scope("fe80::9e13".parse().unwrap(), 12, &own), 2);
        assert_eq!(link_scope("fe80::280e".parse().unwrap(), 2, &own), 12);
        assert_eq!(link_scope("fe80::77".parse().unwrap(), 12, &own), 12);
    }

    /// A device whose new TXT no longer announces a window drops out of
    /// what the browse found, as one that leaves; with none left the
    /// browse waits again for its whole time.
    #[test]
    fn a_closed_window_drops_out_of_the_browse() {
        use std::time::{Duration, Instant};
        let start = Instant::now();
        let full = start + Duration::from_secs(5);
        let mut found = std::collections::BTreeMap::from([("pi".to_string(), 1), ("a".to_string(), 2)]);
        let (mut settled, mut deadline) = (true, start + Duration::from_secs(2));
        drop_found(&mut found, "pi", &mut settled, &mut deadline, full);
        assert_eq!(found.keys().collect::<Vec<_>>(), ["a"]);
        assert!(settled && deadline == start + Duration::from_secs(2), "one left: the settle time stands");
        drop_found(&mut found, "nobody", &mut settled, &mut deadline, full);
        assert!(settled && found.len() == 1);
        drop_found(&mut found, "a", &mut settled, &mut deadline, full);
        assert!(found.is_empty() && !settled && deadline == full);
    }

    /// A name mDNS made unique by " (n)" names the same device.
    #[test]
    fn instance_drops_the_conflict_suffix() {
        assert_eq!(instance("abc._cbb._tcp.local."), "abc");
        assert_eq!(instance("abc (3)._cbb._tcp.local."), "abc");
        assert_eq!(instance("abc (x)._cbb._tcp.local."), "abc (x)");
        assert_eq!(instance("abc ()._cbb._tcp.local."), "abc ()");
        let id = "90571e1e690522fc4764f498f647e534";
        let want = DeviceId::parse(id).ok();
        assert_eq!(instance_id(&format!("{id} (9).{SERVICE}")), want);
        assert_eq!(instance_id(&format!("{id}.{SERVICE}")), want);
    }

    /// The members the app finds and dials are bounded: past MAX_FOUND a
    /// new one is not dialed unless the records name it, in the place of
    /// one they do not; one found again adds its new addresses to those
    /// known, and a connected one keeps its own.
    #[test]
    fn dials_at_most_max_found() {
        use super::{MAX_FOUND, remember};
        let addr = |i: usize| vec![std::net::SocketAddr::from(([192, 168, 0, (i % 250) as u8], 7000))];
        let id = |i: usize| format!("{i:032x}");
        let known = vec![id(1), id(3), id(500)];
        let none = |_: &str| false;
        let mut found = std::collections::HashMap::new();
        for i in 0..MAX_FOUND {
            assert!(remember(&mut found, i.to_string(), Some(id(i)), addr(i), &known, none).is_some(), "member {i}");
        }
        assert!(remember(&mut found, MAX_FOUND.to_string(), Some(id(MAX_FOUND)), addr(1), &known, none).is_none());
        assert_eq!(found.len(), MAX_FOUND);
        // Found again: the new address first, the known one kept.
        assert!(remember(&mut found, "3".into(), None, addr(9), &known, none).is_none());
        assert_eq!(*found["3"].addrs.lock().unwrap(), Some([addr(9), addr(3)].concat()));
        // Connected: its addresses stay.
        assert!(remember(&mut found, "3".into(), None, addr(7), &known, |d: &str| d == id(3)).is_none());
        assert_eq!(*found["3"].addrs.lock().unwrap(), Some([addr(9), addr(3)].concat()));
        // A device the records name takes a place of one they do not.
        let a = remember(&mut found, "500".into(), Some(id(500)), addr(5), &known, none);
        assert!(a.is_some());
        assert_eq!(found.len(), MAX_FOUND);
        assert!(found.contains_key("1") && found.contains_key("3") && found.contains_key("500"));
        // The place went to any member the records do not name, so free one
        // that is still there.
        let unnamed = found.keys().find(|k| !["1", "3", "500"].contains(&k.as_str())).cloned().unwrap();
        found.remove(&unnamed);
        assert!(remember(&mut found, MAX_FOUND.to_string(), None, addr(1), &known, none).is_some());
    }

    /// The app's loss of a member stops dialing it only when the records do
    /// not name it: anyone may send an mDNS goodbye.
    #[test]
    fn a_loss_stops_only_an_unrecorded_member() {
        use super::{forget, remember};
        let addr = |i: u8| vec![std::net::SocketAddr::from(([192, 168, 0, i], 7000))];
        let recorded = "90571e1e690522fc4764f498f647e534".to_string();
        let known = vec![recorded.clone()];
        let none = |_: &str| false;
        let mut found = std::collections::HashMap::new();
        let a = remember(&mut found, recorded.clone(), Some(recorded.clone()), addr(1), &known, none).unwrap();
        let b = remember(&mut found, "tunnel".into(), None, addr(2), &known, none).unwrap();
        assert!(!forget(&mut found, &recorded, &known));
        assert_eq!(*a.lock().unwrap(), Some(addr(1)));
        assert!(forget(&mut found, "tunnel", &known));
        assert_eq!(*b.lock().unwrap(), None);
        assert!(!forget(&mut found, "tunnel", &known));
    }

    /// A connection this member ended to send a new hello (a mode, a tunnel
    /// key) is dialed again at once, one that came up and ended after a
    /// second, and failures back off from 1 s to 30 s: a phone whose mode
    /// changed often waited up to 30 s for its computer (the Android
    /// emulator's GroupTest).
    #[test]
    fn redials_at_once_after_a_reconnect() {
        use super::{FIRST_WAIT, MAX_WAIT, next_wait};
        let s = Duration::from_secs;
        assert_eq!(next_wait(s(16), true, true), Duration::ZERO);
        assert_eq!(next_wait(s(16), true, false), FIRST_WAIT);
        assert_eq!(next_wait(FIRST_WAIT, false, false), s(2));
        assert_eq!(next_wait(s(16), false, false), MAX_WAIT);
        assert_eq!(next_wait(MAX_WAIT, false, false), MAX_WAIT);
        // Many reconnects in a row never grow the wait.
        let mut w = FIRST_WAIT;
        for _ in 0..10 {
            w = next_wait(w, true, false);
        }
        assert_eq!(w, FIRST_WAIT);
    }

    /// A member resolved without its TXT record is asked for it after
    /// ASK_FIRST, then again with a doubling wait up to ASK_MAX, until every
    /// such member has its TXT or is gone.
    #[test]
    fn asks_again_for_a_missing_txt() {
        let t0 = Instant::now();
        let mut u = Untold::default();
        assert!(!u.due(t0 + ASK_MAX * 10), "nothing to ask for");
        assert!(u.add("a", t0));
        assert!(!u.add("a", t0), "the same member again");
        assert!(!u.due(t0));
        assert!(u.due(t0 + ASK_FIRST));
        assert!(!u.due(t0 + ASK_FIRST), "once per wait");
        let mut at = t0 + ASK_FIRST;
        let mut gap = ASK_GAP;
        for _ in 0..8 {
            assert!(!u.due(at + gap - Duration::from_millis(1)));
            at += gap;
            assert!(u.due(at));
            gap = (gap * 2).min(ASK_MAX);
        }
        assert_eq!(gap, ASK_MAX);
        assert!(ASK_GAP > ASK_FOR, "one asker at a time");
        // A second member keeps the schedule; asking stops when both are told.
        assert!(u.add("b", at));
        u.remove("a");
        assert!(u.due(at + ASK_MAX));
        u.remove("b");
        assert!(!u.due(at + ASK_MAX * 10));
        // At most MAX_FOUND of them.
        let mut many = Untold::default();
        for i in 0..MAX_FOUND {
            assert!(many.add(&i.to_string(), t0));
        }
        assert!(!many.add("one more", t0));
        assert_eq!(many.names.len(), MAX_FOUND);
        // A member found without TXT later starts again from ASK_FIRST.
        let t1 = at + ASK_MAX * 20;
        assert!(u.add("c", t1));
        assert!(!u.due(t1 + ASK_FIRST - Duration::from_millis(1)));
        assert!(u.due(t1 + ASK_FIRST));
        assert!(u.due(t1 + ASK_FIRST + ASK_GAP));
    }

    /// A daemon that starts browsing within the second after a member
    /// multicast its TXT record resolves it without one, since mdns-sd's
    /// responder leaves the TXT out of its answer, and never asks for it;
    /// ask_again gets it. TestFreezeAnAdmin failed so on the Rust cbb once:
    /// a member restarted browsing just after another asked for the root's
    /// TXT, and never dialed the root.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_missing_txt_comes_when_asked() {
        use std::net::{Ipv4Addr, SocketAddrV4};
        let _turn = mdns_turn();
        start_trace();
        let Some(ip) = if_addrs::get_if_addrs().unwrap_or_default().into_iter().find_map(|f| match f.ip() {
            IpAddr::V4(v4) if !f.is_loopback() && interfaces::allowed(&f.name) => Some(v4),
            _ => None,
        }) else {
            eprintln!("no interface for mDNS; skipped");
            return;
        };
        let daemon = || {
            let d = mdns_sd::ServiceDaemon::new().unwrap();
            set_interfaces(&d);
            d
        };
        let responder = daemon();
        let nanos = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos() as u64;
        let name = format!("{:016x}{nanos:016x}", std::process::id());
        let txt = [("v", "1"), ("g", "txt-test")];
        let info =
            mdns_sd::ServiceInfo::new(SERVICE, &name, "cb-txt-test.local.", IpAddr::V4(ip), 4242, &txt[..]).unwrap();
        let fullname = info.get_fullname().to_string();
        responder.register(info).unwrap();
        // Past its announcements and their second.
        std::thread::sleep(Duration::from_millis(3500));
        // Another device asks for the TXT record alone, as a daemon does
        // that has the member's PTR and not its SRV, from port 5353, so that
        // the answer is multicast.
        let sock = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None).unwrap();
        sock.set_reuse_address(true).unwrap();
        sock.set_reuse_port(true).unwrap();
        sock.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 5353).into()).unwrap();
        sock.set_multicast_if_v4(&ip).unwrap();
        let mut q = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        for label in fullname.trim_end_matches('.').split('.') {
            q.push(label.len() as u8);
            q.extend_from_slice(label.as_bytes());
        }
        q.extend_from_slice(&[0, 0, 16, 0, 1]);
        sock.send_to(&q, &SocketAddrV4::new(Ipv4Addr::new(224, 0, 0, 251), 5353).into()).unwrap();
        drop(sock);
        std::thread::sleep(Duration::from_millis(300));
        // A daemon that starts browsing now: resolved with no TXT.
        let browser = daemon();
        let rx = browser.browse(SERVICE).unwrap();
        let resolved = |wait: Duration| {
            let end = Instant::now() + wait;
            let mut txt = None;
            while let Some(left) = end.checked_duration_since(Instant::now()) {
                let Ok(ev) = rx.recv_timeout(left) else { break };
                if let mdns_sd::ServiceEvent::ServiceResolved(i) = ev
                    && i.fullname == fullname
                {
                    txt = Some(i.get_property_val_str("g").map(str::to_string));
                    if txt == Some(Some("txt-test".into())) {
                        break;
                    }
                }
            }
            txt
        };
        assert_eq!(resolved(Duration::from_secs(4)), Some(None), "resolved at first without the TXT");
        ask_again();
        assert_eq!(resolved(ASK_FOR + Duration::from_secs(2)), Some(Some("txt-test".into())), "the TXT after asking");
        for d in [browser, responder] {
            let _ = d.shutdown();
        }
    }

    #[test]
    fn instance_names() {
        let id = "0123456789abcdef0123456789abcdef";
        assert_eq!(instance_id(&format!("{id}._cbb._tcp.local.")).unwrap().as_str(), id);
        assert!(instance_id("printer._cbb._tcp.local.").is_none());
        assert!(instance_id(&format!("{id}._http._tcp.local.")).is_none());
    }

    #[test]
    fn who_dials_later() {
        let low = DeviceId::parse("00000000000000000000000000000001").unwrap();
        let high = DeviceId::parse("fffffffffffffffffffffffffffffffe").unwrap();
        // Of two that dial, the higher ID waits for the lower one.
        assert!(dials_later(false, true, None, &low, &high));
        assert!(!dials_later(false, true, None, &high, &low));
        // Not for one that never dials, nor as a phone.
        assert!(!dials_later(false, true, Some("listen"), &low, &high));
        assert!(!dials_later(true, true, None, &low, &high));
        // A member that does not listen cannot be dialed: it dials at once.
        assert!(!dials_later(false, false, None, &low, &high));
    }

    #[test]
    fn txt_roles() {
        assert!(
            listens_only(Some("listen"))
                && listens_only(Some("LISTEN"))
                && !listens_only(Some("dial"))
                && !listens_only(None)
        );
        assert!(phone(Some("phone")) && phone(Some("Phone")) && !phone(Some("listen")) && !phone(None));
        assert!(!listens_only(Some("linux")) && !listens_only(Some("")));
    }

    #[test]
    fn address_order() {
        let got = order(
            ["[fe80::1]:8764", "[fd00::2]:8764", "192.168.1.5:8764", "8.8.8.8:8764"].iter().map(|s| s.parse().unwrap()),
        );
        let want: Vec<SocketAddr> =
            ["192.168.1.5:8764", "[fd00::2]:8764", "[fe80::1]:8764"].iter().map(|s| s.parse().unwrap()).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn an_ipv4_address_written_as_ipv6_is_ordered_as_ipv4() {
        let got = order(
            [
                "[fd00::2]:8764",
                "[::ffff:192.168.1.5]:8764",
                "192.168.1.5:8764",
                "[::ffff:127.0.0.1]:8764",
                "127.0.0.1:8764",
                "[::1]:8764",
                "[::ffff:8.8.8.8]:8764",
                "192.168.1.6:8764",
                "[fd00::2]:8764",
            ]
            .iter()
            .map(|s| s.parse().unwrap()),
        );
        let want: Vec<SocketAddr> =
            ["192.168.1.5:8764", "192.168.1.6:8764", "[fd00::2]:8764"].iter().map(|s| s.parse().unwrap()).collect();
        assert_eq!(got, want);
        // A link-local address keeps its scope.
        let scoped: SocketAddr = "[fe80::1%3]:8764".parse().unwrap();
        assert_eq!(order([scoped].into_iter()), vec![scoped]);
    }

    /// A member for discovery that the test steers: what it answers, and
    /// what discovery asked of it.
    #[derive(Default)]
    struct FakePeers {
        closed: AtomicBool,
        refuses_network: AtomicBool,
        not_of_the_group: AtomicBool,
        kicks: Mutex<usize>,
        woken: std::sync::Condvar,
        dials: Mutex<Vec<SocketAddr>>,
        accepted: Mutex<Vec<SocketAddr>>,
        logs: Mutex<Vec<String>>,
        /// Its own device ID in place of ...02, and that it waits to be
        /// dialed rather than dials.
        id: Option<DeviceId>,
        waits: bool,
        window: AtomicBool,
        /// The devices found here (true) or lost (false), in order.
        seen: Mutex<Vec<(DeviceId, bool)>>,
    }

    impl FakePeers {
        /// Waits until what says the fake is as wanted.
        fn wait_for(&self, what: &str, ok: impl Fn(&FakePeers) -> bool) {
            let until = Instant::now() + Duration::from_secs(10);
            while !ok(self) {
                assert!(Instant::now() < until, "{what}: logs {:?}", self.logs.lock().unwrap());
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        fn logged(&self, part: &str) -> bool {
            self.logs.lock().unwrap().iter().any(|l| l.contains(part))
        }
    }

    impl Peers for FakePeers {
        fn me(&self) -> DeviceId {
            self.id.clone().unwrap_or_else(|| DeviceId::parse("00000000000000000000000000000002").unwrap())
        }
        fn is_closed(&self) -> bool {
            self.closed.load(Ordering::SeqCst)
        }
        fn is_paused(&self) -> bool {
            false
        }
        fn redials(&self) -> usize {
            0
        }
        fn nap(&self, d: Duration) -> bool {
            let k = self.kicks.lock().unwrap();
            let before = *k;
            let (k, _) = self.woken.wait_timeout_while(k, d, |k| *k == before).unwrap();
            *k != before
        }
        fn kick(&self) {
            *self.kicks.lock().unwrap() += 1;
            self.woken.notify_all();
        }
        fn connected(&self, _id: &DeviceId) -> bool {
            false
        }
        fn connected_for(&self, _id: &DeviceId, _addr: &SocketAddr) -> bool {
            false
        }
        fn set_unreached(&self, _id: &DeviceId, _unreached: bool) {}
        fn dial_ended(&self, addr: SocketAddr, _peer: Option<DeviceId>) -> crate::error::Result<Dialed> {
            self.dials.lock().unwrap().push(addr);
            Err(crate::error::Error::msg("connection refused"))
        }
        fn accept_checked(
            &self,
            _sock: TcpStream,
            addr: SocketAddr,
            handshaken: &mut dyn FnMut(),
            _admit: Option<&Admit>,
        ) -> crate::error::Result<()> {
            handshaken();
            self.accepted.lock().unwrap().push(addr);
            Err(crate::error::Error::msg("no handshake"))
        }
        fn takes_on(&self, _local: SocketAddr, _from: SocketAddr) -> bool {
            !self.refuses_network.load(Ordering::SeqCst)
        }
        fn logf(&self, s: &str) {
            self.logs.lock().unwrap().push(s.to_string());
        }
        fn can_dial(&self) -> bool {
            !self.waits
        }
        fn may_dial(&self, _id: &DeviceId) -> bool {
            !self.not_of_the_group.load(Ordering::SeqCst)
        }
        fn networks(&self) -> Option<Arc<Networks>> {
            None
        }
        fn window_open(&self) -> bool {
            self.window.load(Ordering::SeqCst)
        }
        fn window_fingerprint(&self) -> String {
            if self.window_open() { "ab".repeat(32) } else { String::new() }
        }
        fn window_id(&self) -> String {
            if self.window_open() { "cd".repeat(8) } else { String::new() }
        }
        fn found(&self, id: &DeviceId, here: bool) {
            self.seen.lock().unwrap().push((id.clone(), here));
        }
        fn known(&self) -> Vec<String> {
            Vec::new()
        }
    }

    fn logger(node: &Arc<FakePeers>) -> Arc<dyn Fn(&str) + Send + Sync> {
        let n = node.clone();
        Arc::new(move |s: &str| n.logf(s))
    }

    /// Members of one group find each other by mDNS (docs/protocol.md,
    /// "Discovery"): each publishes itself with the group's tag, one that
    /// does not dial with r=listen, and a pairing window with p=1; the
    /// member that dials dials the one that waits, at its port, and a phone
    /// dials both; a device of another group's tag is not dialed. One that
    /// stops says goodbye, and the others no longer count it on the local network.
    #[cfg(target_os = "linux")]
    #[test]
    fn members_find_each_other_by_mdns() {
        let _turn = mdns_turn();
        let Some(_) = if_addrs::get_if_addrs().unwrap_or_default().into_iter().find(|f| match f.ip() {
            IpAddr::V4(_) => !f.is_loopback() && interfaces::allowed(&f.name),
            _ => false,
        }) else {
            eprintln!("no interface for mDNS; skipped");
            return;
        };
        let nanos = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos() as u64;
        let id = |n: u8| DeviceId::parse(&format!("{n:02x}{:014x}{nanos:016x}", std::process::id())).unwrap();
        let tag = format!("tag-{nanos:x}");

        // A joiner with six digits finds the one home window announced
        // (docs/protocol.md, "Pairing in 0.6"), with its ID and key's hash;
        // none, one at another address, or two are refused. This runs
        // before the members below open a window of their own.
        let none = find_window(Duration::from_millis(500), None).unwrap_err().to_string();
        assert!(none.contains("no member with an open pairing window found"), "{none}");
        let (wid, fp) = ([0x5au8; 16], [0xa5u8; 32]);
        let (wid_hex, fp_hex) = (cbb_core::bytes::hex(&wid), cbb_core::bytes::hex(&fp));
        let first = announce_window(&format!("w1{nanos:x}"), 40011, &tag, &fp_hex, &wid_hex).expect("announced");
        // A window seen only at addresses of no local network (a test
        // network's) is not one to join.
        let at_home = if_addrs::get_if_addrs()
            .unwrap_or_default()
            .into_iter()
            .any(|f| !f.is_loopback() && interfaces::allowed(&f.name) && home_address(f.ip()));
        let elsewhere = find_window(Duration::from_secs(2), Some("192.0.2.77:1".parse().unwrap())).unwrap_err();
        assert!(elsewhere.to_string().contains("announces itself at that address"), "{elsewhere}");
        if at_home {
            let w = find_window(PAIRING_BROWSE, None).expect("the window found");
            assert_eq!((w.id, w.fp), (wid, Some(cbb_core::format::KeyHash(fp))));
            assert!(!w.addrs.is_empty() && w.addrs.iter().all(|a| a.port() == 40011), "{:?}", w.addrs);
            let at = w.addrs[0];
            assert_eq!(find_window(PAIRING_BROWSE, Some(at)).unwrap().addrs, vec![at], "the address given");
            let second = announce_window(&format!("w2{nanos:x}"), 40012, &tag, &fp_hex, &wid_hex).expect("announced");
            let two = find_window(PAIRING_BROWSE, None).unwrap_err().to_string();
            assert!(two.contains("2 devices announce a pairing window"), "{two}");
            drop(second);
        } else {
            let e = find_window(PAIRING_BROWSE, None).unwrap_err().to_string();
            assert!(e.contains("no member with an open pairing window found"), "{e}");
        }
        drop(first);

        let node = |n: u8, waits: bool| Arc::new(FakePeers { id: Some(id(n)), waits, ..Default::default() });
        let (dialer, waiter, phone, stranger) = (node(1, false), node(2, true), node(3, false), node(4, true));
        // Ports nobody listens on: the dials fail, and are counted.
        let ports = [40001u16, 40002];
        start(dialer.clone(), tag.clone(), Vec::new(), true, Some(ports[0]), logger(&dialer));
        start(waiter.clone(), tag.clone(), Vec::new(), true, Some(ports[1]), logger(&waiter));
        start(stranger.clone(), format!("{tag}-other"), Vec::new(), true, Some(40004), logger(&stranger));
        start_as_phone(phone.clone(), tag.clone(), logger(&phone));
        let dialed = |n: &FakePeers, port: u16| n.dials.lock().unwrap().iter().any(|a| a.port() == port);
        let wait = |n: &FakePeers, what: &str, ok: &dyn Fn(&FakePeers) -> bool| {
            let until = Instant::now() + Duration::from_secs(30);
            while !ok(n) {
                assert!(Instant::now() < until, "{what}: logs {:?}", n.logs.lock().unwrap());
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait(&waiter, "published", &|n| n.logged("cbb: publishing this device by mDNS at "));
        // On a network whose addresses are no local network's (a test
        // network's, say), a member is found and not dialed, and says so.
        let away = |n: &FakePeers, who: u8| {
            n.logged(&format!("cbb: found {} by mDNS with no address of the local network", id(who)))
        };
        wait(&dialer, "the waiting member dialed", &|n| dialed(n, ports[1]) || away(n, 2));
        if dialed(&dialer, ports[1]) {
            assert!(dialer.logged(&format!("cbb: found {} at ", id(2))), "{:?}", dialer.logs.lock().unwrap());
            assert!(dialer.seen.lock().unwrap().contains(&(id(2), true)));
        }
        wait(&phone, "the phone dials both", &|n| {
            (dialed(n, ports[0]) || away(n, 1)) && (dialed(n, ports[1]) || away(n, 2))
        });
        // The member that waits dials nobody; nobody dials the stranger.
        assert!(waiter.dials.lock().unwrap().is_empty(), "{:?}", waiter.dials.lock().unwrap());
        for n in [&dialer, &phone] {
            assert!(!dialed(n, 40004), "the other group's device was dialed");
        }
        // A pairing window opens: published again with it.
        waiter.window.store(true, Ordering::SeqCst);
        wait(&waiter, "published with the window", &|n| n.logged("with the pairing window open"));
        // The member that waits stops: its goodbye tells the others it is
        // no longer on the local network.
        waiter.closed.store(true, Ordering::SeqCst);
        wait(&dialer, "the goodbye", &|n| n.seen.lock().unwrap().contains(&(id(2), false)));
        for n in [&dialer, &waiter, &phone, &stranger] {
            n.closed.store(true, Ordering::SeqCst);
            n.kick();
        }
    }

    /// A phone's member port (Listener) takes the connections that come to
    /// it, logs one that fails and one from a network the device has not
    /// met its group on (closed unserved), and closes on stop; a port in use
    /// is no listener.
    #[test]
    fn a_listener_takes_connections_until_it_stops() {
        let node = Arc::new(FakePeers::default());
        // A member with no window announces neither its key nor an ID.
        assert!(node.window_fingerprint().is_empty() && node.window_id().is_empty());
        let l = Listener::open_with(node.clone(), 0, true, None, logger(&node)).expect("a listener");
        let to = SocketAddr::from(([127, 0, 0, 1], l.port));
        let _c = TcpStream::connect(to).unwrap();
        node.wait_for("the connection served", |n| n.accepted.lock().unwrap().len() == 1);
        node.wait_for("its failure logged", |n| n.logged("no handshake"));

        node.refuses_network.store(true, Ordering::SeqCst);
        let _c = TcpStream::connect(to).unwrap();
        node.wait_for("a connection from another network closed", |n| n.logged("has not met its group on"));
        assert_eq!(node.accepted.lock().unwrap().len(), 1, "a connection from another network was served");

        // The port in use: no second listener on it.
        let busy = Arc::new(FakePeers::default());
        assert!(Listener::open_with(busy.clone(), l.port, true, None, logger(&busy)).is_none());
        assert!(busy.logged(&format!("cannot listen on port {}", l.port)));

        l.stop();
        l.stop();
        drop(l);
        // Stopped, the listener takes no more: what connects now is dropped.
        node.refuses_network.store(false, Ordering::SeqCst);
        if let Ok(c) = TcpStream::connect(to) {
            drop(c);
        }
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(node.accepted.lock().unwrap().len(), 1, "a stopped listener served a connection");
    }

    /// A member the app found is dialed at the addresses of the home
    /// network it gave (not one outside), and why it cannot be reached is
    /// logged once; lost, it is dialed no more.
    #[test]
    fn dialers_dial_a_found_member_until_it_is_lost() {
        let node = Arc::new(FakePeers::default());
        let d = Dialers::default();
        let home: SocketAddr = "127.0.0.1:1".parse().unwrap();
        d.found(&node, "the hub", vec!["8.8.8.8:8764".parse().unwrap(), home], None);
        node.wait_for("a dial", |n| !n.dials.lock().unwrap().is_empty());
        node.wait_for("why logged", |n| n.logged("cannot reach the member: 127.0.0.1:1: connection refused"));
        assert!(node.dials.lock().unwrap().iter().all(|a| *a == home), "dialed {:?}", node.dials.lock().unwrap());
        // Found again, it is the same loop.
        d.found(&node, "the hub", vec![home], None);
        let kicks = *node.kicks.lock().unwrap();
        d.lost(&*node, "the hub");
        assert!(*node.kicks.lock().unwrap() > kicks, "lost woke nothing");
        let n = node.dials.lock().unwrap().len();
        node.kick();
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(node.dials.lock().unwrap().len(), n, "a lost member was dialed again");
        // Lost twice, nothing changes.
        let kicks = *node.kicks.lock().unwrap();
        d.lost(&*node, "the hub");
        assert_eq!(*node.kicks.lock().unwrap(), kicks);
        node.closed.store(true, Ordering::SeqCst);
    }

    /// A device no longer of the group is not dialed: the loop says so once
    /// and waits for the records to bring it back.
    #[test]
    fn a_removed_device_is_not_dialed() {
        let node = Arc::new(FakePeers::default());
        node.not_of_the_group.store(true, Ordering::SeqCst);
        let peer = DeviceId::parse("00000000000000000000000000000003").unwrap();
        let d = Dialers::default();
        d.found(&node, &peer.to_string(), vec!["127.0.0.1:1".parse().unwrap()], Some(peer.clone()));
        node.wait_for("the stop logged", |n| n.logged(&format!("stops dialing {peer}: it is no device of the group")));
        assert!(node.dials.lock().unwrap().is_empty());
        node.closed.store(true, Ordering::SeqCst);
        node.kick();
    }
}
