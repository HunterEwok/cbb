// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Collections.Concurrent;
using System.Net;
using System.Text;
using Cbb.Api.V1;
using Cbb.Engines;
using Google.Protobuf;

namespace Cbb.Tests;

internal sealed class FakeHost : IInsideHost
{
    public ConcurrentQueue<string> Lines { get; } = [];

    public void Log(string line) => Lines.Enqueue(line);

    public bool KeepsOwnerKeys { get; set; } = true;

    public Func<bool, byte[], byte[]> Owner { get; set; } = (_, bytes) => [.. bytes.Select(b => (byte)(b ^ 0x5a))];

    public Func<byte[], byte[]?> Card { get; set; } = _ => null;

    public byte[] OwnerKeys(bool open, ReadOnlySpan<byte> bytes) => Owner(open, bytes.ToArray());

    public byte[]? Transmit(ReadOnlySpan<byte> apdu) => Card(apdu.ToArray());
}

/// <summary>The engine inside the app: the core's own library, as the version for a store has it (docs/api.md, "The engine inside the app").</summary>
[TestClass]
public sealed class InsideEngineTests
{
    private string _dir = "";

    [TestInitialize]
    public void Begin() => _dir = Directory.CreateTempSubdirectory("cbb-test-inside").FullName;

    [TestCleanup]
    public void End() => Directory.Delete(_dir, recursive: true);

    private EngineConfig Real() => new()
    {
        Dir = _dir, Name = "Desk", Os = "windows", Version = "0.7.0", FolderKey = ByteString.CopyFrom(new byte[32]), NoMdns = true, Host = { InsideEngine.Host },
    };

    private static EngineConfig Fake(string scenario) => new() { Name = "Desk", Os = "windows", Fake = new EngineConfig.Types.Fake { Scenario = scenario } };

    private static async Task<BlockingCollection<EngineSays>> Started(InsideEngine engine)
    {
        var said = new BlockingCollection<EngineSays>();
        engine.Start(said.Add);
        await Task.Run(() => Assert.IsInstanceOfType<EngineSays.Back>(said.Take()));
        return said;
    }

    [TestMethod]
    public async Task ItAnswersRefusesAndSaysWhatChanges()
    {
        await using var engine = new InsideEngine(() => Fake("member"), new FakeHost());
        // A call before the engine is there waits for it.
        var early = engine.Ask(new Request { StateGet = new StateGet() }, r => r.State);
        Assert.IsFalse(early.IsCompleted);
        var said = await Started(engine);
        Assert.HasCount(3, (await early).Devices);
        Assert.AreEqual("rights/not_root", (await Assert.ThrowsExactlyAsync<EngineError>(() => engine.Call(new Request { AdminsAlone = new AdminsAlone { On = true } }))).Code.Replace("records/", "rights/"));
        await engine.Call(new Request { ClipSync = new ClipSync { On = false } });
        Assert.IsTrue(await Task.Run(() => said.GetConsumingEnumerable().OfType<EngineSays.Came>().First(c => c.Event.ClipStanding is not null).Event.ClipStanding.SyncOff));
    }

    /// <summary>Without the app's word the engine tells the group that this device takes no files.</summary>
    [TestMethod]
    public async Task TheGroupHearsThatThisDeviceTakesFiles()
    {
        await using var engine = new InsideEngine(Real, new FakeHost());
        await Started(engine);
        var hello = await engine.Ask(new Request { EngineHello = new EngineHello() }, r => r.EngineHello);
        CollectionAssert.IsSubsetOf((string[])["media.receive", "recovery.card"], hello.Capabilities);
    }

    [TestMethod]
    public async Task AnEngineThatDoesNotOpenIsTriedAgain()
    {
        int tries = 0;
        await using var engine = new InsideEngine(() => ++tries switch
        {
            1 => Fake("no such one"),
            2 => throw new IOException("the key store is away"),
            _ => Fake("no_group"),
        }, new FakeHost()) { Pause = TimeSpan.FromMilliseconds(1) };
        var said = new BlockingCollection<EngineSays>();
        engine.Start(said.Add);
        string[] codes = await Task.Run(() => (string[])[.. ((EngineSays[])[said.Take(), said.Take()]).Select(s => ((EngineError)((EngineSays.Gone)s).Why!).Code)]);
        CollectionAssert.AreEqual((string[])["engine/scenario", "host/engine"], codes);
        Assert.IsInstanceOfType<EngineSays.Back>(await Task.Run(said.Take));
    }

