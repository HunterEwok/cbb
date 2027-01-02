// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Reflection;
using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Texts;
using Microsoft.UI.Dispatching;
using Microsoft.Win32;
using Microsoft.Windows.Storage.Pickers;
using Windows.ApplicationModel.DataTransfer;
using Windows.Devices.Enumeration;
using WinRT.Interop;
using static Cbb.Texts.Words;

namespace Cbb.Shell;

/// <summary>Windows, as the app asks for it.</summary>
internal sealed class WindowsSystem : ISystem
{
    private readonly DispatcherQueue _queue = DispatcherQueue.GetForCurrentThread();
    private readonly Func<MainWindow> _window;
    private readonly AppSettings _settings;
    private readonly Log _log;
    private readonly DeviceWatcher _cameras = DeviceInformation.CreateWatcher(DeviceClass.VideoCapture);
    private readonly HashSet<string> _seen = [];

    public WindowsSystem(Func<MainWindow> window, AppSettings settings, Log log)
    {
        (_window, _settings, _log) = (window, settings, log);
        _cameras.Added += (_, camera) => Camera(camera.Id, there: true);
        _cameras.Removed += (_, camera) => Camera(camera.Id, there: false);
        // Without it the watcher would not tell of changes.
        _cameras.Updated += (_, _) => { };
        _cameras.Start();
    }

    /// <summary>The version of the release that the app is of.</summary>
    public static string Version { get; } =
        typeof(WindowsSystem).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion.Split('+')[0] ?? "";

    /// <summary>An update was installed.</summary>
    public Action? Updated { get; set; }

    /// <summary>Runs the work with the app's window in front, as the questions of Windows belong to one.</summary>
    public Task OnWindow(Func<nint, Task> work)
    {
        var done = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        bool asked = _queue.TryEnqueue(async () =>
        {
            try
            {
                var window = _window();
                window.Open();
                await work(WindowNative.GetWindowHandle(window)).ConfigureAwait(true);
                done.SetResult();
            }
            catch (Exception e)
            {
                done.SetException(e);
            }
        });
        if (!asked)
        {
            done.SetCanceled();
        }
        return done.Task;
    }

    public async Task<IReadOnlyList<string>> PickFiles(bool folder)
    {
        var window = _window().AppWindow.Id;
        if (folder)
        {
            return await new FolderPicker(window).PickSingleFolderAsync() is { } one ? [one.Path] : [];
        }
        var picker = new FileOpenPicker(window);
        picker.FileTypeFilter.Add("*");
        return [.. (await picker.PickMultipleFilesAsync()).Select(f => f.Path)];
    }

    public async Task<string?> PickInvitation()
    {
        var picker = new FileOpenPicker(_window().AppWindow.Id);
        picker.FileTypeFilter.Add("*");
        return (await picker.PickSingleFileAsync())?.Path;
    }

    public Task ShareInvitation(string text)
    {
        nint window = WindowNative.GetWindowHandle(_window());
        var manager = DataTransferManagerInterop.GetForWindow(window);
        void Give(DataTransferManager sender, DataRequestedEventArgs args)
        {
            sender.DataRequested -= Give;
            args.Request.Data.Properties.Title = "CBB";
            args.Request.Data.SetText(text);
        }
        manager.DataRequested += Give;
        DataTransferManagerInterop.ShowShareUIForWindow(window);
        return Task.CompletedTask;
    }

    public void CopyText(string text) => Board.CopyText(text);

    public void AllowEnter(PasteConsent consent)
    {
        // The Store's app, with the engine inside, puts no text in other apps.
#if !STORE
        consent.Keep(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "cbb"));
#endif
    }

#if STORE
    // The engine inside the app is no service, and nothing keeps it in the local network.
    public Task<bool> Allow(Allowance what) => Task.FromResult(false);
#else
    public async Task<bool> Allow(Allowance what)
    {
        // Not installed, as a build that a developer runs.
        if (!File.Exists(Folders.Cbb))
        {
            return false;
        }
        bool details = new Teller(_settings, _log).Details;
        string[] args = await what.Misses(Folders.Cbb, details, Words.Language).ConfigureAwait(true);
        if (args.Length > 0)
        {
            await Elevated.Run(details, args).ConfigureAwait(true);
        }
        return args.Length > 0;
    }
#endif

    public void Browse(Uri link) => _ = Windows.System.Launcher.LaunchUriAsync(link);

    private void Camera(string id, bool there)
    {
        lock (_seen)
        {
            _ = there ? _seen.Add(id) : _seen.Remove(id);
        }
    }

    public bool HasCamera
    {
        get
        {
            lock (_seen)
            {
                if (_seen.Count == 0)
                {
                    return false;
                }
            }
            return DeviceAccessInformation.CreateFromDeviceClass(DeviceClass.VideoCapture).CurrentStatus
                is not (DeviceAccessStatus.DeniedByUser or DeviceAccessStatus.DeniedBySystem);
        }
    }

    public bool UpdatesItself => !Variant.Packaged;

    public async Task Update()
    {
        await Elevated.Run(new Teller(_settings, _log).Details, "update").ConfigureAwait(true);
        Updated?.Invoke();
    }

    public void Notify(Notice refusal, string text, bool canAllow) =>
        Toasts.Show(refusal.Id, text, canAllow ? refusal.Args.GetValueOrDefault("why", "") : null, _log.Write);

    public void TakeBack(IEnumerable<string> ids) => Toasts.TakeBack(ids, _log.Write);

    public Task PrintRecovery(IReadOnlyList<string> lines, IReadOnlyList<string> modules) =>
        Paper.Print(WindowNative.GetWindowHandle(_window()), T("Recovery key"), lines, modules);

    public string Downloads => Folders.Downloads;

    public string Incoming => Folders.Incoming;

#if STORE
    private const string Task_ = "cbb";

    public bool? OpensAtSignIn
    {
        get => Task.Run(async () => (await Windows.ApplicationModel.StartupTask.GetAsync(Task_)).State switch
        {
            Windows.ApplicationModel.StartupTaskState.Enabled => true,
            Windows.ApplicationModel.StartupTaskState.Disabled => false,
            // The Task Manager or the administrator decided.
            _ => (bool?)null,
        }).GetAwaiter().GetResult();
        set => Task.Run(async () =>
        {
            var task = await Windows.ApplicationModel.StartupTask.GetAsync(Task_);
            if (value == true)
            {
                await task.RequestEnableAsync();
            }
            else
            {
                task.Disable();
            }
        }).GetAwaiter().GetResult();
    }
#else
    public bool? OpensAtSignIn
    {
        get
        {
            using var all = Registry.LocalMachine.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run");
            if (all?.GetValue(SignIn.Name) is null)
            {
                // Not installed, as a build that a developer runs.
                return null;
            }
            using var own = Registry.CurrentUser.OpenSubKey(SignIn.Key);
            return SignIn.IsOn(own?.GetValue(SignIn.Name) as byte[]);
        }

        set
        {
            using var own = Registry.CurrentUser.CreateSubKey(SignIn.Key);
            own.SetValue(SignIn.Name, SignIn.Value(value == true), RegistryValueKind.Binary);
        }
    }
#endif
}
