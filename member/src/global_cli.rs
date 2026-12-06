// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb global, sync away from home on this device, as the Go cbb's
//! (cmd/cbb/global.go and entries.go): it shows it, turns it on or off,
//! makes this device or another a hub, moves the hub, meets at a blind
//! relay, lets the service reach the group's servers through the system's
//! limit (awaynet.rs) and opens the hub's port in the firewall (hubport.rs).

use std::io::{BufRead, Write};
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

use crate::awaynet::{self, ALLOW_HINT, Grant, Net};
use crate::cli::usage;
use crate::control::{Away, Header, Message, Status};
use crate::error::{Context, Error, Result};
use crate::{Global, hubport, request, status_text};

/// The project's forwarder (as Go's forward.ProjectHost) and relay, and the
/// word that names them.
const PROJECT_FORWARDER: &str = "cbb.tools:8764";
const PROJECT_RELAY: &str = "cbb.tools:8765";
const PROJECT: &str = "default";

/// What a user agrees to before a device syncs away from home
/// (docs/design.md, "Turning it on, step by step").
fn away_notice() -> &'static str {
    tr!("Sync away from home lets this device reach the group's hub from the internet,
through the group's own WireGuard tunnel, with the clipboard encrypted end to end.

")
}

/// What the user agrees to as well where the device's keys sit in files.
fn keys_warning() -> &'static str {
    tr!("This device keeps its keys in files, not in a security chip. Whoever copies those
files (with root on this device, from its disk or memory card, or from an
unencrypted backup) can act as this device from anywhere until you remove it from
the group. To keep that from happening:

  - encrypt the disk (LUKS, BitLocker, FileVault);
  - keep the service's state directory out of unencrypted backups;
  - remove the device at once (cbb remove, or Remove on the phone) when it is lost
    or someone else may have had root on it.

")
}

/// The consent's text for this device: the notice, and the warning when its
/// keys sit in files or the service does not say where they are.
fn away_consent(g: &Global) -> String {
    let in_files = request(g, &Message::new(Header { op: "devices".into(), ..Default::default() }, Vec::new()))
        .ok()
        .and_then(|m| m.header.devices.into_iter().find(|d| d.this))
        .is_none_or(|d| keys_in_files(&d.store));
    if in_files { format!("{}{}", away_notice(), keys_warning()) } else { away_notice().to_string() }
}

/// Whether a device's key store, as the service's list of devices names it, is a file.
fn keys_in_files(store: &str) -> bool {
    !matches!(store, "hardware" | "proven")
}

/// What a blind relay learns, said before the user agrees to meet there
/// (docs/design.md, "Blind relay").
fn relay_notice() -> &'static str {
    tr!("A blind relay is a meeting point for the devices of a group that has no hub of its own.
The clipboard stays encrypted end to end between the devices: the relay cannot read it
or pose as a device. It does learn, while the devices use it:

  - which devices of the group are online, and their internet addresses;
  - which of them talk to each other, when, and how much they send.

A hub of the group's own lets none of this out. Use a relay you run yourself, or one
whose operator you trust with this; the project's relay keeps none of it in logs.

")
}

/// What depends on the hub being on.
fn hub_note() -> &'static str {
    tr!("
The hub does not have to stay on. While it is off, nothing syncs away from home;
at home the devices sync with each other without it. Keep it on all the time, turn
it on when you need it, or sync only at home.
")
}

