// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The hub's port in the firewall. A hub takes its group on a TCP port from
//! the internet, which a firewall on the local network drops. The installers
//! open only the ports the local network needs, so cbb global lists that one
//! rule and asks before it opens it, as the installers ask for theirs: it
//! faces the internet, so it is asked for on its own. The port stays open
//! while this computer is a hub, and cbb closes it when that ends (another
//! port, cbb global off). The rule cbb opened is remembered by the system's
//! way (Linux: /etc/cbb/firewall.hub through firewall.sh; Windows: the rule
//! cbb-hub); the Mac's application firewall allows a listed program on every
//! port already.

use std::io::Write;

use crate::control::Away;
use crate::error::{Error, Result};

/// Runs a PowerShell script and returns its output, trimmed.
pub(crate) fn powershell(script: &str) -> Result<String> {
    let out = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .map_err(|e| Error::msg(cbb_core::en!("powershell: {}", e)))?;
    let text = String::from_utf8_lossy(&[out.stdout.as_slice(), out.stderr.as_slice()].concat()).trim().to_string();
    if !out.status.success() {
        return Err(Error::msg(cbb_core::en!("powershell: {}: {}", out.status, text)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// One system's firewall, for the hub's port.
pub(crate) trait Firewall {
    /// The firewall, for the messages.
    fn name(&self) -> &'static str;
    /// A firewall filters incoming packets here.
    fn active(&self) -> bool;
    /// The port cbb opened, or 0.
    fn opened(&self) -> i64;
    /// Opens it.
    fn open(&self, port: i64) -> Result<()>;
    /// Closes what cbb opened.
    fn close(&self) -> Result<()>;
    /// What opens it by hand.
    fn commands(&self, port: i64) -> Vec<String>;
}

/// The installer's firewall.sh: under /usr/local/share, /usr/share on
/// OpenWrt, which has no /usr/local, or /opt on SteamOS.
fn firewall_script() -> &'static str {
    if crate::openwrt() {
        return "/usr/share/cbb/firewall.sh";
    }
    let exe = std::env::current_exe().ok().and_then(|e| std::fs::canonicalize(e).ok());
    if exe.is_some_and(|e| e == std::path::Path::new("/opt/cbb/bin/cbb")) {
        return "/opt/cbb/share/firewall.sh";
    }
    "/usr/local/share/cbb/firewall.sh"
}

/// Linux and FreeBSD: the installer's firewall.sh.
struct Script;

impl Script {
    fn run(&self, args: &[&str]) -> Result<String> {
        let out = std::process::Command::new("sh")
            .arg(firewall_script())
            .args(args)
            .stderr(std::process::Stdio::null())
            .output()
            .map_err(|e| Error::msg(cbb_core::en!("firewall.sh: {}", e)))?;
        if !out.status.success() {
            return Err(Error::msg(cbb_core::en!("firewall.sh {}: {}", args.join(" "), out.status)));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
}

impl Firewall for Script {
    fn name(&self) -> &'static str {
        tr!("the firewall")
    }

    fn active(&self) -> bool {
        self.run(&["kind"]).is_ok_and(|k| k != "none")
    }

    fn opened(&self) -> i64 {
        self.run(&["hub-port"]).ok().and_then(|p| p.parse().ok()).unwrap_or(0)
    }

    fn open(&self, port: i64) -> Result<()> {
        self.run(&["hub-open", &port.to_string()]).map(|_| ())
    }

    fn close(&self) -> Result<()> {
        self.run(&["hub-close"]).map(|_| ())
    }

    fn commands(&self, port: i64) -> Vec<String> {
        match self.run(&["hub-commands", &port.to_string()]) {
            Ok(out) if !out.is_empty() => out.lines().map(String::from).collect(),
            _ => Vec::new(),
        }
    }
}

/// The rule cbb opens on Windows.
const HUB_RULE: &str = "cbb-hub";

fn windows_rule(port: i64) -> String {
    format!(
        "New-NetFirewallRule -Name '{}' -Group 'cbb' -DisplayName 'CBB hub (TCP {})' -Direction Inbound -Action Allow -Protocol TCP -LocalPort {} -Program \"$env:ProgramFiles\\cbb\\cbb.exe\" -Profile Any",
        HUB_RULE, port, port
    )
}

/// Windows Firewall, always on.
struct WindowsFirewall;

impl Firewall for WindowsFirewall {
    fn name(&self) -> &'static str {
        tr!("Windows Firewall")
    }

    fn active(&self) -> bool {
        true
    }

    fn opened(&self) -> i64 {
        powershell(&format!("[string](Get-NetFirewallRule -Name '{}' -ErrorAction SilentlyContinue | Get-NetFirewallPortFilter).LocalPort", HUB_RULE))
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(0)
    }

    fn open(&self, port: i64) -> Result<()> {
        let script = format!(
            "$ErrorActionPreference = 'Stop'\nRemove-NetFirewallRule -Name '{}' -ErrorAction SilentlyContinue\n{} -Description 'The group''s devices that connect over the internet reach the CBB hub here.' | Out-Null\n",
            HUB_RULE,
            windows_rule(port)
        );
        powershell(&script).map(|_| ())
    }

    fn close(&self) -> Result<()> {
        powershell(&format!("Remove-NetFirewallRule -Name '{}' -ErrorAction SilentlyContinue", HUB_RULE)).map(|_| ())
    }

    fn commands(&self, port: i64) -> Vec<String> {
        vec![format!("  {}", windows_rule(port))]
    }
}

/// This system's firewall for the hub's port, if cbb handles one.
pub(crate) fn system() -> Option<Box<dyn Firewall>> {
    if cfg!(windows) {
        Some(Box::new(WindowsFirewall))
    } else if cfg!(any(target_os = "linux", target_os = "freebsd")) {
        Some(Box::new(Script))
    } else {
        None
    }
}

/// Whether cbb adds the rule: it asks, or -firewall answered.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    #[default]
    Ask,
    Yes,
    No,
}

impl Mode {
    pub fn read(v: &str) -> Option<Mode> {
        match v {
            "ask" => Some(Mode::Ask),
            "yes" => Some(Mode::Yes),
            "no" => Some(Mode::No),
            _ => None,
        }
    }
}

/// Who may change the firewall.
#[cfg(not(windows))]
fn admin_name() -> &'static str {
    tr!("root (sudo)")
}
#[cfg(windows)]
fn admin_name() -> &'static str {
    tr!("an administrator")
}

