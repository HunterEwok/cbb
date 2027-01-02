// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Globalization;
using Cbb.Api.V1;
using Cbb.Engines;
using static Cbb.Texts.Words;

namespace Cbb.Model;

/// <summary>
/// What the app says of an error, a refusal, a reason and a notice, by their
/// codes: the engine gives no words for the person (docs/api.md, "Errors and
/// logs"). The Mac app says the same.
/// </summary>
public static class Told
{
    /// <summary>What to do about a command that a device refused, by the word of its refusal.</summary>
    public static string Command(string why, string device)
    {
        string d = device.Length == 0 ? T("The device") : device;
        return why switch
        {
            "paste_off" => T("Remote paste is off on %@. Turn it on there: Settings, Advanced, Paste from other devices.", d),
            "enter_off" => T("%@ does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices.", d),
            "console_off" => T("Only a text console is open on %@, and pasting into consoles is off there.", d),
            "app_closed" => T("Open the CBB app on %@. On a Mac, also allow it in System Settings, Privacy & Security, Accessibility.", d),
            "no_target" or "no_user" => T("Nothing on %@ can paste now: no one is signed in, or CBB does not run there.", d),
            "paste_asked" => T("%@ asks its user to allow pasting. Allow it there, then paste again.", d),
            "paste_declined" => T("Pasting was not allowed on %@. To be asked again, sign out there and sign in.", d),
            "no_field" => T("Nothing on %@ took the paste. Click in a text field there, then try again.", d),
            "admin_window" => T("The window in front on %@ runs as administrator, and CBB cannot paste into it. Choose another window there, then try again.", d),
            "locked" => T("%@ is locked, or no one is at it. Unlock it and try again.", d),
            "busy" or "late" => T("%@ did not answer in time. Try again.", d),
            "too_many" => T("Too many at once for %@. Wait a moment and try again.", d),
            "copy_missing" => T("The images or files did not reach %@. Try again.", d),
            "action_off" => T("This quick action is off on %@. Its user turns it on there.", d),
            "action_missing" => T("%@ has no such quick action.", d),
            "action_not_for_you" => T("%@ runs this quick action only for other devices.", d),
            "action_key_in_file" => T("%@ runs this quick action only for devices whose keys are in hardware.", d),
            "no_files" => T("%@ does not take files.", d),
            "too_large" => T("That is more than %@ takes at once. Send less.", d),
            "no_room" => T("%@ has no room for more files: those that came before are not taken yet.", d),
            "sync_off" => T("Sync is off on %@. Turn it on there and try again.", d),
            "no_command" => T("%@ does not have this command.", d),
            "no_answer" => T("No answer from %@. It may have done it: look before you try again.", d),
            "empty" => T("The clipboard holds no text."),
            "stays" => T("%@ refused the cancel: the change stays.", d),
            _ => T("%@ refused it.", d),
        };
    }

    /// <summary>The title of a quick action: those that CBB brings in words, another by its name.</summary>
    public static string Action(string id) => id switch
    {
        "lock" => T("Lock the screen"),
        "sleep" => T("Sleep"),
        "reboot" => T("Reboot"),
        "shutdown" => T("Shut down"),
        "cancel-shutdown" => T("Cancel the reboot or shutdown"),
        "restart" => T("Restart CBB"),
        "keyboard-layout" => T("Switch the keyboard's layout"),
        _ => id,
    };

    /// <summary>The app's own text for an error of the engine.</summary>
    public static string Error(Error e) => Move(e) ?? Files(e.Code) ?? Server(e.Code) ?? (e.Code is "host/authorize" or "host/confirm"
        ? T("Windows did not confirm it.") : null) ?? Joining(e.Code) ?? Own(e);

    private static string? Move(Error e) => e.Code == "recovery/card" ? Card(e.Message) : e.Code switch
    {
        "move/host" => T("This device is the group's main device already."),
        "move/key" => T("This recovery key does not open the group."),
        "move/used" => T("This recovery key has moved the group already. Use the newer recovery key."),
        "move/same_key" => T("This is the same recovery key again. Give the one that the lost main device made."),
        "move/removed" => T("This device was removed from the group. Leave the group here, then use the recovery key again."),
        "move/other" => T("This device cannot take the group from this copy. Use a device that was off during the last move, or a new one."),
        "move/damaged" => T("The copy of the group is damaged."),
        "move/changed" => T("The group has changed. Look at its devices again."),
        "process/stale" => T("This has changed meanwhile. Look at it again."),
        "move/no_copy" => T("No copy of the group was found. Turn on another device of the group, then try again."),
        "move/going" => T("The group is moving to this device. Try again in a moment."),
        "move/interrupted" => T("This was interrupted, and the group did not move. Begin again."),
        "create/interrupted" => T("This was interrupted, and no group was made. Destroy the recovery key, and begin again."),
        "recovery/sheet" => T("This is not a recovery key of CBB, or it has a mistake. Check it against the sheet."),
        "screens/panic" or "screens/bytes" => T("Something in CBB broke, and the screen closed. Open it again."),
        "host/unreachable" => T("CBB did not answer. Try again."),
        "owner/declined" => T("You did not confirm it, so nothing changed."),
        _ => null,
    };

