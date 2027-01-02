// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Look;
using Cbb.Model;
using Cbb.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using Windows.System;
using static Cbb.Texts.Words;
using static Cbb.Views.Parts;
using Picture = Cbb.Ui.Picture;

namespace Cbb.Views;

/// <summary>
/// The devices: as tiles or a list in the person's own order with its
/// collections, on orbits around this device, or those that a search finds
/// (docs/apps.md, "Collections and the order of the tiles").
/// </summary>
internal static class DevicesView
{
    /// <summary>With more other devices than fit the window it offers a search.</summary>
    private const int Many = 12;

    /// <summary>How many devices the inner orbit holds before the outer one starts.</summary>
    private const int Inner = 6;

    public static Node Of(Ui ui)
    {
        var model = ui.Model;
        Device[] others = [.. model.Others];
        var opened = model.Shelves.OfType<Shelf.Many>().FirstOrDefault(m => m.Collection.Id == ui.Opened);
        if (ui.Opened is not null && opened is null)
        {
            // A collection that a move emptied goes, and its page with it.
            (ui.Opened, ui.Arranging) = (null, false);
        }
        bool finds = ui.Finds || others.Length > Many;
        bool searching = finds && (ui.Query.Length > 0 || ui.OnlineOnly);
        if (searching)
        {
            ui.Arranging = false;
        }
        string layout = model.Settings.Layout;
        Node shown;
        if (others.Length == 0)
        {
            shown = Notice(Shapes.Add, T("No other devices yet"), T("Add one with the + button."));
            finds = false;
        }
        else if (searching)
        {
            Device[] found =
            [
                .. model.Devices.Where(d => (ui.Query.Length == 0 || Contains(d.Shown(), ui.Query) || Contains(d.System(), ui.Query)) && (!ui.OnlineOnly || d.IsOnline())),
            ];
            shown = found.Length == 0
                ? new Label(T("No devices match.")) { Id = "no-match", Color = Paint.Dim, Grows = true, Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center }
                : Shelf(ui, [.. found.Select(d => new Shelf.One(d))], layout == "list", plain: true);
        }
        else if (opened is not null)
        {
            shown = Page(ui, opened, layout == "list");
            finds = false;
        }
        else
        {
            shown = layout == "orbit" && !ui.Arranging ? Orbit(ui, others) : Shelf(ui, model.Shelves, layout == "list");
        }
        return new Column
        {
            Key = "devices", Grows = true, Gap = Medium, Sized = s => Roomed(ui, s),
            Kids = [finds ? Search(ui) : null, ui.Arranging ? Bar(ui) : null, Grow(shown)],
        };
    }

    private static bool Contains(string text, string part) => Culture.CompareInfo.IndexOf(text, part, System.Globalization.CompareOptions.IgnoreCase) >= 0;

    private static void Roomed(Ui ui, Windows.Foundation.Size size)
    {
        if (ui.Room != size)
        {
            ui.Room = size;
            Tree.Touch();
        }
    }

    private static TileMetrics Metrics(Ui ui) =>
        TileMetrics.Choose(ui.Model.Settings.TileSize, Math.Max(ui.Model.Shelves.Count, 1), ui.Room.Width, ui.Room.Height);

    // MARK: The search

    private static Row Search(Ui ui)
    {
        bool focus = ui.FindFocus;
        ui.FindFocus = false;
        return new Row
        {
            Key = "search", Gap = Small,
            Kids =
            [
                new Field(ui.Query, text => ui.Query = text)
                {
                    Id = "search", Hollow = T("Search devices"), Name = T("Search devices"), Grows = true, Focus = focus,
                    Keys = chord =>
                    {
                        if (chord.Key != VirtualKey.Escape)
                        {
                            return false;
                        }
                        (ui.Query, ui.Finds) = ("", false);
                        Tree.Touch();
                        return true;
                    },
                },
                new Push
                {
                    Id = "online-only", Name = T("Online"), On = ui.OnlineOnly, Does = () => ui.OnlineOnly = !ui.OnlineOnly,
                    Kid = new Label(T("Online")) { Silent = true },
                },
            ],
        };
    }

