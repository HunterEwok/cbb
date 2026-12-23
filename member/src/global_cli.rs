// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb global: the group's way over the internet on this computer. Each
//! command sends the service one request; the service cannot change what the
//! system lets it reach, so the command does that after it: the limit of the
//! system (awaynet.rs) and the port of a hub in the firewall (hubport.rs).

use std::io::BufRead;
use std::time::{Duration, Instant};

use crate::awaynet::{Grant, Net};
use crate::cli::usage;
use crate::control::{Away, Header};
use crate::error::{Error, Result};
use crate::group_cli::{ask, confirm, header, status};
use crate::hubport::{self, Mode};
use crate::status_text::away_text;
use crate::{Global, flag};

/// How long a restarted service may take to answer again.
const BACK: Duration = Duration::from_secs(15);

/// What cbb global takes.
fn global_usage() -> &'static str {
    tr!("cbb global                     show sync over the internet
       cbb global on [-yes] [-firewall ask|yes|no]
                                      turn it on here; -firewall: whether to open the port
                                      of a hub in this computer's firewall
       cbb global off [-on DEVICE]    turn it off here, or on another device
       cbb global hub [-firewall ask|yes|no] [ADDRESS:PORT]
                                      make this computer a hub of the group, reached there
                                      or, without it, at this computer's public address
       cbb global hub -on DEVICE [-forward-only]
                                      make DEVICE a hub;
                                      -forward-only: it passes the copies on and reads none
       cbb global hub off [-on DEVICE] [-yes]
                                      stop being a hub, or make DEVICE stop
       cbb global hub allow [on|off]  show or set whether this computer may be a hub
       cbb global hubs DEVICE...      the group's main hubs, in the order they serve
       cbb global move DEVICE         make DEVICE the hub in this one's place
       cbb global relay ADDRESS:PORT|off
                                      meet the group's other devices at a relay, or at none
       cbb global allow               let this computer's service reach the group's hubs as
                                      they are now, where the system limits it")
}

/// What follows a verb of cbb global: the device of -on, the flags given,
/// and the other arguments.
struct Rest<'a> {
    device: String,
    firewall: Option<Mode>,
    flags: Vec<&'a str>,
    names: Vec<String>,
}

impl<'a> Rest<'a> {
    /// Reads args, whose flags without a value are among `flags`; -on takes
    /// one only where `on` says so, and -firewall with "firewall" there.
    fn parse(args: &'a [String], on: bool, flags: &[&str]) -> Result<Rest<'a>> {
        let mut r = Rest { device: String::new(), firewall: None, flags: Vec::new(), names: Vec::new() };
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match flag(a) {
                Some("on") if on => r.device = it.next().cloned().ok_or_else(|| usage(global_usage()))?,
                Some("firewall") if flags.contains(&"firewall") => {
                    let mode = it.next().and_then(|v| Mode::read(v));
                    r.firewall = Some(mode.ok_or_else(|| usage(global_usage()))?);
                }
                Some(f) if flags.contains(&f) => r.flags.push(f),
                Some(_) => return Err(usage(global_usage())),
                None => r.names.push(a.clone()),
            }
        }
        Ok(r)
    }

    fn has(&self, f: &str) -> bool {
        self.flags.contains(&f)
    }

    /// The usage unless as many other arguments follow as `n` says.
    fn exactly(self, n: usize) -> Result<Rest<'a>> {
        if self.names.len() == n { Ok(self) } else { Err(usage(global_usage())) }
    }
}

/// cbb global: sync over the internet.
pub(crate) fn global(g: &Global, args: &[String]) -> Result<()> {
    global_on(g, &Net::system(), args)
}

