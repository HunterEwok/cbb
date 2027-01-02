// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Collections.Concurrent;
using System.Net.Sockets;
using System.Text;
using System.Text.Json.Nodes;
using Cbb.Api.V1;
using Cbb.Engines;
using Google.Protobuf;

namespace Cbb.Tests;

/// <summary>The control socket of a service that says what the test wants.</summary>
internal sealed class FakeService : IDisposable
{
    private readonly string _dir = Directory.CreateTempSubdirectory("cbbt").FullName;
    private readonly CancellationTokenSource _stop = new();
    private readonly Socket _listener;

    /// <param name="serve">Runs for each connection, which closes after it.</param>
    public FakeService(Func<Stream, Task> serve)
    {
        Path = System.IO.Path.Combine(_dir, "s");
        _listener = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
        _listener.Bind(new UnixDomainSocketEndPoint(Path));
        _listener.Listen();
        _ = Task.Run(async () =>
        {
            while (!_stop.IsCancellationRequested)
            {
                var one = await _listener.AcceptAsync(_stop.Token);
                _ = Task.Run(async () =>
                {
                    await using var stream = new NetworkStream(one, ownsSocket: true);
                    await serve(stream);
                });
            }
        });
    }

    public string Path { get; }

    public ServiceSocket Socket => new(Path);

    /// <summary>A service that answers each request of the engine's frames.</summary>
    public static FakeService Of(Func<Request, Response> answer, ConcurrentQueue<Request>? asked = null) => new(async stream =>
    {
        if (await Frames.Read(stream, default) is { } frame)
        {
            var request = Request.Parser.ParseFrom(frame);
            asked?.Enqueue(request);
            var said = answer(request);
            said.Id = request.Id;
            await stream.WriteAsync(Frames.Write(said));
        }
    });

    public void Dispose()
    {
        _stop.Cancel();
        _listener.Dispose();
        _stop.Dispose();
        Directory.Delete(_dir, recursive: true);
    }
}

internal sealed class FakeConfirm(params string?[] answers) : IConfirm
{
    private readonly Queue<string?> _answers = new(answers);

    public List<HostAdminConfirmResult> Asked { get; } = [];

    public Task<string?> Answer(HostAdminConfirmResult how)
    {
        Asked.Add(how);
        return _answers.TryDequeue(out string? answer) ? Task.FromResult(answer) : throw new CancelledByPerson();
    }
}

/// <summary>The engine in the service, over its control socket (docs/api.md, "The engine in the service").</summary>
[TestClass]
public sealed class ServiceEngineTests
{
    private static Response Failed(string code) => new() { Error = new Error { Code = code, Kind = Error.Types.Kind.Refused, Message = "no" } };

    [TestMethod]
    public async Task AReadNeedsNoYes()
    {
        var asked = new ConcurrentQueue<Request>();
        using var service = FakeService.Of(r => new Response { EngineHello = new EngineHelloResult { Version = "1.2.3" } }, asked);
        var confirm = new FakeConfirm();
        await using var engine = new ServiceEngine(service.Socket, confirm);
        var hello = await engine.Ask(new Request { EngineHello = new EngineHello() }, r => r.EngineHello);
        Assert.AreEqual("1.2.3", hello.Version);
        Assert.AreEqual(1u, asked.Single().Api);
        Assert.IsEmpty(confirm.Asked);
        // Another answer than the one asked for.
        Assert.AreEqual("engine/answer", (await Assert.ThrowsExactlyAsync<EngineError>(() => engine.Ask(new Request { EngineHello = new EngineHello() }, r => r.State))).Code);
    }

    [TestMethod]
    public async Task AChangeCarriesTheYesThatTheServiceAskedFor()
    {
        var asked = new ConcurrentQueue<Request>();
        string how = "sign";
        using var service = FakeService.Of(r => r.OpCase == Request.OpOneofCase.HostAdminConfirm
            ? new Response { HostAdminConfirm = new HostAdminConfirmResult { Answer = how } } : new Response { Done = new Done() }, asked);
        // The first time this user gets a key, so the service is asked anew.
        var confirm = new FakeConfirm(null, "signed");
        await using var engine = new ServiceEngine(service.Socket, confirm);
        var change = new Request { AdminsAlone = new AdminsAlone { On = true } };
        await engine.Call(change);
        Assert.AreEqual("signed", asked.Last().Auth);
        Assert.HasCount(3, asked);
        Assert.AreEqual(change.AdminsAlone, Request.Parser.ParseFrom(asked.First().HostAdminConfirm.Request).AdminsAlone);
        Assert.AreEqual("", change.Auth);
        // The person closed the question: the change is not sent.
        await Assert.ThrowsExactlyAsync<CancelledByPerson>(() => engine.Call(change));
        Assert.HasCount(4, asked);
        how = "kept";
        await engine.Call(change);
        Assert.AreEqual("", asked.Last().Auth);
        how = "register";
        await using var again = new ServiceEngine(service.Socket, new FakeConfirm(null, null, null, null));
        Assert.AreEqual("host/confirm", (await Assert.ThrowsExactlyAsync<EngineError>(() => again.Call(change))).Code);
    }

