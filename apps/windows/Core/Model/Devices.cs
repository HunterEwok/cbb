// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Google.Protobuf;
using static Cbb.Texts.Words;

namespace Cbb.Model;

/// <summary>What a device is, for its icon and its type.</summary>
public enum DeviceForm
{
    Laptop, Desktop, Phone, Tablet, Tv, Board, Server, Router, Console, Watch, Retro, Other,
}

/// <summary>A mark of a device: this one, the main one, an admin.</summary>
public enum DeviceMark
{
    Self, Root, Admin,
}

/// <summary>What the window reads of a device of the group.</summary>
public static class Devices
{
    public static string Hex(this ByteString bytes) => Convert.ToHexStringLower(bytes.Span);

    public static ByteString Bytes(string hex) => hex.Length % 2 == 0 && hex.All(char.IsAsciiHexDigit) ? ByteString.CopyFrom(Convert.FromHexString(hex)) : ByteString.Empty;

    /// <summary>Its ID in hex, by which the window names it.</summary>
    public static string Key(this Device d) => d.Id.Hex();

    /// <summary>The name that the group shows it by.</summary>
    public static string Shown(this Device d) => d.DisplayName.Length > 0 ? d.DisplayName : d.Name.Length > 0 ? d.Name : d.Key();

    public static string Shown(this DeviceRef d) => d.Name.Length > 0 ? d.Name : d.Id.Hex();

    /// <summary>Whether it is there now. The device that the app runs on always is.</summary>
    public static bool IsOnline(this Device d) => d.Self || d.Online;

    public static bool May(this Device d, string action) => d.Actions.Contains(action);

    /// <summary>
    /// Its form as its hello says, or else as the group's list and its system
    /// tell: a Mac is taken for a laptop, another computer for a desktop.
    /// </summary>
    public static DeviceForm FormOf(this Device d) =>
        Enum.GetValues<DeviceForm>().Cast<DeviceForm?>().FirstOrDefault(f => f.ToString()!.Equals(d.Form, StringComparison.OrdinalIgnoreCase))
        ?? (d.Kind, d.Os) switch
        {
            (DeviceKind.Phone, _) => DeviceForm.Phone,
            (DeviceKind.Watch, _) => DeviceForm.Watch,
            (_, "none") or (DeviceKind.Small, _) => DeviceForm.Board,
            (_, "macos") => DeviceForm.Laptop,
            (_, "ios" or "android" or "aurora" or "sailfish" or "harmonyos") => DeviceForm.Phone,
            _ => DeviceForm.Desktop,
        };

    public static string Title(this DeviceForm form) => form switch
    {
        DeviceForm.Laptop => T("Laptop"),
        DeviceForm.Desktop => T("Computer"),
        DeviceForm.Phone => T("Phone"),
        DeviceForm.Tablet => T("Tablet"),
        DeviceForm.Tv => T("TV"),
        DeviceForm.Board => T("Board"),
        DeviceForm.Server => T("Server"),
        DeviceForm.Router => T("Router"),
        DeviceForm.Console => T("Game console"),
        DeviceForm.Watch => T("Watch"),
        DeviceForm.Retro => T("Retro computer"),
        _ => T("Device"),
    };

    /// <summary>The name of its operating system, the same in every language; empty for an unknown one.</summary>
    public static string System(this Device d) => d.Os switch
    {
        "linux" => "Linux",
        "windows" => "Windows",
        "macos" => "macOS",
        "ios" => "iOS",
        "android" => "Android",
        "aurora" => "Aurora OS",
        "sailfish" => "Sailfish OS",
        "harmonyos" => "HarmonyOS",
        "watchos" => "watchOS",
        "wearos" => "Wear OS",
        _ => "",
    };

    /// <summary>
    /// Its system with the version that its hello gives; Linux names its
    /// distribution, which says more than "Linux".
    /// </summary>
    public static string SystemWithVersion(this Device d) =>
        d.System() is not { Length: > 0 } system || d.Os == "linux" && d.OsVersion.Length > 0 ? d.OsVersion : $"{system} {d.OsVersion}".TrimEnd();

    public static string Role(this Device d) => d.Root ? T("Main device") : d.Admin ? T("Admin") : T("Member");

