// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Globalization;
using System.Text;
using Cbb.Look;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Windows.ApplicationModel.DataTransfer;
using Windows.UI.Text;
using Path = Microsoft.UI.Xaml.Shapes.Path;

namespace Cbb.Ui;

/// <summary>Words on the window.</summary>
public sealed class Label(string text) : Node
{
    public string Text { get; } = text;
    public double Size { get; set; } = 14;
    public bool Bold { get; set; }
    public bool Mono { get; set; }
    public Brush Color { get; set; } = Skin.Now.Text;
    public TextAlignment Align { get; set; } = TextAlignment.Start;

    /// <summary>The most lines, cut with dots; 0 for as many as it needs.</summary>
    public int Lines { get; set; }

    /// <summary>The person can mark it and copy it.</summary>
    public bool Selects { get; set; }

    internal override FrameworkElement Make() => new TextBlock { TextWrapping = TextWrapping.Wrap };

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var (t, b) = ((TextBlock)e, (Label?)before);
        bool said = b is not null && b.Text != Text;
        if (Text != b?.Text)
        {
            t.Text = Text;
        }
        t.FontSize = Size;
        t.FontWeight = Bold ? FontWeights.SemiBold : FontWeights.Normal;
        t.Foreground = Color;
        t.TextAlignment = Align;
        if (Mono)
        {
            t.FontFamily = Skin.Mono;
        }
        t.MaxLines = Lines;
        t.TextTrimming = Lines > 0 ? TextTrimming.CharacterEllipsis : TextTrimming.None;
        t.TextWrapping = Lines == 1 ? TextWrapping.NoWrap : TextWrapping.Wrap;
        t.IsTextSelectionEnabled = Selects;
        if (Live && said)
        {
            FrameworkElementAutomationPeer.FromElement(t)?.RaiseAutomationEvent(AutomationEvents.LiveRegionChanged);
        }
    }

    internal override string Kind => Mono ? "Mono" : "Label";
}

/// <summary>Parts one after another, down or across. The one that grows takes the room that is left.</summary>
public class Stack(bool across) : Node
{
    public double Gap { get; set; }
    public IReadOnlyList<Node?> Kids { get; set; } = [];

    protected override IEnumerable<Node?> Within => Kids;

    internal override string Kind => across ? "Row" : "Column";

    internal override FrameworkElement Make() => new Grid();

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var g = (Grid)e;
        Node[] kids = [.. Kids.OfType<Node>()];
        Tree.Children(g.Children, kids);
        if (across)
        {
            g.ColumnSpacing = Gap;
            Fit(g.ColumnDefinitions, kids.Length, () => new ColumnDefinition());
        }
        else
        {
            g.RowSpacing = Gap;
            Fit(g.RowDefinitions, kids.Length, () => new RowDefinition());
        }
        for (int i = 0; i < kids.Length; i++)
        {
            var size = kids[i].Grows ? new GridLength(1, GridUnitType.Star) : GridLength.Auto;
            var kid = (FrameworkElement)g.Children[i];
            if (across)
            {
                Grid.SetColumn(kid, i);
                if (g.ColumnDefinitions[i].Width != size)
                {
                    g.ColumnDefinitions[i].Width = size;
                }
            }
            else
            {
                Grid.SetRow(kid, i);
                if (g.RowDefinitions[i].Height != size)
                {
                    g.RowDefinitions[i].Height = size;
                }
            }
        }
    }

    private static void Fit<T>(IList<T> parts, int count, Func<T> one)
    {
        while (parts.Count < count)
        {
            parts.Add(one());
        }
        while (parts.Count > count)
        {
            parts.RemoveAt(parts.Count - 1);
        }
    }
}

public sealed class Column() : Stack(across: false);

public sealed class Row() : Stack(across: true);

/// <summary>A surface with its parts one over another.</summary>
public class Box : Node
{
    public IReadOnlyList<Node?> Kids { get; set; } = [];