    [TestMethod]
    public async Task WhatTheServiceRefuses()
    {
        string code = "rights/admin";
        using var service = FakeService.Of(r => r.OpCase == Request.OpOneofCase.HostAdminConfirm
            ? new Response { HostAdminConfirm = new HostAdminConfirmResult { Answer = "none" } } : Failed(code));
        await using var engine = new ServiceEngine(service.Socket, new FakeConfirm());
        var change = new Request { GroupLeave = new GroupLeave() };
        Assert.AreEqual("rights/admin", (await Assert.ThrowsExactlyAsync<EngineError>(() => engine.Call(change))).Code);
        code = "owner/declined";
        await Assert.ThrowsExactlyAsync<CancelledByPerson>(() => engine.Call(change));
        using var odd = FakeService.Of(_ => new Response { Done = new Done() });
        await using var other = new ServiceEngine(odd.Socket, new FakeConfirm());
        Assert.AreEqual("engine/answer", (await Assert.ThrowsExactlyAsync<EngineError>(() => other.Call(change))).Code);
    }

    [TestMethod]
    public async Task AServiceThatIsNotThereOrBreaks()
    {
        var read = new Request { EngineHello = new EngineHello() };
        static async Task<ServiceAway> Away(ServiceSocket socket, Request request)
        {
            await using var engine = new ServiceEngine(socket, new FakeConfirm());
            return await Assert.ThrowsExactlyAsync<ServiceAway>(() => engine.Call(request));
        }
        Assert.AreEqual(ServiceAway.Reason.NotRunning, (await Away(new ServiceSocket("/nowhere/at/all"), read)).Why);
        Assert.AreEqual(ServiceAway.Reason.NotRunning, (await Away(new ServiceSocket(new string('x', 500)), read)).Why);
        byte[][] answers =
        [
            // It closes at once, within the length, within a frame, sends one that is too long, and no message.
            [], [0, 0], [0, 0, 0, 9, 1], [0x7f, 0, 0, 0], [0, 0, 0, 3, 0xff, 0xff, 0xff],
        ];
        foreach (byte[] answer in answers)
        {
            using var service = new FakeService(async s =>
            {
                await Frames.Read(s, default);
                await s.WriteAsync(answer);
            });
            Assert.AreEqual(ServiceAway.Reason.Broken, (await Away(service.Socket, read)).Why, Convert.ToHexString(answer));
        }
        // No frame takes it, so it is not sent.
        using var idle = FakeService.Of(_ => new Response());
        Assert.AreEqual(ServiceAway.Reason.Broken, (await Away(idle.Socket, new Request { ProcessReadInvite = new ProcessReadInvite { Invite = new string('x', Frames.Most) } })).Why);
    }

    [TestMethod]
    public void OnlyWhatWaitsForThePersonMayTakeLong()
    {
        Assert.IsNotNull(Operations.Patience(Request.OpOneofCase.StateGet));
        Assert.IsNull(Operations.Patience(Request.OpOneofCase.ProcessNext));
        Assert.IsNull(Operations.Patience(Request.OpOneofCase.GroupLeave));
        Assert.IsFalse(Operations.Reads(Request.OpOneofCase.CommandSend));
    }

    [TestMethod]
    public async Task TheEventsComeAgainAfterTheServiceWent()
    {
        int times = 0;
        using var service = new FakeService(async s =>
        {
            var r = Request.Parser.ParseFrom(await Frames.Read(s, default));
            Assert.AreEqual(Request.OpOneofCase.EventsSubscribe, r.OpCase);
            await s.WriteAsync(Frames.Write(new Response { Id = r.Id, Done = new Done() }));
            await s.WriteAsync(Frames.Write(new Event { StateChanged = new AppState { Revision = (ulong)Interlocked.Increment(ref times) } }));
            if (times > 1)
            {
                // The second connection stays.
                _ = await s.ReadAtLeastAsync(new byte[1], 1, throwOnEndOfStream: false);
            }
        });
        var said = new BlockingCollection<EngineSays>();
        await using (var engine = new ServiceEngine(service.Socket, new FakeConfirm()) { LongestPause = TimeSpan.FromMilliseconds(10) })
        {
            engine.Start(said.Add);
            List<string> all = [];
            while (all.Count < 5)
            {
                Assert.IsTrue(said.TryTake(out var one, TimeSpan.FromSeconds(20)));
                all.Add(one is EngineSays.Came came ? "state " + came.Event.StateChanged.Revision : one.GetType().Name);
            }
            CollectionAssert.AreEqual((string[])["Back", "state 1", "Gone", "Back", "state 2"], all);
        }
        Assert.IsFalse(said.TryTake(out _));

        await using var nowhere = new ServiceEngine(new ServiceSocket("/nowhere"), new FakeConfirm()) { LongestPause = TimeSpan.FromMilliseconds(1) };
        nowhere.Start(said.Add);
        for (int i = 0; i < 3; i++)
        {
            Assert.IsInstanceOfType<ServiceAway>(((EngineSays.Gone)said.Take()).Why);
        }
    }

