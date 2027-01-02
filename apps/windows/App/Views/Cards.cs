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

/// <summary>What stands over the devices: an update, what stops the group, its notices and the files on their way.</summary>
internal static class Cards
{
    public static Node? Of(Ui ui)
    {
        Node[] cards = [.. ((Node?[])[Update(ui), Alerts(ui), Closed(ui), Notices(ui), LostPhone(ui), .. Files(ui)]).OfType<Node>()];
        // They never push the devices out of the window.
        return cards.Length == 0 ? null : new Scroll(new Column { Gap = Medium, Kids = cards }) { Key = "cards", MaxHeight = Math.Max(140, ui.Height * 0.42) };
    }

    /// <summary>A newer release that the group passed around.</summary>
    private static Node? Update(Ui ui)
    {
        var model = ui.Model;
        string version = model.Update;
        if (version.Length == 0)
        {
            return null;
        }
        string command = model.State!.Engine.UpdateCommand;
        var icon = new Picture(Shapes.Download, 24, Paint.Accent) { Down = VerticalAlignment.Center };
        var card = Card();
        card.Key = "update";
        card.Kids = command.Length > 0
            // A package manager installed CBB here and updates it: its command, to copy.
            ?
            [
                new Row
                {
                    Gap = Medium,
                    Kids =
                    [
                        icon,
                        new Column
                        {
                            Gap = Small, Grows = true,
                            Kids = [new Label(T("CBB %@ is out.", version)), Dim(T("To install it, run in a terminal:")), new Label(command) { Mono = true, Size = 13, Selects = true }],
                        },
                        At(Push.Of("update.copy", T("Copy"), () => model.System.CopyText(command)), down: VerticalAlignment.Center),
                    ],
                },
            ]
            :
            [
                new Row
                {
                    Gap = Medium,
                    Kids =
                    [
                        icon, new Label(T("CBB %@ is out.", version)) { Grows = true, Down = VerticalAlignment.Center },
                        Able(Push.Of("update", T("Update to %@", version), () => _ = model.InstallUpdate(), Cbb.Ui.Look.Accent), !model.Busy),
                    ],
                },
            ];
        return card;
    }

    private static Push Able(Push push, bool enabled)
    {
        push.Enabled = enabled;
        return push;
    }

    /// <summary>What stops the group here, and the mute of this device, which it ends itself.</summary>
    private static Node? Alerts(Ui ui)
    {
        var model = ui.Model;
        var standing = model.State!.Engine.Standing;
        List<Node> lines = [];
        void Say(string text) => lines.Add(Line(Shapes.Warning, new Label(text) { Color = Paint.Danger }, Paint.Danger));
        if (standing?.Muted == true)
        {
            Say(standing.MutedUntilMs > 0
                ? T("This device is muted until %@: its copies do not reach the group.", Date(Moment(standing.MutedUntilMs)))
                : T("This device is muted: its copies do not reach the group."));
            if (model.This is { } me && me.May("unmute"))
            {
                lines.Add(Able(
                    At(Push.Of("unmute", T("Unmute"), () => _ = model.Mute(me.Key(), on: false)), HorizontalAlignment.Left),
                    model.Screen(HM.Screen)?.Can(HM.Mute) == true));
            }
        }
        if (model.State.Engine.Why.FirstOrDefault(w => w.Code == "newer") is { } newer && ulong.TryParse(newer.Value, out ulong records) && records > 0)
        {
            Say(T("The group holds %lld records of a later version: update CBB to read them.", records));
        }
        if (lines.Count == 0)
        {
            return null;
        }
        var card = Card(lines);
        card.Key = "alerts";
        return card;
    }

    /// <summary>The group is closed and this device still in it (LV3).</summary>
    private static Node? Closed(Ui ui)
    {
        if (!ui.Model.GroupClosed)
        {
            return null;
        }
        var card = Card(
            Strong(T("The group was closed.")),
            Dim(T("Devices that were off learn it from this device. When they have all been on, leave the group here.")),
            At(Leave(ui), HorizontalAlignment.Left));
        card.Key = "closed";
        return card;
    }

