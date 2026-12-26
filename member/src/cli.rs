// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The command line's commands that change the group or this device's
//! settings, as the Go cbb's (cmd/cbb): each sends one request to the
//! service and says what it did, in the same words.

use std::path::Path;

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
/// word (`cbb_core::refusal`, docs/reference/errors.md, "Refused
/// commands"), in the user's language; None for no word or one this cbb
/// does not know, which keeps the device's own words.
pub(crate) fn refusal(why: &str) -> Option<&'static str> {
    use cbb_core::refusal as w;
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
        w::COPY_MISSING => tr!("The images or files did not reach that device. Try again."),
        w::ACTION_OFF => {
            tr!("This quick action is off on that device. Its user turns it on there with sudo cbb action enable.")
        }
        w::ACTION_MISSING => tr!("That device has no such quick action."),
        w::ACTION_NOT_FOR_YOU => tr!("That device runs this quick action only for other devices."),
        w::ACTION_KEY_IN_FILE => tr!("That device runs this quick action only for devices whose keys are in hardware."),
        w::HUB_OFF => tr!("That computer becomes a hub once sync over the internet is turned on there."),
        w::NOT_A_HUB => tr!("That device cannot be a hub."),
        w::NO_USER => tr!("Nobody is signed in at that computer, and this runs in the session of its user."),
        w::NO_FILES => tr!("That device does not take files."),
        w::TOO_LARGE => tr!("That is more than that device takes at once. Send less, or raise it there: cbb config."),
        w::NO_ROOM => tr!("Files that nobody took yet fill the place for them on that device."),
        w::SYNC_OFF => tr!("Sync is off on that device. Turn it on there and try again."),
        w::LATE => tr!("That device got it too late to do it. Try again."),
        w::NO_COMMAND => tr!("That device does not have this command."),
        w::NO_ANSWER => tr!("No answer came. That device may have done it: look before you try again."),
        _ => return None,
    })
}

/// One request with the header h, its answer.
fn ask(g: &Global, h: Header) -> Result<Message> {
    request(g, &Message::new(h, Vec::new()))
}

fn header(op: &str) -> Header {
    Header { op: op.into(), ..Default::default() }
}

/// cbb remove.
pub(crate) fn remove(g: &Global, args: &[String]) -> Result<()> {
    let Some((name, others)) = args.split_first().filter(|_| !args.iter().any(|a| crate::help::is_flag(a))) else {
        return Err(usage(tr!("cbb remove <name or device ID>...; cbb status lists them")));
    };
    let m = ask(g, Header { device: name.clone(), leave: others.to_vec(), ..header("remove") })?;
    println!(
        "{}",
        tr!("Removed {} from the group. The other members refuse it as soon as they hear of it.", m.header.name)
    );
    Ok(())
}

/// cbb rename, on the group's main device.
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

/// This device's status, or an error in no group.
fn status_in_group(g: &Global) -> Result<crate::control::Status> {
    let m = ask(g, header("status"))?;
    m.header.status.filter(|s| !s.group.is_empty()).ok_or_else(|| Error::msg(tr!("this device is in no group")))
}

/// cbb ttl: shows or sets how long a copy lives in the group: an ordinary
/// copy and a hidden text, which every device's copies carry.
pub(crate) fn ttl(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        tr!("cbb ttl [copy [hidden]]: a copy 1m to 1h, a hidden text 5s to 2m, - keeps one, as cbb ttl 10m 30s")
    }
    match args {
        [] => {}
        [_] | [_, _] => {
            let value = args.join(" ");
            crate::service::group::ttl_values(&value).map_err(|e| usage(format!("{}: {e}", use_text())))?;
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

/// How long a copy and a hidden text live in the group.
fn ttl_line(ms: i64, hidden_ms: i64) -> String {
    tr!(
        "A copy lives {} in the group and a hidden text {}: a device that always listens holds it until then, and a phone shows it until then.",
        short_duration(ms),
        short_duration(hidden_ms)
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

/// cbb keys: shows whether the group requires attestation of the main
/// device's and admins' keys, or sets it on the main device.
pub(crate) fn keys(g: &Global, args: &[String]) -> Result<()> {
    match args {
        [] => {
            let s = status_in_group(g)?;
            println!("{}", key_level_line(&s.key_level));
        }
        [a] if matches!(a.as_str(), "proven" | "hardware") => {
            ask(g, Header { value: a.clone(), ..header("key_level") })?;
            println!("{}", key_level_line(a));
        }
        _ => return Err(usage("cbb keys [proven|hardware]")),
    }
    Ok(())
}

/// What the group's key level lets in: an admin's key is always in
/// hardware, and proven requires attestation of it too.
pub(crate) fn key_level_line(level: &str) -> &'static str {
    match level {
        "proven" => tr!(
            "Attestation required: only keys that attestation proves are in hardware may be the group's main device or an admin."
        ),
        "hardware" => tr!(
            "Admins keep their keys in hardware (a TPM, the Secure Enclave, a phone's keystore); cbb keys proven requires attestation of them too."
        ),
        _ => "",
    }
}

/// cbb global hubs: the group's main hubs, in the order they serve.
pub(crate) fn hubs(g: &Global, args: &[String]) -> Result<()> {
    if args.is_empty() || args.iter().any(|a| crate::help::is_flag(a)) {
        return Err(usage(tr!("cbb global hubs <name or ID>..., the group's main hubs in the order they serve")));
    }
    ask(g, Header { hubs: args.to_vec(), ..header("hubs") })?;
    println!(
        "{}",
        tr!("The group's main hubs are now {}, in this order; the other hubs serve after them.", args.join(", "))
    );
    Ok(())
}

/// cbb admin, on the main device: makes a device an admin or takes that back,
/// and says whether what admins add comes in without a question here.
pub(crate) fn admin(g: &Global, args: &[String]) -> Result<()> {
    use crate::control::op;
    fn use_text() -> &'static str {
        tr!(
            "cbb admin [-revoke | -ask] <name or device ID>, or cbb admin -alone on|off; without them it shows the admins"
        )
    }
    let (mut revoke, mut asks, mut alone) = (false, false, None);
    let mut names = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("revoke") => revoke = true,
            Some("ask") => asks = true,
            Some("alone") => match it.next().map(String::as_str) {
                Some("on") => alone = Some(true),
                Some("off") => alone = Some(false),
                _ => return Err(usage(use_text())),
            },
            Some(_) => return Err(usage(use_text())),
            _ => names.push(a.clone()),
        }
    }
    let name = match names.as_slice() {
        [] if !revoke && !asks => return admins(g, alone),
        [name] if alone.is_none() && !(revoke && asks) => name,
        _ => return Err(usage(use_text())),
    };
    let of = |op| Header { device: name.clone(), ..header(op) };
    let says = if revoke {
        let m = ask(g, of(op::TAKE_ADMIN))?;
        tr!("{} is no admin any more: it stays in the group.", m.header.name)
    } else if asks {
        let m = ask(g, of(op::ASK_AGAIN))?;
        tr!("This device asks you again about the next device that {} adds.", m.header.name)
    } else {
        let m = ask(g, of(op::MAKE_ADMIN))?;
        tr!(
            "{} is an admin now: it can start adding a device, and the person at the main device confirms it.",
            m.header.name
        )
    };
    println!("{says}");
    Ok(())
}

