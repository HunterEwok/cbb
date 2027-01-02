// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Collections.Concurrent;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
#if UNO
using Uno.UI.Hosting;
#endif

[assembly: DoNotParallelize]

namespace Cbb.Tests;

/// <summary>
/// The thread of the window. The views and the model run on it, as in the
/// app, and a test hands it what is to run there.
/// </summary>
[TestClass]
public static class Desk
{
    private static readonly TaskCompletionSource<DispatcherQueue> s_ready = new(TaskCreationOptions.RunContinuationsAsynchronously);

    private static readonly TaskCompletionSource s_ended = new(TaskCreationOptions.RunContinuationsAsynchronously);

    /// <summary>What broke on the window's thread outside a test's own steps.</summary>
    private static readonly ConcurrentQueue<Exception> s_broke = new();

    public static Window Window { get; private set; } = null!;

    /// <summary>What the window holds, which a test fills.</summary>
    public static Grid Room { get; private set; } = null!;

    private sealed partial class TestApp : Application
    {
        protected override void OnLaunched(LaunchActivatedEventArgs args)
        {
            Resources.MergedDictionaries.Add(new XamlControlsResources());
            UnhandledException += (_, e) =>
            {
                e.Handled = true;
                s_broke.Enqueue(e.Exception);
            };
            Window = new Window();
            Window.AppWindow.Resize(new(1000, 760));
            Window.Content = Room = new Grid();
            Window.Activate();
            s_ready.SetResult(DispatcherQueue.GetForCurrentThread());
        }
    }

    [AssemblyInitialize]
    public static void Begin(TestContext context)
    {
        var thread = new Thread(() =>
        {
            try
            {
#if UNO
                UnoPlatformHostBuilder.Create().App(() => new TestApp()).UseX11().Build().Run();
#else
                WinRT.ComWrappersSupport.InitializeComWrappers();
                Application.Start(start =>
                {
                    SynchronizationContext.SetSynchronizationContext(new DispatcherQueueSynchronizationContext(DispatcherQueue.GetForCurrentThread()));
                    _ = new TestApp();
                });
#endif
            }
            catch (Exception e)
            {
                s_ready.TrySetException(e);
            }
            s_ended.TrySetResult();
        })
        { IsBackground = true, Name = "window" };
        if (OperatingSystem.IsWindows())
        {
            thread.SetApartmentState(ApartmentState.STA);
        }
        thread.Start();
        if (!s_ready.Task.Wait(TimeSpan.FromSeconds(60)))
        {
            throw new InvalidOperationException("no window came; without a screen run the tests with xvfb-run");
        }
    }

    [AssemblyCleanup]
    public static async Task End()
    {
        if (s_ready.Task.IsCompletedSuccessfully)
        {
            s_ready.Task.Result.TryEnqueue(Application.Current.Exit);
            await Task.WhenAny(s_ended.Task, Task.Delay(5000));
        }
        Scratch.Remove();
    }

    public static Task Run(Func<Task> work)
    {
        var done = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        bool taken = s_ready.Task.Result.TryEnqueue(async () =>
        {
            try
            {
                await work();
                done.SetResult();
            }
            catch (Exception e)
            {
                done.SetException(e);
            }
        });
        Assert.IsTrue(taken);
        return Ended(done.Task);
    }

    private static async Task Ended(Task work)
    {
        await work;
        if (s_broke.TryDequeue(out var broke))
        {
            throw new InvalidOperationException("the window's thread broke", broke);
        }
    }

    /// <summary>Lets the window lay out and draw what waits.</summary>
    public static async Task Settle(int turns = 2)
    {
        for (int i = 0; i < turns; i++)
        {
            var next = new TaskCompletionSource();
            s_ready.Task.Result.TryEnqueue(DispatcherQueuePriority.Low, next.SetResult);
            await next.Task;
        }
    }

    /// <summary>Waits for something that comes by itself.</summary>
    public static async Task Until(Func<bool> so, string what, int seconds = 20)
    {
        for (var end = DateTime.UtcNow.AddSeconds(seconds); !so();)
        {
            if (DateTime.UtcNow > end)
            {
                Assert.Fail("it did not come: " + what);
            }
            await Task.Delay(20);
        }
    }
}
