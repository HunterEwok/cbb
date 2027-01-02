// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using Cbb.Api.V1;
using Google.Protobuf;

namespace Cbb.Engines;

/// <summary>What the system does for an engine inside the app (docs/api.md, "The engine inside the app").</summary>
public interface IInsideHost
{
    /// <summary>A line for the log.</summary>
    void Log(string line);

    /// <summary>Whether this device has a key of its hardware that the person confirms, so that it may make a group.</summary>
    bool KeepsOwnerKeys { get; }

    /// <summary>
    /// Seals the keys of the group owner with a new key of the hardware, or
    /// opens them with the one that sealed them, once the person confirms.
    /// Throws <see cref="CancelledByPerson"/> when they did not, and
    /// <see cref="KeyNotFoundException"/> when the hardware has no such key
    /// any more.
    /// </summary>
    byte[] OwnerKeys(bool open, ReadOnlySpan<byte> bytes);

    /// <summary>Sends an APDU to the YubiKey and gives its answer; null when the card left.</summary>
    byte[]? Transmit(ReadOnlySpan<byte> apdu);
}

/// <summary>
/// The engine inside the app: the core's library <c>cbb_ffi</c>. It works
/// while the app runs, which has no service on the computer.
/// </summary>
public sealed class InsideEngine : IEngine
{
    /// <summary>What this app shows and does beside the engine (docs/api.md, "The engine inside the app").</summary>
    public static IReadOnlyList<string> Host { get; } = ["media.receive", "recovery.card"];

    private readonly Func<EngineConfig> _config;
    private readonly IInsideHost _host;
    private readonly GCHandle _self;
    private readonly TaskCompletionSource<nint> _engine = new(TaskCreationOptions.RunContinuationsAsynchronously);
    private Action<EngineSays> _says = _ => { };
    private ulong _last;

    /// <summary>The events that came while the engine opened, before anybody heard that it is there; null after that.</summary>
    private List<Event>? _early = [];

    /// <param name="config">What the engine opens with, read anew at each try: the key store may answer later.</param>
    public InsideEngine(Func<EngineConfig> config, IInsideHost host)
    {
        (_config, _host) = (config, host);
        // The core may call until the process ends, also after the engine closed.
        _self = GCHandle.Alloc(this);
    }

    /// <summary>The pause between two tries to open the engine, as while the key store does not answer.</summary>
    public TimeSpan Pause { get; init; } = TimeSpan.FromSeconds(5);

    public void Start(Action<EngineSays> says)
    {
        _says = says;
        _ = Task.Run(async () =>
        {
            while (!_engine.Task.IsCompleted)
            {
                EngineError why;
                try
                {
                    nint engine = Open(_config());
                    if (!_engine.TrySetResult(engine))
                    {
                        Native.cbb_engine_close(engine);
                        return;
                    }
                    Opened();
                    return;
                }
                catch (EngineError e)
                {
                    why = e;
                }
                catch (Exception e)
                {
                    why = new EngineError("host/engine", Error.Types.Kind.Failed, "The engine did not start.", e.ToString());
                }
                says(new EngineSays.Gone(why));
                await Task.Delay(Pause).ConfigureAwait(false);
            }
        });
    }

    private void Opened()
    {
        lock (_engine)
        {
            _says(new EngineSays.Back());
            _early?.ForEach(e => _says(new EngineSays.Came(e)));
            _early = null;
        }
    }

    private void Came(Event e)
    {
        lock (_engine)
        {
            if (_early is null)
            {
                _says(new EngineSays.Came(e));
            }
            else
            {
                _early.Add(e);
            }
        }
    }

    private unsafe nint Open(EngineConfig config)
    {
        var host = new Native.Host
        {
            Context = GCHandle.ToIntPtr(_self),
            Event = &OnEvent,
            Log = &OnLog,
            Transmit = &OnTransmit,
            Owner = _host.KeepsOwnerKeys ? &OnOwner : null,
        };
        byte[] bytes = config.ToByteArray();
        try
        {
            fixed (byte* p = bytes)
            {
                nint engine = Native.cbb_engine_open(p, (nuint)bytes.Length, &host, out byte* answer, out nuint length);
                var said = Read(Native.Taken(answer, length));
                return engine != 0 ? engine : throw new EngineError(said.Error ?? Nothing());
            }
        }
        finally
        {
            // It has the key of the app's folder.
            CryptographicOperations.ZeroMemory(bytes);
        }
    }

    private static Error Nothing() =>
        new() { Code = "engine/panic", Kind = Error.Types.Kind.Bug, Message = "The core answered nothing.", Details = Native.LastPanic() };

