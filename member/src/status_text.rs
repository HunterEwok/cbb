// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What cbb status prints, in the Go cbb's words (cmd/cbb's writeStatus,
//! writeDevices and the lines they call): this device, its group and the
//! group's devices as a table.

use std::fmt::Write;

use crate::control::{Device, Media, Status};

/// What the recovery key that moved the group is needed for until another
/// device has the new copy.
pub(crate) fn used_key_again() -> &'static str {
    tr!("If this device is lost before then, both recovery keys are needed to take the group over.")
}

/// The whole status, as Go's writeStatus; now_ms is the wall clock.
pub fn write_status(st: &Status, devs: &[Device], now_ms: i64, limit: &str) -> String {
    let mut w = String::new();
    let _ = writeln!(w, "{}", st.version);
    if !st.update.is_empty() {
        let how = if st.update_command.is_empty() { update_command() } else { &st.update_command };
        let _ = writeln!(w, "{}", tr!("CBB {} is available. To install it: {}", st.update, how));
    }
    if st.group.is_empty() {
        if st.left_old_group {
            w.push_str(tr!("This device left its group of CBB 0.6: groups are set up again from 0.7 on.\n"));
        }
        // Why the last group was over for this device.
        let over = match st.why.first().map(|r| r.code.as_str()) {
            Some("removed") => tr!("This device was removed from the group."),
            Some("group_closed") => tr!("The group was closed."),
            _ => "",
        };
        if !over.is_empty() {
            let _ = writeln!(w, "{over}");
        }
        w.push_str(tr!("Not in a group. Run cbb new here to start one, or cbb pair to join one.\n"));
        w.push_str(limit);
        return w;
    }
    let _ = writeln!(w, "{}", tr!("Device {} ({}, {}), group {}", st.device, os_name(&st.os), st.role, st.group));
    // Only a group that requires attestation says so: an admin's key in
    // hardware is every group's rule.
    if st.key_level == "proven" {
        let _ = writeln!(w, "{}", crate::cli::key_level_line(&st.key_level));
    }
    // Only the main device has it.
    let owner_key = match st.owner_key.as_str() {
        "chip" => {
            tr!("The owner key is in this device's security chip, which asks you before each change of the group.")
        }
        "sealed" => tr!("The owner key is sealed on this device's disk."),
        "file" => tr!("The owner key is in a file, which the administrator of this device can read."),
        _ => "",
    };
    if !owner_key.is_empty() {
        let _ = writeln!(w, "{owner_key}");
    }
    // The group moved here, and its admins added devices alone before.
    if st.notices.iter().any(|n| n["kind"] == "admins_chip_key") {
        let _ = writeln!(
            w,
            "{}",
            tr!("The owner key is in the security chip of this device, so you confirm each device yourself.")
        );
    }
    if st.notices.iter().any(|n| n["kind"] == "last_recovery_key") {
        let _ = writeln!(
            w,
            "{} {}",
            tr!(
                "Keep the recovery key that moved the group here: no other phone or computer of the group has the new copy of the group yet."
            ),
            used_key_again()
        );
    }
    let of = |n: &'_ serde_json::Value, key: &str| n["args"][key].as_str().filter(|s| !s.is_empty()).map(str::to_owned);
    for n in st.notices.iter().filter(|n| n["kind"] == crate::cli::FORMER_KEY) {
        let mut line = of(n, "name").map(|d| format!("{} ", tr!("{} has the new copy of the group.", d)));
        let line = line.get_or_insert_default();
        line.push_str(tr!(
            "A recovery key that moved the group here acts for it until you destroy it: sudo cbb recovery -destroy"
        ));
        if let Some((card, slot)) = of(n, "yubikey").zip(of(n, "slot")) {
            let _ = write!(line, "\n{}", tr!("It is on the YubiKey {}, in slot {}.", card, slot));
        }
        let _ = writeln!(w, "{line}");
    }
    for n in st.notices.iter().filter(|n| n["kind"] == "device_key_copied") {
        let of = |key: &str| of(n, key);
        let name = of("name").or_else(|| of("device")).unwrap_or_default();
        let _ = writeln!(
            w,
            "{}",
            tr!(
                "The key of {} was copied: another device uses it too. CBB sends it nothing until it is removed from the group on the main device (cbb remove) and added again.",
                name
            )
        );
    }
    if !st.mode.is_empty() && closed(st).is_none() {
        let _ = writeln!(w, "{}", sync_line(st));
    }
    // The first reason the screen in the apps shows, unless a line above
    // already says it.
    if let Some(r) = st.why.first().filter(|r| r.level == cbb_core::why::Level::Stop && r.code != "sync_off") {
        let _ = writeln!(w, "{}", tr!("Why it does not sync: {}", why_line(r)));
    }
    if st.muted && st.muted_until_ms == 0 {
        w.push_str(tr!("This device is muted: its copies do not reach the group until it is unmuted.\n"));
    } else if st.muted {
        let _ = writeln!(
            w,
            "{}",
            tr!(
                "This device is muted until {}: its copies do not reach the group until then.",
                crate::cli::local_minute(st.muted_until_ms)
            )
        );
    }
    w.push_str(&away_text(st));
    w.push_str(limit);
    write_media(&mut w, st.media.as_ref());
    if st.peers.is_empty() {
        w.push_str(tr!("No members connected.\n"));
    }
    write_devices(&mut w, devs, &st.release, now_ms);
    if devs.iter().any(|d| d.this && d.root) && devs.iter().any(|d| !d.this) && closed(st).is_none() {
        w.push_str(&group_copies(devs));
    }
    w
}

