// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Look;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Microsoft.UI.Xaml;
using static Cbb.Texts.Words;
using static Cbb.Views.Parts;
using Picture = Cbb.Ui.Picture;

namespace Cbb.Views;

/// <summary>
/// One device beside the devices: what it is, what this one may do to it now
/// (the screen DC of docs/scenario.md), and the rest under More.
/// </summary>
internal static class DevicePanel
{
    public static Node Of(Ui ui, Device d)
    {
        var model = ui.Model;
        // The screen of the device chosen before is not this one's.
        var screen = model.Screen(DC.Screen) is { Device.Device: { } about } it && about.Id == d.Id ? it : null;
        return new Box
        {
            Key = "panel", Id = "panel", Width = 360, Margin = new(0, 0, Medium, Medium), Ground = Paint.Background, Line = Paint.Line,
            Stroke = Math.Max(Paint.Style.Stroke, 1), Radius = Paint.Style.Card,
            Kids =
            [
                new Scroll(new Column { Gap = Large, Margin = new(Large), Kids = [Head(d), screen is null ? null : Card(ui, screen), More(ui, d)] }) { Key = d.Key() },
            ],
        };
    }

    private static Row Head(Device d)
    {
        string line = string.Join(" · ", ((string[])[d.SystemWithVersion(), d.Version.Length > 0 ? "CBB " + d.Version : "", Devices.Keys(d.Key)]).Where(s => s.Length > 0));
        return new Row
        {
            Gap = Medium,
            Kids =
            [
                At(Icon(d, 56), down: VerticalAlignment.Top),
                new Column
                {
                    Gap = 4, Grows = true,
                    Kids =
                    [
                        new Label(d.Shown()) { Id = "panel.name", Mono = true, Bold = true, Size = 20, Lines = 2, Heading = true },
                        new Label(d.IsOnline() ? T("online") : T("offline")) { Id = "panel.online", Size = 13, Color = d.IsOnline() ? Paint.Accent : Paint.Dim },
                        Chips(d), Dim(line, 12),
                    ],
                },
            ],
        };
    }

    // MARK: What this device may do to it

    private static Column Card(Ui ui, Screen screen)
    {
        var model = ui.Model;
        var card = screen.Device;
        string? problem = model.ProblemOf(screen);
        return new Column
        {
            Key = "card", Gap = Medium,
            Kids =
            [
                Away(screen), Muted(ui, screen), card.Waits is null ? null : Pending(ui, screen),
                Problem("DC.problem", problem),
                problem is null && Done(card.Done) is { } done ? Line(Shapes.Check, new Label(done) { Id = "DC.done", Color = Paint.Accent, Live = true }, Paint.Accent) : null,
                Icons(ui, screen), Actions(ui, screen),
                Why(card) is { } why ? new Label(why) { Id = "DC.why", Color = Paint.Dim, Size = 12 } : null,
                card.Manages || card.Device.Self ? null : Dim(T("This device is no admin of the group: only the main device and admins add devices."), 12),
            ],
        };
    }

    /// <summary>A muted device: until when, and the way back.</summary>
    private static Box? Muted(Ui ui, Screen screen)
    {
        var standing = screen.Device.Device.Standing;
        if (standing?.Muted != true && !screen.Has(DC.Unmute))
        {
            return null;
        }
        string text = Until(standing?.MutedUntilMs ?? 0) is { } until ? T("Muted until %@", until) : T("Muted");
        return Parts.Card(new Row
        {
            Gap = Small,
            Kids =
            [
                Grow(At(Line(Shapes.SpeakerOff, new Label(text) { Color = Paint.Danger }, Paint.Danger), down: VerticalAlignment.Center)),
                Press(ui, screen, DC.Unmute, T("Unmute")),
            ],
        });
    }

    /// <summary>Whom the action waits for, and Cancel where it has a way back.</summary>
    private static Node Pending(Ui ui, Screen screen) => Waits(
        "DC.wait", screen.Device.Waits.Stage == Api.V1.Pending.Types.Stage.Cancelling ? T("Cancelling…") : T("Waiting for %@ to confirm…", AppModel.About(screen)),
        Press(ui, screen, DC.Cancel, T("Cancel")));

    private static string? Done(string what) => what switch
    {
        DC.Paste => T("Pasted."),
        DC.Action => T("Done."),
        DC.ActionsOff => T("The quick actions are off there."),
        _ => null,
    };

    /// <summary>
    /// What this app leaves out of the card: text is pasted from the phones,
    /// and the quick actions go with it (docs/parity.md).
    /// </summary>
    private static bool Drawn(string button) => button is not (DC.Paste or DC.Action or DC.ActionsOff);

