// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;

namespace Cbb.Model;

/// <summary>A tile of the window: a device, or a collection with its devices as the group lists them.</summary>
public abstract record Shelf
{
    public sealed record One(Device Device) : Shelf;

    public sealed record Many(Collection Collection, IReadOnlyList<Device> Devices) : Shelf;

    /// <summary>What a change of the order names it by.</summary>
    public Tile Ref => this switch
    {
        One o => new Tile { Device = o.Device.Id },
        Many m => new Tile { Collection = new Collection { Id = m.Collection.Id } },
        _ => throw new InvalidOperationException(),
    };

    public string Key => this switch
    {
        One o => Shelves.DeviceKey(o.Device.Key()),
        Many m => "c:" + m.Collection.Id,
        _ => throw new InvalidOperationException(),
    };
}

/// <summary>
/// The devices and collections in the order of the person, as the engine
/// keeps it (docs/apps.md, "Collections and the order of the tiles").
/// </summary>
public static class Shelves
{
    public static string DeviceKey(string id) => "d:" + id;

    public static IReadOnlyList<Shelf> Of(DevicesViewResult view, IEnumerable<Device> devices)
    {
        var byId = devices.GroupBy(d => d.Id).ToDictionary(g => g.Key, g => g.First());
        List<Shelf> shelves = [];
        foreach (var tile in view.Tiles)
        {
            switch (tile.TileCase)
            {
                case Tile.TileOneofCase.Device when byId.TryGetValue(tile.Device, out var d):
                    shelves.Add(new Shelf.One(d));
                    break;
                case Tile.TileOneofCase.Collection:
                    shelves.Add(new Shelf.Many(tile.Collection, [.. tile.Collection.Devices.Where(byId.ContainsKey).Select(id => byId[id])]));
                    break;
                default:
                    break;
            }
        }
        return shelves;
    }

    /// <summary>The devices in their order, those in collections among them.</summary>
    public static IEnumerable<Device> Flat(this IEnumerable<Shelf> shelves) =>
        shelves.SelectMany(s => s switch { Shelf.One o => [o.Device], Shelf.Many m => m.Devices, _ => [] });
}

/// <summary>
/// The moves of a tile within its level, the same for its menu, the keys and
/// the pointer. This device stays first and is no part of a level.
/// </summary>
public sealed record Moves(Tile Item, IReadOnlyList<Tile> Level, Action<DevicesArrange> Arrange)
{
    private int Index
    {
        get
        {
            for (int i = 0; i < Level.Count; i++)
            {
                if (Level[i].Equals(Item))
                {
                    return i;
                }
            }
            return -1;
        }
    }

    public bool CanEarlier => Index > 0;

    public bool CanLater => Index >= 0 && Index + 1 < Level.Count;

    public void ToStart()
    {
        if (CanEarlier)
        {
            Before(Level[0]);
        }
    }

    public void ToEnd()
    {
        if (CanLater)
        {
            Before(null);
        }
    }

    public void Earlier()
    {
        if (CanEarlier)
        {
            Before(Level[Index - 1]);
        }
    }

    public void Later()
    {
        if (CanLater)
        {
            Before(Index + 2 < Level.Count ? Level[Index + 2] : null);
        }
    }

    /// <summary>The dragged item passes over the target and takes its place.</summary>
    public static DevicesArrange? Over(Tile dragged, Tile target, IReadOnlyList<Tile> level)
    {
        int from = level.ToList().IndexOf(dragged), to = level.ToList().IndexOf(target);
        if (from < 0 || to < 0 || from == to)
        {
            return null;
        }
        // A device on a collection goes into it, when it is dropped there.
        if (dragged.TileCase == Tile.TileOneofCase.Device && target.TileCase == Tile.TileOneofCase.Collection)
        {
            return null;
        }
        return Move(dragged, from > to ? target : to + 1 < level.Count ? level[to + 1] : null);
    }

    private void Before(Tile? before) => Arrange(Move(Item, before));

    private static DevicesArrange Move(Tile item, Tile? before)
    {
        var move = new DevicesArrange.Types.Move { Item = item };
        if (before is not null)
        {
            move.Before = before;
        }
        return new DevicesArrange { Move = move };
    }
}

/// <summary>
/// How large the tiles are: two sizes, chosen by the room of the window
/// unless the person fixed one. A tile is never wider than
/// <see cref="MaxWidth"/>, so a few devices never fill a wide window.
/// </summary>
public sealed record TileMetrics(bool Large)
{
    public const double MaxWidth = 320, Gap = 12;

    public double MinWidth => Large ? 220 : 150;

    /// <summary>Its icon, name and system with the spacing between them.</summary>
    public double Height => Large ? 138 : 122;

    public double Icon => Large ? 56 : 44;

    /// <summary>The widest the tiles go, centred in the window.</summary>
    public static double GridWidth => (6 * MaxWidth) + (5 * Gap);

    public int Columns(double width) => Math.Max(1, (int)((Math.Min(width, GridWidth) + Gap) / (MinWidth + Gap)));

    /// <summary>The size that the person fixed, or else large while the tiles fit as large ones.</summary>
    public static TileMetrics Choose(string size, int count, double width, double height)
    {
        if (size is "large" or "normal")
        {
            return new(size == "large");
        }
        if (count <= 0 || width <= 0 || height <= 0)
        {
            return new(false);
        }
        var big = new TileMetrics(true);
        int columns = big.Columns(width);
        int rows = (count + columns - 1) / columns;
        return new((rows * (big.Height + Gap)) - Gap <= height);
    }
}