/// One reason why this device does not sync (cbb_core::why) in the user's
/// language: what is wrong, then what to do, as the apps' screen says it.
pub fn why_line(r: &cbb_core::why::Reason) -> String {
    match r.code.as_str() {
        "not_in_group" => format!("{} {}", tr!("This device is in no group."), tr!("Start a group or join one.")),
        "removed" => {
            format!("{} {}", tr!("This device was removed from the group."), tr!("Start a group or join one."))
        }
        // Only the main device stays in a group that is closed.
        "group_closed" => format!(
            "{} {}",
            tr!("The group was closed."),
            tr!("Devices that were off learn it from this device. When they have all been on, leave the group here.")
        ),
        "nothing_here" => format!(
            "{} {}",
            tr!("The group's records give this device nothing."),
            tr!("Ask the group's main device about this device.")
        ),
        "key_copied" => format!(
            "{} {}",
            tr!("This device's key was copied: another device uses it too."),
            tr!("Leave the group here, and add this device again.")
        ),
        "behind" => format!(
            "{} {}",
            tr!("This device was away for too long."),
            tr!("Leave the group here, and add this device again.")
        ),
        // The cause itself where the errors show theirs, else its code.
        "broken" => format!(
            "{} {}",
            tr!(
                "An error stopped the group on this device: {}.",
                if crate::error::show_details() { &r.detail } else { &r.value }
            ),
            tr!("The service's log has the cause.")
        ),
        "key_lost" => {
            let cause = if crate::error::show_details() { format!(" ({})", r.detail) } else { String::new() };
            format!(
                "{}{cause} {}",
                tr!("This device's security chip does not have the key to its group."),
                tr!(
                    "If its disk was in another computer, put it back there. Otherwise leave the group on this device, then join again."
                )
            )
        }
        "damaged" => {
            let cause = if crate::error::show_details() { format!(" ({})", r.detail) } else { String::new() };
            format!(
                "{}{cause} {}",
                tr!("The saved group of this device is damaged."),
                tr!(
                    "Leave the group here (cbb leave), then join it again; on the main device take the group back with its recovery key (cbb recovery)."
                )
            )
        }
        "disk_full" => {
            let cause = if crate::error::show_details() { format!(" ({})", r.detail) } else { String::new() };
            format!(
                "{}{cause} {}",
                tr!("This device's storage is full."),
                tr!("Free up some space, then restart this device.")
            )
        }
        "group_older" => {
            let cause = if crate::error::show_details() { format!(" ({})", r.detail) } else { String::new() };
            format!(
                "{}{cause} {}",
                tr!("An earlier version of CBB made this group."),
                tr!("Leave the group on every device, then make a new one.")
            )
        }
        "sync_off" if r.until_ms > 0 => format!(
            "{} {}",
            tr!("Sync is off on this device until {}.", crate::cli::local_minute(r.until_ms)),
            tr!("Turn sync on.")
        ),
        "sync_off" => format!("{} {}", tr!("Sync is off on this device."), tr!("Turn sync on.")),
        "away_off" => format!("{} {}", tr!("No device of the group is on this network."), tr!("Turn on Internet.")),
        "new_network" => format!(
            "{} {}",
            tr!("The group's other computers cannot find this one on this network."),
            tr!("If you trust this network, run sudo cbb network.")
        ),
        "clock_off" => format!(
            "{} {}",
            tr!("The date or time is wrong on this device or on another one of the group."),
            tr!("Set the date and time to automatic on both.")
        ),
        "no_proof" => {
            format!("{} {}", tr!("{} is not a device of this group.", r.value), tr!("Check the address."))
        }
        "not_met" => format!(
            "{} {}",
            tr!("Days since this device last met the main device of its group: {}.", r.value),
            tr!(
                "Turn the main device on. If the group moved to another device without this one, or this device was removed, leave the group on it and add it again."
            )
        ),
        "no_hub" => format!(
            "{} {}",
            tr!("Internet is on, but the group has no hub."),
            tr!("Make a computer on the local network the hub, in its advanced settings.")
        ),
        "host_silent" => format!(
            "{} {}",
            if r.device.is_empty() {
                tr!("The group's main device does not answer.").to_string()
            } else {
                tr!("The group's main device {} does not answer.", r.device)
            },
            tr!("Turn it on and bring it to this network.")
        ),
        "alone" => format!(
            "{} {}",
            tr!("Connected, but no other device of the group is online."),
            tr!("Turn on another device of the group.")
        ),
        "muted" if r.until_ms > 0 => format!(
            "{} {}",
            tr!(
                "This device is muted until {}: its copies do not reach the group.",
                crate::cli::local_minute(r.until_ms)
            ),
            tr!("cbb unmute -on with this device's name ends it.")
        ),
        "muted" => format!(
            "{} {}",
            tr!("This device is muted: its copies do not reach the group."),
            tr!("cbb unmute -on with this device's name ends it.")
        ),
        "newer" => {
            format!("{} {}", tr!("The group has records of a newer version."), tr!("Update CBB on this device."))
        }
        "devices_offline" => tr!("Offline: {}.", r.devices.join(", ")).to_string(),
        "devices_sync_off" => tr!("Sync is off on: {}.", r.devices.join(", ")).to_string(),
        "devices_muted" => tr!("Muted: {}.", r.devices.join(", ")).to_string(),
        "update" => tr!("CBB {} is available.", r.value).to_string(),
        other => other.to_string(),
    }
}

