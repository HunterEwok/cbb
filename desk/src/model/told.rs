// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the app says of an error, a refusal, a reason and a notice, by their
//! codes: the engine gives no words for the person (docs/api.md, "Errors and
//! logs"). The Mac app says the same.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use crate::api::{self, Notice, error::Kind, notices_screen, why::Level};
use crate::engine::{Away, Failure, tell};
use crate::files::tree;
use crate::log::Log;
use crate::settings::Settings;
use crate::{clock, t, words};

/// What to do about a command that a device refused, by the word of its refusal.
pub fn command(why: &str, device: &str) -> String {
    let d = if device.is_empty() { t!("The device") } else { device.to_owned() };
    match why {
        "paste_off" => {
            t!("Remote paste is off on %@. Turn it on there: Settings, Advanced, Paste from other devices.", d)
        }
        "enter_off" => t!(
            "%@ does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices.",
            d
        ),
        "console_off" => t!("Only a text console is open on %@, and pasting into consoles is off there.", d),
        "app_closed" => t!(
            "Open the CBB app on %@. On a Mac, also allow it in System Settings, Privacy & Security, Accessibility.",
            d
        ),
        "no_target" | "no_user" => {
            t!("Nothing on %@ can paste now: no one is signed in, or CBB does not run there.", d)
        }
        "paste_asked" => t!("%@ asks its user to allow pasting. Allow it there, then paste again.", d),
        "paste_declined" => t!("Pasting was not allowed on %@. To be asked again, sign out there and sign in.", d),
        "no_field" => t!("Nothing on %@ took the paste. Click in a text field there, then try again.", d),
        "admin_window" => t!(
            "The window in front on %@ runs as administrator, and CBB cannot paste into it. Choose another window there, then try again.",
            d
        ),
        "locked" => t!("%@ is locked, or no one is at it. Unlock it and try again.", d),
        "busy" | "late" => t!("%@ did not answer in time. Try again.", d),
        "too_many" => t!("Too many at once for %@. Wait a moment and try again.", d),
        "copy_missing" => t!("The images or files did not reach %@. Try again.", d),
        "action_off" => t!("This quick action is off on %@. Its user turns it on there.", d),
        "action_missing" => t!("%@ has no such quick action.", d),
        "action_not_for_you" => t!("%@ runs this quick action only for other devices.", d),
        "action_key_in_file" => t!("%@ runs this quick action only for devices whose keys are in hardware.", d),
        "no_files" => t!("%@ does not take files.", d),
        "too_large" => t!("That is more than %@ takes at once. Send less.", d),
        "no_room" => t!("%@ has no room for more files: those that came before are not taken yet.", d),
        "sync_off" => t!("Sync is off on %@. Turn it on there and try again.", d),
        "no_command" => t!("%@ does not have this command.", d),
        "no_answer" => t!("No answer from %@. It may have done it: look before you try again.", d),
        "empty" => t!("The clipboard holds no text."),
        "stays" => t!("%@ refused the cancel: the change stays.", d),
        _ => t!("%@ refused it.", d),
    }
}

/// The title of a quick action: those that CBB brings in words, another by its name.
pub fn action(id: &str) -> String {
    match id {
        "lock" => t!("Lock the screen"),
        "sleep" => t!("Sleep"),
        "reboot" => t!("Reboot"),
        "shutdown" => t!("Shut down"),
        "cancel-shutdown" => t!("Cancel the reboot or shutdown"),
        "restart" => t!("Restart CBB"),
        "keyboard-layout" => t!("Switch the keyboard's layout"),
        _ => id.to_owned(),
    }
}

/// The app's own text for an error of the engine.
pub fn error(e: &api::Error) -> String {
    let code = e.code.as_str();
    moving(e).or_else(|| files(code)).or_else(|| server(code)).or_else(|| joining(code)).unwrap_or_else(|| own(e))
}

