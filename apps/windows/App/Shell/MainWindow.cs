// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Model;
using Cbb.Ui;
using Cbb.Views;
using Microsoft.UI;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Windows.Graphics;
using WinRT.Interop;
using static Cbb.Texts.Words;

namespace Cbb.Shell;

/// <summary>The app's only window. Closed, it hides, and opens again as it was.</summary>
#pragma warning disable CA1001 // What it holds it gives back as it ends (End).
internal sealed partial class MainWindow : Window
#pragma warning restore CA1001
{
    private const int Wide = 960, Tall = 640, LeastWide = 480, LeastTall = 440;
    private readonly Stage _stage;
    private bool _ends, _opened;

    public MainWindow(AppModel model)
    {
        Title = "CBB";
        ExtendsContentIntoTitleBar = true;
        _stage = new Stage(model) { SystemIsDark = SystemIsDark };
        _stage.Ui.Camera = Scanner.View(e => model.Says(model.Tell.Error(e, T("The camera did not start. Paste the text of the QR code instead."))), model.Log.Write);
        _stage.Ui.Grip = SetTitleBar;
        _stage.Dressed += Dress;
        Content = _stage.Root;
        double scale = Scale;
        AppWindow.Resize(new((int)(Wide * scale), (int)(Tall * scale)));
        AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "Assets", "cbb.ico"));
        if (AppWindow.Presenter is OverlappedPresenter frame)
        {
            (frame.PreferredMinimumWidth, frame.PreferredMinimumHeight) = ((int)(LeastWide * scale), (int)(LeastTall * scale));
        }
        SizeChanged += (_, args) =>
        {
            _stage.Ui.Height = args.Size.Height;
            Caption();
            Tree.Touch();
        };
        AppWindow.Closing += (_, args) =>
        {
            if (!_ends)
            {
                args.Cancel = true;
                AppWindow.Hide();
            }
        };
        Dress();
    }

    private double Scale => Native.GetDpiForWindow(WindowNative.GetWindowHandle(this)) / 96.0;

    /// <summary>It is in front of the person now.</summary>
    public bool InUse => AppWindow.IsVisible && Native.GetForegroundWindow() == WindowNative.GetWindowHandle(this);

    public void Open()
    {
        if (!_opened)
        {
            _opened = true;
            Middle();
        }
        if (AppWindow.Presenter is OverlappedPresenter { State: OverlappedPresenterState.Minimized } frame)
        {
            frame.Restore();
        }
        AppWindow.Show();
        Activate();
        Native.SetForegroundWindow(WindowNative.GetWindowHandle(this));
    }

    public void End()
    {
        _ends = true;
        _stage.Dispose();
        Close();
    }

    private void Middle()
    {
        var room = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var size = AppWindow.Size;
        AppWindow.Move(new PointInt32(room.X + Math.Max(0, (room.Width - size.Width) / 2), room.Y + Math.Max(0, (room.Height - size.Height) / 2)));
    }

    /// <summary>The system's own buttons lie over the window's top line, on its left where the system reads from the right.</summary>
    private void Caption() => _stage.Ui.Caption = Math.Max(AppWindow.TitleBar.LeftInset, AppWindow.TitleBar.RightInset) / Scale;

    private static bool SystemIsDark() => Application.Current.RequestedTheme == ApplicationTheme.Dark;

    /// <summary>The system's buttons in the colours of the theme.</summary>
    private void Dress()
    {
        var (bar, palette) = (AppWindow.TitleBar, Skin.Now.Palette);
        var clear = Colors.Transparent;
        bar.PreferredTheme = palette.Dark ? TitleBarTheme.Dark : TitleBarTheme.Light;
        (bar.ButtonBackgroundColor, bar.ButtonInactiveBackgroundColor) = (clear, clear);
        (bar.ButtonForegroundColor, bar.ButtonInactiveForegroundColor) = (Skin.Colour(palette.Text), Skin.Colour(palette.TextDim));
        (bar.ButtonHoverBackgroundColor, bar.ButtonHoverForegroundColor) = (Skin.Colour(palette.Accent, 0.2), Skin.Colour(palette.Text));
        (bar.ButtonPressedBackgroundColor, bar.ButtonPressedForegroundColor) = (Skin.Colour(palette.Accent, 0.3), Skin.Colour(palette.Text));
        Caption();
    }
}