    protected override IEnumerable<Node?> Within => Kids;
    public Brush? Ground { get; set; }
    public Brush? Line { get; set; }
    public double Stroke { get; set; } = 1;
    public bool Dashed { get; set; }
    public double Radius { get; set; }
    public Thickness Padding { get; set; }

    /// <summary>Tab goes round inside it, as in a dialog, which it is for a screen reader.</summary>
    public bool Dialog { get; set; }

    /// <summary>A click on it, outside its parts.</summary>
    public Action? Taps { get; set; }

    internal override string Kind => Dashed ? "Dashed" : Dialog ? "Dialog" : "Box";

    internal override FrameworkElement Make()
    {
        var g = new Grid();
        if (Dialog)
        {
            g.TabFocusNavigation = KeyboardNavigationMode.Cycle;
            AutomationProperties.SetIsDialog(g, true);
        }
        g.Tapped += (sender, args) =>
        {
            if (Of<Box>(sender).Taps is { } taps && ReferenceEquals(args.OriginalSource, sender))
            {
                args.Handled = true;
                taps();
                Tree.Touch();
            }
        };
        return g;
    }

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var g = (Grid)e;
        g.Background = Ground;
        g.CornerRadius = new CornerRadius(Radius);
        g.Padding = Padding;
        bool lined = Line is not null && Stroke > 0 && !Dashed;
        g.BorderBrush = lined ? Line : null;
        g.BorderThickness = new Thickness(lined ? Stroke : 0);
        Node? dashes = Dashed && Line is not null && Stroke > 0
            ? new Dashes { Line = Line, Stroke = Stroke, Radius = Radius, Margin = new(-Padding.Left, -Padding.Top, -Padding.Right, -Padding.Bottom), Silent = true }
            : null;
        Tree.Children(g.Children, [.. Kids.Prepend(dashes).OfType<Node>()]);
    }
}

/// <summary>The dashed outline of what is off.</summary>
internal sealed class Dashes : Node
{
    public Brush? Line { get; set; }
    public double Stroke { get; set; }
    public double Radius { get; set; }

    internal override FrameworkElement Make() => new Rectangle { IsHitTestVisible = false };

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var r = (Rectangle)e;
        (r.Stroke, r.StrokeThickness, r.RadiusX, r.RadiusY) = (Line, Stroke, Radius, Radius);
        if (before is null)
        {
            r.StrokeDashArray = [4, 3];
        }
    }
}

/// <summary>A drawing of lines and filled parts on a grid of 24.</summary>
public sealed class Picture : Node
{
    public Picture(Drawing drawing, double size = 18, Brush? color = null)
    {
        (Size, Silent) = (size, true);
        Parts = [(drawing.Line, color ?? Skin.Now.Text, 1.8), (drawing.Fill, color ?? Skin.Now.Text, 0)];
    }

    public Picture(Model.Connection state, double size)
    {
        (Size, Box) = (size, ConnectionMark.Box(state));
        Parts = [.. ConnectionMark.Of(state).Select(i => (i.Data, Skin.Of(i.Color), i.Width))];
    }

    private IReadOnlyList<(string Data, Brush Color, double Width)> Parts { get; }
    private double Size { get; }
    private double Box { get; } = 24;

    internal override string Kind => "Picture";

    internal override FrameworkElement Make() => new Viewbox();

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var (v, b) = ((Viewbox)e, (Picture?)before);
        (v.Width, v.Height) = (Size, Size);
        if (b is null || Box != b.Box || !Parts.Select(p => p.Data).SequenceEqual(b.Parts.Select(p => p.Data)))
        {
            var canvas = new Canvas { Width = Box, Height = Box };
            foreach (var (data, _, _) in Parts)
            {
                var path = Shape(data);
                Canvas.SetLeft(path, (Box - 24) / 2);
                Canvas.SetTop(path, (Box - 24) / 2);
                canvas.Children.Add(path);
            }
            v.Child = canvas;
        }
        foreach (var (kid, (_, color, width)) in ((Canvas)v.Child).Children.Zip(Parts))
        {
            var path = (Path)kid;
            (path.Stroke, path.StrokeThickness, path.Fill) = width > 0 ? (color, width, (Brush?)null) : (null, 0, color);
        }
    }

    internal static Path Shape(string data) => (Path)XamlReader.Load(
        "<Path xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\" StrokeStartLineCap=\"Round\" StrokeEndLineCap=\"Round\" " +
        $"StrokeLineJoin=\"Round\" Data=\"{(data.Length > 0 ? data : "M0 0")}\"/>");
}

