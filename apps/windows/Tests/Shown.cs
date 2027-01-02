// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Views;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Automation.Provider;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;

namespace Cbb.Tests;

/// <summary>The app's window over an engine of the test, and what a person finds and presses in it.</summary>
public sealed class Shown : IDisposable
{
    public Shown(IEngine engine, IScreenFunction screens, AppSettings? settings = null, string language = "en")
    {
        Settings = settings ?? new AppSettings(null, _ => { });
        Settings.Language = language;
        Log = new Log(null) { Also = line => Logged.Add(line) };
        var queue = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();
        Model = new AppModel(engine, screens, System, Settings, Log, work => queue.TryEnqueue(() => work()));
        Stage = new Stage(Model);
        Desk.Room.Children.Clear();
        Desk.Room.Children.Add(Stage.Root);
    }

    public FakeSystem System { get; } = new();

    public AppSettings Settings { get; }

    public Log Log { get; }

    public List<string> Logged { get; } = [];

    public AppModel Model { get; }

    public Stage Stage { get; }

    public void Dispose()
    {
        Stage.Dispose();
        Desk.Room.Children.Clear();
    }

    /// <summary>The window as it is once all that waited was drawn.</summary>
    public async Task Now()
    {
        await Desk.Settle();
        Stage.Draw();
        Stage.Root.UpdateLayout();
        await Desk.Settle(1);
    }

    public IEnumerable<FrameworkElement> All => Under(Stage.Root);

    private static IEnumerable<FrameworkElement> Under(DependencyObject top)
    {
        for (int i = 0; i < VisualTreeHelper.GetChildrenCount(top); i++)
        {
            var kid = VisualTreeHelper.GetChild(top, i);
            if (kid is FrameworkElement e)
            {
                yield return e;
            }
            foreach (var below in Under(kid))
            {
                yield return below;
            }
        }
    }

    public List<FrameworkElement> With(string id) => [.. All.Where(e => AutomationProperties.GetAutomationId(e) == id)];

    public FrameworkElement The(string id)
    {
        var all = With(id);
        Assert.HasCount(1, all, id);
        return all[0];
    }

    public bool Has(string id) => With(id).Count > 0;

    /// <summary>What the element says, with all in it.</summary>
    public string Text(string id) => string.Join(" ", Texts(The(id)));

    public string Text() => string.Join("\n", Texts(Stage.Root));

    private static IEnumerable<string> Texts(FrameworkElement e) =>
        Under(e).Prepend(e).OfType<TextBlock>().Where(t => t.Text.Length > 0).Select(t => t.Text);

    public static bool Can(FrameworkElement e) => e is not Control c || c.IsEnabled;

    /// <summary>Presses a button, a switch or a mark as a help program does.</summary>
    public async Task Press(string id)
    {
        var e = The(id);
        Assert.IsTrue(Can(e), id + " cannot be pressed");
        var peer = FrameworkElementAutomationPeer.CreatePeerForElement(e);
        if (peer.GetPattern(PatternInterface.Invoke) is IInvokeProvider button)
        {
            button.Invoke();
        }
        else if (peer.GetPattern(PatternInterface.Toggle) is IToggleProvider toggle)
        {
            toggle.Toggle();
        }
        else
        {
            Assert.Fail($"{id} is nothing to press: {e.GetType().Name}");
        }
        await Now();
    }

    public async Task Type(string id, string text)
    {
        switch (The(id))
        {
            case TextBox t:
                t.Text = text;
                break;
            case PasswordBox p:
                p.Password = text;
                break;
            case var other:
                Assert.Fail($"{id} is no field: {other.GetType().Name}");
                break;
        }
        await Now();
    }
}
