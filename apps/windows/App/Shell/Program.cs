// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Local;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.Windows.AppLifecycle;
using Windows.ApplicationModel.Activation;

namespace Cbb.Shell;

internal static class Program
{
    /// <summary>
    /// One app runs for a user at a time: a second start hands over what it
    /// was started with, as a link, and ends.
    /// </summary>
    [STAThread]
    private static void Main()
    {
        WinRT.ComWrappersSupport.InitializeComWrappers();
        var log = new Log(Path.Combine(Folders.Own, "log.txt"));
        Toasts.Begin(log.Write);
        var me = AppInstance.GetCurrent();
        var what = me.GetActivatedEventArgs();
        var first = AppInstance.FindOrRegisterForKey("tools.cbb");
        if (!first.IsCurrent)
        {
            // Off this thread, which pumps no messages while it waits.
            Task.Run(() => first.RedirectActivationToAsync(what).AsTask()).Wait(TimeSpan.FromSeconds(10));
            return;
        }
        Application.Start(_ =>
        {
            var queue = DispatcherQueue.GetForCurrentThread();
            SynchronizationContext.SetSynchronizationContext(new DispatcherQueueSynchronizationContext(queue));
            var app = new App(what, log);
            first.Activated += (_, again) => queue.TryEnqueue(() => app.Came(again));
        });
    }

    /// <summary>What a start of the app says.</summary>
    public static Start Read(AppActivationArguments? what) => what?.Data switch
    {
        IProtocolActivatedEventArgs { Uri: { } link } => new(false, [link.OriginalString]),
        ILaunchActivatedEventArgs launch => Start.Of(launch.Arguments.Split(' ', StringSplitOptions.RemoveEmptyEntries)),
        IStartupTaskActivatedEventArgs => new(true, []),
        _ => Start.Of(Environment.GetCommandLineArgs().Skip(1)),
    };
}