/// <summary>A QR code, from rows of 1 and 0.</summary>
public sealed class QrPicture(IReadOnlyList<string> rows) : Node
{
    private IReadOnlyList<string> Rows { get; } = rows;

    internal override FrameworkElement Make() => new Viewbox();

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        if (before is QrPicture b && b.Rows.SequenceEqual(Rows))
        {
            return;
        }
        // The dark runs reach a little into the next row, so that no light shows between them.
        var data = new StringBuilder();
        for (int y = 0; y < Rows.Count; y++)
        {
            for (int x = 0; x < Rows[y].Length; x++)
            {
                int from = x;
                while (x < Rows[y].Length && Rows[y][x] == '1')
                {
                    x++;
                }
                if (x > from)
                {
                    data.Append(CultureInfo.InvariantCulture, $"M{from + 4} {y + 4}h{x - from}v1.04h{from - x}z");
                }
            }
        }
        var path = Picture.Shape(data.ToString());
        path.Fill = Skin.Of(0x000000);
        // A reader needs four light modules around the code.
        double side = Rows.Count + 8;
        ((Viewbox)e).Child = new Canvas { Width = side, Height = side, Background = Skin.Of(0xFFFFFF), Children = { path } };
    }
}

public enum Look
{
    Normal,
    Accent,
    Danger,

    /// <summary>A word or an icon without a surface.</summary>
    Plain,

    /// <summary>Plain, in the colour of what takes something away.</summary>
    PlainDanger,

    /// <summary>It is no more than its content, such as a tile, which has a surface of its own.</summary>
    Bare,
}

/// <summary>Something to press.</summary>
public sealed class Push : Node
{
    public Push() => Down = VerticalAlignment.Center;

    public Look Look { get; set; }

    public Node? Kid { get; set; }

    protected override IEnumerable<Node?> Within => [Kid];

    public Action? Does { get; set; }

    /// <summary>A menu that opens instead.</summary>
    public Func<IReadOnlyList<MenuLine>>? Opens { get; set; }

    /// <summary>It stays pressed; null for a button that does not.</summary>
    public bool? On { get; set; }

    /// <summary>The Enter key presses it where the focus is in a field.</summary>
    public bool Default { get; set; }

    /// <summary>The corner's radius; the theme's for buttons when null.</summary>
    public double? Radius { get; set; }

    public Thickness Padding { get; set; } = new(14, 6, 14, 6);

    public HorizontalAlignment Inside { get; set; } = HorizontalAlignment.Center;

    /// <summary>The focus goes to it when it appears.</summary>
    public bool Focus { get; set; }

    public static Push Of(string id, string text, Action? does, Look look = Look.Normal) => new()
    {
        Id = id, Look = look, Does = does, Name = text,
        Kid = new Label(text) { Color = Ink(look), Silent = true, Align = TextAlignment.Center },
    };

    public static Push Of(string id, Drawing drawing, string name, Action? does, double size = 18, Look look = Look.Plain) => new()
    {
        Id = id, Look = look, Does = does, Name = name, Tip = name, Padding = new(7),
        Kid = new Picture(drawing, size, Ink(look)),
    };

    public static Brush Ink(Look look) => look switch
    {
        Look.Accent => Skin.Now.OnAccent,
        Look.Danger or Look.PlainDanger => Skin.Now.Danger,
        Look.Plain => Skin.Now.Accent,
        _ => Skin.Now.Text,
    };

