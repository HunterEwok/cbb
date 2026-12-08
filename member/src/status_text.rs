// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What cbb status prints, in the Go cbb's words (cmd/cbb's writeStatus,
//! writeDevices and the lines they call): this device, its group and the
//! group's devices as a table.

use std::fmt::Write;

use crate::control::{Away, Device, Media, Status};

/// How long before its end status warns that this device's member
/// certificate was not renewed, as Go's certWarning.
const CERT_WARNING_MS: i64 = 30 * 24 * 3600 * 1000;

/// What a hub of the project's forwarder is told when its entry points
/// may be out of date, as Go's entriesStale.
fn entries_stale() -> &'static str {
    tr!(
        "The list of the project's entry points is out of date, and the forwarder does not answer on the ways this device knows. Update CBB on a computer of the group (sudo cbb update), or import a new list there (cbb global entries import); the group passes it on."
    )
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
            w.push_str(tr!(
                "This device left its group, which was made before 0.6: groups are set up again from 0.6 on.\n"
            ));
        }
        w.push_str(tr!("Not in a group. Run cbb new here to start one, or cbb pair to join one.\n"));
        return w;
    }
    let _ = writeln!(w, "{}", tr!("Device {} ({}, {}), group {}", st.device, os_name(&st.os), st.role, st.group));
    // Only a group that requires attestation says so: an admin's key in
    // hardware is every group's rule (D-151).
    if st.key_level == "proven" {
        let _ = writeln!(w, "{}", crate::cli::key_level_line(&st.key_level));
    }
    if st.removed {
        w.push_str(tr!("This device was removed from the group: its members refuse it. To join this group again or another one, leave it here first: sudo cbb leave, then cbb pair.\n"));
    } else if st.frozen {
        w.push_str(tr!("Another admin froze this computer's admin key: its members refuse it until the group's root or an admin phone unfreezes it (cbb unfreeze on the root).\n"));
    } else if let Some(c) = renewal_line(st.cert_ends_ms, now_ms) {
        let _ = writeln!(w, "{c}");
    }
    for l in stop_lines(st) {
        let _ = writeln!(w, "{l}");
    }
    if !st.mode.is_empty() {
        let _ = writeln!(w, "{}", sync_line(st));
    }
    // The first reason the screen in the apps shows, unless a line above
    // already says it.
    if let Some(r) = st.why.first().filter(|r| {
        r.level == cbb_core::why::Level::Stop && !matches!(r.code.as_str(), "removed" | "frozen" | "sync_off")
    }) {
        let _ = writeln!(w, "{}", tr!("Why it does not sync: {}", why_line(r)));
    }
    if st.muted && st.muted_until_ms == 0 {
        w.push_str(tr!("An admin muted this device: its copies do not reach the group until an admin unmutes it.\n"));
    } else if st.muted {
        let _ = writeln!(
            w,
            "{}",
            tr!(
                "An admin muted this device until {}: its copies do not reach the group until then.",
                crate::cli::local_minute(st.muted_until_ms)
            )
        );
    }
    if !st.quiet.is_empty() {
        let _ = writeln!(
            w,
            "{}",
            tr!(
                "Quiet on {}: a network where this computer has not met its group, so it does not publish itself or take connections there, and only looks for the members. It does once it connects to a member there; on the local network after a new router, run sudo cbb network.",
                st.quiet.join(", ")
            )
        );
    }
    write_away(&mut w, st.away.as_ref(), limit);
    write_media(&mut w, st.media.as_ref());
    if st.peers.is_empty() {
        w.push_str(tr!("No members connected.\n"));
    }
    write_unreached(&mut w, st, devs);
    write_devices(&mut w, devs, &st.peers, &st.release, now_ms);
    w
}