fn moving(e: &api::Error) -> Option<String> {
    Some(match e.code.as_str() {
        "recovery/card" => card(&e.message),
        "move/host" => t!("This device is the group's main device already."),
        "move/key" => t!("This recovery key does not open the group."),
        "move/used" => t!("This recovery key has moved the group already. Use the newer recovery key."),
        "move/same_key" => t!("This is the same recovery key again. Give the one that the lost main device made."),
        "move/removed" => {
            t!("This device was removed from the group. Leave the group here, then use the recovery key again.")
        }
        "move/other" => t!(
            "This device cannot take the group from this copy. Use a device that was off during the last move, or a new one."
        ),
        "move/damaged" => t!("The copy of the group is damaged."),
        "move/changed" => t!("The group has changed. Look at its devices again."),
        "process/stale" => t!("This has changed meanwhile. Look at it again."),
        "move/no_copy" => t!("No copy of the group was found. Turn on another device of the group, then try again."),
        "move/going" => t!("The group is moving to this device. Try again in a moment."),
        "move/interrupted" => t!("This was interrupted, and the group did not move. Begin again."),
        "create/interrupted" => {
            t!("This was interrupted, and no group was made. Destroy the recovery key, and begin again.")
        }
        "recovery/sheet" => t!("This is not a recovery key of CBB, or it has a mistake. Check it against the sheet."),
        "screens/panic" | "screens/bytes" => t!("Something in CBB broke, and the screen closed. Open it again."),
        "host/unreachable" => t!("CBB did not answer. Try again."),
        "owner/declined" => t!("You did not confirm it, so nothing changed."),
        _ => return None,
    })
}

/// What a YubiKey with a recovery key refused, by the core's message (member/src/piv.rs).
fn card(m: &str) -> String {
    if m.contains("wrong PIN") {
        let left =
            m.rsplit(';').next().unwrap_or_default().split(' ').find(|w| w.parse::<u32>().is_ok()).unwrap_or("0");
        return t!("Wrong PIN. Tries left before the YubiKey blocks it: %lld.", left);
    }
    match m {
        m if m.contains("PIN is blocked") => {
            t!("The YubiKey's PIN is blocked. Unblock it with its PUK in Yubico Authenticator, then try again.")
        }
        m if m.contains("firmware 5.3") => {
            t!("This YubiKey is older than firmware 5.3, which the recovery key needs. Use the printed sheet instead.")
        }
        m if m.contains("holds no recovery key") => t!("This YubiKey holds no recovery key."),
        m if m.contains("already holds this group's recovery key") => {
            t!("This YubiKey holds this group's recovery key already.")
        }
        m if m.contains("retired PIV slot") => {
            t!("Every place for keys on this YubiKey is in use. Use another YubiKey or the sheet.")
        }
        m if m.contains("two recovery keys") || m.contains("several recovery keys") => {
            t!("This YubiKey holds two recovery keys for this group. Use the sheet instead.")
        }
        m if m.contains("management key") => {
            t!("The app cannot use this YubiKey's management key. Use the printed sheet instead.")
        }
        _ => t!("The YubiKey did not answer as expected. Plug it in again and try again."),
    }
}

fn files(code: &str) -> Option<String> {
    Some(match code {
        "clip/away" => t!("The other device went away before it had them all. Send them again once it is online."),
        "clip/muted" => t!("This device is muted: its copies do not reach the group."),
        "clip/save" => t!("The files could not be opened. Free some space on this device, then try again."),
        _ => return None,
    })
}

fn server(code: &str) -> Option<String> {
    Some(match code {
        "server_link/start" => t!("This is not the link of a server."),
        "server/unreachable" => t!("The server does not answer. The group stays on its server."),
        "server/another" => t!("Another server answers at this address: its fingerprint is not that of the link."),
        "server/old_http" | "server/broken" => {
            t!("There is no CBB server at this address, or its web server is not set up right.")
        }
        "server/full" => t!("The server has no room left."),
        _ if code.starts_with("server_link/") => t!("The link is damaged. Copy it whole again."),
        _ => return None,
    })
}