    private static Response Read(byte[] bytes)
    {
        if (bytes.Length == 0)
        {
            throw new EngineError(Nothing());
        }
        try
        {
            return Response.Parser.ParseFrom(bytes);
        }
        catch (InvalidProtocolBufferException e)
        {
            throw new EngineError("engine/answer", Error.Types.Kind.Bug, "The core's bytes do not read.", e.ToString());
        }
    }

    public async Task<Response> Call(Request request)
    {
        nint engine = await _engine.Task.ConfigureAwait(false);
        var r = request.Clone();
        r.Api = 1;
        r.Id = Interlocked.Increment(ref _last);
        // An operation may wait for the network or the person, so it gets a
        // thread of its own, and no other call waits for it.
        var answer = await Task.Factory.StartNew(() => Exchange(engine, r), CancellationToken.None,
            Operations.Patience(r.OpCase) is null ? TaskCreationOptions.LongRunning : TaskCreationOptions.None, TaskScheduler.Default).ConfigureAwait(false);
        return answer.ResultCase != Response.ResultOneofCase.Error ? answer
            : answer.Error.Code == "owner/declined" ? throw new CancelledByPerson()
            : throw new EngineError(answer.Error);
    }

    private static unsafe Response Exchange(nint engine, Request request)
    {
        byte[] bytes = GC.AllocateUninitializedArray<byte>(request.CalculateSize(), pinned: true);
        try
        {
            request.WriteTo(bytes.AsSpan());
            fixed (byte* p = bytes)
            {
                byte* answer = Native.cbb_engine_call(engine, p, (nuint)bytes.Length, out nuint length);
                return Read(Native.Taken(answer, length));
            }
        }
        finally
        {
            CryptographicOperations.ZeroMemory(bytes);
        }
    }

    private static InsideEngine? Self(nint context) => GCHandle.FromIntPtr(context).Target as InsideEngine;

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void OnEvent(nint context, byte* bytes, nuint length)
    {
        var self = Self(context);
        try
        {
            self?.Came(Event.Parser.ParseFrom(new ReadOnlySpan<byte>(bytes, (int)length)));
        }
        catch (Exception e)
        {
            // Nothing may leave a callback of the core.
            self?._host.Log("an event of the engine: " + e);
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void OnLog(nint context, byte* bytes, nuint length) =>
        Self(context)?._host.Log(Encoding.UTF8.GetString(bytes, (int)length));

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int OnTransmit(nint context, byte* apdu, nuint length, byte* output, nuint room, nuint* outputLength)
    {
        var self = Self(context);
        *outputLength = 0;
        try
        {
            if (self?._host.Transmit(new ReadOnlySpan<byte>(apdu, (int)length)) is not { } answer || (nuint)answer.Length > room)
            {
                return 1;
            }
            answer.CopyTo(new Span<byte>(output, (int)room));
            *outputLength = (nuint)answer.Length;
            return 0;
        }
        catch (Exception e)
        {
            self?._host.Log("the YubiKey: " + e.Message);
            return 1;
        }
    }

    /// <summary>The room that the core has for the keys it gets back.</summary>
    private const int OwnerRoom = 512;

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int OnOwner(nint context, int open, byte* bytes, nuint length, byte* output, nuint* outputLength)
    {
        const int did = 0, declined = 1, lost = 2, failed = 3;
        var self = Self(context);
        *outputLength = 0;
        byte[] keys = [];
        try
        {
            keys = self?._host.OwnerKeys(open != 0, new ReadOnlySpan<byte>(bytes, (int)length)) ?? [];
            if (keys.Length is 0 or > OwnerRoom)
            {
                return failed;
            }
            keys.CopyTo(new Span<byte>(output, OwnerRoom));
            *outputLength = (nuint)keys.Length;
            return did;
        }
        catch (CancelledByPerson)
        {
            return declined;
        }
        catch (KeyNotFoundException e)
        {
            self?._host.Log("the owner's keys: " + e.Message);
            return lost;
        }
        catch (Exception e)
        {
            self?._host.Log("the owner's keys: " + e);
            return failed;
        }
        finally
        {
            CryptographicOperations.ZeroMemory(keys);
        }
    }

    public ValueTask DisposeAsync()
    {
        _says = _ => { };
        if (!_engine.TrySetCanceled() && _engine.Task.IsCompletedSuccessfully)
        {
            Native.cbb_engine_close(_engine.Task.Result);
        }
        return ValueTask.CompletedTask;
    }
}
