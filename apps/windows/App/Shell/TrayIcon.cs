// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Model;
using H.NotifyIcon;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.Win32;

namespace Cbb.Shell;

/// <summary>
/// The icon in the notification area. A click opens the window, a right
/// click the menu, which the system draws and a keyboard reaches.
/// </summary>
internal sealed partial class TrayIcon : IDisposable
{
    private readonly AppModel _model;
    private readonly Action _open, _quit;
    private readonly TaskbarIcon _icon;
    private readonly DispatcherQueue _queue = DispatcherQueue.GetForCurrentThread();
    private string _shown = "";
    private bool _asked;

    public TrayIcon(AppModel model, Action open, Action quit)
    {
        (_model, _open, _quit) = (model, open, quit);
        _icon = new TaskbarIcon
        {
            Id = new Guid("0b0b4f3a-6a0e-4c61-9a3c-5f3c8b7d2e11"), NoLeftClickDelay = true, ContextMenuMode = ContextMenuMode.PopupMenu,
            LeftClickCommand = new Command(open), ContextFlyout = new MenuFlyout(),
        };
        Draw();
        _icon.ForceCreate(enablesEfficiencyMode: false);
        model.Changed += Ask;
        SystemEvents.UserPreferenceChanged += Changed;
    }

    public void Dispose()
    {
        _model.Changed -= Ask;
        SystemEvents.UserPreferenceChanged -= Changed;
        _icon.Dispose();
    }

    /// <summary>The taskbar turned light or dark.</summary>
    private void Changed(object sender, UserPreferenceChangedEventArgs args) => _queue.TryEnqueue(Ask);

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

    private void Draw()
    {
        string face = Tray.FaceOf(_model) switch { Tray.Face.Online => "tray-online", Tray.Face.Group => "tray-group", _ => "tray" };
        string file = $"{face}-{(TaskbarIsLight() ? "black" : "white")}.ico";
        string state = "CBB\n" + Tray.State(_model);
        if (file != _shown)
        {
            _shown = file;
            _icon.Icon = new System.Drawing.Icon(Path.Combine(AppContext.BaseDirectory, "Assets", file), Side, Side);
        }
        if (_icon.ToolTipText != state)
        {
            _icon.ToolTipText = state;
        }
        var menu = (MenuFlyout)_icon.ContextFlyout;
        menu.Items.Clear();
        foreach (var line in Tray.Menu(_model, _open, _quit))
        {
            menu.Items.Add(Item(line));
        }
    }

    private static MenuFlyoutItemBase Item(TrayLine line)
    {
        if (ReferenceEquals(line, TrayLine.Between))
        {
            return new MenuFlyoutSeparator();
        }
        if (line.Lines.Count > 0)
        {
            var more = new MenuFlyoutSubItem { Text = line.Text, IsEnabled = line.Enabled };
            foreach (var inner in line.Lines)
            {
                more.Items.Add(Item(inner));
            }
            return more;
        }
        var item = line.On is { } on ? new ToggleMenuFlyoutItem { IsChecked = on } : new MenuFlyoutItem();
        (item.Text, item.IsEnabled, item.Command) = (line.Text, line.Enabled && line.Does is not null, line.Does is { } does ? new Command(does) : null);
        return item;
    }

    /// <summary>The side of a small icon at the scale of the screen.</summary>
    private static int Side => Native.GetSystemMetrics(Native.SmallIcon);

    private static bool TaskbarIsLight()
    {
        using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        return key?.GetValue("SystemUsesLightTheme") is 1;
    }

    private sealed partial class Command(Action does) : System.Windows.Input.ICommand
    {
        public event EventHandler? CanExecuteChanged
        {
            add { }
            remove { }
        }

        public bool CanExecute(object? parameter) => true;

        public void Execute(object? parameter) => does();
    }
}