    [TestMethod]
    public void TheSocketIsWhereTheServiceListens()
    {
        string? was = Environment.GetEnvironmentVariable("CBB_SOCKET");
        try
        {
            Environment.SetEnvironmentVariable("CBB_SOCKET", null);
            StringAssert.EndsWith(ServiceSocket.Default(), Path.Combine("cbb", "run", "control.sock"));
            Environment.SetEnvironmentVariable("CBB_SOCKET", "/other");
            Assert.AreEqual("/other", ServiceSocket.Default());
        }
        finally
        {
            Environment.SetEnvironmentVariable("CBB_SOCKET", was);
        }
    }

    // MARK: Files

    /// <summary>The lines and the bytes that came, until the end of the request.</summary>
    private static async Task<List<string>> Taken(Stream from)
    {
        List<string> all = [];
        while (true)
        {
            var line = new List<byte>();
            byte[] one = new byte[1];
            while (await from.ReadAsync(one) == 1 && one[0] != '\n')
            {
                line.Add(one[0]);
            }
            var json = JsonNode.Parse(Encoding.UTF8.GetString([.. line]))!;
            byte[] payload = new byte[(int)json["len"]!];
            await from.ReadExactlyAsync(payload);
            string args = json["args"]!.ToJsonString();
            all.Add($"{json["op"]} {args} {Encoding.UTF8.GetString(payload)}".TrimEnd());
            if (args == """{"done":true}""")
            {
                return all;
            }
        }
    }

    [TestMethod]
    public async Task FilesGoAsTheirBytes()
    {
        string file = Path.GetTempFileName();
        await File.WriteAllTextAsync(file, "hello");
        var send = new Request { ClipSendMedia = new ClipSendMedia { Device = ByteString.CopyFrom(0xab, 0xcd) } };
        send.ClipSendMedia.Parts.Add(new MediaPart { Path = "box", Dir = true });
        send.ClipSendMedia.Parts.Add(new MediaPart { Path = "box/a.txt", File = file, Size = 5 });
        try
        {
            List<string> got = [];
            string answer = """{"ok":{}}""";
            using var service = new FakeService(async s =>
            {
                got = await Taken(s);
                await s.WriteAsync(Encoding.UTF8.GetBytes(answer + "\n"));
            });
            await using var engine = new ServiceEngine(service.Socket, new FakeConfirm());
            Assert.IsNotNull((await engine.Call(send)).ClipSendMedia);
            CollectionAssert.AreEqual((string[])
            [
                """send_media {"device":"abcd"}""", """part {"part":{"path":"box","dir":true}}""", """part {"part":{"path":"box/a.txt","size":5}}""",
                "data {} hello", """part {"done":true}""",
            ], got);

            async Task<string> Refusal(string with)
            {
                answer = with;
                var e = await Assert.ThrowsExactlyAsync<EngineError>(() => engine.Call(send));
                return $"{e.Code} {e.Error.Kind}";
            }
            Assert.AreEqual("command/no_room Refused", await Refusal("""{"error":"no","why":"no_room"}"""));
            Assert.AreEqual("devices/unknown Failed", await Refusal("""{"error":"no","details":"devices/unknown: x"}"""));
            Assert.AreEqual("service/refused Failed", await Refusal("""{"error":"no","details":7}"""));
            foreach (string broken in (string[])["", "[1]", "{", new string('x', 70_000)])
            {
                answer = broken;
                await Assert.ThrowsExactlyAsync<ServiceAway>(() => engine.Call(send));
            }

            // It refuses midway, and closes before it read them all.
            string big = file + ".big";
            await File.WriteAllBytesAsync(big, new byte[20 << 20]);
            send.ClipSendMedia.Parts[1].File = big;
            send.ClipSendMedia.Parts[1].Size = 20 << 20;
            using var full = new FakeService(async s =>
            {
                await s.WriteAsync(Encoding.UTF8.GetBytes("""{"error":"no","why":"too_large"}""" + "\n"));
                await s.ReadExactlyAsync(new byte[1000]);
            });
            await using var other = new ServiceEngine(full.Socket, new FakeConfirm());
            Assert.AreEqual("command/too_large", (await Assert.ThrowsExactlyAsync<EngineError>(() => other.Call(send))).Code);
            using var gone = new FakeService(s => s.ReadExactlyAsync(new byte[1000]).AsTask());
            await using var third = new ServiceEngine(gone.Socket, new FakeConfirm());
            await Assert.ThrowsExactlyAsync<ServiceAway>(() => third.Call(send));
            File.Delete(big);
            Assert.AreEqual("clip/files", (await Assert.ThrowsExactlyAsync<EngineError>(() => engine.Call(send))).Code);
        }
        finally
        {
            File.Delete(file);
        }
    }
}
