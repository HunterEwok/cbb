// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The networks where this computer met its group (docs/bus.md, "Finding
//! each other"). Only there does it open its port and announce itself; in a
//! hotel or a café it only looks for the others.
//!
//! `networks.json` in the state folder has a random key and, under it, a mark
//! of each network, so that the file tells nothing about them.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use cbb_core::bytes::{b64, hex, random_bytes, sha256};
use cbb_engine::cpb::lan::{Gate as _, Home, plain};
use serde::{Deserialize, Serialize};

/// The file in the state folder.
const FILE: &str = "networks.json";
/// The networks it keeps, the one seen the longest ago going first.
const MAX: usize = 64;
const KEY: usize = 32;

/// An interface that is up, with its addresses in local networks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interface {
    pub index: u32,
    pub name: String,
    pub prefixes: Vec<(IpAddr, u8)>,
}

/// A network, by its marks.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Known {
    /// Of its addresses alone.
    net: String,
    /// Of its addresses and its gateway; None until the gateway was seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gate: Option<String>,
    /// When this computer was there last, in seconds since 1970.
    seen: i64,
}

#[derive(Serialize, Deserialize, Default)]
struct File {
    #[serde(with = "b64")]
    key: Vec<u8>,
    known: Vec<Known>,
}

/// What the system says of its networks.
pub trait Source: Send + Sync {
    fn interfaces(&self) -> Vec<Interface>;
    /// The link-layer addresses of the gateways, by the interface's index.
    fn gateways(&self) -> HashMap<u32, String>;
}

struct Inner {
    file: File,
    /// The networks this computer is on become known at the next look that
    /// finds any.
    learns: bool,
    here: Vec<Interface>,
    strange: Vec<Interface>,
}

pub struct Networks {
    path: PathBuf,
    source: Box<dyn Source>,
    log: Box<dyn Fn(&str) + Send + Sync>,
    inner: Mutex<Inner>,
}