    /// <summary>Why some buttons cannot be pressed now; what waits says so itself.</summary>
    private static string? Why(DeviceScreen card)
    {
        string[] why =
        [
            .. card.Grey.Any(g => g.Why == "offline" && Drawn(g.Button)) ? (string[])[T("It is offline: some of this needs it online.")] : [],
            .. card.Grey.Any(g => g.Why == "file_key") ? (string[])[T("It cannot be an admin: its keys are in a file, which anybody can copy.")] : [],
        ];
        return why.Length == 0 ? null : string.Join(" ", why);
    }

    /// <summary>The names of the buttons of the screen that the card shows; the tests hold them against the examples.</summary>
    private static Row? Icons(Ui ui, Screen screen)
    {
        string device = screen.Device.Device.Key();
        Push? send = Tall(screen, DC.SendFiles, Shapes.Send, T("Send files"));
        Push? mute = Tall(screen, DC.Mute, Shapes.SpeakerOff, T("Mute"));
        if (send is null && mute is null)
        {
            return null;
        }
        if (send is not null)
        {
            send.Opens = () =>
            [
                new(T("Files"), () => _ = ui.Model.PickFor(device)) { Id = "send.files" },
                new(T("Folder"), () => _ = ui.Model.PickFor(device, folder: true)) { Id = "send.folder" },
            ];
        }
        if (mute is not null)
        {
            mute.Hint = T("Its copies then reach no device of the group; it still takes theirs.");
            mute.Opens = () =>
            [
                new(T("Its copies then reach no device of the group; it still takes theirs.")),
                MenuLine.Between,
                .. Times(ms => _ = ui.Model.Say(DC.Screen, DC.Mute, p => p.ForMs = ms)),
            ];
        }
        return new Row { Gap = Small, Kids = [send, mute] };
    }

    /// <summary>An icon over its name.</summary>
    private static Push? Tall(Screen screen, string button, Drawing icon, string text) => !screen.Has(button) ? null : new Push
    {
        Key = button, Id = button, Name = text, Enabled = screen.Can(button), Grows = true, Across = HorizontalAlignment.Stretch, Inside = HorizontalAlignment.Stretch,
        Padding = new(4, 10, 4, 10), Radius = Paint.Style.Card,
        Kid = new Column
        {
            Gap = 4,
            Kids =
            [
                new Picture(icon, 22, Paint.Accent) { Across = HorizontalAlignment.Center },
                new Label(text) { Size = 12, Color = Paint.Accent, Align = TextAlignment.Center, Silent = true },
            ],
        },
    };

    private static Box? Actions(Ui ui, Screen screen)
    {
        var model = ui.Model;
        string name = AppModel.About(screen);
        void Ask(string button, string title, string yes, string text, bool danger) =>
            model.Ask(new Sheet.Question(button, title, yes, _ => model.Say(DC.Screen, button)) { Text = text, Danger = danger });
        Node?[] rows =
        [
            Wide(screen, DC.Rename, Shapes.Pencil, T("Rename"), () =>
                model.Ask(new Sheet.Question(DC.Rename, T("Rename %@", name), T("Rename"), typed => _ = model.Say(DC.Screen, DC.Rename, p => p.Name = typed))
                {
                    Text = T("Every device of the group shows the new name."), Field = new Sheet.Line(T("Name"), name, Secret: false, typed => typed.Trim().Length > 0),
                })),
            Wide(screen, DC.MakeAdmin, Shapes.Star, T("Make it an admin"), () => Ask(
                DC.MakeAdmin, T("Make %@ an admin?", name), T("Make it an admin"),
                T("It can then start adding devices; you confirm each one on the main device."), danger: false)),
            Wide(screen, DC.AskAgain, Shapes.Question, T("Ask me again about its devices"), () => Ask(
                DC.AskAgain, T("Ask again about the devices that %@ adds?", name), T("Ask again"), T("You then confirm here each device that it adds."), danger: false)),
            Wide(screen, DC.TakeAdmin, Shapes.StarOff, T("Remove admin rights"), () => Ask(
                DC.TakeAdmin, T("Remove admin rights from %@?", name), T("Remove admin rights"),
                T("It stays in the group and syncs as before, but no longer adds devices."), danger: true), danger: true),
            Wide(screen, DC.Remove, Shapes.Trash, T("Remove"), () => AskRemove(ui, screen), danger: true),
        ];
        return rows.OfType<Node>().Any() ? Rows(rows) : null;
    }

