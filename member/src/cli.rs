// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line's commands that change the group or this device's
//! settings, as the Go cbb's (cmd/cbb): each sends one request to the
//! service and says what it did, in the same words.

use crate::control::{Header, Message};
use crate::error::{Error, Result};
use crate::{Global, flag, request};

/// A usage error: main prints it and exits with 2, as the Go cbb.
pub(crate) fn usage(msg: impl Into<String>) -> Error {
    Error::with(tr!("usage: {}", msg.into()), Usage)
}

/// What marks a usage error, whatever language its words are in.
#[derive(Debug)]
struct Usage;

impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("usage")
    }
}

impl std::error::Error for Usage {}

/// Reports whether an error is a usage error: one of usage, or one the
/// commands that systems start say in English.
pub(crate) fn is_usage(e: &Error) -> bool {
    e.find::<Usage>().is_some() || e.message().starts_with("usage: ")
}

/// What to do about a command another device refused, by the catalogue's
/// word (`cbb_core::wire::why`, docs/reference/errors.md, "Refused
/// commands"), in the user's language; None for no word or one this cbb
/// does not know, which keeps the device's own words.
pub(crate) fn refusal(why: &str) -> Option<&'static str> {
    use cbb_core::wire::why as w;
    Some(match why {
        w::PASTE_OFF => tr!(
            "Remote paste is off on that device. Turn it on there: Settings, Advanced, Paste from other devices, or cbb paste-receive on."
        ),
        w::ENTER_OFF => tr!(
            "That device does not take Enter or line breaks. Send one line, or allow Enter there: cbb paste-receive on -enter."
        ),
        w::CONSOLE_OFF => tr!(
            "Only a text console is open on that device, and pasting into consoles is off there: cbb paste-receive on -console allows it."
        ),
        w::APP_CLOSED => tr!(
            "Open the CBB app on that computer. On a Mac, also allow it in System Settings, Privacy & Security, Accessibility."
        ),
        w::NO_TARGET => tr!("Nothing on that device can paste now: no one is signed in, or CBB does not run there."),
        w::LOCKED => tr!("That device is locked, or no one is at it. Unlock it and try again."),
        w::BUSY => tr!("That device did not answer in time. Try again."),
        w::TOO_MANY => tr!("Too many at once. Wait a moment and try again."),
        w::SECRETS_STOPPED => tr!("Secrets are paused in the group until the main device decides."),
        w::COPY_MISSING => tr!("The images or files did not reach that device. Try again."),
        w::ACTION_OFF => {
            tr!("This quick action is off on that device. Its user turns it on there with sudo cbb action enable.")
        }
        w::ACTION_MISSING => tr!("That device has no such quick action."),
        w::ACTION_NOT_FOR_YOU => tr!("That device runs this quick action only for other devices."),
        w::ACTION_KEY_IN_FILE => tr!("That device runs this quick action only for devices whose keys are in hardware."),
        w::HUB_OFF => tr!(
            "That computer cannot be made a hub yet. On it, turn on sync over the internet, or allow it: sudo cbb global hub allow on."
        ),
        w::NOT_A_HUB => tr!("The main device must make that computer a hub first."),
        w::NO_COMMAND => tr!("That device does not have this command."),
        _ => return None,
    })
}

/// Whether a command's only argument asks for its usage, which no device's
/// name or ID can be taken for (Go's helpFlag).
fn help_flag(a: &str) -> bool {
    matches!(a, "-h" | "-help" | "--help")
}

/// One request with the header h, its answer.
fn ask(g: &Global, h: Header) -> Result<Message> {
    request(g, &Message::new(h, Vec::new()))
}

fn header(op: &str) -> Header {
    Header { op: op.into(), ..Default::default() }
}

/// The one argument that names a device, or the usage.
fn one_device<'a>(args: &'a [String], use_: &str) -> Result<&'a str> {
    match args {
        [a] if !help_flag(a) => Ok(a),
        _ => Err(usage(use_)),
    }
}

/// cbb remove.
pub(crate) fn remove(g: &Global, args: &[String]) -> Result<()> {
    let name = one_device(args, tr!("cbb remove <name or device ID>; cbb status lists them"))?;
    let m = ask(g, Header { device: name.into(), ..header("remove") })?;
    println!(
        "{}",
        tr!("Removed {} from the group. The other members refuse it as soon as they hear of it.", m.header.name)
    );
    Ok(())
}