impl Networks {
    /// The networks kept in `dir`. Without a list, those this computer is on
    /// at the first look become known: it is most likely where its group is.
    pub fn open(dir: &Path, source: Box<dyn Source>, log: Box<dyn Fn(&str) + Send + Sync>) -> Networks {
        let path = dir.join(FILE);
        let file = match std::fs::read(&path) {
            Ok(b) => serde_json::from_slice::<File>(&b).ok().filter(|f| f.key.len() == KEY).or_else(|| {
                log("networks.json is damaged: the networks this computer is on now count as known");
                None
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                log(&cbb_core::said!("networks.json cannot be read: {}", e));
                None
            }
        };
        let learns = file.is_none();
        let inner = Inner { file: file.unwrap_or_default(), learns, here: Vec::new(), strange: Vec::new() };
        Networks { path, source, log, inner: Mutex::new(inner) }
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Asks the system where this computer is now.
    pub fn look(&self) {
        let (ifs, gates) = (self.source.interfaces(), self.source.gateways());
        let mut i = self.inner();
        let mut changed = std::mem::take(&mut i.learns) && {
            i.learns = ifs.is_empty();
            i.file.learn(&ifs, &gates)
        };
        let (mut here, mut strange) = (Vec::new(), Vec::new());
        for f in ifs {
            let (known, bound) = i.file.knows(&f, gates.get(&f.index));
            changed |= bound;
            if known { here.push(f) } else { strange.push(f) }
        }
        (i.here, i.strange) = (here, strange);
        if changed {
            self.save(&i);
        }
    }

    /// The networks this computer is on now are its group's as well; true
    /// when it is on any.
    pub fn learn(&self) -> bool {
        self.inner().learns = true;
        self.look();
        !self.inner().here.is_empty()
    }

    /// Every interface on a local network, now; none becomes known by it.
    pub fn every(&self) -> Vec<Interface> {
        self.source.interfaces()
    }

    /// The interfaces on known networks, at the last look.
    pub fn here(&self) -> Vec<Interface> {
        self.inner().here.clone()
    }

    /// The interfaces on other networks.
    pub fn strange(&self) -> Vec<Interface> {
        self.inner().strange.clone()
    }

    /// Whether `ip` is this computer's address in a known network.
    pub fn has(&self, ip: IpAddr) -> bool {
        self.inner().here.iter().any(|f| f.prefixes.iter().any(|(a, _)| *a == plain(ip)))
    }

    /// Forgets every network, as the group is over; the next one starts anew.
    pub fn erase(&self) -> std::io::Result<()> {
        let mut i = self.inner();
        i.learns = true;
        (i.file, i.here, i.strange) = Default::default();
        match std::fs::remove_file(&self.path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    fn save(&self, i: &Inner) {
        let written = serde_json::to_vec(&i.file)
            .map_err(|e| e.to_string())
            .and_then(|b| crate::files::write_atomic(&self.path, &b, 0o600).map_err(|e| e.for_log()));
        if let Err(e) = written {
            (self.log)(&cbb_core::said!("the known networks are not saved: {}", e));
        }
    }
}

impl File {
    /// Whether `f` is on a known network, and whether that network got its
    /// gateway now. Until the system has the gateway's address, and where it
    /// does not say it, the addresses alone count.
    fn knows(&mut self, f: &Interface, gate: Option<&String>) -> (bool, bool) {
        let Some(net) = mark(&self.key, &f.prefixes, "") else { return (false, false) };
        let same = |k: &&mut Known| k.net == net;
        let Some(gate) = gate else { return (self.known.iter_mut().any(|k| same(&k)), false) };
        let full = mark(&self.key, &f.prefixes, gate);
        if self.known.iter_mut().filter(same).any(|k| k.gate == full) {
            return (true, false);
        }
        match self.known.iter_mut().filter(same).find(|k| k.gate.is_none()) {
            Some(k) => {
                k.gate = full;
                (true, true)
            }
            None => (false, false),
        }
    }

    /// Adds the networks of `ifs`; whether one is new.
    fn learn(&mut self, ifs: &[Interface], gates: &HashMap<u32, String>) -> bool {
        if self.key.len() != KEY {
            self.key = random_bytes::<KEY>().to_vec();
        }
        let now = crate::uptime::wall_ms() / 1000;
        let mut added = false;
        for f in ifs {
            let gate = gates.get(&f.index);
            let Some(net) = mark(&self.key, &f.prefixes, "") else { continue };
            if self.knows(f, gate).0 {
                self.known.iter_mut().filter(|k| k.net == net).for_each(|k| k.seen = now);
                continue;
            }
            let gate = gate.and_then(|g| mark(&self.key, &f.prefixes, g));
            // Before the others of this moment, so that it stays.
            self.known.insert(0, Known { net, gate, seen: now });
            added = true;
        }
        self.known.sort_by_key(|k| std::cmp::Reverse(k.seen));
        self.known.truncate(MAX);
        added
    }
}

/// The mark of a network: a hash under `key` of its IPv4 networks, or of the
/// IPv6 ones where it has none, since a provider changes those, and of its
/// gateway. None for link-local addresses alone.
fn mark(key: &[u8], prefixes: &[(IpAddr, u8)], gate: &str) -> Option<String> {
    let (mut four, mut six) = (Vec::new(), Vec::new());
    for (a, bits) in prefixes {
        match a {
            IpAddr::V4(a) if !a.is_loopback() && !a.is_link_local() => {
                let mask = u32::MAX.checked_shl(32 - u32::from(*bits).min(32)).unwrap_or(0);
                four.push(format!("{}/{bits}", Ipv4Addr::from(u32::from(*a) & mask)));
            }
            IpAddr::V6(a) if !a.is_loopback() && !a.is_unicast_link_local() => {
                let mask = u128::MAX.checked_shl(128 - u32::from(*bits).min(128)).unwrap_or(0);
                six.push(format!("{}/{bits}", Ipv6Addr::from(u128::from(*a) & mask)));
            }
            _ => {}
        }
    }
    let mut nets = if four.is_empty() { six } else { four };
    nets.sort();
    nets.dedup();
    let nets = Some(nets.join("\0")).filter(|n| !n.is_empty())?;
    let text = format!("{nets}\0\0{gate}");
    sha256(&[key, text.as_bytes()].concat()).get(..16).map(hex)
}

/// The system's own answers, within the interface list (CBB_INTERFACES).
pub struct System;

impl Source for System {
    fn interfaces(&self) -> Vec<Interface> {
        let only = crate::interfaces::only();
        up(&crate::interfaces::home(), |i| only.is_empty() || only.contains(&i.name))
    }

    fn gateways(&self) -> HashMap<u32, String> {
        gateways()
    }
}

/// The interfaces that are up and that `takes` takes, with their addresses
/// that are in `home`.
fn up(home: &Home, takes: impl Fn(&if_addrs::Interface) -> bool) -> Vec<Interface> {
    let mut out: Vec<Interface> = Vec::new();
    for i in if_addrs::get_if_addrs().unwrap_or_default() {
        let (ip, bits) = match &i.addr {
            if_addrs::IfAddr::V4(a) => (IpAddr::V4(a.ip), a.prefixlen),
            if_addrs::IfAddr::V6(a) => (IpAddr::V6(a.ip), a.prefixlen),
        };
        if i.is_loopback() || !local(home, ip) || !takes(&i) {
            continue;
        }
        match out.iter_mut().find(|f| f.name == i.name) {
            Some(f) => f.prefixes.push((ip, bits)),
            None => out.push(Interface { index: i.index.unwrap_or(0), name: i.name, prefixes: vec![(ip, bits)] }),
        }
    }
    out.iter_mut().for_each(|f| f.prefixes.sort());
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The interfaces of a phone on local networks: neither a tunnel nor the
/// mobile network, whose addresses are often private as well. There
/// 100.64.0.0/10 is never the local network: the modem has it, and a phone has
/// no setting for it.
pub fn of_phone() -> Vec<Interface> {
    up(&Home { cgnat: false }, |i| !i.is_p2p() && !elsewhere(&i.name))
}

/// Whether the interface of a phone is one of its modem, as iOS and the makers
/// of Android's modems call them, or a radio link of the system's own
/// between two phones (AirDrop, Wi-Fi Aware).
fn elsewhere(name: &str) -> bool {
    const MODEM: [&str; 7] = ["pdp_ip", "rmnet", "ccmni", "v4-rmnet", "v4-ccmni", "wwan", "seth"];
    const LINKS: [&str; 3] = ["awdl", "llw", "aware"];
    MODEM.iter().chain(&LINKS).any(|p| name.starts_with(p))
}

/// Whether `ip` is in the network of `bits` bits that `net` is in.
pub fn within(ip: IpAddr, net: IpAddr, prefix: u8) -> bool {
    match (ip, net) {
        (IpAddr::V4(a), IpAddr::V4(n)) => {
            let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - u32::from(prefix.min(32))) };
            u32::from(a) & mask == u32::from(n) & mask
        }
        (IpAddr::V6(a), IpAddr::V6(n)) => {
            let mask = if prefix == 0 { 0 } else { u128::MAX << (128 - u32::from(prefix.min(128))) };
            u128::from(a) & mask == u128::from(n) & mask
        }
        _ => false,
    }
}

/// Whether an address may be announced: one that others in `home` may connect
/// to, but neither this device's own nor an IPv4 one that it gave itself.
fn local(home: &Home, ip: IpAddr) -> bool {
    let gave_itself = matches!(ip, IpAddr::V4(a) if a.is_link_local());
    home.dials(ip) && !ip.is_loopback() && !gave_itself
}

/// The link-layer address of each interface's IPv4 default gateway, by
/// index: from /proc/net/route and /proc/net/arp on
/// Linux, none elsewhere.
fn gateways() -> HashMap<u32, String> {
    let (Ok(routes), Ok(arp)) = (std::fs::read_to_string("/proc/net/route"), std::fs::read_to_string("/proc/net/arp"))
    else {
        return HashMap::new();
    };
    #[cfg(unix)]
    let index = |name: &str| {
        let c = std::ffi::CString::new(name).ok()?;
        // SAFETY: c is a valid C string for the call.
        let i = unsafe { libc::if_nametoindex(c.as_ptr()) };
        (i != 0).then_some(i)
    };
    #[cfg(not(unix))]
    let index = |_: &str| None;
    gateways_from(&routes, &arp, &index)
}

fn gateways_from(routes: &str, arp: &str, index: &dyn Fn(&str) -> Option<u32>) -> HashMap<u32, String> {
    let mut gw: HashMap<&str, std::net::Ipv4Addr> = HashMap::new();
    for l in routes.lines().skip(1) {
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() < 4 || f[1] != "00000000" {
            continue;
        }
        let Ok(flags) = u32::from_str_radix(f[3], 16) else { continue };
        let Ok(raw) = u32::from_str_radix(f[2], 16) else { continue };
        if flags & 0x2 == 0 {
            continue; // RTF_GATEWAY
        }
        // The kernel prints the address's four bytes as a number in the
        // host's byte order, so on a big-endian router they read as written.
        gw.entry(f[0]).or_insert(std::net::Ipv4Addr::from(raw.to_ne_bytes()));
    }
    let mut out = HashMap::new();
    for l in arp.lines().skip(1) {
        // IP address, HW type, Flags, HW address, Mask, Device
        let r: Vec<&str> = l.split_whitespace().collect();
        if r.len() < 6 || r[2] == "0x0" {
            continue;
        }
        let Ok(ip) = r[0].parse::<std::net::Ipv4Addr>() else { continue };
        if gw.get(r[5]) != Some(&ip) {
            continue;
        }
        let mac: Vec<&str> = r[3].split(':').collect();
        if mac.len() != 6 || mac.iter().any(|b| b.len() != 2 || u8::from_str_radix(b, 16).is_err()) {
            continue;
        }
        if let Some(i) = index(r[5]) {
            out.insert(i, r[3].to_ascii_lowercase());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    /// An empty folder, gone after the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Folder {
            let dir = std::env::temp_dir().join(format!("cbb-networks-{}", hex(&random_bytes::<8>())));
            std::fs::create_dir_all(&dir).unwrap();
            Folder(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    type Place = (Vec<Interface>, HashMap<u32, String>);

    /// A computer that a test carries around.
    #[derive(Clone, Default)]
    struct Travels(Arc<Mutex<Place>>);

    impl Travels {
        fn to(&self, name: &str, prefix: &str, gate: Option<&str>) {
            let (a, bits) = prefix.split_once('/').unwrap();
            let f =
                Interface { index: 2, name: name.into(), prefixes: vec![(a.parse().unwrap(), bits.parse().unwrap())] };
            *self.0.lock().unwrap() = (vec![f], gate.map(|g| (2, g.to_owned())).into_iter().collect());
        }
    }

    impl Source for Travels {
        fn interfaces(&self) -> Vec<Interface> {
            self.0.lock().unwrap().0.clone()
        }

        fn gateways(&self) -> HashMap<u32, String> {
            self.0.lock().unwrap().1.clone()
        }
    }

    fn open(dir: &Path, t: &Travels) -> Networks {
        let n = Networks::open(dir, Box::new(t.clone()), Box::new(|_: &str| {}));
        n.look();
        n
    }

    #[test]
    fn a_network_is_known_by_its_addresses_and_its_gateway() {
        let (dir, t) = (Folder::new(), Travels::default());
        // No network at the first start: the first one to come is the group's.
        let n = open(dir.path(), &t);
        assert!(n.here().is_empty() && n.strange().is_empty());
        t.to("eth0", "192.168.0.5/24", None);
        n.look();
        assert!(n.has("192.168.0.5".parse().unwrap()) && n.has("::ffff:192.168.0.5".parse().unwrap()));
        assert!(!n.has("192.168.0.6".parse().unwrap()));
        // Its gateway shows later, and belongs to it from then on.
        t.to("eth0", "192.168.0.7/24", Some("aa:bb:cc:dd:ee:ff"));
        assert_eq!(open(dir.path(), &t).here().len(), 1, "after a restart");
        // The same addresses behind another gateway are another network.
        t.to("wlan0", "192.168.0.5/24", Some("11:22:33:44:55:66"));
        let n = open(dir.path(), &t);
        assert!(n.here().is_empty() && !n.has("192.168.0.5".parse().unwrap()));
        assert!(matches!(&n.strange()[..], [f] if f.name == "wlan0"));
        // Until the person says that the group is here too.
        assert!(n.learn());
        assert!(n.strange().is_empty());
        t.to("eth0", "192.168.0.5/24", Some("aa:bb:cc:dd:ee:ff"));
        assert_eq!(open(dir.path(), &t).here().len(), 1, "the first one stays");
        t.to("eth0", "10.1.0.5/16", None);
        assert!(open(dir.path(), &t).here().is_empty());
    }

    #[test]
    fn the_file_says_nothing_of_the_networks_and_goes_with_the_group() {
        let (dir, t) = (Folder::new(), Travels::default());
        t.to("eth0", "192.168.0.5/24", Some("aa:bb:cc:dd:ee:ff"));
        let n = open(dir.path(), &t);
        let text = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert!(!text.contains("192.168") && !text.contains("aa:bb") && !text.contains("eth0"), "{text}");
        n.erase().unwrap();
        n.erase().unwrap();
        assert!(n.here().is_empty() && !dir.path().join(FILE).exists());
        // The next group is met anew.
        n.look();
        assert_eq!(n.here().len(), 1);
        // A damaged one starts again where the computer is.
        std::fs::write(dir.path().join(FILE), "{").unwrap();
        assert_eq!(open(dir.path(), &t).here().len(), 1);
    }

    #[test]
    fn keeps_the_networks_seen_last() {
        let mut f = File::default();
        for i in 0..=u8::try_from(MAX).unwrap() {
            let at = Interface { index: 1, name: "e".into(), prefixes: vec![(Ipv4Addr::new(10, i, 0, 1).into(), 16)] };
            assert!(f.learn(std::slice::from_ref(&at), &HashMap::new()));
            assert!(!f.learn(&[at], &HashMap::new()));
        }
        assert_eq!(f.known.len(), MAX);
    }

    #[test]
    fn marks() {
        let m = |p: &[&str], g: &str| {
            let nets: Vec<(IpAddr, u8)> = p
                .iter()
                .map(|p| p.split_once('/').unwrap())
                .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
                .collect();
            mark(&[7; KEY], &nets, g)
        };
        let home = m(&["192.168.0.5/24", "fd00::5/64"], "g");
        assert!(home.is_some());
        assert_eq!(m(&["fd99::1/64", "192.168.0.9/24"], "g"), home, "another address, another IPv6 network");
        assert_ne!(m(&["192.168.0.5/25"], "g"), home);
        assert_ne!(m(&["192.168.0.5/24"], "h"), home);
        assert_eq!(m(&["fd00::5/64"], "g"), m(&["fd00::6/64"], "g"));
        assert_eq!(m(&["fe80::1/64", "169.254.1.1/16"], "g"), None);
        assert!(m(&["10.0.0.1/0"], "").is_some());
    }

    /// A computer is on a network of 100.64.0.0/10 only where the person said
    /// that it is a local one, as the connections from there count.
    #[test]
    fn the_addresses_of_local_networks() {
        let counts = |a: &str, cgnat| local(&Home { cgnat }, a.parse().unwrap());
        for a in ["10.0.0.1", "172.16.0.1", "192.168.0.1", "fd00::1", "fe80::1"] {
            assert!(counts(a, false) && counts(a, true), "{a}");
        }
        for a in ["100.64.0.1", "100.127.255.254"] {
            assert!(!counts(a, false) && counts(a, true), "{a}");
        }
        for a in ["100.63.0.1", "100.128.0.1", "8.8.8.8", "169.254.1.1", "127.0.0.1", "::1", "2001:db8::1"] {
            assert!(!counts(a, false) && !counts(a, true), "{a}");
        }
    }

    #[test]
    fn gateways_from_proc() {
        let routes = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\nwlan0\t00000000\t0100A8C0\t0003\t0\t0\t600\t00000000\nwlan0\t0000A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\n";
        let arp = "IP address       HW type     Flags       HW address            Mask     Device\n192.168.0.1      0x1         0x2         AA:bb:cc:dd:ee:ff     *        wlan0\n192.168.0.7      0x1         0x2         11:22:33:44:55:66     *        wlan0\n";
        let m = gateways_from(routes, arp, &|n| (n == "wlan0").then_some(3));
        assert_eq!(m, HashMap::from([(3, "aa:bb:cc:dd:ee:ff".to_owned())]));
    }
}
