// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text;
using Cbb.Engines;
using Cbb.Model;
using static Cbb.Texts.Words;

namespace Cbb.Local;

/// <summary>
/// A run of <c>cbb</c> as the administrator. Windows asks the person and
/// starts its PowerShell, which calls the installed <c>cbb</c> and leaves
/// what it printed in a file, since an elevated program has no output that
/// this one could read.
/// </summary>
public static class Elevation
{
    /// <summary>What the person closed, of cbb's exit codes.</summary>
    public const int Cancelled = 75;

    /// <summary>The script: every argument is a literal, so that no name can run anything.</summary>
    public static string Script(string cbb, IEnumerable<string> args, bool details, string language, string output)
    {
        var b = new StringBuilder();
        if (details)
        {
            b.Append("$env:CBB_DEBUG = '1'\n");
        }
        b.Append("$env:CBB_LANG = ").Append(Quote(language)).Append("\n& ").Append(Quote(cbb));
        foreach (string arg in args)
        {
            b.Append(' ').Append(Quote(arg));
        }
        return b.Append(" *> ").Append(Quote(output)).Append("\nexit $LASTEXITCODE\n").ToString();
    }

    /// <summary>PowerShell ends a literal at any of its single quotes, the typographic ones too, and takes each doubled as one.</summary>
    public static string Quote(string s)
    {
        foreach (string q in (string[])["'", "\u2018", "\u2019", "\u201a", "\u201b"])
        {
            s = s.Replace(q, q + q, StringComparison.Ordinal);
        }
        return "'" + s + "'";
    }

    /// <summary>The arguments of PowerShell for the script, in the form that needs no quoting.</summary>
    public static string Arguments(string script) =>
        "-NoProfile -NonInteractive -WindowStyle Hidden -EncodedCommand " + Convert.ToBase64String(Encoding.Unicode.GetBytes(script));

    /// <summary>Throws what the exit code says; the person reads the last line that cbb printed, the log has all of them.</summary>
    public static void Check(int code, string printed)
    {
        if (code == 0)
        {
            return;
        }
        if (code == Cancelled)
        {
            throw new CancelledByPerson();
        }
        string[] lines = printed.ReplaceLineEndings("\n").Split('\n', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries);
        // With the details on they follow cbb's own line.
        string? said = lines.LastOrDefault(l => l.StartsWith("cbb: ", StringComparison.Ordinal))?["cbb: ".Length..] ?? lines.LastOrDefault();
        throw new SaidError(said ?? T("The service answered something unexpected."), $"cbb exited with {code}\n{string.Join('\n', lines)}");
    }
}