    /// <summary>What a YubiKey with a recovery key refused, by the core's message (member/src/piv.rs).</summary>
    private static string Card(string m)
    {
        bool Says(string part) => m.Contains(part, StringComparison.Ordinal);
        if (Says("wrong PIN"))
        {
            string left = m.Split(';')[^1].Split(' ').FirstOrDefault(w => int.TryParse(w, CultureInfo.InvariantCulture, out _)) ?? "0";
            return T("Wrong PIN. Tries left before the YubiKey blocks it: %lld.", left);
        }
        return Says("PIN is blocked") ? T("The YubiKey's PIN is blocked. Unblock it with its PUK in Yubico Authenticator, then try again.")
            : Says("firmware 5.3") ? T("This YubiKey is older than firmware 5.3, which the recovery key needs. Use the printed sheet instead.")
            : Says("holds no recovery key") ? T("This YubiKey holds no recovery key.")
            : Says("already holds this group's recovery key") ? T("This YubiKey holds this group's recovery key already.")
            : Says("retired PIV slot") ? T("Every place for keys on this YubiKey is in use. Use another YubiKey or the sheet.")
            : Says("two recovery keys") || Says("several recovery keys") ? T("This YubiKey holds two recovery keys for this group. Use the sheet instead.")
            : Says("management key") ? T("The app cannot use this YubiKey's management key. Use the printed sheet instead.")
            : T("The YubiKey did not answer as expected. Plug it in again and try again.");
    }

    private static string? Files(string code) => code switch
    {
        "clip/away" => T("The other device went away before it had them all. Send them again once it is online."),
        "clip/muted" => T("This device is muted: its copies do not reach the group."),
        "clip/save" => T("The files could not be opened. Free some space on this device, then try again."),
        _ => null,
    };

    private static string? Server(string code) => code switch
    {
        "server_link/start" => T("This is not the link of a server."),
        _ when code.StartsWith("server_link/", StringComparison.Ordinal) => T("The link is damaged. Copy it whole again."),
        "server/unreachable" => T("The server does not answer. The group stays on its server."),
        "server/another" => T("Another server answers at this address: its fingerprint is not that of the link."),
        "server/old_http" or "server/broken" => T("There is no CBB server at this address, or its web server is not set up right."),
        "server/full" => T("The server has no room left."),
        _ => null,
    };

