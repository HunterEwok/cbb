// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Diagnostics;
using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Cbb.Views;
using Google.Protobuf;

namespace Cbb.Tests;

/// <summary>A <c>cbb service</c> of the tests' own, in a folder of its own: in no group, and with no search of the network.</summary>
internal sealed class RealService : IDisposable
{
    private static int _port = 20000 + (Environment.ProcessId % 20000);
    private readonly string _dir = Directory.CreateTempSubdirectory("cbbt").FullName;
    private readonly Process _process;

    public RealService(string name)
    {
        var start = new ProcessStartInfo(Library.Cbb)
        {
            UseShellExecute = false,
            RedirectStandardError = true,
            RedirectStandardOutput = true,
            ArgumentList =
            {
                "-state", Path.Combine(_dir, "s"), "-socket", Path.Combine(_dir, "r", "control.sock"),
                "service", "-name", name, "-no-mdns", "-port", Interlocked.Increment(ref _port).ToString(System.Globalization.CultureInfo.InvariantCulture),
            },
            Environment = { ["CBB_LANG"] = "en", ["CBB_HELPER"] = "", ["CBB_DEBUG"] = "1" },
        };
        _process = new Process { StartInfo = start };
        _process.ErrorDataReceived += (_, line) => Keep(line.Data);
        _process.OutputDataReceived += (_, line) => Keep(line.Data);
        _process.Start();
        _process.BeginErrorReadLine();
        _process.BeginOutputReadLine();
    }

    public List<string> Said { get; } = [];

    /// <summary>What any user of the computer may reach.</summary>
    public ServiceSocket Control => new(Path.Combine(_dir, "r", "control.sock"));

    /// <summary>The service's own user alone: nothing is confirmed there.</summary>
    public ServiceSocket Admin => new(OperatingSystem.IsWindows()
        ? Path.Combine(_dir, "r", "admin", "admin.sock") : Path.Combine(_dir, "r", "admin.sock"));

    public async Task Listens()
    {
        for (var waits = Stopwatch.StartNew(); ; await Task.Delay(20))
        {
            try
            {
                await using var one = await Admin.Connect(default);
                return;
            }
            catch (ServiceAway) when (!_process.HasExited && waits.Elapsed < TimeSpan.FromSeconds(30))
            {
            }
        }
    }

    public void Dispose()
    {
        _process.Kill();
        _process.WaitForExit();
        _process.Dispose();
        Directory.Delete(_dir, recursive: true);
    }

    private void Keep(string? line)
    {
        lock (Said)
        {
            Said.Add(line ?? "");
        }
    }
}

/// <summary>
/// The app on the real service, as on a computer where it is installed: the
/// window makes a group, adds a second computer and sends it a file.
/// </summary>
[TestClass]
public sealed class RealServiceTests
{
    [TestMethod]
    public Task TheWindowOnTheRealService() => Desk.Run(async () =>
    {
        using var desk = new RealService("Desk");
        using var laptop = new RealService("Laptop");
        await Task.WhenAll(desk.Listens(), laptop.Listens());
        try
        {
            await Walk(desk, laptop);
        }
        catch (Exception e) when (e is not AssertInconclusiveException)
        {
            throw new AssertFailedException($"{e.Message}\n{e.StackTrace}\nDesk:\n{Last(desk)}\nLaptop:\n{Last(laptop)}", e);
        }
    });

    /// <summary>A computer with the engine inside the app, as the version for a store has it, joins the group and saves a file that comes to it.</summary>
    [TestMethod]
    public Task TheAppWithTheEngineInIt() => Desk.Run(async () =>
    {
        using var desk = new RealService("Desk");
        await desk.Listens();
        string dir = Scratch.Folder();
        var config = new EngineConfig { Dir = dir, Name = "Laptop", Os = "windows", Version = "0.7.0", FolderKey = ByteString.CopyFrom(new byte[32]), NoMdns = true, Host = { InsideEngine.Host } };
        try
        {
            await using var engine = new ServiceEngine(desk.Admin, new FakeConfirm());
            await using var alone = new AloneEngine(new InsideEngine(() => config, new FakeHost()), new FakeSurroundings(Scratch.Folder()), _ => { });
            using var screens = new ScreenLibrary();
            using var others = new ScreenLibrary();
            // The window of the tests shows the one that came last: what the laptop says is read from its model.
            using var laptop = new Shown(alone, others);
            using var app = new Shown(engine, screens);
            await MakesAGroup(app);
            laptop.Model.Start();
            await laptop.Until(() => laptop.Model.State is not null, "the state of the laptop");
            await Adds(app, alone);
            await SendsAFile(app);
            await laptop.Until(() => laptop.Model.Message is not null, "the word of the laptop");
            Assert.AreEqual("Files from Desk\nreport.txt", laptop.Model.Message);
            Assert.AreEqual(Report, await File.ReadAllTextAsync(Path.Combine(laptop.System.Downloads, "report.txt")));
        }
        catch (Exception e) when (e is not AssertInconclusiveException)
        {
            throw new AssertFailedException($"{e.Message}\n{e.StackTrace}\nDesk:\n{Last(desk)}", e);
        }
    });

