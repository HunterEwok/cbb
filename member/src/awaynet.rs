// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the system lets the service reach. On Linux and Windows the
//! installer lets the service reach only the local network from outside the
//! program: on Linux its systemd unit (packaging/linux/cbb.service), on
//! Windows an outbound rule of Windows Firewall
//! (packaging/windows/install.ps1). Sync over the internet reaches the
//! group's hubs, so cbb global lets the service reach those addresses and
//! nothing else, and cbb global off takes them away again. Both need root or
//! an administrator. A hub answers its group wherever that is: Windows lets
//! the answers to a connection out by itself, and on Linux, whose unit
//! filters each packet and cannot tell ports apart, the unit of a hub allows
//! every address and the program's own limit holds: it connects to the
//! group's hubs only.

use std::net::{IpAddr, ToSocketAddrs};
use std::path::PathBuf;

use crate::control::Away;
use crate::error::{Error, Result};

/// What a user sees who changes sync over the internet without root or an
/// administrator on a computer whose service is confined to the home
/// network.
#[cfg(not(windows))]
pub(crate) const NEED_ROOT: &str = cbb_core::en!(
    "on this computer the system limits what the service may reach, and only root can change that: run the command again with sudo"
);
#[cfg(windows)]
pub(crate) const NEED_ROOT: &str = cbb_core::en!(
    "on this computer the system limits what the service may reach, and only an administrator can change that: run the command again in a terminal opened as administrator"
);

/// The command that lets the service reach the group's servers.
#[cfg(not(windows))]
pub(crate) const ALLOW_HINT: &str = cbb_core::en!("run sudo cbb global allow");
#[cfg(windows)]
pub(crate) const ALLOW_HINT: &str = cbb_core::en!("run cbb global allow in a terminal opened as administrator");

/// What the system lets the service reach beyond the local network.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Grant {
    /// Sync over the internet is on.
    pub on: bool,
    /// The group's hubs, sorted.
    pub addrs: Vec<IpAddr>,
    /// This computer is a hub, which answers its group wherever that is.
    pub hub: bool,
    /// 100.64.0.0/10 is left to the local network (CBB_HOME_CGNAT=1) in the
    /// Windows rule; on Linux the installer's own drop-in does it.
    pub cgnat: bool,
}

impl Grant {
    /// Whether two grants allow the same; without sync over the internet the
    /// installer's rule is all there is, so off equals off.
    pub fn same(&self, o: &Grant) -> bool {
        if !self.on || !o.on {
            return self.on == o.on;
        }
        self.hub == o.hub && self.cgnat == o.cgnat && self.addrs == o.addrs
    }

    /// What the grant allows, for the user.
    pub fn text(&self) -> String {
        let addrs = self.addrs.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
        match (self.on, self.hub, addrs.is_empty()) {
            (false, ..) => tr!("the local network only").into(),
            (_, true, _) => tr!("the local network and, as a hub, the group's devices on the internet").into(),
            (_, _, true) => tr!("the local network only, as the group has no hub yet").into(),
            _ => tr!("the local network and {}", addrs),
        }
    }
}

/// The addresses of a hub's host.
pub(crate) type Resolve = dyn Fn(&str) -> std::io::Result<Vec<IpAddr>>;

/// The addresses that the system knows for a host; an address is its own.
fn resolve(host: &str) -> std::io::Result<Vec<IpAddr>> {
    match host.parse() {
        Ok(a) => Ok(vec![a]),
        Err(_) => Ok((host, 0).to_socket_addrs()?.map(|a| a.ip()).collect()),
    }
}

/// The grant the service's state asks for. A hub whose name has no address
/// now is left out: the service does not find it either.
fn grant_for(a: Option<&Away>, cgnat: bool, resolve: &Resolve) -> Grant {
    let Some(a) = a.filter(|a| a.on) else { return Grant::default() };
    let found = a.servers.iter().filter_map(|h| resolve(h).ok()).flatten();
    let mut addrs: Vec<IpAddr> = found.map(|a| a.to_canonical()).collect();
    addrs.sort();
    addrs.dedup();
    Grant { on: true, addrs, hub: a.port != 0, cgnat }
}