/// What cbb global takes, as Go's.
fn usage_text() -> String {
    tr!("cbb global                     show sync away from home
       cbb global on                  turn it on here
       cbb global off [-yes]          turn it off here and forget its keys
       cbb global off -on DEVICE      on an admin: turn it off on another device, whose own user
                                      turns it on again
       cbb global hub [-away-on] [-keep] [-port N] [-firewall ask|yes|no] [-obfuscate|-no-obfuscate] [-forwarder default|address:port -forwarder-key KEY] [-vless|-no-vless] [address:port...]
                                      make this device the group's hub, reached at these addresses
                                      or through the forwarder (without addresses, the project's at
                                      {}); it serves plain WireGuard: for networks that block
                                      WireGuard, -obfuscate hides it with AmneziaWG and -vless lets
                                      its clients reach the forwarder over VLESS too; -no-obfuscate and
                                      -no-vless turn them off; 
                                      -away-on turns sync away from home on here first
       cbb global hub -on DEVICE [-forward-only] [-forwarder default|address:port -forwarder-key KEY] [address:port...]
                                      on an admin: make DEVICE, an admin computer with sync away from
                                      home on, a hub of the group as well, reached through the forwarder
                                      (without addresses, the project's) or at these addresses;
                                      -forward-only (on the root) makes any computer that is no admin a
                                      hub that only passes the copies on, sealed, and reads none
       cbb global hub allow [on|off]  whether the group's admins may make this computer a hub while sync
                                      away from home is off here, which turns it on for that; only this
                                      computer's own user sets it
       cbb global hub off [-on DEVICE] [-yes]
                                      stop being one of the group's hubs, or on an admin make DEVICE
                                      stop; its clients go to the next hub, and without one -yes
                                      agrees that they stop syncing away from home
       cbb global move DEVICE [-forwarder default|address:port -forwarder-key KEY] [address:port...]
                                      on the hub: make DEVICE, an admin computer with sync away from
                                      home on, the hub in its place, reached through this hub's
                                      forwarder unless others are given; its clients move with it
       cbb global relay default|address:port -key KEY [address:port -key KEY...] [-yes]
                                      meet the group's other devices at a blind relay, for a group
                                      without a hub: the project's ({}) or these, up to
                                      16; on the root, which signs them for the group
       cbb global relay off           on the root: the group meets at no relay
       cbb global hubs DEVICE...      on the root, or an admin that may be a hub: the group's main
                                      hubs, in the order they serve, before the others
       cbb global allow               let this computer's service reach the group's servers as they
                                      are now, after the hub's addresses changed
       cbb global entries [export [-qr] | import STRING]
                                      the signed entry points of the project's servers: show them,
                                      give them to another device, or take them from one", PROJECT_FORWARDER, PROJECT_RELAY)
}

/// The flags of one subcommand, parsed as Go's flag package does: each
/// -name or --name, a value after it or after =, until the first argument
/// that is no flag or after --.
struct Flags {
    bools: Vec<(&'static str, bool)>,
    strings: Vec<(&'static str, Option<String>)>,
    rest: Vec<String>,
}

impl Flags {
    fn parse(args: &[String], bools: &[&'static str], strings: &[&'static str]) -> Result<Flags> {
        let mut f = Flags {
            bools: bools.iter().map(|b| (*b, false)).collect(),
            strings: strings.iter().map(|s| (*s, None)).collect(),
            rest: Vec::new(),
        };
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a == "--" {
                f.rest.extend(it.cloned());
                break;
            }
            let Some(name) = a.strip_prefix("--").or_else(|| a.strip_prefix('-')).filter(|n| !n.is_empty() && a != "-")
            else {
                f.rest.push(a.clone());
                f.rest.extend(it.cloned());
                break;
            };
            let (name, value) = match name.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (name, None),
            };
            if let Some(b) = f.bools.iter_mut().find(|(n, _)| *n == name) {
                b.1 = match value.as_deref() {
                    None | Some("true" | "1" | "t" | "T" | "TRUE" | "True") => true,
                    Some("false" | "0" | "f" | "F" | "FALSE" | "False") => false,
                    Some(_) => return Err(usage(usage_text())),
                };
            } else if let Some(s) = f.strings.iter_mut().find(|(n, _)| *n == name) {
                s.1 = Some(match value {
                    Some(v) => v,
                    None => it.next().cloned().ok_or_else(|| usage(usage_text()))?,
                });
            } else {
                return Err(usage(usage_text()));
            }
        }
        Ok(f)
    }

    fn on(&self, name: &str) -> bool {
        self.bools.iter().any(|(n, v)| *n == name && *v)
    }

    fn get(&self, name: &str) -> String {
        self.strings.iter().find(|(n, _)| *n == name).and_then(|(_, v)| v.clone()).unwrap_or_default()
    }

    fn given(&self, name: &str) -> bool {
        self.strings.iter().any(|(n, v)| *n == name && v.is_some())
    }
}

/// The relays of cbb global relay: `default`, the project's, alone, or
/// one or more `address:port -key KEY`, each address before its key or
/// after it, up to [`MAX_RELAYS`], and whether -yes was given. An error
/// says why, or is empty for the usage.
fn relay_args(args: &[String]) -> std::result::Result<(Vec<(String, String)>, bool), String> {
    let (mut out, mut yes) = (Vec::new(), false);
    let (mut addr, mut key): (Option<String>, Option<String>) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let flag = a.strip_prefix("--").or_else(|| a.strip_prefix('-')).filter(|n| !n.is_empty());
        match flag.map(|n| n.split_once('=').map_or((n, None), |(n, v)| (n, Some(v.to_string())))) {
            Some(("yes", None)) => yes = true,
            Some(("key", v)) => {
                if key.is_some() {
                    return Err(tr!("each relay takes one -key").into());
                }
                key = Some(v.or_else(|| it.next().cloned()).ok_or_else(String::new)?);
            }
            Some(_) => return Err(String::new()),
            None => {
                if addr.is_some() {
                    return Err(tr!("{} follows an address that has no -key yet", format!("{:?}", a)));
                }
                addr = Some(a.clone());
            }
        }
        if addr.as_deref() == Some(PROJECT) {
            if key.is_some() {
                return Err(tr!("the project's relay (cbb global relay default) takes no -key: cbb knows it").into());
            }
            out.push((addr.take().unwrap_or_default(), PROJECT.to_string()));
        } else if let (Some(_), Some(_)) = (&addr, &key) {
            let (a, k) = (addr.take().unwrap_or_default(), key.take().unwrap_or_default());
            if k == PROJECT {
                return Err(tr!("-key default goes with the project's relay, cbb global relay default").into());
            }
            out.push((a, k));
        }
    }
    if addr.is_none() && key.is_some() && out.last().is_some_and(|(_, k)| k == PROJECT) {
        return Err(tr!("the project's relay (cbb global relay default) takes no -key: cbb knows it").into());
    }
    if addr.is_some() || key.is_some() || out.is_empty() {
        return Err(String::new());
    }
    if out.len() > 1 && out.iter().any(|(_, k)| k == PROJECT) {
        return Err(tr!("the project's relay goes alone: cbb global relay default").into());
    }
    if out.len() > MAX_RELAYS {
        return Err(tr!("a group names at most {} relays", MAX_RELAYS));
    }
    if out.iter().enumerate().any(|(i, (a, _))| out.iter().take(i).any(|(b, _)| a == b)) {
        return Err(tr!("each relay is given once").into());
    }
    Ok((out, yes))
}

/// The most relays cbb global relay names: the bound of the group's
/// servers in its settings (format 4.4, field 15).
const MAX_RELAYS: usize = cbb_core::records::body::MAX_SERVERS;

/// A line from standard input, for a question.
fn answer() -> Result<String> {
    let mut line = String::new();
    let n = std::io::stdin().lock().read_line(&mut line).context(tr!("cannot read the answer"))?;
    if n == 0 {
        return Err(Error::msg(tr!("no answer on standard input")));
    }
    Ok(line)
}

/// Asks the question and ends cbb with the exit code 1, having said so,
/// unless the answer is yes.
fn confirm(question: &str) -> Result<()> {
    print!("{question}");
    std::io::stdout().flush().ok();
    if answer()?.trim().eq_ignore_ascii_case("yes") {
        return Ok(());
    }
    println!("{}", tr!("Nothing changed."));
    std::process::exit(1)
}

/// The service's status now.
fn status_now(g: &Global) -> Result<Status> {
    request(g, &Message::new(Header { op: "status".into(), ..Default::default() }, Vec::new()))?
        .header
        .status
        .ok_or_else(|| Error::msg(tr!("the service did not say what it reaches")))
}

/// cbb global.
pub(crate) fn global(g: &Global, args: &[String]) -> Result<()> {
    let net = Net::system();
    let Some(verb) = args.first() else {
        let st = status_now(g)?;
        if st.group.is_empty() {
            return Err(Error::msg(tr!("this device is in no group")));
        }
        print!("{}", away_text(&net, st.away.as_ref()));
        return Ok(());
    };
    let rest = &args[1..];
    let mut h = Header { op: "away".into(), name: verb.clone(), ..Default::default() };
    let mut firewall = "ask".to_string();
    match verb.as_str() {
        "on" => {
            if !rest.is_empty() {
                return Err(usage(usage_text()));
            }
            net.check()?;
            confirm(&tr!("{}Type yes to turn sync away from home on: ", away_consent(g)))?;
            h.consent = true;
        }
        "off" => {
            let f = Flags::parse(rest, &["yes"], &["on"])?;
            if !f.rest.is_empty() {
                return Err(usage(usage_text()));
            }
            if f.given("on") {
                h.device = f.get("on");
            } else {
                if net.granted(&Grant::default()).on {
                    net.check()?;
                }
                // The keys go with it, and new ones reach the hub only on
                // the home network: a device that meets the hub only through
                // the tunnel would be cut off from its group until it is at
                // home again.
                if let Ok(Some(a)) = status_now(g).map(|s| s.away)
                    && a.through
                    && !a.hub
                    && !f.on("yes")
                {
                    println!(
                        "{}",
                        tr!(
                            "This device reaches the hub {} only through the tunnel now. Turning sync away",
                            a.hub_device
                        )
                    );
                    println!(
                        "{}",
                        tr!(
                            "from home off forgets its keys; new ones reach the hub only on the home network, so\nit syncs with its group again only once it is at home, even after cbb global on."
                        )
                    );
                    confirm(tr!("Type yes to turn it off anyway: "))?;
                }
            }
        }
        "hubs" => return crate::cli::hubs(g, rest),
        "entries" => return entries(g, rest),
        "allow" => {
            if !rest.is_empty() {
                return Err(usage(usage_text()));
            }
            return allow(g, &net);
        }
        "hub" if rest.first().is_some_and(|a| a == "allow") => {
            let name = match &rest[1..] {
                [] => "",
                [v] if v == "on" || v == "off" => v.as_str(),
                _ => return Err(usage(usage_text())),
            };
            let h = Header { op: "hub_allow".into(), name: name.into(), ..Default::default() };
            let m = request(g, &Message::new(h, Vec::new()))?;
            let on = m.header.status.is_some_and(|s| s.hub_allow);
            println!(
                "{}",
                if on {
                    tr!("The group's admins may make this computer a hub; it turns sync away from home on for that.")
                } else {
                    tr!("The group's admins may make this computer a hub only while sync away from home is on here.")
                }
            );
            return Ok(());
        }
        "hub" if rest.first().is_some_and(|a| a == "off") => {
            let f = Flags::parse(&rest[1..], &["yes"], &["on"])?;
            if !f.rest.is_empty() {
                return Err(usage(usage_text()));
            }
            (h.name, h.device, h.force) = ("hub-off".into(), f.get("on"), f.on("yes"));
        }
        "hub" => {
            let f = Flags::parse(
                rest,
                &["obfuscate", "no-obfuscate", "vless", "no-vless", "forward-only", "away-on", "keep"],
                &["port", "firewall", "forwarder", "forwarder-key", "on"],
            )?;
            let port: i64 = match f.get("port") {
                p if p.is_empty() => 0,
                p => p.parse().map_err(|_| usage(usage_text()))?,
            };
            if f.given("firewall") {
                firewall = f.get("firewall");
            }
            let on = f.get("on");
            let (keep, away_on) = (f.on("keep"), f.on("away-on"));
            if f.on("forward-only") && on.is_empty() {
                return Err(usage_plain(tr!(
                    "-forward-only goes with -on DEVICE: an admin makes another computer such a hub"
                )));
            }
            if !on.is_empty() && keep {
                return Err(usage_plain(tr!("-keep changes this hub's own settings; -on makes another device a hub")));
            }
            let strict = ["obfuscate", "no-obfuscate", "vless", "no-vless"].iter().any(|n| f.on(n));
            if !on.is_empty() && (port != 0 || strict || away_on || firewall != "ask")
            {
                return Err(usage_plain(tr!(
                    "-on takes only -forwarder, -forwarder-key and the new hub's addresses; its own settings stay its own"
                )));
            }
            if on.is_empty() {
                net.check()?;
                // A hub needs sync away from home on here, which this
                // device's own user turns on: -away-on asks the question of
                // cbb global on.
                if away_on {
                    if keep {
                        return Err(usage_plain(tr!(
                            "-keep changes a hub's settings; -away-on comes with making this device a hub"
                        )));
                    }
                    print!(
                        "{}",
                        tr!("A hub needs sync away from home, so this turns it on here first, where it is off.\n\n")
                    );
                    confirm(&tr!(
                        "{}Type yes to turn sync away from home on and make this device a hub: ",
                        away_consent(g)
                    ))?;
                    h.consent = true;
                }
            }
            if !["ask", "yes", "no"].contains(&firewall.as_str()) {
                return Err(usage(usage_text()));
            }
            let (mut fwd, mut fwd_key) = (f.get("forwarder"), f.get("forwarder-key"));
            // A hub without addresses of its own is reached through the
            // project's forwarder, whose address and key cbb knows.
            if f.rest.is_empty() && fwd.is_empty() && fwd_key.is_empty() && !keep {
                fwd = PROJECT.into();
            }
            project_forwarder(&mut fwd, &mut fwd_key)?;
            if !fwd.is_empty() {
                fwd = resolve_addr_port(&fwd)?;
            }
            (h.port, h.addrs, h.forwarder, h.forwarder_key) = (port, f.rest.clone(), fwd, fwd_key);
            (h.obfuscate_on, h.obfuscate_off) = (f.on("obfuscate"), f.on("no-obfuscate"));
            (h.vless_on, h.vless_off, h.keep) = (f.on("vless"), f.on("no-vless"), keep);
            if !on.is_empty() {
                (h.device, h.forward_only) = (on, f.on("forward-only"));
            }
        }
        "move" => {
            let Some(device) = rest.first().filter(|d| !d.starts_with('-')) else {
                return Err(usage(usage_text()));
            };
            let f = Flags::parse(&rest[1..], &[], &["forwarder", "forwarder-key"])?;
            let (mut fwd, mut fwd_key) = (f.get("forwarder"), f.get("forwarder-key"));
            project_forwarder(&mut fwd, &mut fwd_key)?;
            if !fwd.is_empty() {
                fwd = resolve_addr_port(&fwd)?;
            }
            (h.device, h.addrs, h.forwarder, h.forwarder_key) = (device.clone(), f.rest.clone(), fwd, fwd_key);
        }
        "relay" if rest.len() == 1 && rest[0] == "off" => {
            // The group meets at no relay: the root's settings name none.
            h.relay = "off".into();
        }
        "relay" => {
            net.check()?;
            let (relays, yes) = match relay_args(rest) {
                Ok(r) => r,
                Err(msg) if msg.is_empty() => return Err(usage(usage_text())),
                Err(msg) => return Err(usage_plain(&msg)),
            };
            let mut resolved = Vec::with_capacity(relays.len());
            for (addr, key) in relays {
                // The project's relay: the service takes its keys from the
                // newest signed keys.json, which may change them.
                let addr = if key == PROJECT { PROJECT_RELAY.to_string() } else { resolve_addr_port(&addr)? };
                resolved.push((addr, key));
            }
            let mut it = resolved.into_iter();
            (h.relay, h.relay_key) = it.next().unwrap_or_default();
            h.relays = it.map(|(a, k)| format!("{a} {k}")).collect();
            if !yes {
                print!("{}", relay_notice());
                // The relay turns sync away from home on where it is off,
                // and the same yes agrees to that.
                if status_now(g).is_ok_and(|s| s.away.is_none()) {
                    print!("{}", tr!("This turns sync away from home on here as well.\n\n{}", away_consent(g)));
                }
                confirm(tr!("Type yes to meet at this relay: "))?;
            }
            h.consent = true;
        }
        _ => return Err(usage(usage_text())),
    }
    let m = request(g, &Message::new(h.clone(), Vec::new()))?;
    if h.name == "hub-off" && !h.device.is_empty() {
        println!("{}", tr!("{} is no hub of the group any more.", h.device));
        return Ok(());
    }
    if !h.device.is_empty() && verb == "hub" {
        if h.forward_only {
            println!(
                "{}",
                tr!("{} is a hub of the group now; it passes the copies on, sealed, and reads none.", h.device)
            );
        } else {
            println!("{}", tr!("{} is a hub of the group now.", h.device));
        }
        return Ok(());
    }
    if let Some(st) = &m.header.status {
        let mut a = st.away.clone();
        if verb == "on" && net.confined() {
            a = wait_servers(g, a);
        }
        let grant = net.grant_for(a.as_ref());
        apply_grant(g, &net, &grant).map_err(|e| {
            Error::msg(tr!(
                "sync away from home changed, but the service's network did not: {}",
                crate::l10n::translate(e.message())
            ))
        })?;
        // The service cannot change the system's limit itself, so a client
        // that has not heard its hub yet needs another cbb global allow.
        if net.confined() && grant.on && grant.hub_port == 0 && grant.addrs.is_empty() {
            println!(
                "{}",
                tr!(
                    "The group's servers are not known yet, so this computer's service still reaches the home network only. Once cbb status shows the hub, {}.",
                    ALLOW_HINT
                )
            );
        }
        if let Some(fw) = hubport::system() {
            let mut out = std::io::stdout();
            hubport::sync(fw.as_ref(), net.elevated, st.away.as_ref(), &firewall, &mut out, &mut || answer().ok());
        }
        print!("{}", away_text(&net, st.away.as_ref()));
    }
    if verb == "relay" && m.header.status.is_none() {
        // A group on the records of 0.6: the root signed the relays in the
        // group's settings, and every device takes them from there.
        if m.header.relays.is_empty() {
            println!("{}", tr!("The group meets at no relay now."));
        } else {
            println!(
                "{}",
                tr!(
                    "The group's relays are {} now; every device of the group takes them from the group's settings.",
                    m.header.relays.join(", ")
                )
            );
        }
    }
    if h.name == "hub-off" {
        println!("{}", tr!("This device is no hub of the group any more."));
    } else if verb == "hub" {
        print!("{}", hub_note());
    }
    Ok(())
}

/// A wrong use said in its own words, without the usage, as the Go cbb
/// says it: cbb ends with the exit code 2.
fn usage_plain(msg: &str) -> Error {
    eprintln!("cbb: {msg}");
    std::process::exit(2)
}

/// Sync away from home as status shows it, with what the system's limit
/// lets the service reach.
pub(crate) fn away_text(net: &Net, a: Option<&Away>) -> String {
    let mut out = String::new();
    status_text::write_away(&mut out, a, &awaynet::limit_note(net, a));
    out
}

/// Waits a little for a client that has just turned sync away from home on
/// to hear its hub's offer, which names the hub's addresses, so that the
/// system's limit can let them through at once.
fn wait_servers(g: &Global, mut a: Option<Away>) -> Option<Away> {
    let knows = |a: &Option<Away>| a.as_ref().is_some_and(|a| a.hub || a.relay.is_some() || !a.allow.is_empty());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !knows(&a) && a.is_some() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(500));
        match status_now(g) {
            Ok(st) => a = st.away,
            Err(_) => break,
        }
    }
    a
}