    /// <summary>The person's yes to the keys of the group owner, on the real engine: a group is made only with it, and stays after a start.</summary>
    [TestMethod]
    public async Task AGroupIsMadeWithTheKeysOfTheHardware()
    {
        var host = new FakeHost();
        List<bool> asked = [];
        var seal = host.Owner;
        host.Owner = (open, bytes) =>
        {
            asked.Add(open);
            return seal(open, bytes);
        };
        await using (var engine = new InsideEngine(Real, host))
        {
            await Started(engine);
            var create = new Request { ProcessOpen = new ProcessOpen { CreateGroup = new ProcessOpen.Types.CreateGroup() } };
            var process = await engine.Ask(create, r => r.ProcessOpen);
            var at = process.State;
            while (at.ShowRecovery is null)
            {
                at = await engine.Ask(new Request { ProcessNext = new ProcessNext { Process = process.Process, Version = at.Version } }, r => r.ProcessState);
            }
            await engine.Call(new Request { ProcessAnswer = new ProcessAnswer { Process = process.Process, Version = at.Version, Saved = true } });
            while (at.Done is null)
            {
                Assert.IsNull(at.Failed, at.ToString());
                at = await engine.Ask(new Request { ProcessNext = new ProcessNext { Process = process.Process, Version = at.Version } }, r => r.ProcessState);
            }
            Assert.Contains(false, asked);

            // What signs for the group asks for the keys: a no, a lost key, a broken one.
            var change = new Request { GroupLifetimes = new GroupLifetimes { CopyMs = 60_000 } };
            host.Owner = (_, _) => throw new CancelledByPerson();
            await Assert.ThrowsExactlyAsync<CancelledByPerson>(() => engine.Call(change));
            host.Owner = (_, _) => throw new InvalidOperationException("broken");
            await Assert.ThrowsExactlyAsync<EngineError>(() => engine.Call(change));
            host.Owner = (_, _) => new byte[600];
            await Assert.ThrowsExactlyAsync<EngineError>(() => engine.Call(change));
            Assert.Contains(l => l.Contains("broken", StringComparison.Ordinal), host.Lines);
            host.Owner = seal;
            await engine.Call(change);
        }
        // Another start: the group is there.
        host.Owner = (_, _) => throw new KeyNotFoundException("gone");
        await using var again = new InsideEngine(Real, host) { Pause = TimeSpan.FromMilliseconds(100) };
        await Started(again);
        var state = await again.Ask(new Request { StateGet = new StateGet() }, r => r.State);
        Assert.AreNotEqual("", state.Engine.Group);
        Assert.AreEqual("records/key_lost", (await Assert.ThrowsExactlyAsync<EngineError>(() => again.Call(new Request { GroupLifetimes = new GroupLifetimes { CopyMs = 120_000 } }))).Code);
        Assert.IsNotEmpty(host.Lines);
    }

    /// <summary>The YubiKey's commands go through the app, which has the reader.</summary>
    [TestMethod]
    public async Task ACardIsReachedThroughTheApp()
    {
        List<byte[]> apdus = [];
        var host = new FakeHost();
        await using var engine = new InsideEngine(Real, host);
        await Started(engine);
        var open = await engine.Ask(new Request { ProcessOpen = new ProcessOpen { ChangeRoot = new ProcessOpen.Types.ChangeRoot() } }, r => r.ProcessOpen);
        Task<Response> Card() => engine.Call(new Request
        {
            ProcessAnswer = new ProcessAnswer { Process = open.Process, Version = open.State.Version, Card = new ProcessAnswer.Types.Card { Pin = "123456" } },
        });
        host.Card = a =>
        {
            apdus.Add(a);
            return apdus.Count switch { 1 => [0x6a, 0x82], 2 => null, 3 => new byte[1 << 20], _ => throw new IOException("the reader went") };
        };
        for (int i = 0; i < 4; i++)
        {
            await Assert.ThrowsExactlyAsync<EngineError>(Card);
        }
        Assert.IsGreaterThan(3, apdus.Count);
        // SELECT of the PIV application comes first.
        CollectionAssert.AreEqual((byte[])[0x00, 0xa4, 0x04], apdus[0][..3]);
        Assert.Contains(l => l.Contains("the reader went", StringComparison.Ordinal), host.Lines);
    }
}

internal sealed class FakeBoard : IBoard
{
    public event Action? Copied;

    public BoardItem? Holds { get; set; }

    public List<BoardItem> Wrote { get; } = [];

    public int Cleared { get; private set; }

