// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;

namespace Cbb.Ui;

/// <summary>Tiles in rows: as many columns as fit, all of one width and height.</summary>
public sealed class Tiles : Node
{
    public IReadOnlyList<Node?> Kids { get; set; } = [];
    public double Least { get; set; }
    public double Most { get; set; }
    public double Tall { get; set; }
    public double Gap { get; set; }

    internal override FrameworkElement Make() => new TilesPanel();

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var p = (TilesPanel)e;
        if ((p.Least, p.Most, p.Tall, p.Gap) != (Least, Most, Tall, Gap))
        {
            (p.Least, p.Most, p.Tall, p.Gap) = (Least, Most, Tall, Gap);
            p.InvalidateMeasure();
        }
        Tree.Children(p.Children, [.. Kids.OfType<Node>()]);
    }
}

public sealed partial class TilesPanel : Panel
{
    public double Least { get; set; }
    public double Most { get; set; }
    public double Tall { get; set; }
    public double Gap { get; set; }

    private (int Columns, double Width) Fit(double width)
    {
        int columns = double.IsInfinity(width) ? Math.Max(1, Children.Count) : Math.Max(1, (int)((width + Gap) / (Least + Gap)));
        return (columns, double.IsInfinity(width) ? Least : Math.Min(Most, (width - (Gap * (columns - 1))) / columns));
    }

    protected override Size MeasureOverride(Size availableSize)
    {
        var (columns, width) = Fit(availableSize.Width);
        foreach (var kid in Children)
        {
            kid.Measure(new Size(width, Tall));
        }
        int rows = (Children.Count + columns - 1) / columns;
        return new Size((columns * width) + ((columns - 1) * Gap), Math.Max(0, (rows * Tall) + ((rows - 1) * Gap)));
    }

    protected override Size ArrangeOverride(Size finalSize)
    {
        var (columns, width) = Fit(finalSize.Width);
        for (int i = 0; i < Children.Count; i++)
        {
            Children[i].Arrange(new Rect(i % columns * (width + Gap), i / columns * (Tall + Gap), width, Tall));
        }
        return finalSize;
    }
}

/// <summary>Parts placed by where their middles are, as parts of the smaller side around the centre.</summary>
public sealed class Places : Node
{
    /// <summary>Each part, with its distance from the centre across and down.</summary>
    public IReadOnlyList<(Node Kid, double X, double Y)> Kids { get; set; } = [];

    /// <summary>The circles behind them, by their radius.</summary>
    public IReadOnlyList<double> Rings { get; set; } = [];
    public Brush? Line { get; set; }

    internal override FrameworkElement Make() => new PlacesPanel();

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var p = (PlacesPanel)e;
        Tree.Children(p.Children, [.. Rings.Select((_, i) => new Circle { Key = "ring" + i, Line = Line, Silent = true }), .. Kids.Select(k => k.Kid)]);
        (p.Rings, p.At) = ([.. Rings], [.. Kids.Select(k => new Point(k.X, k.Y))]);
        p.InvalidateMeasure();
    }
}

internal sealed class Circle : Node
{
    public Brush? Line { get; set; }

    internal override FrameworkElement Make() => new Microsoft.UI.Xaml.Shapes.Ellipse { IsHitTestVisible = false, StrokeThickness = 1 };

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        ((Microsoft.UI.Xaml.Shapes.Ellipse)e).Stroke = Line;
    }
}

public sealed partial class PlacesPanel : Panel
{
    public double[] Rings { get; set; } = [];
    public Point[] At { get; set; } = [];

    protected override Size MeasureOverride(Size availableSize)
    {
        var size = new Size(double.IsInfinity(availableSize.Width) ? 400 : availableSize.Width, double.IsInfinity(availableSize.Height) ? 400 : availableSize.Height);
        foreach (var kid in Children)
        {
            kid.Measure(size);
        }
        return size;
    }