/// Shows the admins, or says whether they add devices alone.
fn admins(g: &Global, alone: Option<bool>) -> Result<()> {
    match alone {
        None => {
            let m = ask(g, header("status"))?;
            let (status, devices) = (crate::group_cli::status(g)?, m.header.devices);
            if !devices.iter().any(|d| d.this && d.root) {
                return Err(Error::msg(tr!("Only the main device of the group decides about its admins.")));
            }
            print!("{}", crate::status_text::admins(&devices, status.admins_alone));
        }
        Some(on) => {
            ask(g, Header { on: Some(on), ..header(crate::control::op::ADMINS_ALONE) })?;
            if on {
                println!(
                    "{}",
                    tr!(
                        "This device takes in the devices that admins add without asking you. It asks once more for each admin: after your yes to the first device that an admin adds, the next ones come in by themselves."
                    )
                );
                println!(
                    "{}",
                    tr!(
                        "The device of such an admin opens the key of the whole group, not only the door for new devices: keep it as safe as this one. When the group moves to another main device, that one asks once more for each admin."
                    )
                );
            } else {
                println!("{}", tr!("This device asks you about every new device again."));
            }
        }
    }
    Ok(())
}

/// cbb group-copy, on the main device: which phones and computers keep a copy
/// of the group, and which of them has the newest one.
pub(crate) fn group_copy(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        tr!("cbb group-copy [-off] <name or device ID>; without a name it shows where the copies are")
    }
    let (mut off, mut names) = (false, Vec::new());
    for a in args {
        match flag(a) {
            Some("off") => off = true,
            Some(_) => return Err(usage(use_text())),
            _ => names.push(a.clone()),
        }
    }
    let [name] = names.as_slice() else {
        if off || !names.is_empty() {
            return Err(usage(use_text()));
        }
        let m = ask(g, header("status"))?;
        let devices = m.header.devices;
        if !devices.iter().any(|d| d.this && d.root) {
            return Err(Error::msg(tr!("Only the main device of the group knows where its copies are.")));
        }
        print!("{}", crate::status_text::group_copies(&devices));
        return Ok(());
    };
    let m = ask(g, Header { device: name.clone(), on: Some(!off), ..header(crate::control::op::GROUP_COPY) })?;
    if off {
        println!("{}", tr!("{} keeps no copy of the group any more, and erases the one it has.", m.header.name));
    } else {
        println!(
            "{}",
            tr!(
                "{} keeps a copy of the group: with it and the recovery key another device can become the main one.",
                m.header.name
            )
        );
    }
    Ok(())
}