/// One system's way of keeping the service on the local network and the
/// group's servers.
pub(crate) trait Limit {
    /// The installer set the limit up.
    fn present(&self) -> bool;
    /// What it lets the service reach now.
    fn granted(&self) -> Grant;
    /// Lets the service reach g.
    fn set(&self, g: &Grant) -> Result<()>;
    /// The grant g as this system knows it.
    fn fits(&self, g: Grant) -> Grant;
    /// Changing it restarts the service.
    fn restarts(&self) -> bool;
    /// 100.64.0.0/10 is the local network to the service.
    fn home_cgnat(&self) -> bool {
        false
    }
}

/// This computer's limit and whether this process may change it.
pub(crate) struct Net {
    pub limit: Option<Box<dyn Limit>>,
    pub elevated: bool,
    pub resolve: Box<Resolve>,
}

impl Net {
    /// The limit of this system, if it has one.
    pub fn system() -> Net {
        let limit: Option<Box<dyn Limit>> = if cfg!(windows) {
            Some(Box::new(Windows { powershell: Box::new(crate::hubport::powershell) }))
        } else if cfg!(target_os = "linux") {
            Some(Box::new(Systemd::system()))
        } else {
            None
        };
        Net { limit, elevated: crate::sys::is_root(), resolve: Box::new(resolve) }
    }

    /// Whether this computer's service is confined by its installer.
    pub fn confined(&self) -> bool {
        self.limit.as_ref().is_some_and(|l| l.present())
    }

    /// Whether the service counts 100.64.0.0/10 as the local network.
    pub fn home_cgnat(&self) -> bool {
        self.limit.as_ref().is_some_and(|l| l.home_cgnat())
    }

    /// The grant the service's state asks for, on this system.
    pub fn grant_for(&self, a: Option<&Away>) -> Grant {
        let g = grant_for(a, self.home_cgnat(), &*self.resolve);
        self.limit.as_ref().map_or(g.clone(), |l| l.fits(g))
    }

    /// What the system lets the service reach now; without a limit,
    /// whatever the service asks for.
    pub fn granted(&self, want: &Grant) -> Grant {
        match &self.limit {
            Some(l) if l.present() => l.granted(),
            _ => want.clone(),
        }
    }

    /// Fails before anything changes when this command will have to change
    /// the limit but may not.
    pub fn check(&self) -> Result<()> {
        if !self.confined() || self.elevated { Ok(()) } else { Err(Error::msg(NEED_ROOT)) }
    }

    /// Lets the service reach g, and reports whether that changed and
    /// whether the service restarted for it.
    pub fn set(&self, g: &Grant) -> Result<(bool, bool)> {
        let Some(l) = self.limit.as_ref().filter(|l| l.present()) else { return Ok((false, false)) };
        if l.granted().same(g) {
            return Ok((false, false));
        }
        if !self.elevated {
            return Err(Error::msg(NEED_ROOT));
        }
        l.set(g)?;
        Ok((true, l.restarts()))
    }
}

/// Runs systemctl with its arguments.
pub(crate) type Systemctl = dyn Fn(&[&str]) -> Result<()>;

/// Runs a PowerShell script and returns its output.
pub(crate) type PowerShell = dyn Fn(&str) -> Result<String>;

/// Linux: a systemd drop-in that adds the group's servers to the unit's
/// IPAddressAllow, and a restart, since systemd applies it when the
/// service starts.
pub(crate) struct Systemd {
    pub unit: PathBuf,
    pub drop_in: PathBuf,
    pub systemctl: Box<Systemctl>,
}

impl Systemd {
    fn system() -> Systemd {
        Systemd {
            unit: "/etc/systemd/system/cbb.service".into(),
            drop_in: "/etc/systemd/system/cbb.service.d/away.conf".into(),
            systemctl: Box::new(|args| run("systemctl", args)),
        }
    }
}

/// Runs a program and fails with its output.
fn run(name: &str, args: &[&str]) -> Result<()> {
    let out = std::process::Command::new(name)
        .args(args)
        .output()
        .map_err(|e| Error::msg(format!("{name} {}: {e}", args.join(" "))))?;
    if out.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).trim().to_string();
    Err(Error::msg(format!("{name} {}: {}: {text}", args.join(" "), out.status)))
}