/// One reason why this device does not sync (cbb_core::why) in the user's
/// language: what is wrong, then what to do, as the apps' screen says it.
pub fn why_line(r: &cbb_core::why::Reason) -> String {
    match r.code.as_str() {
        "not_in_group" => format!("{} {}", tr!("This device is in no group."), tr!("Start a group or join one.")),
        "removed" => format!(
            "{} {}",
            tr!("This device was removed from the group."),
            tr!("Leave the group on this device, then join again.")
        ),
        "frozen" => format!(
            "{} {}",
            tr!("Another admin froze this device's admin key."),
            tr!("Ask the group's root to unfreeze it.")
        ),
        "recovery_fork" => format!(
            "{} {}",
            tr!("The group's recovery key signed two different owners: the group has stopped for good."),
            tr!("Start a new group and pair the devices again.")
        ),
        "root_two_histories" => format!(
            "{} {}",
            tr!("The group's root signed two different histories: the group stops."),
            tr!("The group's root decides on its alerts.")
        ),
        "admins_conflict" => format!(
            "{} {}",
            tr!("Two admins of the group disagree: the group stops."),
            tr!("The group's root decides on its alerts.")
        ),
        "admits_conflict" => format!(
            "{} {}",
            tr!("Two admins admitted these devices differently, so they count for nothing: {}.", r.devices.join(", ")),
            tr!("The group's root admits the device itself, removes it, or removes one of the two admins.")
        ),
        "owner_disagrees" => format!(
            "{} {}",
            tr!("These devices count another owner of the group: {}.", r.devices.join(", ")),
            tr!("The group's root decides on its alerts.")
        ),
        "nothing_here" => format!(
            "{} {}",
            tr!("The group's records give this device nothing."),
            tr!("Ask the group's root about this device.")
        ),
        "no_secrets_here" => format!(
            "{} {}",
            tr!("The group seals no secrets to this device."),
            tr!("Ask the group's root about this device.")
        ),
        "change_arriving" => {
            tr!("A change of the group's root is arriving: CBB asks the other devices for it.").to_string()
        }
        "checkpoint_stuck" => format!(
            "{} {}",
            tr!("The group's records wait for records no device has offered."),
            tr!("Connect the group's root, which has them.")
        ),
        "copy_waits" => tr!("Copies wait for their senders' records: {}.", r.devices.join(", ")).to_string(),
        "stopped" => format!(
            "{} {}",
            tr!("The group's records stop the exchange."),
            tr!("The group's root decides on its alerts.")
        ),
        "secrets_stopped" => tr!("The group sends no secrets until its root decides.").to_string(),
        "sync_off" if r.until_ms > 0 => format!(
            "{} {}",
            tr!("Sync is off on this device until {}.", crate::cli::local_minute(r.until_ms)),
            tr!("Turn sync on.")
        ),
        "sync_off" => format!("{} {}", tr!("Sync is off on this device."), tr!("Turn sync on.")),
        "only_device" => format!("{} {}", tr!("This is the group's only device."), tr!("Add a phone or a computer.")),
        "away_off" => format!("{} {}", tr!("No device of the group is on this network."), tr!("Turn on Internet.")),
        "new_network" => format!(
            "{} {}",
            tr!("This computer has not met its group on this network."),
            tr!("If you trust this network, run sudo cbb network.")
        ),
        "no_hub" => format!(
            "{} {}",
            tr!("Internet is on, but the group has no hub."),
            tr!("Make a computer on the local network the hub, in its advanced settings.")
        ),
        "hub_not_met" => format!(
            "{} {}",
            tr!("Internet is on, but this device has not been on the hub's local network yet."),
            tr!(
                "Connect it once to the hub's local network while the hub is on: then it reaches the hub from anywhere."
            )
        ),
        "tunnel_blocked" => format!(
            "{} {}",
            tr!("The tunnel to the hub {} does not get through.", r.device),
            tr!("This network may block tunnels: turn on the tunnel's disguise on the hub.")
        ),
        "hub_unreachable" => {
            format!("{} {}", tr!("The hub {} does not answer.", r.device), tr!("Check that the hub is on and online."))
        }
        "alone" => format!(
            "{} {}",
            tr!("Connected, but no other device of the group is online."),
            tr!("Turn on another device of the group.")
        ),
        "relay_down" => format!(
            "{} {}",
            tr!("The relay does not answer."),
            tr!("Check the internet connection; CBB tries again by itself.")
        ),
        "hub_waiting" => format!(
            "{} {}",
            tr!("This device is the hub, and no device has connected yet."),
            tr!(
                "Devices that connect over the internet reach it after they connect once to its local network with Internet on."
            )
        ),
        "muted" if r.until_ms > 0 => format!(
            "{} {}",
            tr!(
                "An admin muted this device until {}: its copies do not reach the group.",
                crate::cli::local_minute(r.until_ms)
            ),
            tr!("Ask an admin to unmute it.")
        ),
        "muted" => format!(
            "{} {}",
            tr!("An admin muted this device: its copies do not reach the group."),
            tr!("Ask an admin to unmute it.")
        ),
        "forwarder_down" => format!(
            "{} {}",
            tr!("The forwarder does not take this hub."),
            tr!("Devices that connect over the internet may not reach it; CBB tries again by itself.")
        ),
        "entries_stale" => format!(
            "{} {}",
            tr!("The list of the forwarders' entry points is out of date."),
            tr!("Update CBB on a computer of the group.")
        ),
        "newer" => {
            format!("{} {}", tr!("The group has records of a newer version."), tr!("Update CBB on this device."))
        }
        "unreached" => format!(
            "{} {}",
            tr!("Devices on the local network cannot connect to this one: {}.", r.devices.join(", ")),
            tr!("Let CBB through this computer's firewall.")
        ),
        "devices_offline" => tr!("Offline: {}.", r.devices.join(", ")).to_string(),
        "devices_sync_off" => tr!("Sync is off on: {}.", r.devices.join(", ")).to_string(),
        "devices_muted" => tr!("Muted by an admin: {}.", r.devices.join(", ")).to_string(),
        "update" => tr!("CBB {} is available.", r.value).to_string(),
        other => other.to_string(),
    }
}