/// How this system's cbb updates itself, as Go's updateCommand.
fn update_command() -> &'static str {
    if cfg!(windows) { tr!("cbb update (as administrator)") } else { tr!("sudo cbb update") }
}

/// A system's name for people, as Go's group.OSName.
pub fn os_name(os: &str) -> &'static str {
    match os {
        "linux" => "Linux",
        "windows" => "Windows",
        "macos" => "macOS",
        "ios" => "iOS",
        "android" => "Android",
        "aurora" => tr!("Aurora OS"),
        "sailfish" => tr!("Sailfish OS"),
        "harmonyos" => "HarmonyOS",
        "watchos" => "watchOS",
        "wearos" => tr!("Wear OS"),
        "none" => "device",
        _ => "?",
    }
}

/// On the main device, which other phones and computers have the newest copy of
/// the group, and which do not have it yet.
pub fn group_copies(devices: &[Device]) -> String {
    let of = |has| {
        let names: Vec<&str> = devices.iter().filter(|d| d.group_copy == Some(has)).map(|d| d.name.as_str()).collect();
        names.join(", ")
    };
    let (has, not) = (of(true), of(false));
    let mut w = String::new();
    if !has.is_empty() {
        let _ = writeln!(w, "{}", tr!("The newest copy of the group is also on: {}.", has));
    }
    if !not.is_empty() {
        let _ = writeln!(w, "{}", tr!("Not yet on: {}. They get it when they connect.", not));
    }
    if w.is_empty() {
        let _ = writeln!(
            w,
            "{}",
            tr!("No other device keeps a copy of the group: if this one is lost, the group is lost with it.")
        );
    }
    w
}