    // MARK: Tiles and the list

    private static Node Shelf(Ui ui, IReadOnlyList<Shelf> shelves, bool list, bool plain = false)
    {
        string? me = ui.Model.This?.Key();
        // This device stays first: the moves leave it out.
        Tile[] level = [.. shelves.Where(s => s is not Model.Shelf.One { Device.Self: true }).Select(s => s.Ref)];
        if (list)
        {
            List<Node> rows = [];
            foreach (var shelf in shelves)
            {
                rows.Add(Item(ui, shelf, plain ? null : level, list: true));
                if (shelf is Shelf.Many many)
                {
                    Tile[] inside = [.. many.Devices.Select(d => new Tile { Device = d.Id })];
                    rows.AddRange(many.Devices.Select(d => Inset(Item(ui, new Shelf.One(d), inside, list: true))));
                }
            }
            return new Scroll(Rows(rows)) { Key = "list" };
        }
        return Grid(ui, [.. shelves.Select(s => Item(ui, s, plain ? null : level, list: false))]);

        static Node Inset(Node node)
        {
            node.Margin = new(Large, 0, 0, 0);
            return node;
        }
    }

    private static Scroll Grid(Ui ui, IReadOnlyList<Node> kids)
    {
        var metrics = Metrics(ui);
        return new Scroll(new Tiles
        {
            Least = metrics.MinWidth, Most = TileMetrics.MaxWidth, Tall = metrics.Height, Gap = TileMetrics.Gap, MaxWidth = TileMetrics.GridWidth, Kids = kids,
            // The edge of the focus and of the chosen tile needs room inside the scrolled part.
            Margin = new(2), Across = HorizontalAlignment.Stretch,
        }) { Key = "tiles" };
    }

    /// <summary>A device or a collection, with its menu and what moves it among the others of its level.</summary>
    private static Node Item(Ui ui, Shelf shelf, IReadOnlyList<Tile>? level, bool list)
    {
        var model = ui.Model;
        bool mine = shelf is Shelf.One { Device.Self: true };
        var device = (shelf as Shelf.One)?.Device;
        bool chosen = device is not null && device.Key() == model.Selected;
        Node look = (device, shelf, list) switch
        {
            ({ } d, _, true) => Line(d, chosen && !ui.Arranging),
            ({ } d, _, _) => TileOf(ui, d, chosen && !ui.Arranging),
            (_, Shelf.Many m, true) => Line(m),
            (_, Shelf.Many m, _) => TileOf(ui, m),
            _ => throw new InvalidOperationException(),
        };
        string name = device is not null ? Spoken(device)
            : shelf is Shelf.Many many ? many.Collection.Name + ", " + T("collection, %lld of %lld online", many.Devices.Count(d => d.IsOnline()), many.Devices.Count) : "";
        Func<IReadOnlyList<MenuLine>>? menu = level is null ? null : () => Menu(ui, shelf, level);
        Node item;
        if (ui.Arranging && level is not null && !mine)
        {
            var me = shelf.Ref;
            var moves = new Moves(me, level, model.Arrange);
            look.Opacity = Equals(ui.Dragged, me) ? 0.4 : 1;
            item = new Handle(new Box
            {
                Kids = [look, new Box { Line = Paint.Accent, Stroke = 1.5, Dashed = true, Radius = list ? 4 : Paint.Style.Tile, Silent = true }],
            })
            {
                Keys = chord => Moved(chord, moves),
                Drag = new Dragging(
                    shelf.Key, () => ui.Dragged = me, () => Ended(ui), () => ui.Dragged is not null,
                    () => Entered(ui, me, level), () => Dropped(ui, me)),
            };
        }
        else if (ui.Arranging && level is not null)
        {
            look.Opacity = 0.6;
            item = new Handle(look);
        }
        else
        {
            item = new Push
            {
                Look = Cbb.Ui.Look.Bare, Radius = list ? 4 : Paint.Style.Tile, Kid = look,
                Does = () =>
                {
                    if (device is not null)
                    {
                        model.Select(device.Key());
                    }
                    else
                    {
                        ui.Opened = ((Shelf.Many)shelf).Collection.Id;
                    }
                },
                TakesFiles = device is { Self: false } && device.May("send_files") ? files => _ = model.Send(files, device.Key()) : null,
            };
        }
        (item.Key, item.Id, item.Name, item.Menu) = (shelf.Key, "tile", name, menu);
        if (list || device is null || ui.Arranging || device.Self || !(device.May("mute") || device.May("unmute")))
        {
            return item;
        }
        // The mute stands on the tile, a button of its own.
        item.Key = null;
        return new Box { Key = shelf.Key, Kids = [item, Corner(ui, device)] };
    }

