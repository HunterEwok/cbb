// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Look;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Microsoft.UI.Xaml;
using Windows.System;
using static Cbb.Texts.Words;
using static Cbb.Views.Parts;
using Picture = Cbb.Ui.Picture;

namespace Cbb.Views;

/// <summary>
/// The one window: the devices of the group as tiles, a list or on orbits
/// around this one, the card of the chosen device beside them, and over them
/// where the group stands with the two switches, Internet and CBB
/// (docs/apps.md, "The reference apps").
/// </summary>
internal static class MainView
{
    public static Node Of(Ui ui)
    {
        var model = ui.Model;
        var chosen = model.Devices.FirstOrDefault(d => d.Key() == model.Selected);
        return new Box
        {
            Id = "window", Sized = s => ui.Height = s.Height,
            Kids =
            [
                new Ground { Key = Paint },
                model.Covering is { } cover ? Covering(cover) : new Column
                {
                    Keys = key => DeletesSelected(ui, key),
                    Kids =
                    [
                        Top(ui),
                        new Row
                        {
                            Grows = true,
                            Kids = [new Column { Key = "main", Gap = Medium, Margin = new(Large, 4, Large, Medium), Grows = true, Kids = Body(ui) }, Panel(ui, chosen)],
                        },
                    ],
                },
                .. Sheets.Of(ui),
            ],
        };
    }

    private static IReadOnlyList<Node?> Body(Ui ui)
    {
        var model = ui.Model;
        if (model.Problem is { } problem)
        {
            return [Notice(Shapes.Warning, T("The service does not answer"), problem)];
        }
        if (model.State is null)
        {
            return [new Ring { Size = 36, Grows = true, Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center, Name = T("One moment…") }];
        }
        if (!model.InGroup)
        {
            return [StartView.Of(ui)];
        }
        return
        [
            Header(ui),
            Cards.Of(ui),
            DevicesView.Of(ui),
            model.Message is { } message ? new Label(message) { Id = "message", Key = "message", Color = Paint.Dim, Size = 13, Selects = true, Live = true } : null,
            Foot(ui),
        ];
    }

    private static Node? Panel(Ui ui, Device? chosen) =>
        !ui.Model.InGroup || ui.Model.Problem is not null || chosen is null ? null : DevicePanel.Of(ui, chosen);

    /// <summary>While a change of the whole window runs, such as leaving, the old screen goes at once.</summary>
    private static Column Covering(string text) => new()
    {
        Key = "covering", Id = "covering", Gap = Medium, Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center,
        Kids = [new Ring { Size = 36, Across = HorizontalAlignment.Center }, new Label(text) { Size = 18, Bold = true, Live = true }],
    };

    /// <summary>The window's own line: its name, by which it is moved, and its buttons.</summary>
    private static Row Top(Ui ui)
    {
        var model = ui.Model;
        bool there = model.InGroup && model.Problem is null && model.Covering is null;
        var add = Push.Of("add", Shapes.Add, T("Add a device"), () => model.Join(AD.Screen), look: model.HighlightsAdd ? Cbb.Ui.Look.Accent : Cbb.Ui.Look.Plain);
        add.Tip = T("Add a device") + " (Ctrl+N)";
        var view = Push.Of("view", Shapes.Tiles, T("View"), null);
        view.Opens = () => ViewMenu(ui);
        return new Row
        {
            Height = 48, Gap = 2, Margin = new(Large, 0, 6, 0),
            Kids =
            [
                new Foreign(() =>
                {
                    var grip = new Microsoft.UI.Xaml.Controls.Border { Background = Skin.None };
                    grip.Loaded += (_, _) => ui.Grip?.Invoke(grip);
                    return grip;
                }) { Grows = true, Silent = true },
                there ? At(view, down: VerticalAlignment.Center) : null,
                there && model.IsAdmin ? At(add, down: VerticalAlignment.Center) : null,
                At(Push.Of("settings", Shapes.Settings, T("Settings"), () => model.Open(new Sheet.Settings())), down: VerticalAlignment.Center),
                new Box { Width = ui.Caption, Silent = true },
            ],
        };
    }

    /// <summary>How the window shows the devices.</summary>
    private static IReadOnlyList<MenuLine> ViewMenu(Ui ui)
    {
        var settings = ui.Model.Settings;
        MenuLine Layout(string value, string text) => new(text, () => Shows(ui, value)) { On = settings.Layout == value, Id = "view." + value };
        MenuLine Size(string value, string text) => new(text, () =>
        {
            settings.TileSize = value;
            ui.Model.SettingsChanged();
        }) { On = settings.TileSize == value, Id = "size." + value };
        return
        [
            Layout("tiles", T("Tiles")), Layout("list", T("List")), Layout("orbit", T("Orbit")),
            MenuLine.Between,
            Size("auto", T("Tile size to fit")), Size("large", T("Large tiles")), Size("normal", T("Normal tiles")),
            MenuLine.Between,
            new(ui.Arranging ? T("Done arranging") : T("Arrange devices"), () => ui.Arranging = !ui.Arranging) { Id = "arrange" },
        ];
    }

    private static void Shows(Ui ui, string layout)
    {
        ui.Model.Settings.Layout = layout;
        ui.Model.SettingsChanged();
    }