/// The drop-in for g.
pub(crate) fn drop_in_text(g: &Grant) -> String {
    let mut b = String::from(
        "# Written by cbb global; cbb global off removes it, and cbb global allow
# writes it again when the group's hubs change. With sync over the internet
# on, the service may reach the group's hubs beyond the local network, and
# nothing else.
",
    );
    if g.hub {
        b += "# This device is a hub, which answers its group wherever that is. systemd
# cannot allow one port only, so the service's own limit keeps it from
# connecting to anything but the group's hubs.
[Service]
IPAddressAllow=any
";
        return b;
    }
    b += "[Service]\n";
    if !g.addrs.is_empty() {
        let list: Vec<String> = g.addrs.iter().map(ToString::to_string).collect();
        b += &format!("IPAddressAllow={}\n", list.join(" "));
    }
    b
}

/// Reads a grant back from the drop-in.
pub(crate) fn parse_drop_in(text: &str) -> Grant {
    let mut g = Grant { on: true, ..Default::default() };
    for v in text.lines().filter_map(|l| l.trim().strip_prefix("IPAddressAllow=")) {
        g.hub |= v == "any";
        g.addrs.extend(v.split_whitespace().filter_map(|f| f.parse::<IpAddr>().ok()));
    }
    g
}

impl Limit for Systemd {
    fn present(&self) -> bool {
        self.unit.exists()
    }

    fn granted(&self) -> Grant {
        std::fs::read_to_string(&self.drop_in).map(|t| parse_drop_in(&t)).unwrap_or_default()
    }

    fn set(&self, g: &Grant) -> Result<()> {
        let fail = |e: std::io::Error| Error::msg(format!("{}: {e}", self.drop_in.display()));
        if g.on {
            if let Some(dir) = self.drop_in.parent() {
                std::fs::create_dir_all(dir).map_err(fail)?;
            }
            // Whole or not at all: systemd never reads half a drop-in.
            crate::files::write_atomic(&self.drop_in, drop_in_text(g).as_bytes(), 0o644)
                .map_err(|e| Error::msg(format!("{}: {e}", self.drop_in.display())))?;
        } else if let Err(e) = std::fs::remove_file(&self.drop_in)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return Err(fail(e));
        }
        (self.systemctl)(&["daemon-reload"])?;
        (self.systemctl)(&["restart", "cbb.service"])
    }

    /// A hub may reach every address.
    fn fits(&self, g: Grant) -> Grant {
        if g.hub { Grant { addrs: Vec::new(), ..g } } else { g }
    }

    fn restarts(&self) -> bool {
        true
    }
}

/// The installer's outbound rule on Windows.
pub(crate) const FIREWALL_RULE: &str = "cbb-home-only";
const SERVICE_KEY: &str = r"HKLM:\SYSTEM\CurrentControlSet\Services\cbb";

/// Every address over the internet, as the installer's rule lists
/// it: all but loopback, private IPv4, link-local, multicast and broadcast,
/// and unique-local, link-local and multicast IPv6.
pub(crate) const OUTSIDE: [(&str, &str); 9] = [
    ("0.0.0.0", "9.255.255.255"),
    ("11.0.0.0", "126.255.255.255"),
    ("128.0.0.0", "169.253.255.255"),
    ("169.255.0.0", "172.15.255.255"),
    ("172.32.0.0", "192.167.255.255"),
    ("192.169.0.0", "223.255.255.255"),
    ("::2", "fbff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"),
    ("fe00::", "fe7f:ffff:ffff:ffff:ffff:ffff:ffff:ffff"),
    ("fec0::", "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"),
];

/// The address after or before a, in its own family.
fn step(a: IpAddr, up: bool) -> IpAddr {
    match a {
        IpAddr::V4(v) => {
            let n = u32::from(v);
            IpAddr::V4((if up { n.wrapping_add(1) } else { n.wrapping_sub(1) }).into())
        }
        IpAddr::V6(v) => {
            let n = u128::from(v);
            IpAddr::V6((if up { n.wrapping_add(1) } else { n.wrapping_sub(1) }).into())
        }
    }
}

