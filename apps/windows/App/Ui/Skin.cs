// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Look;
using Cbb.Texts;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.UI;

namespace Cbb.Ui;

/// <summary>The theme's colours and lines as the window's brushes.</summary>
public sealed class Skin
{
    /// <summary>The one that the window is drawn in now.</summary>
    public static Skin Now { get; set; } = new(Tokens.Themes[0], dark: false);

    public Skin(Theme theme, bool dark)
    {
        Theme = theme;
        Palette = dark ? theme.Dark : theme.Light;
        Style = theme.Style;
        Background = Of(Palette.Background);
        Text = Of(Palette.Text);
        Dim = Of(Palette.TextDim);
        Accent = Of(Palette.Accent);
        OnAccent = Of(Palette.OnAccent);
        Danger = Of(Palette.Danger);
        Line = Of(Palette.Line);
        Grid = Of(Palette.Grid);
        Soft = Of(Palette.Accent, dark ? 0.16 : 0.10);
        SoftMore = Of(Palette.Accent, dark ? 0.26 : 0.18);
        SoftDanger = Of(Palette.Danger, dark ? 0.16 : 0.10);
        Hover = Of(Palette.Text, 0.07);
        Press = Of(Palette.Text, 0.13);
        Plate = Of(Palette.Surface);
        Smoke = Of(0x000000, dark ? 0.55 : 0.35);
        Surface = Style.Material switch
        {
            Material.Metal => Falls(Mix(Palette.Surface, 0xFFFFFF, dark ? 0.06 : 0.5), Palette.Surface),
            Material.Glass or Material.Liquid => dark ? Of(Palette.Surface, 0.78) : Of(0xFFFFFF, 0.86),
            _ => Plate,
        };
    }

    public Theme Theme { get; }
    public Palette Palette { get; }
    public Cbb.Look.Style Style { get; }

    public Brush Background { get; }
    public Brush Text { get; }
    public Brush Dim { get; }
    public Brush Accent { get; }
    public Brush OnAccent { get; }
    public Brush Danger { get; }
    public Brush Line { get; }
    public Brush Grid { get; }

    /// <summary>Under what is chosen.</summary>
    public Brush Soft { get; }
    public Brush SoftMore { get; }
    public Brush SoftDanger { get; }
    public Brush Hover { get; }
    public Brush Press { get; }

    /// <summary>A card or a tile.</summary>
    public Brush Surface { get; }

    /// <summary>A surface that nothing shows through, as a sheet.</summary>
    public Brush Plate { get; }

    /// <summary>Over the window while a sheet is open.</summary>
    public Brush Smoke { get; }

    public static FontFamily Mono { get; } = new("Cascadia Mono, Consolas, DejaVu Sans Mono");

    public static Brush None => new SolidColorBrush(Colors.Transparent);

    public static Brush Of(uint rgb, double alpha = 1) => new SolidColorBrush(Colour(rgb, alpha));

    public static Color Colour(uint rgb, double alpha = 1) =>
        Color.FromArgb((byte)Math.Round(alpha * 255), (byte)(rgb >> 16), (byte)(rgb >> 8), (byte)rgb);

    /// <summary>Small labels are in capitals in some themes.</summary>
    public string Label(string text) => Style.UpperLabels ? text.ToUpper(Words.Culture) : text;

    /// <summary>The light that falls from the top of a glass theme's window.</summary>
    public Brush? Glow => !Style.IsGlass ? null : new RadialGradientBrush
    {
        MappingMode = BrushMappingMode.RelativeToBoundingBox,
        Center = new Point(0.5, 0), GradientOrigin = new Point(0.5, 0), RadiusX = 0.6, RadiusY = 0.9,
        GradientStops =
        {
            new GradientStop { Color = Colour(Palette.Accent, Palette.Dark ? 0.16 : 0.10), Offset = 0 },
            new GradientStop { Color = Colour(Palette.Accent, 0), Offset = 1 },
        },
    };