/// On the main device, the admins, and about whose devices it asks its person.
pub fn admins(devices: &[Device], alone: bool) -> String {
    let of = |fits: &dyn Fn(&Device) -> bool| {
        let names: Vec<&str> = devices.iter().filter(|d| d.admin && fits(d)).map(|d| d.name.as_str()).collect();
        names.join(", ")
    };
    let all = of(&|_| true);
    let mut w = String::new();
    if all.is_empty() {
        let _ = writeln!(w, "{}", tr!("The group has no admins: cbb admin <name or device ID> makes one."));
    } else {
        let _ = writeln!(w, "{}", tr!("Admins: {}.", all));
    }
    if !alone {
        let _ = writeln!(
            w,
            "{}",
            tr!("This device asks you about each device that an admin adds (cbb admin -alone on changes that).")
        );
        return w;
    }
    let file = |d: &Device| d.store == "file";
    let (alone, once) = (of(&|d| d.adds_alone), of(&|d| !d.adds_alone && !file(d)));
    if !alone.is_empty() {
        let _ = writeln!(w, "{}", tr!("Their devices come in without a question here: {}.", alone));
    }
    if !once.is_empty() {
        let _ = writeln!(w, "{}", tr!("This device asks you once more about: {}.", once));
    }
    let files = of(&file);
    if !files.is_empty() {
        let _ = writeln!(w, "{}", tr!("It always asks you about these, whose keys are in a file: {}.", files));
    }
    w
}

/// Why nothing syncs any more, in a group that was closed.
fn closed(st: &Status) -> Option<&cbb_core::why::Reason> {
    st.why.first().filter(|r| r.code == "group_closed")
}

/// Whether sync is on, and until when it is off, as Go's syncLine.
pub fn sync_line(st: &Status) -> String {
    if let Some(r) = closed(st) {
        return why_line(r);
    }
    if st.mode == "shared" {
        return tr!("Sync is on: copies here go to the group, and the group's copies come here.").to_string();
    }
    let until =
        if st.sync_until_ms != 0 { crate::cli::local_minute(st.sync_until_ms) } else { "cbb sync on".to_string() };
    tr!("Sync is off until {}: copies here stay on this device, and the group's copies do not come here.", until)
}

/// The way over the internet: whether it is on, through which hub, and what
/// is wrong with it. Empty where nobody knows, as in no group.
pub fn away_text(st: &Status) -> String {
    let Some(a) = &st.away else { return String::new() };
    if !a.on {
        return tr!("Sync over the internet: off (cbb global on turns it on).\n").into();
    }
    let mut w = match (a.serving, a.hub.is_empty()) {
        (true, _) => tr!("Sync over the internet: on; this computer is a hub of the group.").to_string(),
        (_, true) => tr!("Sync over the internet: on, but no device of the group is a hub.").into(),
        _ if a.connected => tr!("Sync over the internet: on, through the hub {} ({}).", a.hub, a.address),
        _ => tr!("Sync over the internet: on, but the hub {} ({}) is not connected.", a.hub, a.address),
    };
    w.push('\n');
    if a.connected && !a.serving {
        let _ = match a.most_text {
            0 => writeln!(
                w,
                "  {}",
                tr!("A text for a device that is offline waits for it there until its time is over.")
            ),
            most => writeln!(
                w,
                "  {}",
                tr!(
                    "A text for a device that is offline waits for it there until its time is over; it may have up to {} KB.",
                    most.div_ceil(1024)
                )
            ),
        };
    }
    let shares = match (a.shares_user, a.closed) {
        (false, _) => None,
        (true, true) => Some(tr!(
            "Its server runs as the user of the CBB service, and the system keeps it from the service's files."
        )),
        (true, false) => Some(tr!(
            "Its server runs as the user of the CBB service: whoever broke into it could read this device's keys. An installation with administrator rights gives it a user of its own."
        )),
    };
    if let Some(line) = shares {
        let _ = writeln!(w, "  {line}");
    }
    for p in [&a.problem, &a.hub_problem].into_iter().filter(|p| !p.is_none()) {
        let _ = writeln!(w, "  {}", crate::l10n::translate(&p.message));
        if crate::error::show_details() && !p.details.is_empty() {
            let _ = writeln!(w, "  {}", p.details);
        }
    }
    w
}

/// Why the last copy of images or files was not fetched, as Go's
/// writeMedia.
fn write_media(w: &mut String, m: Option<&Media>) {
    if let Some(m) = m
        && !m.failed.is_empty()
    {
        let _ = writeln!(
            w,
            "{}",
            tr!("The last copy of images or files was not fetched: {}.", crate::l10n::translate(&m.failed))
        );
    }
}