    private static bool Moved(Chord chord, Moves moves)
    {
        if (!chord.Alt)
        {
            return false;
        }
        switch (chord.Key)
        {
            case VirtualKey.Up:
            case VirtualKey.Left when !RightToLeft:
            case VirtualKey.Right when RightToLeft:
                moves.Earlier();
                return true;
            case VirtualKey.Down or VirtualKey.Left or VirtualKey.Right:
                moves.Later();
                return true;
            case VirtualKey.Home:
                moves.ToStart();
                return true;
            case VirtualKey.End:
                moves.ToEnd();
                return true;
            default:
                return false;
        }
    }

    private static void Entered(Ui ui, Tile over, IReadOnlyList<Tile> level)
    {
        if (ui.Dragged is { } dragged && Moves.Over(dragged, over, level) is { } change)
        {
            ui.Model.Arrange(change);
        }
    }

    private static void Dropped(Ui ui, Tile on)
    {
        if (ui.Dragged is { TileCase: Tile.TileOneofCase.Device } device && on.TileCase == Tile.TileOneofCase.Collection)
        {
            ui.Model.Arrange(new DevicesArrange { Into = new() { Device = device.Device, Collection = on.Collection.Id } });
        }
        Ended(ui);
    }

    private static void Ended(Ui ui)
    {
        ui.Dragged = null;
        Tree.Touch();
    }

    private static Box Frame(Brush? line, double stroke, bool dashed, Node kid) => new()
    {
        Ground = Paint.Surface, Line = line, Stroke = stroke, Dashed = dashed, Radius = Paint.Style.Tile, Padding = new(Medium), Kids = [kid],
    };

    private static Box TileOf(Ui ui, Device d, bool chosen)
    {
        var metrics = Metrics(ui);
        bool muted = d.Standing?.Muted == true;
        bool off = d.Self && d.Standing?.SyncOff == true;
        double small = metrics.Large ? 13 : 12;
        Node state = off ? new Label(OffUntil(d.Standing!.SyncOffUntilMs)) { Color = Paint.Danger, Size = small, Lines = 1 }
            : muted ? new Row { Gap = 4, Kids = [new Picture(Shapes.SpeakerOff, 14, Paint.Danger), new Label(T("muted")) { Color = Paint.Danger, Size = small, Lines = 1 }] }
            : new Label(d.System()) { Color = Paint.Dim, Size = small, Lines = 1 };
        var style = Paint.Style;
        // What is off is dashed; the chosen one has a strong line.
        return Frame(chosen ? Paint.Accent : muted || off ? Paint.Danger : Paint.Line, chosen ? 2 : muted || off ? Math.Max(style.Stroke, 1) : style.Stroke, !chosen && (muted || off), new Column
        {
            Gap = 6,
            Kids =
            [
                Icon(d, metrics.Icon), new Label(d.Shown()) { Mono = true, Size = metrics.Large ? 17 : 14, Bold = true, Lines = 1 },
                new Row { Gap = Small, Kids = [Grow(state), Marks(d)] },
            ],
        });
    }

