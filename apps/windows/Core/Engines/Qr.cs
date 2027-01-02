// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text;
using System.Text.Json.Nodes;

namespace Cbb.Engines;

/// <summary>QR codes: the core draws and reads them, so that every app has the same.</summary>
public static unsafe class Qr
{
    /// <summary>The code of the text, a string of '1' (dark) and '0' a row; none for a text that does not fit.</summary>
    public static IReadOnlyList<string> Make(string text)
    {
        byte[] bytes = Encoding.UTF8.GetBytes(text);
        fixed (byte* p = bytes)
        {
            byte* answer = Native.cbb_qr_make(p, (nuint)bytes.Length, out nuint length);
            return Strings(Native.Taken(answer, length), "modules");
        }
    }

    /// <summary>The texts of the codes in a grey picture: rows of <paramref name="width"/> bytes, <paramref name="stride"/> apart.</summary>
    public static IReadOnlyList<string> Read(ReadOnlySpan<byte> gray, int width, int height, int stride)
    {
        if (width <= 0 || height <= 0 || stride < width || gray.Length < ((long)stride * (height - 1)) + width)
        {
            return [];
        }
        fixed (byte* p = gray)
        {
            byte* answer = Native.cbb_qr_read(p, (nuint)width, (nuint)height, (nuint)stride, out nuint length);
            return Strings(Native.Taken(answer, length), "texts");
        }
    }

    private static List<string> Strings(byte[] json, string name)
    {
        var answer = json.Length == 0 ? null : JsonNode.Parse(json);
        return (answer?["ok"] ?? answer)?[name] is JsonArray a ? [.. a.Select(n => n!.GetValue<string>())] : [];
    }
}