    /// <summary>Where its keys are, as the device said when it joined.</summary>
    public static string Keys(KeyLevel key) => key switch
    {
        KeyLevel.KeyFiles => T("Keys in a file"),
        KeyLevel.KeyHardware => T("Keys in hardware"),
        KeyLevel.KeyProven => T("Keys in proven hardware"),
        _ => T("Key location unknown"),
    };

    /// <summary>What a device that wants to join says of itself.</summary>
    public static string Says(DeviceKind kind, KeyLevel key) => T("The device says: %@ · %@", kind switch
    {
        DeviceKind.Computer => T("Computer"),
        DeviceKind.Phone => T("Phone"),
        DeviceKind.Watch => T("Watch"),
        DeviceKind.Small => T("Board"),
        _ => T("Kind unknown"),
    }, key == KeyLevel.KeyProven ? T("Key location unknown") : Keys(key));

    public static IEnumerable<DeviceMark> Marks(this Device d)
    {
        if (d.Self)
        {
            yield return DeviceMark.Self;
        }
        if (d.Root)
        {
            yield return DeviceMark.Root;
        }
        else if (d.Admin)
        {
            yield return DeviceMark.Admin;
        }
    }

    public static string Title(this DeviceMark mark) => mark switch
    {
        DeviceMark.Self => T("This device"),
        DeviceMark.Root => T("Main device"),
        _ => T("Admin"),
    };

    /// <summary>When it was there last: the time today, the day before.</summary>
    public static string Seen(ulong ms, DateTimeOffset? now = null)
    {
        var at = Moment(ms);
        return at.Date == (now ?? DateTimeOffset.Now).ToLocalTime().Date ? Clock(at) : Date(at);
    }

    /// <summary>The server as a person names it: the project's own by its site.</summary>
    public static string Title(this Endpoint? server) => server is null or { Project: true } or { Endpoint_.Length: 0 } ? "cbb.tools" : server.Endpoint_;
}

/// <summary>How long a mute or a pause of the sync lasts.</summary>
public enum MuteTime
{
    Hour, Eight, Tomorrow, Ever,
}

public static class MuteTimes
{
    public static string Title(this MuteTime time) => time switch
    {
        MuteTime.Hour => T("For an hour"),
        MuteTime.Eight => T("For 8 hours"),
        MuteTime.Tomorrow => T("Until tomorrow"),
        _ => T("Until I turn it back on"),
    };

    /// <summary>Milliseconds from now, 0 for until turned back on. Tomorrow begins at 8 in the morning.</summary>
    public static ulong Ms(this MuteTime time, DateTime? now = null)
    {
        var at = now ?? DateTime.Now;
        return time switch
        {
            MuteTime.Hour => 3_600_000,
            MuteTime.Eight => 28_800_000,
            MuteTime.Tomorrow => (ulong)Math.Max(60_000, (at.Date.AddDays(1).AddHours(8) - at).TotalMilliseconds),
            _ => 0,
        };
    }
}

/// <summary>How the exchange of this device stands, in the one symbol of the window.</summary>
public enum Connection
{
    /// <summary>Everything is on, and nothing stops the exchange.</summary>
    Good,

    /// <summary>The internet is off: only the local network.</summary>
    Local,

    /// <summary>CBB is off on this device.</summary>
    Off,

    /// <summary>Something stops the exchange or a part of it; the reasons say what.</summary>
    Trouble,
}

public static class Connections
{
    /// <summary>The mark of HM; a screen that is not there yet says nothing.</summary>
    public static Connection Of(Screen? home) => home?.Home?.Mark switch
    {
        HomeScreen.Types.Mark.Local => Connection.Local,
        HomeScreen.Types.Mark.Off => Connection.Off,
        HomeScreen.Types.Mark.Trouble => Connection.Trouble,
        _ => Connection.Good,
    };

    /// <summary>Whether the reasons have something to say about it.</summary>
    public static bool Explained(this Connection c) => c is Connection.Off or Connection.Trouble;

    public static string Title(this Connection c) => c switch
    {
        Connection.Good => T("Connected"),
        Connection.Local => T("Local network only"),
        Connection.Off => T("CBB is off"),
        _ => T("Connection problem"),
    };
}
