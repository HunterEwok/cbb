// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Net.Sockets;
using Cbb.Api.V1;
using Google.Protobuf;

namespace Cbb.Engines;

/// <summary>
/// How the system asks the person to confirm an operation that changes the
/// group (<c>host.admin.confirm</c>).
/// </summary>
public interface IConfirm
{
    /// <summary>
    /// Does what <paramref name="how"/> says and gives what goes into
    /// <c>Request.auth</c>; null when the service has to be asked anew, as
    /// after the key of this user was made. Throws
    /// <see cref="CancelledByPerson"/> when the person did not confirm.
    /// </summary>
    Task<string?> Answer(HostAdminConfirmResult how);
}

/// <summary>
/// The engine in the <c>cbb</c> service (docs/api.md, "The engine in the
/// service"): one connection of the control socket a request, and one for
/// the events. Files go as JSON requests, since the service opens no file
/// that a program names.
/// </summary>
public sealed class ServiceEngine(ServiceSocket socket, IConfirm confirm) : IEngine
{
    private readonly CancellationTokenSource _stop = new();
    private ulong _last;
    private Task _events = Task.CompletedTask;

    /// <summary>The longest pause between two tries to reach the service.</summary>
    public TimeSpan LongestPause { get; init; } = TimeSpan.FromSeconds(30);

    public async Task<Response> Call(Request request)
    {
        if (request.OpCase == Request.OpOneofCase.ClipSendMedia)
        {
            await new FileSender(socket).Send(request.ClipSendMedia, _stop.Token).ConfigureAwait(false);
            return new Response { ClipSendMedia = new ClipSendMediaResult() };
        }
        var r = request.Clone();
        if (!Operations.Reads(r.OpCase))
        {
            r.Auth = await Confirm(r).ConfigureAwait(false);
        }
        try
        {
            return await Exchange(r).ConfigureAwait(false);
        }
        catch (EngineError e) when (e.Code == "owner/declined")
        {
            // The question of the security chip, which the service asks.
            throw new CancelledByPerson();
        }
    }

    private async Task<string> Confirm(Request request)
    {
        // Twice at most is a key of the person made on the way.
        for (int asked = 0; asked < 3; asked++)
        {
            var answer = await Exchange(new Request { HostAdminConfirm = new HostAdminConfirm { Request = request.ToByteString() } }, patient: true)
                .ConfigureAwait(false);
            var how = answer.HostAdminConfirm ?? throw new EngineError("engine/answer", Error.Types.Kind.Bug, "The service answered something else.", "host.admin.confirm");
            if (how.Answer is "none" or "kept")
            {
                return "";
            }
            if (await confirm.Answer(how).ConfigureAwait(false) is { } auth)
            {
                return auth;
            }
        }
        throw new EngineError("host/confirm", Error.Types.Kind.Failed, "The system did not confirm it.", "the service asks for a new key again and again");
    }

    /// <summary>One request and its answer. A patient one waits for as long as it takes.</summary>
    private async Task<Response> Exchange(Request request, bool patient = false)
    {
        request.Api = 1;
        request.Id = Interlocked.Increment(ref _last);
        using var stop = CancellationTokenSource.CreateLinkedTokenSource(_stop.Token);
        if (!patient && Operations.Patience(request.OpCase) is { } most)
        {
            stop.CancelAfter(most);
        }
        try
        {
            await using var stream = await socket.Connect(stop.Token).ConfigureAwait(false);
            await stream.WriteAsync(Frames.Write(request), stop.Token).ConfigureAwait(false);
            return Read(await Frames.Read(stream, stop.Token).ConfigureAwait(false));
        }
        catch (OperationCanceledException e) when (!_stop.IsCancellationRequested)
        {
            throw new ServiceAway(ServiceAway.Reason.Broken, $"no answer to {request.OpCase} in time", e);
        }
        catch (Exception e) when (e is IOException or SocketException)
        {
            throw new ServiceAway(ServiceAway.Reason.Broken, e.Message, e);
        }
    }

    private static Response Read(byte[]? frame)
    {
        var answer = Parse(Response.Parser, frame);
        return answer.ResultCase == Response.ResultOneofCase.Error ? throw new EngineError(answer.Error) : answer;
    }

    private static T Parse<T>(MessageParser<T> parser, byte[]? frame) where T : IMessage<T>
    {
        try
        {
            return parser.ParseFrom(frame ?? throw new ServiceAway(ServiceAway.Reason.Broken, "the service closed the connection"));
        }
        catch (InvalidProtocolBufferException e)
        {
            throw new ServiceAway(ServiceAway.Reason.Broken, e.Message, e);
        }
    }

    public void Start(Action<EngineSays> says) => _events = Task.Run(() => Events(says));

    /// <summary>
    /// The events, on a connection that begins again after the service went:
    /// after a second, and less often while it stays away.
    /// </summary>
    private async Task Events(Action<EngineSays> says)
    {
        var pause = TimeSpan.FromSeconds(1);
        while (!_stop.IsCancellationRequested)
        {
            bool there = false;
            Exception? why = null;
            try
            {
                await using var stream = await socket.Connect(_stop.Token).ConfigureAwait(false);
                var subscribe = new Request { Api = 1, Id = Interlocked.Increment(ref _last), EventsSubscribe = new EventsSubscribe() };
                await stream.WriteAsync(Frames.Write(subscribe), _stop.Token).ConfigureAwait(false);
                Read(await Frames.Read(stream, _stop.Token).ConfigureAwait(false));
                there = true;
                pause = TimeSpan.FromSeconds(1);
                says(new EngineSays.Back());
                while (await Frames.Read(stream, _stop.Token).ConfigureAwait(false) is { } frame)
                {
                    says(new EngineSays.Came(Parse(Event.Parser, frame)));
                }
            }
            catch (OperationCanceledException) when (_stop.IsCancellationRequested)
            {
                return;
            }
            catch (Exception e) when (e is ServiceAway or EngineError or IOException or SocketException)
            {
                // The service restarts, or is not installed yet.
                why = e;
            }
            if (there || why is EngineError)
            {
                says(new EngineSays.Gone(why));
            }
            try
            {
                await Task.Delay(pause < LongestPause ? pause : LongestPause, _stop.Token).ConfigureAwait(false);
            }
            catch (OperationCanceledException)
            {
                return;
            }
            pause *= 2;
            pause = pause < LongestPause ? pause : LongestPause;
        }
    }

    public async ValueTask DisposeAsync()
    {
        await _stop.CancelAsync().ConfigureAwait(false);
        await _events.ConfigureAwait(false);
        _stop.Dispose();
    }
}
