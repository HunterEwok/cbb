// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text.Json.Nodes;
using System.Text.RegularExpressions;
using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Model;
using Cbb.Texts;
using Google.Protobuf;

namespace Cbb.Tests;

/// <summary>The words of the app: every one it says stands in every language, and every code has its own.</summary>
[TestClass]
public sealed partial class WordsTests
{
    private static string Source(string folder) => Path.Combine(Examples.Repository(), "apps/windows", folder);

    private static IEnumerable<string> Code(string folder) =>
        Directory.EnumerateFiles(Source(folder), "*.cs", SearchOption.AllDirectories).Where(f => !f.Contains("Api") && !f.Contains($"{Path.DirectorySeparatorChar}obj{Path.DirectorySeparatorChar}"));

    [GeneratedRegex("""\bT\(\s*"((?:[^"\\]|\\.)*)"(,|\))""")]
    private static partial Regex Said();

    [GeneratedRegex(@"%(?:%|(?:[0-9]+\$)?l{0,2}[a-z@])")]
    private static partial Regex Place();

    [GeneratedRegex("\"([a-z_]+/[a-z0-9_]+)\"")]
    private static partial Regex ErrorCode();

    [TestCleanup]
    public void English() => Words.Use("en");

    /// <summary>A text that is not in the catalogue would stay English in every language.</summary>
    [TestMethod]
    public void EveryTextIsInEveryLanguage()
    {
        string[] texts = [.. Code("App").Concat(Code("Core")).SelectMany(f => Said().Matches(File.ReadAllText(f))).Select(m => Regex.Unescape(m.Groups[1].Value)).Distinct()];
        Assert.IsGreaterThan(300, texts.Length);
        foreach (var (code, name) in Words.Languages.Where(l => l.Code != "en"))
        {
            var known = Words.Of(code);
            string[] missing = [.. texts.Where(t => !known.ContainsKey(t))];
            Assert.IsEmpty(missing, name + ": " + string.Join("\n", missing));
        }
    }

    [TestMethod]
    public void EveryTranslationHasThePlacesOfItsText()
    {
        static string Places(string text) => string.Join(" ", Place().Matches(text).Select(m => Regex.Replace(m.Value, @"[0-9]+\$", "")).Order());
        foreach (var (code, _) in Words.Languages.Where(l => l.Code != "en"))
        {
            foreach (var (english, text) in Words.Of(code))
            {
                Assert.AreEqual(Places(english), Places(text), $"{code}: {english}");
            }
        }
    }

    [TestMethod]
    public void TheLanguageIsTheFirstWishThatTheAppSpeaks()
    {
        Assert.AreEqual("ru", Words.Choose("", null, "ru_RU.UTF-8", "es"));
        Assert.AreEqual("he", Words.Choose("iw-IL"));
        Assert.AreEqual("zh", Words.Choose("fr-FR", "zh-Hant-TW"));
        Assert.AreEqual("en", Words.Choose("fr", "de"));
        Words.Use("ar");
        Assert.IsTrue(Words.RightToLeft);
        Assert.AreEqual("a\u060c b", Words.List(["a", "b"]));
        Words.Use("zh");
        Assert.AreEqual("a\u3001b", Words.List(["a", "b"]));
        Assert.Throws<InvalidOperationException>(() => Words.Of("fr"));
    }

    [TestMethod]
    public void WhatGoesIntoThePlaces()
    {
        Assert.AreEqual("2 of 5 online", Words.T("%lld of %lld online", 2, 5));
        Assert.AreEqual("b before a, 100%", Words.T("%2$@ before %1$@, 100%%", "a", "b"));
        Assert.AreEqual("only %@", Words.T("only %@", []));
        Assert.AreEqual("x %@", Words.T("%@ %@", "x"));
    }

    [TestMethod]
    public void TimesAndSizes()
    {
        var now = new DateTimeOffset(2027, 1, 2, 12, 0, 0, TimeZoneInfo.Local.GetUtcOffset(new DateTime(2027, 1, 2, 12, 0, 0)));
        ulong Ms(TimeSpan from) => (ulong)(now + from).ToUnixTimeMilliseconds();
        Assert.IsNull(Words.Until(0));
        Assert.AreEqual(Words.Clock(now.AddHours(2)), Words.Until(Ms(TimeSpan.FromHours(2)), now));
        StringAssert.StartsWith(Words.Until(Ms(TimeSpan.FromDays(1)), now), "Sun ");
        Assert.AreEqual(Words.Clock(now.AddHours(-1)), Cbb.Model.Devices.Seen(Ms(TimeSpan.FromHours(-1)), now));
        Assert.AreEqual(Words.Date(now.AddDays(-2)), Cbb.Model.Devices.Seen(Ms(TimeSpan.FromDays(-2)), now));
        Assert.IsGreaterThan(9000, Words.Moment(ulong.MaxValue).Year);
        foreach (var (bytes, text) in new (ulong, string)[] { (0, "0\u00a0B"), (999, "999\u00a0B"), (1500, "2\u00a0KB"), (1_500_000, "1.5\u00a0MB"), (250_000_000, "250\u00a0MB"), (5_000_000_000, "5\u00a0GB") })
        {
            Assert.AreEqual(text, Words.Size(bytes));
        }
    }