/// The ranges of OUTSIDE without the addresses allowed, and with cgnat
/// without 100.64.0.0/10.
pub(crate) fn blocked(allowed: &[IpAddr], cgnat: bool) -> Vec<String> {
    let ip = |s: &str| s.parse::<IpAddr>().expect("a fixed address");
    let mut spans: Vec<(IpAddr, IpAddr)> = OUTSIDE.iter().map(|(lo, hi)| (ip(lo), ip(hi))).collect();
    let mut holes: Vec<(IpAddr, IpAddr)> = allowed.iter().map(|a| (a.to_canonical(), a.to_canonical())).collect();
    if cgnat {
        holes.push((ip("100.64.0.0"), ip("100.127.255.255")));
    }
    for (hlo, hhi) in holes {
        // Addresses of the two families never overlap: IpAddr orders every
        // IPv4 address before every IPv6 one.
        if let Some(i) = spans.iter().position(|&(lo, hi)| !(hhi < lo || hi < hlo)) {
            let (lo, hi) = spans[i];
            let mut parts = Vec::new();
            if lo < hlo {
                parts.push((lo, step(hlo, false)));
            }
            if hhi < hi {
                parts.push((step(hhi, true), hi));
            }
            spans.splice(i..=i, parts);
        }
    }
    spans.iter().map(|(lo, hi)| if lo == hi { lo.to_string() } else { format!("{lo}-{hi}") }).collect()
}

/// The script that writes the rules for g and keeps g in the service's
/// key.
pub(crate) fn windows_script(g: &Grant) -> String {
    let quote = |ss: &[String]| {
        let q: Vec<String> = ss.iter().map(|s| format!("'{s}'")).collect();
        format!("@({})", q.join(", "))
    };
    let block = quote(&blocked(&g.addrs, g.cgnat));
    let mut b = String::from("$ErrorActionPreference = 'Stop'\n");
    b += &format!("$prog = (Get-NetFirewallRule -Name '{FIREWALL_RULE}' | Get-NetFirewallApplicationFilter).Program\n");
    b += "Get-NetFirewallRule -Group 'cbb' | Where-Object { [string]$_.Direction -eq 'Outbound' } | Remove-NetFirewallRule\n";
    let common = "-Group 'cbb' -Direction Outbound -Action Block -Program $prog -Service 'cbb' -Profile Any";
    // PowerShell doubles a quote inside single quotes.
    let desc = "The CBB service reaches only the local network and its group''s hubs; cbb global changes this rule.";
    b += &format!(
        "New-NetFirewallRule -Name '{FIREWALL_RULE}' -DisplayName 'CBB: only the local network' {common} -RemoteAddress {block} -Description '{desc}' | Out-Null\n"
    );
    if g.on {
        let mut v = std::iter::once("on".to_string())
            .chain(g.addrs.iter().map(ToString::to_string))
            .collect::<Vec<_>>()
            .join(" ");
        if g.cgnat {
            v += " cgnat";
        }
        b += &format!(
            "New-ItemProperty -Path '{SERVICE_KEY}' -Name AwayAllow -PropertyType String -Value '{v}' -Force | Out-Null\n"
        );
    } else {
        b += &format!("Remove-ItemProperty -Path '{SERVICE_KEY}' -Name AwayAllow -ErrorAction SilentlyContinue\n");
    }
    b
}

/// Reads a grant back from the service's key.
pub(crate) fn parse_away_allow(v: &str) -> Grant {
    let mut f = v.split_whitespace();
    if f.next() != Some("on") {
        return Grant::default();
    }
    let mut g = Grant { on: true, ..Default::default() };
    for s in f {
        if s == "cgnat" {
            g.cgnat = true;
        } else if let Ok(a) = s.parse::<IpAddr>() {
            g.addrs.push(a);
        }
    }
    g
}

