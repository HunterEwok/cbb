// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb global: the group's way over the internet on this computer. Each
//! command sends the service one request; the service cannot change what the
//! system lets it reach (awaynet.rs), so the command does that after it.

use std::io::{BufRead, IsTerminal};
use std::time::{Duration, Instant};

use crate::awaynet::{Grant, Net};
use crate::cli::usage;
use crate::control::{Away, Header};
use crate::error::{Error, Result};
use crate::group_cli::{ask, confirm, header, status};
use crate::status_text::{away_text, server_text};
use crate::{Global, flag};
use cbb_core::mailbox::address::Address;

/// How long a restarted service may take to answer again.
const BACK: Duration = Duration::from_secs(15);

/// The most of a line that is read as a link: more than any link has.
const LINK_LINE: u64 = 4096;

/// What cbb global takes.
pub(crate) fn global_usage() -> &'static str {
    tr!("cbb global                     show sync over the internet
       cbb global on [-yes]           turn it on here
       cbb global off [-on DEVICE]    turn it off here, or on another device
       cbb global server              show the server of the group
       cbb global server [-yes] -|LINK|default
                                      give the group the server that LINK names, on its main
                                      device; -: read LINK, which is a secret, from standard
                                      input; default: the server of the CBB project
       cbb global allow               let this computer's service reach the group's server at
                                      its present address, where the system limits it")
}

/// What follows a verb of cbb global: the device of -on, whether -yes stands
/// there, and the other arguments.
#[derive(Default)]
struct Rest {
    device: String,
    yes: bool,
    names: Vec<String>,
}

impl Rest {
    /// Reads args, which may have -on where `on` says so, and -yes where `yes`
    /// does.
    fn parse(args: &[String], on: bool, yes: bool) -> Result<Rest> {
        let mut r = Rest::default();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match flag(a) {
                Some("on") if on => r.device = it.next().cloned().ok_or_else(|| usage(global_usage()))?,
                Some("yes") if yes => r.yes = true,
                Some(_) => return Err(usage(global_usage())),
                None => r.names.push(a.clone()),
            }
        }
        Ok(r)
    }

    /// The usage where other arguments follow.
    fn alone(self) -> Result<Rest> {
        if self.names.is_empty() { Ok(self) } else { Err(usage(global_usage())) }
    }
}

/// cbb global: sync over the internet.
pub(crate) fn global(g: &Global, args: &[String]) -> Result<()> {
    global_on(g, &Net::system(), args)
}

/// The group's way over the internet, as the service says it.
fn stands(g: &Global) -> Result<crate::control::Status> {
    let mut st = status(g)?;
    if st.group.is_empty() {
        return Err(Error::msg(tr!("this device is in no group")));
    }
    if st.away.is_none() {
        // A group that is stopped: the service says why.
        st.away = ask(g, header("away"))?.header.status.and_then(|s| s.away);
    }
    Ok(st)
}