    public Task<BoardItem?> Read() => Task.FromResult(Holds);

    public Task Write(BoardItem item)
    {
        Wrote.Add(item);
        return Task.CompletedTask;
    }

    public Task ClearIfUnchanged()
    {
        Cleared++;
        return Task.CompletedTask;
    }

    public void Copies(BoardItem? item)
    {
        Holds = item;
        Copied?.Invoke();
    }
}

internal sealed class FakeSurroundings(string dir) : ISurroundings
{
    private int _folders;

    public FakeBoard Fake { get; } = new();

    public IBoard Board => Fake;

    public bool HasCamera => true;

    public int Confirmed { get; private set; }

    public bool Declines { get; set; }

    public Task Confirm()
    {
        Confirmed++;
        return Declines ? throw new CancelledByPerson() : Task.CompletedTask;
    }

    public string NewFolder() => Directory.CreateDirectory(Path.Combine(dir, "n" + ++_folders)).FullName;

    public int Ended { get; private set; }

    public void GroupEnded() => Ended++;

    public string Model => "PC";

    public string Version => "0.7.0";
}

internal sealed class FakeClock : TimeProvider
{
    private readonly List<Timer> _timers = [];
    private long _now = 1;

    public override long GetTimestamp() => _now;

    public override long TimestampFrequency => 1000;

    public IEnumerable<TimeSpan> Waiting => _timers.Where(t => t.Live).Select(t => t.Due);

    public void Passes(TimeSpan time) => _now += (long)time.TotalMilliseconds;

    public void Rings() => _timers.Where(t => t.Live).ToList().ForEach(t => t.Ring());

    public override ITimer CreateTimer(TimerCallback callback, object? state, TimeSpan dueTime, TimeSpan period)
    {
        var timer = new Timer(callback, dueTime);
        _timers.Add(timer);
        return timer;
    }

    private sealed class Timer(TimerCallback callback, TimeSpan due) : ITimer
    {
        public bool Live { get; private set; } = true;

        public TimeSpan Due => due;

        public void Ring()
        {
            Live = false;
            callback(null);
        }

        public bool Change(TimeSpan dueTime, TimeSpan period) => true;

        public void Dispose() => Live = false;

        public ValueTask DisposeAsync()
        {
            Live = false;
            return ValueTask.CompletedTask;
        }
    }
}

internal sealed class FakeNet : HttpMessageHandler
{
    public List<string> Posted { get; } = [];

    public Queue<Func<HttpResponseMessage>> Answers { get; } = [];

    protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
    {
        Posted.Add($"{request.RequestUri} {await request.Content!.ReadAsStringAsync(cancellationToken)}");
        return Answers.Dequeue()();
    }
}

/// <summary>What the app does itself where no service and no helper is: the clipboard, the person's yes, the posts of bug reports.</summary>
[TestClass]
public sealed class AloneEngineTests
{
    private readonly string _dir = Directory.CreateTempSubdirectory("cbb-test-alone").FullName;
    private readonly FakeEngine _inner = new();
    private readonly FakeClock _clock = new();
    private readonly FakeNet _net = new();
    private readonly List<string> _log = [];
    private FakeSurroundings _around = null!;
    private AloneEngine _engine = null!;
    private ulong _place = 10;

    /// <summary>The posts of bug reports that wait.</summary>
    private readonly HostBugOutboxResult _outbox = new();

    [TestInitialize]
    public void Begin()
    {
        _around = new FakeSurroundings(_dir);
        _inner.Answer = r => r.OpCase switch
        {
            Request.OpOneofCase.HostBugOutbox => new Response { HostBugOutbox = _outbox.Clone() },
            Request.OpOneofCase.ClipSend => new Response { ClipSend = new ClipSendResult { Copy = new Copy { Place = ++_place } } },
            Request.OpOneofCase.ClipSendMedia => new Response { ClipSendMedia = new ClipSendMediaResult { Copy = new Copy { Place = ++_place } } },
            _ => null,
        };
        _engine = new AloneEngine(_inner, _around, _log.Add, _net, _clock);
        _engine.Start(_ => { });
        CollectionAssert.AreEqual((Request.OpOneofCase[])[Request.OpOneofCase.HostAbilities, Request.OpOneofCase.HostBugOutbox], Ops.ToList());
        // A group that opens sleeps until the app says that it is there, which is once.
        Says(Group(root: false));
        Says(Group(root: false));
        Assert.AreEqual(1, Ops.Count(o => o == Request.OpOneofCase.HostResume));
        _inner.Asked.Clear();
    }