    /// <summary>Sync is off on this device, and until when.</summary>
    public static string OffUntil(ulong ms) => Until(ms) is { } until ? T("Sync off until %@", until) : T("Sync off");

    /// <summary>
    /// The small button in a tile's corner (docs/apps.md, "Muting from the
    /// tile"): a click mutes until undone or unmutes, a right click or a hold
    /// offers a time.
    /// </summary>
    private static Push Corner(Ui ui, Device d)
    {
        var model = ui.Model;
        bool muted = d.Standing?.Muted == true;
        string text = muted ? T("Unmute") : T("Mute");
        return new Push
        {
            Key = "mute", Id = HM11, Name = text, Hint = d.Shown(), Tip = text, Look = Cbb.Ui.Look.Plain, Padding = new(6), Radius = Paint.Style.Chip,
            Across = HorizontalAlignment.Right, Down = VerticalAlignment.Top, Margin = new(6),
            Enabled = model.Screen(Screens.HM.Screen) is { } screen && Screens.ScreenReads.Can(screen, HM11),
            Does = () => _ = model.Mute(d.Key(), !muted),
            Menu = muted ? null : () => Times(ms => _ = model.Mute(d.Key(), on: true, ms)),
            Kid = new Picture(muted ? Shapes.SpeakerOff : Shapes.Speaker, 18, muted ? Paint.Danger : Paint.Dim),
        };
    }

    private const string HM11 = Screens.HM.Mute;

    private static Box Line(Device d, bool chosen) => new()
    {
        Ground = chosen ? Paint.Soft : Skin.None, MinHeight = 46, Padding = new(Medium, 0, Medium, 0),
        Kids =
        [
            new Row
            {
                Gap = Medium, Down = VerticalAlignment.Center,
                Kids =
                [
                    Icon(d, 32), new Label(d.Shown()) { Mono = true, Lines = 1, Grows = true, Down = VerticalAlignment.Center },
                    d.Standing?.Muted == true ? new Picture(Shapes.SpeakerOff, 16, Paint.Danger) { Down = VerticalAlignment.Center } : null,
                    At(Dim(d.System(), 13), down: VerticalAlignment.Center), Marks(d),
                ],
            },
        ],
    };

    private static string Online(Shelf.Many m) => T("%lld of %lld online", m.Devices.Count(d => d.IsOnline()), m.Devices.Count);

    private static Box Line(Shelf.Many m) => new()
    {
        MinHeight = 46, Padding = new(Medium, 0, Medium, 0), Ground = Skin.None,
        Kids =
        [
            new Row
            {
                Gap = Small, Down = VerticalAlignment.Center,
                Kids = [new Picture(Shapes.Folder, 20, Paint.Dim), new Label(m.Collection.Name) { Mono = true, Bold = true, Lines = 1, Grows = true }, Dim(Online(m), 12)],
            },
        ],
    };

    /// <summary>A collection as a tile: up to four of its devices' icons, its name and how many are online.</summary>
    private static Box TileOf(Ui ui, Shelf.Many m)
    {
        var metrics = Metrics(ui);
        double icon = (metrics.Icon / 2) - 2;
        Row Pair(int from) => new() { Gap = 4, Height = icon, Across = HorizontalAlignment.Left, Kids = [.. m.Devices.Skip(from).Take(2).Select(d => Icon(d, icon))] };
        return Frame(Paint.Line, Paint.Style.Stroke, dashed: false, new Column
        {
            Gap = 6,
            Kids =
            [
                new Column { Gap = 4, Kids = [Pair(0), Pair(2)] },
                new Label(m.Collection.Name) { Mono = true, Size = metrics.Large ? 17 : 14, Bold = true, Lines = 1 },
                new Label(m.Devices.Count == 0 ? T("Drag devices here") : Online(m)) { Color = Paint.Dim, Size = metrics.Large ? 13 : 12, Lines = 1 },
            ],
        });
    }

    // MARK: Arranging