fn global_on(g: &Global, net: &Net, args: &[String]) -> Result<()> {
    let Some((verb, rest)) = args.split_first() else {
        let mut st = status(g)?;
        if st.group.is_empty() {
            return Err(Error::msg(tr!("this device is in no group")));
        }
        if st.away.is_none() {
            // A group that is stopped: the service says why.
            st.away = ask(g, header("away"))?.header.status.and_then(|s| s.away);
        }
        print!("{}{}", away_text(&st), crate::awaynet::limit_note(net, st.away.as_ref()));
        return Ok(());
    };
    let away = |name: &str| Header { name: name.into(), ..header("away") };
    let mut firewall = Mode::Ask;
    let h = match (verb.as_str(), rest.first().map(String::as_str)) {
        ("on", _) => {
            let r = Rest::parse(rest, false, &["yes", "firewall"])?.exactly(0)?;
            net.check()?;
            if !r.has("yes") {
                confirm(tr!("Sync over the internet lets this device reach the group from the internet, with the
clipboard encrypted end to end. Turn it on? [y/N] "))?;
            }
            firewall = r.firewall.unwrap_or_default();
            Header { consent: true, ..away("on") }
        }
        ("off", _) => Header { device: Rest::parse(rest, true, &[])?.exactly(0)?.device, ..away("off") },
        ("allow", None) => {
            // In no group, or with sync over the internet off, this takes back
            // what a limit allowed before; the installers run it for that.
            let grant = net.grant_for(status(g)?.away.as_ref());
            net.check()?;
            if !allow(g, net, &grant)? {
                println!("{}", tr!("This computer's service already has what it needs: {}.", grant.text()));
            }
            return Ok(());
        }
        ("hub", Some("allow")) => {
            let name = match &rest[1..] {
                [] => "",
                [v] if v == "on" || v == "off" => v,
                _ => return Err(usage(global_usage())),
            };
            Header { name: name.into(), ..header("hub_allow") }
        }
        ("hub", Some("off")) => {
            let r = Rest::parse(&rest[1..], true, &["yes"])?.exactly(0)?;
            Header { force: r.has("yes"), device: r.device, ..away("hub-off") }
        }
        ("hub", _) => {
            let r = Rest::parse(rest, true, &["forward-only", "firewall"])?;
            if r.has("forward-only") && r.device.is_empty() {
                return Err(usage(tr!(
                    "-forward-only goes with -on DEVICE: an admin makes another computer such a hub"
                )));
            }
            if r.names.len() > 1 || !r.device.is_empty() && (r.firewall.is_some() || !r.names.is_empty()) {
                return Err(usage(global_usage()));
            }
            firewall = r.firewall.unwrap_or_default();
            Header { forward_only: r.has("forward-only"), device: r.device, addrs: r.names, ..away("hub") }
        }
        ("move", _) => {
            let mut r = Rest::parse(rest, false, &[])?.exactly(1)?;
            Header { device: r.names.remove(0), ..away("move") }
        }
        ("relay", Some("off")) if rest.len() == 1 => away("relay"),
        ("relay", _) => Header { relays: Rest::parse(rest, false, &[])?.exactly(1)?.names, ..away("relay") },
        ("hubs", _) => return crate::cli::hubs(g, rest),
        _ => return Err(usage(global_usage())),
    };
    // Before anything changes, whoever may not change the system's limit
    // with it hears that.
    if h.op == "away" && (h.device.is_empty() || h.name == "move") {
        net.check()?;
    }
    let (setting, shows) = (h.op == "hub_allow", h.op == "hub_allow" && h.name.is_empty());
    let st = ask(g, h)?.header.status.unwrap_or_default();
    if setting {
        println!("{}", allow_text(st.hub_allow));
    }
    let Some(a) = st.away.as_ref().filter(|_| !shows) else { return Ok(()) };
    follow(g, net, Some(a), firewall)?;
    // A hub serves once sync over the internet is on here.
    if verb == "off" || !a.on {
        print!("{}", away_text(&st));
    }
    Ok(())
}

/// The system lets the service reach what `a` asks for, and the firewall of
/// this computer lets the group of a hub in. Who may not change that hears
/// what does.
pub(crate) fn follow(g: &Global, net: &Net, a: Option<&Away>, firewall: Mode) -> Result<()> {
    if net.check().is_err() {
        print!("{}", crate::awaynet::limit_note(net, a));
    } else {
        allow(g, net, &net.grant_for(a)).map_err(|e| {
            Error::msg(tr!(
                "sync over the internet changed, but what the service may reach did not: {}",
                crate::l10n::translate(e.message())
            ))
        })?;
    }
    if let Some(fw) = hubport::system() {
        let mut answer = || {
            let mut line = String::new();
            std::io::stdin().lock().read_line(&mut line).ok().filter(|n| *n > 0).map(|_| line)
        };
        hubport::sync(fw.as_ref(), net.elevated, a, firewall, &mut std::io::stdout(), &mut answer);
    }
    Ok(())
}

/// Lets the service reach `grant` and says so. When the service restarted
/// for it, it returns once the service answers again, so that the next cbb
/// command finds it running. False when nothing changed.
fn allow(g: &Global, net: &Net, grant: &Grant) -> Result<bool> {
    let (changed, restarted) = net.set(grant)?;
    if restarted {
        let deadline = Instant::now() + BACK;
        while let Err(e) = status(g) {
            if Instant::now() > deadline {
                let why = crate::l10n::translate(e.message());
                return Err(Error::msg(tr!("the service did not come back after its restart: {}", why)));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    if restarted {
        println!("{}", tr!("This computer's service restarted; it may now reach {}.", grant.text()));
    } else if changed {
        println!("{}", tr!("This computer's service may now reach {}.", grant.text()));
    }
    Ok(changed)
}

/// What cbb global hub allow says of the setting.
fn allow_text(on: bool) -> &'static str {
    if on {
        tr!("The Hub setting is on: this computer is one of the group's hubs while sync over the internet is on here.")
    } else {
        tr!("The Hub setting is off: this computer is no hub of the group.")
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::cli::is_usage;
    use crate::group_cli::tests::{service, take};

    /// Each form of cbb global sends the one request that it names.
    #[test]
    fn global_asks_the_service_what_its_usage_says() {
        let (g, asked) = service("group-cli-global", "home");
        global(&g, &[]).unwrap();
        let sent = take(&asked);
        assert_eq!(sent.len(), 1, "a status without the way over the internet: the service says why");
        assert_eq!((sent[0].op.as_str(), sent[0].name.as_str()), ("away", ""));
        for (line, want) in [
            ("on -yes", Header { name: "on".into(), consent: true, ..header("away") }),
            ("off", Header { name: "off".into(), ..header("away") }),
            ("off -on pi", Header { name: "off".into(), device: "pi".into(), ..header("away") }),
            ("hub", Header { name: "hub".into(), ..header("away") }),
            (
                "hub 203.0.113.9:8764",
                Header { name: "hub".into(), addrs: vec!["203.0.113.9:8764".into()], ..header("away") },
            ),
            (
                "hub -on nas -forward-only",
                Header { name: "hub".into(), device: "nas".into(), forward_only: true, ..header("away") },
            ),
            (
                "hub off -on nas -yes",
                Header { name: "hub-off".into(), device: "nas".into(), force: true, ..header("away") },
            ),
            ("hub allow", header("hub_allow")),
            ("hub allow on", Header { name: "on".into(), ..header("hub_allow") }),
            ("hubs nas pi", Header { hubs: vec!["nas".into(), "pi".into()], ..header("hubs") }),
            ("move nas", Header { name: "move".into(), device: "nas".into(), ..header("away") }),
            ("relay off", Header { name: "relay".into(), ..header("away") }),
            (
                "relay 203.0.113.9:8765",
                Header { name: "relay".into(), relays: vec!["203.0.113.9:8765".into()], ..header("away") },
            ),
        ] {
            let words: Vec<String> = line.split(' ').map(str::to_string).collect();
            global(&g, &words).unwrap();
            let sent = take(&asked);
            assert_eq!(sent.len(), 1, "{line}");
            assert_eq!(serde_json::to_value(&sent[0]).unwrap(), serde_json::to_value(&want).unwrap(), "{line}");
        }
        for bad in [
            "sideways",
            "on now",
            "off -yes",
            "hub -forward-only",
            "hub -on",
            "hub allow maybe",
            "hub off x",
            "move",
            "move a b",
            "relay",
            "relay a b",
            "hubs",
            "hub 192.0.2.1:1 192.0.2.2:1",
            "hub -on nas 192.0.2.1:1",
            "hub -on nas -firewall yes",
            "hub -firewall maybe",
            "on -firewall",
            "allow it",
        ] {
            let words: Vec<String> = bad.split(' ').map(str::to_string).collect();
            assert!(global(&g, &words).is_err_and(|e| is_usage(&e)), "{bad}");
        }
        assert!(take(&asked).is_empty(), "a wrong use asks the service nothing");
        std::fs::remove_dir_all(&g.state).unwrap();
        let (g, _) = service("group-cli-global-none", "");
        assert!(global(&g, &[]).unwrap_err().message().contains("in no group"));
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// What the system lets the service reach follows each change on this
    /// computer (docs/reference/cli.md, "cbb global"); who may not change it
    /// hears that before anything changes.
    #[test]
    fn what_the_service_may_reach_follows() {
        use crate::awaynet::Limit;
        use crate::control::{self, Status};
        use std::sync::{Arc, Mutex};

        struct Fake(Arc<Mutex<Grant>>);
        impl Limit for Fake {
            fn present(&self) -> bool {
                true
            }
            fn granted(&self) -> Grant {
                self.0.lock().unwrap().clone()
            }
            fn set(&self, g: &Grant) -> Result<()> {
                *self.0.lock().unwrap() = g.clone();
                Ok(())
            }
            fn fits(&self, g: Grant) -> Grant {
                g
            }
            fn restarts(&self) -> bool {
                true
            }
        }
        let granted = Arc::new(Mutex::new(Grant::default()));
        let net = |elevated| Net {
            limit: Some(Box::new(Fake(granted.clone()))),
            elevated,
            resolve: Box::new(|h| Ok(vec![h.parse().unwrap()])),
        };
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (seen, on) = (asked.clone(), Arc::new(Mutex::new(false)));
        let g = crate::tests::fake_service("global-limit", move |m| {
            let mut on = on.lock().unwrap();
            if m.header.op != "status" {
                seen.lock().unwrap().push(m.header.name.clone());
                *on = m.header.name == "on";
            }
            let away = Away { on: *on, servers: vec!["203.0.113.7".into()], ..Default::default() };
            let s = Status { group: "home".into(), away: Some(away), hub_allow: true, ..Default::default() };
            vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())]
        });
        let run = |net: &Net, line: &str| {
            let words: Vec<String> = line.split_whitespace().map(str::to_string).collect();
            global_on(&g, net, &words)
        };
        let addrs = || granted.lock().unwrap().addrs.iter().map(ToString::to_string).collect::<Vec<_>>();

        for line in ["on -yes", "off", "hub", "hub off", "move nas"] {
            assert_eq!(run(&net(false), line).unwrap_err().message(), crate::awaynet::NEED_ROOT, "{line}");
        }
        assert!(asked.lock().unwrap().is_empty());
        run(&net(true), "on -yes -firewall no").unwrap();
        assert_eq!(addrs(), ["203.0.113.7"]);
        // It fits already, so anybody may ask for it.
        run(&net(false), "").unwrap();
        run(&net(true), "allow").unwrap();
        run(&net(true), "off").unwrap();
        assert!(!granted.lock().unwrap().on);
        // The setting is the person's own; the limit waits for root.
        run(&net(false), "hub allow on").unwrap();
        assert!(!granted.lock().unwrap().on);
        assert!(run(&net(false), "allow").is_err());
        run(&net(true), "allow").unwrap();
        assert_eq!(addrs(), ["203.0.113.7"]);
        run(&net(true), "hub allow").unwrap();
        assert_eq!(*asked.lock().unwrap(), ["on", "off", "on", ""]);
        std::fs::remove_dir_all(&g.state).unwrap();
    }
}