    public static void AskRemove(Ui ui, Screen screen) => ui.Model.Ask(
        new Sheet.Question(DC.Remove, T("Remove %@?", AppModel.About(screen)), T("Remove"), _ => ui.Model.Say(DC.Screen, DC.Remove))
        {
            Text = T("It will no longer sync with your devices. To use it in the group again, add it again."), Danger = true,
        });

    private static Push? Wide(Screen screen, string button, Drawing icon, string text, Action does, bool danger = false)
    {
        if (!screen.Has(button))
        {
            return null;
        }
        var look = danger ? Cbb.Ui.Look.PlainDanger : Cbb.Ui.Look.Plain;
        return new Push
        {
            Key = button, Id = button, Name = text, Look = look, Enabled = screen.Can(button), Does = does, Radius = 0, MinHeight = 40,
            Across = HorizontalAlignment.Stretch, Inside = HorizontalAlignment.Stretch, Padding = new(Medium, 8, Medium, 8),
            Kid = Line(icon, new Label(text) { Color = Push.Ink(look), Silent = true }, Push.Ink(look)),
        };
    }

    // MARK: What the group knows of it

    private static Column More(Ui ui, Device d)
    {
        string more = T("More");
        bool hidden = d.FormOf() is DeviceForm.Phone or DeviceForm.Tablet;
        return new Column
        {
            Key = "more", Gap = Small,
            Kids =
            [
                new Push
                {
                    Id = "more", Name = more, On = ui.ShowsMore, Look = Cbb.Ui.Look.Plain, Across = HorizontalAlignment.Left, Padding = new(6, 4, 8, 4),
                    Does = () => ui.ShowsMore = !ui.ShowsMore,
                    Kid = new Row { Gap = 4, Kids = [new Picture(ui.ShowsMore ? Shapes.Less : Shapes.Forward, 16, Paint.Accent), new Label(more) { Color = Paint.Accent, Silent = true }] },
                },
                !ui.ShowsMore ? null : Rows(
                    Fact(T("Type"), d.FormOf().Title()), Fact(T("Role"), d.Role()),
                    !d.HasGroupCopy ? null : Fact(T("Copy of the group"), d.GroupCopy ? T("Up to date") : T("Out of date")),
                    d.Mac.Length > 0 ? Fact(T("MAC address"), d.Mac, mono: true) : hidden ? Fact(T("MAC address"), T("hidden by the system")) : null,
                    d.IsOnline() || d.LastSeenMs == 0 ? null : Fact(T("Last seen"), Devices.Seen(d.LastSeenMs)),
                    Identity(ui, d)),
            ],
        };
    }

    private static Row Fact(string name, string value, bool mono = false) => new()
    {
        Gap = Small, MinHeight = 38, Margin = new(Medium, 0, Medium, 0), Name = name + ": " + value,
        Kids =
        [
            At(Dim(name), down: VerticalAlignment.Center),
            new Label(value) { Mono = mono, Size = mono ? 13 : 14, Lines = 1, Grows = true, Align = TextAlignment.End, Down = VerticalAlignment.Center, Tip = value },
        ],
    };

    /// <summary>The device ID in one line; a click copies it whole.</summary>
    private static Push Identity(Ui ui, Device d)
    {
        string id = d.Key();
        bool copied = ui.Copied == id;
        return new Push
        {
            Id = "device-id", Look = Cbb.Ui.Look.Plain, Name = T("Device ID"), Hint = T("Copies it"), Tip = id, Radius = 0, MinHeight = 38, Padding = new(Medium, 4, Medium, 4),
            Across = HorizontalAlignment.Stretch, Inside = HorizontalAlignment.Stretch,
            Does = () =>
            {
                ui.Model.System.CopyText(id);
                _ = Copied(ui, id);
            },
            Kid = new Row
            {
                Gap = Small,
                Kids =
                [
                    At(Dim(T("Device ID")), down: VerticalAlignment.Center),
                    copied
                        ? new Label(T("Copied")) { Color = Paint.Accent, Align = TextAlignment.End, Grows = true, Live = true }
                        : new Label(id) { Mono = true, Size = 13, Lines = 1, Grows = true, Down = VerticalAlignment.Center },
                    new Picture(copied ? Shapes.Check : Shapes.Copy, 16, copied ? Paint.Accent : Paint.Dim) { Down = VerticalAlignment.Center },
                ],
            },
        };
    }

    private static async Task Copied(Ui ui, string id)
    {
        ui.Copied = id;
        await Task.Delay(1500);
        ui.Copied = null;
        Tree.Touch();
    }
}