/// cbb rename, on an admin.
pub(crate) fn rename(g: &Global, args: &[String]) -> Result<()> {
    let [name, new_name] = args else {
        return Err(usage(tr!("cbb rename <name or device ID> <new name>; cbb status lists them")));
    };
    let m = ask(g, Header { device: name.clone(), name: new_name.clone(), ..header("rename") })?;
    println!(
        "{}",
        tr!(
            "Renamed {} to {}. The other devices show the new name as soon as they hear of it.",
            m.header.name,
            new_name.trim()
        )
    );
    Ok(())
}

/// cbb takeover and cbb takeover -delay. On the records of 0.6 the root
/// changes only with the recovery key (D-117): the service answers both
/// with an error that points to cbb recovery, which is what they print.
pub(crate) fn takeover(g: &Global, args: &[String]) -> Result<()> {
    if args.first().is_some_and(|a| a == "-delay") {
        let [d] = &args[1..] else {
            return Err(usage(tr!("cbb takeover -delay <duration>, from 0s to 168h, as 72h")));
        };
        if help_flag(d) {
            return Err(usage(tr!("cbb takeover -delay <duration>, from 0s to 168h, as 72h")));
        }
        ask(g, Header { value: d.clone(), ..header("takeover_delay") })?;
        return Ok(());
    }
    let name = one_device(args, tr!("cbb takeover <name or device ID of the lost root>; cbb status shows it"))?;
    ask(g, Header { device: name.into(), ..header("take_over") })?;
    Ok(())
}

/// This device's status, or an error in no group.
fn status_in_group(g: &Global) -> Result<crate::control::Status> {
    let m = ask(g, header("status"))?;
    m.header.status.filter(|s| !s.group.is_empty()).ok_or_else(|| Error::msg(tr!("this device is in no group")))
}

/// cbb ttl: shows or sets how long a copy lives in the group: an ordinary
/// copy and a secret, which every device's copies carry (D-129).
pub(crate) fn ttl(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        tr!("cbb ttl [copy [secret]]: a copy 1m to 1h, a secret 5s to 1m, - keeps one, as cbb ttl 10m 30s")
    }
    match args {
        [] => {}
        [a, ..] if help_flag(a) => return Err(usage(use_text())),
        [_] | [_, _] => {
            let value = args.join(" ");
            crate::service::on_live::ttl_values(&value).map_err(|e| usage(format!("{}: {e}", use_text())))?;
            ask(g, Header { value, ..header("ttl") })?;
        }
        _ => return Err(usage(use_text())),
    }
    let s = status_in_group(g)?;
    println!("{}", ttl_line(s.ttl_ms, s.secret_ttl_ms));
    Ok(())
}

/// A duration as a person reads it: 5m, 1h, 1m30s.
fn short_duration(ms: i64) -> String {
    let mut s = go_duration(ms);
    if s.ends_with("m0s") {
        s.truncate(s.len() - 2);
    }
    if s.ends_with("h0m") {
        s.truncate(s.len() - 2);
    }
    s
}

/// How long a copy and a secret live in the group.
fn ttl_line(ms: i64, secret_ms: i64) -> String {
    tr!(
        "A copy lives {} in the group and a secret {}: a device that always listens holds it until then, and a phone shows it until then.",
        short_duration(ms),
        short_duration(secret_ms)
    )
}

/// A duration in milliseconds as Go's time.Duration prints it: 72h0m0s,
/// 1m0s, 5s, 500ms, 0s.
pub(crate) fn go_duration(ms: i64) -> String {
    if ms == 0 {
        return "0s".into();
    }
    if ms.abs() < 1000 {
        return format!("{ms}ms");
    }
    let sign = if ms < 0 { "-" } else { "" };
    let ms = ms.abs();
    let (h, m, sec, rest) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    let secs =
        if rest == 0 { format!("{sec}s") } else { format!("{sec}.{}s", format!("{rest:03}").trim_end_matches('0')) };
    match (h, m) {
        (0, 0) => format!("{sign}{secs}"),
        (0, _) => format!("{sign}{m}m{secs}"),
        _ => format!("{sign}{h}h{m}m{secs}"),
    }
}

