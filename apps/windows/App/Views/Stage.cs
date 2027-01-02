// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.InteropServices;
using Cbb.Look;
using Cbb.Model;
using Cbb.Ui;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using VirtualKey = Windows.System.VirtualKey;
using VirtualKeyModifiers = Windows.System.VirtualKeyModifiers;
using static Cbb.Texts.Words;

namespace Cbb.Views;

/// <summary>
/// What a window holds: it draws the views for the state of now and again
/// after each change, in the theme and the language of the person's choice,
/// which change at once.
/// </summary>
public sealed class Stage : IDisposable
{
    private readonly DispatcherQueue _queue = DispatcherQueue.GetForCurrentThread();
    private readonly DispatcherQueueTimer _clock;
    private bool _asked;
    private (string Theme, bool Dark, string Language)? _look;
    private int _sheets;
    private WeakReference<Control>? _before;

    public Stage(AppModel model)
    {
        Ui = new Ui(model);
        Model = model;
        Root.ActualThemeChanged += (_, _) => Ask();
        foreach (var key in (VirtualKey[])[VirtualKey.N, VirtualKey.F, VirtualKey.Number1, VirtualKey.Number2, VirtualKey.Number3])
        {
            var keys = new KeyboardAccelerator { Key = key, Modifiers = VirtualKeyModifiers.Control };
            keys.Invoked += (_, args) => args.Handled = MainView.Pressed(Ui, new Chord(key, Ctrl: true));
            Root.KeyboardAccelerators.Add(keys);
        }
        Root.KeyboardAcceleratorPlacementMode = KeyboardAcceleratorPlacementMode.Hidden;
        model.Changed += Ask;
        Tree.Touched += Ask;
        // What says how long something lasts goes on by itself.
        _clock = _queue.CreateTimer();
        (_clock.Interval, _clock.IsRepeating) = (TimeSpan.FromSeconds(15), true);
        _clock.Tick += (_, _) => Ask();
        _clock.Start();
        Draw();
    }

    public AppModel Model { get; }

    public Ui Ui { get; }

    public Grid Root { get; } = new();

    /// <summary>The theme changed, for the parts of the window that the system draws.</summary>
    public event Action? Dressed;

    public void Dispose()
    {
        _clock.Stop();
        Model.Changed -= Ask;
        Tree.Touched -= Ask;
    }

    private void Ask()
    {
        if (!_asked)
        {
            _asked = _queue.TryEnqueue(() =>
            {
                _asked = false;
                Draw();
            });
        }
    }

    /// <summary>The language that the person chose, else the system's.</summary>
    public static void Speak(Local.AppSettings settings)
    {
        string language = Choose([settings.Language, Environment.GetEnvironmentVariable("CBB_LANG"), .. SystemLanguages]);
        if (language != Language)
        {
            Use(language);
        }
    }

    /// <summary>The languages of the system, the preferred one first.</summary>
    public static IReadOnlyList<string> SystemLanguages { get; set; } = [System.Globalization.CultureInfo.InstalledUICulture.Name];

    /// <summary>Draws the window as it should be now.</summary>
    public void Draw()
    {
        var settings = Model.Settings;
        Speak(settings);
        bool dark = settings.Appearance switch
        {
            "dark" => true,
            "light" => false,
            _ => SystemIsDark?.Invoke() ?? Application.Current.RequestedTheme == ApplicationTheme.Dark,
        };
        var look = (settings.Theme, dark, Language);
        if (_look != look)
        {
            _look = look;
            Skin.Now = new Skin(Theme.Named(settings.Theme), dark);
            // Every element is made anew, since the system reads its colours when it makes one.
            Root.Children.Clear();
            Root.Resources = Skin.Now.Controls();
            Root.RequestedTheme = dark ? ElementTheme.Dark : ElementTheme.Light;
            Root.FlowDirection = RightToLeft ? FlowDirection.RightToLeft : FlowDirection.LeftToRight;
            Root.Language = Language;
            Dressed?.Invoke();
        }
        if (Model.Sheets.Count > _sheets && _sheets == 0 && Root.XamlRoot is { } xaml && FocusManager.GetFocusedElement(xaml) is Control focused)
        {
            _before = new(focused);
        }
        Tree.Children(Root.Children, [MainView.Of(Ui)]);
        if (Model.Sheets.Count == 0 && _sheets > 0 && _before?.TryGetTarget(out var back) == true)
        {
            // The focus goes back to what opened the sheets.
            _before = null;
            _queue.TryEnqueue(() => back.Focus(FocusState.Programmatic));
        }
        _sheets = Model.Sheets.Count;
    }

    /// <summary>Whether the system is in its dark appearance; the window gives it.</summary>
    public Func<bool>? SystemIsDark { get; set; }
}