    private static string? Joining(string code) => code switch
    {
        "join/not_code" => T("This is not a code of CBB."),
        "join/newer" => T("This code is of a newer version of CBB. Update CBB on this device."),
        "join/digits" => T("These are not the digits of a new device. Type all that it shows."),
        "join/own_code" => T("This is the code of a new device. Scan it with a device that is in the group."),
        "join/group_code" => T("This is the code of a group. Scan it with the new device."),
        "join/digits_wrong" => T("Other digits were typed on the main device. Show new digits here."),
        "join/digits_late" => T("These digits are over. Show new digits here."),
        "join/digits_tried" => T("Wrong digits were typed too often. Show new digits here."),
        "join/wrong_digits" => T("These are not the digits of the new device. Show new digits on it, and type them here."),
        "join/refused" => T("The person at the main device did not let this device in."),
        "join/invite_over" => T("This invitation is no longer valid. Ask for a new one."),
        "join/invite_late" => T("The time of this invitation is over. Ask for a new one."),
        "join/invite_used" => T("Another device used this invitation first. Tell the person who invited you, and ask for a new one."),
        "join/invite_refused" => T("The device was not let in, and the invitation is no longer valid. Make a new one."),
        "join/invite_ended" => T("The invitation is no longer valid: this device uses another server now, or none. Make a new one."),
        "away/off" => T("Sync over the internet is off on this device. Turn it on to invite from another network."),
        "away/not_yet" => T("This device has not reached the group's server yet. Try again in a moment."),
        "server/another" => T("Another server answered in place of the group's. Try again from another network."),
        "server/old_http" => T("The server does not support HTTP/2. If it is your own, turn on HTTP/2 in the web server in front of it."),
        "server/full" or "share/full" or "mailbox/full" or "mailbox/busy" => T("The group's server has no room now. Try again later."),
        "join/lost" => T("The main device is out of reach. Add this device once more."),
        "join/no_answer" => T("The main device did not answer. Show a new code on it, then try again."),
        "join/late" => T("No device joined in time. Add the device again."),
        "join/tried" => T("The code was wrong too often. Add the device again."),
        "join/not_saved" => T("This device could not save the request of the new one. Check its disk, then add the device again."),
        "join/unfinished" => T("The device is in the group, but it did not get all it needs. Remove it, and add it again."),
        "join/strange_network" => T("This computer is on a network that is none of the group's. New devices there cannot find it."),
        "join/no_network" => T("This device is on no local network where others reach it. Connect it to the network of the other device."),
        "join/not_invite" => T("This is not a CBB invitation."),
        "join/file" => T("CBB could not read this file."),
        "join/interrupted" => T("This was interrupted. Begin again."),
        "join/carrying" => T("The main device still has the code you sent before."),
        "join/main_busy" => T("Another device is being added on the main device. Finish that there, then try again."),
        "join/main_refused" => T("The person at the main device did not let the new device in."),
        "join/main_late" => T("The new device was not added in time. Check that it is on the same network as the main device, then add it again."),
        "join/main_away" => T("The main device was out of reach. Open CBB on it, then add the device again."),
        "join/main_not_saved" => T("The main device could not save the request. Check its disk, then add the device again."),
        "join/main_ended" => T("The request was closed on the main device. Add the device again."),
        "join/main_old" => T("Update CBB on the main device to add devices from this one."),
        "join/main_failed" => T("The main device did not take the code. Add the device again."),
        "join/main_restarted" => T("CBB on the main device started again. Look there whether the device was added."),
        "join/request_over" => T("This request is over. Add the device again."),
        _ when code.StartsWith("server/", StringComparison.Ordinal) => T("The group's server did not answer. Check that this device is online, then try again."),
        _ => null,
    };

    private static string Own(Error e) => e.Code switch
    {
        "process/closed" => T("Another program began to add a device, or to join a group."),
        "rights/not_root" => T("Only the group's main device can do this."),
        "rights/admins" => T("The group has 16 admins, and it can have no more."),
        _ when e.Code.StartsWith("rights/", StringComparison.Ordinal) => T("Only the main device or an admin can do this."),
        "group/refused" => T("The group does not allow this now."),
        // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
        "bus/not_built" or "engine/not_written" => T("CBB cannot do this yet."),
        "commands/not_done" => T("The device is not connected. Try again when it shows as connected."),
        "clip/too_long" => T("This text is too long."),
        "clip/over_limit" => T("Not sent: this text is too large for the free server. More goes through a server of your own."),
        "clip/no_files" => T("Not sent: images and files do not go through the free server. They go inside one network or through a server of your own."),
        "clip/too_large" => T("The files are more than this device sends at once. Send fewer."),
        "clip/files" => T("The files could not be read. Try again."),
        "clip/gone" => T("These files are no longer on this device."),
        "process/unknown" => T("This was not finished. Start it again."),
        "records/newer" => T("A newer version of CBB saved this group. Update CBB on this device."),
        "records/older" => T("An earlier version of CBB made this group."),
        "records/key_lost" => T("This device's security chip does not have the key to its group."),
        "records/damaged" or "bus/broken_record" => T("The saved group of this device is damaged. Leave the group here, then join again."),
        "records/full" => T("This device's storage is full. Free up some space, then try again. If that does not help, restart this device."),
        "admins/chip_key" => T("The owner key is in the security chip of this device, so you confirm each device yourself."),
        "owner/asking" => T("Another change of the group waits for your confirmation."),
        "owner/chip" => T("This device's security chip did not answer. Try again."),
        "owner/nobody" => T("CBB could not ask you to confirm it. Try again in a minute."),
        "owner/other_person" => T("Another user of this device made the group, so only they can confirm this here."),
        "group/already" => T("This device is already in a group."),
        "group/settings_full" => T("The group has no room for another device."),
        "group/closed" => T("The group is closed."),
        "group/unfinished" => T("The change is not saved yet. CBB will finish it by itself."),
        "group/none" => T("This device is in no group."),
        "away/consent" => T("Allow sync over the internet first."),
        _ => e.Kind switch
        {
            Api.V1.Error.Types.Kind.Unavailable => T("This device cannot do this yet."),
            Api.V1.Error.Types.Kind.Bug => T("The service answered something unexpected."),
            _ => T("The service could not do it. Try again."),
        },
    };

