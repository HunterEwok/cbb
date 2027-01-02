// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text;

namespace Cbb.Model;

/// <summary>The names of files in a copy, which every system must take (docs/protocol.md, section 1).</summary>
public static class FileNames
{
    /// <summary>The most bytes of a path, and of a name.</summary>
    public const int MaxPath = 16 << 10;
    public const int MaxName = 765;

    private const string Separators = "/\\:*?\"<>|";
    private static readonly string[] Reserved = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];

    private static int Bytes(string s) => Encoding.UTF8.GetByteCount(s);

    private static bool Bad(Rune r) => r.Value < 0x20 || r.Value is >= 0x7f and <= 0x9f || (r.IsAscii && Separators.Contains((char)r.Value));

    /// <summary>Whether the path is names joined by "/" that every system takes, as a receiver writes them too.</summary>
    public static bool PathFits(string path) =>
        path.Length > 0 && Bytes(path) <= MaxPath && Bytes(string.Join('/', path.Split('/').Select(Saved))) <= MaxPath
        && path.Split('/').All(Fits);

    /// <summary>Whether every system takes the name.</summary>
    public static bool Fits(string name) =>
        name.Length > 0 && Bytes(name) <= MaxName && Bytes(Saved(name)) <= MaxName && name is not ("." or "..")
        && !name.EnumerateRunes().Any(Bad) && !name.EndsWith('.') && !name.EndsWith(' ') && !(Device(name) && Plain(name));

    /// <summary>A device name that Windows reserves in its plain form, which no copy may hold.</summary>
    private static bool Plain(string name)
    {
        string head = Base(name).ToUpperInvariant();
        return head is "CON" or "PRN" or "AUX" or "NUL"
            || (head.Length == 4 && (head.StartsWith("COM", StringComparison.Ordinal) || head.StartsWith("LPT", StringComparison.Ordinal)) && head[3] is >= '1' and <= '9');
    }

    /// <summary>
    /// Whether the name is a device of Windows: what stands before its first
    /// dot, without the spaces at the end.
    /// </summary>
    public static bool Device(string name)
    {
        string head = Base(name).TrimEnd(' ').ToUpperInvariant();
        return Reserved.Contains(head)
            || (head.Length == 4 && (head.StartsWith("COM", StringComparison.Ordinal) || head.StartsWith("LPT", StringComparison.Ordinal))
                && head[3] is (>= '0' and <= '9') or '\u00b9' or '\u00b2' or '\u00b3');
    }

    private static string Base(string name) => name.IndexOf('.') is var dot and >= 0 ? name[..dot] : name;

    /// <summary>The name under which a receiver writes it: a device of Windows gets "_" after its base.</summary>
    public static string Saved(string name) => Device(name) ? Base(name) + "_" + name[Base(name).Length..] : name;

    /// <summary>A name that every system takes, made of one that a system gave.</summary>
    public static string Clean(string given)
    {
        var runes = given.EnumerateRunes().Select(r => Bad(r) ? new Rune('_') : r).ToList();
        while (true)
        {
            string name = string.Concat(runes);
            if (name is "" or "." or "..")
            {
                return "_";
            }
            string fixedName = Saved(name);
            if (fixedName.EndsWith('.') || fixedName.EndsWith(' '))
            {
                fixedName += "_";
            }
            if (Bytes(fixedName) <= MaxName)
            {
                return fixedName;
            }
            runes.RemoveAt(runes.Count - 1);
        }
    }

    /// <summary>A clean name beside the ones taken before it, in any case: " (2)" and so on goes before its extension.</summary>
    public static string Free(string given, ISet<string> taken)
    {
        string clean = Clean(given);
        string name = clean;
        for (int n = 2; !taken.Add(name.ToLowerInvariant()); n++)
        {
            int dot = clean.LastIndexOf('.');
            dot = dot > 0 ? dot : clean.Length;
            name = Clean($"{clean[..dot]} ({n}){clean[dot..]}");
        }
        return name;
    }
}