/// cbb keys: shows the group's key level, or sets it on the root.
pub(crate) fn keys(g: &Global, args: &[String]) -> Result<()> {
    match args {
        [] => {
            let s = status_in_group(g)?;
            println!("{}", key_level_line(&s.key_level));
        }
        [a] if !help_flag(a) => {
            let m = ask(g, Header { value: a.clone(), ..header("key_level") })?;
            println!("{}", key_level_line(a));
            if !m.header.below.is_empty() {
                println!(
                    "{}",
                    tr!(
                        "Below it: {}. They stay until you remove them (cbb remove) or take back their admin or hub role.",
                        m.header.below.join(", ")
                    )
                );
            }
        }
        _ => return Err(usage("cbb keys [proven|hardware|files]")),
    }
    Ok(())
}

/// What the group's key level lets in (Go's keyLevelLine).
pub(crate) fn key_level_line(level: &str) -> &'static str {
    match level {
        "proven" => tr!(
            "Key level proven: only keys that attestation proves are in hardware may be the group's root, an admin or a hub."
        ),
        "hardware" => tr!(
            "Key level hardware: only keys in hardware (a TPM, the Secure Enclave, a phone's keystore) may be the group's root, an admin or a hub."
        ),
        "files" => {
            tr!("Key level files: keys in files may be the group's root, an admin or a hub too, each after a warning.")
        }
        _ => "",
    }
}

/// cbb global hubs: the group's main hubs, in the order they serve.
pub(crate) fn hubs(g: &Global, args: &[String]) -> Result<()> {
    if args.is_empty() || matches!(args, [a] if help_flag(a)) {
        return Err(usage(tr!("cbb global hubs <name or ID>..., the group's main hubs in the order they serve")));
    }
    ask(g, Header { hubs: args.to_vec(), ..header("hubs") })?;
    println!(
        "{}",
        tr!("The group's main hubs are now {}, in this order; the other hubs serve after them.", args.join(", "))
    );
    Ok(())
}

/// cbb freeze and cbb unfreeze.
pub(crate) fn freeze(g: &Global, args: &[String], on: bool) -> Result<()> {
    let (op, cmd) = if on { ("freeze", "freeze") } else { ("thaw", "unfreeze") };
    let name = one_device(args, &tr!("cbb {} <name or device ID>; cbb status lists them", cmd))?;
    let m = ask(g, Header { device: name.into(), ..header(op) })?;
    if on {
        println!(
            "{}",
            tr!(
                "Froze {}: it is no admin and the members refuse it as soon as they hear of it.\nAny admin unfreezes it (cbb unfreeze) or removes it (cbb remove).",
                m.header.name
            )
        );
    } else {
        println!("{}", tr!("Unfroze {}: it is an admin again.", m.header.name));
    }
    Ok(())
}

/// cbb admin, on the group's root.
pub(crate) fn admin(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        tr!("cbb admin [-allow-file-key | -revoke] <name or device ID>; cbb status lists them")
    }
    let mut allow = false;
    let mut revoke = false;
    let mut names = Vec::new();
    for a in args {
        match flag(a) {
            Some("allow-file-key") => allow = true,
            Some("revoke") => revoke = true,
            Some(_) if names.is_empty() => return Err(usage(use_text())),
            _ => names.push(a.clone()),
        }
    }
    let [name] = names.as_slice() else { return Err(usage(use_text())) };
    if revoke {
        if allow {
            return Err(usage(use_text()));
        }
        let m = ask(g, Header { device: name.clone(), ..header("take_admin") })?;
        println!("{}", tr!("{} is no admin any more: it stays in the group.", m.header.name));
        return Ok(());
    }
    let m = ask(g, Header { device: name.clone(), allow_file_key: allow, ..header("make_admin") })?;
    println!("{}", tr!("{} is an admin now: it can admit and remove devices, and other admins.", m.header.name));
    if allow {
        println!(
            "{}",
            tr!(
                "If it keeps its keys in a file, guard it: whoever copies that file acts as an admin, other admins' removal included, until another admin removes {}.",
                m.header.name
            )
        );
    }
    Ok(())
}

