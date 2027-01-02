// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Look;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using static Cbb.Texts.Words;
using Picture = Cbb.Ui.Picture;

namespace Cbb.Views;

/// <summary>The parts that the screens share.</summary>
internal static class Parts
{
    public const double Small = 8, Medium = 12, Large = 20;

    public static Skin Paint => Skin.Now;

    /// <summary>A card over the devices or beside them.</summary>
    public static Box Card(params IReadOnlyList<Node?> kids) => new()
    {
        Ground = Paint.Surface, Line = Paint.Line, Stroke = Paint.Style.Stroke, Radius = Paint.Style.Card, Padding = new(Medium),
        Kids = [new Column { Gap = Small, Kids = kids }],
    };

    /// <summary>Rows under one another with lines between them.</summary>
    public static Box Rows(params IReadOnlyList<Node?> rows) => new()
    {
        Ground = Paint.Surface, Line = Paint.Line, Stroke = Paint.Style.Stroke, Radius = Paint.Style.Card,
        Kids = [new Column { Kids = [.. rows.OfType<Node>().SelectMany((r, i) => i == 0 ? (Node[])[r] : [Divider, r])] }],
    };

    public static Node Divider => new Box { Ground = Paint.Line, Height = 1, Opacity = 0.5, Silent = true };

    public static Label Title(string text) => new(text) { Size = 18, Bold = true };

    public static Label Strong(string text) => new(text) { Bold = true };

    public static Label Dim(string text, double size = 14) => new(text) { Color = Paint.Dim, Size = size };

    /// <summary>Why something did not work; a screen reader says it at once.</summary>
    public static Label? Problem(string id, string? text) =>
        string.IsNullOrEmpty(text) ? null : new(text) { Id = id, Color = Paint.Danger, Selects = true, Live = true, Key = id };

    /// <summary>A word with its icon before it.</summary>
    public static Row Line(Drawing icon, Node text, Brush? color = null, double size = 18) => new()
    {
        Gap = Small, Kids = [new Picture(icon, size, color ?? Paint.Text) { Down = VerticalAlignment.Top, Margin = new(0, 1, 0, 0) }, Grow(text)],
    };

    public static T Grow<T>(T node) where T : Node
    {
        node.Grows = true;
        return node;
    }

    public static T At<T>(T node, HorizontalAlignment? across = null, VerticalAlignment? down = null) where T : Node
    {
        (node.Across, node.Down) = (across ?? node.Across, down ?? node.Down);
        return node;
    }

    public static Node Space => new Box { Grows = true, Silent = true };

    /// <summary>A ring and what it waits for.</summary>
    public static Node Waits(string id, string text, Node? more = null) => new Row
    {
        Id = id + ".row", Gap = Small,
        Kids =
        [
            new Ring { Size = 18, Down = VerticalAlignment.Center, Silent = true },
            new Label(text) { Id = id, Color = Paint.Dim, Live = true, Grows = true, Down = VerticalAlignment.Center }, more,
        ],
    };

    public static string Waiting(Screen.Types.Wait.Types.What what) => what switch
    {
        Screen.Types.Wait.Types.What.Copy => T("Looking for a copy of the group…"),
        Screen.Types.Wait.Types.What.Card => T("Touch the YubiKey when it blinks, and keep it plugged in until this message goes."),
        Screen.Types.Wait.Types.What.Engine => T("CBB does not answer. This goes on by itself once it is back."),
        Screen.Types.Wait.Types.What.Move => T("Making this device the main device…"),
        _ => T("One moment…"),
    };

    /// <summary>The screen goes on once CBB is back.</summary>
    public static Node? Away(Screen? screen) => screen?.Waits() != Screen.Types.Wait.Types.What.Engine ? null
        : new Label(Waiting(Screen.Types.Wait.Types.What.Engine)) { Id = screen.Name + ".away", Color = Paint.Dim, Live = true };