    /// <summary>The menu of a tile: every change that a drag makes, for the keyboard and a screen reader too.</summary>
    private static IReadOnlyList<MenuLine> Menu(Ui ui, Shelf shelf, IReadOnlyList<Tile> level)
    {
        var model = ui.Model;
        var moves = new Moves(shelf.Ref, level, model.Arrange);
        List<MenuLine> lines = [new(ui.Arranging ? T("Done arranging") : T("Arrange devices"), () => Arrange(ui, !ui.Arranging)) { Id = "arrange" }];
        if (model.CustomOrder)
        {
            lines.Add(new(T("Back to the group's order"), () => model.Arrange(new DevicesArrange { Reset = new() })));
        }
        switch (shelf)
        {
            case Shelf.One { Device: { Self: false } d }:
                lines.Add(MenuLine.Between);
                var holds = model.Shelves.OfType<Shelf.Many>().FirstOrDefault(m => m.Devices.Any(x => x.Id == d.Id));
                lines.Add(new(T("Move to collection"))
                {
                    Lines =
                    [
                        .. model.Shelves.OfType<Shelf.Many>().Where(m => m != holds).Select(m =>
                            new MenuLine(m.Collection.Name, () => model.Arrange(new DevicesArrange { Into = new() { Device = d.Id, Collection = m.Collection.Id } }))),
                        new(T("New collection…"), () => AskName(ui, T("New collection"), "", name =>
                        {
                            var made = new DevicesArrange { New = new() { Name = name } };
                            made.New.Devices.Add(d.Id);
                            return made;
                        })) { Id = "collection.new" },
                    ],
                });
                if (holds is not null)
                {
                    lines.Add(new(T("Take out of collection"), () => model.Arrange(new DevicesArrange { Out = new() { Device = d.Id } })));
                }
                break;
            case Shelf.Many m:
                lines.Add(MenuLine.Between);
                lines.AddRange(OfCollection(ui, m));
                break;
            default:
                break;
        }
        if (moves.CanEarlier)
        {
            lines.Add(new(T("Move earlier"), moves.Earlier));
            lines.Add(new(T("Move to start"), moves.ToStart));
        }
        if (moves.CanLater)
        {
            lines.Add(new(T("Move later"), moves.Later));
            lines.Add(new(T("Move to end"), moves.ToEnd));
        }
        return lines;
    }

    private static void Arrange(Ui ui, bool on)
    {
        ui.Arranging = on;
        Tree.Touch();
    }

    private static MenuLine[] OfCollection(Ui ui, Shelf.Many m) =>
    [
        new(T("Rename collection…"), () => AskName(ui, T("Rename collection"), m.Collection.Name, name => new DevicesArrange { Rename = new() { Collection = m.Collection.Id, Name = name } }))
        {
            Id = "collection.rename",
        },
        new(T("Ungroup"), () => ui.Model.Arrange(new DevicesArrange { Ungroup = new() { Collection = m.Collection.Id } })) { Id = "collection.ungroup" },
    ];

    private static void AskName(Ui ui, string title, string first, Func<string, DevicesArrange> change) =>
        ui.Model.Ask(new Sheet.Question("collection.save", title, T("Save"), name => ui.Model.Arrange(change(name.Trim())))
        {
            Field = new Sheet.Line(T("Collection name"), first, Secret: false, name => name.Trim().Length > 0),
        });

    private static Box Bar(Ui ui)
    {
        var bar = Card();
        bar.Key = "arrange-bar";
        bar.Kids =
        [
            new Row
            {
                Gap = Small,
                Kids =
                [
                    Grow(Dim(T("Drag to arrange. Drop a device on a collection to put it in. Alt and the arrow keys move the focused tile."), 13)),
                    At(Push.Of("arrange.done", T("Done"), () => ui.Arranging = false), down: VerticalAlignment.Center),
                ],
            },
        ];
        return bar;
    }

