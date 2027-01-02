// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text;
using System.Text.Json;
using Cbb.Api.V1;
using Google.Protobuf;

namespace Cbb.Engines;

/// <summary>What the clipboard of the system holds.</summary>
/// <param name="Html">Its formatting, for a text.</param>
/// <param name="Image">A whole file of an image, of the type <paramref name="ImageType"/>.</param>
/// <param name="Secret">Marked as one: the system's history and other programs skip it.</param>
public sealed record BoardItem(string Text, string Html = "", byte[]? Image = null, string ImageType = "", bool Secret = false);

public interface IBoard
{
    /// <summary>A person or a program copied something; what this app wrote is not said.</summary>
    event Action? Copied;

    /// <summary>Null when it holds nothing of what goes to the group.</summary>
    Task<BoardItem?> Read();

    Task Write(BoardItem item);

    /// <summary>Empties it, if it still holds what this app wrote last.</summary>
    Task ClearIfUnchanged();
}

/// <summary>What the system gives to an engine without a service, besides its keys.</summary>
public interface ISurroundings
{
    IBoard Board { get; }

    bool HasCamera { get; }

    /// <summary>The person confirms at the computer what changes the group. Throws <see cref="CancelledByPerson"/> when they do not.</summary>
    Task Confirm();

    /// <summary>A new folder for the files of one copy; the caller removes it.</summary>
    string NewFolder();

    /// <summary>This device is in no group any more: the keys of its owner go.</summary>
    void GroupEnded();

    /// <summary>The model of the computer, for a bug report.</summary>
    string Model { get; }

    string Version { get; }
}

/// <summary>
/// The engine inside the app, and around it what the service and its helper
/// do on a computer that has them: the clipboard, the questions to the person,
/// and the posts of the bug reports (docs/api.md, "The engine inside the app").
/// </summary>
public sealed class AloneEngine : IEngine
{
    /// <summary>A yes of the person counts for so long, as with the service.</summary>
    private static readonly TimeSpan s_yes = TimeSpan.FromSeconds(30);

    /// <summary>More than that of a picture or a formatting goes to the engine by a file.</summary>
    private const int Inline = 1 << 20;

    private const string Html = "text/html";
    private readonly IEngine _inner;
    private readonly ISurroundings _around;
    private readonly Action<string> _log;
    private readonly HttpMessageHandler? _http;
    private readonly TimeProvider _time;
    private readonly SemaphoreSlim _board = new(1, 1), _question = new(1, 1), _posts = new(1, 1);
    private Standing _standing = new();
    private bool _inGroup, _root;
    private long _confirmed;
    private ulong _place;
    private ITimer? _expiry;

    public AloneEngine(IEngine inner, ISurroundings around, Action<string> log, HttpMessageHandler? http = null, TimeProvider? time = null)
    {
        (_inner, _around, _log, _http, _time) = (inner, around, log, http, time ?? TimeProvider.System);
        _around.Board.Copied += () => _ = Try("a copy", Copied);
    }

    public void Start(Action<EngineSays> says) => _inner.Start(it =>
    {
        says(it);
        switch (it)
        {
            case EngineSays.Back:
                _ = Try("the start", Begin);
                break;
            case EngineSays.Came { Event: { } e }:
                Came(e);
                break;
            default:
                break;
        }
    });

    private async Task Begin()
    {
        await _inner.Call(new Request { HostAbilities = new HostAbilities { Camera = _around.HasCamera } }).ConfigureAwait(false);
        await PostBugs().ConfigureAwait(false);
    }

    private void Came(Event e)
    {
        switch (e.EventCase)
        {
            case Event.EventOneofCase.ClipArrived:
                _ = Try("a copy that came", () => Arrived(e.ClipArrived));
                break;
            case Event.EventOneofCase.ClipStanding:
                _standing = e.ClipStanding;
                break;
            case Event.EventOneofCase.StateChanged:
                State(e.StateChanged);
                break;
            case Event.EventOneofCase.EngineBug:
                _ = Try("the bug report", () => Report(e.EngineBug));
                break;
            default:
                break;
        }
    }

    private void State(AppState state)
    {
        bool was = _inGroup;
        _inGroup = state.Engine is { Group.Length: > 0 };
        _root = _inGroup && state.Devices.Any(d => d is { Self: true, Root: true });
        if (!was && _inGroup)
        {
            // A group that opens, at the start or later, sleeps until the app says that it is there.
            _ = Sleeps(false);
        }

        _standing = state.Standing ?? _standing;
        if (was && !_inGroup)
        {
            _around.GroupEnded();
        }
    }

    /// <summary>What goes wrong here is no answer to the person, so the log has it.</summary>
    private async Task Try(string what, Func<Task> work)
    {
        try
        {
            await work().ConfigureAwait(false);
        }
        catch (Exception e)
        {
            _log($"{what}: {e}");
        }
    }

    // MARK: The person