    /// <summary>Leaves the group, or closes it on its main device, after the question.</summary>
    public static Push Leave(Ui ui) =>
        Able(Push.Of("leave", ui.Model.Closes ? T("Close the group") : T("Leave the group"), () => _ = ui.Model.AskLeave(), Cbb.Ui.Look.Danger), !ui.Model.Busy);

    /// <summary>How not to lose the group with its main device, told once (NT7).</summary>
    private static Node? LostPhone(Ui ui)
    {
        var model = ui.Model;
        if (!model.IsRoot || model.Settings.LostPhoneClosed)
        {
            return null;
        }
        var card = Card();
        card.Key = "lost-phone";
        card.Kids =
        [
            new Row
            {
                Gap = Small,
                Kids =
                [
                    new Column
                    {
                        Gap = 4, Grows = true,
                        Kids =
                        [
                            Strong(T("Lost a phone?")),
                            Dim(T("Keep the recovery key apart from this device: if the device is lost, only that key moves the group to another one.")),
                            At(Link("lost-phone.guide", T("If a device is lost or stolen"), () => model.System.Browse(new Uri($"https://cbb.tools/{Language}/docs/guide/lost-device.html"))),
                                HorizontalAlignment.Left),
                        ],
                    },
                    At(Push.Of("lost-phone.close", Shapes.Close, T("Close"), () =>
                    {
                        model.Settings.LostPhoneClosed = true;
                        model.SettingsChanged();
                    }), down: VerticalAlignment.Top),
                ],
            },
        ];
        return card;
    }

    /// <summary>A word that opens something outside the window.</summary>
    public static Push Link(string id, string text, Action does)
    {
        var push = Push.Of(id, text, does, Cbb.Ui.Look.Plain);
        push.Padding = new(4, 2, 4, 2);
        return push;
    }

    // MARK: The notices of the group (NT)

    private static Node? Notices(Ui ui)
    {
        var model = ui.Model;
        if (model.Screen(NT.Screen) is not { Notices: { } notices } screen)
        {
            return null;
        }
        string? problem = model.ProblemOf(screen);
        if (notices.Notices.Count == 0 && problem is null)
        {
            return null;
        }
        var card = Card(
        [
            .. notices.Notices.Select(row => Row(ui, screen, row)),
            screen.Waits() == Screen.Types.Wait.Types.What.Card ? Waits("NT.wait", Waiting(Screen.Types.Wait.Types.What.Card)) : null,
            Problem("NT.problem", problem),
        ]);
        card.Key = "notices";
        return card;
    }