    private const string Report = "what the report says";

    private static MediaPart Part(string file) => new() { Path = Path.GetFileName(file), File = file, Size = (ulong)new FileInfo(file).Length };

    private static string Last(RealService service)
    {
        lock (service.Said)
        {
            return string.Join('\n', service.Said.TakeLast(25));
        }
    }

    private static async Task Walk(RealService desk, RealService laptop)
    {
        await using var engine = new ServiceEngine(desk.Admin, new FakeConfirm());
        await using var other = new ServiceEngine(laptop.Admin, new FakeConfirm());
        using var screens = new ScreenLibrary();
        using var app = new Shown(engine, screens);
        await MakesAGroup(app);
        await Adds(app, other);
        await SendsAFile(app);
        ClipFilesResult came = new();
        for (var waits = Stopwatch.StartNew(); came.Files.Count == 0; await Task.Delay(50))
        {
            Assert.IsLessThan(TimeSpan.FromSeconds(30), waits.Elapsed, "the file did not come");
            came = (await other.Call(new Request { ClipFiles = new ClipFiles() })).ClipFiles;
        }
        Assert.AreEqual("report.txt", came.Files[0].Parts[0].Path);
    }

    private static async Task MakesAGroup(Shown app)
    {
        app.Model.Tell.Details = false;
        app.Model.Start();
        await app.Until(() => app.Model.State is not null, "the state");
        Assert.IsFalse(app.Model.InGroup);

        await app.Go("start.create");
        await app.Until(() => app.Has("CR.key") || app.Has(CR.KeysInFile), "the key, or the question of a computer without hardware for keys");
        if (app.Has(CR.KeysInFile))
        {
            await app.Go(CR.KeysInFile);
        }
        await app.Until("CR.key");
        Assert.IsTrue(app.Has("CR.qr"), "the key has no QR code: the service gives its text alone");
        await app.Go("CR.skip");
        await app.Yes("question.no");
        await app.Go("CR.done");
        await app.Yes("kept");
        await app.Says("The group is made");
        await app.IsRoot();
    }

    /// <summary>The window adds another computer by the code that it shows, as the camera or a link gives it.</summary>
    private static async Task Adds(Shown app, IEngine other)
    {
        var opened = (await other.Call(new Request { ProcessOpen = new ProcessOpen { Join = new ProcessOpen.Types.Join { OwnCode = new() } } })).ProcessOpen;
        var state = opened.State;
        async Task Next(Func<ProcessState, bool> so)
        {
            for (var waits = Stopwatch.StartNew(); !so(state); )
            {
                Assert.IsTrue(waits.Elapsed < TimeSpan.FromSeconds(30) && state.Failed is null, "the joining stood at " + state);
                state = (await other.Call(new Request { ProcessNext = new ProcessNext { Process = opened.Process, Version = state.Version, TimeoutMs = 1000 } })).ProcessState;
            }
        }

        await app.Go("add");
        await app.Until("AD.qr");
        await Next(s => s.ShowCode?.Qr.Length > 0);
        await app.Model.OpenLink(state.ShowCode.Qr);
        await app.Go(AD.Add);
        await Next(s => s.Done is not null);
        await app.Says("Laptop joined the group.");
        await app.Until(() => app.Model.Devices.Any(d => d.Shown() == "Laptop" && d.Online), "Laptop online");
    }

    private static async Task SendsAFile(Shown app)
    {
        string file = Path.Combine(Scratch.Folder(), "report.txt");
        await File.WriteAllTextAsync(file, Report);
        await app.Model.Send([file], app.Model.Devices.First(d => d.Shown() == "Laptop").Key());
        Assert.IsNull(app.Model.Message);
        Directory.Delete(Path.GetDirectoryName(file)!, recursive: true);
    }

    [TestMethod]
    public async Task OnTheControlSocketTheSystemAsksThePerson()
    {
        using var desk = new RealService("Desk");
        await desk.Listens();
        var confirm = new FakeConfirm();
        await using var engine = new ServiceEngine(desk.Control, confirm);
        Assert.IsFalse((await engine.Call(new Request { EngineHello = new EngineHello() })).EngineHello.InGroup);
        await Assert.ThrowsExactlyAsync<CancelledByPerson>(() => engine.Call(new Request { ProcessOpen = new ProcessOpen { CreateGroup = new() } }));
        Assert.HasCount(1, confirm.Asked);
        Assert.IsFalse((await engine.Call(new Request { EngineHello = new EngineHello() })).EngineHello.InGroup);

        var refused = await Assert.ThrowsExactlyAsync<EngineError>(() => new FileSender(desk.Control).Send(
            new ClipSendMedia { Parts = { Part(Library.Cbb) }, Device = ByteString.CopyFrom(new byte[16]) }, default));
        Assert.AreNotEqual("", refused.Code);
        Console.WriteLine(refused.Code + " " + refused.Message + " " + confirm.Asked[0]);
    }
}