/// What closes the hub's port that cbb opened.
#[cfg(not(windows))]
fn close_hint() -> String {
    tr!("run sudo sh {} hub-close", firewall_script())
}
#[cfg(windows)]
fn close_hint() -> String {
    tr!("run Remove-NetFirewallRule -Name cbb-hub in a PowerShell opened as administrator").into()
}

/// The port on which this computer takes its group as a hub, or 0.
fn hub_port_for(a: Option<&Away>) -> i64 {
    a.filter(|a| a.on).map_or(0, |a| a.port.into())
}

/// Opens the hub's port in the firewall or closes it, as the state a says;
/// `ask` reads the person's answer.
pub(crate) fn sync(
    fw: &dyn Firewall,
    elevated: bool,
    a: Option<&Away>,
    mode: Mode,
    out: &mut dyn Write,
    ask: &mut dyn FnMut() -> Option<String>,
) {
    let (want, have) = (hub_port_for(a), fw.opened());
    if want == have {
        return;
    }
    if have != 0 {
        if !elevated {
            let _ = writeln!(
                out,
                "{}",
                tr!(
                    "The firewall still lets the internet reach TCP port {}, which this device no longer needs; {}, or run cbb global again as {}.",
                    have,
                    close_hint(),
                    admin_name()
                )
            );
        } else if let Err(e) = fw.close() {
            let _ = writeln!(
                out,
                "{}",
                tr!("Closing TCP port {} in {} failed: {}", have, fw.name(), crate::l10n::translate(e.message()))
            );
        }
    }
    if want == 0 || !fw.active() {
        return;
    }
    let _ = writeln!(
        out,
        "{}",
        tr!("Firewall: the hub's clients reach this device from the internet. CBB requires this rule:")
    );
    let _ = writeln!(
        out,
        "{}",
        tr!(
            "  1. Allow incoming TCP {} from any address. Purpose: the mailboxes of the group's devices, which only they open.",
            want
        )
    );
    let mut yes = mode == Mode::Yes;
    let mut how = " (-firewall yes)";
    if mode == Mode::Ask {
        how = "";
        if !elevated {
            let _ = writeln!(out, "{}", tr!("Only {} can add it.", admin_name()));
        } else {
            let _ = write!(
                out,
                "{}",
                tr!(
                    "With Yes, CBB adds it now and removes it when this device stops being the hub.\nAdd this rule now? [y/N] "
                )
            );
            let _ = out.flush();
            match ask() {
                Some(line) => yes = matches!(line.trim().to_lowercase().as_str(), "y" | "yes"),
                None => {
                    let _ = writeln!(out, "{}", tr!("\nNo answer; taken as No."));
                }
            }
        }
    }
    if yes && elevated && fw.open(want).is_ok() {
        let _ = writeln!(out, "{}", tr!("Added the rule above{}.", how));
        let _ = writeln!(out, "{}", tr!("A router in front of this device must forward TCP {} to it as well.", want));
        return;
    }
    let _ = writeln!(
        out,
        "{}",
        tr!("No firewall rule was added. The hub's clients reach it only while the firewall allows the rule above.")
    );
    let cmds = fw.commands(want);
    if !cmds.is_empty() {
        let _ = writeln!(out, "{}", tr!("To add it by hand, run:"));
        for c in cmds {
            let _ = writeln!(out, "{c}");
        }
    }
    let _ = writeln!(out, "{}", tr!("To let CBB add it, run cbb global hub with -firewall yes as {}.", admin_name()));
    let _ = writeln!(out, "{}", tr!("A router in front of this device must forward TCP {} to it as well.", want));
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[derive(Default)]
    struct Fake {
        opened: RefCell<i64>,
        fail: bool,
    }

    impl Firewall for Fake {
        fn name(&self) -> &'static str {
            "the firewall"
        }
        fn active(&self) -> bool {
            true
        }
        fn opened(&self) -> i64 {
            *self.opened.borrow()
        }
        fn open(&self, port: i64) -> Result<()> {
            if self.fail {
                return Err(Error::msg("denied"));
            }
            *self.opened.borrow_mut() = port;
            Ok(())
        }
        fn close(&self) -> Result<()> {
            *self.opened.borrow_mut() = 0;
            Ok(())
        }
        fn commands(&self, port: i64) -> Vec<String> {
            vec![format!("  open {port}")]
        }
    }

    fn hub(port: u16) -> Away {
        Away { on: true, port, ..Default::default() }
    }

    #[test]
    fn opens_asks_and_closes() {
        let fw = Fake::default();
        let mut out = Vec::new();
        sync(&fw, true, Some(&hub(9000)), Mode::Ask, &mut out, &mut || Some("y\n".into()));
        let text = String::from_utf8(out).unwrap();
        assert_eq!(fw.opened(), 9000, "{text}");
        assert!(text.contains("Add this rule now? [y/N] ") && text.contains("Added the rule above.\n"), "{text}");
        // The same port again: nothing to do.
        let mut out = Vec::new();
        sync(&fw, true, Some(&hub(9000)), Mode::Ask, &mut out, &mut || panic!("asked again"));
        assert!(out.is_empty());
        // Sync over the internet off: the port closes.
        let mut out = Vec::new();
        sync(&fw, true, Some(&Away { on: false, ..hub(9000) }), Mode::Ask, &mut out, &mut || None);
        assert_eq!(fw.opened(), 0);
        // No: the commands to add it by hand.
        let mut out = Vec::new();
        sync(&fw, true, Some(&hub(8764)), Mode::Ask, &mut out, &mut || Some("n\n".into()));
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("No firewall rule was added.") && text.contains("  open 8764\n"), "{text}");
        // -firewall yes without root: nothing added, and who may.
        let mut out = Vec::new();
        sync(&fw, false, Some(&hub(8764)), Mode::Yes, &mut out, &mut || panic!("asked"));
        let text = String::from_utf8(out).unwrap();
        assert!(fw.opened() == 0 && text.contains(&format!("as {}.", admin_name())), "{text}");
        // -firewall yes with root, but the firewall refuses.
        let fw = Fake { fail: true, ..Default::default() };
        let mut out = Vec::new();
        sync(&fw, true, Some(&hub(8764)), Mode::Yes, &mut out, &mut || panic!("asked"));
        assert!(String::from_utf8(out).unwrap().contains("No firewall rule was added."));
    }

    /// A port cbb opened that the device no longer needs: closed as root,
    /// named with what closes it otherwise, and a close that fails says so.
    /// A firewall that filters nothing gets no rule; asked without root, only
    /// who may add it is said; no answer is a No.
    #[test]
    fn a_port_no_longer_needed_and_who_may_open_one() {
        struct Fw {
            opened: RefCell<i64>,
            active: bool,
            close_fails: bool,
        }
        impl Firewall for Fw {
            fn name(&self) -> &'static str {
                "the firewall"
            }
            fn active(&self) -> bool {
                self.active
            }
            fn opened(&self) -> i64 {
                *self.opened.borrow()
            }
            fn open(&self, port: i64) -> Result<()> {
                *self.opened.borrow_mut() = port;
                Ok(())
            }
            fn close(&self) -> Result<()> {
                if self.close_fails {
                    return Err(Error::msg("denied"));
                }
                *self.opened.borrow_mut() = 0;
                Ok(())
            }
            fn commands(&self, _: i64) -> Vec<String> {
                Vec::new()
            }
        }
        let fw = |opened, active, close_fails| Fw { opened: RefCell::new(opened), active, close_fails };
        let run = |fw: &Fw, elevated, a: Option<&Away>, mode: Mode, answer: Option<&str>| {
            let mut out = Vec::new();
            let answer = answer.map(str::to_string);
            sync(fw, elevated, a, mode, &mut out, &mut || answer.clone());
            String::from_utf8(out).unwrap()
        };

        let f = fw(9000, true, false);
        let text = run(&f, false, None, Mode::Ask, None);
        assert_eq!(
            text,
            format!(
                "The firewall still lets the internet reach TCP port 9000, which this device no longer needs; {}, or run cbb global again as {}.\n",
                close_hint(),
                admin_name()
            )
        );
        assert_eq!(f.opened(), 9000, "only root closes it");
        assert_eq!(run(&f, true, None, Mode::Ask, None), "");
        assert_eq!(f.opened(), 0);
        let f = fw(9000, true, true);
        assert_eq!(run(&f, true, None, Mode::Ask, None), "Closing TCP port 9000 in the firewall failed: denied\n");

        // A firewall that filters nothing needs no rule.
        let f = fw(0, false, false);
        assert_eq!(run(&f, true, Some(&hub(9000)), Mode::Yes, None), "");
        assert_eq!(f.opened(), 0);

        let f = fw(0, true, false);
        let text = run(&f, false, Some(&hub(9000)), Mode::Ask, None);
        assert!(text.contains(&format!("Only {} can add it.\n", admin_name())), "{text}");
        assert!(!text.contains("Add this rule now?") && !text.contains("To add it by hand"), "{text}");
        let text = run(&f, true, Some(&hub(9000)), Mode::Ask, None);
        assert!(text.contains("\nNo answer; taken as No.\n") && text.contains("No firewall rule was added."), "{text}");
        assert_eq!(f.opened(), 0);
        let text = run(&f, true, Some(&hub(9000)), Mode::Yes, None);
        assert!(text.contains("Added the rule above (-firewall yes).\n"), "{text}");
        assert!(text.ends_with("A router in front of this device must forward TCP 9000 to it as well.\n"), "{text}");
        assert_eq!(f.opened(), 9000);
    }

    /// The system's firewalls as cbb drives them: on Linux and FreeBSD the
    /// installer's firewall.sh, which a device without it does not have,
    /// so nothing is open, nothing filters and nothing opens; on Windows
    /// Windows Firewall, always on, whose rule cbb-hub allows the TCP port to cbb.exe and is named the same when it is given by hand.
    #[test]
    fn the_systems_firewalls() {
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        {
            let fw = system().expect("a firewall on this system");
            assert_eq!(fw.name(), "the firewall");
            if !std::path::Path::new(firewall_script()).exists() {
                assert!(!fw.active());
                assert_eq!(fw.opened(), 0);
                assert!(fw.open(9000).is_err());
                assert!(fw.close().is_err());
                assert!(fw.commands(9000).is_empty());
            }
            assert!(close_hint().contains("hub-close"), "{}", close_hint());
        }
        let w = WindowsFirewall;
        assert_eq!(w.name(), "Windows Firewall");
        assert!(w.active());
        let cmds = w.commands(9000);
        assert_eq!(cmds.len(), 1);
        let c = &cmds[0];
        assert!(c.starts_with("  New-NetFirewallRule -Name 'cbb-hub' -Group 'cbb'"), "{c}");
        assert!(c.contains("-Direction Inbound -Action Allow -Protocol TCP -LocalPort 9000"), "{c}");
        assert!(c.contains("cbb\\cbb.exe"), "{c}");
        if !cfg!(windows) {
            // No PowerShell here: nothing is open, and nothing opens.
            assert_eq!(w.opened(), 0);
            assert!(w.open(9000).is_err());
            assert!(w.close().is_err());
        }
    }
}