/// The devices as a table, as Go's writeDevices.
fn write_devices(w: &mut String, devs: &[Device], newest: &str, now_ms: i64) {
    if devs.is_empty() {
        return;
    }
    let mut rows = vec![["NAME", "SYSTEM", "VERSION", "ROLE", "ADMIN", "KEYS", "SYNC", "SEEN", "ID"].map(String::from)];
    let (mut unlisted, mut old) = (false, false);
    for d in devs {
        let mut name = d.name.clone();
        if d.this {
            name += tr!(" (this device)");
        }
        if !d.listed {
            name += " *";
            unlisted = true;
        }
        let admin = if d.root {
            "root"
        } else if d.admin {
            "admin"
        } else {
            ""
        };
        let mut ver = d.version.clone();
        if !ver.is_empty() && !newest.is_empty() && cbb_core::release::compare(&ver, newest) == std::cmp::Ordering::Less
        {
            ver += " (old)";
            old = true;
        }
        let mut role = d.role.clone();
        if d.forward_only {
            role += tr!(", hub that only passes copies on");
        } else if d.hub {
            role += ", hub";
        }
        let mut mode = match d.mode.as_str() {
            "shared" => "on",
            "own" => "off",
            _ => "",
        }
        .to_string();
        if d.muted {
            mode = format!("{mode} muted").trim().to_string();
        }
        rows.push([
            name,
            os_name(&d.os).to_string(),
            ver,
            role,
            admin.to_string(),
            keys(d).to_string(),
            mode,
            seen(d, now_ms),
            d.id.clone(),
        ]);
    }
    table(w, &rows);
    if unlisted {
        w.push_str(tr!("* not in the devices list yet; the group's main device adds it when they meet.\n"));
    }
    if old {
        let _ = writeln!(
            w,
            "{}",
            tr!("(old): below CBB {}, the newest release the group passed around; update it.", newest)
        );
    }
}

/// Lays rows out as Go's tabwriter with padding 2 does: each column but
/// the last as wide as its widest cell and two spaces.
fn table<const N: usize>(w: &mut String, rows: &[[String; N]]) {
    let mut widths = [0usize; N];
    for r in rows {
        for (i, c) in r.iter().enumerate() {
            widths[i] = widths[i].max(c.chars().count());
        }
    }
    for r in rows {
        for (i, c) in r.iter().enumerate() {
            if i + 1 == N {
                w.push_str(c);
            } else {
                let _ = write!(w, "{c}{}", " ".repeat(widths[i] - c.chars().count() + 2));
            }
        }
        w.push('\n');
    }
}

/// Where a device's keys live, as Go's keys: one that did not say is never
/// shown as one with its keys in hardware.
fn keys(d: &Device) -> &'static str {
    match d.store.as_str() {
        "proven" => tr!("proven hardware"),
        "hardware" => "hardware",
        "file" => "in a file",
        "rootless" => tr!("in a file, rootless"),
        _ => tr!("unknown"),
    }
}

/// When a device was last seen, in words, as Go's seen.
fn seen(d: &Device, now_ms: i64) -> String {
    if d.online {
        return "online".into();
    }
    if d.last_seen_ms == 0 {
        return tr!("not seen here").into();
    }
    let ago = now_ms - d.last_seen_ms;
    match () {
        _ if ago < 60_000 => tr!("just now").into(),
        _ if ago < 3_600_000 => tr!("{} min ago", ago / 60_000),
        _ if ago < 48 * 3_600_000 => format!("{} h ago", ago / 3_600_000),
        _ => tr!("{} days ago", ago / (24 * 3_600_000)),
    }
}

#[cfg(test)]
mod tests {
    /// Status prints the first reason that stops sync, with what to do,
    /// unless a line above already says it.
    #[test]
    fn why_it_does_not_sync() {
        let of = |code: &str| {
            let why = vec![cbb_core::why::Reason {
                code: code.into(),
                level: cbb_core::why::Level::Stop,
                until_ms: 0,
                device: String::new(),
                devices: Vec::new(),
                value: String::new(),
                detail: String::new(),
            }];
            write_status(&Status { group: "g".into(), why, ..Default::default() }, &[], 1, "")
        };
        let w = of("alone");
        assert!(w.contains("Why it does not sync: Connected, but no other device of the group is online."), "{w}");
        assert!(!of("sync_off").contains("Why it does not sync"));
    }