    [TestCleanup]
    public async Task End()
    {
        await _engine.DisposeAsync();
        Assert.IsEmpty(Directory.GetDirectories(_dir));
        Directory.Delete(_dir, recursive: true);
        _net.Dispose();
    }

    private static AppState Group(bool root, bool off = false) => new()
    {
        Engine = new EngineStatusResult { Group = "g" }, Standing = new Standing { SyncOff = off }, Devices = { new Device { Self = true, Root = root } },
    };

    private void Says(AppState state) => _inner.Says(state);

    private void Comes(Copy copy) => _inner.Say(new EngineSays.Came(new Event { ClipArrived = copy }));

    /// <summary>What goes by a file takes a moment.</summary>
    private static async Task Until(Func<bool> done)
    {
        for (int i = 0; !done(); i++)
        {
            Assert.IsLessThan(2000, i);
            await Task.Delay(5);
        }
    }

    private bool NoFolders => !Directory.EnumerateDirectories(_dir).Any();

    private IEnumerable<Request.OpOneofCase> Ops => _inner.Asked.Select(r => r.OpCase);

    [TestMethod]
    public async Task ACopyGoesToTheGroup()
    {
        _around.Fake.Copies(new BoardItem("hello"));
        Assert.AreEqual("hello", _inner.Asked.Single().ClipSend.Text);
        Assert.IsFalse(_inner.Asked.Single().ClipSend.Secret);
        _inner.Asked.Clear();
        _around.Fake.Copies(new BoardItem("bold", Html: "<b>bold</b>"));
        var part = _inner.Asked.Single().ClipSendMedia.Parts.Single();
        Assert.AreEqual(("bold", "text/html", "<b>bold</b>", ""), (_inner.Asked.Single().ClipSendMedia.Text, part.Type, part.Data.ToStringUtf8(), part.File));
        _inner.Asked.Clear();
        _around.Fake.Copies(new BoardItem("", Image: [1, 2, 3], ImageType: "image/png"));
        part = _inner.Asked.Single().ClipSendMedia.Parts.Single();
        Assert.AreEqual(("image/png", "image.png", 3ul), (part.Type, part.Path, part.Size));
        _inner.Asked.Clear();
        // A big one goes by a file, which is there while it is read and then no more.
        int size = 0;
        var answer = _inner.Answer;
        _inner.Answer = r =>
        {
            size = r.ClipSendMedia is { } m ? File.ReadAllBytes(m.Parts[0].File).Length : size;
            return answer(r);
        };
        _around.Fake.Copies(new BoardItem("", Image: new byte[3 << 20], ImageType: "image/bmp"));
        await Until(() => size > 0 && NoFolders);
        Assert.AreEqual(3 << 20, size);
        Assert.IsEmpty(_log);
    }

    /// <summary>What a password manager marked, an empty clipboard, and all of it while sync is off or there is no group.</summary>
    [TestMethod]
    public void WhatStaysOnThisComputer()
    {
        _around.Fake.Copies(new BoardItem("password", Secret: true));
        _around.Fake.Copies(new BoardItem(""));
        _around.Fake.Copies(null);
        Says(Group(root: false, off: true));
        _around.Fake.Copies(new BoardItem("off"));
        Comes(new Copy { Kind = CopyKind.Text, Text = "x", Place = 99 });
        Says(new AppState());
        _around.Fake.Copies(new BoardItem("alone"));
        Assert.IsEmpty(_inner.Asked);
        Assert.IsEmpty(_around.Fake.Wrote);
        Assert.AreEqual(1, _around.Ended);
    }

    [TestMethod]
    public void ACopyThatCameGoesIntoTheClipboard()
    {
        var id = ByteString.CopyFrom(7);
        Comes(new Copy { Id = id, Kind = CopyKind.Text, Text = "from the Mac", Place = 20 });
        Assert.AreEqual(new BoardItem("from the Mac"), _around.Fake.Wrote.Single());
        Assert.AreEqual(id, _inner.Asked.Single().ClipTook.Copy);
        Assert.IsEmpty(_clock.Waiting);
        // An older one, one that this device may not read, and files do not.
        Comes(new Copy { Kind = CopyKind.Text, Text = "older", Place = 19 });
        Comes(new Copy { Kind = CopyKind.Text, Unread = true, Place = 21 });
        Comes(new Copy { Kind = CopyKind.Files, Place = 22 });
        Comes(new Copy { Kind = CopyKind.SecretHidden, Place = 23 });
        Assert.HasCount(1, _around.Fake.Wrote);
        // One that this computer sent meanwhile is newer.
        _place = 29;
        _around.Fake.Copies(new BoardItem("mine"));
        Comes(new Copy { Kind = CopyKind.Text, Text = "late", Place = 25 });
        Assert.HasCount(1, _around.Fake.Wrote);
    }

