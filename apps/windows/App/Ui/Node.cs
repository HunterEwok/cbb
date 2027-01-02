// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Microsoft.UI.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Windows.ApplicationModel.DataTransfer;
using Windows.Foundation;
using Windows.Storage;
using Windows.System;
using Windows.UI.Core;

namespace Cbb.Ui;

/// <summary>
/// A part of the window as it should be now. The views give a tree of them
/// for each state of the app, and <see cref="Tree"/> makes the window's
/// elements follow: one that is there already stays and takes what changed,
/// so that the focus, the scroll and the typed text live on.
/// </summary>
public abstract class Node
{
    /// <summary>Tells it from its neighbours of the same kind where they come, go or move.</summary>
    public object? Key { get; set; }

    /// <summary>Its name for the tests and for help programs: the one of its button in docs/scenario.md where it has one.</summary>
    public string? Id { get; set; }

    /// <summary>The parts in it.</summary>
    protected virtual IEnumerable<Node?> Within => [];

    /// <summary>
    /// What tells it from its neighbours where they come and go: its key or its
    /// id, else that of the first part in it that has one.
    /// </summary>
    public object? Mark => Key ?? Id ?? Within.Select(p => p?.Mark).FirstOrDefault(m => m is not null);

    /// <summary>What a screen reader says for it, where that is not its text.</summary>
    public string? Name { get; set; }

    /// <summary>What a screen reader adds.</summary>
    public string? Hint { get; set; }

    /// <summary>Shown when the pointer rests on it.</summary>
    public string? Tip { get; set; }

    public Thickness Margin { get; set; }

    public HorizontalAlignment Across { get; set; } = HorizontalAlignment.Stretch;

    public VerticalAlignment Down { get; set; } = VerticalAlignment.Stretch;

    public double Width { get; set; } = double.NaN;

    public double Height { get; set; } = double.NaN;

    public double MinWidth { get; set; }

    public double MinHeight { get; set; }

    public double MaxWidth { get; set; } = double.PositiveInfinity;

    public double MaxHeight { get; set; } = double.PositiveInfinity;

    public double Opacity { get; set; } = 1;

    public bool Enabled { get; set; } = true;

    /// <summary>It takes the room that its neighbours in a row or a column leave.</summary>
    public bool Grows { get; set; }

    /// <summary>A help program skips it, as an icon beside its word.</summary>
    public bool Silent { get; set; }

    /// <summary>A screen reader says it when it changes.</summary>
    public bool Live { get; set; }

    /// <summary>A heading of a screen, from which to which a screen reader jumps.</summary>
    public bool Heading { get; set; }

    /// <summary>What a right click, a hold or the menu key opens.</summary>
    public Func<IReadOnlyList<MenuLine>>? Menu { get; set; }

    /// <summary>Files dropped here go to this.</summary>
    public Action<IReadOnlyList<string>>? TakesFiles { get; set; }

    /// <summary>It can be dragged to another place of the window.</summary>
    public Dragging? Drag { get; set; }

    /// <summary>A press of a key that nothing inside took; true when this took it.</summary>
    public Func<Chord, bool>? Keys { get; set; }

    /// <summary>The room that it got.</summary>
    public Action<Size>? Sized { get; set; }

    /// <summary>Nodes of one kind may share an element.</summary>
    internal virtual string Kind => GetType().Name;

    internal abstract FrameworkElement Make();