    /// <summary>Why the files that a person picked do not go.</summary>
    public static string Tree(FilesRefused.Reason why) => why switch
    {
        FilesRefused.Reason.Nothing => T("There are no files to send."),
        FilesRefused.Reason.TooLarge => T("The files are larger than 1 GB together."),
        FilesRefused.Reason.TooMany => T("These are more than 10,000 files. Send fewer at once."),
        FilesRefused.Reason.LongPath => T("The names of the files and folders are too long."),
        _ => T("The files could not be read. Try again."),
    };

    /// <summary>
    /// What went wrong, and its cause for the log and for the person who turned
    /// the error details on.
    /// </summary>
    public static (string Text, string Cause) Of(Exception e) => e switch
    {
        ServiceAway { Why: ServiceAway.Reason.Denied } => (T("No permission to use the service: add your user to the cbb group and sign in again."), e.ToString()),
        ServiceAway => (T("The CBB service is not running on this device. Restart the device. If that does not help, install CBB again."), e.ToString()),
        FilesRefused f => (Tree(f.Why), e.ToString()),
        EngineError f => (f.Message.Length == 0 ? T("The service answered something unexpected.") : Error(f.Error), f.Told),
        SaidError f => (f.Message, f.Cause),
        _ => (T("The service answered something unexpected."), e.ToString()),
    };

    // MARK: Why it does not sync (WH)

    /// <summary>A reason in a sentence. The core decides the reasons; the app only says them.</summary>
    public static string Why(Why r)
    {
        string device = r.Device?.Name ?? "", value = r.Value, names = List(r.Devices.Select(d => d.Name));
        string? until = Until(r.UntilMs);
        return r.Code switch
        {
            "not_in_group" => T("This device is in no group."),
            "removed" => T("This device was removed from the group."),
            "group_closed" => T("The group was closed."),
            "key_copied" => T("This device's key was copied: another device uses it too."),
            "behind" => T("This device was away for too long."),
            "sync_off" => until is null ? T("Sync is off on this device.") : T("Sync is off on this device until %@.", until!),
            "away_off" => T("No device of the group is on this network."),
            "new_network" => T("The group's other computers cannot find this one on this network."),
            "clock_off" => T("The date or time is wrong on this device or on another one of the group."),
            "no_proof" => T("%@ is not a device of this group.", value),
            "not_met" => T("Days since this device last met its group: %@.", value),
            "host_silent" => device.Length == 0 ? T("The group's main device does not answer.") : T("The group's main device %@ does not answer.", device),
            "broken" => T("An error stopped the group on this device."),
            "key_lost" => T("This device's security chip does not have the key to its group."),
            "damaged" => T("The saved group of this device is damaged."),
            "disk_full" => T("This device's storage is full."),
            "alone" => T("Connected, but no other device of the group is online."),
            "muted" => until is null ? T("This device is muted: its copies do not reach the group.") : T("This device is muted until %@: its copies do not reach the group.", until!),
            "group_older" => T("An earlier version of CBB made this group."),
            "newer" => T("The group has records of a newer version."),
            "devices_offline" => T("Offline: %@.", names),
            "devices_sync_off" => T("Sync is off on: %@.", names),
            "devices_muted" => T("Muted: %@.", names),
            "update" => T("CBB %@ is available.", value),
            "nothing_here" => T("The group sends nothing to this device."),
            "server" => value.Length == 0 ? T("cbb.tools does not answer.") : T("The group's server %@ does not answer.", value),
            _ => r.Code,
        };
    }