/// cbb mute and cbb unmute, of this device or another one.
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
                if !(1..=crate::MAX_MUTE_MS).contains(&for_ms) {
                    return Err(usage(tr!("-for is from 1ms to {}", go_duration(crate::MAX_MUTE_MS))));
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
        println!("{}", tr!("{} is muted until it is unmuted: its copies do not reach the group.", on));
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
            "max-copy       {}  the largest copy of images and files this device sends or fetches on the local network",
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

/// What the person did with the recovery key of a group being made.
fn recovery_key(g: &Global, code: &str, name: &str, payload: Vec<u8>) -> Result<Message> {
    let h = Header { code: code.into(), name: name.into(), ..header(crate::control::op::RECOVERY_KEY) };
    request(g, &Message::new(h, payload))
}

/// Has the person keep the recovery key of the group `code`, on a YubiKey
/// with `card` and else as they see it here; the group is made then, or
/// `moves` here. None when they want that not. Without `asks`, whoever reads the
/// output keeps it.
fn keep(g: &Global, code: &str, sheet: &RecoverySheet, asks: bool, card: bool, moves: bool) -> Result<Option<Message>> {
    if card {
        match on_yubikey(g, code) {
            // The sheet is there still, unless the key is on the YubiKey and
            // something after that failed.
            Err(e) if recovery_key(g, code, "show", Vec::new()).is_ok_and(|m| m.header.name == "sheet") => {
                eprintln!("{}", tr!("The recovery key is not on the YubiKey: {}", e.message()));
            }
            made => return made.map(Some),
        }
    }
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
    let without = if moves {
        tr!(
            "Without it nobody can move the group to another device: if this computer is lost, you make a new group and add every device again. Move the group here without a kept recovery key? [y/N] "
        )
    } else {
        tr!(
            "Without it nobody can move the group to another device: if this computer is lost, you make a new group and add every device again. Make the group without a kept recovery key? [y/N] "
        )
    };
    let how = if !asks || yes(tr!("Did you keep the recovery key? [y/N] "))? {
        "saved"
    } else if yes(without)? {
        "skip"
    } else {
        return Ok(None);
    };
    recovery_key(g, code, how, Vec::new()).map(Some)
}

fn on_yubikey(g: &Global, code: &str) -> Result<Message> {
    use std::io::IsTerminal as _;
    let terminal = std::io::stdin().is_terminal();
    if terminal {
        eprint!("{}", tr!("Plug in the YubiKey for the group's recovery key, then type its PIN and press Enter: "));
    }
    let pin = read_secret_line(64)?;
    if pin.is_empty() {
        return Err(Error::msg(tr!("no PIN was typed")));
    }
    if terminal {
        eprintln!("{}", tr!("Touch the YubiKey when it blinks."));
    }
    let made = recovery_key(g, code, "yubikey", pin.into_bytes())?;
    println!("{}", tr!("The recovery key is on the YubiKey."));
    Ok(made)
}

/// Prints the question and reads whether the answer is yes; no answer is no.
fn yes(question: &str) -> Result<bool> {
    use std::io::{BufRead as _, Write as _};
    print!("{question}");
    std::io::stdout().flush().ok();
    let mut line = String::new();
    let read = std::io::stdin().lock().read_line(&mut line);
    if read.map_err(|e| Error::with(tr!("cannot read standard input"), e))? == 0 {
        println!();
    }
    Ok(matches!(line.trim().to_lowercase().as_str(), "y" | "yes"))
}

/// Writes the code of a process for the window that made the file `app`: it
/// follows the process by that.
pub(crate) fn hand_over(app: &str, mut file: std::fs::File, code: &str) -> Result<()> {
    use std::io::Write as _;
    let wrote = file.set_len(0).and_then(|()| file.write_all(code.as_bytes())).and_then(|()| file.sync_all());
    wrote.map_err(|e| Error::with(tr!("cannot write {}", app), e))
}

/// Opens the file that a window made for what cbb answers it: a regular file,
/// the one the path named when cbb looked, and never one that a link put in
/// its place leads to, since cbb runs as the administrator and the file's
/// folder may be the user's. It makes no file: Linux does not let the
/// administrator open one of another user in /tmp that way
/// (fs.protected_regular).
pub(crate) fn open_app_file(path: &Path) -> Result<std::fs::File> {
    let failed = |e| Error::with(tr!("cannot open {}", path.display()), e);
    let before = std::fs::symlink_metadata(path).map_err(failed)?;
    if !before.file_type().is_file() {
        return Err(Error::msg(tr!("{} is not a regular file", path.display())));
    }
    let mut o = std::fs::OpenOptions::new();
    o.write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW);
    // FILE_FLAG_OPEN_REPARSE_POINT: a link opens as itself, not its target.
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut o, 0x0020_0000);
    let f = o.open(path).map_err(failed)?;
    let opened = f.metadata().map_err(failed)?;
    #[cfg(unix)]
    let same = {
        use std::os::unix::fs::MetadataExt as _;
        (before.dev(), before.ino()) == (opened.dev(), opened.ino())
    };
    #[cfg(not(unix))]
    let same = true;
    if !opened.file_type().is_file() || !same {
        return Err(Error::msg(tr!("{} changed while cbb opened it", path.display())));
    }
    Ok(f)
}

fn new_usage() -> &'static str {
    tr!("cbb new [-yes | -yubikey] [-keys-in-file] [-sealed]
  -yes           asks nothing: whoever reads the output keeps the recovery key
  -yubikey       puts the recovery key on the YubiKey plugged in here; it asks for the PIN
  -keys-in-file  agrees that the group's keys lie in a file, where this computer has no hardware for them
  -sealed        keeps the owner key on this Mac's disk, sealed, and not in its security chip, which signs only for the person at the screen")
}

/// This computer has no hardware for the group's keys, and the person did not
/// agree to a file: the window asks them ([`crate::confirm::exit_code`]).
pub(crate) const NEEDS_FILE: &str = cbb_core::en!(
    "this computer has no hardware for the group's keys, so they would lie in a file, and whoever copies that file can act as the main device; -keys-in-file agrees to that"
);

/// Begins a group here, or its move here, as `op` says. The person agrees
/// first to keys in a file where this computer has nothing better: `agreed`
/// says that they did, and only one who is asked can do it now. `sealed`: they
/// want no owner key in the security chip.
fn begin(g: &Global, op: &str, mut agreed: bool, sealed: bool, asks: bool) -> Result<Option<Message>> {
    loop {
        match ask(g, Header { consent: agreed, sealed, ..header(op) }) {
            Err(e) if !agreed && e.details().starts_with("group/keys_in_file") => {
                if !asks {
                    return Err(e.context(NEEDS_FILE));
                }
                agreed = yes(tr!(
                    "This computer has no hardware that keeps the group's keys (a TPM, or a Mac's Secure Enclave), so
they would lie in a file here. Whoever copies that file can act as the group's main device.
A group made on a phone keeps them in the phone's hardware.
Go on, with the group's keys in a file here? [y/N] "
                ))?;
                if !agreed {
                    return Ok(None);
                }
            }
            Err(e) if e.details().starts_with("owner/nobody") => {
                return Err(e.context(tr!(
                    "the owner key would be in this Mac's security chip, which asks the person at the screen, and nobody is signed in there; sign in there, or run it again with -sealed, which keeps the key on the disk, sealed"
                )));
            }
            answer => return answer.map(Some),
        }
    }
}