fn joining(code: &str) -> Option<String> {
    Some(match code {
        "join/not_code" => t!("This is not a code of CBB."),
        "join/newer" => t!("This code is of a newer version of CBB. Update CBB on this device."),
        "join/digits" => t!("These are not the digits of a new device. Type all that it shows."),
        "join/own_code" => t!("This is the code of a new device. Scan it with a device that is in the group."),
        "join/group_code" => t!("This is the code of a group. Scan it with the new device."),
        "join/digits_wrong" => t!("Other digits were typed on the main device. Show new digits here."),
        "join/digits_late" => t!("These digits are over. Show new digits here."),
        "join/digits_tried" => t!("Wrong digits were typed too often. Show new digits here."),
        "join/wrong_digits" => {
            t!("These are not the digits of the new device. Show new digits on it, and type them here.")
        }
        "join/refused" => t!("The person at the main device did not let this device in."),
        "join/invite_over" => t!("This invitation is no longer valid. Ask for a new one."),
        "join/invite_late" => t!("The time of this invitation is over. Ask for a new one."),
        "join/invite_used" => {
            t!("Another device used this invitation first. Tell the person who invited you, and ask for a new one.")
        }
        "join/invite_refused" => {
            t!("The device was not let in, and the invitation is no longer valid. Make a new one.")
        }
        "join/invite_ended" => {
            t!("The invitation is no longer valid: this device uses another server now, or none. Make a new one.")
        }
        "away/off" => t!("Sync over the internet is off on this device. Turn it on to invite from another network."),
        "away/not_yet" => t!("This device has not reached the group's server yet. Try again in a moment."),
        "server/another" => t!("Another server answered in place of the group's. Try again from another network."),
        "server/old_http" => t!(
            "The server does not support HTTP/2. If it is your own, turn on HTTP/2 in the web server in front of it."
        ),
        "server/full" | "share/full" | "mailbox/full" | "mailbox/busy" => {
            t!("The group's server has no room now. Try again later.")
        }
        "join/lost" => t!("The main device is out of reach. Add this device once more."),
        "join/no_answer" => t!("The main device did not answer. Show a new code on it, then try again."),
        "join/late" => t!("No device joined in time. Add the device again."),
        "join/tried" => t!("The code was wrong too often. Add the device again."),
        "join/not_saved" => {
            t!("This device could not save the request of the new one. Check its disk, then add the device again.")
        }
        "join/unfinished" => {
            t!("The device is in the group, but it did not get all it needs. Remove it, and add it again.")
        }
        "join/strange_network" => {
            t!("This computer is on a network that is none of the group's. New devices there cannot find it.")
        }
        "join/no_network" => t!(
            "This device is on no local network where others reach it. Connect it to the network of the other device."
        ),
        "join/not_invite" => t!("This is not a CBB invitation."),
        "join/file" => t!("CBB could not read this file."),
        "join/interrupted" => t!("This was interrupted. Begin again."),
        "join/carrying" => t!("The main device still has the code you sent before."),
        "join/main_busy" => t!("Another device is being added on the main device. Finish that there, then try again."),
        "join/main_refused" => t!("The person at the main device did not let the new device in."),
        "join/main_late" => t!(
            "The new device was not added in time. Check that it is on the same network as the main device, then add it again."
        ),
        "join/main_away" => t!("The main device was out of reach. Open CBB on it, then add the device again."),
        "join/main_not_saved" => {
            t!("The main device could not save the request. Check its disk, then add the device again.")
        }
        "join/main_ended" => t!("The request was closed on the main device. Add the device again."),
        "join/main_old" => t!("Update CBB on the main device to add devices from this one."),
        "join/main_failed" => t!("The main device did not take the code. Add the device again."),
        "join/main_restarted" => t!("CBB on the main device started again. Look there whether the device was added."),
        "join/request_over" => t!("This request is over. Add the device again."),
        _ if code.starts_with("server/") => {
            t!("The group's server did not answer. Check that this device is online, then try again.")
        }
        _ => return None,
    })
}

