// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;

namespace Cbb.Engines;

/// <summary>
/// The engine behind the app API (docs/api.md, "Engines"): the one in the
/// service, or the one inside the app. The screens do not know which: they
/// read <c>engine.hello</c> and hide what its capabilities lack.
/// </summary>
public interface IEngine : IAsyncDisposable
{
    /// <summary>
    /// Sends the operation and gives its answer, after the system's question
    /// where one is needed. An error answer throws <see cref="EngineError"/>,
    /// a question that the person closed <see cref="CancelledByPerson"/>.
    /// </summary>
    Task<Response> Call(Request request);

    /// <summary>
    /// Begins the engine and its events. They come on any thread, in their
    /// order; the ones of the engine begin after <see cref="EngineSays.Back"/>.
    /// </summary>
    void Start(Action<EngineSays> says);
}

/// <summary>What an engine says by itself.</summary>
public abstract record EngineSays
{
    /// <summary>It is there, for the first time or again.</summary>
    public sealed record Back : EngineSays;

    /// <summary>It is out of reach; said again after each try that did not reach it.</summary>
    public sealed record Gone(Exception? Why) : EngineSays;

    public sealed record Came(Event Event) : EngineSays;
}

public static class EngineCalls
{
    /// <summary>Gives what <paramref name="pick"/> takes of the answer, which must have it.</summary>
    public static async Task<T> Ask<T>(this IEngine engine, Request request, Func<Response, T?> pick) where T : class =>
        pick(await engine.Call(request))
        ?? throw new EngineError("engine/answer", Error.Types.Kind.Bug, "The engine answered something else.", request.OpCase.ToString());
}

/// <summary>Which operations only read, and so need no yes of the person.</summary>
public static class Operations
{
    public static bool Reads(Request.OpOneofCase op) => op is
        Request.OpOneofCase.EngineHello or Request.OpOneofCase.EngineStatus or Request.OpOneofCase.EngineBug
        or Request.OpOneofCase.DevicesList or Request.OpOneofCase.DevicesView or Request.OpOneofCase.DevicesWhy
        or Request.OpOneofCase.GroupSnapshot or Request.OpOneofCase.GroupNotices or Request.OpOneofCase.AwayStatus
        or Request.OpOneofCase.ClipCurrent or Request.OpOneofCase.ClipFiles or Request.OpOneofCase.ActionsList
        or Request.OpOneofCase.ProcessNext or Request.OpOneofCase.ProcessReadInvite or Request.OpOneofCase.ProcessClose
        or Request.OpOneofCase.HostAdminConfirm or Request.OpOneofCase.StateWatch or Request.OpOneofCase.StateGet
        or Request.OpOneofCase.SettingsGet;

    /// <summary>
    /// How long an answer may take; null for as long as it takes. A read
    /// answers at once, but <c>process.next</c> waits for the process, and
    /// what changes the group may wait for another device.
    /// </summary>
    public static TimeSpan? Patience(Request.OpOneofCase op) =>
        op != Request.OpOneofCase.ProcessNext && Reads(op) ? TimeSpan.FromSeconds(10) : null;
}