    internal override string Kind => $"Push.{Look}.{On is not null}";

    internal override FrameworkElement Make()
    {
        ButtonBase b = On is null ? new Button() : new ToggleButton();
        var skin = Skin.Now;
        var (rest, over, pressed, line) = Look switch
        {
            Look.Accent => (skin.Accent, Skin.Of(skin.Palette.Accent, 0.88), Skin.Of(skin.Palette.Accent, 0.76), skin.Accent),
            Look.Normal => (skin.Plate, skin.SoftMore, skin.Soft, skin.Line),
            Look.Danger => (skin.SoftDanger, Skin.Of(skin.Palette.Danger, 0.24), skin.SoftDanger, skin.Danger),
            Look.Bare => (Skin.None, Skin.None, Skin.None, Skin.None),
            _ => (Skin.None, skin.Hover, skin.Press, Skin.None),
        };
        foreach (string part in On is null ? new[] { "Button" } : ["ToggleButton", "ToggleButton."])
        {
            // A toggle has its colours for the pressed state too, under names of their own.
            bool on = part.EndsWith('.');
            string stem = part.TrimEnd('.');
            string checkedPart = on ? "Checked" : "";
            b.Resources[$"{stem}Background{checkedPart}"] = on ? skin.SoftMore : rest;
            b.Resources[$"{stem}Background{checkedPart}PointerOver"] = on ? skin.SoftMore : over;
            b.Resources[$"{stem}Background{checkedPart}Pressed"] = on ? skin.Soft : pressed;
            b.Resources[$"{stem}Background{checkedPart}Disabled"] = on ? skin.Soft : rest;
            foreach (string state in new[] { "", "PointerOver", "Pressed", "Disabled" })
            {
                b.Resources[$"{stem}BorderBrush{checkedPart}{state}"] = on ? skin.Accent : line;
                b.Resources[$"{stem}Foreground{checkedPart}{state}"] = Ink(Look);
            }
        }
        b.BorderThickness = new Thickness(Look is Look.Normal or Look.Danger ? Math.Max(1, Math.Min(skin.Style.Stroke, 2)) : 0);
        b.VerticalContentAlignment = VerticalAlignment.Stretch;
        b.Click += (sender, _) =>
        {
            var node = Of<Push>(sender);
            if (sender is ToggleButton t)
            {
                // It shows what is so, which the next state says.
                t.IsChecked = node.On;
            }
            if (node.Opens is { } opens)
            {
                MenuLine.Flyout(opens()).ShowAt((FrameworkElement)sender);
            }
            else
            {
                node.Does?.Invoke();
            }
            Tree.Touch();
        };
        if (Focus)
        {
            b.Loaded += (sender, _) => ((Control)sender).Focus(FocusState.Programmatic);
        }
        return b;
    }

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var b = (ButtonBase)e;
        b.Padding = Look == Look.Bare ? default : Padding;
        b.HorizontalContentAlignment = Look == Look.Bare ? HorizontalAlignment.Stretch : Inside;
        b.CornerRadius = new CornerRadius(Radius ?? Skin.Now.Style.Button);
        if (Enabled != (before?.Enabled ?? true))
        {
            b.Opacity = Opacity * (Enabled ? 1 : 0.45);
        }
        if (b is ToggleButton t && t.IsChecked != On)
        {
            t.IsChecked = On;
        }
        if (Look != Look.Bare && Kid is { Down: VerticalAlignment.Stretch } kid)
        {
            kid.Down = VerticalAlignment.Center;
        }
        Tree.Content(b, Kid);
    }
}

/// <summary>A switch. It shows what is so: after a press it goes back until the next state says the other.</summary>
public sealed class Switch(bool on, Action<bool> changes) : Node
{
    private bool On { get; } = on;
    private Action<bool> Changes { get; } = changes;