    [TestMethod]
    public void ASecretLeavesTheClipboardWhenItsTimeEnds()
    {
        Comes(new Copy { Kind = CopyKind.Secret, Text = "1234", TtlMs = 60_000, AgeMs = 10_000, Place = 20 });
        Assert.AreEqual(new BoardItem("1234", Secret: true), _around.Fake.Wrote.Single());
        Assert.AreEqual(TimeSpan.FromSeconds(50), _clock.Waiting.Single());
        _clock.Rings();
        Assert.AreEqual(1, _around.Fake.Cleared);
        // A newer copy takes its place, and nothing clears that one.
        Comes(new Copy { Kind = CopyKind.Secret, Text = "5678", Place = 21 });
        Assert.AreEqual(TimeSpan.FromSeconds(60), _clock.Waiting.Single());
        Comes(new Copy { Kind = CopyKind.Text, Text = "plain", Place = 22 });
        Assert.IsEmpty(_clock.Waiting);
        Comes(new Copy { Kind = CopyKind.Secret, Text = "old", TtlMs = 1000, AgeMs = 5000, Place = 23 });
        Assert.AreEqual(TimeSpan.FromSeconds(1), _clock.Waiting.Single());
    }

    [TestMethod]
    public async Task APictureAndAFormattingCome()
    {
        var media = new ClipMediaResult();
        var answer = _inner.Answer;
        Error? fails = null;
        _inner.Answer = r =>
        {
            if (r.ClipMedia is not { } m)
            {
                return answer(r);
            }
            Directory.CreateDirectory(m.Into);
            File.WriteAllBytes(Path.Combine(m.Into, "0"), [9, 8]);
            var got = media.Clone();
            got.Parts.Where(p => p.File.Length > 0).ToList().ForEach(p => p.File = Path.Combine(m.Into, "0"));
            return fails is null ? new Response { ClipMedia = got } : new Response { Error = fails };
        };
        Copy Of(ulong place) => new() { Kind = CopyKind.Media, Text = "words", Place = place, Media = { new MediaPart { Type = "x" } } };
        media.Parts.Add(new MediaPart { Type = "image/png", File = "0" });
        Comes(Of(20));
        await Until(() => _around.Fake.Wrote.Count == 1);
        CollectionAssert.AreEqual((byte[])[9, 8], _around.Fake.Wrote[^1].Image);
        media.Parts[0] = new MediaPart { Type = "text/html", Data = ByteString.CopyFromUtf8("<i>words</i>") };
        Comes(Of(21));
        await Until(() => _around.Fake.Wrote.Count == 2);
        Assert.AreEqual(new BoardItem("words", "<i>words</i>"), _around.Fake.Wrote[^1]);
        // The text alone when the rest does not come.
        fails = new Error { Code = "clip/gone" };
        Comes(Of(22));
        await Until(() => _around.Fake.Wrote.Count == 3);
        Assert.AreEqual(new BoardItem("words"), _around.Fake.Wrote[^1]);
        StringAssert.Contains(_log[0], "formatting");
        var none = Of(23);
        none.Text = "";
        Comes(none);
        await Until(() => _log.Count == 2 && NoFolders);
        Assert.HasCount(3, _around.Fake.Wrote);
    }

    // MARK: The person

    [TestMethod]
    public async Task AChangeOfTheGroupAsksForAYesThatCountsForAWhile()
    {
        var change = new Request { AwayServer = new AwayServer() };
        await _engine.Call(change);
        await _engine.Call(change);
        Assert.AreEqual(1, _around.Confirmed);
        _clock.Passes(TimeSpan.FromSeconds(31));
        _around.Declines = true;
        _inner.Asked.Clear();
        await Assert.ThrowsExactlyAsync<CancelledByPerson>(() => _engine.Call(change));
        Assert.IsEmpty(_inner.Asked);
        // Reading needs none, and it says how things stand.
        _inner.State = Group(root: true);
        await _engine.Call(new Request { StateGet = new StateGet() });
        await _engine.Call(new Request { AdminsMake = new AdminsMake() });
        Assert.AreEqual(2, _around.Confirmed);
    }