    // MARK: The codes

    private const string Unknown = "The service answered something unexpected.";

    private static string Filled(string text, string code)
    {
        Assert.AreNotEqual("", text, code);
        Assert.IsFalse(Place().IsMatch(text.Replace("100%", "")), $"{code}: {text}");
        return text;
    }

    /// <summary>Every code that the app knows has words of its own, in each language with all that goes into them.</summary>
    [TestMethod]
    public void EveryErrorHasItsWords()
    {
        string[] codes = [.. ErrorCode().Matches(File.ReadAllText(Path.Combine(Source("Core"), "Model/Told.cs"))).Select(m => m.Groups[1].Value).Distinct(), "server/tls", "server_link/hash", "rights/other"];
        Assert.IsGreaterThan(90, codes.Length);
        foreach (string language in (string[])["en", "ru"])
        {
            Words.Use(language);
            string general = Told.Error(new Error { Code = "other/thing", Message = "x" });
            foreach (string code in codes)
            {
                string text = Filled(Told.Error(new Error { Code = code, Message = "wrong PIN; 2 tries" }), code);
                Assert.AreNotEqual(general, text, code);
            }
        }
    }

    [TestMethod]
    public void TheKindSaysWhatTheCodeDoesNot()
    {
        string[] texts = [.. Enum.GetValues<Error.Types.Kind>().Select(k => Filled(Told.Error(new Error { Code = "other/thing", Kind = k, Message = "x" }), k.ToString()))];
        Assert.IsGreaterThan(2, texts.Distinct().Count());
    }

    [TestMethod]
    public void WhatAYubiKeyRefused()
    {
        static string Card(string message) => Told.Error(new Error { Code = "recovery/card", Message = message });
        Assert.AreEqual("Wrong PIN. Tries left before the YubiKey blocks it: 2.", Card("wrong PIN; 2 tries left"));
        string[] refusals = ["the PIN is blocked", "older than firmware 5.3", "holds no recovery key", "already holds this group's recovery key", "no free retired PIV slot", "two recovery keys", "the management key", "odd"];
        Assert.HasCount(refusals.Length, refusals.Select(Card).Distinct().ToList());
    }

    [TestMethod]
    public void EveryRefusedCommandHasItsWords()
    {
        string[] whys =
        [
            "paste_off", "enter_off", "console_off", "app_closed", "no_target", "locked", "busy", "too_many", "copy_missing", "action_off", "action_missing", "action_not_for_you",
            "action_key_in_file", "paste_asked", "paste_declined", "no_field", "admin_window", "no_files", "too_large", "no_room", "sync_off", "no_command", "no_answer", "empty", "stays", "other",
        ];
        Assert.HasCount(whys.Length, whys.Select(w => Filled(Told.Command(w, "Mac"), w)).Distinct().ToList());
        StringAssert.StartsWith(Told.Command("locked", ""), "The device");
        string[] actions = ["lock", "sleep", "reboot", "shutdown", "cancel-shutdown", "restart", "keyboard-layout"];
        Assert.HasCount(actions.Length, actions.Select(Told.Action).Except(actions).Distinct().ToList());
        Assert.AreEqual("my-script", Told.Action("my-script"));
    }

    [TestMethod]
    public void WhyTheFilesDoNotGo() =>
        Assert.HasCount(5, Enum.GetValues<FilesRefused.Reason>().Select(w => Filled(Told.Tree(w), w.ToString())).Distinct().ToList());

    [TestMethod]
    public void AnExceptionInWordsWithItsCause()
    {
        StringAssert.Contains(Told.Of(new ServiceAway(ServiceAway.Reason.Denied, "x")).Text, "cbb group");
        StringAssert.Contains(Told.Of(new ServiceAway(ServiceAway.Reason.Broken, "the pipe")).Cause, "the pipe");
        Assert.AreEqual(Told.Tree(FilesRefused.Reason.TooMany), Told.Of(new FilesRefused(FilesRefused.Reason.TooMany)).Text);
        Assert.AreEqual(("said", "why"), Told.Of(new SaidError("said", "why")));
        Assert.AreEqual((Unknown, "a/b: "), Told.Of(new EngineError(new Error { Code = "a/b" })));
        var (text, cause) = Told.Of(new EngineError("clip/gone", Error.Types.Kind.Failed, "gone", "the file x"));
        Assert.AreEqual("These files are no longer on this device.", text);
        Assert.AreEqual("clip/gone (FAILED): gone\nthe file x", cause);
        Assert.AreEqual(Unknown, Told.Of(new InvalidOperationException("odd")).Text);
    }