fn own(e: &api::Error) -> String {
    match e.code.as_str() {
        "host/authorize" => t!("This computer cannot ask you to confirm it. Install polkit, then try again."),
        "process/closed" => t!("Another program began to add a device, or to join a group."),
        "rights/not_root" => t!("Only the group's main device can do this."),
        "rights/admins" => t!("The group has 16 admins, and it can have no more."),
        "group/refused" => t!("The group does not allow this now."),
        "bus/not_built" | "engine/not_written" => t!("CBB cannot do this yet."),
        "commands/not_done" => t!("The device is not connected. Try again when it shows as connected."),
        "clip/too_long" => t!("This text is too long."),
        "clip/over_limit" => {
            t!("Not sent: this text is too large for the free server. More goes through a server of your own.")
        }
        "clip/no_files" => t!(
            "Not sent: images and files do not go through the free server. They go inside one network or through a server of your own."
        ),
        "clip/too_large" => t!("The files are more than this device sends at once. Send fewer."),
        "clip/files" => t!("The files could not be read. Try again."),
        "clip/gone" => t!("These files are no longer on this device."),
        "process/unknown" => t!("This was not finished. Start it again."),
        "records/newer" => t!("A newer version of CBB saved this group. Update CBB on this device."),
        "records/older" => t!("An earlier version of CBB made this group."),
        "records/key_lost" => t!("This device's security chip does not have the key to its group."),
        "records/damaged" | "bus/broken_record" => {
            t!("The saved group of this device is damaged. Leave the group here, then join again.")
        }
        "records/full" => t!(
            "This device's storage is full. Free up some space, then try again. If that does not help, restart this device."
        ),
        "admins/chip_key" => {
            t!("The owner key is in the security chip of this device, so you confirm each device yourself.")
        }
        "owner/asking" => t!("Another change of the group waits for your confirmation."),
        "owner/chip" => t!("This device's security chip did not answer. Try again."),
        "owner/nobody" => t!("CBB could not ask you to confirm it. Try again in a minute."),
        "owner/other_person" => t!("Another user of this device made the group, so only they can confirm this here."),
        "group/already" => t!("This device is already in a group."),
        "group/settings_full" => t!("The group has no room for another device."),
        "group/closed" => t!("The group is closed."),
        "group/unfinished" => t!("The change is not saved yet. CBB will finish it by itself."),
        "group/none" => t!("This device is in no group."),
        "away/consent" => t!("Allow sync over the internet first."),
        _ if e.code.starts_with("rights/") => t!("Only the main device or an admin can do this."),
        // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
        _ => match e.kind() {
            Kind::Unavailable => t!("This device cannot do this yet."),
            Kind::Bug => t!("The service answered something unexpected."),
            _ => t!("The service could not do it. Try again."),
        },
    }
}

/// Why the files that a person picked do not go.
pub fn refused_files(why: tree::Why) -> String {
    match why {
        tree::Why::Nothing => t!("There are no files to send."),
        tree::Why::TooLarge => t!("The files are larger than 1 GB together."),
        tree::Why::TooMany => t!("These are more than 10,000 files. Send fewer at once."),
        tree::Why::LongPath => t!("The names of the files and folders are too long."),
        tree::Why::Unread => t!("The files could not be read. Try again."),
    }
}

/// What went wrong, and its cause for the log and for the person who turned
/// the error details on.
pub fn of(e: &Failure) -> (String, String) {
    let text = match e {
        Failure::Away(Away::Denied, _) => {
            t!("No permission to use the service: add your user to the cbb group and sign in again.")
        }
        Failure::Away(..) => {
            t!(
                "The CBB service is not running on this device. Restart the device. If that does not help, install CBB again."
            )
        }
        Failure::Files(refused) => refused_files(refused.why),
        Failure::Engine(e) if e.message.is_empty() => t!("The service answered something unexpected."),
        Failure::Engine(e) => error(e),
        Failure::Said(text, _) => text.clone(),
        Failure::Cancelled => t!("You did not confirm it, so nothing changed."),
    };
    (text, e.to_string())
}

/// A reason of WH in a sentence. The core decides the reasons; the app only says them.
pub fn why(r: &api::Why) -> String {
    let device = r.device.as_ref().map_or("", |d| d.name.as_str());
    let (value, names) = (r.value.as_str(), words::list(r.devices.iter().map(|d| &d.name)));
    let until = clock::until(r.until_ms, clock::now_ms());
    match r.code.as_str() {
        "not_in_group" => t!("This device is in no group."),
        "removed" => t!("This device was removed from the group."),
        "group_closed" => t!("The group was closed."),
        "key_copied" => t!("This device's key was copied: another device uses it too."),
        "behind" => t!("This device was away for too long."),
        "sync_off" => until.as_ref().map_or_else(
            || t!("Sync is off on this device."),
            |until| t!("Sync is off on this device until %@.", until),
        ),
        "away_off" => t!("No device of the group is on this network."),
        "new_network" => t!("The group's other computers cannot find this one on this network."),
        "clock_off" => t!("The date or time is wrong on this device or on another one of the group."),
        "no_proof" => t!("%@ is not a device of this group.", value),
        "not_met" => t!("Days since this device last met its group: %@.", value),
        "host_silent" => match device {
            "" => t!("The group's main device does not answer."),
            device => t!("The group's main device %@ does not answer.", device),
        },
        "broken" => t!("An error stopped the group on this device."),
        "key_lost" => t!("This device's security chip does not have the key to its group."),
        "damaged" => t!("The saved group of this device is damaged."),
        "disk_full" => t!("This device's storage is full."),
        "alone" => t!("Connected, but no other device of the group is online."),
        "muted" => until.as_ref().map_or_else(
            || t!("This device is muted: its copies do not reach the group."),
            |until| t!("This device is muted until %@: its copies do not reach the group.", until),
        ),
        "group_older" => t!("An earlier version of CBB made this group."),
        "newer" => t!("The group has records of a newer version."),
        "devices_offline" => t!("Offline: %@.", names),
        "devices_sync_off" => t!("Sync is off on: %@.", names),
        "devices_muted" => t!("Muted: %@.", names),
        "update" => t!("CBB %@ is available.", value),
        "nothing_here" => t!("The group sends nothing to this device."),
        "server" => match value {
            "" => t!("cbb.tools does not answer."),
            value => t!("The group's server %@ does not answer.", value),
        },
        _ => r.code.clone(),
    }
}

