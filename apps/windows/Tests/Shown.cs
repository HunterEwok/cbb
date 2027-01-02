// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Cbb.Views;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Automation.Provider;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using Windows.System;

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
        if (all.Count > 1 && With("question") is [var question])
        {
            // The yes of a question has the name of the button that asked it.
            all = [.. Under(question).Where(e => AutomationProperties.GetAutomationId(e) == id)];
        }
        Assert.HasCount(1, all, id);
        return all[0];
    }

    public bool Has(string id) => With(id).Count > 0;

    /// <summary>What a person can press or fill in, but a screen reader has no word for: where it stands.</summary>
    public IEnumerable<string> Nameless() => All
        .Where(e => e is ButtonBase or TextBox or PasswordBox or ToggleSwitch or ComboBox or Slider && e.ActualWidth > 0 && OwnPart(e) is false)
        .Where(e => AutomationProperties.GetName(e).Length == 0 && e is not ContentControl { Content: string { Length: > 0 } })
        .Select(e => $"{e.GetType().Name} {AutomationProperties.GetAutomationId(e)} has no name");

    /// <summary>A part of the system's own control, such as the clear button in a field.</summary>
    private static bool OwnPart(FrameworkElement e)
    {
        for (var up = VisualTreeHelper.GetParent(e); up is not null; up = VisualTreeHelper.GetParent(up))
        {
            if (up is TextBox or PasswordBox or ToggleSwitch or ComboBox or Slider or ScrollBar)
            {
                return true;
            }
        }
        return false;
    }

    /// <summary>What the element says, with all in it.</summary>
    public string Text(string id) => string.Join(" ", Texts(The(id)));

    public string Text() => string.Join("\n", Texts(Stage.Root));

    private static IEnumerable<string> Texts(FrameworkElement e) =>
        Under(e).Prepend(e).OfType<TextBlock>().Where(t => t.Text.Length > 0).Select(t => t.Text);

    public static bool Can(FrameworkElement e) => e is not Control c || c.IsEnabled;

    /// <summary>Presses a button, a switch or a mark as a help program does.</summary>
    public async Task Press(string id, bool once = false)
    {
        if (once && !Has(id))
        {
            return;
        }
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

    /// <summary>Waits for what an engine on its own threads does, and draws it. A busy computer takes its time; only what never comes waits to the end.</summary>
    public async Task Until(Func<bool> so, string what)
    {
        for (var end = DateTime.UtcNow.AddSeconds(60); ;)
        {
            await Now();
            if (so())
            {
                return;
            }
            Assert.IsTrue(DateTime.UtcNow < end, $"{what} did not come. The window:\n{Text()}\nThe log:\n{string.Join("\n", Logged)}");
            await Task.Delay(5);
        }
    }

    public Task Until(string id) => Until(() => Has(id), id);

    public Task Says(string text) => Until(() => Text().Contains(text, StringComparison.Ordinal), "'" + text + "'");

    /// <summary>Waits for the state that says so: the text of what was done stands in the window before it.</summary>
    public Task IsRoot() => Until(() => Model.IsRoot, "this device as the main device");

    /// <summary>Presses a button once it is there and can be pressed.</summary>
    public async Task Go(string id)
    {
        Assert.AreEqual("", string.Join("\n", Nameless()));
        await Until(() => With(id).Count > 0 && Can(The(id)), id);
        await Press(id);
    }

    internal Node NodeOf(FrameworkElement e) => ((Slot)e.Tag).Node;

    /// <summary>The element of this ID whose name begins so, as a tile's with the name of its device.</summary>
    public FrameworkElement Named(string id, string name) =>
        With(id).Single(e => AutomationProperties.GetName(e).StartsWith(name, StringComparison.Ordinal));

    /// <summary>What a right click on the element offers, or a click on a button with a menu.</summary>
    public IReadOnlyList<MenuLine> Menu(FrameworkElement e) => (NodeOf(e).Menu ?? (NodeOf(e) as Push)?.Opens ?? throw new AssertFailedException("no menu"))();

    /// <summary>Chooses a line of a menu by its text, and then one of the lines under it.</summary>
    public async Task Choose(FrameworkElement e, params string[] texts)
    {
        var lines = Menu(e);
        // Made as the system shows it.
        MenuLine.Flyout(lines);
        MenuLine? line = null;
        foreach (string text in texts)
        {
            line = lines.SingleOrDefault(l => l.Text == text) ?? throw new AssertFailedException($"no '{text}' among: {string.Join(", ", lines.Select(l => l.Text))}");
            lines = line.Lines;
        }
        Assert.IsTrue(line!.Enabled, line.Text);
        line.Does!();
        await Now();
    }

    /// <summary>Chooses in a drop-down list.</summary>
    public async Task Pick(string id, string text)
    {
        var box = (ComboBox)The(id);
        box.SelectedIndex = box.Items.Select(i => (i as ComboBoxItem)?.Content as string ?? i as string).ToList().IndexOf(text) is >= 0 and var at ? at : throw new AssertFailedException("no " + text);
        await Now();
    }

    /// <summary>Presses a key where the element is.</summary>
    public async Task<bool> Key(FrameworkElement e, VirtualKey key, bool ctrl = false, bool alt = false)
    {
        bool took = NodeOf(e).Keys?.Invoke(new Chord(key, ctrl, alt)) == true;
        await Now();
        return took;
    }

    /// <summary>The one question over the window.</summary>
    public async Task Yes(string id)
    {
        await Until("question");
        await Go(id);
    }
}