/// cbb new: a group with this computer as its main device, once the person kept its
/// recovery key. With -app the window that runs it shows the key: the file
/// gets the code of the group being made, with which the window asks for it.
pub(crate) fn new(g: &Global, args: &[String]) -> Result<()> {
    let (mut asks, mut card, mut in_file, mut sealed, mut app) = (true, false, false, false, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("yes") => asks = false,
            Some("yubikey") => card = true,
            Some("keys-in-file") => in_file = true,
            Some("sealed") => sealed = true,
            Some("app") => app = Some(it.next().ok_or_else(|| usage(new_usage()))?),
            _ => return Err(usage(new_usage())),
        }
    }
    if card && (!asks || app.is_some()) || app.is_some() && !asks {
        return Err(usage(new_usage()));
    }
    // A window that cannot get the code needs no group.
    let window = app.map(|a| open_app_file(Path::new(a)).map(|f| (a, f))).transpose()?;
    let Some(m) = begin(g, crate::control::op::NEW, in_file, sealed, asks && window.is_none())? else {
        return none_made();
    };
    let code = m.header.code.clone();
    if let Some((app, file)) = window {
        return hand_over(app, file, &code).inspect_err(|_| {
            let _ = recovery_key(g, &code, "close", Vec::new());
        });
    }
    let kept = sheet(&m).and_then(|sheet| keep(g, &code, &sheet, asks, card, false));
    let Ok(Some(made)) = kept else {
        // Else the service lets go of it when it makes another one or stops.
        let _ = recovery_key(g, &code, "close", Vec::new());
        kept?;
        return none_made();
    };
    let s = made.header.status.unwrap_or_default();
    println!("{}", tr!("Created the group {}; this computer is its main device.", s.group));
    if s.keys_in == "file" {
        println!("{}", root_key_in_file());
    }
    println!(
        "{}",
        tr!(
            "Add a device: run cbb pair here, and scan its QR code with the new phone; on a new computer run cbb pair too, and type here the digits it shows."
        )
    );
    Ok(())
}

fn root_key_in_file() -> &'static str {
    tr!(
        "The group's keys are in a file here: guard this computer, since whoever copies the file can act as the group's main device. A group made on a phone keeps them in the phone's hardware."
    )
}

fn sheet(m: &Message) -> Result<RecoverySheet> {
    serde_json::from_slice(&m.payload).map_err(|e| Error::with(tr!("the service gave no recovery key"), e))
}

fn none_made() -> Result<()> {
    println!("{}", tr!("No group was made."));
    std::process::exit(1)
}

/// The recovery key that cbb new and cbb recovery show once.
#[derive(serde::Deserialize)]
struct RecoverySheet {
    sheet: String,
    qr: String,
}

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

fn recovery_usage() -> &'static str {
    tr!("cbb recovery [-yes | -yubikey] [-keys-in-file] [-sealed] [-leave NAME]... [-again]... [-slot N]...
       cbb recovery -destroy
  It asks for the group's recovery key: type it from the sheet, or paste the text of its QR code.
  -leave         names a device that does not stay in the group, such as the lost main device
  -yubikey       reads the recovery key from the YubiKey plugged in here and puts the new one there; it asks for the PIN
  -yes           asks nothing: whoever reads the output keeps the new recovery key
  -keys-in-file  agrees that the group's keys lie in a file, where this computer has no hardware for them
  -sealed        keeps the owner key on this Mac's disk, sealed, and not in its security chip, which signs only for the person at the screen
  -again         says that this recovery key already moved the group, to a device that is lost now: cbb reads the recovery key of that move too, on the next line with -yes; once more for each further move to a device that is lost
  -slot N        names the slot of the recovery key, such as 95, on a YubiKey that holds several; once for each key, in the order of the keys
  -destroy       erases a recovery key that moved the group here from its YubiKey, or asks whether its sheet is destroyed")
}