/// What to do about it; nothing when there is nothing to do.
pub fn advice(r: &api::Why) -> Option<String> {
    Some(match r.code.as_str() {
        "not_in_group" | "removed" => t!("Start a group or join one."),
        "group_closed" => {
            t!("Devices that were off learn it from this device. When they have all been on, leave the group here.")
        }
        "key_copied" | "behind" => t!("Leave the group here, and add this device again."),
        "sync_off" => t!("Turn sync on."),
        "away_off" => t!("Turn on the Internet switch."),
        "new_network" => t!("If you trust this network, mark it as trusted."),
        "clock_off" => t!("Set the date and time to automatic on both."),
        "no_proof" => t!("Check the address."),
        "not_met" => t!("Turn on another device of the group. If this device was removed, leave the group on it."),
        "host_silent" => t!("Turn it on and bring it to this network."),
        "broken" => t!("Restart this device. To see the cause, turn on Show error details."),
        "damaged" => t!("Leave the group on this device, then join again."),
        "disk_full" => t!("Free up some space, then restart this device."),
        "key_lost" => t!(
            "If its disk was in another computer, put it back there. Otherwise leave the group on this device, then join again."
        ),
        "alone" => t!("Turn on another device of the group."),
        "muted" => t!("Unmute it from a trusted device of the group."),
        "group_older" => t!("Leave the group on every device, then make a new one."),
        "newer" => t!("Update CBB on this device."),
        "nothing_here" => t!("Ask the group's owner to restore its rights."),
        "server" if r.level() == Level::Stop => t!("Check that this device is online."),
        "server" => t!("On the local network your devices still sync."),
        _ => return None,
    })
}

fn arg<'a>(n: &'a Notice, name: &str) -> &'a str {
    n.args.get(name).map_or("", String::as_str)
}

/// The names of the devices by their IDs in hex.
pub type Names = HashMap<String, String>;

/// A notice of NT in a sentence.
pub fn notice(row: &notices_screen::Row, names: &Names) -> String {
    let Some(n) = &row.notice else { return String::new() };
    let device = row.device.as_str();
    match n.kind.as_str() {
        // Of an action on a device whose card is closed now.
        "cancel_refused" => command("stays", device),
        kind @ ("action_refused" | "action_no_answer") => match arg(n, "code").strip_prefix("command/") {
            Some(why) => command(why, device),
            None => command(if kind == "action_refused" { "" } else { "late" }, device),
        },
        "refused" => refused(n, names),
        "change_arriving" => t!("A change of the group's main device is on its way."),
        "asks_to_join" => t!("%@ asks to join the group. Forwarded by %@.", device, arg(n, "by")),
        "device_left" => t!("%@ left the group.", device),
        "recovery_not_saved" => t!(
            "The group's recovery key is not saved yet: without it, losing this device means making the group again."
        ),
        "root_changed" => t!("%@ is now the group's main device, in place of %@.", arg(n, "name"), arg(n, "from")),
        "group_conflict" => t!(
            "There are two different states of this group, so somebody may have a copy of its owner key. Move the group with its recovery key: that makes a new one."
        ),
        "device_key_copied" => t!(
            "The key of %@ was copied: another device uses it too. CBB exchanges nothing with it. Remove it on the main device, then add it again.",
            device
        ),
        "admins_chip_key" => {
            t!("The owner key is in the security chip of this device, so you confirm each device yourself.")
        }
        _ => used_key(n).unwrap_or_else(|| n.kind.clone()),
    }
}

