// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of the screens and their buttons, by the rows of docs/scenario.md.
// Written by go run ./tools/screens from screens/names.json; do not edit.

namespace Cbb.Screens;

/// <summary>Move the group to this device.</summary>
public static class MV
{
    public const string Screen = "MV";

    /// <summary>Try again when nothing began.</summary>
    public const string Retry = "MV0.retry";

    /// <summary>The keys of the group may lie in a file.</summary>
    public const string KeysInFile = "MV0.file";

    /// <summary>The recovery key, scanned or typed.</summary>
    public const string KeySheet = "MV1.sheet";

    /// <summary>The recovery key on a YubiKey.</summary>
    public const string KeyCard = "MV1.card";

    /// <summary>A device stays or is removed.</summary>
    public const string Device = "MV4";

    /// <summary>On with these devices.</summary>
    public const string DevicesNext = "MV5";

    /// <summary>The new key is on a sheet.</summary>
    public const string NewKeySaved = "MV6.saved";

    /// <summary>The new key goes to a YubiKey.</summary>
    public const string NewKeyCard = "MV6.card";

    /// <summary>On without the new key.</summary>
    public const string NewKeySkip = "MV6.skip";

    /// <summary>The move after the devices were shown again.</summary>
    public const string MoveAgain = "MV6.again";

    /// <summary>Leave, with nothing changed.</summary>
    public const string Cancel = "MV7";

    /// <summary>The key that an earlier move made, scanned or typed.</summary>
    public const string EarlierSheet = "MV10.sheet";

    /// <summary>The key that an earlier move made, on a YubiKey.</summary>
    public const string EarlierCard = "MV10.card";
}

/// <summary>Create a group.</summary>
public static class CR
{
    public const string Screen = "CR";

    /// <summary>Make the keys of the group.</summary>
    public const string Create = "CR1";

    /// <summary>The keys of the group may lie in a file.</summary>
    public const string KeysInFile = "CR1.file";

    /// <summary>Leave, without a group.</summary>
    public const string Cancel = "CR1.cancel";

    /// <summary>The recovery key goes to a YubiKey.</summary>
    public const string KeyCard = "CR3";

    /// <summary>The recovery key is on a sheet.</summary>
    public const string KeySaved = "CR4";

    /// <summary>On without the recovery key.</summary>
    public const string KeySkip = "CR5";
}

/// <summary>Leave the group.</summary>
public static class LV
{
    public const string Screen = "LV";

    /// <summary>Leave the group.</summary>
    public const string Leave = "LV1";

    /// <summary>Close the group for every device.</summary>
    public const string Close = "LV2";

    /// <summary>Leave the group to the others, without closing it.</summary>
    public const string LeaveOpen = "LV7";
}

/// <summary>Join a group.</summary>
public static class JN
{
    public const string Screen = "JN";

    /// <summary>Show this device's own code.</summary>
    public const string OwnCode = "JN4";

    /// <summary>Read the code of the main device with the camera.</summary>
    public const string Scan = "JN6.scan";

    /// <summary>The code of the main device, scanned or typed.</summary>
    public const string Code = "JN6.code";

    /// <summary>Show other digits.</summary>
    public const string NewDigits = "JN8";

    /// <summary>Try again.</summary>
    public const string Again = "JN10";
}

/// <summary>Join by an invitation.</summary>
public static class JI
{
    public const string Screen = "JI";

    /// <summary>Read the invitation with the camera.</summary>
    public const string Scan = "JI1.scan";

    /// <summary>The invitation, scanned, pasted or from a file.</summary>
    public const string Code = "JI1.code";

    /// <summary>Do not join.</summary>
    public const string Decline = "JI4";

    /// <summary>Join by the invitation.</summary>
    public const string Join = "JI5";

    /// <summary>Try again.</summary>
    public const string Again = "JI7";
}

/// <summary>Add a device.</summary>
public static class AD
{
    public const string Screen = "AD";

    /// <summary>Read the code of the new device with the camera.</summary>
    public const string Scan = "AD1";

    /// <summary>The code or the digits of the new device.</summary>
    public const string Code = "AD2";

    /// <summary>Let the device in.</summary>
    public const string Add = "AD3";

    /// <summary>Do not let it in.</summary>
    public const string Refuse = "AD4";

    /// <summary>Show this device's own code.</summary>
    public const string OwnCode = "AD5";

    /// <summary>Open again.</summary>
    public const string Again = "AD8";

    /// <summary>The network this computer is on is the group's.</summary>
    public const string Trust = "AD12";

    /// <summary>Send the code to the main device.</summary>
    public const string Send = "AD13";
}

/// <summary>Send an invitation.</summary>
public static class IN
{
    public const string Screen = "IN";

    /// <summary>Let the device in.</summary>
    public const string Accept = "IN5";

    /// <summary>Do not let it in, which ends the invitation.</summary>
    public const string Decline = "IN6.decline";

    /// <summary>Make a new invitation.</summary>
    public const string Again = "IN6.again";
}

/// <summary>Files that came, and files on their way.</summary>
public static class FL
{
    public const string Screen = "FL";

    /// <summary>Open the files that came.</summary>
    public const string Open = "FL1";

    /// <summary>Save to Files: the files are in the folder that the person chose.</summary>
    public const string Saved = "FL2";