/// Says when members on the local network could not connect to this device and sync
/// with it only because it dials them back, as Go's writeUnreached: a
/// firewall here drops the member port, and a phone would not sync.
fn write_unreached(w: &mut String, st: &Status, devs: &[Device]) {
    if st.unreached.is_empty() {
        return;
    }
    let names: Vec<&str> = st
        .unreached
        .iter()
        .map(|id| devs.iter().find(|d| &d.id == id && !d.name.is_empty()).map_or(id.as_str(), |d| d.name.as_str()))
        .collect();
    let port = if st.port == 0 { 8764 } else { st.port };
    let express = if cfg!(windows) { "-Express" } else { "--express" };
    let _ = writeln!(
        w,
        "{}",
        tr!(
            "Warning: {} could not connect to this device; they sync only because this device connects to them.",
            names.join(", ")
        )
    );
    let _ = writeln!(
        w,
        "{}",
        tr!("A firewall here likely drops TCP {} from the local network, and phones cannot reach this device.", port)
    );
    let _ = writeln!(
        w,
        "{}",
        tr!("Allow TCP {} and UDP 5353 from the local network, or run the installer again with {}.", port, express)
    );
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

/// A local date, YYYY-MM-DD.
fn local_date(ms: i64) -> String {
    let t = crate::sys::local_time_at(ms);
    format!("{:04}-{:02}-{:02}", t.year, t.month, t.day)
}

/// Warns when this device's member certificate has ended or ends soon, as
/// Go's certLine.
fn renewal_line(ends_ms: i64, now_ms: i64) -> Option<String> {
    if ends_ms == 0 {
        return None;
    }
    if now_ms >= ends_ms {
        return Some(tr!(
            "This device's certificate ended on {}, before an admin renewed it: the group's members refuse it. If this device's date ({}) is wrong, set it right; otherwise, to join again, leave the group here (sudo cbb leave) and join.",
            local_date(ends_ms),
            local_date(now_ms)
        ));
    }
    (ends_ms - now_ms < CERT_WARNING_MS).then(|| {
        tr!("This device's certificate ends on {} and no admin has renewed it: connect it to the group's root or an admin before then, or it must join again.", local_date(ends_ms))
    })
}

/// Why the group stops, as Go's stopLines.
fn stop_lines(st: &Status) -> Vec<String> {
    let mut out = Vec::new();
    match st.stop.as_str() {
        "full" => out.push(
            tr!(
                "The group is stopped: its members exchange records only, no clipboard, until the group's root decides."
            )
            .to_string(),
        ),
        "secrets" => out.push(tr!("The group sends no secrets until its root decides.").to_string()),
        _ => {}
    }
    for c in &st.conflicts {
        let who = if c.devices.is_empty() { tr!("devices unknown here").to_string() } else { c.devices.join(", ") };
        out.push(match c.kind.as_str() {
            "admins" => tr!("Admins removed or froze each other without seeing it ({}): the root decides by removing one of them (cbb remove NAME on a root computer, or on the root phone).", who),
            "two_histories" => tr!("{} signed two histories with one key, as a stolen key or a device brought back from a backup would: the group's root voids both (cbb resolve on a root computer, or on the root phone), and the device signs its records again.", who),
            "admits" => tr!("Two admins admitted one device differently ({}): the device counts for nothing until the root admits it itself, removes it, or removes one of the two admins.", who),
            k => tr!("A conflict of kind {} ({}): the root decides.", k, who),
        });
    }
    if st.newer > 0 {
        out.push(tr!("The group holds {} records of a later version of CBB: update it to read them.", st.newer));
    }
    out
}

/// Whether sync is on, and until when it is off, as Go's syncLine.
pub fn sync_line(st: &Status) -> String {
    if st.mode == "shared" {
        return tr!("Sync is on: copies here go to the group, and the group's copies come here.").to_string();
    }
    let until =
        if st.sync_until_ms != 0 { crate::cli::local_minute(st.sync_until_ms) } else { "cbb sync on".to_string() };
    tr!(
        "Sync is off until {}: this clipboard is this device's own; cbb paste prints the group's text, and cbb copy sends to the group.",
        until
    )
}

/// Sync over the internet, as Go's writeAway, with the underlying error in
/// debug mode.
pub fn write_away(w: &mut String, a: Option<&Away>, limit: &str) {
    let Some(a) = a else {
        w.push_str(tr!("Sync over the internet: off (cbb global on turns it on).\n"));
        w.push_str(limit);
        return;
    };
    w.push_str(limit);
    let detail = |w: &mut String, d: &str| {
        if !d.is_empty() && crate::error::show_details() {
            let _ = writeln!(w, "{}", tr!("  Detail: {}", d));
        }
    };
    if a.hub && a.standby {
        if a.hub_device.is_empty() {
            w.push_str(tr!("Sync over the internet: on; this device is one of the group's hubs. It looks for the hubs above it, and serves if none answers.\n"));
        } else {
            let _ = writeln!(
                w,
                "{}",
                tr!(
                    "Sync over the internet: on; this device is one of the group's hubs. The hub {}, above it, serves, so this one stands by as its client.",
                    a.hub_device
                )
            );
        }
    } else if a.hub {
        let devices = if a.clients == 1 { "device" } else { "devices" };
        let _ = writeln!(
            w,
            "{}",
            tr!(
                "Sync over the internet: on; this device is the hub, on UDP port {}, for {} {}.",
                a.port,
                a.clients,
                devices
            )
        );
        if a.obfuscated {
            w.push_str(tr!("  Obfuscated: the tunnel speaks AmneziaWG, so it does not look like WireGuard.\n"));
        }
        if a.vless {
            w.push_str(tr!("  VLESS: the clients try AmneziaWG over UDP first and reach the forwarder over VLESS, which looks like HTTPS to a website, where UDP does not pass.\n"));
        }
        if !a.endpoints.is_empty() {
            let _ = writeln!(w, "{}", tr!("  Reached at {}.", a.endpoints.join(", ")));
            let _ = writeln!(
                w,
                "{}",
                tr!("  The router must forward UDP port {} to this device, and its firewall must allow it.", a.port)
            );
        } else if a.forwarder.is_none() {
            w.push_str(tr!("  The hub has no address on the internet: cbb global hub address:port...\n"));
        }
        if let Some(f) = &a.forwarder {
            if f.registered && !f.seen.is_empty() {
                let _ = writeln!(
                    w,
                    "{}",
                    tr!("  Registered with the forwarder at {}, which reaches this hub at {}.", f.endpoint, f.seen)
                );
            } else if f.registered {
                let _ = writeln!(
                    w,
                    "{}",
                    tr!("  Registered with the forwarder at {}; it has not heard the hub's UDP port yet.", f.endpoint)
                );
            } else if f.error.is_empty() {
                let _ = writeln!(w, "{}", tr!("  Registering with the forwarder at {}.", f.endpoint));
            } else {
                let _ = writeln!(
                    w,
                    "{}",
                    tr!("  Not registered with the forwarder at {}: {}.", f.endpoint, crate::l10n::translate(&f.error))
                );
                detail(w, &f.detail);
            }
            if f.entries_stale {
                let _ = writeln!(w, "  {}", entries_stale());
            }
        }
    } else if let Some(r) = &a.relay {
        if r.connected && a.through {
            let _ = writeln!(
                w,
                "{}",
                tr!(
                    "Sync over the internet: on; connected to the relay at {} and through it to other devices.",
                    r.endpoint
                )
            );
        } else if r.connected && r.online.is_empty() {
            let _ = writeln!(
                w,
                "{}",
                tr!(
                    "Sync over the internet: on; connected to the relay at {}; no other device of the group is there now.",
                    r.endpoint
                )
            );
        } else if r.connected {
            let _ = writeln!(
                w,
                "{}",
                tr!(
                    "Sync over the internet: on; connected to the relay at {}, with {} other devices of the group there.",
                    r.endpoint,
                    r.online.len()
                )
            );
        } else if r.error.is_empty() {
            let _ = writeln!(w, "{}", tr!("Sync over the internet: on; connecting to the relay at {}.", r.endpoint));
        } else {
            let _ = writeln!(
                w,
                "{}",
                tr!(
                    "Sync over the internet: on; not connected to the relay at {}: {}.",
                    r.endpoint,
                    crate::l10n::translate(&r.error)
                )
            );
            detail(w, &r.detail);
        }
    } else if a.hub_device.is_empty() {
        w.push_str(tr!("Sync over the internet: on; waiting to meet the group's hub on the local network. The hub\n"));
        w.push_str(tr!("learns this device's keys there, so over the internet it syncs only after that.\n"));
    } else if a.through {
        let _ = writeln!(
            w,
            "{}",
            tr!("Sync over the internet: on; connected to the hub {} through the tunnel.", a.hub_device)
        );
    } else if a.vless {
        let _ = writeln!(
            w,
            "{}",
            tr!(
                "Sync over the internet: on; the hub is {}, reached over VLESS through its forwarder; not connected through the tunnel.",
                a.hub_device
            )
        );
    } else {
        let _ = writeln!(
            w,
            "{}",
            tr!(
                "Sync over the internet: on; the hub is {}, at {}; not connected through the tunnel.",
                a.hub_device,
                a.endpoints.join(", ")
            )
        );
    }
    if a.vless && !a.hub {
        w.push_str(tr!(
            "  VLESS: the tunnel goes inside VLESS to the hub's forwarder, which looks like HTTPS to a website.\n"
        ));
    }
    if !a.error.is_empty() {
        let _ = writeln!(w, "{}", tr!("  Problem: {}.", crate::l10n::translate(&a.error)));
        detail(w, &a.detail);
    }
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

/// The devices as a table, with the clock of each connected peer, as Go's
/// writeDevices.
fn write_devices(w: &mut String, devs: &[Device], peers: &[Device], newest: &str, now_ms: i64) {
    if devs.is_empty() {
        return;
    }
    let mut rows =
        vec![["NAME", "SYSTEM", "VERSION", "ROLE", "ADMIN", "KEYS", "SYNC", "SEEN", "CLOCK", "ID"].map(String::from)];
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
        } else if d.frozen {
            "frozen"
        } else if d.admin {
            "admin"
        } else {
            ""
        };
        let clock = match peers.iter().find(|p| p.id == d.id) {
            Some(p) if p.skew_ms.abs() > 5000 => {
                tr!(
                    "off by {}; check its time",
                    crate::cli::go_duration(p.skew_ms.signum() * ((p.skew_ms.abs() + 500) / 1000) * 1000)
                )
            }
            Some(_) => "ok".to_string(),
            None => String::new(),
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
            clock,
            d.id.clone(),
        ]);
    }
    table(w, &rows);
    if unlisted {
        w.push_str(tr!("* not in the devices list yet; the group's root adds it when they meet.\n"));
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

/// Where a device's keys live, as Go's keys.
fn keys(d: &Device) -> &'static str {
    match d.store.as_str() {
        "proven" => tr!("proven hardware"),
        "hardware" => "hardware",
        "file" => "in a file",
        "rootless" => tr!("in a file, rootless"),
        _ => "",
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
        let st = Status {
            device: "me".into(),
            group: "g".into(),
            role: "member".into(),
            mode: "shared".into(),
            away: Some(crate::control::Away { hub_device: "mac".into(), ..Default::default() }),
            ..Default::default()
        };
        let devs = [Device { id: "a".into(), name: "mac".into(), ..Default::default() }];
        let st = Status { why: crate::why::reasons(&st, &devs, 1), ..st };
        let w = write_status(&st, &devs, 1, "");
        assert!(
            w.contains(
                "Why it does not sync: The tunnel to the hub mac does not get through. This network may block tunnels"
            ),
            "{w}"
        );
        let off = Status { mode: "own".into(), ..st.clone() };
        let off = Status { why: crate::why::reasons(&off, &devs, 1), ..off };
        assert!(!write_status(&off, &devs, 1, "").contains("Why it does not sync"));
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
        assert!(codes.len() >= 30, "{codes:?}");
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
        for code in codes {
            for until in [0, 1_800_000_000_000] {
                let line = why_line(&reason(code, until));
                assert!(line != code && line.ends_with('.'), "{code}: {line}");
            }
        }
        assert!(why_line(&reason("owner_disagrees", 0)).contains("deck, pi"));
        assert!(why_line(&reason("tunnel_blocked", 0)).contains("mac"));
        assert!(why_line(&reason("update", 0)).contains("0.7.0"));
        assert_ne!(why_line(&reason("muted", 0)), why_line(&reason("muted", 1_800_000_000_000)));
        assert_eq!(why_line(&reason("from_later", 0)), "from_later");
    }

    #[test]
    fn unreached() {
        let mut w = String::new();
        write_unreached(&mut w, &Status { port: 9000, ..Default::default() }, &[]);
        assert!(w.is_empty(), "nothing unreached, yet: {w}");
        let st = Status { port: 9000, unreached: vec!["id1".into(), "id2".into()], ..Default::default() };
        let devs = [Device { id: "id1".into(), name: "deck".into(), ..Default::default() }];
        write_unreached(&mut w, &st, &devs);
        assert!(w.contains("deck, id2 could not connect") && w.contains("TCP 9000"), "unreached: {w}");
    }

    use super::*;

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
        let peers = vec![Device { id: "aa".into(), skew_ms: -7_400, ..Default::default() }];
        let mut w = String::new();
        write_devices(&mut w, &devs, &peers, "0.6.0", 1_000 + 3 * 3_600_000);
        assert_eq!(
            w,
            "NAME              SYSTEM  VERSION      ROLE    ADMIN  KEYS       SYNC       SEEN     CLOCK                       ID\n\
             pi (this device)  Linux   0.6.0        member  root   hardware   on         online   off by -7s; check its time  aa\n\
             phone *           iOS     0.5.0 (old)  phone          in a file  off muted  3 h ago                              bb\n\
             * not in the devices list yet; the group's root adds it when they meet.\n\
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
        write_devices(&mut w, &[d("deck", true, false), d("nas", true, true), d("pi", false, false)], &[], "0.6.0", 0);
        let line = |id: &str| w.lines().find(|l| l.starts_with(id)).unwrap_or_default().to_string();
        assert!(line("deck").contains("member, hub "), "{w}");
        assert!(line("nas").contains("member, hub that only passes copies on"), "{w}");
        assert!(!line("pi").contains("hub"), "{w}");
    }

    #[test]
    fn no_group() {
        let st = Status { version: "cbb dev".into(), ..Default::default() };
        assert_eq!(
            write_status(&st, &[], 0, ""),
            "cbb dev\nNot in a group. Run cbb new here to start one, or cbb pair to join one.\n"
        );
        let left = Status { left_old_group: true, update: "0.7.0".into(), ..st };
        let w = write_status(&left, &[], 0, "");
        assert!(w.contains("CBB 0.7.0 is available") && w.contains("made before 0.6"), "{w}");
        assert!(w.contains(&format!("To install it: {}\n", update_command())), "{w}");
        // A copy a package manager installed names that manager's command.
        let brew = Status { update_command: "brew upgrade cbb".into(), ..left };
        let w = write_status(&brew, &[], 0, "");
        assert!(w.contains("CBB 0.7.0 is available. To install it: brew upgrade cbb\n"), "{w}");
    }

    /// The lines of a device the group refuses, of a stopped group, of a
    /// certificate that ends, of a mute and of quiet networks.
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
        assert!(w(&Status { removed: true, frozen: true, ..base.clone() }).contains("was removed from the group"));
        assert!(w(&Status { frozen: true, ..base.clone() }).contains("froze this computer's admin key"));
        assert!(w(&Status { cert_ends_ms: now - day, ..base.clone() }).contains("certificate ended on"));
        assert!(w(&Status { cert_ends_ms: now + day, ..base.clone() }).contains("certificate ends on"));
        assert!(!w(&Status { cert_ends_ms: now + 60 * day, ..base.clone() }).contains("certificate"));
        let stopped = Status {
            stop: "full".into(),
            conflicts: vec![
                crate::control::Conflict { kind: "admins".into(), devices: vec!["a".into(), "b".into()] },
                crate::control::Conflict { kind: "two_histories".into(), devices: vec!["pi".into()] },
                crate::control::Conflict { kind: "fork".into(), devices: Vec::new() },
            ],
            newer: 3,
            ..base.clone()
        };
        let text = w(&stopped);
        for want in [
            "The group is stopped",
            "Admins removed or froze each other without seeing it (a, b)",
            "pi signed two histories",
            "devices unknown here",
            "3 records of a later version",
        ] {
            assert!(text.contains(want), "{want}: {text}");
        }
        assert!(w(&Status { stop: "secrets".into(), ..base.clone() }).contains("sends no secrets"));
        assert!(w(&Status { muted: true, ..base.clone() }).contains("until an admin unmutes it"));
        assert!(
            w(&Status { muted: true, muted_until_ms: now + day, ..base.clone() }).contains("muted this device until")
        );
        assert!(w(&Status { quiet: vec!["Cafe".into()], ..base.clone() }).contains("Quiet on Cafe"));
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

    /// The table's admin column (root above frozen above admin), where the
    /// keys live (proven hardware, a rootless file), when a device was seen
    /// and a clock in step.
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
            d("frozen", &|d| (d.frozen, d.admin, d.store) = (true, true, "proven".into())),
            d("admin", &|d| (d.admin, d.store, d.last_seen_ms) = (true, "rootless".into(), now - 30_000)),
            d("away", &|d| d.last_seen_ms = now - 5 * 60_000),
            d("gone", &|d| d.last_seen_ms = now - 3 * 24 * 3_600_000),
            d("never", &|_| {}),
        ];
        let peers = [Device { id: "admin".into(), skew_ms: 1_000, ..Default::default() }];
        let mut w = String::new();
        write_devices(&mut w, &devs, &peers, "", now);
        let line = |id: &str| w.lines().find(|l| l.starts_with(id)).unwrap_or_default().to_string();
        assert!(line("frozen").contains(" frozen ") && line("frozen").contains("proven hardware"), "{w}");
        let admin = line("admin");
        assert!(admin.contains(" admin ") && admin.contains("in a file, rootless"), "{w}");
        assert!(admin.contains("just now") && admin.contains(" ok "), "{w}");
        assert!(line("away").contains("5 min ago"), "{w}");
        assert!(line("gone").contains("3 days ago"), "{w}");
        assert!(line("never").contains("not seen here"), "{w}");
    }

    /// The key level the group's root set is said under the device's line;
    /// a hub whose forwarder's list of entry points is out of date says
    /// what to do; two admins that admitted one device differently are
    /// named.
    #[test]
    fn the_key_level_a_stale_list_and_two_admissions_are_said() {
        let base = Status {
            version: "cbb dev".into(),
            device: "me".into(),
            group: "g".into(),
            role: "member".into(),
            os: "linux".into(),
            ..Default::default()
        };
        let w = |st: &Status| write_status(st, &[], 0, "");
        assert!(!w(&Status { key_level: "hardware".into(), ..base.clone() }).contains("hardware"));
        assert!(w(&Status { key_level: "proven".into(), ..base.clone() }).contains("Attestation required"));
        let away = crate::control::Away {
            hub: true,
            forwarder: Some(crate::control::Forwarder {
                endpoint: "fwd.example:8764".into(),
                entries_stale: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        let text = w(&Status { away: Some(away), ..base.clone() });
        assert!(text.contains("Registering with the forwarder at fwd.example:8764"), "{text}");
        assert!(text.contains("entry points is out of date"), "{text}");
        let two = Status {
            stop: "full".into(),
            conflicts: vec![crate::control::Conflict { kind: "admits".into(), devices: vec!["tab".into()] }],
            ..base
        };
        assert!(w(&two).contains("Two admins admitted one device differently (tab)"), "{}", w(&two));
    }
}