    /// <summary>What to do about it; null when there is nothing to do.</summary>
    public static string? Advice(Why r) => r.Code switch
    {
        "not_in_group" or "removed" => T("Start a group or join one."),
        "group_closed" => T("Devices that were off learn it from this device. When they have all been on, leave the group here."),
        "key_copied" or "behind" => T("Leave the group here, and add this device again."),
        "sync_off" => T("Turn sync on."),
        "away_off" => T("Turn on the Internet switch."),
        "new_network" => T("If you trust this network, mark it as trusted."),
        "clock_off" => T("Set the date and time to automatic on both."),
        "no_proof" => T("Check the address."),
        "not_met" => T("Turn on another device of the group. If this device was removed, leave the group on it."),
        "host_silent" => T("Turn it on and bring it to this network."),
        "broken" => T("Restart this device. To see the cause, turn on Show error details."),
        "damaged" => T("Leave the group on this device, then join again."),
        "disk_full" => T("Free up some space, then restart this device."),
        "key_lost" => T("If its disk was in another computer, put it back there. Otherwise leave the group on this device, then join again."),
        "alone" => T("Turn on another device of the group."),
        "muted" => T("Unmute it from a trusted device of the group."),
        "group_older" => T("Leave the group on every device, then make a new one."),
        "newer" => T("Update CBB on this device."),
        "nothing_here" => T("Ask the group's owner to restore its rights."),
        "server" when r.Level == Api.V1.Why.Types.Level.Stop => T("Check that this device is online."),
        "server" => T("On the local network your devices still sync."),
        _ => null,
    };

    // MARK: The notices (NT)

    private static string Arg(Notice n, string name) => n.Args.GetValueOrDefault(name, "");

    /// <summary>A notice in a sentence.</summary>
    /// <param name="names">The devices' names by their IDs in hex.</param>
    public static string Notice(NoticesScreen.Types.Row row, IReadOnlyDictionary<string, string> names)
    {
        var (n, device) = (row.Notice, row.Device);
        switch (n.Kind)
        {
            // Of an action on a device whose card is closed now.
            case "action_refused" or "action_no_answer" or "cancel_refused":
                string code = Arg(n, "code");
                return Command(n.Kind == "cancel_refused" ? "stays" : code.StartsWith("command/", StringComparison.Ordinal) ? code["command/".Length..]
                    : n.Kind == "action_refused" ? "" : "late", device);
            case "refused":
                return Refused(n, names);
            default:
                return n.Kind switch
                {
                    "change_arriving" => T("A change of the group's main device is on its way."),
                    "asks_to_join" => T("%@ asks to join the group. Forwarded by %@.", device, Arg(n, "by")),
                    "device_left" => T("%@ left the group.", device),
                    "recovery_not_saved" => T("The group's recovery key is not saved yet: without it, losing this device means making the group again."),
                    "root_changed" => T("%@ is now the group's main device, in place of %@.", Arg(n, "name"), Arg(n, "from")),
                    "group_conflict" => T("There are two different states of this group, so somebody may have a copy of its owner key. Move the group with its recovery key: that makes a new one."),
                    "device_key_copied" => T("The key of %@ was copied: another device uses it too. CBB exchanges nothing with it. Remove it on the main device, then add it again.", device),
                    "admins_chip_key" => T("The owner key is in the security chip of this device, so you confirm each device yourself."),
                    _ => UsedKey(n) ?? n.Kind,
                };
        }
    }

    /// <summary>What becomes of the recovery key that moved the group here.</summary>
    private static string? UsedKey(Notice n)
    {
        switch (n.Kind)
        {
            case "last_recovery_key":
                return T("Keep the recovery key you used: no other phone or computer of the group has the new copy of the group yet.");
            case "former_recovery_key":
                string has = Arg(n, "name") is { Length: > 0 } name ? T("%@ has the new copy of the group.", name) + " " : "";
                return has + (Arg(n, "yubikey") is { Length: > 0 } card
                    ? T("The recovery key you used is not needed any more. It is still on the YubiKey %@.", card)
                    : T("The recovery key you used is not needed any more. Destroy its sheet."));
            default:
                return null;
        }
    }

    /// <summary>The command of another device that this computer refused, for a switch that its user can turn on here.</summary>
    public static string Refused(Notice n, IReadOnlyDictionary<string, string> names)
    {
        string by = names.GetValueOrDefault(Arg(n, "by"), Arg(n, "by"));
        return Arg(n, "why") switch
        {
            "paste_off" => T("%@ tried to paste here, and remote paste is off on this computer.", by),
            "enter_off" => T("%@ tried to paste with Enter or line breaks, which this computer does not take.", by),
            "console_off" => T("%@ tried to paste into a text console, and pasting into consoles is off on this computer.", by),
            "app_closed" => T("%s tried to paste here while the CBB app was closed. Keep it open to take pastes.", by),
            "action_off" => T("%@ asked for a quick action that is off here.", by),
            "action_key_in_file" => T("%@ asked for a quick action that runs here only for devices whose keys are in hardware.", by),
            _ => T("This computer refused a command from %@.", by),
        };
    }
}

/// <summary>An error of a part of the app that has its own words already.</summary>
public sealed class SaidError(string text, string cause) : Exception(text)
{
    public string Cause { get; } = cause;
}
