// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Ui;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Printing;
using Windows.Foundation;
using Windows.Graphics.Printing;

namespace Cbb.Shell;

/// <summary>Prints the recovery sheet: its QR code and its lines, black on white. Nothing of it is written anywhere else.</summary>
internal static class Paper
{
    private const double Code = 200, Text = 15;

    public static async Task Print(nint window, string title, IReadOnlyList<string> lines, IReadOnlyList<string> modules)
    {
        var manager = PrintManagerInterop.GetForWindow(window);
        var paper = new PrintDocument();
        var source = paper.DocumentSource;
        var page = Page(lines, modules);
        paper.Paginate += (_, _) => paper.SetPreviewPageCount(1, PreviewPageCountType.Final);
        paper.GetPreviewPage += (_, args) => paper.SetPreviewPage(args.PageNumber, page);
        paper.AddPages += (_, _) =>
        {
            paper.AddPage(page);
            paper.AddPagesComplete();
        };
        void Asked(PrintManager sender, PrintTaskRequestedEventArgs args) => args.Request.CreatePrintTask(title, give => give.SetSource(source));
        manager.PrintTaskRequested += Asked;
        try
        {
            await PrintManagerInterop.ShowPrintUIForWindowAsync(window);
        }
        finally
        {
            manager.PrintTaskRequested -= Asked;
        }
    }

    private static Grid Page(IReadOnlyList<string> lines, IReadOnlyList<string> modules)
    {
        var black = new SolidColorBrush(Colors.Black);
        var all = new StackPanel { Spacing = 24, HorizontalAlignment = HorizontalAlignment.Center };
        if (modules.Count > 0)
        {
            var dark = new GeometryGroup { FillRule = FillRule.Nonzero };
            double side = Code / modules.Count;
            for (int y = 0; y < modules.Count; y++)
            {
                for (int x = 0; x < modules[y].Length; x++)
                {
                    if (modules[y][x] == '1')
                    {
                        dark.Children.Add(new RectangleGeometry { Rect = new Rect(x * side, y * side, side, side) });
                    }
                }
            }
            all.Children.Add(new Microsoft.UI.Xaml.Shapes.Path { Data = dark, Fill = black, Width = Code, Height = Code, HorizontalAlignment = HorizontalAlignment.Center });
        }
        var text = new StackPanel { Spacing = 4 };
        foreach (string line in lines)
        {
            text.Children.Add(new TextBlock { Text = line, FontFamily = Skin.Mono, FontSize = Text, Foreground = black, FlowDirection = FlowDirection.LeftToRight });
        }
        all.Children.Add(text);
        return new Grid { Background = new SolidColorBrush(Colors.White), Padding = new Thickness(72), RequestedTheme = ElementTheme.Light, Children = { all } };
    }
}