    internal override FrameworkElement Make()
    {
        var s = new ToggleSwitch { OnContent = "", OffContent = "", MinWidth = 0 };
        s.Toggled += (sender, _) =>
        {
            var slot = (Slot)((FrameworkElement)sender).Tag;
            bool now = ((ToggleSwitch)sender).IsOn;
            if (!slot.Applies && now != ((Switch)slot.Node).On)
            {
                ((Switch)slot.Node).Changes(now);
                Tree.Touch();
            }
        };
        return s;
    }

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        if (((ToggleSwitch)e).IsOn != On)
        {
            ((ToggleSwitch)e).IsOn = On;
        }
    }
}

/// <summary>A box to tick.</summary>
public sealed class Check(string text, bool on, Action<bool> changes) : Node
{
    private string Text { get; } = text;
    private bool On { get; } = on;
    private Action<bool> Changes { get; } = changes;

    internal override FrameworkElement Make()
    {
        var c = new CheckBox { MinWidth = 0 };
        c.Click += (sender, _) =>
        {
            Of<Check>(sender).Changes(((CheckBox)sender).IsChecked == true);
            Tree.Touch();
        };
        return c;
    }

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        ((CheckBox)e).IsChecked = On;
        if (Text != (before as Check)?.Text)
        {
            ((CheckBox)e).Content = Text;
        }
    }
}

/// <summary>A line to type in.</summary>
public sealed class Field(string text, Action<string> changes) : Node
{
    public string Text { get; } = text;
    private Action<string> Changes { get; } = changes;
    public string Hollow { get; set; } = "";
    public bool Secret { get; set; }
    public bool Mono { get; set; }
    public bool Digits { get; set; }
    public double Size { get; set; } = 14;
    public int Most { get; set; }
    public TextAlignment Align { get; set; } = TextAlignment.Start;

    /// <summary>Enter was pressed.</summary>
    public Action? Enters { get; set; }

    /// <summary>The focus goes to it when this becomes true.</summary>
    public bool Focus { get; set; }

    internal override string Kind => Secret ? "Secret" : "Field";

    public static string OneLine(string text) => text.Trim().ReplaceLineEndings(" ");

    internal override FrameworkElement Make()
    {
        Control box;
        if (Secret)
        {
            var p = new PasswordBox();
            p.PasswordChanged += (sender, _) => Typed(sender, ((PasswordBox)sender).Password);
            box = p;
        }
        else
        {
            var t = new TextBox { IsSpellCheckEnabled = false, IsTextPredictionEnabled = false };
            t.TextChanging += (sender, _) => Typed(sender, sender.Text);
            t.Paste += async (sender, args) =>
            {
                // The system would keep only the first line, and a recovery key has four.
                var clipboard = Clipboard.GetContent();
                if (!clipboard.Contains(StandardDataFormats.Text))
                {
                    return;
                }
                args.Handled = true;
                var box = (TextBox)sender;
                int at = box.SelectionStart;
                string text = OneLine(await clipboard.GetTextAsync());
                box.SelectedText = text;
                box.Select(Math.Min(at + text.Length, box.Text.Length), 0);
            };
            box = t;
        }
        box.KeyDown += (sender, args) =>
        {
            if (args.Key == Windows.System.VirtualKey.Enter && Of<Field>(sender).Enters is { } enters)
            {
                args.Handled = true;
                enters();
                Tree.Touch();
            }
        };
        if (Focus)
        {
            box.Loaded += (sender, _) =>
            {
                ((Control)sender).Focus(FocusState.Programmatic);
                (sender as TextBox)?.SelectAll();
            };
        }
        return box;

        static void Typed(object sender, string text)
        {
            var node = Of<Field>(sender);
            if (text != node.Text)
            {
                node.Changes(text);
                Tree.Touch();
            }
        }
    }

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var b = before as Field;
        var box = (Control)e;
        box.FontSize = Size;
        if (Mono)
        {
            box.FontFamily = Skin.Mono;
        }
        if (box is PasswordBox p)
        {
            (p.PlaceholderText, p.MaxLength) = (Hollow, Most);
            if (p.Password != Text)
            {
                p.Password = Text;
            }
        }
        else if (box is TextBox t)
        {
            (t.PlaceholderText, t.MaxLength, t.TextAlignment) = (Hollow, Most, Align);
            if (b is null && Digits)
            {
                t.InputScope = new InputScope { Names = { new InputScopeName(InputScopeNameValue.Number) } };
            }
            if (t.Text != Text)
            {
                t.Text = Text;
                t.SelectionStart = Text.Length;
            }
        }
        if (b is { Focus: false } && Focus)
        {
            box.Focus(FocusState.Programmatic);
        }
    }
}

