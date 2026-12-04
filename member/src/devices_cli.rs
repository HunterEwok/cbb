// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line's devices near this one, as the Go cbb's (cmd/cbb):
//! cbb keyboard, this computer as a Bluetooth keyboard, and cbb remote,
//! this device as a TV's remote. The service's peripherals (cbb-helper)
//! do the work; these say how they stand.

use std::io::Read;

use serde::Deserialize;

use crate::cli::usage;
use crate::control::{Header, Message};
use crate::error::{Context, Error, Result};
use crate::{Global, flag, request};

/// The Bluetooth keyboard in the status, as Go's control.Keyboard.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Keyboard {
    on: bool,
    layout: String,
    rate: i64,
    pastes: bool,
    connected: bool,
    visible_until_ms: i64,
    problem: String,
    asking: Option<KeyboardHost>,
    hosts: Vec<KeyboardHost>,
}

/// A device paired with the keyboard, or asking to, as Go's
/// control.KeyboardHost.
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct KeyboardHost {
    name: String,
    address: String,
}

/// A TV in the status, as Go's control.TV.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Tv {
    name: String,
    kind: String,
    host: String,
    pastes: bool,
    pairing: bool,
}

/// A text to type: TEXT, or standard input without its last line ending.
fn text(rest: &[String]) -> Result<Vec<u8>> {
    if let [t] = rest {
        return Ok(t.as_bytes().to_vec());
    }
    let mut b = Vec::new();
    std::io::stdin().take(1 << 20).read_to_end(&mut b).context(tr!("cannot read standard input"))?;
    if b.last() == Some(&b'\n') {
        b.pop();
    }
    Ok(b)
}

/// cbb keyboard: shows or sets this computer as a Bluetooth keyboard,
/// makes it visible to a new device, or types a text on the connected one,
/// as Go's cmdKeyboard.
pub(crate) fn keyboard(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        "cbb keyboard [on [-layout us|ru] [-rate N] [-pastes] | off | pair | accept ADDRESS | refuse ADDRESS | forget ADDRESS | type [TEXT]]"
    }
    let (mut verb, args) = match args {
        [v, rest @ ..] if flag(v).is_none() => (v.clone(), rest),
        _ => (String::new(), args),
    };
    let (mut layout, mut rate, mut pastes) = (String::new(), 0i64, false);
    let mut rest: Vec<String> = Vec::new();
    if verb == "type" {
        rest = args.to_vec();
    } else {
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match flag(a) {
                Some("layout") => layout = it.next().cloned().ok_or_else(|| usage(use_text()))?,
                Some("rate") => {
                    rate = it.next().and_then(|r| r.parse().ok()).ok_or_else(|| usage(use_text()))?;
                }
                Some("pastes") => pastes = true,
                Some(_) => return Err(usage(use_text())),
                None => {
                    rest.push(a.clone());
                    rest.extend(it.by_ref().cloned());
                }
            }
        }
        if verb.is_empty() && !rest.is_empty() {
            verb = rest.remove(0);
        }
    }
    let mut h = Header { op: "keyboard".into(), name: verb.clone(), ..Default::default() };
    let mut payload = Vec::new();
    match verb.as_str() {
        "on" if rest.is_empty() => {
            let mut k = serde_json::Map::new();
            if !layout.is_empty() {
                k.insert("layout".into(), layout.into());
            }
            if rate != 0 {
                k.insert("rate".into(), rate.into());
            }
            if pastes {
                k.insert("pastes".into(), true.into());
            }
            h.keyboard = Some(serde_json::Value::Object(k));
        }
        _ if !layout.is_empty() || rate != 0 || pastes => return Err(usage(use_text())),
        "" | "off" | "pair" if rest.is_empty() => {}
        "accept" | "refuse" | "forget" if rest.len() == 1 => h.device = rest[0].clone(),
        "type" if rest.len() <= 1 => payload = text(&rest)?,
        _ => return Err(usage(use_text())),
    }
    let m = request(g, &Message::new(h, payload))?;
    if verb == "type" {
        println!("{}", tr!("Typed."));
        return Ok(());
    }
    let k = keyboard_of(m)?;
    println!("{}", keyboard_line(&k));
    if verb == "pair" {
        answer_pairing(g, &k)?;
    }
    Ok(())
}

/// The keyboard in an answer's status.
fn keyboard_of(m: Message) -> Result<Keyboard> {
    m.header
        .status
        .and_then(|s| s.keyboard)
        .and_then(|k| serde_json::from_value::<Keyboard>(k).ok())
        .ok_or_else(|| Error::msg(tr!("this computer cannot be a Bluetooth keyboard")))
}