    /// Status says that the recovery key of before is still needed.
    #[test]
    fn the_key_that_moved_the_group() {
        let of = |kind: &str| {
            let notices = vec![serde_json::json!({ "kind": kind })];
            write_status(&Status { group: "g".into(), notices, ..Default::default() }, &[], 1, "")
        };
        let last = of("last_recovery_key");
        assert!(last.contains("Keep the recovery key that moved the group here"), "{last}");
        assert!(last.contains("both recovery keys are needed"), "{last}");
        assert!(!of("another").contains("recovery key"));
        let of = |args: serde_json::Value| {
            let notices = vec![serde_json::json!({ "kind": "former_recovery_key", "args": args })];
            write_status(&Status { group: "g".into(), notices, ..Default::default() }, &[], 1, "")
        };
        let paper = of(serde_json::json!({ "name": "Phone" }));
        assert!(paper.contains("Phone has the new copy of the group. A recovery key"), "{paper}");
        assert!(paper.contains("cbb recovery -destroy") && !paper.contains("YubiKey"), "{paper}");
        let card = of(serde_json::json!({ "yubikey": "11223344", "slot": "95" }));
        assert!(card.contains("It is on the YubiKey 11223344, in slot 95.") && !card.contains("has the new"), "{card}");
    }

    /// cbb admin says about whose devices the main device asks.
    #[test]
    fn the_admins_and_about_whom_it_asks() {
        let admin = |name: &str, adds_alone, store: &str| Device {
            name: name.into(),
            admin: true,
            adds_alone,
            store: store.into(),
            ..Default::default()
        };
        assert!(admins(&[], true).starts_with("The group has no admins"));
        let all = [admin("Mac", true, ""), admin("Pixel", false, ""), admin("Office PC", false, "file")];
        let w = admins(&all, false);
        assert!(w.contains("Admins: Mac, Pixel, Office PC.") && w.contains("about each device"), "{w}");
        assert!(!w.contains("without a question"), "{w}");
        let w = admins(&all, true);
        assert!(w.contains("come in without a question here: Mac."), "{w}");
        assert!(w.contains("once more about: Pixel."), "{w}");
        assert!(w.contains("whose keys are in a file: Office PC."), "{w}");
        assert!(!admins(&all[..1], true).contains("once more"));
    }

    /// Status names each device whose key another one uses too.
    #[test]
    fn a_device_whose_key_is_copied() {
        let of = |args: serde_json::Value| {
            let notices = vec![serde_json::json!({ "kind": "device_key_copied", "args": args })];
            write_status(&Status { group: "g".into(), notices, ..Default::default() }, &[], 1, "")
        };
        let w = of(serde_json::json!({ "device": "ab12", "name": "laptop" }));
        assert!(w.contains("The key of laptop was copied") && w.contains("(cbb remove) and added again"), "{w}");
        let w = of(serde_json::json!({ "device": "ab12", "name": "" }));
        assert!(w.contains("The key of ab12 was copied"), "a device without a name is there by its ID: {w}");
    }

