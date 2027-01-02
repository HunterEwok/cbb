// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text;
using System.Text.Json.Nodes;
using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Google.Protobuf;

namespace Cbb.Tests;

/// <summary>What the app reads and keeps on this computer: files that go and come, its settings and its log.</summary>
[TestClass]
public sealed class LocalTests
{
    private string _dir = "";

    [TestInitialize]
    public void Begin()
    {
        Texts.Words.Use("en");
        _dir = Directory.CreateTempSubdirectory("cbb-test-local").FullName;
    }

    [TestCleanup]
    public void End() => Directory.Delete(_dir, recursive: true);

    private string Written(string path, string text)
    {
        string file = Path.Combine(_dir, path);
        Directory.CreateDirectory(Path.GetDirectoryName(file)!);
        File.WriteAllText(file, text);
        return file;
    }

    // MARK: What the person allows a remote paste

    /// <summary>The words that the session's helper reads (member/src/actions.rs, PasteConsent).</summary>
    [TestMethod]
    public void TheSessionReadsWhatThePersonAllows()
    {
        string folder = Path.Combine(_dir, "own", "cbb");
        foreach (var consent in (PasteConsent[])[new(true), new(true, true), new(false)])
        {
            consent.Keep(folder);
            var kept = JsonNode.Parse(File.ReadAllText(Path.Combine(folder, "paste-consent.json")))!.AsObject();
            Assert.HasCount(2, kept);
            Assert.AreEqual((consent.Enter, consent.NoLockCheck), ((bool)kept["enter"]!, (bool)kept["no_lock_check"]!));
        }
        Assert.HasCount(1, Directory.GetFiles(folder));
    }

    // MARK: Names of files

    /// <summary>The names that every part of CBB takes alike (testdata/interop).</summary>
    [TestMethod]
    public void NamesAreThoseOfTheCore()
    {
        int seen = 0;
        foreach (var one in JsonNode.Parse(File.ReadAllText(Path.Combine(Examples.Repository(), "testdata/interop/media-names.json")))!.AsArray())
        {
            string name = (string)one!["name"]!;
            bool valid = (bool)one["valid"]!;
            Assert.AreEqual(valid, FileNames.Fits(name), name);
            Assert.AreEqual((string)one["clean"]!, FileNames.Clean(name), name);
            if (valid)
            {
                Assert.AreEqual((string)one["save"]!, FileNames.Saved(name), name);
            }
            seen++;
        }
        Assert.IsGreaterThan(30, seen);
        Assert.IsTrue(FileNames.PathFits("a/b.txt"));
        Assert.IsFalse(FileNames.PathFits(""));
        Assert.IsFalse(FileNames.PathFits("a//b"));
        Assert.IsFalse(FileNames.PathFits("../b"));
        Assert.IsFalse(FileNames.PathFits(string.Join('/', Enumerable.Repeat(new string('a', 200), 100))));
    }

    [TestMethod]
    public void TwoOfOneNameGetNumbers()
    {
        HashSet<string> taken = [];
        string[] names = [.. ((string[])["a.txt", "A.txt", "a.txt", "no", "no", ".env", ".env"]).Select(n => FileNames.Free(n, taken))];
        CollectionAssert.AreEqual((string[])["a.txt", "A (2).txt", "a (3).txt", "no", "no (2)", ".env", ".env (2)"], names);
    }

    // MARK: Files that go

    [TestMethod]
    public async Task AFolderGoesWithAllThatIsInIt()
    {
        Written("box/b.txt", "bb");
        Written("box/in/c.txt", "ccc");
        string single = Written("a.txt", "a");
        if (!OperatingSystem.IsWindows())
        {
            File.CreateSymbolicLink(Path.Combine(_dir, "box/link"), single);
        }
        var tree = new FileTree([Path.Combine(_dir, "box") + Path.DirectorySeparatorChar, single]);
        CollectionAssert.AreEqual((string[])["box/", "box/b.txt:2", "box/in/", "box/in/c.txt:3", "a.txt:1"], tree.Parts.Select(p => p.Path + (p.Dir ? "/" : ":" + p.Size)).ToList());
        var bytes = new List<byte>();
        await foreach (var some in FileTree.Read(tree.Parts[3], default))
        {
            bytes.AddRange(some.ToArray());
        }
        Assert.AreEqual("ccc", Encoding.UTF8.GetString([.. bytes]));
    }

