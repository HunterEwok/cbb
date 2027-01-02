// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.CompilerServices;
using Cbb.Api.V1;
using Cbb.Model;

namespace Cbb.Views;

/// <summary>
/// What the views draw from: the app's state, and what only this window
/// knows, such as which page is open and what stands in a field. The state of
/// the group is nowhere here.
/// </summary>
public sealed class Ui(AppModel model)
{
    private readonly ConditionalWeakTable<object, Dictionary<string, object>> _kept = [];

    public AppModel Model { get; } = model;

    /// <summary>A click does not choose a tile, and tiles can be dragged.</summary>
    public bool Arranging { get; set; }

    /// <summary>The collection whose page the window shows, by its ID.</summary>
    public string? Opened { get; set; }

    public Tile? Dragged { get; set; }

    public string Query { get; set; } = "";

    public bool OnlineOnly { get; set; }

    /// <summary>The person asked for the search; with many devices it is there without that.</summary>
    public bool Finds { get; set; }

    /// <summary>The cursor goes to the search field.</summary>
    public bool FindFocus { get; set; }

    /// <summary>The room that the devices have, and the window's height.</summary>
    public Windows.Foundation.Size Room { get; set; }

    public double Height { get; set; } = 620;

    /// <summary>The room of the system's own buttons in the window's top line.</summary>
    public double Caption { get; set; }

    /// <summary>Takes the free part of the top line, by which the window is moved.</summary>
    public Action<Microsoft.UI.Xaml.FrameworkElement>? Grip { get; set; }

    /// <summary>The device whose ID was copied a moment ago.</summary>
    public string? Copied { get; set; }

    public bool ShowsMore { get; set; } = true;

    /// <summary>The camera as an element of the window, which gives each code that it reads to the action; null where no view of one can be made.</summary>
    public Func<Action<string>, Microsoft.UI.Xaml.FrameworkElement>? Camera { get; set; }

    /// <summary>What a sheet keeps for as long as it is open.</summary>
    public T Of<T>(object sheet, Func<T> first, string name = "") where T : class
    {
        var all = _kept.GetOrCreateValue(sheet);
        string key = typeof(T).FullName + name;
        if (all.GetValueOrDefault(key) is not T kept)
        {
            all[key] = kept = first();
        }
        return kept;
    }
}

/// <summary>A value that a view keeps.</summary>
public sealed class Held<T>(T value)
{
    public T Value { get; set; } = value;
}