/// cbb resolve, on the group's root.
pub(crate) fn resolve(g: &Global, args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err(usage(tr!(
            "cbb resolve; on the group's root, it voids both histories of every key that signed two (cbb status shows them)"
        )));
    }
    let m = ask(g, header("resolve"))?;
    println!(
        "{}",
        tr!(
            "Voided both histories of {}: each goes on from the record before them, and signs again what it still needs.\nCheck that the group's devices are the ones you expect (cbb status): records signed with a stolen key are gone too.",
            m.header.name
        )
    );
    Ok(())
}

/// cbb handover: like cbb takeover, the service answers it with an error
/// that points to cbb recovery (D-117).
pub(crate) fn handover(g: &Global, args: &[String]) -> Result<()> {
    let name = one_device(args, tr!("cbb handover <name or device ID of an admin>; cbb status shows it"))?;
    ask(g, Header { device: name.into(), ..header("hand_over") })?;
    Ok(())
}

/// cbb mute and cbb unmute, on an admin.
pub(crate) fn mute(g: &Global, args: &[String], unmute: bool) -> Result<()> {
    let use_ = if unmute { "cbb unmute -on DEVICE" } else { "cbb mute -on DEVICE [-for DURATION]" };
    let (mut on, mut for_ms) = (String::new(), 0i64);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("on") => on = it.next().cloned().ok_or_else(|| usage(use_))?,
            Some("for") if !unmute => {
                let d = it.next().ok_or_else(|| usage(use_))?;
                for_ms = crate::go_duration_ms(d).ok_or_else(|| usage(use_))?;
                if !(1..=crate::mute::MAX_MS).contains(&for_ms) {
                    return Err(usage(tr!("-for is from 1ms to {}", go_duration(crate::mute::MAX_MS))));
                }
            }
            _ => return Err(usage(use_)),
        }
    }
    if on.is_empty() {
        return Err(usage(tr!("{}\ncbb sync off turns this device's own sync off.", use_)));
    }
    let op = if unmute { "unmute" } else { "mute" };
    ask(g, Header { device: on.clone(), for_ms, ..header(op) })?;
    if unmute {
        println!("{}", tr!("{} is no longer muted: its copies reach the group again.", on));
    } else if for_ms > 0 {
        let until = local_minute(crate::uptime::wall_ms() + for_ms);
        println!("{}", tr!("{} is muted until {}: its copies do not reach the group.", on, until));
    } else {
        println!("{}", tr!("{} is muted until an admin unmutes it: its copies do not reach the group.", on));
    }
    Ok(())
}

/// A moment as Go's "2006-01-02 15:04" in local time.
pub(crate) fn local_minute(ms: i64) -> String {
    let t = crate::sys::local_time_at(ms);
    format!("{:04}-{:02}-{:02} {:02}:{:02}", t.year, t.month, t.day, t.hour, t.minute)
}

/// cbb config: shows or sets the largest copy of images and files.
pub(crate) fn config(g: &Global, args: &[String]) -> Result<()> {
    let (name, value) = match args {
        [] => (String::new(), String::new()),
        [n, v] => (n.clone(), v.clone()),
        _ => {
            return Err(usage(tr!("cbb config\n       cbb config max-copy|max-copy-away SIZE (such as 200MiB)")));
        }
    };
    let m = ask(g, Header { name, value, ..header("config") })?;
    let media = m.header.status.and_then(|s| s.media).ok_or_else(|| {
        Error::msg(tr!("this device is in no group; run cbb new here to start one, or cbb pair to join one"))
    })?;
    println!(
        "{}",
        tr!(
            "max-copy       {}  the largest copy of images and files this device sends or fetches at home",
            crate::copies::size_text(media.max_copy)
        )
    );
    println!("{}", tr!("max-copy-away  {}  the same over the internet", crate::copies::size_text(media.max_copy_away)));
    Ok(())
}

/// cbb network: takes this network as one where the group is.
pub(crate) fn network(g: &Global, args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err(usage("cbb network"));
    }
    ask(g, header("network"))?;
    println!(
        "{}",
        tr!("This network is one where the group is now: this computer publishes itself and takes connections here.")
    );
    Ok(())
}