    protected override Size ArrangeOverride(Size finalSize)
    {
        double side = Math.Min(finalSize.Width, finalSize.Height);
        var (cx, cy) = (finalSize.Width / 2, finalSize.Height / 2);
        for (int i = 0; i < Children.Count; i++)
        {
            if (i < Rings.Length)
            {
                double r = Rings[i] * side;
                Children[i].Arrange(new Rect(cx - r, cy - r, 2 * r, 2 * r));
                continue;
            }
            var at = At[i - Rings.Length];
            var size = Children[i].DesiredSize;
            Children[i].Arrange(new Rect(cx + (at.X * side) - (size.Width / 2), cy + (at.Y * side) - (size.Height / 2), size.Width, size.Height));
        }
        return finalSize;
    }
}

/// <summary>Parts that go to the next line where the width ends.</summary>
public sealed class Wrap : Node
{
    public IReadOnlyList<Node?> Kids { get; set; } = [];
    public double Gap { get; set; } = 6;

    internal override FrameworkElement Make() => new WrapPanel();

    internal override void Apply(FrameworkElement e, Node? before)
    {
        base.Apply(e, before);
        var p = (WrapPanel)e;
        p.Gap = Gap;
        Tree.Children(p.Children, [.. Kids.OfType<Node>()]);
    }
}

public sealed partial class WrapPanel : Panel
{
    public double Gap { get; set; }

    private double Lay(double width, bool arrange)
    {
        double x = 0, y = 0, tall = 0;
        foreach (var kid in Children)
        {
            var size = kid.DesiredSize;
            if (x > 0 && x + size.Width > width)
            {
                (x, y, tall) = (0, y + tall + Gap, 0);
            }
            if (arrange)
            {
                kid.Arrange(new Rect(x, y, size.Width, size.Height));
            }
            (x, tall) = (x + size.Width + Gap, Math.Max(tall, size.Height));
        }
        return y + tall;
    }

    protected override Size MeasureOverride(Size availableSize)
    {
        foreach (var kid in Children)
        {
            kid.Measure(availableSize);
        }
        double all = Children.Sum(k => k.DesiredSize.Width + Gap) - Gap;
        return new Size(Math.Max(0, Math.Min(all, availableSize.Width)), Lay(availableSize.Width, arrange: false));
    }

    protected override Size ArrangeOverride(Size finalSize)
    {
        Lay(finalSize.Width, arrange: true);
        return finalSize;
    }
}

/// <summary>What the window stands on: the theme's ground with its grid or its light.</summary>
public sealed class Ground : Node
{
    internal override FrameworkElement Make() => new GroundPanel(Skin.Now) { IsHitTestVisible = false };
}

public sealed partial class GroundPanel : Panel
{
    private const double Step = 24;
    private readonly Skin _skin;
    private readonly Microsoft.UI.Xaml.Shapes.Path _lines = new();

    public GroundPanel(Skin skin)
    {
        _skin = skin;
        Background = skin.Background;
        _lines.Fill = skin.Grid;
        if (skin.Style.Grid)
        {
            Children.Add(_lines);
        }
        else if (skin.Glow is { } glow)
        {
            Children.Add(new Microsoft.UI.Xaml.Shapes.Rectangle { Fill = glow });
        }
        SizeChanged += (_, args) => Draw(args.NewSize);
    }

    private void Draw(Size size)
    {
        if (!_skin.Style.Grid)
        {
            return;
        }
        // Where two lines cross they are no darker.
        var all = new GeometryGroup { FillRule = FillRule.Nonzero };
        for (double x = Step; x < size.Width; x += Step)
        {
            all.Children.Add(new RectangleGeometry { Rect = new(x, 0, 1, size.Height) });
        }
        for (double y = Step; y < size.Height; y += Step)
        {
            all.Children.Add(new RectangleGeometry { Rect = new(0, y, size.Width, 1) });
        }
        _lines.Data = all;
    }

    protected override Size MeasureOverride(Size availableSize)
    {
        foreach (var kid in Children)
        {
            kid.Measure(availableSize);
        }
        return default;
    }

    protected override Size ArrangeOverride(Size finalSize)
    {
        foreach (var kid in Children)
        {
            kid.Arrange(new Rect(default, finalSize));
        }
        return finalSize;
    }
}
