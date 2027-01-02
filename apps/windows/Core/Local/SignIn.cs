// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

namespace Cbb.Local;

/// <summary>
/// Whether the app opens with each sign-in. The installer starts it for
/// every user of the computer, and each turns that off and on for themselves
/// as the Task Manager does: by a value of 12 bytes, the first of them even
/// for on.
/// </summary>
public static class SignIn
{
    /// <summary>The value that the installer makes and the person's own one under StartupApproved.</summary>
    public const string Name = "cbb tray";

    public const string Key = @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

    /// <summary>A person who never chose has no value.</summary>
    public static bool IsOn(byte[]? value) => value is not { Length: > 0 } || (value[0] & 1) == 0;

    public static byte[] Value(bool on) => [(byte)(on ? 2 : 3), .. new byte[11]];
}

/// <summary>What the app was started with.</summary>
/// <param name="Quiet">With the sign-in: no window opens.</param>
/// <param name="Links">cbb:// links to open.</param>
public sealed record Start(bool Quiet, IReadOnlyList<string> Links)
{
    public const string QuietArgument = "--quiet";

    public static Start Of(IEnumerable<string> args)
    {
        string[] all = [.. args.Select(a => a.Trim().Trim('"'))];
        return new(all.Contains(QuietArgument), [.. all.Where(a => a.StartsWith("cbb://", StringComparison.OrdinalIgnoreCase))]);
    }
}