/// cbb new: a group with this computer as its root.
pub(crate) fn new(g: &Global, args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err(usage(tr!("new takes no arguments")));
    }
    let m = ask(g, header("new"))?;
    let s = m.header.status.unwrap_or_default();
    println!("{}", tr!("Created the group {}; this computer is its root.", s.group));
    if s.key_level == "files" {
        println!(
            "{}",
            tr!(
                "Its root key is a file here: guard this computer, since whoever copies the file can act as the group's root. A group made on a phone keeps its root key in the phone's hardware."
            )
        );
    }
    if !s.key_problem.is_empty() {
        println!("{}", tr!("This computer's own key is in a file too, although it has a TPM: {}.", s.key_problem));
    }
    if let Ok(sheet) = serde_json::from_slice::<RecoverySheet>(&m.payload) {
        println!();
        println!(
            "{}",
            tr!(
                "The group's recovery key, shown this once and kept nowhere: write it on paper, or print this screen, and keep it apart from your devices. With it you take the group back if this computer is lost (cbb recovery)."
            )
        );
        println!();
        for line in sheet.sheet.lines() {
            println!("    {line}");
        }
        println!();
        print!("{}", crate::qr(&sheet.qr));
        println!();
    }
    println!(
        "{}",
        tr!(
            "Add a device: cbb pair here opens a pairing window; on the new computer type its six digits (cbb pair -code), or scan its QR code with the new phone."
        )
    );
    Ok(())
}

/// The recovery sheet that cbb new shows once.
#[derive(serde::Deserialize)]
struct RecoverySheet {
    sheet: String,
    qr: String,
}

/// The most cbb recovery reads: the QR code's text with its admin CA fits
/// well within it, as the core's own limit.
const MAX_SHEET_TEXT: usize = 4096;

/// One line of standard input without echo where it is a terminal, at most
/// limit bytes, trimmed, as Go's readSecretLine.
fn read_secret_line(limit: usize) -> Result<String> {
    use std::io::{BufRead, Read};
    let _quiet = crate::sys::NoEcho::new();
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .take(limit as u64 + 1)
        .read_line(&mut line)
        .map_err(|e| Error::with(tr!("cannot read standard input"), e))?;
    if line.trim_end_matches(['\r', '\n']).len() > limit {
        return Err(Error::msg(tr!("that is longer than {} characters", limit)));
    }
    Ok(line.trim().to_string())
}