    [TestMethod]
    public void EveryReasonHasItsWordsAndItsAdvice()
    {
        string told = File.ReadAllText(Path.Combine(Source("Core"), "Model/Told.cs"));
        string part = told[told.IndexOf("public static string Why(", StringComparison.Ordinal)..told.IndexOf("// MARK: The notices", StringComparison.Ordinal)];
        string[] codes = [.. Regex.Matches(part, "\"([a-z_]{3,})\"").Select(m => m.Groups[1].Value).Distinct()];
        Assert.IsGreaterThan(20, codes.Length);
        foreach (string code in codes)
        {
            foreach (ulong until in (ulong[])[0, 1_900_000_000_000])
            {
                var why = new Why { Code = code, Value = "9", UntilMs = until, Device = new DeviceRef { Name = "Mac" }, Devices = { new DeviceRef { Name = "TV" } }, Level = until == 0 ? Why.Types.Level.Stop : Why.Types.Level.Info };
                Assert.AreNotEqual(code, Filled(Told.Why(why), code));
                if (Told.Advice(why) is { } advice)
                {
                    Filled(advice, code);
                }
            }
            Filled(Told.Why(new Why { Code = code }), code);
        }
        Assert.AreEqual("odd", Told.Why(new Why { Code = "odd" }));
        Assert.IsNull(Told.Advice(new Why { Code = "odd" }));
    }

    [TestMethod]
    public void EveryNoticeHasItsWords()
    {
        var names = new Dictionary<string, string> { ["02"] = "Mac" };
        static NoticesScreen.Types.Row Row(string kind, params (string, string)[] args)
        {
            var notice = new Notice { Id = kind, Kind = kind };
            foreach (var (name, value) in args)
            {
                notice.Args[name] = value;
            }
            return new NoticesScreen.Types.Row { Notice = notice, Device = "Mac" };
        }
        string[] kinds =
        [
            "change_arriving", "asks_to_join", "device_left", "recovery_not_saved", "root_changed", "group_conflict", "device_key_copied", "admins_chip_key", "last_recovery_key",
            "former_recovery_key", "action_refused", "action_no_answer", "cancel_refused", "refused",
        ];
        string[] texts = [.. kinds.Select(k => Filled(Told.Notice(Row(k, ("by", "02"), ("name", "Mac"), ("from", "TV")), names), k))];
        Assert.IsEmpty(texts.Intersect(kinds).ToList());
        Assert.HasCount(kinds.Length, texts.Distinct().ToList());
        Assert.AreEqual(Told.Command("locked", "Mac"), Told.Notice(Row("action_refused", ("code", "command/locked")), names));
        StringAssert.Contains(Told.Notice(Row("former_recovery_key", ("yubikey", "123")), names), "YubiKey 123");
        Assert.AreEqual("odd", Told.Notice(Row("odd"), names));
        string[] whys = ["paste_off", "enter_off", "console_off", "app_closed", "action_off", "action_key_in_file", "other"];
        string[] refused = [.. whys.Select(w => Filled(Told.Refused(Row("refused", ("by", "02"), ("why", w)).Notice, names), w))];
        Assert.HasCount(whys.Length, refused.Distinct().ToList());
        Assert.IsTrue(refused.All(t => t.Contains("Mac", StringComparison.Ordinal)));
        StringAssert.Contains(Told.Refused(Row("refused", ("by", "ff")).Notice, names), "ff");
    }

    // MARK: The messages

    /// <summary>The app reads and writes the messages of the engine's API byte for byte (testdata/api).</summary>
    [TestMethod]
    public void TheMessagesAreThoseOfTheEngine()
    {
        var all = JsonNode.Parse(File.ReadAllText(Path.Combine(Examples.Repository(), "testdata/api/vectors.json")))!["vectors"]!.AsArray();
        Assert.IsGreaterThan(40, all.Count);
        foreach (var vector in all)
        {
            byte[] bytes = Convert.FromHexString((string)vector!["hex"]!);
            IMessage read = (string)vector["message"]! switch
            {
                "Request" => Request.Parser.ParseFrom(bytes),
                "Response" => Response.Parser.ParseFrom(bytes),
                "Event" => Event.Parser.ParseFrom(bytes),
                var other => (IMessage)Activator.CreateInstance(typeof(Request).Assembly.GetType("Cbb.Api.V1." + other, throwOnError: true)!)!,
            };
            if (read.CalculateSize() == 0)
            {
                read.MergeFrom(bytes);
            }
            CollectionAssert.AreEqual(bytes, read.ToByteArray(), (string)vector["name"]!);
        }
    }
}