    public async Task<Response> Call(Request request)
    {
        if (Asks(request, _root))
        {
            await Confirm().ConfigureAwait(false);
        }
        var answer = await _inner.Call(request).ConfigureAwait(false);
        if (request.OpCase == Request.OpOneofCase.StateGet && answer.State is { } state)
        {
            State(state);
        }
        if (request.EngineBugAnswer is { Allow: true })
        {
            _ = Try("the bug report", PostBugs);
        }
        return answer;
    }

    /// <summary>
    /// What the person confirms: a change of the group, and a command to
    /// another device. On the main device the key of the group's owner asks
    /// for what it signs, and so the app does not.
    /// </summary>
    public static bool Asks(Request request, bool root) => request.OpCase switch
    {
        // The keys of the owner are made or used, and ask.
        Request.OpOneofCase.ProcessOpen when request.ProcessOpen.KindCase is ProcessOpen.KindOneofCase.CreateGroup or ProcessOpen.KindOneofCase.ChangeRoot
            or ProcessOpen.KindOneofCase.Join => false,
        Request.OpOneofCase.ProcessOpen => !root && request.ProcessOpen.Replaces.Length == 0,
        Request.OpOneofCase.GroupLeave => !root && (request.GroupLeave.Close || request.GroupLeave.WithoutClosing),
        Request.OpOneofCase.MembersRemove or Request.OpOneofCase.AdminsMake or Request.OpOneofCase.AdminsTake or Request.OpOneofCase.MembersKeepCopy => !root,
        Request.OpOneofCase.AdminsAlone or Request.OpOneofCase.AdminsAskAgain or Request.OpOneofCase.GroupLifetimes or Request.OpOneofCase.GroupKeyLevel
            or Request.OpOneofCase.DevicesDisplayName or Request.OpOneofCase.AwayServer => true,
        Request.OpOneofCase.CommandSend => request.CommandSend.CommandCase != CommandSend.CommandOneofCase.Attest,
        _ => false,
    };

    private async Task Confirm()
    {
        await _question.WaitAsync().ConfigureAwait(false);
        try
        {
            if (_confirmed != 0 && _time.GetElapsedTime(_confirmed) < s_yes)
            {
                return;
            }
            await _around.Confirm().ConfigureAwait(false);
            _confirmed = _time.GetTimestamp();
        }
        finally
        {
            _question.Release();
        }
    }

    // MARK: The clipboard

    private bool Syncs => _inGroup && !_standing.SyncOff;

    private async Task Copied()
    {
        if (!Syncs)
        {
            return;
        }
        await _board.WaitAsync().ConfigureAwait(false);
        string? folder = null;
        try
        {
            // What a password manager marked stays on this computer.
            if (await _around.Board.Read().ConfigureAwait(false) is not { Secret: false } item)
            {
                return;
            }
            Forget();
            Copy? sent;
            if (item.Image is null && (item.Html.Length == 0 || item.Text.Length == 0))
            {
                if (item.Text.Length == 0)
                {
                    return;
                }
                sent = (await _inner.Call(new Request { ClipSend = new ClipSend { Text = item.Text } }).ConfigureAwait(false)).ClipSend?.Copy;
            }
            else
            {
                string type = item.Image is null ? Html : item.ImageType;
                byte[] bytes = item.Image ?? Encoding.UTF8.GetBytes(item.Html);
                var part = new MediaPart { Type = type, Path = item.Image is null ? "" : "image." + type.Split('/')[^1], Size = (ulong)bytes.Length };
                if (bytes.Length <= Inline)
                {
                    part.Data = ByteString.CopyFrom(bytes);
                }
                else
                {
                    folder = _around.NewFolder();
                    part.File = Path.Combine(folder, "copy");
                    await File.WriteAllBytesAsync(part.File, bytes).ConfigureAwait(false);
                }
                var media = new ClipSendMedia { Text = item.Text };
                media.Parts.Add(part);
                sent = (await _inner.Call(new Request { ClipSendMedia = media }).ConfigureAwait(false)).ClipSendMedia?.Copy;
            }
            _place = Math.Max(_place, sent?.Place ?? 0);
        }
        finally
        {
            _board.Release();
            Drop(folder);
        }
    }

    private async Task Arrived(Copy copy)
    {
        if (copy.Unread || copy.Kind is CopyKind.Files or CopyKind.SecretHidden || _standing.SyncOff)
        {
            return;
        }
        await _board.WaitAsync().ConfigureAwait(false);
        try
        {
            if (copy.Place != 0 && copy.Place < _place)
            {
                // The clipboard has a newer one already.
                return;
            }
            bool secret = copy.Kind == CopyKind.Secret;
            var item = copy.Media.Count == 0 ? new BoardItem(copy.Text, Secret: secret) : await Fetched(copy).ConfigureAwait(false);
            if (item is null)
            {
                return;
            }
            _place = Math.Max(_place, copy.Place);
            Forget();
            await _around.Board.Write(item).ConfigureAwait(false);
            if (secret)
            {
                // It leaves the clipboard when its time in the group ends.
                var left = TimeSpan.FromMilliseconds(Math.Max(1000, (copy.TtlMs == 0 ? 60_000 : (double)copy.TtlMs) - copy.AgeMs));
                _expiry = _time.CreateTimer(_ => _ = Try("giving up a secret", _around.Board.ClearIfUnchanged), null, left, Timeout.InfiniteTimeSpan);
            }
            await _inner.Call(new Request { ClipTook = new ClipTook { Copy = copy.Id } }).ConfigureAwait(false);
        }
        finally
        {
            _board.Release();
        }
    }