    /// <summary>Gives the element what differs from the node before; everything when there is none.</summary>
    internal virtual void Apply(FrameworkElement e, Node? before)
    {
        var b = before;
        if (b is null)
        {
            Listen(e);
        }
        if (Id != b?.Id)
        {
            AutomationProperties.SetAutomationId(e, Id ?? "");
        }
        if (Name != b?.Name)
        {
            AutomationProperties.SetName(e, Name ?? "");
        }
        if (Hint != b?.Hint)
        {
            AutomationProperties.SetHelpText(e, Hint ?? "");
        }
        if (Tip != b?.Tip)
        {
            ToolTipService.SetToolTip(e, string.IsNullOrEmpty(Tip) ? null : Tip);
        }
        if (Silent != (b?.Silent ?? false))
        {
            AutomationProperties.SetAccessibilityView(e, Silent ? AccessibilityView.Raw : AccessibilityView.Content);
        }
        if (Live != (b?.Live ?? false))
        {
            AutomationProperties.SetLiveSetting(e, Live ? AutomationLiveSetting.Polite : AutomationLiveSetting.Off);
        }
        if (Heading != (b?.Heading ?? false))
        {
            AutomationProperties.SetHeadingLevel(e, Heading ? AutomationHeadingLevel.Level1 : AutomationHeadingLevel.None);
        }
        if (Margin != (b?.Margin ?? default))
        {
            e.Margin = Margin;
        }
        // The system's own controls have a place of their own, which the node's replaces.
        if (Across != b?.Across)
        {
            e.HorizontalAlignment = Across;
        }
        if (Down != b?.Down)
        {
            e.VerticalAlignment = Down;
        }
        if (!Width.Equals(b?.Width ?? double.NaN))
        {
            e.Width = Width;
        }
        if (!Height.Equals(b?.Height ?? double.NaN))
        {
            e.Height = Height;
        }
        // The system's own controls have a least size, which 0 leaves alone.
        if (MinWidth != (b?.MinWidth ?? 0))
        {
            e.MinWidth = MinWidth;
        }
        if (MinHeight != (b?.MinHeight ?? 0))
        {
            e.MinHeight = MinHeight;
        }
        if (!MaxWidth.Equals(b?.MaxWidth ?? double.PositiveInfinity))
        {
            e.MaxWidth = MaxWidth;
        }
        if (!MaxHeight.Equals(b?.MaxHeight ?? double.PositiveInfinity))
        {
            e.MaxHeight = MaxHeight;
        }
        if (Opacity != (b?.Opacity ?? 1))
        {
            e.Opacity = Opacity;
        }
        if (e is Control c && Enabled != (b?.Enabled ?? true))
        {
            c.IsEnabled = Enabled;
        }
        if ((TakesFiles is not null || Drag is not null) != (b is not null && (b.TakesFiles is not null || b.Drag is not null)))
        {
            e.AllowDrop = TakesFiles is not null || Drag is not null;
        }
        if ((Drag is not null) != (b?.Drag is not null))
        {
            e.CanDrag = Drag is not null;
        }
    }

    internal static T Of<T>(object sender) where T : Node => (T)((Slot)((FrameworkElement)sender).Tag).Node;

    private static void Listen(FrameworkElement e)
    {
        e.ContextRequested += (sender, args) =>
        {
            if (Of<Node>(sender).Menu?.Invoke() is { Count: > 0 } lines)
            {
                args.Handled = true;
                var menu = MenuLine.Flyout(lines);
                if (args.TryGetPosition(sender, out var at))
                {
                    menu.ShowAt(sender, new FlyoutShowOptions { Position = at });
                }
                else
                {
                    menu.ShowAt((FrameworkElement)sender);
                }
            }
        };
        e.SizeChanged += (sender, args) => Of<Node>(sender).Sized?.Invoke(args.NewSize);
        e.KeyDown += (sender, args) => args.Handled = args.Handled || Of<Node>(sender).Keys?.Invoke(Chord.Of(args.Key)) == true;
        e.DragStarting += (sender, args) =>
        {
            if (Of<Node>(sender).Drag is { } drag)
            {
                args.Data.SetText(drag.What);
                args.Data.RequestedOperation = DataPackageOperation.Move;
                drag.Begins();
            }
        };
        e.DragEnter += (sender, _) =>
        {
            if (Of<Node>(sender).Drag is { } drag && drag.May())
            {
                drag.Enters();
            }
        };
        e.DropCompleted += (sender, _) => Of<Node>(sender).Drag?.Ends();
        e.DragOver += (sender, args) =>
        {
            var node = Of<Node>(sender);
            if (node.TakesFiles is not null && args.DataView.Contains(StandardDataFormats.StorageItems))
            {
                args.AcceptedOperation = DataPackageOperation.Copy;
            }
            else if (node.Drag?.May() == true)
            {
                args.AcceptedOperation = DataPackageOperation.Move;
            }
            args.Handled = args.AcceptedOperation != DataPackageOperation.None;
        };
        e.Drop += async (sender, args) =>
        {
            var node = Of<Node>(sender);
            args.Handled = true;
            if (node.TakesFiles is { } takes && args.DataView.Contains(StandardDataFormats.StorageItems))
            {
                var wait = args.GetDeferral();
                string[] files = [.. (await args.DataView.GetStorageItemsAsync()).Select(i => i.Path).Where(p => p.Length > 0)];
                wait.Complete();
                if (files.Length > 0)
                {
                    takes(files);
                }
            }
            else
            {
                node.Drag?.Dropped();
            }
        };
    }
}

/// <summary>A drag inside the window.</summary>
/// <param name="What">Names what is dragged.</param>
/// <param name="May">Whether what is dragged now may go here.</param>
/// <param name="Enters">It comes over this.</param>
/// <param name="Dropped">It was dropped here.</param>
public sealed record Dragging(string What, Action Begins, Action Ends, Func<bool> May, Action Enters, Action Dropped);

/// <summary>A pressed key with what was held.</summary>
public readonly record struct Chord(VirtualKey Key, bool Ctrl = false, bool Alt = false)
{
    public static Chord Of(VirtualKey key) => new(key, Held(VirtualKey.Control), Held(VirtualKey.Menu));

    private static bool Held(VirtualKey key) => InputKeyboardSource.GetKeyStateForCurrentThread(key).HasFlag(CoreVirtualKeyStates.Down);
}