/// cbb recovery: this computer takes the group over with its recovery key.
/// The key comes from standard input, never from the command line, or from a
/// YubiKey. The person looks at the devices and keeps the new recovery key;
/// until then nothing changes. With -app the window that runs it leads them
/// through it: the file gets the code of the move, as with cbb new.
pub(crate) fn recovery(g: &Global, args: &[String]) -> Result<()> {
    if let [one] = args
        && flag(one) == Some("destroy")
    {
        return destroy(g);
    }
    let (mut asks, mut card, mut in_file, mut app, mut leave) = (true, false, false, None, Vec::new());
    let (mut again, mut slots, mut sealed) = (0, Vec::new(), false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("yes") => asks = false,
            Some("yubikey") => card = true,
            Some("leave") => {
                let name = it.next().filter(|n| !n.starts_with('-')).ok_or_else(|| usage(recovery_usage()))?;
                leave.push(name.clone());
            }
            Some("keys-in-file") => in_file = true,
            Some("sealed") => sealed = true,
            Some("again") => again += 1,
            Some("slot") => slots.push(it.next().ok_or_else(|| usage(recovery_usage()))?.clone()),
            Some("app") => app = Some(it.next().ok_or_else(|| usage(recovery_usage()))?),
            _ => return Err(usage(recovery_usage())),
        }
    }
    let more = card || again > 0 || !asks || !leave.is_empty() || !slots.is_empty();
    if card && !asks || app.is_some() && more || again > 0 && slots.len() > again + 1 {
        return Err(usage(recovery_usage()));
    }
    // A window that cannot get the code moves nothing.
    let window = app.map(|a| open_app_file(Path::new(a)).map(|f| (a, f))).transpose()?;
    let Some(begun) = begin(g, crate::control::op::RECOVER, in_file, sealed, asks && window.is_none())? else {
        return nothing_changed();
    };
    let code = begun.header.code;
    if let Some((app, file)) = window {
        return hand_over(app, file, &code).inspect_err(|_| {
            let _ = recovery_key(g, &code, "close", Vec::new());
        });
    }
    let mut slots = slots.into_iter();
    let slot = slots.next();
    let moved = give_key(g, &code, Which::This, card, slot)
        .and_then(|list| earlier(g, &code, list, asks, again, slots))
        .and_then(|list| moves(g, &code, list, leave, asks, card));
    let Ok(Some(moved)) = moved else {
        // Else the service lets go of it when it begins another one or stops.
        let _ = recovery_key(g, &code, "close", Vec::new());
        moved?;
        return nothing_changed();
    };
    let Some(now) = moved.header.status.filter(|s| !s.group.is_empty()) else {
        return Err(Error::msg(tr!(
            "the service did not make this device the group's main device; cbb status shows the group"
        )));
    };
    println!("{}", tr!("This computer is the group's main device now. Keep the new recovery key."));
    println!("{}", last_key(g));
    // The copy may be from before a removal that nobody nearby heard of, so the
    // person looks at the devices after each move.
    match ask(g, header("devices")) {
        Ok(m) => println!("{}", after_move(&m.header.devices)),
        Err(e) => eprintln!("cbb: {}", crate::l10n::error_text(&e)),
    }
    if now.keys_in == "file" {
        println!("{}", root_key_in_file());
    }
    Ok(())
}

