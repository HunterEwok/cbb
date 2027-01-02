// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.ComponentModel;
using System.Diagnostics;
using Cbb.Model;
using static Cbb.Texts.Words;

namespace Cbb.Local;

/// <summary>
/// What only the administrator allows the service, which the installer keeps
/// in the local network: <c>cbb allow</c> says what is missing, and does it.
/// </summary>
/// <param name="What">The word of <c>cbb allow</c>.</param>
/// <param name="Text">The invitation or the link, which names the server. It may be a secret.</param>
public sealed record Allowance(string What, string Text = "")
{
    /// <summary>This device came into a group, where the service turned everything on.</summary>
    public static Allowance Joined { get; } = new("joined");

    /// <summary>Sync over the internet is on, or the group has another server.</summary>
    public static Allowance Internet { get; } = new("internet");

    /// <summary>Before this device joins by an invitation, over the server that it names.</summary>
    public static Allowance Invitation(string text) => new("invitation", text);

    /// <summary>Before the group goes to the server of the link, which the service tries first.</summary>
    public static Allowance Server(string link) => new("server", link);

    /// <summary>
    /// Asks <c>cbb</c>, as the person, what the system does not allow yet: the
    /// arguments that the administrator runs it with, none where nothing is missing.
    /// </summary>
    public async Task<string[]> Misses(string cbb, bool details, string language)
    {
        var start = new ProcessStartInfo(cbb, ["allow", "-ask", What])
        {
            UseShellExecute = false, CreateNoWindow = true,
            RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true,
        };
        start.Environment["CBB_LANG"] = language;
        if (details)
        {
            start.Environment["CBB_DEBUG"] = "1";
        }
        try
        {
            using var run = Process.Start(start) ?? throw new InvalidOperationException("no process");
            var (said, broke) = (run.StandardOutput.ReadToEndAsync(), run.StandardError.ReadToEndAsync());
            await Write(run.StandardInput).ConfigureAwait(false);
            await run.WaitForExitAsync().ConfigureAwait(false);
            Elevation.Check(run.ExitCode, await broke.ConfigureAwait(false));
            string[] words = (await said.ConfigureAwait(false)).Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries);
            return words.Length == 0 ? [] : ["allow", .. words];
        }
        catch (Exception e) when (e is Win32Exception or InvalidOperationException or IOException)
        {
            throw new SaidError(T("The service answered something unexpected."), $"cbb allow -ask {What}: {e.Message}");
        }
    }

    /// <summary>On standard input nobody else reads the secret. A cbb that ended before it read says why itself.</summary>
    private async Task Write(StreamWriter input)
    {
        try
        {
            await input.WriteAsync(Text).ConfigureAwait(false);
            input.Close();
        }
        catch (IOException)
        {
        }
    }
}