    private static Column Row(Ui ui, Screen screen, NoticesScreen.Types.Row row)
    {
        var model = ui.Model;
        var n = row.Notice;
        bool card = n.Args.ContainsKey("yubikey");
        ScreenPress.Types.OfNotice This() => new() { Id = n.Id };
        void Ask(string button, string title, string yes, string text, Action<string> does, Sheet.Line? field = null) =>
            model.Ask(new Sheet.Question(button, title, yes, does) { Text = text, Danger = true, Field = field });
        string gone = card ? T("The YubiKey is gone") : T("The sheet is destroyed");
        Push? Button(string name)
        {
            (string? text, Action does) = name switch
            {
                NT.NotMe => (T("This wasn't me"), () => Ask(name, T("Someone has the group's recovery key"), T("Leave the group"),
                    T("Only the recovery key changes the main device, and nothing undoes it. Leave the group on each of your devices, then make a new group and join them to it."),
                    _ => model.AskLeave())),
                NT.Answer => (T("Answer"), () => model.Join(AD.Screen, request: n.Args.GetValueOrDefault("request", ""))),
                NT.Erase => (T("Erase from the YubiKey"), () => Ask(name, T("Erase the recovery key from the YubiKey?"), T("Erase"),
                    T("The recovery key that you used goes from the YubiKey %@. The new recovery key stays good.", n.Args.GetValueOrDefault("yubikey", "")),
                    pin => _ = model.Press(NT.Screen, name, p => p.Notice = new ScreenPress.Types.OfNotice { Id = n.Id, Card = new ProcessAnswer.Types.Card { Pin = pin } }),
                    new Sheet.Line(T("The YubiKey's PIN"), "", Secret: true, pin => pin.Length > 0))),
                NT.Gone => (gone, () => Ask(name, T("Is the recovery key that you used gone?"), gone,
                    T("CBB asks about it no more. Whoever finds that key can take the group of its time over."),
                    _ => model.Press(NT.Screen, name, p => p.Notice = This()))),
                NT.Move => (T("Move the group"), () => model.Open(new Sheet.Move())),
                _ => (T("Open the device"), (Action)(() => model.Select(n.Args.GetValueOrDefault("device", "")))),
            };
            var push = Push.Of(name, text, does);
            push.Key = name;
            return Able(push, screen.Can(name));
        }
        string why = n.Args.GetValueOrDefault("why", "");
        bool allows = n.Kind == "refused" && AppModel.MayAllow(why);
        string[] others = [.. row.Buttons.Where(b => b != NT.Close)];
        return new Column
        {
            Key = n.Id, Gap = Small,
            Kids =
            [
                new Row
                {
                    Gap = Small,
                    Kids =
                    [
                        Grow(Line(Shapes.Info, new Label(Told.Notice(row, model.Names)) { Selects = true })),
                        row.Buttons.Contains(NT.Close)
                            ? Able(At(Push.Of(NT.Close, Shapes.Close, T("Close"), () => _ = model.Press(NT.Screen, NT.Close, p => p.Notice = This()), 16), down: VerticalAlignment.Top),
                                screen.Can(NT.Close))
                            : null,
                    ],
                },
                others.Length == 0 && !allows ? null : new Wrap
                {
                    Gap = Small,
                    Kids =
                    [
                        .. others.Select(Button),
                        allows ? Able(Push.Of("allow", T("Allow"), () => _ = model.Allow(why)), !model.Busy) : null,
                    ],
                },
            ],
        };
    }

    // MARK: Files on their way (FL)

    private static IEnumerable<Node> Files(Ui ui)
    {
        var model = ui.Model;
        if (model.Screen(FL.Screen) is not { Files: { } files } screen)
        {
            yield break;
        }
        foreach (var came in files.Came)
        {
            // The service saves them by itself; the app with the engine inside does it at once.
            var card = Card(Line(Shapes.Download, new Column { Gap = 2, Kids = [Strong(T("Files from %@", came.Origin.Shown())), Sum(came.Sum)] }, Paint.Accent, 22));
            (card.Key, card.Id) = (came.Id, "FL.came");
            yield return card;
        }
        foreach (var m in files.Coming)
        {
            yield return Moving("coming" + m.Id.Hex(), T("On the way from %@", m.Device.Shown()), null, m.Done, m.Total);
        }
        foreach (var g in files.Going)
        {
            if (g.Problem is null)
            {
                yield return Moving("going" + g.Number, T("On the way to %@", g.Device.Shown()), g.Sum, g.Done, g.Total);
                continue;
            }
            var card = Card(
                Strong(T("Not sent to %@", g.Device.Shown())),
                g.Sum is null ? null : Sum(g.Sum),
                Problem("FL9.problem", model.ProblemOf(g.Problem, g.Device.Shown())),
                new Row
                {
                    Gap = Small, Across = HorizontalAlignment.Left,
                    Kids =
                    [
                        Press(ui, screen, FL.SendAgain, T("Send again"), does: () => _ = model.Press(FL.Screen, FL.SendAgain, p => p.Going = g.Number)),
                        Press(ui, screen, FL.Drop, T("Do not send"), Cbb.Ui.Look.Danger, () => _ = model.Press(FL.Screen, FL.Drop, p => p.Going = g.Number)),
                    ],
                });
            card.Key = "going" + g.Number;
            yield return card;
        }
    }

    private static Box Moving(string key, string title, FilesScreen.Types.Sum? sum, ulong done, ulong total)
    {
        var card = Card(
            Strong(title), sum is null ? null : Sum(sum),
            new Progress(total > 0 ? Math.Min(1, (double)done / total) : null) { Name = title },
            total > 0 ? Dim(T("%@ of %@", Size(Math.Min(done, total)), Size(total)), 12) : null);
        (card.Key, card.Id) = (key, "FL8");
        return card;
    }
}