    [TestMethod]
    public async Task FilesThatDoNotGo()
    {
        static FilesRefused.Reason Why(Action make) => Assert.ThrowsExactly<FilesRefused>(make).Why;
        Assert.AreEqual(FilesRefused.Reason.Nothing, Why(() => _ = new FileTree([])));
        Assert.AreEqual(FilesRefused.Reason.Unread, Why(() => _ = new FileTree([Path.Combine(_dir, "none")])));
        string big = Path.Combine(_dir, "big");
        using (var file = File.Create(big))
        {
            // Without a byte of it on the disk.
            file.SetLength(FileTree.MaxSize + 1);
        }
        Assert.AreEqual(FilesRefused.Reason.TooLarge, Why(() => _ = new FileTree([big])));
        string shrunk = Written("shrunk", "1234");
        var part = new FileTree([shrunk]).Parts[0];
        File.WriteAllText(shrunk, "1");
        async Task Read()
        {
            await foreach (var some in FileTree.Read(part, default))
            {
                Assert.AreEqual(1, some.Length);
            }
        }
        Assert.AreEqual(FilesRefused.Reason.Unread, (await Assert.ThrowsExactlyAsync<FilesRefused>(Read)).Why);
        File.Delete(shrunk);
        Assert.AreEqual(FilesRefused.Reason.Unread, (await Assert.ThrowsExactlyAsync<FilesRefused>(Read)).Why);
        string many = Path.Combine(_dir, "many");
        Directory.CreateDirectory(many);
        for (int i = 0; i <= FileTree.MaxParts; i++)
        {
            File.Create(Path.Combine(many, "f" + i)).Dispose();
        }
        Assert.AreEqual(FilesRefused.Reason.TooMany, Why(() => _ = new FileTree([many])));
    }

    // MARK: Files that come

    /// <summary>Names come from another device: none leads out of the folder, and none takes the place of a file that is there.</summary>
    [TestMethod]
    public void FilesThatCameGetFreeNamesInTheFolder()
    {
        string into = Path.Combine(_dir, "Downloads");
        Written("Downloads/a.txt", "mine");
        string from = Written("moved", "two");
        var names = Downloads.Take(
        [
            new MediaPart { Path = "a.txt", Data = ByteString.CopyFromUtf8("one") },
            new MediaPart { Path = "box", Dir = true },
            new MediaPart { Path = "box/b.txt", File = from },
            new MediaPart { Path = "../../out.txt", Data = ByteString.CopyFromUtf8("three") },
            new MediaPart { Path = "con/../x:y", Data = ByteString.CopyFromUtf8("four") },
        ], into);
        CollectionAssert.AreEqual((string[])["a (2).txt", "box", "out.txt", "con_"], names.ToList());
        Assert.AreEqual("mine", File.ReadAllText(Path.Combine(into, "a.txt")));
        Assert.AreEqual("one", File.ReadAllText(Path.Combine(into, "a (2).txt")));
        Assert.AreEqual("two", File.ReadAllText(Path.Combine(into, "box", "b.txt")));
        Assert.AreEqual("four", File.ReadAllText(Path.Combine(into, "con_", "x_y")));
        Assert.IsFalse(File.Exists(from));
        Assert.IsEmpty(Directory.GetFiles(_dir));
    }

    // MARK: The settings and the log

