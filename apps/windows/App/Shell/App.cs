// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Views;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.XamlTypeInfo;
using Microsoft.Windows.AppLifecycle;

namespace Cbb.Shell;

/// <summary>
/// The app: its icon in the notification area for as long as it runs, and a
/// window that opens from it. Closing the window leaves the icon.
/// </summary>
#pragma warning disable CA1001 // What it holds it gives back as it ends (End).
internal sealed partial class App : Application, IXamlMetadataProvider
#pragma warning restore CA1001
{
    private readonly XamlControlsXamlMetaDataProvider _types = new();
    private readonly AppActivationArguments _start;
    private readonly Log _log;
    private readonly AppSettings _settings;
    private MainWindow? _window;
    private AppModel? _model;
    private TrayIcon? _icon;
    private Renewal? _renewal;

    public App(AppActivationArguments start)
    {
        _start = start;
        string folder = Folders.Own;
        _log = new Log(Path.Combine(folder, "log.txt"));
        _settings = new AppSettings(Path.Combine(folder, "settings.json"), _log.Write);
        UnhandledException += (_, args) =>
        {
            // The app goes on: the person sees what broke instead of a window that is gone.
            args.Handled = true;
            Broke(args.Exception);
        };
        TaskScheduler.UnobservedTaskException += (_, args) =>
        {
            args.SetObserved();
            _log.Write("a task broke: " + args.Exception);
        };
    }

    public IXamlType GetXamlType(Type type) => _types.GetXamlType(type);

    public IXamlType GetXamlType(string fullName) => _types.GetXamlType(fullName);

    public XmlnsDefinition[] GetXmlnsDefinitions() => _types.GetXmlnsDefinitions();

    private void Broke(Exception e)
    {
        _log.Write("the app broke: " + e);
        _model?.Says(_model.Tell.Error(e, log: false));
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        Resources.MergedDictionaries.Add(new XamlControlsResources());
        // The app lives on with its icon when the window is closed.
        DispatcherShutdownMode = DispatcherShutdownMode.OnExplicitShutdown;
        Stage.SystemLanguages = Windows.System.UserProfile.GlobalizationPreferences.Languages;
        Stage.Speak(_settings);

        var queue = DispatcherQueue.GetForCurrentThread();
        var system = new WindowsSystem(() => Shown(), _settings, _log);
        var engine = Variant.Engine(system, _settings, _log);
        var model = _model = new AppModel(engine, new ScreenLibrary(), system, _settings, _log, work => queue.TryEnqueue(() =>
        {
            try
            {
                work();
            }
            catch (Exception e)
            {
                Broke(e);
            }
        }));
        _icon = new TrayIcon(model, () => Shown().Open(), End);
        _renewal = !Variant.Packaged ? new Renewal(() => _window?.InUse == true, () => _window?.AppWindow.IsVisible == true, End, _log) : null;
        system.Updated = () => _renewal?.Look(now: true);
        model.WindowAsked += () => Shown().Open();
#if !STORE
        // The package says it to the system; without one each user's own app does.
        ActivationRegistrationManager.RegisterForProtocolActivation("cbb", Path.Combine(AppContext.BaseDirectory, "Assets", "cbb.ico"), "CBB", "");
#endif
        Toasts.Pressed += pressed => queue.TryEnqueue(() =>
        {
            if (pressed is { } why)
            {
                _ = model.Allow(why);
            }
            else
            {
                Shown().Open();
            }
        });
        model.Start();
        Came(_start);
    }

    private MainWindow Shown() => _window ??= new MainWindow(_model!);

    /// <summary>The app was started, the first time or again while it runs.</summary>
    public void Came(AppActivationArguments what)
    {
        if (what.Data is Microsoft.Windows.AppNotifications.AppNotificationActivatedEventArgs pressed)
        {
            Toasts.Press(pressed);
            return;
        }
        var start = Program.Read(what);
        foreach (string link in start.Links)
        {
            _ = _model!.OpenLink(link);
        }
        if (!start.Quiet)
        {
            Shown().Open();
        }
    }

    private void End()
    {
        // Without the icon the system would keep showing it until the pointer goes over it.
        _icon?.Dispose();
        _renewal?.Dispose();
        _window?.End();
        Exit();
    }
}
