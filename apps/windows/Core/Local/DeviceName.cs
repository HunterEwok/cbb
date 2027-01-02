// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Globalization;
using System.Text;

namespace Cbb.Local;

public static class DeviceName
{
    /// <summary>A name that the records of a group take: 1 to 64 bytes without control characters.</summary>
    public static string Of(string name)
    {
        var output = new StringBuilder();
        int bytes = 0;
        foreach (var rune in name.Trim().EnumerateRunes())
        {
            if (Rune.GetUnicodeCategory(rune) == UnicodeCategory.Control)
            {
                continue;
            }
            bytes += rune.Utf8SequenceLength;
            if (bytes > 64)
            {
                break;
            }
            output.Append(rune.ToString());
        }
        return output.Length > 0 ? output.ToString() : "Windows";
    }
}