/// Windows: an outbound rule of Windows Firewall blocks the service from
/// every address over the internet but the group's hubs. The answers of a
/// hub need no rule: the firewall lets out what belongs to a connection that
/// it let in. A change applies at once, so nothing restarts. What the rule
/// allows is kept beside it in the service's registry key (AwayAllow), so a
/// reinstall keeps it.
pub(crate) struct Windows {
    pub powershell: Box<PowerShell>,
}

impl Limit for Windows {
    fn present(&self) -> bool {
        // A failed lookup counts as a limit, so that a change asks for an
        // administrator rather than doing nothing.
        (self.powershell)(&format!(
            "if (Get-NetFirewallRule -Name '{FIREWALL_RULE}' -ErrorAction SilentlyContinue) {{ 'yes' }} else {{ 'no' }}"
        ))
        .map_or(true, |out| out == "yes")
    }

    fn granted(&self) -> Grant {
        (self.powershell)(&format!(
            "[string](Get-ItemProperty -Path '{SERVICE_KEY}' -Name AwayAllow -ErrorAction SilentlyContinue).AwayAllow"
        ))
        .map(|v| parse_away_allow(&v))
        .unwrap_or_default()
    }

    fn set(&self, g: &Grant) -> Result<()> {
        // Off too, the rule leaves 100.64.0.0/10 to the local network when
        // the service counts it as home.
        let g = Grant { cgnat: self.home_cgnat(), ..g.clone() };
        (self.powershell)(&windows_script(&g)).map(|_| ())
    }

    /// A hub needs nothing more.
    fn fits(&self, g: Grant) -> Grant {
        Grant { hub: false, ..g }
    }

    fn restarts(&self) -> bool {
        false
    }

    /// As install.ps1 -HomeCgnat on keeps it in the service's environment.
    fn home_cgnat(&self) -> bool {
        (self.powershell)(&format!(
            "if ((Get-ItemProperty -Path '{SERVICE_KEY}' -Name Environment -ErrorAction SilentlyContinue).Environment -contains 'CBB_HOME_CGNAT=1') {{ 'yes' }} else {{ 'no' }}"
        ))
        .is_ok_and(|out| out == "yes")
    }
}