    /// <summary>A theme's example in Settings: its ground and its accent.</summary>
    public static Brush Swatch(Palette p) => new LinearGradientBrush
    {
        StartPoint = new Point(0, 0), EndPoint = new Point(1, 1),
        GradientStops =
        {
            new GradientStop { Color = Colour(p.Background), Offset = 0.5 },
            new GradientStop { Color = Colour(p.Accent), Offset = 0.5 },
        },
    };

    private static LinearGradientBrush Falls(uint from, uint to) => new()
    {
        StartPoint = new Point(0, 0), EndPoint = new Point(0, 1),
        GradientStops = { new GradientStop { Color = Colour(from), Offset = 0 }, new GradientStop { Color = Colour(to), Offset = 1 } },
    };

    private static uint Mix(uint a, uint b, double part)
    {
        uint Channel(int shift) => (uint)Math.Round((((a >> shift) & 0xFF) * (1 - part)) + (((b >> shift) & 0xFF) * part)) << shift;
        return Channel(16) | Channel(8) | Channel(0);
    }

    /// <summary>The theme's colours for the system's own controls inside the window.</summary>
    public ResourceDictionary Controls()
    {
        var all = new ResourceDictionary();
        void Set(Brush brush, params string[] keys)
        {
            foreach (var key in keys)
            {
                all[key] = brush;
            }
        }
        var accentOver = Of(Palette.Accent, 0.88);
        var accentPressed = Of(Palette.Accent, 0.76);
        Set(Accent,
            "ToggleSwitchFillOn", "ToggleSwitchStrokeOn", "ProgressBarForeground", "ProgressRingForegroundThemeBrush",
            "TextControlBorderBrushFocused", "TextControlSelectionHighlightColor", "CheckBoxCheckBackgroundFillChecked",
            "CheckBoxCheckBackgroundStrokeChecked", "ComboBoxItemPillFillBrush", "SystemControlHighlightAccentBrush");
        Set(accentOver, "ToggleSwitchFillOnPointerOver", "ToggleSwitchStrokeOnPointerOver", "CheckBoxCheckBackgroundFillCheckedPointerOver",
            "CheckBoxCheckBackgroundStrokeCheckedPointerOver");
        Set(accentPressed, "ToggleSwitchFillOnPressed", "ToggleSwitchStrokeOnPressed", "CheckBoxCheckBackgroundFillCheckedPressed",
            "CheckBoxCheckBackgroundStrokeCheckedPressed");
        Set(OnAccent, "ToggleSwitchKnobFillOn", "ToggleSwitchKnobFillOnPointerOver", "ToggleSwitchKnobFillOnPressed",
            "CheckBoxCheckGlyphForegroundChecked", "CheckBoxCheckGlyphForegroundCheckedPointerOver", "CheckBoxCheckGlyphForegroundCheckedPressed");
        Set(Text, "DefaultTextForegroundThemeBrush", "TextControlForeground", "TextControlForegroundPointerOver", "TextControlForegroundFocused",
            "ComboBoxForeground", "CheckBoxForegroundUnchecked", "CheckBoxForegroundChecked", "CheckBoxForegroundUncheckedPointerOver",
            "CheckBoxForegroundCheckedPointerOver");
        Set(Dim, "TextControlPlaceholderForeground", "TextControlPlaceholderForegroundPointerOver", "TextControlPlaceholderForegroundFocused",
            "ComboBoxDropDownGlyphForeground");
        Set(Line, "TextControlBorderBrush", "TextControlBorderBrushPointerOver", "ComboBoxBorderBrush", "ComboBoxBorderBrushPointerOver",
            "ComboBoxBorderBrushPressed", "ProgressBarBackground");
        Set(Plate, "TextControlBackground", "TextControlBackgroundPointerOver", "TextControlBackgroundFocused", "ComboBoxBackground",
            "ComboBoxDropDownBackground");
        Set(Accent, "FocusStrokeColorOuterBrush", "SystemControlFocusVisualPrimaryBrush");
        all["ControlCornerRadius"] = new CornerRadius(Math.Min(Style.Button, 8));
        return all;
    }
}