    /// <summary>The keys of the window: Ctrl with N, F and 1 to 3. True when one of them did something.</summary>
    public static bool Pressed(Ui ui, Chord chord)
    {
        var model = ui.Model;
        if (!chord.Ctrl || !model.InGroup || model.Problem is not null || model.Covering is not null || model.Sheets.Count > 0)
        {
            return false;
        }
        switch (chord.Key)
        {
            case VirtualKey.N when model.IsAdmin:
                model.Join(AD.Screen);
                break;
            case VirtualKey.F:
                (ui.Finds, ui.FindFocus) = (true, true);
                break;
            case VirtualKey.Number1:
                Shows(ui, "tiles");
                break;
            case VirtualKey.Number2:
                Shows(ui, "list");
                break;
            case VirtualKey.Number3:
                Shows(ui, "orbit");
                break;
            default:
                return false;
        }
        Tree.Touch();
        return true;
    }

    /// <summary>Delete removes the chosen device, after the same question as its card's Remove.</summary>
    private static bool DeletesSelected(Ui ui, Chord chord)
    {
        if (chord.Key != VirtualKey.Delete || ui.Model.Screen(DC.Screen) is not { Device.Device: { } device } card || device.Key() != ui.Model.Selected || !card.Can(DC.Remove))
        {
            return false;
        }
        DevicePanel.AskRemove(ui, card);
        return true;
    }

    /// <summary>The group in a line: how many of its devices are online, with the two switches.</summary>
    private static Column Header(Ui ui)
    {
        var model = ui.Model;
        var screen = model.Screen(HM.Screen);
        return new Column
        {
            Key = "header", Gap = Small,
            Kids =
            [
                new Row
                {
                    Gap = Large,
                    Kids =
                    [
                        new Column
                        {
                            Gap = 2, Grows = true,
                            Kids =
                            [
                                new Label(T("%lld of %lld online", model.Devices.Count(d => d.IsOnline()), model.Devices.Count)) { Id = "online", Size = 22, Bold = true, Heading = true },
                                new Label(model.State!.Engine.Group) { Id = "group", Size = 12, Mono = true, Color = Paint.Dim, Lines = 1, Tip = model.State.Engine.Group },
                            ],
                        },
                        screen?.Home is { } home ? Switches(ui, screen, home) : null,
                    ],
                },
                Problem("HM.problem", model.ProblemOf(screen)),
            ],
        };
    }

    /// <summary>The two switches: Internet and CBB.</summary>
    private static Row Switches(Ui ui, Screen screen, HomeScreen home) => new()
    {
        Gap = 10, Down = VerticalAlignment.Center,
        Kids =
        [
            Round(ui, screen, home.Internet, HM.InternetOn, HM.InternetOff, Shapes.Web, T("Internet"),
                T("Sync with your devices over the internet when they are not on the local network")),
            Round(ui, screen, home.On, HM.On, HM.Off, Shapes.Power, "CBB", "CBB"),
        ],
    };

    private static Push Round(Ui ui, Screen screen, bool on, string turnsOn, string turnsOff, Drawing icon, string name, string tip) => new()
    {
        Key = turnsOn, Id = screen.Has(turnsOn) ? turnsOn : turnsOff, Name = name, Tip = tip, On = on, Enabled = screen.Can(turnsOn) || screen.Can(turnsOff),
        Look = Cbb.Ui.Look.Plain, Radius = 20, Width = 40, Height = 40, Padding = default,
        Does = () => _ = ui.Model.Say(HM.Screen, on ? turnsOff : turnsOn),
        // What is off is struck through, so that no colour has to say it.
        Kid = new Picture(on ? icon : new Drawing(icon.Line + "M4 4L20 20", icon.Fill), 22, on ? Paint.Accent : Paint.Dim)
        {
            Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center,
        },
    };

    /// <summary>Small at the bottom: how the exchange stands and what the icons of the tiles mean.</summary>
    private static Row Foot(Ui ui)
    {
        var model = ui.Model;
        var state = Connections.Of(model.Screen(HM.Screen));
        var first = model.State!.Why.FirstOrDefault(w => w.Level != Why.Types.Level.Info);
        var mark = new Box
        {
            Width = 34, Height = 34, Radius = 17, Ground = Skin.Of(ConnectionMark.Ground(state)),
            Kids = [new Picture(state, 30) { Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center }],
        };
        Node connection = state.Explained()
            ? new Push
            {
                Key = "connection", Id = "why", Look = Cbb.Ui.Look.Bare, Radius = 17, Kid = mark, Name = state.Title(), Hint = T("Why it does not sync"),
                Tip = first is null ? state.Title() : Told.Why(first), Does = () => model.Open(new Sheet.Why()),
            }
            : new Box { Key = "connection", Id = "connection", Name = state.Title(), Tip = state.Title(), Kids = [mark] };
        return new Row
        {
            Key = "foot", Gap = Medium,
            Kids =
            [
                connection,
                .. model.Devices.SelectMany(d => d.Marks()).Distinct().Order().Select(m => new Row
                {
                    Key = m, Gap = 4, Down = VerticalAlignment.Center, Silent = true,
                    Kids = [new Picture(Shapes.Of(m), 13, Paint.Dim) { Down = VerticalAlignment.Center }, Dim(m.Title(), 12)],
                }),
                Space,
            ],
        };
    }
}