/// Lets the service reach grant and says so. When the service restarted
/// for it, it returns once the service answers again, so that the next cbb
/// command finds it running.
fn apply_grant(g: &Global, net: &Net, grant: &Grant) -> Result<()> {
    let (changed, restarted) = net.set(grant)?;
    if restarted {
        let deadline = Instant::now() + Duration::from_secs(15);
        while let Err(e) = status_now(g) {
            if Instant::now() > deadline {
                return Err(Error::msg(tr!(
                    "the service did not come back after its restart: {}",
                    crate::l10n::translate(e.message())
                )));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    if changed {
        let how = if restarted { tr!("; it restarted for that") } else { "" };
        println!("{}", tr!("This computer's service may now reach {}{}.", grant, how));
    }
    Ok(())
}

/// cbb global allow: lets the service reach the group's servers as the
/// service knows them now.
fn allow(g: &Global, net: &Net) -> Result<()> {
    let st = status_now(g)?;
    // In no group, or with sync away from home off, this takes back what a
    // limit allowed before; the installers run it after an update for that.
    let grant = net.grant_for(st.away.as_ref());
    if !net.confined() {
        println!(
            "{}",
            tr!("This computer has no limit outside the program; the service itself reaches only {}.", grant)
        );
        return Ok(());
    }
    if net.granted(&grant).same(&grant) {
        println!("{}", tr!("This computer's service may already reach {}.", grant));
        return Ok(());
    }
    net.check()?;
    apply_grant(g, net, &grant)
}

/// Turns -forwarder default into the project's forwarder: its address,
/// resolved like any other, and the key the service fills in.
fn project_forwarder(fwd: &mut String, key: &mut String) -> Result<()> {
    if fwd != PROJECT {
        if key == PROJECT {
            return Err(Error::msg(tr!(
                "-forwarder-key default goes with -forwarder default, the project's forwarder"
            )));
        }
        return Ok(());
    }
    if !key.is_empty() {
        return Err(Error::msg(tr!(
            "the project's forwarder (-forwarder default) takes no -forwarder-key: cbb knows its key"
        )));
    }
    (*fwd, *key) = (PROJECT_FORWARDER.into(), PROJECT.into());
    Ok(())
}

/// Turns a server's name and port, such as cbb.tools:8764, into an address
/// with the port, IPv4 first; the service keeps the address, so a server
/// that moves needs the command again.
fn resolve_addr_port(s: &str) -> Result<String> {
    if s.parse::<SocketAddr>().is_ok() {
        return Ok(s.to_string());
    }
    let bad =
        || Error::msg(tr!("{} is not an address or a name with a port, such as 203.0.113.9:8764", format!("{:?}", s)));
    let (host, port) = s.rsplit_once(':').ok_or_else(bad)?;
    let host = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    if host.is_empty() || port.is_empty() {
        return Err(bad());
    }
    let port: u16 = port.parse().map_err(|_| bad())?;
    let mut ips: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|e| Error::msg(tr!("could not find the address of {}: {}", host, e)))?
        .map(|a| SocketAddr::new(a.ip().to_canonical(), port))
        .collect();
    // IPv4 first: a home network without IPv6 is the more common case.
    ips.sort_by_key(|a| !a.is_ipv4());
    let ep = ips.first().ok_or_else(|| Error::msg(tr!("could not find the address of {}", host)))?;
    println!("{}", tr!("{} is at {}.", host, ep));
    Ok(ep.to_string())
}

/// Starts the string that carries the signed entry points from one device
/// to another (docs/protocol.md, section 16, "Entry points").
const ENTRIES_PREFIX: &str = "cbb-entries:";

/// cbb global entries: shows the signed entry points this device holds,
/// gives them as a string or a QR code for another device, or takes them
/// from one.
fn entries(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        tr!("cbb global entries               show the signed entry points of the project's servers
       cbb global entries export [-qr]   give them as a string, or a QR code, for another device
       cbb global entries import STRING  take them from another device's string")
    }
    match args {
        [] => {
            let set: serde_json::Value = serde_json::from_slice(&held_entries(g)?)
                .map_err(|_| Error::msg(tr!("the service sent entry points that do not decode")))?;
            let body = set["entries"]["body"].as_str().and_then(|b| STANDARD.decode(b).ok()).unwrap_or_default();
            let e: serde_json::Value =
                serde_json::from_slice(&body).map_err(|_| Error::msg(tr!("the entry points held do not decode")))?;
            let until = e["expires_ms"].as_i64().unwrap_or(0);
            println!(
                "{}",
                tr!("Signed entry points {}, valid until {}:", e["seq"].as_u64().unwrap_or(0), utc_date(until))
            );
            for f in e["forwarders"].as_array().into_iter().flatten() {
                println!("{}", tr!("  the forwarder {}", f["name"].as_str().unwrap_or("")));
                for v in f["vless"].as_array().into_iter().flatten() {
                    println!(
                        "{}",
                        tr!(
                            "    over VLESS: XHTTP at {}, port {}, {}",
                            v["server_name"].as_str().unwrap_or(""),
                            v["port"].as_u64().unwrap_or(0),
                            v["path"].as_str().unwrap_or("")
                        )
                    );
                }
            }
            Ok(())
        }
        [e] if e == "export" => {
            println!("{}", entries_string(&held_entries(g)?)?);
            Ok(())
        }
        [e, q] if e == "export" && q == "-qr" => {
            let text = crate::qr(&entries_string(&held_entries(g)?)?);
            if text.is_empty() {
                return Err(Error::msg(tr!(
                    "the entry points do not fit in a QR code; cbb global entries export gives them as a string"
                )));
            }
            print!("{text}");
            Ok(())
        }
        [i, s] if i == "import" => {
            // The bytes as the string gives them: the service reads each
            // file as it was signed.
            let data = parse_entries(s)?;
            request(g, &Message::new(Header { op: "entries".into(), ..Default::default() }, data))?;
            println!(
                "{}",
                tr!(
                    "The signed entry points check out; this device keeps the newest it has and passes them to its group."
                )
            );
            Ok(())
        }
        _ => Err(usage(use_text())),
    }
}

/// The signed entry points the service holds, the bytes it keeps.
fn held_entries(g: &Global) -> Result<Vec<u8>> {
    let m = request(g, &Message::new(Header { op: "entries_get".into(), ..Default::default() }, Vec::new()))?;
    Ok(m.payload)
}

/// The signed entry points as a string: the prefix and their JSON, as
/// held, in unpadded base64url.
fn entries_string(set: &[u8]) -> Result<String> {
    Ok(format!("{ENTRIES_PREFIX}{}", URL_SAFE_NO_PAD.encode(set)))
}

/// Reads such a string into the bytes of its JSON, an object; the service
/// checks the signatures.
fn parse_entries(s: &str) -> Result<Vec<u8>> {
    let b64 = s.trim().strip_prefix(ENTRIES_PREFIX).ok_or_else(|| {
        Error::msg(tr!(
            "that is not a string of signed entry points, which starts with {}",
            format!("{:?}", ENTRIES_PREFIX)
        ))
    })?;
    let damaged = || Error::msg(tr!("the string of signed entry points is damaged"));
    let data = URL_SAFE_NO_PAD.decode(b64).map_err(|_| damaged())?;
    if data.len() > crate::entries::MAX {
        return Err(damaged());
    }
    let set: serde_json::Value = serde_json::from_slice(&data).map_err(|_| damaged())?;
    if !set.is_object() {
        return Err(damaged());
    }
    Ok(data)
}

/// A wall-clock time in milliseconds as a UTC date, YYYY-MM-DD.
pub(crate) fn utc_date(ms: i64) -> String {
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = ms.div_euclid(86_400_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    /// Only keys in a security chip spare the user the warning about keys
    /// in files; a store the service does not name gets it.
    #[test]
    fn the_warning_follows_the_key_store() {
        assert!(!keys_in_files("hardware") && !keys_in_files("proven"));
        assert!(keys_in_files("file") && keys_in_files("rootless") && keys_in_files(""));
    }

    #[test]
    fn flags_as_go() {
        let f = Flags::parse(
            &strings(&["-port", "9000", "--no-obfuscate", "-forwarder=cbb.tools:8764", "203.0.113.9:8764", "-keep"]),
            &["no-obfuscate", "keep"],
            &["port", "forwarder"],
        )
        .unwrap();
        assert_eq!(f.get("port"), "9000");
        assert!(f.on("no-obfuscate") && !f.on("keep"));
        assert_eq!(f.get("forwarder"), "cbb.tools:8764");
        // Go's flag package stops at the first argument that is no flag.
        assert_eq!(f.rest, ["203.0.113.9:8764", "-keep"]);
        assert!(Flags::parse(&strings(&["-nope"]), &[], &[]).is_err());
        assert!(Flags::parse(&strings(&["-port"]), &[], &["port"]).is_err());
    }

    #[test]
    fn relay_args() {
        let a = |s: &str| super::relay_args(&s.split_whitespace().map(String::from).collect::<Vec<_>>());
        let (k1, k2) = ("AAAA", "BBBB");
        assert_eq!(a("default").unwrap(), (vec![(PROJECT.into(), PROJECT.into())], false));
        assert_eq!(a(&format!("-key {k1} 192.0.2.1:8764 -yes")).unwrap().0, vec![("192.0.2.1:8764".into(), k1.into())]);
        let two = a(&format!("192.0.2.1:8764 -key {k1} --key={k2} 192.0.2.2:8764")).unwrap().0;
        assert_eq!(two, vec![("192.0.2.1:8764".into(), k1.into()), ("192.0.2.2:8764".into(), k2.into())]);
        for (args, says) in [
            ("", ""),
            ("192.0.2.1:8764", ""),
            ("-key AAAA", ""),
            ("-other", ""),
            ("192.0.2.1:8764 192.0.2.2:8764 -key AAAA", "has no -key"),
            ("-key AAAA -key BBBB 192.0.2.1:8764", "one -key"),
            ("-key AAAA default", "takes no -key"),
            ("default -key AAAA", "takes no -key"),
            ("default -key AAAA 192.0.2.1:8764", "goes alone"),
            ("192.0.2.1:8764 -key default", "goes with the project's relay"),
            ("default 192.0.2.1:8764 -key AAAA", "goes alone"),
            ("192.0.2.1:8764 -key AAAA 192.0.2.1:8764 -key BBBB", "once"),
        ] {
            let e = a(args).unwrap_err();
            assert!(e.contains(says) && (says.is_empty() == e.is_empty()), "{args:?}: {e:?}");
        }
        let many: String = (0..=MAX_RELAYS).map(|i| format!("192.0.2.{i}:8764 -key K{i} ")).collect();
        assert!(a(&many).unwrap_err().contains("at most 16"));
    }

    #[test]
    fn project_servers() {
        let (mut f, mut k) = (PROJECT.to_string(), String::new());
        project_forwarder(&mut f, &mut k).unwrap();
        assert_eq!((f.as_str(), k.as_str()), (PROJECT_FORWARDER, PROJECT));
        let (mut f, mut k) = (PROJECT.to_string(), "KEY".to_string());
        assert!(project_forwarder(&mut f, &mut k).is_err());
        let (mut f, mut k) = ("198.51.100.9:8764".to_string(), PROJECT.to_string());
        assert!(project_forwarder(&mut f, &mut k).is_err());
    }

    #[test]
    fn addresses() {
        for (s, want) in [("203.0.113.9:8764", "203.0.113.9:8764"), ("[2001:db8::1]:8764", "[2001:db8::1]:8764")] {
            assert_eq!(resolve_addr_port(s).unwrap(), want);
        }
        let got = resolve_addr_port("localhost:8764").unwrap();
        assert!(got == "127.0.0.1:8764" || got == "[::1]:8764", "{got}");
        for s in ["cbb.tools", ":8764", "203.0.113.9"] {
            assert!(resolve_addr_port(s).is_err(), "{s}");
        }
    }

    #[test]
    fn entries_round_trip() {
        // The bytes go through as they are, spaces and order kept.
        let set = br#"{ "keys": {"body": "e30="}, "entries": {"body": "e30="} }"#;
        let s = entries_string(set).unwrap();
        assert!(s.starts_with(ENTRIES_PREFIX));
        assert_eq!(parse_entries(&format!("  {s}\n")).unwrap(), set);
        for bad in ["", "entries", &format!("entries:{s}"), "cbb-entries:!!", "cbb-entries:e30x"] {
            assert!(parse_entries(bad).is_err(), "{bad:?} was taken");
        }
        assert_eq!(utc_date(0), "1970-01-01");
        assert_eq!(utc_date(1_793_404_800_000), "2026-10-31");
    }

    /// The admin's hub commands of docs/reference/cli.md send the service
    /// what they name: hub -on DEVICE with its addresses (and only
    /// those), hub off -on DEVICE with -yes, hub allow on|off, move DEVICE,
    /// and relay off; a wrong mix of flags is refused before anything.
    #[cfg(unix)]
    #[test]
    fn the_hub_commands_ask_the_service_what_they_name() {
        use crate::control;
        use std::sync::{Arc, Mutex};
        let sent: Arc<Mutex<Vec<Header>>> = Arc::default();
        let seen = sent.clone();
        let g = crate::tests::fake_service("global-hub", move |m| {
            seen.lock().unwrap().push(m.header.clone());
            let status =
                (m.header.op == "hub_allow").then(|| Status { hub_allow: m.header.name == "on", ..Default::default() });
            vec![control::reply(Header { status, ..Default::default() }, Vec::new())]
        });
        let take = || std::mem::take(&mut *sent.lock().unwrap());

        global(&g, &strings(&["hub", "-on", "mac", "-forward-only", "192.0.2.7:8443"])).unwrap();
        let h = take().pop().unwrap();
        assert_eq!((h.op.as_str(), h.name.as_str(), h.device.as_str()), ("away", "hub", "mac"));
        assert_eq!((h.addrs, h.forward_only, h.forwarder), (strings(&["192.0.2.7:8443"]), true, String::new()));

        global(&g, &strings(&["hub", "off", "-on", "mac", "-yes"])).unwrap();
        let h = take().pop().unwrap();
        assert_eq!((h.name.as_str(), h.device.as_str(), h.force), ("hub-off", "mac", true));

        for (args, want) in
            [(&["hub", "allow", "on"][..], "on"), (&["hub", "allow", "off"], "off"), (&["hub", "allow"], "")]
        {
            global(&g, &strings(args)).unwrap();
            let h = take().pop().unwrap();
            assert_eq!((h.op.as_str(), h.name.as_str()), ("hub_allow", want));
        }

        global(&g, &strings(&["move", "pi", "192.0.2.8:8443"])).unwrap();
        let h = take().pop().unwrap();
        assert_eq!((h.name.as_str(), h.device.as_str(), h.addrs.clone()), ("move", "pi", strings(&["192.0.2.8:8443"])));

        global(&g, &strings(&["relay", "off"])).unwrap();
        let h = take().pop().unwrap();
        assert_eq!((h.name.as_str(), h.relay.as_str()), ("relay", "off"));

        for args in [
            // (A mix that is wrong in its own words ends cbb at once, as
            // the Go cbb's did, and is not tried here.)
            &["hub", "-port", "many"][..],
            &["hub", "-on"],
            &["hub", "-keep=maybe"],
            &["hub", "allow", "maybe"],
            &["hub", "allow", "on", "off"],
            &["hub", "off", "stray"],
            &["move"],
            &["move", "-forwarder"],
            &["allow", "stray"],
            &["on", "stray"],
            &["sideways"],
        ] {
            let e = global(&g, &strings(args)).unwrap_err();
            assert!(crate::cli::is_usage(&e), "{args:?}: {e}");
        }
        assert!(take().is_empty(), "a refused command asks the service nothing");
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// cbb global allow (docs/reference/cli.md): on a computer with no
    /// limit outside the program nothing changes; a limit that already lets
    /// the service reach the group's servers stays; another one changes
    /// only as root, to what the service's state asks for, and when that
    /// restarts the service the command waits until it answers.
    #[cfg(unix)]
    #[test]
    fn allow_lets_the_service_reach_what_its_state_asks_for() {
        use std::cell::RefCell;
        use std::rc::Rc;
        struct Fake {
            have: Rc<RefCell<Grant>>,
            set: Rc<RefCell<Vec<Grant>>>,
        }
        impl awaynet::Limit for Fake {
            fn present(&self) -> bool {
                true
            }
            fn granted(&self) -> Grant {
                self.have.borrow().clone()
            }
            fn set(&self, g: &Grant) -> Result<()> {
                self.set.borrow_mut().push(g.clone());
                *self.have.borrow_mut() = g.clone();
                Ok(())
            }
            fn restarts(&self) -> bool {
                true
            }
        }
        let g = crate::tests::fake_service("global-allow", |_| {
            let away = Away { allow: vec!["198.51.100.9".into()], ..Default::default() };
            let status = Status { group: "g".into(), away: Some(away), ..Default::default() };
            vec![crate::control::reply(Header { status: Some(status), ..Default::default() }, Vec::new())]
        });
        allow(&g, &Net { limit: None, elevated: false }).unwrap();

        let have = Rc::new(RefCell::new(Grant::default()));
        let set = Rc::new(RefCell::new(Vec::new()));
        let net = |elevated| Net { limit: Some(Box::new(Fake { have: have.clone(), set: set.clone() })), elevated };
        let e = allow(&g, &net(false)).unwrap_err();
        assert_eq!(e.message(), awaynet::NEED_ROOT);
        assert!(set.borrow().is_empty(), "nothing changes without root");
        allow(&g, &net(true)).unwrap();
        let want = Grant { on: true, addrs: vec!["198.51.100.9".parse().unwrap()], ..Default::default() };
        assert_eq!(set.borrow().len(), 1);
        assert!(set.borrow()[0].same(&want), "{}", set.borrow()[0]);
        allow(&g, &net(false)).unwrap();
        assert_eq!(set.borrow().len(), 1, "a limit that fits stays, and needs no root");
        std::fs::remove_dir_all(&g.state).unwrap();
    }
}