fn global_on(g: &Global, net: &Net, args: &[String]) -> Result<()> {
    let Some((verb, rest)) = args.split_first() else {
        let st = stands(g)?;
        print!("{}{}", away_text(&st), crate::awaynet::limit_note(net, st.away.as_ref()));
        return Ok(());
    };
    let away = |name: &str| Header { name: name.into(), ..header("away") };
    let mut server = None;
    let h = match verb.as_str() {
        "on" => {
            let r = Rest::parse(rest, false, true)?.alone()?;
            net.check()?;
            if !r.yes {
                confirm(tr!("Sync over the internet lets this device reach the group from the internet, with the
clipboard encrypted end to end. Turn it on? [y/N] "))?;
            }
            Header { consent: true, ..away("on") }
        }
        "off" => Header { device: Rest::parse(rest, true, false)?.alone()?.device, ..away("off") },
        "allow" if rest.is_empty() => {
            // In no group, or with sync over the internet off, this takes back
            // what a limit allowed before; the installers run it for that.
            let grant = net.grant_for(status(g)?.away.as_ref());
            net.check()?;
            if !allow(g, net, &grant)? {
                println!("{}", tr!("This computer's service already has what it needs: {}.", grant.text()));
            }
            return Ok(());
        }
        "server" if rest.is_empty() => {
            if let Some(a) = &stands(g)?.away {
                println!("{}", tr!("The server of the group: {}.", server_text(a)));
            }
            return Ok(());
        }
        "server" => {
            let r = Rest::parse(rest, false, true)?;
            let [word] = r.names.as_slice() else { return Err(usage(global_usage())) };
            net.check()?;
            let link = match word.as_str() {
                "-" => said_link(&mut std::io::stdin().lock(), std::io::stdin().is_terminal())?,
                "default" => String::new(),
                link => link.to_string(),
            };
            let to = named(&link)?;
            if !r.yes {
                confirm(&tr!(
                    "The group's devices will meet over the internet at {}. What waits for a device at the
present server is lost. Change the server? [y/N] ",
                    to
                ))?;
            }
            server = Some(to);
            Header { link, consent: true, ..away("server") }
        }
        _ => return Err(usage(global_usage())),
    };
    // Before anything changes, whoever may not change the system's limit
    // with it hears that.
    if h.device.is_empty() {
        net.check()?;
    }
    let before = match &server {
        Some(s) if net.confined() && *s != Address::project() => Some(reach_first(g, net, s)?),
        _ => None,
    };
    let answer = ask(g, h);
    if let (Err(_), Some(before)) = (&answer, before) {
        follow(g, net, before.as_ref())?;
    }
    let st = answer?.header.status.unwrap_or_default();
    let Some(a) = st.away.as_ref() else { return Ok(()) };
    follow(g, net, Some(a))?;
    if verb == "server" {
        println!("{}", tr!("The server of the group: {}.", server_text(a)));
    }
    if verb == "off" || !a.on {
        print!("{}", away_text(&st));
    }
    Ok(())
}

/// The link that a person gives on standard input, `asked` for it at a
/// terminal: in the arguments every user of this computer could read it.
fn said_link(input: &mut impl BufRead, asked: bool) -> Result<String> {
    if asked {
        use std::io::Write;
        print!("{}", tr!("The link of the server: "));
        let _ = std::io::stdout().flush();
    }
    let mut line = String::new();
    std::io::Read::take(input, LINK_LINE)
        .read_line(&mut line)
        .map_err(|e| Error::with(tr!("cannot read the link"), e))?;
    match line.trim() {
        "" => Err(Error::msg(tr!("there is no link on standard input"))),
        link => Ok(link.to_string()),
    }
}

/// The server that `link` names; a link that does not
/// read is refused here, before the service or the person is asked anything.
pub(crate) fn named(link: &str) -> Result<Address> {
    if link.is_empty() {
        return Ok(Address::project());
    }
    cbb_engine::error::server_link(link).map_err(|e| Error::msg(crate::l10n::translate(&e.message)))
}

/// The service asks a server of the person's own itself before the group goes
/// there, so a system that limits it lets it reach that one first. How the way stood before,
/// for the case that nothing comes of it.
fn reach_first(g: &Global, net: &Net, server: &Address) -> Result<Option<Away>> {
    let before = status(g)?.away;
    // Who may not name the server has no service restarted for it.
    let devices = ask(g, header("devices"))?.header.devices;
    if !devices.iter().any(|d| d.this && d.root) {
        return Err(Error::msg(tr!("only the group's main device does this")));
    }
    let mut a = before.clone().unwrap_or_default();
    a.on = true;
    a.servers.push(server.host_name());
    allow(g, net, &net.grant_for(Some(&a)))?;
    Ok(before)
}

/// The system lets the service reach what `a` asks for. Who may not change
/// that hears what does.
pub(crate) fn follow(g: &Global, net: &Net, a: Option<&Away>) -> Result<()> {
    if net.check().is_err() {
        print!("{}", crate::awaynet::limit_note(net, a));
        return Ok(());
    }
    allow(g, net, &net.grant_for(a)).map(|_| ()).map_err(|e| {
        Error::msg(tr!(
            "sync over the internet changed, but what the service may reach did not: {}",
            crate::l10n::translate(e.message())
        ))
    })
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
        let link = "cbb://server?addr=203.0.113.7:443&path=0123456789abcdefghjkmnpqrs";
        let given = format!("server -yes {link}");
        for (line, want) in [
            ("on -yes", Header { name: "on".into(), consent: true, ..header("away") }),
            ("off", Header { name: "off".into(), ..header("away") }),
            ("off -on pi", Header { name: "off".into(), device: "pi".into(), ..header("away") }),
            (given.as_str(), Header { name: "server".into(), link: link.into(), consent: true, ..header("away") }),
            ("server default -yes", Header { name: "server".into(), consent: true, ..header("away") }),
        ] {
            let words: Vec<String> = line.split(' ').map(str::to_string).collect();
            global(&g, &words).unwrap();
            let sent = take(&asked);
            assert_eq!(sent.len(), 1, "{line}");
            assert_eq!(serde_json::to_value(&sent[0]).unwrap(), serde_json::to_value(&want).unwrap(), "{line}");
        }
        for bad in ["sideways", "on now", "off -yes", "off -on", "server -on pi default", "server a b", "allow it"] {
            let words: Vec<String> = bad.split(' ').map(str::to_string).collect();
            assert!(global(&g, &words).is_err_and(|e| is_usage(&e)), "{bad}");
        }
        // A link that does not read is refused without a word of it.
        let e = global(&g, &["server".into(), "-yes".into(), "cbb://server?addr=&path=SECRET".into()]).unwrap_err();
        assert!(!is_usage(&e) && !e.message().contains("SECRET"), "{}", e.message());
        assert!(take(&asked).is_empty(), "a wrong use asks the service nothing");
        std::fs::remove_dir_all(&g.state).unwrap();
        let (g, _) = service("group-cli-global-none", "");
        assert!(global(&g, &[]).unwrap_err().message().contains("in no group"));
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// The link comes on standard input too, one line of it.
    #[test]
    fn the_link_on_standard_input() {
        let read = |s: &str| said_link(&mut s.as_bytes(), false);
        assert_eq!(read("  cbb://server?addr=a.example:443 \ny\n").unwrap(), "cbb://server?addr=a.example:443");
        assert_eq!(read("cbb://server?addr=a.example:443").unwrap(), "cbb://server?addr=a.example:443");
        assert!(read("").is_err() && read("\n").is_err());
        assert_eq!(read(&"x".repeat(9000)).unwrap().len(), LINK_LINE as usize);
        assert_eq!(named("").unwrap().to_string(), "cbb.tools:443");
        assert_eq!(named("cbb://server?addr=a.example:443").unwrap().to_string(), "a.example:443");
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
        let (seen, on, now) = (asked.clone(), Arc::new(Mutex::new(false)), granted.clone());
        let g = crate::tests::fake_service("global-limit", move |m| {
            let mut on = on.lock().unwrap();
            if m.header.op == "devices" {
                let devices = vec![control::Device { this: true, root: true, ..Default::default() }];
                return vec![control::reply(Header { devices, ..Default::default() }, Vec::new())];
            }
            if m.header.op != "status" {
                let reaches = now.lock().unwrap().addrs.iter().map(ToString::to_string).collect::<Vec<_>>();
                seen.lock().unwrap().push(m.header.name.clone());
                if m.header.link.contains("198.51.100.") {
                    // The service asks that server itself.
                    assert_eq!(reaches, ["198.51.100.9", "203.0.113.7"]);
                    return vec![control::failure(&Error::msg("the server cannot be reached"))];
                }
                *on = matches!(m.header.name.as_str(), "on" | "server");
            }
            let away = Away { on: *on, servers: vec!["203.0.113.7".into()], ..Default::default() };
            let s = Status { group: "home".into(), away: Some(away), ..Default::default() };
            vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())]
        });
        let run = |net: &Net, line: &str| {
            let words: Vec<String> = line.split_whitespace().map(str::to_string).collect();
            global_on(&g, net, &words)
        };
        let addrs = || granted.lock().unwrap().addrs.iter().map(ToString::to_string).collect::<Vec<_>>();

        for line in ["on -yes", "off", "server -yes default", "allow"] {
            assert_eq!(run(&net(false), line).unwrap_err().message(), crate::awaynet::NEED_ROOT, "{line}");
        }
        assert!(asked.lock().unwrap().is_empty());
        run(&net(true), "on -yes").unwrap();
        assert_eq!(addrs(), ["203.0.113.7"]);
        // It fits already, so anybody may ask for it.
        run(&net(false), "").unwrap();
        run(&net(true), "allow").unwrap();
        run(&net(true), "off").unwrap();
        assert!(!granted.lock().unwrap().on);
        assert!(run(&net(false), "server default -yes").is_err());
        run(&net(true), "server default -yes").unwrap();
        assert_eq!(addrs(), ["203.0.113.7"]);
        // One of the person's own is let through first, and no longer once
        // nothing comes of it.
        let own = "server -yes cbb://server?addr=198.51.100.9:443";
        assert!(run(&net(true), own).unwrap_err().message().contains("cannot be reached"));
        assert_eq!(addrs(), ["203.0.113.7"]);
        // Another device's own system limits it there.
        run(&net(false), "off -on nas").unwrap();
        assert_eq!(*asked.lock().unwrap(), ["on", "off", "server", "server", "off"]);
        std::fs::remove_dir_all(&g.state).unwrap();
    }
}