/// cbb recovery: claims the group with its recovery key, typed from the
/// sheet or its QR code's text, or on a YubiKey with -yubikey, as Go's
/// cmdRecovery. The key comes from standard input, never the command line.
pub(crate) fn recovery(g: &Global, args: &[String]) -> Result<()> {
    use std::io::{IsTerminal, Write as _};
    fn use_text() -> &'static str {
        tr!(
            "cbb recovery [-yubikey] [-leave NAME]..., then type the recovery key from the sheet (or paste its QR code's text), or with -yubikey the YubiKey's PIN; -leave names a device that does not stay in the group, such as a lost root"
        )
    }
    let mut h = Header { kind: "secret".into(), ..header("recover") };
    let mut i = 0;
    while i < args.len() {
        match flag(&args[i]) {
            Some("yubikey") => h.name = "yubikey".into(),
            Some("leave") => {
                let name = args.get(i + 1).filter(|n| !n.starts_with('-')).ok_or_else(|| usage(use_text()))?;
                h.leave.push(name.clone());
                i += 1;
            }
            _ => return Err(usage(use_text())),
        }
        i += 1;
    }
    let terminal = std::io::stdin().is_terminal();
    // Who stays and who leaves, asked once before the key is typed: a
    // change of root cannot be undone.
    if terminal && let Ok(m) = request(g, &Message::new(header("devices"), Vec::new())) {
        let leaves = |d: &crate::control::Device| {
            h.leave
                .iter()
                .any(|n| d.name.eq_ignore_ascii_case(n) || (n.len() >= 4 && d.id.starts_with(&n.to_lowercase())))
        };
        let (gone, stay): (Vec<_>, Vec<_>) = m.header.devices.iter().partition(|d| leaves(d));
        let names = |v: &[&crate::control::Device]| v.iter().map(|d| d.name.as_str()).collect::<Vec<_>>().join(", ");
        println!("{}", tr!("Stays in the group: {}", names(&stay)));
        if !gone.is_empty() {
            println!("{}", tr!("Leaves the group: {}", names(&gone)));
        }
        print!("{}", tr!("Make this computer the group's root, with these devices? [y/N] "));
        std::io::stdout().flush().ok();
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).ok();
        if !matches!(line.trim().to_lowercase().as_str(), "y" | "yes") {
            println!("{}", tr!("Nothing changed."));
            std::process::exit(1);
        }
    }
    let card = h.name == "yubikey";
    if terminal {
        if card {
            eprint!(
                "{}",
                tr!("Plug in the YubiKey with the group's recovery key, then type its PIN and press Enter: ")
            );
        } else {
            eprintln!(
                "{}",
                tr!(
                    "Type the recovery key from the sheet, in groups of four, or paste the text of its QR code, then press Enter (it does not show):"
                )
            );
        }
    }
    let text = read_secret_line(if card { 64 } else { MAX_SHEET_TEXT })?;
    if text.is_empty() {
        return Err(usage(if card { tr!("no PIN was typed") } else { tr!("no recovery key was typed") }));
    }
    if card && terminal {
        eprintln!("{}", tr!("Touch the YubiKey when it blinks."));
    }
    let m = request(g, &Message::new(h, text.into_bytes()))?;
    // The group changes its root at once (rule 33).
    if m.header.done {
        println!(
            "{}",
            tr!(
                "This device is the group's root now, by its recovery key, and every device stays in the group; cbb remove takes out a lost one. The service restarts to sign with its new root key."
            )
        );
        return Ok(());
    }
    // A recovery that the service did not finish says so, rather than
    // ending without a word.
    Err(Error::msg(tr!("the service did not make this device the group's root; cbb status shows the group")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_print_as_go_does() {
        for (ms, want) in [
            (0, "0s"),
            (500, "500ms"),
            (5_000, "5s"),
            (60_000, "1m0s"),
            (90_000, "1m30s"),
            (3_600_000, "1h0m0s"),
            (72 * 3_600_000, "72h0m0s"),
            (1_500, "1.5s"),
        ] {
            assert_eq!(go_duration(ms), want);
        }
    }

    #[test]
    fn ttl_line_drops_zero_units() {
        assert!(ttl_line(60_000, 5_000).contains(" 1m in the group and a secret 5s:"));
        assert!(ttl_line(3_600_000, 60_000).contains(" 1h in the group and a secret 1m:"));
        assert!(ttl_line(90_000, 30_000).contains(" 1m30s in the group and a secret 30s:"));
    }

    /// The group commands send the service what docs/reference/cli.md
    /// gives them, and refuse arguments out of their usage before asking
    /// it anything.
    #[cfg(unix)]
    #[test]
    fn group_commands_ask_the_service_what_their_usage_says() {
        use crate::control::{self, Status};
        use std::sync::{Arc, Mutex};
        let sent: Arc<Mutex<Vec<Header>>> = Arc::default();
        let seen = sent.clone();
        let g = crate::tests::fake_service("cli-group", move |m| {
            seen.lock().unwrap().push(m.header.clone());
            let named = Header { name: m.header.device.clone(), ..Default::default() };
            match m.header.op.as_str() {
                "take_over" | "hand_over" | "takeover_delay" => {
                    vec![control::failure(&Error::msg("the root changes only with the recovery key: cbb recovery"))]
                }
                "key_level" => {
                    vec![control::reply(Header { below: vec!["pi".into()], ..Default::default() }, Vec::new())]
                }
                "status" => {
                    let s = Status { group: "home".into(), key_level: "hardware".into(), ..Default::default() };
                    vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())]
                }
                "config" => {
                    let media = control::Media { max_copy: 100 << 20, max_copy_away: 25 << 20, ..Default::default() };
                    let s = Status { media: Some(media), ..Default::default() };
                    vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())]
                }
                "new" => {
                    let s = Status {
                        group: "home".into(),
                        key_level: "files".into(),
                        key_problem: "the TPM refused".into(),
                        ..Default::default()
                    };
                    let sheet = br#"{"sheet":"AAAA BBBB\nCCCC DDDD","qr":"cbb-recovery:x"}"#.to_vec();
                    vec![control::reply(Header { status: Some(s), ..Default::default() }, sheet)]
                }
                _ => vec![control::reply(named, Vec::new())],
            }
        });
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let take = || std::mem::take(&mut *sent.lock().unwrap());
        let refused = |r: Result<()>| assert!(r.as_ref().is_err_and(is_usage), "{:?}", r.err());

        // cbb mute -on DEVICE [-for DURATION], from 1ms to 720h.
        mute(&g, &a(&["-on", "tv", "-for", "90m"]), false).unwrap();
        mute(&g, &a(&["-on", "tv"]), false).unwrap();
        mute(&g, &a(&["-on", "tv", "-for", "720h"]), false).unwrap();
        mute(&g, &a(&["-on", "tv"]), true).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.device, h.for_ms)).collect();
        assert_eq!(
            ops,
            [
                ("mute".to_string(), "tv".to_string(), 90 * 60_000),
                ("mute".into(), "tv".into(), 0),
                ("mute".into(), "tv".into(), 720 * 3_600_000),
                ("unmute".into(), "tv".into(), 0),
            ]
        );
        for (args, unmute) in [
            (&["-on", "tv", "-for", "721h"][..], false),
            (&["-on", "tv", "-for", "0s"], false),
            (&["-on", "tv", "-for", "soon"], false),
            (&["-on", "tv", "-for"], false),
            (&["-on"], false),
            (&[], false),
            (&["tv"], false),
            (&["-on", "tv", "-for", "1h"], true),
        ] {
            refused(mute(&g, &a(args), unmute));
        }

        // cbb admin [-allow-file-key] NAME and cbb admin -revoke NAME.
        admin(&g, &a(&["pi"])).unwrap();
        admin(&g, &a(&["-allow-file-key", "pi"])).unwrap();
        admin(&g, &a(&["-revoke", "pi"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.device, h.allow_file_key)).collect();
        assert_eq!(
            ops,
            [
                ("make_admin".to_string(), "pi".to_string(), false),
                ("make_admin".into(), "pi".into(), true),
                ("take_admin".into(), "pi".into(), false),
            ]
        );
        for args in [&[][..], &["pi", "tv"], &["-revoke", "-allow-file-key", "pi"], &["-other", "pi"]] {
            refused(admin(&g, &a(args)));
        }

        // cbb takeover and cbb handover are unavailable: the service's
        // error points to cbb recovery (D-117).
        for r in [takeover(&g, &a(&["root"])), takeover(&g, &a(&["-delay", "72h"])), handover(&g, &a(&["pi"]))] {
            let e = r.unwrap_err();
            assert!(!is_usage(&e) && e.to_string().contains("cbb recovery"), "{e}");
        }
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.device, h.value)).collect();
        assert_eq!(
            ops,
            [
                ("take_over".to_string(), "root".to_string(), String::new()),
                ("takeover_delay".into(), String::new(), "72h".into()),
                ("hand_over".into(), "pi".into(), String::new()),
            ]
        );
        for args in [&[][..], &["-delay"], &["-delay", "-h"], &["-delay", "1h", "2h"], &["--help"], &["a", "b"]] {
            refused(takeover(&g, &a(args)));
        }
        refused(handover(&g, &a(&[])));

        // cbb resolve, cbb network and cbb new take no arguments.
        resolve(&g, &[]).unwrap();
        network(&g, &[]).unwrap();
        new(&g, &[]).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| h.op).collect();
        assert_eq!(ops, ["resolve", "network", "new"]);
        refused(resolve(&g, &a(&["x"])));
        refused(network(&g, &a(&["x"])));
        refused(new(&g, &a(&["x"])));

        // cbb keys [proven|hardware|files].
        keys(&g, &[]).unwrap();
        keys(&g, &a(&["proven"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.value)).collect();
        assert_eq!(ops, [("status".to_string(), String::new()), ("key_level".into(), "proven".into())]);
        refused(keys(&g, &a(&["-h"])));
        refused(keys(&g, &a(&["files", "x"])));

        // cbb global hubs NAME..., in the order they serve.
        hubs(&g, &a(&["mac", "pi"])).unwrap();
        assert_eq!(take().pop().unwrap().hubs, ["mac", "pi"]);
        refused(hubs(&g, &[]));
        refused(hubs(&g, &a(&["-help"])));

        // cbb freeze and cbb unfreeze NAME.
        freeze(&g, &a(&["pi"]), true).unwrap();
        freeze(&g, &a(&["pi"]), false).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.device)).collect();
        assert_eq!(ops, [("freeze".to_string(), "pi".to_string()), ("thaw".into(), "pi".into())]);
        refused(freeze(&g, &[], true));
        refused(freeze(&g, &a(&["a", "b"]), false));

        // cbb ttl [COPY [SECRET]]: values out of their ranges never reach
        // the service.
        ttl(&g, &a(&["10m", "30s"])).unwrap();
        ttl(&g, &a(&["-", "30s"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.value)).collect();
        assert_eq!(
            ops,
            [
                ("ttl".to_string(), "10m 30s".to_string()),
                ("status".into(), String::new()),
                ("ttl".into(), "- 30s".into()),
                ("status".into(), String::new()),
            ]
        );
        for args in [&["2h"][..], &["10m", "2m"], &["30s"], &["1m", "1m", "1m"], &["-h"]] {
            refused(ttl(&g, &a(args)));
        }
        assert!(take().is_empty(), "a refused ttl asks the service nothing");

        // cbb config, and cbb config NAME SIZE.
        config(&g, &[]).unwrap();
        config(&g, &a(&["max-copy", "200MiB"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.name, h.value)).collect();
        assert_eq!(
            ops,
            [
                ("config".to_string(), String::new(), String::new()),
                ("config".into(), "max-copy".into(), "200MiB".into()),
            ]
        );
        refused(config(&g, &a(&["max-copy"])));
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// With no group, the commands that show the group say so.
    #[cfg(unix)]
    #[test]
    fn commands_that_show_the_group_say_when_there_is_none() {
        use crate::control;
        let g = crate::tests::fake_service("cli-nogroup", |_| vec![control::reply(Header::default(), Vec::new())]);
        for r in [keys(&g, &[]), ttl(&g, &[])] {
            assert!(r.unwrap_err().to_string().contains("in no group"));
        }
        assert!(config(&g, &[]).unwrap_err().to_string().contains("in no group"));
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// Every word of docs/reference/errors.md, "Refused commands", has
    /// its advice, which names what the table says to do; a word cbb does
    /// not know keeps the device's own words.
    #[test]
    fn every_refusal_word_has_its_advice() {
        for (word, advice) in [
            ("paste_off", "cbb paste-receive on"),
            ("enter_off", "cbb paste-receive on -enter"),
            ("console_off", "cbb paste-receive on -console"),
            ("app_closed", "Accessibility"),
            ("no_target", "no one is signed in"),
            ("locked", "Unlock it"),
            ("busy", "Try again"),
            ("too_many", "Wait a moment"),
            ("secrets_stopped", "main device decides"),
            ("copy_missing", "Try again"),
            ("action_off", "sudo cbb action enable"),
            ("action_missing", "no such quick action"),
            ("action_not_for_you", "other devices"),
            ("action_key_in_file", "hardware"),
            ("hub_off", "sudo cbb global hub allow on"),
            ("not_a_hub", "a hub first"),
            ("no_command", "this command"),
        ] {
            let got = refusal(word).unwrap_or_else(|| panic!("{word} has no advice"));
            assert!(got.contains(advice), "{word}: {got}");
        }
        for word in ["", "unknown", "PASTE_OFF"] {
            assert_eq!(refusal(word), None, "{word:?}");
        }
    }

    /// cbb recovery takes only -yubikey and -leave NAME
    /// (docs/reference/cli.md): any other argument, or -leave without a
    /// name, is a usage error before the service is asked or a key read.
    #[test]
    fn recovery_refuses_arguments_out_of_its_usage() {
        let g = Global::at(std::env::temp_dir().join("cbb-recovery-usage"), "/nonexistent/cbb.sock".into());
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for args in [a(&["-pin"]), a(&["-leave"]), a(&["-leave", "-yubikey"]), a(&["pi"]), a(&["-yubikey", "-leave"])] {
            let r = recovery(&g, &args);
            assert!(r.as_ref().is_err_and(is_usage), "{args:?}: {:?}", r.err());
        }
    }

    #[test]
    fn usage_errors_are_told_apart() {
        assert!(is_usage(&usage("cbb network")));
        assert!(!is_usage(&Error::msg("this device is in no group")));
    }
}