    /// Every reason docs/apps.md lists has its own words here, with what
    /// to do; a code it does not know is shown as it is.
    #[test]
    fn every_reason_has_its_words() {
        let doc = include_str!("../../docs/apps.md");
        let table = doc.split("| Code | Level |").nth(1).unwrap().split("\n\n").next().unwrap();
        let codes: Vec<&str> = table
            .lines()
            .filter_map(|l| l.strip_prefix("| `"))
            .flat_map(|l| l.split(" |").next().unwrap().split(", "))
            .map(|c| c.trim_matches('`'))
            .collect();
        assert_eq!(codes.len(), 26, "{codes:?}");
        let mut once = codes.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), codes.len(), "a code twice in docs/apps.md: {codes:?}");
        let reason = |code: &str, until_ms: i64| cbb_core::why::Reason {
            code: code.into(),
            level: cbb_core::why::Level::Stop,
            until_ms,
            device: "mac".into(),
            devices: vec!["deck".into(), "pi".into()],
            value: "0.7.0".into(),
            detail: String::new(),
        };
        // And no other: a reason that nobody gives any more has no words here.
        let said = include_str!("status_text.rs").split("pub fn why_line").nth(1).unwrap();
        let said = said.split("\n}\n").next().unwrap().lines().filter_map(|l| l.strip_prefix("        \""));
        for code in said.filter_map(|l| l.split('"').next()) {
            assert!(codes.contains(&code), "{code} is not in docs/apps.md");
        }
        for code in codes {
            for until in [0, 1_800_000_000_000] {
                let line = why_line(&reason(code, until));
                assert!(line != code && line.ends_with('.'), "{code}: {line}");
            }
        }
        assert!(why_line(&reason("devices_offline", 0)).contains("deck, pi"));
        assert!(why_line(&reason("host_silent", 0)).contains("mac"));
        assert!(why_line(&reason("update", 0)).contains("0.7.0"));
        assert_ne!(why_line(&reason("muted", 0)), why_line(&reason("muted", 1_800_000_000_000)));
        assert_eq!(why_line(&reason("from_later", 0)), "from_later");
    }

    use super::*;
    use crate::control::Away;

    #[test]
    fn devices_table() {
        let devs = vec![
            Device {
                id: "aa".into(),
                name: "pi".into(),
                os: "linux".into(),
                role: "member".into(),
                version: "0.6.0".into(),
                store: "hardware".into(),
                mode: "shared".into(),
                root: true,
                this: true,
                listed: true,
                online: true,
                ..Default::default()
            },
            Device {
                id: "bb".into(),
                name: "phone".into(),
                os: "ios".into(),
                role: "phone".into(),
                version: "0.5.0".into(),
                store: "file".into(),
                mode: "own".into(),
                muted: true,
                last_seen_ms: 1_000,
                ..Default::default()
            },
        ];
        let mut w = String::new();
        write_devices(&mut w, &devs, "0.6.0", 1_000 + 3 * 3_600_000);
        assert_eq!(
            w,
            "NAME              SYSTEM  VERSION      ROLE    ADMIN  KEYS       SYNC       SEEN     ID\n\
             pi (this device)  Linux   0.6.0        member  root   hardware   on         online   aa\n\
             phone *           iOS     0.5.0 (old)  phone          in a file  off muted  3 h ago  bb\n\
             * not in the devices list yet; the group's main device adds it when they meet.\n\
             (old): below CBB 0.6.0, the newest release the group passed around; update it.\n"
        );
    }

    #[test]
    fn hubs_in_the_table() {
        let d = |id: &str, hub, forward_only| Device {
            id: id.into(),
            name: id.into(),
            os: "linux".into(),
            role: "member".into(),
            listed: true,
            hub,
            forward_only,
            ..Default::default()
        };
        let mut w = String::new();
        write_devices(&mut w, &[d("deck", true, false), d("nas", true, true), d("pi", false, false)], "0.6.0", 0);
        let line = |id: &str| w.lines().find(|l| l.starts_with(id)).unwrap_or_default().to_string();
        assert!(line("deck").contains("member, hub "), "{w}");
        assert!(line("nas").contains("member, hub that only passes copies on"), "{w}");
        assert!(!line("pi").contains("hub"), "{w}");
    }

    /// A hub whose server has no user of its own says so, and whether the
    /// system keeps the server from the service's files.
    #[test]
    fn the_user_of_a_hubs_server() {
        let text = |shares_user, closed| {
            let away = Away { on: true, serving: true, shares_user, closed, ..Default::default() };
            away_text(&Status { away: Some(away), ..Default::default() })
        };
        let hub = "Sync over the internet: on; this computer is a hub of the group.\n";
        assert_eq!(text(false, false), hub);
        assert_eq!(text(false, true), hub);
        let shares = format!("{hub}  Its server runs as the user of the CBB service");
        let closed = text(true, true);
        assert!(closed.starts_with(&shares) && closed.contains("keeps it from the service's files"), "{closed}");
        let open = text(true, false);
        assert!(open.starts_with(&shares) && open.contains("could read this device's keys"), "{open}");
    }

    #[test]
    fn no_group() {
        let st = Status { version: "cbb dev".into(), ..Default::default() };
        assert_eq!(
            write_status(&st, &[], 0, ""),
            "cbb dev\nNot in a group. Run cbb new here to start one, or cbb pair to join one.\n"
        );
        // Why the last group was over comes first.
        for (code, says) in
            [("removed", "This device was removed from the group.\n"), ("group_closed", "The group was closed.\n")]
        {
            let why = vec![cbb_core::why::Reason {
                code: code.into(),
                level: cbb_core::why::Level::Stop,
                until_ms: 0,
                device: String::new(),
                devices: vec![],
                value: String::new(),
                detail: String::new(),
            }];
            let w = write_status(&Status { why, ..st.clone() }, &[], 0, "");
            assert!(w.contains(&format!("cbb dev\n{says}Not in a group. Run cbb new")), "{w}");
        }
        let left = Status { left_old_group: true, update: "0.7.0".into(), ..st };
        let w = write_status(&left, &[], 0, "");
        assert!(w.contains("CBB 0.7.0 is available") && w.contains("left its group of CBB 0.6"), "{w}");
        assert!(w.contains(&format!("To install it: {}\n", update_command())), "{w}");
        // A copy a package manager installed names that manager's command.
        let brew = Status { update_command: "brew upgrade cbb".into(), ..left };
        let w = write_status(&brew, &[], 0, "");
        assert!(w.contains("CBB 0.7.0 is available. To install it: brew upgrade cbb\n"), "{w}");
    }

    /// The lines of a device the group refuses, of a stopped group, of a
    /// mute and of sync that is off.
    #[test]
    fn what_status_warns_of() {
        let day = 24 * 3_600_000;
        let now = 1_800_000_000_000;
        let base = Status {
            version: "cbb dev".into(),
            device: "me".into(),
            group: "g".into(),
            role: "member".into(),
            os: "linux".into(),
            ..Default::default()
        };
        let w = |st: &Status| write_status(st, &[], now, "");
        assert!(w(&Status { muted: true, ..base.clone() }).contains("until it is unmuted"));
        assert!(
            w(&Status { muted: true, muted_until_ms: now + day, ..base.clone() })
                .contains("This device is muted until")
        );
        assert!(w(&Status { mode: "own".into(), ..base.clone() }).contains("Sync is off until cbb sync on"));
        assert!(
            w(&Status { mode: "own".into(), sync_until_ms: now + day, ..base.clone() })
                .contains("Sync is off until 20")
        );
        for os in [
            "linux",
            "windows",
            "macos",
            "ios",
            "android",
            "aurora",
            "sailfish",
            "harmonyos",
            "watchos",
            "wearos",
            "none",
        ] {
            assert_ne!(os_name(os), "?", "{os}");
        }
        assert_eq!(os_name("plan9"), "?");
    }

    /// The table's admin column (root above admin), where the
    /// keys live (proven hardware, a rootless file), when a device was seen.
    #[test]
    fn the_tables_columns_say_each_state() {
        let d = |id: &str, f: &dyn Fn(&mut Device)| {
            let mut d =
                Device { id: id.into(), name: id.into(), os: "linux".into(), listed: true, ..Default::default() };
            f(&mut d);
            d
        };
        let now = 100 * 24 * 3_600_000;
        let devs = [
            d("root", &|d| (d.root, d.admin, d.store) = (true, true, "proven".into())),
            d("admin", &|d| (d.admin, d.store, d.last_seen_ms) = (true, "rootless".into(), now - 30_000)),
            d("away", &|d| d.last_seen_ms = now - 5 * 60_000),
            d("gone", &|d| d.last_seen_ms = now - 3 * 24 * 3_600_000),
            d("never", &|_| {}),
        ];
        let mut w = String::new();
        write_devices(&mut w, &devs, "", now);
        let line = |id: &str| w.lines().find(|l| l.starts_with(id)).unwrap_or_default().to_string();
        assert!(line("root").contains(" root ") && line("root").contains("proven hardware"), "{w}");
        let admin = line("admin");
        assert!(admin.contains(" admin ") && admin.contains("in a file, rootless"), "{w}");
        assert!(admin.contains("just now"), "{w}");
        assert!(line("away").contains("5 min ago"), "{w}");
        assert!(line("gone").contains("3 days ago"), "{w}");
        assert!(line("never").contains("not seen here") && line("never").contains(" unknown "), "{w}");
    }

    /// The main device says where its owner key is, and after a move into a chip
    /// that its admins add nothing alone.
    #[test]
    fn where_the_owner_key_is() {
        let of = |at: &str, notices: Vec<serde_json::Value>| {
            write_status(&Status { group: "g".into(), owner_key: at.into(), notices, ..Default::default() }, &[], 0, "")
        };
        assert!(!of("", Vec::new()).contains("owner key"));
        for (at, says) in [("chip", "security chip, which asks you"), ("sealed", "sealed on"), ("file", "in a file")] {
            assert!(of(at, Vec::new()).contains(says), "{at}");
        }
        let moved = vec![serde_json::json!({ "kind": "admins_chip_key" })];
        assert!(of("chip", moved).contains("you confirm each device yourself"));
    }

    /// The key level that the main device set is said under the device's line.
    #[test]
    fn the_key_level_is_said() {
        let of = |level: &str| {
            write_status(&Status { group: "g".into(), key_level: level.into(), ..Default::default() }, &[], 0, "")
        };
        assert!(!of("hardware").contains("hardware"));
        assert!(of("proven").contains("Attestation required"));
    }
}