/// <summary>What an element shows now.</summary>
internal sealed class Slot(Node node)
{
    public Node Node { get; set; } = node;

    /// <summary>The element takes what the node says, so what it says of itself is no word of the person.</summary>
    public bool Applies { get; set; }
}

/// <summary>A line of a menu.</summary>
public sealed record MenuLine(string Text, Action? Does = null)
{
    /// <summary>It has a mark before it or a place for one; null for a line without.</summary>
    public bool? On { get; set; }

    public bool Enabled { get; set; } = true;

    public string? Id { get; set; }

    /// <summary>It takes something away.</summary>
    public bool Danger { get; set; }

    public IReadOnlyList<MenuLine> Lines { get; set; } = [];

    /// <summary>A line between groups.</summary>
    public static MenuLine Between { get; } = new("");

    public static MenuFlyout Flyout(IReadOnlyList<MenuLine> lines)
    {
        var menu = new MenuFlyout();
        foreach (var line in lines)
        {
            menu.Items.Add(line.Item());
        }
        return menu;
    }

    private MenuFlyoutItemBase Item()
    {
        if (ReferenceEquals(this, Between))
        {
            return new MenuFlyoutSeparator();
        }
        if (Lines.Count > 0)
        {
            var sub = new MenuFlyoutSubItem { Text = Text, IsEnabled = Enabled };
            foreach (var line in Lines)
            {
                sub.Items.Add(line.Item());
            }
            return sub;
        }
        var item = On is { } on ? new ToggleMenuFlyoutItem { IsChecked = on } : new MenuFlyoutItem();
        (item.Text, item.IsEnabled) = (Text, Enabled && Does is not null);
        AutomationProperties.SetAutomationId(item, Id ?? "");
        item.Click += (_, _) => Does?.Invoke();
        return item;
    }
}

/// <summary>Makes the elements follow the nodes.</summary>
internal static class Tree
{
    /// <summary>The element for the node: the one that is there, where it is of its kind, or a new one.</summary>
    public static FrameworkElement Patch(FrameworkElement? there, Node node)
    {
        if (there?.Tag is Slot slot && Same(slot.Node, node))
        {
            if (!ReferenceEquals(slot.Node, node))
            {
                var before = slot.Node;
                (slot.Node, slot.Applies) = (node, true);
                node.Apply(there, before);
                slot.Applies = false;
            }
            return there;
        }
        var e = node.Make();
        slot = new Slot(node) { Applies = true };
        e.Tag = slot;
        node.Apply(e, null);
        slot.Applies = false;
        return e;
    }

    /// <summary>Something was pressed or typed: the window is to be drawn again, also where the app's state stayed.</summary>
    public static event Action? Touched;

    public static void Touch() => Touched?.Invoke();

    public static void Content(ContentControl control, Node? kid)
    {
        var there = control.Content as FrameworkElement;
        var now = kid is null ? null : Patch(there, kid);
        if (!ReferenceEquals(now, there))
        {
            control.Content = now;
        }
    }

    private static bool Same(Node a, Node b) => a.Kind == b.Kind && Equals(a.Key, b.Key);

    /// <summary>
    /// Puts the nodes into the panel, each on the element of its kind, key and
    /// mark that is there, else on one of its kind that no other node is for:
    /// what has the focus keeps it when a neighbour comes or goes.
    /// </summary>
    public static void Children(UIElementCollection kids, IReadOnlyList<Node> nodes)
    {
        HashSet<object> marks = [.. nodes.Select(n => n.Mark).OfType<object>()];
        for (int i = 0; i < nodes.Count; i++)
        {
            FrameworkElement? there = null;
            int Of(Func<object?, bool> fits)
            {
                for (int j = i; j < kids.Count; j++)
                {
                    if (kids[j] is FrameworkElement { Tag: Slot s } && Same(s.Node, nodes[i]) && fits(s.Node.Mark))
                    {
                        return j;
                    }
                }
                return -1;
            }
            int at = Of(mark => Equals(mark, nodes[i].Mark));
            at = at < 0 ? Of(mark => mark is null || !marks.Contains(mark)) : at;
            if (at >= 0)
            {
                // What goes is taken out, since an element that moves loses the focus.
                for (; at > i && (kids[i] is not FrameworkElement { Tag: Slot s } || s.Node.Mark is not { } mark || !marks.Contains(mark)); at--)
                {
                    kids.RemoveAt(i);
                }
                there = (FrameworkElement)kids[at];
                if (at > i)
                {
                    kids.RemoveAt(at);
                    kids.Insert(i, there);
                }
            }
            var now = Patch(there, nodes[i]);
            if (!ReferenceEquals(now, there))
            {
                kids.Insert(i, now);
            }
        }
        while (kids.Count > nodes.Count)
        {
            kids.RemoveAt(kids.Count - 1);
        }
    }
}