/// After cbb keyboard pair at a terminal: waits for a device to ask while
/// the keyboard is visible, shows it and asks the user, and answers. A
/// device pairs only on a yes; elsewhere, cbb keyboard accept answers.
fn answer_pairing(g: &Global, k: &Keyboard) -> Result<()> {
    use std::io::{IsTerminal, Write};
    if !std::io::stdin().is_terminal() {
        println!("{}", tr!("When a device asks to pair, cbb keyboard shows it; cbb keyboard accept ADDRESS lets it."));
        return Ok(());
    }
    let mut until = k.visible_until_ms;
    let asking = loop {
        if until == 0 || crate::update::now_ms() > until {
            println!("{}", tr!("No device asked to pair."));
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        let m = request(g, &Message::new(Header { op: "keyboard".into(), ..Default::default() }, Vec::new()))?;
        let k = keyboard_of(m)?;
        if let Some(a) = k.asking {
            break a;
        }
        until = k.visible_until_ms;
    };
    print!("{}", tr!("{} ({}) asks to pair with this keyboard. Let it? [y/N] ", asking.name, asking.address));
    std::io::stdout().flush().ok();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).context(tr!("cannot read the answer"))?;
    let yes = matches!(line.trim(), "y" | "Y" | "yes" | "Yes");
    let verb = if yes { "accept" } else { "refuse" };
    let h = Header { op: "keyboard".into(), name: verb.into(), device: asking.address.clone(), ..Default::default() };
    request(g, &Message::new(h, Vec::new()))?;
    println!("{}", if yes { tr!("It pairs now; connect it from the device.") } else { tr!("Refused.") });
    Ok(())
}

/// How the Bluetooth keyboard stands, as Go's keyboardLine.
fn keyboard_line(k: &Keyboard) -> String {
    if !k.on {
        return tr!("The Bluetooth keyboard is off: cbb keyboard on makes this computer one, for a TV, a tablet or a computer near it.").into();
    }
    let mut line =
        tr!("The Bluetooth keyboard is on, typing in the {} layout at {} characters a second", k.layout, k.rate);
    if k.pastes {
        line += tr!("; remote pastes go to the device it types into");
    }
    if !k.problem.is_empty() {
        return tr!("{}.\nIt does not run: {}", line, crate::l10n::translate(&k.problem));
    }
    if k.connected {
        line += tr!(". A device is connected");
    } else {
        line += tr!(". No device is connected; pair one with cbb keyboard pair, then connect it from the device");
    }
    if k.visible_until_ms != 0 {
        let t = crate::sys::local_time_at(k.visible_until_ms);
        line += &tr!(
            ". New devices find it until {}:{}:{}",
            format!("{:02}", t.hour),
            format!("{:02}", t.minute),
            format!("{:02}", t.second)
        );
    }
    line += ".";
    if let Some(a) = &k.asking {
        line += &tr!(
            "\n{} ({}) asks to pair: cbb keyboard accept {} lets it, cbb keyboard refuse {} does not.",
            a.name,
            a.address,
            a.address,
            a.address
        );
    }
    for h in &k.hosts {
        line += &tr!("\nPaired: {} ({}); cbb keyboard forget {} removes it.", h.name, h.address, h.address);
    }
    line
}

/// What cbb remote takes, as Go's remoteUsage.
fn remote_use() -> &'static str {
    "cbb remote [add [-appletv | -roku -consent] [-name NAME] ADDRESS | code | cancel | remove TV | pastes TV on|off | type [-tv TV] [TEXT]]"
}