    /// <summary>On the main device the key of the group's owner asks by itself; a command to another device asks everywhere.</summary>
    [TestMethod]
    public void WhatAsks()
    {
        static (bool Member, bool Main) Of(Request r) => (AloneEngine.Asks(r, root: false), AloneEngine.Asks(r, root: true));
        static Request Open(ProcessOpen o) => new() { ProcessOpen = o };
        Assert.AreEqual((false, false), Of(new Request { StateGet = new StateGet() }));
        Assert.AreEqual((false, false), Of(Open(new ProcessOpen { CreateGroup = new() })));
        Assert.AreEqual((false, false), Of(Open(new ProcessOpen { ChangeRoot = new() })));
        Assert.AreEqual((false, false), Of(Open(new ProcessOpen { Join = new() })));
        Assert.AreEqual((true, false), Of(Open(new ProcessOpen { AddDevice = new() })));
        Assert.AreEqual((false, false), Of(Open(new ProcessOpen { AddDevice = new(), Replaces = "p1" })));
        Assert.AreEqual((false, false), Of(new Request { GroupLeave = new GroupLeave() }));
        Assert.AreEqual((true, false), Of(new Request { GroupLeave = new GroupLeave { Close = true } }));
        Assert.AreEqual((true, false), Of(new Request { MembersRemove = new MembersRemove() }));
        Assert.AreEqual((true, true), Of(new Request { DevicesDisplayName = new DevicesDisplayName() }));
        Assert.AreEqual((true, true), Of(new Request { CommandSend = new CommandSend { Paste = new() } }));
        Assert.AreEqual((false, false), Of(new Request { CommandSend = new CommandSend { Attest = new() } }));
    }

    [TestMethod]
    public async Task WhatTheSystemSaysGoesToTheEngine()
    {
        await _engine.Sleeps(true);
        await _engine.Sleeps(false);
        await _engine.NetworkChanged();
        CollectionAssert.AreEqual((Request.OpOneofCase[])
            [Request.OpOneofCase.HostPause, Request.OpOneofCase.HostResume, Request.OpOneofCase.HostNetwork, Request.OpOneofCase.HostBugOutbox], Ops.ToList());
        _inner.Answer = _ => throw new InvalidOperationException("odd");
        await _engine.Sleeps(true);
        // In no group there is nothing to put to sleep.
        Says(new AppState());
        await _engine.Sleeps(true);
        StringAssert.Contains(_log.Single(), "odd");
    }

    // MARK: The bug reports

    [TestMethod]
    public async Task AReportGoesOnlyAfterThePersonsYes()
    {
        _inner.Say(new EngineSays.Came(new Event { EngineBug = new Error { Code = "engine/panic", Details = "line 7" } }));
        var report = _inner.Asked.First(r => r.EngineBugReport is not null).EngineBugReport;
        Assert.AreEqual(("panic", "engine/panic", "PC", "0.7.0"), (report.Kind, report.Error.Code, report.Model, report.Build));
        Assert.IsEmpty(_net.Posted);

        _outbox.Posts.Add(new HostBugOutboxResult.Types.Post { Fingerprint = "f1", Url = "https://bugs.example/1", Body = ByteString.CopyFromUtf8("{}") });
        _outbox.Posts.Add(new HostBugOutboxResult.Types.Post { Fingerprint = "f2", Url = "https://bugs.example/2", Body = ByteString.CopyFromUtf8("[]") });
        _outbox.Posts.Add(new HostBugOutboxResult.Types.Post { Fingerprint = "f3", Url = "https://bugs.example/3", Body = ByteString.CopyFromUtf8("3") });
        _net.Answers.Enqueue(() => new HttpResponseMessage(HttpStatusCode.OK) { Content = new StringContent("""{"fixed_in":"0.7.1"}""") });
        _net.Answers.Enqueue(() => throw new HttpRequestException("no network"));
        _net.Answers.Enqueue(() => new HttpResponseMessage(HttpStatusCode.BadRequest) { Content = new StringContent("what?") });
        await _engine.Call(new Request { EngineBugAnswer = new EngineBugAnswer { Allow = true } });
        CollectionAssert.AreEqual((string[])["https://bugs.example/1 {}", "https://bugs.example/2 []", "https://bugs.example/3 3"], _net.Posted);
        CollectionAssert.AreEqual((string[])["f1 True 0.7.1", "f2 False ", "f3 False "],
            _inner.Asked.Select(r => r.HostBugSent).OfType<HostBugSent>().Select(s => $"{s.Fingerprint} {s.Ok} {s.FixedIn}").ToList());
    }
}