/// What status says of the system's limit beside sync over the internet: what
/// it still allows with sync over the internet off, or that it does not fit
/// the group's hubs.
pub(crate) fn limit_note(net: &Net, a: Option<&Away>) -> String {
    if !net.confined() {
        return String::new();
    }
    let want = net.grant_for(a);
    let have = net.granted(&want);
    if have.same(&want) {
        return String::new();
    }
    let hint = crate::l10n::translate(ALLOW_HINT);
    let mut said = if want.on {
        tr!("This computer lets the service reach {}, but it needs {}: {}.", have.text(), want.text(), hint)
    } else {
        tr!("This computer still lets the service reach {}: {}.", have.text(), hint)
    };
    said.push('\n');
    said
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn hub_addr() -> IpAddr {
        ip("203.0.113.7")
    }

    fn other_addr() -> IpAddr {
        ip("198.51.100.9")
    }

    /// A network where hub.example has two addresses, and no other name one.
    fn names(host: &str) -> std::io::Result<Vec<IpAddr>> {
        match host {
            "hub.example" => Ok(vec![hub_addr(), ip("::ffff:198.51.100.9")]),
            _ => resolve(host),
        }
    }

    fn away(servers: &[&str], port: u16) -> Away {
        Away { on: true, servers: servers.iter().map(ToString::to_string).collect(), port, ..Default::default() }
    }

    #[test]
    fn grant_from_status() {
        assert!(!grant_for(None, false, &names).on);
        assert!(!grant_for(Some(&Away { on: false, ..away(&["203.0.113.7"], 9000) }), false, &names).on);
        let want = Grant { on: true, addrs: vec![other_addr(), hub_addr()], ..Default::default() };
        for servers in [&["hub.example"][..], &["203.0.113.7", "198.51.100.9", "203.0.113.7"], &["hub.example", "a b"]]
        {
            assert_eq!(grant_for(Some(&away(servers, 0)), false, &names), want, "{servers:?}");
        }
        let hub = grant_for(Some(&away(&["hub.example"], 9000)), true, &names);
        assert_eq!(hub, Grant { hub: true, cgnat: true, ..want });
    }

    fn net_of(limit: impl Limit + 'static, elevated: bool) -> Net {
        Net { limit: Some(Box::new(limit)), elevated, resolve: Box::new(names) }
    }

    /// A unit in a temporary folder, its systemctl calls recorded.
    fn fake_unit(root: bool) -> (Net, PathBuf, Rc<RefCell<Vec<String>>>) {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("cbb-awaynet-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cbb.service"), "[Service]\n").unwrap();
        let calls = Rc::new(RefCell::new(Vec::new()));
        let c = calls.clone();
        let drop_in = dir.join("cbb.service.d").join("away.conf");
        let limit = Systemd {
            unit: dir.join("cbb.service"),
            drop_in: drop_in.clone(),
            systemctl: Box::new(move |args| {
                c.borrow_mut().push(args.join(" "));
                Ok(())
            }),
        };
        (net_of(limit, root), drop_in, calls)
    }

    #[test]
    fn systemd_drop_in() {
        let (net, drop_in, calls) = fake_unit(true);
        net.check().unwrap();
        let client = Grant { on: true, addrs: vec![other_addr(), hub_addr()], ..Default::default() };
        assert_eq!(net.set(&client).unwrap(), (true, true));
        let text = std::fs::read_to_string(&drop_in).unwrap();
        assert!(text.contains("\nIPAddressAllow=198.51.100.9 203.0.113.7\n"), "{text}");
        assert_eq!(*calls.borrow(), ["daemon-reload", "restart cbb.service"]);
        assert!(net.granted(&Grant::default()).same(&client));
        assert_eq!(net.set(&client).unwrap(), (false, false));
        // Before the group has a hub: on, and nothing beyond the local network.
        net.set(&Grant { on: true, ..Default::default() }).unwrap();
        assert!(!std::fs::read_to_string(&drop_in).unwrap().contains("IPAddressAllow"));
        // A hub: systemd cannot allow one port only.
        let hub = net.grant_for(Some(&away(&["hub.example"], 9000)));
        net.set(&hub).unwrap();
        assert!(std::fs::read_to_string(&drop_in).unwrap().contains("\nIPAddressAllow=any\n"));
        let back = net.granted(&Grant::default());
        assert!(back.on && back.same(&hub));
        assert_eq!(net.set(&hub).unwrap(), (false, false));
        assert_eq!(net.set(&Grant::default()).unwrap(), (true, true));
        assert!(!drop_in.exists());
        // A drop-in that is not this grant's is replaced.
        std::fs::write(&drop_in, "[Service]\nIPAddressAllow=any\n").unwrap();
        assert!(net.set(&client).unwrap().0);
        assert!(net.granted(&Grant::default()).same(&client));
        net.set(&Grant::default()).unwrap();
        assert_eq!(calls.borrow().len(), 12);
        let _ = std::fs::remove_dir_all(drop_in.parent().unwrap().parent().unwrap());
    }

    /// A drop-in write cut at every step leaves the drop-in before it.
    #[test]
    fn a_drop_in_cut_short_is_the_one_before() {
        use cbb_engine::whole::faults::{self, How};
        let (net, drop_in, _) = fake_unit(true);
        let client = Grant { on: true, addrs: vec![other_addr(), hub_addr()], ..Default::default() };
        net.set(&client).unwrap();
        let before = std::fs::read_to_string(&drop_in).unwrap();
        let other = Grant { on: true, ..Default::default() };
        for step in 0..drop_in_text(&other).len() + 3 {
            for how in [How::Dies, How::Fails] {
                faults::at(step, how);
                assert!(net.set(&other).is_err(), "step {step}");
                assert_eq!(std::fs::read_to_string(&drop_in).unwrap(), before, "step {step} ({how:?})");
            }
        }
        net.set(&other).unwrap();
        assert!(!std::fs::read_to_string(&drop_in).unwrap().contains("IPAddressAllow"));
        let _ = std::fs::remove_dir_all(drop_in.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn systemd_needs_root() {
        let (net, drop_in, calls) = fake_unit(false);
        assert_eq!(net.check().unwrap_err().message(), NEED_ROOT);
        assert_eq!(net.set(&Grant::default()).unwrap(), (false, false));
        assert_eq!(net.set(&Grant { on: true, ..Default::default() }).unwrap_err().message(), NEED_ROOT);
        assert!(!drop_in.exists() && calls.borrow().is_empty());
        // Without the installer's unit, nothing is confined.
        let missing = Systemd {
            unit: drop_in.with_file_name("missing.service"),
            drop_in: drop_in.clone(),
            systemctl: Box::new(|_| panic!("no systemctl")),
        };
        let net = net_of(missing, false);
        net.check().unwrap();
        assert_eq!(net.set(&Grant { on: true, ..Default::default() }).unwrap(), (false, false));
        let none = Net { limit: None, elevated: false, resolve: Box::new(names) };
        assert!(!none.confined() && none.check().is_ok() && none.granted(&Grant { on: true, ..Default::default() }).on);
        let _ = std::fs::remove_dir_all(drop_in.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn blocked_ranges() {
        let got = blocked(&[], false);
        assert_eq!(got.len(), OUTSIDE.len());
        assert_eq!(got[0], "0.0.0.0-9.255.255.255");
        let got = blocked(&[hub_addr(), ip("2001:db8::1"), ip("11.0.0.0")], false);
        for want in [
            "192.169.0.0-203.0.113.6",
            "203.0.113.8-223.255.255.255",
            "::2-2001:db8::",
            "2001:db8::2-fbff:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
            "11.0.0.1-126.255.255.255",
        ] {
            assert!(got.iter().any(|r| r == want), "blocked lacks {want}: {got:?}");
        }
        assert_eq!(got.len(), OUTSIDE.len() + 2, "{got:?}");
        // CBB_HOME_CGNAT=1: 100.64.0.0/10 is home, its neighbours are not.
        let got = blocked(&[hub_addr()], true);
        for want in ["11.0.0.0-100.63.255.255", "100.128.0.0-126.255.255.255"] {
            assert!(got.iter().any(|r| r == want), "with cgnat, blocked lacks {want}: {got:?}");
        }
        assert_eq!(got.len(), OUTSIDE.len() + 2);
    }

    /// On Windows the firewall rules are the limit, and the service's key
    /// keeps what they allow.
    #[test]
    fn windows_rules() {
        #[derive(Default)]
        struct Fake {
            rule: String,
            kept: String,
            cgnat: bool,
            scripts: Vec<String>,
        }
        let fake = Rc::new(RefCell::new(Fake { rule: "no".into(), ..Default::default() }));
        let f = fake.clone();
        let ps = move |script: &str| -> Result<String> {
            let mut f = f.borrow_mut();
            const KEPT: &str = "-Name AwayAllow -PropertyType String -Value '";
            if script.contains("New-NetFirewallRule") {
                f.scripts.push(script.to_string());
                f.kept = script
                    .find(KEPT)
                    .map(|i| script[i + KEPT.len()..].split('\'').next().unwrap().to_string())
                    .unwrap_or_default();
                return Ok(String::new());
            }
            if script.contains("CBB_HOME_CGNAT") {
                return Ok(if f.cgnat { "yes" } else { "no" }.into());
            }
            if f.rule == "error" {
                return Err(Error::msg("access denied"));
            }
            if script.contains("AwayAllow") {
                return Ok(f.kept.clone());
            }
            Ok(f.rule.clone())
        };
        let mut net = net_of(Windows { powershell: Box::new(ps) }, false);
        assert!(!net.confined() && net.check().is_ok());
        fake.borrow_mut().rule = "yes".into();
        assert!(net.check().is_err());
        fake.borrow_mut().rule = "error".into();
        assert!(net.check().is_err(), "a lookup that fails asks for an administrator");
        fake.borrow_mut().rule = "yes".into();
        net.elevated = true;
        let client = Grant { on: true, addrs: vec![other_addr(), hub_addr()], ..Default::default() };
        assert_eq!(net.set(&client).unwrap(), (true, false));
        assert!(net.granted(&Grant::default()).same(&client));
        let s = fake.borrow().scripts[0].clone();
        for line in s.lines() {
            assert_eq!(line.matches('\'').count() % 2, 0, "an unmatched quote in PowerShell: {line}");
        }
        assert!(s.contains("'203.0.113.8-223.255.255.255'") && !s.contains("-Protocol"));
        // A hub is let out no further than the others.
        let hub = net.grant_for(Some(&away(&["198.51.100.9"], 8765)));
        net.set(&hub).unwrap();
        assert!(net.granted(&Grant::default()).same(&hub) && !hub.hub);
        assert_eq!(net.set(&hub).unwrap(), (false, false));
        assert!(net.set(&Grant::default()).unwrap().0);
        assert!(!net.granted(&Grant::default()).on);
        let s = fake.borrow().scripts[2].clone();
        assert!(s.contains("Remove-ItemProperty") && s.contains("'0.0.0.0-9.255.255.255'"));
        // CBB_HOME_CGNAT=1 in the service's environment: the rule leaves
        // 100.64.0.0/10 to it, AwayAllow says so, and a grant without it
        // differs, so cbb global allow writes the rule again.
        fake.borrow_mut().cgnat = true;
        let cg = net.grant_for(Some(&away(&["hub.example"], 0)));
        assert!(cg.cgnat && !cg.same(&client));
        net.set(&cg).unwrap();
        assert!(net.granted(&Grant::default()).same(&cg) && fake.borrow().kept.ends_with(" cgnat"));
        let s = fake.borrow().scripts[3].clone();
        assert!(s.contains("'100.128.0.0-126.255.255.255'") && !s.contains("'11.0.0.0-126.255.255.255'"));
        net.set(&Grant::default()).unwrap();
        assert!(fake.borrow().scripts[4].contains("'11.0.0.0-100.63.255.255'"));
    }

    #[test]
    fn grant_text() {
        assert_eq!(Grant::default().text(), "the local network only");
        let on = Grant { on: true, ..Default::default() };
        assert_eq!(on.text(), "the local network only, as the group has no hub yet");
        let hub = Grant { hub: true, ..on.clone() };
        assert_eq!(hub.text(), "the local network and, as a hub, the group's devices on the internet");
        let g = Grant { addrs: vec![other_addr(), hub_addr()], ..on };
        assert_eq!(g.text(), "the local network and 198.51.100.9, 203.0.113.7");
    }

    /// What status says beside sync over the internet on a confined computer
    /// (docs/reference/cli.md, "cbb global allow"): with it off, what the
    /// limit still allows; with it on, nothing while the limit fits the
    /// group's hubs, and that it no longer does when they moved.
    #[test]
    fn the_status_says_when_the_limit_does_not_fit() {
        struct Fixed(bool, Grant);
        impl Limit for Fixed {
            fn present(&self) -> bool {
                self.0
            }
            fn granted(&self) -> Grant {
                self.1.clone()
            }
            fn set(&self, _: &Grant) -> Result<()> {
                unreachable!("status changes nothing")
            }
            fn fits(&self, g: Grant) -> Grant {
                g
            }
            fn restarts(&self) -> bool {
                false
            }
        }
        let net = |present, g: Grant| net_of(Fixed(present, g), false);
        let allowed = Grant { on: true, addrs: vec![other_addr()], ..Default::default() };
        let now = away(&["198.51.100.9"], 0);

        assert_eq!(limit_note(&Net { limit: None, elevated: false, resolve: Box::new(names) }, None), "");
        assert_eq!(limit_note(&net(false, allowed.clone()), Some(&now)), "", "no unit: nothing is confined");
        assert_eq!(limit_note(&net(true, Grant::default()), None), "");
        assert_eq!(
            limit_note(&net(true, allowed.clone()), None),
            format!("This computer still lets the service reach the local network and 198.51.100.9: {ALLOW_HINT}.\n")
        );
        assert_eq!(limit_note(&net(true, allowed.clone()), Some(&now)), "");
        let moved = away(&["203.0.113.7"], 0);
        assert_eq!(
            limit_note(&net(true, allowed), Some(&moved)),
            format!(
                "This computer lets the service reach the local network and 198.51.100.9, but it needs the local network and 203.0.113.7: {ALLOW_HINT}.\n"
            )
        );
    }
}
