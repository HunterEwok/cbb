// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Diagnostics;
using Cbb.Local;
using Microsoft.Windows.AppLifecycle;

namespace Cbb.Shell;

/// <summary>
/// Starts the app anew once an update put another one in its place, while the
/// person does not use the window: an app that runs is still the old one.
/// </summary>
internal sealed class Renewal : IDisposable
{
    private static readonly TimeSpan s_every = TimeSpan.FromMinutes(10);
    private readonly Func<bool> _inUse, _shows;
    private readonly Action _end;
    private readonly Log _log;
    private readonly (DateTime, long)? _mine;
    private readonly Microsoft.UI.Dispatching.DispatcherQueueTimer _timer = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread().CreateTimer();

    public Renewal(Func<bool> inUse, Func<bool> shows, Action end, Log log)
    {
        (_inUse, _shows, _end, _log, _mine) = (inUse, shows, end, log, Now());
        _timer.Interval = s_every;
        _timer.Tick += (_, _) => Look(now: false);
        _timer.Start();
    }

    private static string File => Environment.ProcessPath!;

    /// <summary>The program as it lies there; null while an installer moves it.</summary>
    private static (DateTime, long)? Now() => new FileInfo(File) is { Exists: true } file ? (file.LastWriteTimeUtc, file.Length) : null;

    /// <param name="now">The person pressed Update, and waits for the new app.</param>
    public void Look(bool now)
    {
        if (Now() is not { } there || there == _mine || (!now && _inUse()))
        {
            return;
        }
        _log.Write("the app was updated: it starts again");
        AppInstance.GetCurrent().UnregisterKey();
        Process.Start(new ProcessStartInfo(File, now || _shows() ? "" : Start.QuietArgument) { UseShellExecute = false })?.Dispose();
        _end();
    }

    public void Dispose() => _timer.Stop();
}
