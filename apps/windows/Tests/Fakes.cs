// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Screens;

namespace Cbb.Tests;

/// <summary>A system that only remembers what the app asked of it.</summary>
public sealed class FakeSystem : ISystem
{
    public List<string> Asked { get; } = [];
    public IReadOnlyList<string> Files { get; set; } = [];
    public string? Invitation { get; set; }
    public string Copied { get; private set; } = "";
    public Exception? Breaks { get; set; }

    private void Ask(string what)
    {
        Asked.Add(what);
        if (Breaks is { } e)
        {
            throw e;
        }
    }

    public Task<IReadOnlyList<string>> PickFiles(bool folder)
    {
        Ask(folder ? "folder" : "files");
        return Task.FromResult(Files);
    }

    public Task<string?> PickInvitation()
    {
        Ask("invitation");
        return Task.FromResult(Invitation);
    }

    public Task ShareInvitation(string text)
    {
        Ask("share " + text);
        return Task.CompletedTask;
    }

    public void CopyText(string text) => Copied = text;

    public List<PasteConsent> Consents { get; } = [];

    public void AllowEnter(PasteConsent consent)
    {
        Consents.Add(consent);
        if (Breaks is { } e)
        {
            throw e;
        }
    }

    public List<Allowance> Allows { get; } = [];

    /// <summary>What the administrator says; null allows it.</summary>
    public Exception? Refuses { get; set; }

    public Task<bool> Allow(Allowance what)
    {
        Allows.Add(what);
        return Refuses is { } e ? Task.FromException<bool>(e) : Task.FromResult(true);
    }

    public void Browse(Uri link) => Ask("browse " + link);

    public bool HasCamera { get; set; } = true;

    public bool UpdatesItself { get; set; } = true;

    public Task Update()
    {
        Ask("update");
        return Task.CompletedTask;
    }

    private bool? _signIn = true;

    public bool? OpensAtSignIn
    {
        get => _signIn;
        set
        {
            Ask("sign-in " + value);
            _signIn = value;
        }
    }

    public void Notify(Notice refusal, string text, bool canAllow) => Asked.Add($"notify {refusal.Id} {canAllow}: {text}");

    public void TakeBack(IEnumerable<string> ids) => Asked.AddRange(ids.Select(i => "take back " + i));

    public Task PrintRecovery(IReadOnlyList<string> lines, IReadOnlyList<string> modules)
    {
        Ask("print");
        return Task.CompletedTask;
    }

    public string Downloads { get; } = Scratch.Folder();

    public string Incoming { get; } = Scratch.Folder();
}

/// <summary>New empty folders, which go with the run of the tests.</summary>
public static class Scratch
{
    private static readonly DirectoryInfo s_all = Directory.CreateTempSubdirectory("cbb-test");

    public static string Folder() => s_all.CreateSubdirectory(Guid.NewGuid().ToString("N")).FullName;

    public static void Remove() => s_all.Delete(recursive: true);
}

/// <summary>An engine that answers what the test says, and keeps what it was asked.</summary>
public sealed class FakeEngine : IEngine
{
    private Action<EngineSays> _says = _ => { };

    public List<Request> Asked { get; } = [];

    public AppState State { get; set; } = new();

    public EngineHelloResult Hello { get; } = new() { Version = "0.7.0", Place = "service" };

    /// <summary>Answers a request before the usual answers; null leaves it to them.</summary>
    public Func<Request, Response?> Answer { get; set; } = _ => null;

    public Task<Response> Call(Request request)
    {
        if (request.ClipMedia is { } media && Path.Exists(media.Into))
        {
            throw new AssertFailedException("the engine makes the folder " + media.Into + " itself");
        }
        Asked.Add(request.Clone());
        var answer = Answer(request) ?? request.OpCase switch
        {
            Request.OpOneofCase.EngineHello => new Response { EngineHello = Hello },
            Request.OpOneofCase.StateGet => new Response { State = State },
            Request.OpOneofCase.SettingsGet or Request.OpOneofCase.SettingsSet => new Response { Settings = new() { MaxCopy = 100 << 20, MaxCopyAway = 50 << 20 } },
            Request.OpOneofCase.ClipFiles => new Response { ClipFiles = new ClipFilesResult() },
            Request.OpOneofCase.ClipSync => new Response { Standing = new Standing { SyncOff = !request.ClipSync.On } },
            Request.OpOneofCase.AwaySet => new Response { Away = new Away { On = request.AwaySet.On } },
            _ => new Response { Done = new Done() },
        };
        return answer.Error is { } e ? Task.FromException<Response>(new EngineError(e)) : Task.FromResult(answer);
    }

    public void Start(Action<EngineSays> says)
    {
        _says = says;
        says(new EngineSays.Back());
    }

    public void Say(EngineSays what) => _says(what);

    public void Says(AppState state)
    {
        State = state;
        _says(new EngineSays.Came(new Event { StateChanged = state }));
    }

    public ValueTask DisposeAsync() => ValueTask.CompletedTask;
}

/// <summary>The shared logic as an example says it: each screen that is opened stands as given.</summary>
public sealed class FakeScreens : IScreenFunction
{
    private uint _version;

    public Dictionary<string, Screen> Shown { get; } = [];

    public List<ScreenInput> Took { get; } = [];

    /// <summary>Screens that changed by themselves: the next event brings them.</summary>
    public Queue<Screen> Coming { get; } = [];

    public ScreenOutput Take(ScreenInput input)
    {
        Took.Add(input.Clone());
        var output = new ScreenOutput();
        while (input.Event?.Process is not null && Coming.TryDequeue(out var coming))
        {
            output.Screens.Add(coming);
        }
        string name = input.Open?.Screen ?? "";
        if (Shown.TryGetValue(name, out var screen))
        {
            var now = screen.Clone();
            now.Version = ++_version;
            output.Screens.Add(now);
        }
        return output;
    }
}