    /// <summary>A collection's own page.</summary>
    private static Column Page(Ui ui, Shelf.Many m, bool list)
    {
        var menu = Push.Of("collection.menu", Shapes.More, T("Menu"), null);
        menu.Opens = () => [new(ui.Arranging ? T("Done") : T("Arrange"), () => Arrange(ui, !ui.Arranging)), .. OfCollection(ui, m)];
        return new Column
        {
            Key = "page" + m.Collection.Id, Gap = Medium,
            Kids =
            [
                new Row
                {
                    Gap = Small,
                    Kids =
                    [
                        Push.Of("collection.back", Shapes.Back, T("Back"), () => (ui.Opened, ui.Arranging) = (null, false)),
                        new Label(m.Collection.Name) { Size = 18, Bold = true, Lines = 1, Grows = true, Down = VerticalAlignment.Center, Heading = true }, menu,
                    ],
                },
                m.Devices.Count == 0
                    ? Dim(T("Drag devices here, or add them with Move to collection in a device's menu."))
                    : Grow(Shelf(ui, [.. m.Devices.Select(d => new Shelf.One(d))], list)),
            ],
        };
    }

    // MARK: The orbits

    private static Places Orbit(Ui ui, Device[] others)
    {
        var model = ui.Model;
        double[] rings = others.Length > Inner ? [0.28, 0.43] : [0.36];
        List<(Node, double, double)> kids = [];
        if (model.This is { } me)
        {
            bool chosen = me.Key() == model.Selected;
            kids.Add((new Push
            {
                Key = me.Key(), Id = "tile", Look = Cbb.Ui.Look.Bare, Radius = 62, Name = Spoken(me), Does = () => model.Select(me.Key()),
                Kid = new Box
                {
                    Width = 124, Height = 124, Radius = 62, Ground = Paint.Accent, Line = chosen ? Paint.Text : Paint.Soft, Stroke = chosen ? 3 : 1,
                    Kids =
                    [
                        new Column
                        {
                            Gap = 6, Down = VerticalAlignment.Center, Across = HorizontalAlignment.Center,
                            Kids =
                            [
                                new Picture(Shapes.Of(me.FormOf()), 36, Paint.OnAccent) { Across = HorizontalAlignment.Center },
                                new Label(T("This device")) { Size = 12, Bold = true, Color = Paint.OnAccent, Align = TextAlignment.Center, MaxWidth = 104, Lines = 2 },
                            ],
                        },
                    ],
                },
            }, 0, 0));
        }
        for (int i = 0; i < others.Length; i++)
        {
            bool outer = i >= Inner && rings.Length > 1;
            int count = rings.Length == 1 ? others.Length : outer ? others.Length - Inner : Inner;
            // The outer ones stand half a step turned, between those of the inner orbit.
            double turn = (((outer ? i - Inner : i) + (outer ? 0.5 : 0)) / count * 2 * Math.PI) - (Math.PI / 2);
            double r = rings[outer ? 1 : 0];
            kids.Add((Spot(ui, others[i]), r * Math.Cos(turn), r * Math.Sin(turn)));
        }
        return new Places { Key = "orbit", Rings = rings, Line = Paint.Line, Kids = kids };
    }

    private static Push Spot(Ui ui, Device d)
    {
        var model = ui.Model;
        bool chosen = d.Key() == model.Selected;
        return new Push
        {
            Key = d.Key(), Id = "tile", Look = Cbb.Ui.Look.Bare, Name = Spoken(d), Does = () => model.Select(d.Key()),
            TakesFiles = d.May("send_files") ? files => _ = model.Send(files, d.Key()) : null,
            Kid = new Column
            {
                Gap = 6, Width = 112,
                Kids =
                [
                    new Box
                    {
                        Ground = Paint.Plate, Line = chosen ? Paint.Accent : Paint.Line, Stroke = chosen ? 2 : Math.Max(1, Paint.Style.Stroke), Radius = 20, Padding = new(6),
                        Across = HorizontalAlignment.Center, Kids = [Icon(d, 48)],
                    },
                    new Label(d.Shown()) { Mono = true, Size = 12, Bold = true, Lines = 1, Align = TextAlignment.Center },
                ],
            },
        };
    }
}