/// What becomes of the recovery key that moved the group: it is needed until
/// another device has a copy that the new one opens, which takes a moment.
fn last_key(g: &Global) -> String {
    let until = std::time::Instant::now() + LAST_KEY_WAIT;
    loop {
        let notices = status_in_group(g).map(|s| s.notices).unwrap_or_default();
        if !notices.iter().any(|n| n["kind"] == "last_recovery_key") {
            let destroy = tr!(
                "The recovery key you used acts for the group until you destroy it. Do it now: sudo cbb recovery -destroy"
            );
            let has = notices.iter().filter(|n| n["kind"] == FORMER_KEY).find_map(|n| n["args"]["name"].as_str());
            let has = has.map(|name| format!("{} ", tr!("{} has the new copy of the group.", name)));
            return format!("{}{destroy}", has.unwrap_or_default());
        }
        if std::time::Instant::now() >= until {
            let keep = tr!(
                "Keep the recovery key you used as well: no other phone or computer of the group has the new copy of the group yet. Once cbb status names one that has it, destroy the key."
            );
            return format!("{keep} {}", crate::status_text::used_key_again());
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

const LAST_KEY_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// The devices of a group that this computer took over.
fn after_move(devices: &[crate::control::Device]) -> String {
    let names: Vec<_> = devices.iter().map(|d| d.name.clone()).collect();
    let check = tr!(
        "Look at them once more: a device that was removed shortly before the move may be in the group again. If so, remove it: sudo cbb remove NAME"
    );
    format!("{}\n{check}", tr!("Devices in the group: {}", names.join(", ")))
}

fn nothing_changed() -> Result<()> {
    println!("{}", tr!("Nothing changed."));
    std::process::exit(1)
}

/// Takes the group over in the process `code`, which gave the list `now`: the
/// answer to its last step, or None when the person does not want it.
fn moves(
    g: &Global,
    code: &str,
    mut now: Message,
    leave: Vec<String>,
    asks: bool,
    card: bool,
) -> Result<Option<Message>> {
    if !leave.is_empty() {
        let h = Header { code: code.into(), name: "leave".into(), leave, ..header(crate::control::op::RECOVERY_KEY) };
        now = request(g, &Message::new(h, Vec::new())).inspect_err(|_| drop(show_moving(&now)))?;
    }
    loop {
        let version = show_moving(&now)?;
        if asks && !yes(tr!("Make this computer the group's main device, with these devices? [y/N] "))? {
            return Ok(None);
        }
        let seen =
            Header { code: code.into(), name: "yes".into(), seq: version, ..header(crate::control::op::RECOVERY_KEY) };
        let next = request(g, &Message::new(seen, Vec::new())).and_then(|m| match m.header.name.as_str() {
            "sheet" => keep(g, code, &sheet(&m)?, asks, card, true),
            _ => Ok(Some(m)),
        });
        match next {
            // The person kept the new key already, so they get another try:
            // a full disk, or a group that changed meanwhile.
            Err(e) if asks => {
                eprintln!("cbb: {}", crate::l10n::error_text(&e));
                now = recovery_key(g, code, "show", Vec::new()).map_err(|_| e)?;
            }
            next => return next,
        }
    }
}

/// Asks whether the recovery key moved the group before, and reads the one which
/// that move made, then the same of that one, or reads as many as `again` says:
/// `now` is the list until then, and the answer the list after.
fn earlier(
    g: &Global,
    code: &str,
    mut now: Message,
    asks: bool,
    again: usize,
    mut slots: impl Iterator<Item = String>,
) -> Result<Message> {
    let question = tr!(
        "Did this recovery key already move the group, to a device that is lost now? Then the recovery key of that move is needed too. If you answer no by mistake, the devices that went along with that move have to be added again. [y/N] "
    );
    let mut given = 0;
    while given < again || asks && again == 0 && yes(question)? {
        let card = asks && yes(tr!("Is the recovery key of that move on a YubiKey? [y/N] "))?;
        now = give_key(g, code, Which::OfThatMove, card, slots.next())?;
        given += 1;
    }
    Ok(now)
}

/// Which recovery key the person gives.
#[derive(Clone, Copy, PartialEq)]
enum Which {
    /// The one they have.
    This,
    /// The one that a move with it made.
    OfThatMove,
}

/// The notice about a recovery key that moved the group here and acts for it
/// still.
pub(crate) const FORMER_KEY: &str = "former_recovery_key";

/// cbb recovery -destroy: the recovery keys that moved the group here go from
/// their YubiKeys, or the person says that the sheets are destroyed.
fn destroy(g: &Global) -> Result<()> {
    let notices = status_in_group(g)?.notices;
    let former: Vec<_> = notices.iter().filter(|n| n["kind"] == FORMER_KEY).collect();
    if former.is_empty() {
        if notices.iter().any(|n| n["kind"] == "last_recovery_key") {
            return Err(Error::msg(tr!(
                "the recovery key is still needed: no other phone or computer of the group has the new copy of the group yet"
            )));
        }
        println!("{}", tr!("There is no used recovery key to destroy."));
        return Ok(());
    }
    let gone = |n: &serde_json::Value| {
        let value = n["id"].as_str().unwrap_or_default().into();
        ask(g, Header { value, ..header("dismiss") }).map(drop)
    };
    let mut left = false;
    let (cards, sheets): (Vec<_>, Vec<_>) = former.into_iter().partition(|n| n["args"]["yubikey"].is_string());
    if !sheets.is_empty() {
        println!("{}", tr!("Recovery sheets that moved the group here: {}. Nobody needs them any more.", sheets.len()));
        if yes(tr!("Did you destroy them all? [y/N] "))? {
            sheets.into_iter().try_for_each(gone)?;
        } else {
            left = true;
        }
    }
    for n in cards {
        let arg = |key: &str| n["args"][key].as_str().unwrap_or_default().to_owned();
        println!(
            "{}",
            tr!(
                "A recovery key that moved the group here is on the YubiKey {}, in slot {}. Nobody needs it any more.",
                arg("yubikey"),
                arg("slot")
            )
        );
        if yes(tr!("Erase it from the YubiKey? It cannot be undone. Everything else on the YubiKey stays. [y/N] "))? {
            erase(g, n["id"].as_str().unwrap_or_default())?;
        } else if yes(tr!("Do you no longer have this YubiKey? Then CBB stops reminding you of the key. [y/N] "))? {
            gone(n)?;
        } else {
            left = true;
        }
    }
    if left {
        println!("{}", tr!("A used recovery key is left: it acts for the group until you destroy it."));
        std::process::exit(1)
    }
    Ok(())
}

/// Erases the recovery key of the notice `id` from the YubiKey plugged in here.
fn erase(g: &Global, id: &str) -> Result<()> {
    use std::io::IsTerminal as _;
    let terminal = std::io::stdin().is_terminal();
    if terminal {
        eprint!("{}", tr!("Plug in this YubiKey, then type its PIN and press Enter: "));
    }
    let pin = read_secret_line(64)?;
    if pin.is_empty() {
        return Err(usage(tr!("no PIN was typed")));
    }
    if terminal {
        eprintln!("{}", tr!("Touch the YubiKey when it blinks."));
    }
    let h = Header { value: id.into(), ..header(crate::control::op::RECOVERY_ERASE) };
    request(g, &Message::new(h, pin.into_bytes()))?;
    println!("{}", tr!("The recovery key is gone from the YubiKey."));
    Ok(())
}

/// Reads the recovery key, or the PIN of the YubiKey that has it in `slot`, and
/// gives it to the process `code`. Somebody at a terminal may try again.
fn give_key(g: &Global, code: &str, which: Which, card: bool, slot: Option<String>) -> Result<Message> {
    use std::io::IsTerminal as _;
    let terminal = std::io::stdin().is_terminal();
    loop {
        if terminal && card {
            let first = tr!("Plug in the YubiKey with the group's recovery key, then type its PIN and press Enter: ");
            let second =
                tr!("Plug in the YubiKey with the recovery key of that move, then type its PIN and press Enter: ");
            eprint!("{}", if which == Which::This { first } else { second });
        } else if terminal {
            let first = tr!(
                "Type the recovery key from the sheet, in groups of four, or paste the text of its QR code, then press Enter (it does not show):"
            );
            let second = tr!(
                "Type the recovery key of that move from its sheet, in groups of four, or paste the text of its QR code, then press Enter (it does not show):"
            );
            eprintln!("{}", if which == Which::This { first } else { second });
        }
        let text = read_secret_line(if card { 64 } else { cbb_core::sheet::MAX_INPUT })?;
        if text.is_empty() {
            return Err(usage(if card { tr!("no PIN was typed") } else { tr!("no recovery key was typed") }));
        }
        if terminal && card {
            eprintln!("{}", tr!("Touch the YubiKey when it blinks."));
        }
        if terminal && which == Which::This {
            eprintln!("{}", tr!("Looking for the copy of the group on this network…"));
        }
        let name = if card { "yubikey" } else { "key" };
        let value = slot.clone().filter(|_| card).unwrap_or_default();
        let op = crate::control::op::RECOVERY_KEY;
        let h = Header { code: code.into(), name: name.into(), value, ..header(op) };
        match request(g, &Message::new(h, text.into_bytes())) {
            Err(e) if terminal => eprintln!("cbb: {}", crate::l10n::error_text(&e)),
            given => return given,
        }
    }
}

/// Prints the devices of the group that this computer can take over; the
/// answer is the version of the list, which the person's yes names.
fn show_moving(m: &Message) -> Result<u64> {
    let list: crate::control::Moving =
        serde_json::from_slice(&m.payload).map_err(|e| Error::with(tr!("the service gave no list of devices"), e))?;
    for line in moving_lines(&list) {
        println!("{line}");
    }
    Ok(list.version)
}

fn moving_lines(list: &crate::control::Moving) -> Vec<String> {
    let names = |out: bool| {
        // Devices of one name are told apart by their IDs.
        let name = |d: &crate::control::MovingDevice| {
            let twice = list.devices.iter().filter(|o| o.name == d.name).count() > 1;
            let name = if twice && !d.id.is_empty() { format!("{} ({:.8})", d.name, d.id) } else { d.name.clone() };
            if d.main { tr!("{} (the main device)", name) } else { name }
        };
        list.devices.iter().filter(|d| d.out == out).map(name).collect::<Vec<_>>().join(", ")
    };
    let made = i64::try_from(list.made_ms).ok().filter(|ms| *ms > 0).map(local_minute);
    let of: Vec<_> = made.into_iter().chain(Some(list.from.clone()).filter(|f| !f.is_empty())).collect();
    let mut lines = Vec::new();
    if !of.is_empty() {
        lines.push(tr!("The copy of the group: {}", of.join(", ")));
    }
    if list.older {
        lines.push(
            tr!(
                "The group has changed since this copy was made: a device that was removed meanwhile would be in it again. Name it with -leave."
            )
            .into(),
        );
    }
    if list.again {
        lines.push(
            tr!("Devices that the lost device added are not in this list. Add them again after the move.").into(),
        );
    }
    lines.push(tr!("Stays in the group: {}", names(false)));
    let gone = names(true);
    if !gone.is_empty() {
        lines.push(tr!("Leaves the group: {}", gone));
    }
    lines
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
        assert!(ttl_line(60_000, 5_000).contains(" 1m in the group and a hidden text 5s:"));
        assert!(ttl_line(3_600_000, 60_000).contains(" 1h in the group and a hidden text 1m:"));
        assert!(ttl_line(90_000, 30_000).contains(" 1m30s in the group and a hidden text 30s:"));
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
                "key_level" => vec![control::reply(Header::default(), Vec::new())],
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
                    let sheet = br#"{"sheet":"AAAA BBBB\nCCCC DDDD","qr":"cbb-recovery:x"}"#.to_vec();
                    vec![control::reply(Header { code: "being-made".into(), ..Default::default() }, sheet)]
                }
                "recovery_key" => {
                    let s = Status { group: "home".into(), keys_in: "file".into(), ..Default::default() };
                    vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())]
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

        // cbb admin NAME and cbb admin -revoke NAME; a key in a file is
        // never an admin's, so no flag allows one.
        admin(&g, &a(&["pi"])).unwrap();
        admin(&g, &a(&["-revoke", "pi"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.device)).collect();
        assert_eq!(ops, [("make_admin".to_string(), "pi".to_string()), ("take_admin".into(), "pi".into())]);
        // What admins add comes in alone, or with a question again.
        admin(&g, &a(&["-alone", "on"])).unwrap();
        admin(&g, &a(&["-alone", "off"])).unwrap();
        admin(&g, &a(&["-ask", "pi"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.device, h.on)).collect();
        let alone = |on| ("admins_alone".to_string(), String::new(), Some(on));
        assert_eq!(ops, [alone(true), alone(false), ("ask_again".into(), "pi".into(), None)]);
        for args in [
            &["pi", "tv"][..],
            &["-allow-file-key", "pi"],
            &["-other", "pi"],
            &["-alone"],
            &["-alone", "yes"],
            &["-alone", "on", "pi"],
            &["-ask"],
            &["-ask", "-revoke", "pi"],
        ] {
            refused(admin(&g, &a(args)));
        }

        // cbb network and cbb new take no arguments.
        network(&g, &[]).unwrap();
        new(&g, &a(&["-yes"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| h.op).collect();
        assert_eq!(ops, ["network", "new", "recovery_key"]);
        refused(network(&g, &a(&["x"])));
        refused(new(&g, &a(&["x"])));

        // cbb keys [proven|hardware]; files is gone.
        keys(&g, &[]).unwrap();
        keys(&g, &a(&["proven"])).unwrap();
        let ops: Vec<_> = take().into_iter().map(|h| (h.op, h.value)).collect();
        assert_eq!(ops, [("status".to_string(), String::new()), ("key_level".into(), "proven".into())]);
        refused(keys(&g, &a(&["-h"])));
        refused(keys(&g, &a(&["files"])));
        refused(keys(&g, &a(&["proven", "x"])));

        // cbb global hubs NAME..., in the order they serve.
        hubs(&g, &a(&["mac", "pi"])).unwrap();
        assert_eq!(take().pop().unwrap().hubs, ["mac", "pi"]);
        refused(hubs(&g, &[]));
        refused(hubs(&g, &a(&["-help"])));

        // cbb ttl [COPY [HIDDEN]]: values out of their ranges never reach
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
        for args in [&["2h"][..], &["10m", "3m"], &["30s"], &["1m", "1m", "1m"], &["-h"]] {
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
            ("copy_missing", "Try again"),
            ("action_off", "sudo cbb action enable"),
            ("action_missing", "no such quick action"),
            ("action_not_for_you", "other devices"),
            ("action_key_in_file", "hardware"),
            ("hub_off", "turned on there"),
            ("not_a_hub", "cannot be a hub"),
            ("no_command", "this command"),
            ("no_answer", "may have done it"),
        ] {
            let got = refusal(word).unwrap_or_else(|| panic!("{word} has no advice"));
            assert!(got.contains(advice), "{word}: {got}");
        }
        for word in ["", "unknown", "PASTE_OFF"] {
            assert_eq!(refusal(word), None, "{word:?}");
        }
    }

    /// The person sees who is in the group, how old that is, and tells two
    /// devices of one name apart.
    #[test]
    fn the_devices_of_a_group_that_moves_are_shown() {
        use crate::control::{Moving, MovingDevice};
        let device =
            |id: &str, name: &str, out| MovingDevice { id: id.repeat(32), name: name.into(), out, main: name == "Mac" };
        let mut list = Moving {
            devices: vec![device("a1", "Mac", true), device("b2", "Phone", false), device("", "desk", false)],
            ..Default::default()
        };
        assert_eq!(moving_lines(&list), ["Stays in the group: Phone, desk", "Leaves the group: Mac (the main device)"]);
        list.devices = vec![device("a1", "Phone", false), device("b2", "Phone", false)];
        (list.made_ms, list.from, list.older) = (1_766_600_000_000, "Mac".into(), true);
        let lines = moving_lines(&list);
        assert_eq!(lines[0], format!("The copy of the group: {}, Mac", local_minute(1_766_600_000_000)));
        assert!(lines[1].contains("-leave"), "{lines:?}");
        assert_eq!(lines[2..], ["Stays in the group: Phone (a1a1a1a1), Phone (b2b2b2b2)"]);
    }

    /// After a move the person sees the devices, whatever the copy was, and hears
    /// what to look for.
    #[test]
    fn the_devices_are_shown_after_a_move() {
        let device = |name: &str| crate::control::Device { name: name.into(), ..Default::default() };
        let text = after_move(&[device("desk"), device("Phone")]);
        assert!(text.starts_with("Devices in the group: desk, Phone\n") && text.contains("cbb remove"), "{text}");
    }

    /// cbb recovery goes through the steps of the service in their order, and a
    /// yes names the list that was shown.
    #[cfg(unix)]
    #[test]
    fn a_recovery_follows_the_service() {
        use crate::control::{self, Moving, MovingDevice, Status, op};
        use std::sync::{Arc, Mutex};
        type Said = (String, u64, Vec<String>);
        let said: Arc<Mutex<Vec<Said>>> = Arc::default();
        let seen = said.clone();
        let g = crate::tests::fake_service("cli-recovery", move |m| {
            let h = &m.header;
            assert_eq!((h.op.as_str(), h.code.as_str()), (op::RECOVERY_KEY, "moves"));
            seen.lock().unwrap().push((h.name.clone(), h.seq, h.leave.clone()));
            let mac = MovingDevice { id: "a1".repeat(32), name: "Mac".into(), out: h.name == "leave", main: true };
            let list = Moving { version: 7, devices: vec![mac], ..Default::default() };
            let list = serde_json::to_vec(&list).unwrap();
            let named = |name: &str| Header { code: "moves".into(), name: name.into(), ..Default::default() };
            vec![match h.name.as_str() {
                "leave" => control::reply(named("list"), list),
                "yes" => control::reply(named("sheet"), br#"{"sheet":"AAAA BBBB","qr":"CBBR1"}"#.to_vec()),
                "saved" => {
                    let s = Status { group: "CBB".into(), ..Default::default() };
                    control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())
                }
                n => control::failure(&Error::msg(format!("not now: {n}"))),
            }]
        });
        // The list that the key gave.
        let h = Header { code: "moves".into(), name: "leave".into(), ..header(op::RECOVERY_KEY) };
        let list = request(&g, &Message::new(h, Vec::new())).unwrap();
        said.lock().unwrap().clear();
        let moved = moves(&g, "moves", list, vec!["Mac".into()], false, false).unwrap().unwrap();
        assert_eq!(moved.header.status.unwrap().group, "CBB");
        let steps = std::mem::take(&mut *said.lock().unwrap());
        let none = Vec::new();
        assert_eq!(
            steps,
            [("leave".into(), 0, vec!["Mac".to_string()]), ("yes".into(), 7, none.clone()), ("saved".into(), 0, none)]
        );
        std::fs::remove_dir_all(&g.state).unwrap();
    }

    /// cbb recovery takes only -yes, -yubikey, -keys-in-file, -app FILE and -leave NAME
    /// (docs/reference/cli.md): any other argument, or -leave without a
    /// name, is a usage error before the service is asked or a key read.
    #[test]
    fn recovery_refuses_arguments_out_of_its_usage() {
        let g = Global::at(std::env::temp_dir().join("cbb-recovery-usage"), "/nonexistent/cbb.sock".into());
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for args in [
            a(&["-pin"]),
            a(&["-leave"]),
            a(&["-leave", "-yubikey"]),
            a(&["pi"]),
            a(&["-yubikey", "-leave"]),
            a(&["-yes", "-yubikey"]),
        ] {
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
