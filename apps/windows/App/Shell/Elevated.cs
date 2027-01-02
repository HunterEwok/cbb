// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.ComponentModel;
using System.Diagnostics;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Texts;
using static Cbb.Texts.Words;

namespace Cbb.Shell;

/// <summary>Runs the installed <c>cbb</c> as the administrator (Elevation).</summary>
internal static class Elevated
{
    /// <summary>The person closed the question of Windows.</summary>
    private const int Closed = 1223;

    public static async Task Run(bool details, params string[] args)
    {
        string output = Path.Combine(Path.GetTempPath(), $"cbb-{Guid.NewGuid():N}.txt");
        // It is there before, so that it is the user's and not the administrator's.
        await File.WriteAllBytesAsync(output, []).ConfigureAwait(false);
        try
        {
            int code = await Start(Elevation.Arguments(Elevation.Script(Folders.Cbb, args, details, Words.Language, output))).ConfigureAwait(false);
            Elevation.Check(code, await File.ReadAllTextAsync(output).ConfigureAwait(false));
        }
        finally
        {
            File.Delete(output);
        }
    }

    private static async Task<int> Start(string arguments)
    {
        try
        {
            using var shell = Process.Start(new ProcessStartInfo(Folders.PowerShell, arguments)
            {
                UseShellExecute = true, Verb = "runas", WindowStyle = ProcessWindowStyle.Hidden, WorkingDirectory = Path.GetDirectoryName(Folders.PowerShell),
            }) ?? throw new SaidError(T("Windows did not start cbb as the administrator."), "no process");
            await shell.WaitForExitAsync().ConfigureAwait(false);
            return shell.ExitCode;
        }
        catch (Win32Exception e) when (e.NativeErrorCode == Closed)
        {
            throw new CancelledByPerson();
        }
        catch (Win32Exception e)
        {
            throw new SaidError(T("Windows did not start cbb as the administrator."), $"{e.NativeErrorCode}: {e.Message}");
        }
    }
}