    private void Forget()
    {
        _expiry?.Dispose();
        _expiry = null;
    }

    /// <summary>The picture or the formatting of a copy; its text alone when they do not come.</summary>
    private async Task<BoardItem?> Fetched(Copy copy)
    {
        string folder = _around.NewFolder();
        try
        {
            var got = await _inner.Ask(new Request { ClipMedia = new ClipMedia { Copy = copy.Id, Into = Path.Combine(folder, "parts") } }, r => r.ClipMedia).ConfigureAwait(false);
            async Task<byte[]> Bytes(MediaPart part) => part.File.Length > 0 ? await File.ReadAllBytesAsync(part.File).ConfigureAwait(false) : part.Data.ToByteArray();
            if (got.Parts.FirstOrDefault(p => p.Type.StartsWith("image/", StringComparison.Ordinal)) is { } image)
            {
                return new BoardItem(copy.Text, Image: await Bytes(image).ConfigureAwait(false), ImageType: image.Type);
            }
            if (got.Parts.FirstOrDefault(p => p.Type == Html) is { } html)
            {
                return new BoardItem(copy.Text, Encoding.UTF8.GetString(await Bytes(html).ConfigureAwait(false)));
            }
        }
        catch (Exception e) when (e is EngineError or IOException or UnauthorizedAccessException)
        {
            _log("the picture or the formatting of a copy: " + e);
        }
        finally
        {
            Drop(folder);
        }
        return copy.Text.Length > 0 ? new BoardItem(copy.Text) : null;
    }

    private void Drop(string? folder)
    {
        try
        {
            if (folder is not null)
            {
                Directory.Delete(folder, recursive: true);
            }
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            _log("a folder of the app stays: " + e.Message);
        }
    }

    // MARK: What the system says

    /// <summary>The computer goes to sleep, or woke.</summary>
    public Task Sleeps(bool now) => !_inGroup ? Task.CompletedTask : Try("the sleep", () => _inner.Call(now ? new Request { HostPause = new HostPause() } : new Request { HostResume = new HostResume() }));

    /// <summary>Another network, or other addresses.</summary>
    public Task NetworkChanged() => Try("another network", async () =>
    {
        await _inner.Call(new Request { HostNetwork = new HostNetwork() }).ConfigureAwait(false);
        await PostBugs().ConfigureAwait(false);
    });

    // MARK: The bug reports

    private async Task Report(Error bug)
    {
        _log($"the engine broke: {bug.Code}: {bug.Details}");
        await _inner.Call(new Request
        {
            EngineBugReport = new EngineBugReport
            {
                Kind = "panic", Error = bug, App = "tray", Build = _around.Version, Model = _around.Model,
                Arch = System.Runtime.InteropServices.RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant(),
            },
        }).ConfigureAwait(false);
        await PostBugs().ConfigureAwait(false);
    }

    /// <summary>Posts the reports that the person allowed; one that does not go waits for the next time.</summary>
    private async Task PostBugs()
    {
        await _posts.WaitAsync().ConfigureAwait(false);
        try
        {
            var box = await _inner.Ask(new Request { HostBugOutbox = new HostBugOutbox() }, r => r.HostBugOutbox).ConfigureAwait(false);
            if (box.Posts.Count == 0)
            {
                return;
            }
            using var client = _http is null ? new HttpClient() : new HttpClient(_http, disposeHandler: false);
            client.Timeout = TimeSpan.FromSeconds(30);
            foreach (var post in box.Posts)
            {
                var sent = new HostBugSent { Fingerprint = post.Fingerprint };
                try
                {
                    using var body = new ByteArrayContent(post.Body.ToByteArray());
                    body.Headers.ContentType = new("application/json");
                    using var answer = await client.PostAsync(new Uri(post.Url), body).ConfigureAwait(false);
                    (sent.Ok, sent.FixedIn) = (answer.IsSuccessStatusCode, FixedIn(await answer.Content.ReadAsStringAsync().ConfigureAwait(false)));
                }
                catch (Exception e) when (e is HttpRequestException or TaskCanceledException)
                {
                    _log("a bug report did not go: " + e.Message);
                }
                await _inner.Call(new Request { HostBugSent = sent }).ConfigureAwait(false);
            }
        }
        finally
        {
            _posts.Release();
        }
    }

    private static string FixedIn(string answer)
    {
        try
        {
            using var json = JsonDocument.Parse(answer);
            return json.RootElement.ValueKind == JsonValueKind.Object && json.RootElement.TryGetProperty("fixed_in", out var v) ? v.GetString() ?? "" : "";
        }
        catch (Exception e) when (e is JsonException or InvalidOperationException)
        {
            return "";
        }
    }

    public async ValueTask DisposeAsync()
    {
        Forget();
        await _inner.DisposeAsync().ConfigureAwait(false);
    }
}
