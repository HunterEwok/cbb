// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Collections.ObjectModel;
using System.Globalization;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace Cbb.Texts;

/// <summary>
/// The app's words in the person's language. The English text is the key, as
/// in the Mac app; <c>tools/strings</c> writes the other languages into
/// <c>Texts/</c> from <c>apps/l10n</c>.
/// </summary>
public static partial class Words
{
    /// <summary>The languages of the app, each by its own name.</summary>
    public static readonly ReadOnlyCollection<(string Code, string Name)> Languages = new([
        ("en", "English"), ("zh", "\u4e2d\u6587"), ("es", "Espa\u00f1ol"), ("ru", "\u0420\u0443\u0441\u0441\u043a\u0438\u0439"),
        ("ar", "\u0627\u0644\u0639\u0631\u0628\u064a\u0629"), ("sw", "Kiswahili"), ("he", "\u05e2\u05d1\u05e8\u05d9\u05ea"),
        ("hi", "\u0939\u093f\u0928\u094d\u0926\u0940"),
    ]);

    private static Dictionary<string, string> s_texts = [];

    public static string Language { get; private set; } = "en";

    /// <summary>The dates, times and numbers, in the language of the words.</summary>
    public static CultureInfo Culture { get; private set; } = CultureInfo.GetCultureInfo("en");

    public static bool RightToLeft => Language is "ar" or "he";

    /// <summary>The first of the wishes that the app speaks, English without one.</summary>
    /// <param name="wishes">Codes and locales: the person's choice, <c>CBB_LANG</c>, the system's.</param>
    public static string Choose(params IEnumerable<string?> wishes)
    {
        foreach (string? wish in wishes)
        {
            string code = (wish ?? "").Split('-', '_', '.')[0].ToLowerInvariant();
            // The code of Hebrew before 1989, which some systems still give.
            code = code == "iw" ? "he" : code;
            if (Languages.Any(l => l.Code == code))
            {
                return code;
            }
        }
        return "en";
    }

    public static void Use(string language)
    {
        Language = language;
        // The person's own formats, where the system speaks the same language.
        Culture = CultureInfo.CurrentCulture.TwoLetterISOLanguageName == language ? CultureInfo.CurrentCulture : CultureInfo.GetCultureInfo(language);
        s_texts = language == "en" ? [] : Of(language);
    }

    /// <summary>The texts of a language, by the English.</summary>
    public static Dictionary<string, string> Of(string language)
    {
        using var file = typeof(Words).Assembly.GetManifestResourceStream("texts." + language)
            ?? throw new InvalidOperationException("no texts in " + language);
        var texts = new Dictionary<string, string>();
        foreach (var text in JsonDocument.Parse(file).RootElement.EnumerateObject())
        {
            texts[text.Name] = text.Value.GetString()!;
        }
        return texts;
    }

    /// <summary>The text in the language of the app, with what goes into its places.</summary>
    public static string T(string english, params ReadOnlySpan<object> with)
    {
        string text = s_texts.GetValueOrDefault(english, english);
        return with.IsEmpty ? text : Fill(text, with.ToArray());
    }

    private static string Fill(string text, object[] with)
    {
        int next = 0;
        return Place().Replace(text, m =>
        {
            if (m.Value == "%%")
            {
                return "%";
            }
            int at = m.Groups[1].Success ? int.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture) - 1 : next++;
            return at < with.Length ? Convert.ToString(with[at], Culture) ?? "" : m.Value;
        });
    }

    /// <summary>The names in one line.</summary>
    public static string List(IEnumerable<string> names) => string.Join(Language switch { "ar" => "\u060c ", "zh" => "\u3001", _ => ", " }, names);

    /// <summary>
    /// Until when something lasts, in a few words: the time today, the day
    /// and the time later; null for until the person turns it back on.
    /// </summary>
    public static string? Until(ulong ms, DateTimeOffset? now = null)
    {
        if (ms == 0)
        {
            return null;
        }
        var (at, today) = (Moment(ms), (now ?? DateTimeOffset.Now).ToLocalTime());
        return at.Date == today.Date ? Clock(at) : at.ToString("ddd ", Culture) + Clock(at);
    }

    public static DateTimeOffset Moment(ulong ms) => DateTimeOffset.FromUnixTimeMilliseconds((long)Math.Min(ms, 253402300799999)).ToLocalTime();

    /// <summary>The hour and the minute.</summary>
    public static string Clock(DateTimeOffset at) => at.ToString("t", Culture);

    /// <summary>The day and the time.</summary>
    public static string Date(DateTimeOffset at) => at.ToString("g", Culture);

    /// <summary>A size of files.</summary>
    public static string Size(ulong bytes)
    {
        string[] units = ["B", "KB", "MB", "GB"];
        double n = bytes;
        int unit = 0;
        while (n >= 1000 && unit < units.Length - 1)
        {
            (n, unit) = (n / 1000, unit + 1);
        }
        return n.ToString(unit > 1 && n < 100 ? "0.#" : "0", Culture) + "\u00a0" + units[unit];
    }

    [GeneratedRegex(@"%(?:%|([0-9]+)\$l{0,2}[a-z@]|l{0,2}[a-z@])")]
    private static partial Regex Place();
}