/// <summary>One of several, from a list that drops down.</summary>
public sealed class Pick(IReadOnlyList<(string Value, string Text)> choices, string chosen, Action<string> changes) : Node
{
    private IReadOnlyList<(string Value, string Text)> Choices { get; } = choices;
    private string Chosen { get; } = chosen;
    private Action<string> Changes { get; } = changes;

    internal override FrameworkElement Make()
    {
        var c = new ComboBox();
        c.SelectionChanged += (sender, _) =>
        {
            var slot = (Slot)((FrameworkElement)sender).Tag;
            var node = (Pick)slot.Node;
            int at = ((ComboBox)sender).SelectedIndex;
            if (!slot.Applies && at >= 0 && node.Choices[at].Value != node.Chosen)
            {
                node.Changes(node.Choices[at].Value);
                Tree.Touch();
            }
        };
        return c;
    }

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var c = (ComboBox)e;
        if (before is not Pick b || !b.Choices.SequenceEqual(Choices))
        {
            c.Items.Clear();
            foreach (var (value, text) in Choices)
            {
                c.Items.Add(text);
            }
        }
        int at = Choices.Select(x => x.Value).ToList().IndexOf(Chosen);
        if (c.SelectedIndex != at)
        {
            c.SelectedIndex = at;
        }
    }
}

/// <summary>What does not fit scrolls down.</summary>
public sealed class Scroll(Node kid) : Node
{
    protected override IEnumerable<Node?> Within => [Kid];

    private Node Kid { get; } = kid;

    internal override FrameworkElement Make() => new ScrollViewer
    {
        HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled, HorizontalScrollMode = ScrollMode.Disabled,
        VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalContentAlignment = HorizontalAlignment.Stretch,
    };

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        Tree.Content((ContentControl)e, Kid);
    }
}

/// <summary>How far something is, from 0 to 1; null while that is not known.</summary>
public sealed class Progress(double? part) : Node
{
    private double? Part { get; } = part;

    internal override FrameworkElement Make() => new ProgressBar { Maximum = 1 };

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var p = (ProgressBar)e;
        if (p.IsIndeterminate != Part is null)
        {
            p.IsIndeterminate = Part is null;
        }
        p.Value = Part ?? 0;
    }
}

/// <summary>Something is under way.</summary>
public sealed class Ring : Node
{
    public double Size { get; set; } = 20;

    internal override FrameworkElement Make() => new ProgressRing { IsActive = true, MinWidth = 0, MinHeight = 0 };

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        (e.Width, e.Height) = (Size, Size);
    }
}

/// <summary>A part that takes the focus without being a button, as a tile that is dragged.</summary>
public sealed class Handle(Node kid) : Node
{
    protected override IEnumerable<Node?> Within => [Kid];

    private Node Kid { get; } = kid;

    internal override FrameworkElement Make() => new ContentControl
    {
        IsTabStop = true, UseSystemFocusVisuals = true,
        HorizontalContentAlignment = HorizontalAlignment.Stretch, VerticalContentAlignment = VerticalAlignment.Stretch,
    };

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        Tree.Content((ContentControl)e, Kid);
    }
}

/// <summary>An element of the system that the tree only places, as the camera's picture. One key is one element.</summary>
public sealed class Foreign(Func<FrameworkElement> make) : Node
{
    internal override FrameworkElement Make() => make();
}