    [TestMethod]
    public void TheSettingsAreKept()
    {
        string file = Path.Combine(_dir, "own", "settings.json");
        List<string> log = [];
        var s = new AppSettings(file, log.Add);
        Assert.AreEqual(("system", Look.Tokens.Themes[0].Name, "", "tiles", "auto"), (s.Appearance, s.Theme, s.Language, s.Layout, s.TileSize));
        Assert.IsFalse(s.SkipsJoinNotice || s.Advanced || s.LostPhoneClosed || s.AgreedInternet);
        Assert.IsNull(s.ErrorDetails);
        (s.Appearance, s.Theme, s.Language, s.Layout, s.TileSize) = ("dark", "paper", "ru", "orbit", "large");
        (s.SkipsJoinNotice, s.Advanced, s.LostPhoneClosed, s.AgreedInternet, s.ErrorDetails) = (true, true, true, true, false);
        (s.ClosedNotices, s.NotifiedRefusals, s.OwnerKeys, s.DeviceName) = (["a"], ["b", "c"], ["k"], "Desk");
        s.Advanced = true;
        var again = new AppSettings(file, log.Add);
        Assert.AreEqual(("dark", "paper", "ru", "orbit", "large"), (again.Appearance, again.Theme, again.Language, again.Layout, again.TileSize));
        Assert.IsTrue(again.SkipsJoinNotice && again.Advanced && again.LostPhoneClosed && again.AgreedInternet);
        Assert.IsFalse(again.ErrorDetails);
        CollectionAssert.AreEqual((string[])["a", "b", "c", "k", "Desk"], ((IEnumerable<string>)[.. again.ClosedNotices, .. again.NotifiedRefusals, .. again.OwnerKeys, again.DeviceName]).ToList());
        again.ErrorDetails = null;
        Assert.IsNull(new AppSettings(file, log.Add).ErrorDetails);
        Assert.IsEmpty(log);

        File.WriteAllText(file, "{ broken");
        Assert.AreEqual("system", new AppSettings(file, log.Add).Appearance);
        StringAssert.Contains(log.Single(), "do not read");
        log.Clear();
        // A file where its folder should be.
        new AppSettings(Path.Combine(file, "x.json"), log.Add).Theme = "soft";
        StringAssert.Contains(log.Single(), "not kept");
    }

    [TestMethod]
    public void TheLogStaysSmall()
    {
        string file = Path.Combine(_dir, "own", "log.txt");
        List<string> also = [];
        var log = new Log(file) { Also = also.Add };
        Assert.AreEqual(file, log.File);
        log.Write("one\ntwo");
        StringAssert.EndsWith(File.ReadAllText(file), " one\n  two\n");
        File.WriteAllText(file, new string('x', (1 << 20) + 1));
        log.Write("new");
        Assert.IsTrue(File.Exists(file + ".old"));
        Assert.IsLessThan(100, new FileInfo(file).Length);
        new Log(Path.Combine(file, "x")) { Also = also.Add }.Write("no room");
        StringAssert.Contains(also[^1], "does not write");
        new Log(null) { Also = also.Add }.Write("only said");
        Assert.AreEqual("only said", also[^1]);
    }

    [TestMethod]
    public void TheErrorDetailsFollowTheSettingThenTheEnvironmentThenTheBuild()
    {
        var settings = new AppSettings(null, _ => { });
        List<string> log = [];
        var tell = new Teller(settings, new Log(null) { Also = log.Add });
        string? was = Environment.GetEnvironmentVariable("CBB_DEBUG");
        try
        {
            Environment.SetEnvironmentVariable("CBB_DEBUG", "0");
            Assert.IsFalse(tell.Details);
            Environment.SetEnvironmentVariable("CBB_DEBUG", "1");
            Assert.IsTrue(tell.Details);
            tell.Details = false;
            Assert.IsFalse(tell.Details);
            string plain = tell.Error(new EngineError("clip/gone", Error.Types.Kind.Failed, "gone", "x"));
            Assert.AreEqual("These files are no longer on this device.", plain);
            // The cause is in the log all the same.
            StringAssert.Contains(log.Single(), "clip/gone (FAILED): gone\nx");
            tell.Details = true;
            StringAssert.EndsWith(tell.Error(new EngineError("clip/gone", Error.Types.Kind.Failed, "gone", "x"), "Own words.", log: false), "clip/gone (FAILED): gone\nx");
            Assert.HasCount(1, log);
        }
        finally
        {
            Environment.SetEnvironmentVariable("CBB_DEBUG", was);
        }
    }

    // MARK: Windows itself

    [TestMethod]
    public void TheNameOfTheDevice()
    {
        Assert.AreEqual("DESKTOP", DeviceName.Of(" DESK\u0007TOP\n"));
        Assert.AreEqual("Windows", DeviceName.Of(" \t"));
        Assert.AreEqual(64, Encoding.UTF8.GetByteCount(DeviceName.Of(new string('\u0436', 50))));
    }

