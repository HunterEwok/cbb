// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

namespace Cbb.Model;

/// <summary>
/// The recovery key typed as the sheet shows it (docs/scenario.md, MV1): four
/// rows of four groups of four characters. A full group moves the typing to
/// the next, letters become capitals, and a key pasted as one text spreads
/// over all the groups. The core reads the text; the grid only lays it out.
/// </summary>
public sealed class RecoveryGrid
{
    public const int Rows = 4, GroupsPerRow = 4, GroupLength = 4, Groups = Rows * GroupsPerRow;

    private readonly string[] _cells = [.. Enumerable.Repeat("", Groups)];

    /// <summary>The groups, row by row.</summary>
    public IReadOnlyList<string> Cells => _cells;

    /// <summary>Capitals, and nothing between the characters.</summary>
    public static string Clean(string text) => string.Concat(text.Where(char.IsAsciiLetterOrDigit)).ToUpperInvariant();

    /// <summary>Takes what the person typed or pasted into a group, and gives the group where the typing goes on.</summary>
    public int Take(string text, int at)
    {
        string clean = Clean(text);
        if (clean.Length <= GroupLength)
        {
            _cells[at] = clean;
            return clean.Length == GroupLength && at + 1 < Groups ? at + 1 : at;
        }
        // The whole of a pasted key begins at the first group, what is left of
        // one at this.
        int i = clean.Length >= Groups * GroupLength ? 0 : at;
        for (; i < Groups && clean.Length > 0; i++)
        {
            int n = Math.Min(GroupLength, clean.Length);
            (_cells[i], clean) = (clean[..n], clean[n..]);
        }
        return Math.Min(i, Groups - 1);
    }

    public bool IsEmpty => _cells.All(c => c.Length == 0);

    public void Clear() => Array.Fill(_cells, "");

    /// <summary>The text as on the sheet: a row on a line of its own.</summary>
    public string Text => string.Join("\n", _cells.Chunk(GroupsPerRow).Select(row => string.Join(" ", row)));
}

/// <summary>
/// The code that the camera read last. It counts again only once it was out
/// of sight for two seconds, so that one of no use is not sent again and
/// again.
/// </summary>
public sealed class SeenCode
{
    private string _code = "";
    private DateTime _last = DateTime.MinValue;

    /// <summary>Whether the text is another code, or one that came back.</summary>
    public bool Takes(string text, DateTime? now = null)
    {
        var at = now ?? DateTime.UtcNow;
        bool takes = text.Trim() != _code || at - _last > TimeSpan.FromSeconds(2);
        (_code, _last) = (text.Trim(), at);
        return takes;
    }

    /// <summary>The camera opens again, maybe on the same code.</summary>
    public void Again(DateTime? now = null) => _last = now ?? DateTime.UtcNow;

    public void Forget() => (_code, _last) = ("", DateTime.MinValue);
}