    /// <summary>Save to Photos: the images and videos are there.</summary>
    public const string Photos = "FL3";

    /// <summary>Hand the files to another app.</summary>
    public const string Share = "FL4";

    /// <summary>Delete the files.</summary>
    public const string Delete = "FL5";

    /// <summary>Close the files; they go on waiting.</summary>
    public const string Close = "FL6";

    /// <summary>Send again what did not go.</summary>
    public const string SendAgain = "FL9.again";

    /// <summary>Do not send it.</summary>
    public const string Drop = "FL9.drop";

    /// <summary>Send the files chosen for a device.</summary>
    public const string Send = "FL10";
}

/// <summary>Choose the device for files that another app shared.</summary>
public static class SF
{
    public const string Screen = "SF";

    /// <summary>The files go to this device.</summary>
    public const string Device = "SF2";
}

/// <summary>The card of a device.</summary>
public static class DC
{
    public const string Screen = "DC";

    /// <summary>The device gets a new name.</summary>
    public const string Rename = "DC1";

    /// <summary>Its copies reach no device of the group.</summary>
    public const string Mute = "DC2";

    /// <summary>Its copies reach the group again.</summary>
    public const string Unmute = "DC3";

    /// <summary>Paste on the device: open PS.</summary>
    public const string Paste = "DC4";

    /// <summary>Run a quick action there.</summary>
    public const string Action = "DC5";

    /// <summary>Turn every quick action off there.</summary>
    public const string ActionsOff = "DC5.off";

    /// <summary>Make it an admin.</summary>
    public const string MakeAdmin = "DC6";

    /// <summary>Remove admin rights.</summary>
    public const string TakeAdmin = "DC7";

    /// <summary>Send files to it: the files go with FL10.</summary>
    public const string SendFiles = "DC8";

    /// <summary>Remove it from the group.</summary>
    public const string Remove = "DC12";

    /// <summary>Cancel what waits for the device.</summary>
    public const string Cancel = "DC15";

    /// <summary>Ask this person again about what the admin brings.</summary>
    public const string AskAgain = "DC22";
}

/// <summary>Paste on a device.</summary>
public static class PS
{
    public const string Screen = "PS";

    /// <summary>The text goes there.</summary>
    public const string Paste = "PS1";

    /// <summary>The files go there.</summary>
    public const string Files = "PS3";
}

/// <summary>The copies of the group.</summary>
public static class GC
{
    public const string Screen = "GC";

    /// <summary>The device keeps a copy.</summary>
    public const string Keep = "GC1";

    /// <summary>The device erases its copy.</summary>
    public const string Drop = "GC2";
}

/// <summary>Notices of the group.</summary>
public static class NT
{
    public const string Screen = "NT";

    /// <summary>The change of the main device was not the person's: the app says what it means and opens LV.</summary>
    public const string NotMe = "NT2";

    /// <summary>Close the notice.</summary>
    public const string Close = "NT9";

    /// <summary>Answer for the new device: open AD.</summary>
    public const string Answer = "NT10";

    /// <summary>Erase the former recovery key from the YubiKey.</summary>
    public const string Erase = "NT12.erase";

    /// <summary>The former recovery key is destroyed, or its YubiKey is gone.</summary>
    public const string Gone = "NT12.gone";

    /// <summary>Move the group here: open MV.</summary>
    public const string Move = "NT13";

    /// <summary>Open DC of the device.</summary>
    public const string Device = "NT14";
}

/// <summary>Home.</summary>
public static class HM
{
    public const string Screen = "HM";

    /// <summary>Turn CBB off on this device.</summary>
    public const string Off = "HM5";

    /// <summary>Turn CBB on.</summary>
    public const string On = "HM7";

    /// <summary>Sync over the internet, for the first time.</summary>
    public const string Agree = "HM8.yes";

    /// <summary>Do not sync over the internet.</summary>
    public const string Decline = "HM8.no";

    /// <summary>Turn sync over the internet on.</summary>
    public const string InternetOn = "HM9.on";

    /// <summary>Turn it off.</summary>
    public const string InternetOff = "HM9.off";

    /// <summary>Mute a device from its tile, or unmute it.</summary>
    public const string Mute = "HM11";
}

/// <summary>Why it does not sync.</summary>
public static class WH
{
    public const string Screen = "WH";

    /// <summary>Turn CBB on.</summary>
    public const string On = "WH1";

    /// <summary>Turn sync over the internet on.</summary>
    public const string InternetOn = "WH2";

    /// <summary>Open SV.</summary>
    public const string Server = "WH3";

    /// <summary>The network this computer is on is the group's.</summary>
    public const string Trust = "WH4";

    /// <summary>Bring the group back: open MV.</summary>
    public const string Restore = "WH6";

    /// <summary>Update CBB.</summary>
    public const string Update = "WH7";

    /// <summary>Leave the group: open LV.</summary>
    public const string Leave = "WH12";
}

/// <summary>The server of the group.</summary>
public static class SV
{
    public const string Screen = "SV";

    /// <summary>The link of another server, scanned or pasted.</summary>
    public const string Link = "SV2";

    /// <summary>Back to the project's own server.</summary>
    public const string Project = "SV3";

    /// <summary>The group goes to that server.</summary>
    public const string Change = "SV4";

    /// <summary>The server stays.</summary>
    public const string Stay = "SV5";
}