    /// <summary>No name can end a literal of PowerShell, whose quotes the typographic ones are too.</summary>
    [TestMethod]
    public void AnElevatedRunTakesEveryArgumentAsItIs()
    {
        Assert.AreEqual("'it''s \u2019\u2019; $(calc)'", Elevation.Quote("it's \u2019; $(calc)"));
        string script = Elevation.Script(@"C:\Program Files\cbb\cbb.exe", ["update", "a'b"], details: true, "ru", @"C:\out.txt");
        Assert.AreEqual("$env:CBB_DEBUG = '1'\n$env:CBB_LANG = 'ru'\n& 'C:\\Program Files\\cbb\\cbb.exe' 'update' 'a''b' *> 'C:\\out.txt'\nexit $LASTEXITCODE\n", script);
        Assert.DoesNotContain("CBB_DEBUG", Elevation.Script("x", [], details: false, "en", "y"));
        string arguments = Elevation.Arguments(script);
        Assert.AreEqual(script, Encoding.Unicode.GetString(Convert.FromBase64String(arguments.Split(' ')[^1])));
    }

    [TestMethod]
    public void WhatAnElevatedRunSaid()
    {
        Elevation.Check(0, "fine");
        Assert.ThrowsExactly<CancelledByPerson>(() => Elevation.Check(75, ""));
        var e = Assert.ThrowsExactly<SaidError>(() => Elevation.Check(1, "some\r\ncbb: no network\r\ndetails\r\n"));
        Assert.AreEqual(("no network", "cbb exited with 1\nsome\ncbb: no network\ndetails"), (e.Message, e.Cause));
        Assert.AreEqual("odd", Assert.ThrowsExactly<SaidError>(() => Elevation.Check(1, "odd\n")).Message);
        Assert.AreEqual("The service answered something unexpected.", Assert.ThrowsExactly<SaidError>(() => Elevation.Check(1, "")).Message);
    }

    /// <summary>What cbb says is missing goes to the administrator; the invitation goes in where nobody else reads it.</summary>
    [TestMethod]
    [OSCondition(ConditionMode.Exclude, OperatingSystems.Windows)]
    public async Task WhatTheSystemDoesNotAllow()
    {
        string folder = Scratch.Folder();
        async Task<string[]> Misses(Allowance what, string script)
        {
            string cbb = Path.Combine(folder, "cbb-" + Guid.NewGuid().ToString("N"));
            await File.WriteAllTextAsync(cbb, "#!/bin/sh\n" + script);
            if (!OperatingSystem.IsWindows())
            {
                File.SetUnixFileMode(cbb, UnixFileMode.UserRead | UnixFileMode.UserWrite | UnixFileMode.UserExecute);
            }
            return await what.Misses(cbb, details: true, "ru");
        }
        Assert.IsEmpty(await Misses(Allowance.Joined, "exit 0"));
        string echo = "echo \"$3 a.example\"; echo \"$* $CBB_LANG $CBB_DEBUG $(cat)\" > \"$0.asked\"";
        CollectionAssert.AreEqual((string[])["allow", "invitation", "a.example"], await Misses(Allowance.Invitation("cbb://join#secret"), echo));
        Assert.AreEqual("allow -ask invitation ru 1 cbb://join#secret\n", await File.ReadAllTextAsync(Directory.GetFiles(folder, "*.asked").Single()));
        var e = await Assert.ThrowsExactlyAsync<SaidError>(() => Misses(Allowance.Server("x"), "echo 'cbb: no link' >&2; exit 1"));
        Assert.AreEqual("no link", e.Message);
        e = await Assert.ThrowsExactlyAsync<SaidError>(() => Allowance.Joined.Misses(Path.Combine(folder, "none"), details: false, "en"));
        Assert.StartsWith("cbb allow -ask joined: ", e.Cause);
    }