/// cbb remote: shows the TVs this device is the remote of, pairs with one,
/// sends the remote pastes to one, or types a text on one, as Go's
/// cmdRemote. Flags may come before, between and after the words.
pub(crate) fn remote(g: &Global, args: &[String]) -> Result<()> {
    let (mut roku, mut apple, mut consent) = (false, false, false);
    let (mut name, mut tv) = (String::new(), String::new());
    let mut words: Vec<String> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("roku") => roku = true,
            Some("appletv") => apple = true,
            Some("consent") => consent = true,
            Some("name") => name = it.next().cloned().ok_or_else(|| usage(remote_use()))?,
            Some("tv") => tv = it.next().cloned().ok_or_else(|| usage(remote_use()))?,
            Some(_) => return Err(usage(remote_use())),
            None => words.push(a.clone()),
        }
    }
    let (verb, rest) = match words.split_first() {
        Some((v, r)) => (v.clone(), r.to_vec()),
        None => (String::new(), Vec::new()),
    };
    if verb != "add" && (roku || apple || consent || !name.is_empty())
        || verb != "type" && !tv.is_empty()
        || roku && apple
    {
        return Err(usage(remote_use()));
    }
    let mut h = Header { op: "remote".into(), name: verb.clone(), ..Default::default() };
    let mut payload = Vec::new();
    match (verb.as_str(), rest.as_slice()) {
        ("", []) | ("cancel", []) => {}
        ("add", [address]) => {
            (h.address, h.new_name, h.consent) = (address.clone(), name, consent);
            if roku {
                h.value = "roku".into();
            } else if apple {
                h.value = "appletv".into();
            }
        }
        // The TV's code from standard input, never the command line, as
        // the other codes.
        ("code", []) => {
            use std::io::{IsTerminal, Write};
            if std::io::stdin().is_terminal() {
                print!("{}", tr!("Code the TV shows: "));
                std::io::stdout().flush().ok();
            }
            let mut line = String::new();
            std::io::stdin().read_line(&mut line).context(tr!("cannot read the code"))?;
            h.code = line.trim().to_string();
            if h.code.is_empty() {
                return Err(usage(remote_use()));
            }
        }
        ("remove", [tv]) => h.device = tv.clone(),
        ("pastes", [tv, on]) if on == "on" || on == "off" => (h.device, h.value) = (tv.clone(), on.clone()),
        ("type", r) if r.len() <= 1 => {
            h.device = tv;
            payload = text(r)?;
        }
        _ => return Err(usage(remote_use())),
    }
    let m = request(g, &Message::new(h, payload))?;
    match verb.as_str() {
        "type" => println!("{}", tr!("Typed.")),
        "add" if apple => {
            println!("{}", tr!("The Apple TV shows a PIN now: run cbb remote code and type it within two minutes."))
        }
        "add" if !roku => {
            println!("{}", tr!("The TV shows a code now: run cbb remote code and type it within two minutes."))
        }
        _ => {
            let tvs: Vec<Tv> = m
                .header
                .status
                .map(|s| s.tvs.into_iter().filter_map(|t| serde_json::from_value(t).ok()).collect())
                .unwrap_or_default();
            print!("{}", remote_lines(&tvs));
        }
    }
    Ok(())
}

/// The TVs, one a line, as Go's remoteLines.
fn remote_lines(tvs: &[Tv]) -> String {
    if tvs.is_empty() {
        return tr!("This device is the remote of no TV: cbb remote add ADDRESS pairs with an Android TV or a Google TV, cbb remote add -appletv ADDRESS with an Apple TV, cbb remote add -roku -consent ADDRESS takes a Roku.\n").into();
    }
    let mut w = String::new();
    for t in tvs {
        let kind = match t.kind.as_str() {
            "roku" => tr!("Roku, plain HTTP"),
            "appletv" => tr!("Apple TV"),
            _ => tr!("Android TV"),
        };
        if t.pairing {
            let what = if t.kind == "appletv" { "a PIN" } else { "a code" };
            w += &tr!("Pairing with the TV at {}: it shows {} for cbb remote code.\n", t.host, what);
        } else if t.pastes {
            w += &tr!("{} ({}) at {}: remote pastes go to it.\n", t.name, kind, t.host);
        } else {
            w += &format!("{} ({kind}) at {}.\n", t.name, t.host);
        }
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let mut k = Keyboard { on: true, layout: "us".into(), rate: 20, connected: true, ..Default::default() };
        assert_eq!(
            keyboard_line(&k),
            "The Bluetooth keyboard is on, typing in the us layout at 20 characters a second. A device is connected."
        );
        k.asking = Some(KeyboardHost { name: "TV".into(), address: "AA:BB:CC:DD:EE:01".into() });
        k.hosts = vec![KeyboardHost { name: "Tablet".into(), address: "AA:BB:CC:DD:EE:02".into() }];
        assert_eq!(
            keyboard_line(&k),
            "The Bluetooth keyboard is on, typing in the us layout at 20 characters a second. A device is connected.\n\
             TV (AA:BB:CC:DD:EE:01) asks to pair: cbb keyboard accept AA:BB:CC:DD:EE:01 lets it, cbb keyboard refuse AA:BB:CC:DD:EE:01 does not.\n\
             Paired: Tablet (AA:BB:CC:DD:EE:02); cbb keyboard forget AA:BB:CC:DD:EE:02 removes it."
        );
        let tvs = [
            Tv {
                name: "Living room".into(),
                kind: "androidtv".into(),
                host: "10.0.0.5".into(),
                pastes: true,
                ..Default::default()
            },
            Tv { kind: "appletv".into(), host: "10.0.0.6".into(), pairing: true, ..Default::default() },
        ];
        assert_eq!(
            remote_lines(&tvs),
            "Living room (Android TV) at 10.0.0.5: remote pastes go to it.\nPairing with the TV at 10.0.0.6: it shows a PIN for cbb remote code.\n"
        );
    }
}