    /// <summary>A button of a screen of the shared logic: there when the screen has it, and pressed only while it can be.</summary>
    public static Push? Press(Ui ui, Screen screen, string button, string text, Cbb.Ui.Look look = Cbb.Ui.Look.Normal, Action? does = null)
    {
        if (!screen.Has(button))
        {
            return null;
        }
        var push = Push.Of(button, text, does ?? (() => _ = ui.Model.Say(screen.Name, button)), look);
        push.Enabled = screen.Can(button);
        return push;
    }

    /// <summary>What a device is, bright while it is online.</summary>
    public static Node Icon(Device d, double size) => new Box
    {
        Width = size, Height = size, Radius = size * 0.3, Ground = d.IsOnline() ? Paint.Soft : Skin.Of(Paint.Palette.Line, 0.5), Opacity = d.IsOnline() ? 1 : 0.5,
        Across = HorizontalAlignment.Left, Silent = true,
        Kids =
        [
            new Picture(Shapes.Of(d.FormOf()), size * 0.58, d.IsOnline() ? Paint.Accent : Paint.Dim)
            {
                Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center,
            },
        ],
    };

    /// <summary>The marks of a device as their icons alone; the legend under the tiles names them.</summary>
    public static Node? Marks(Device d, double size = 14)
    {
        DeviceMark[] marks = [.. d.Marks()];
        return marks.Length == 0 ? null : new Row
        {
            Gap = 4, Down = VerticalAlignment.Center, Silent = true,
            Kids = [.. marks.Select(m => new Picture(Shapes.Of(m), size) { Key = m, Tip = m.Title() })],
        };
    }

    /// <summary>The same marks with their words.</summary>
    public static Node? Chips(Device d)
    {
        DeviceMark[] marks = [.. d.Marks()];
        return marks.Length == 0 ? null : new Wrap
        {
            Kids =
            [
                .. marks.Select(m => new Box
                {
                    Key = m, Ground = Paint.Soft, Radius = 10, Padding = new(7, 2, 8, 3),
                    Kids = [new Row { Gap = 4, Kids = [new Picture(Shapes.Of(m), 12) { Down = VerticalAlignment.Center }, new Label(m.Title()) { Size = 12 }] }],
                }),
            ],
        };
    }

    /// <summary>What a device is for a screen reader: its name, whether it is online, its system and its marks.</summary>
    public static string Spoken(Device d) => string.Join(", ", ((string[])
    [
        d.Shown(), d.IsOnline() ? T("online") : T("offline"), d.System(), d.Standing?.Muted == true ? T("muted") : "", .. d.Marks().Select(m => m.Title()),
    ]).Where(s => s.Length > 0));

    /// <summary>The names, the number and the size of files.</summary>
    public static Node Sum(FilesScreen.Types.Sum sum) => new Column
    {
        // Of thousands the first few are enough for one line.
        Kids =
        [
            new Label(string.Join(", ", sum.Names.Take(5))) { Lines = 1, Color = Paint.Dim, Size = 13 },
            Dim(T("Files: %lld · %@", sum.Files, Size(sum.Size)), 13),
        ],
    };

    /// <summary>A note that fills the page, for what is empty or failed.</summary>
    public static Node Notice(Drawing icon, string title, string text, Node? action = null) => new Column
    {
        Gap = Medium, MaxWidth = 420, Grows = true, Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center,
        Kids =
        [
            new Picture(icon, 44, Paint.Accent) { Across = HorizontalAlignment.Center },
            new Label(title) { Size = 18, Bold = true, Align = TextAlignment.Center, Heading = true },
            new Label(text) { Align = TextAlignment.Center, Selects = true },
            action is null ? null : At(action, HorizontalAlignment.Center),
        ],
    };

    /// <summary>The names of the times that a mute lasts.</summary>
    public static IReadOnlyList<MenuLine> Times(Action<ulong> mutes) =>
        [.. Enum.GetValues<MuteTime>().Select(t => new MenuLine(t.Title(), () => mutes(t.Ms())))];
}