/// What becomes of the recovery key that moved the group here.
fn used_key(n: &Notice) -> Option<String> {
    match n.kind.as_str() {
        "last_recovery_key" => Some(t!(
            "Keep the recovery key you used: no other phone or computer of the group has the new copy of the group yet."
        )),
        "former_recovery_key" => {
            let has = match arg(n, "name") {
                "" => String::new(),
                name => t!("%@ has the new copy of the group.", name) + " ",
            };
            Some(
                has + &match arg(n, "yubikey") {
                    "" => t!("The recovery key you used is not needed any more. Destroy its sheet."),
                    card => {
                        t!("The recovery key you used is not needed any more. It is still on the YubiKey %@.", card)
                    }
                },
            )
        }
        _ => None,
    }
}

/// The command of another device that this computer refused, for a switch that its user can turn on here.
pub fn refused(n: &Notice, names: &Names) -> String {
    let by = names.get(arg(n, "by")).map_or_else(|| arg(n, "by"), String::as_str);
    match arg(n, "why") {
        "paste_off" => t!("%@ tried to paste here, and remote paste is off on this computer.", by),
        "enter_off" => t!("%@ tried to paste with Enter or line breaks, which this computer does not take.", by),
        "console_off" => {
            t!("%@ tried to paste into a text console, and pasting into consoles is off on this computer.", by)
        }
        "app_closed" => t!("%s tried to paste here while the CBB app was closed. Keep it open to take pastes.", by),
        "action_off" => t!("%@ asked for a quick action that is off here.", by),
        "action_key_in_file" => {
            t!("%@ asked for a quick action that runs here only for devices whose keys are in hardware.", by)
        }
        _ => t!("This computer refused a command from %@.", by),
    }
}

/// What the person reads of an error. It is logged with its cause; the cause
/// shows too while the error details are on: in a debug build, or where
/// Settings or `CBB_DEBUG` say so.
pub struct Teller {
    settings: Rc<Settings>,
    log: Rc<Log>,
    /// What this app says of a code in place of the words that the apps share.
    own: RefCell<HashMap<&'static str, String>>,
    /// The details are on or off where the person has not chosen, by what began the app.
    asked: Cell<Option<bool>>,
}

impl Teller {
    pub fn new(settings: Rc<Settings>, log: Rc<Log>) -> Teller {
        Teller { settings, log, own: RefCell::default(), asked: Cell::default() }
    }

    /// Says this of an error of this code from now on, where the way out of it is another one here.
    pub fn instead(&self, code: &'static str, text: String) {
        self.own.borrow_mut().insert(code, text);
    }

    /// Shows the details or not from now on, unless Settings say it.
    pub fn details_unless_set(&self, on: bool) {
        self.asked.set(Some(on));
    }

    fn words(&self, e: &Failure) -> (String, String) {
        let (said, cause) = of(e);
        let own = if let Failure::Engine(e) = e { self.own.borrow().get(e.code.as_str()).cloned() } else { None };
        (own.unwrap_or(said), cause)
    }

    /// Whether the error details are on.
    pub fn details(&self) -> bool {
        let asked = || match std::env::var("CBB_DEBUG").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        };
        self.settings.error_details().or(self.asked.get()).or_else(asked).unwrap_or(cfg!(debug_assertions))
    }

    /// The words for the failure, which is logged.
    pub fn error(&self, e: &Failure) -> String {
        self.error_as(e, None)
    }

    /// The same in other words.
    pub fn error_as(&self, e: &Failure, text: Option<String>) -> String {
        let (said, cause) = self.words(e);
        self.log.write(&format!("{said}\n{cause}"));
        self.shown(text.unwrap_or(said), &cause)
    }

    /// The same for one that is in the log already.
    pub fn again(&self, e: &Failure) -> String {
        let (said, cause) = self.words(e);
        self.shown(said, &cause)
    }

    pub fn shown(&self, text: String, cause: &str) -> String {
        if self.details() && !cause.is_empty() { format!("{text}\n\n{cause}") } else { text }
    }

    /// The same for an error of the engine whose cause is in the log.
    pub fn told(&self, text: Option<String>, e: &api::Error) -> String {
        let own = || self.own.borrow().get(e.code.as_str()).cloned().unwrap_or_else(|| error(e));
        self.shown(text.unwrap_or_else(own), &tell(e))
    }
}

#[cfg(test)]
mod tests;