    [TestMethod]
    public void TheStartWithASignIn()
    {
        Assert.IsTrue(SignIn.IsOn(null));
        Assert.IsTrue(SignIn.IsOn([]));
        Assert.IsTrue(SignIn.IsOn(SignIn.Value(true)));
        Assert.IsFalse(SignIn.IsOn(SignIn.Value(false)));
        Assert.HasCount(12, SignIn.Value(true));
        var quiet = Start.Of(["--quiet"]);
        Assert.IsTrue(quiet.Quiet && quiet.Links.Count == 0);
        var link = Start.Of(["\"CBB://join#x\"", "other"]);
        Assert.IsFalse(link.Quiet);
        Assert.AreEqual("CBB://join#x", link.Links.Single());
    }

    // MARK: The recovery key

    [TestMethod]
    public void ARecoveryKeyIsTypedAndPasted()
    {
        var grid = new RecoveryGrid();
        Assert.IsTrue(grid.IsEmpty);
        Assert.AreEqual(0, grid.Take("ab", 0));
        Assert.AreEqual(1, grid.Take("abcd", 0));
        Assert.AreEqual("ABCD", grid.Cells[0]);
        Assert.AreEqual(3, grid.Take("1111 2222", 1));
        Assert.AreEqual(15, grid.Take("zzzz", 15));
        string key = string.Concat(Enumerable.Range(0, 16).Select(i => $"AA{10 + i}"));
        Assert.AreEqual(15, grid.Take(key.ToLowerInvariant(), 7));
        Assert.AreEqual(key, RecoveryGrid.Clean(grid.Text));
        Assert.HasCount(4, grid.Text.Split('\n'));
        grid.Clear();
        Assert.IsTrue(grid.IsEmpty);
    }

    [TestMethod]
    public void TheCameraGivesACodeOnce()
    {
        var seen = new SeenCode();
        var at = new DateTime(2027, 1, 2);
        Assert.IsTrue(seen.Takes("a", at));
        Assert.IsFalse(seen.Takes(" a ", at.AddSeconds(1)));
        Assert.IsTrue(seen.Takes("b", at.AddSeconds(1)));
        Assert.IsTrue(seen.Takes("b", at.AddSeconds(4)));
        seen.Again(at.AddSeconds(8));
        Assert.IsFalse(seen.Takes("b", at.AddSeconds(9)));
        seen.Forget();
        Assert.IsTrue(seen.Takes("b", at.AddSeconds(9)));
    }

    [TestMethod]
    public async Task AFileWithAnInvitation()
    {
        Assert.AreEqual("cbb://join#x", await AppModel.ReadInvitation(Written("i", "cbb://join#x\n")));
        string[] codes =
        [
            (await Assert.ThrowsExactlyAsync<EngineError>(() => AppModel.ReadInvitation(Path.Combine(_dir, "none")))).Code,
            (await Assert.ThrowsExactlyAsync<EngineError>(() => AppModel.ReadInvitation(Written("big", new string('a', 4097))))).Code,
        ];
        CollectionAssert.AreEqual((string[])["join/file", "join/not_invite"], codes);
        File.WriteAllBytes(Path.Combine(_dir, "bytes"), [0xff, 0xfe, 0x00]);
        Assert.AreEqual("join/not_invite", (await Assert.ThrowsExactlyAsync<EngineError>(() => AppModel.ReadInvitation(Path.Combine(_dir, "bytes")))).Code);
    }

    [TestMethod]
    public void TheQrCodesOfTheCore()
    {
        var rows = Qr.Make("cbb://pair?x");
        Assert.IsGreaterThan(20, rows.Count);
        // Four pixels a module, with the white edge that a code has.
        int side = (rows.Count + 8) * 4;
        byte[] gray = new byte[side * side];
        for (int y = 0; y < side; y++)
        {
            for (int x = 0; x < side; x++)
            {
                var (row, col) = ((y / 4) - 4, (x / 4) - 4);
                gray[(y * side) + x] = (byte)(row >= 0 && col >= 0 && row < rows.Count && col < rows.Count && rows[row][col] == '1' ? 0 : 255);
            }
        }
        Assert.AreEqual("cbb://pair?x", Qr.Read(gray, side, side, side).Single());
        Assert.IsEmpty(Qr.Read(gray, side + 1, side, side));
        Assert.IsEmpty(Qr.Make(new string('x', 5000)));
    }
}
