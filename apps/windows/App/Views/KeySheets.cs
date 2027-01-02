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
using Step = Cbb.Api.V1.MoveScreen.Types.Step;

namespace Cbb.Views;

/// <summary>The screens with the group's recovery key: a group is made (CR), or moves here (MV).</summary>
internal static class KeySheets
{
    public static Node Create(Ui ui, Sheet.Create sheet)
    {
        var model = ui.Model;
        var screen = model.Screen(CR.Screen) ?? new Screen { Name = CR.Screen, Create = new CreateScreen() };
        if (model.NewKey is { } key)
        {
            return NewKeyOf(ui, sheet, screen, key);
        }
        var create = Press(ui, screen, CR.Create, T("Create a group"), Cbb.Ui.Look.Accent);
        return Sheets.Frame(ui, sheet, "create", T("Create a group"), 480, new Column
        {
            Gap = Medium,
            Kids =
            [
                Problem("CR.problem", model.ProblemOf(screen)),
                screen.Wait is null ? null : Waits("CR.wait", Waiting(screen.Waits())),
                create, .. InFile(ui, screen, CR.KeysInFile),
            ],
        }, [Space, Sheets.Close(ui, sheet, CR.Cancel, T("Cancel"), focus: true)]);
    }

    /// <summary>The keys of the group would lie in a file, since this computer has no hardware for them.</summary>
    private static Node?[] InFile(Ui ui, Screen screen, string button) => !screen.Has(button) ? [] :
    [
        Strong(T("Keep the group's keys in a file?")),
        Dim(T("This computer has no hardware that keeps them. Whoever copies that file can act as the group's main device. A group made on a phone keeps its keys in the phone's hardware.")),
        Press(ui, screen, button, T("Continue")),
    ];

    /// <summary>The picture of the camera, or a struck-out one where the app may not use it.</summary>
    public static Node Camera(Ui ui, Action<string> reads) => new Box
    {
        Key = "camera", Id = "camera", Height = 280, Radius = Math.Min(Paint.Style.Card, 20), Ground = Paint.Soft,
        Kids =
        [
            ui.Camera is { } camera && ui.Model.System.HasCamera
                ? new Foreign(() => camera(reads))
                : new Picture(Shapes.CameraOff, 44, Paint.Dim) { Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center },
        ],
    };

    // MARK: The move

    /// <summary>What the person gives of the old key. It goes once the logic has it.</summary>
    private sealed class Given
    {
        public RecoveryGrid Grid { get; } = new();
        public int Focus { get; set; } = -1;
        public string Pin { get; set; } = "";
        public bool Card { get; set; }

        /// <summary>The person adds the key of an earlier move.</summary>
        public bool Earlier { get; set; }

        /// <summary>The camera read a code. It rests then, or it would read the same one again and again.</summary>
        public bool Scanned { get; set; }

        public (Step, bool) At { get; set; }

        public void Forget()
        {
            Grid.Clear();
            (Focus, Pin, Card, Earlier, Scanned) = (-1, "", false, false, false);
        }
    }

    public static Node Move(Ui ui, Sheet.Move sheet)
    {
        var model = ui.Model;
        var screen = model.Screen(MV.Screen) ?? new Screen { Name = MV.Screen, Move = new MoveScreen() };
        if (model.NewKey is { } key)
        {
            return NewKeyOf(ui, sheet, screen, key);
        }
        var move = screen.Move;
        var given = ui.Of(sheet, () => new Given());
        if (given.At != (move.Step, move.Again))
        {
            given.At = (move.Step, move.Again);
            given.Forget();
        }
        IReadOnlyList<Node?> step = move.Step switch
        {
            Step.KeysInFile => InFile(ui, screen, MV.KeysInFile),
            Step.Key => Key(ui, screen, given, MV.KeySheet, MV.KeyCard),
            Step.Devices when given.Earlier && screen.Has(MV.EarlierSheet) =>
            [
                new Label(T("If the group moved to the lost main device with this same recovery key, give the key that was made then.")),
                .. Key(ui, screen, given, MV.EarlierSheet, MV.EarlierCard),
                At(Cards.Link("MV.back", T("Back"), () => given.Earlier = false), HorizontalAlignment.Left),
            ],
            Step.Devices => Who(ui, screen, given),
            _ => [Press(ui, screen, MV.Retry, T("Try again"))],
        };
        return Sheets.Frame(ui, sheet, "move", move.Restores || !model.InGroup ? T("Restore a group") : T("Move the group to this device"), 480, new Column
        {
            Gap = Medium,
            Kids =
            [
                Problem("MV.problem", model.ProblemOf(screen)),
                screen.Wait is null ? null : Waits("MV.wait", Waiting(screen.Waits())), .. step,
            ],
        }, [Space, Sheets.Close(ui, sheet, MV.Cancel, T("Cancel"))]);
    }

    /// <summary>The recovery key: the sheet's code, its text, or a YubiKey.</summary>
    private static Node?[] Key(Ui ui, Screen screen, Given given, string sheet, string card)
    {
        bool able = screen.Can(sheet);
        var other = Cards.Link("MV.other", given.Card ? T("Use the sheet instead") : T("Use a YubiKey instead"), () => given.Card = !given.Card);
        (other.Enabled, other.Across) = (able, HorizontalAlignment.Left);
        if (given.Card)
        {
            bool fits = Pin(given.Pin);
            void Uses()
            {
                if (Pin(given.Pin) && screen.Can(card))
                {
                    string pin = given.Pin;
                    given.Pin = "";
                    _ = ui.Model.Press(MV.Screen, card, p => p.Card = new ProcessAnswer.Types.Card { Pin = pin });
                }
            }
            var use = Press(ui, screen, card, T("Use the YubiKey"), Cbb.Ui.Look.Accent, Uses)!;
            use.Enabled = use.Enabled && fits;
            return
            [
                Dim(T("The YubiKey's PIN"), 13),
                new Field(given.Pin, text => given.Pin = text) { Id = "MV.pin", Name = T("The YubiKey's PIN"), Secret = true, Enabled = able, Focus = true, Enters = Uses },
                use, other, Dim(T("Plug the YubiKey in, type its PIN, then touch it when it blinks."), 13),
            ];
        }
        void Reads(string text)
        {
            if (!given.Scanned && ui.Model.Screen(MV.Screen)?.Can(sheet) == true)
            {
                given.Scanned = true;
                _ = ui.Model.Press(MV.Screen, sheet, p => p.Sheet = new ProcessAnswer.Types.Sheet { Qr = text });
            }
        }
        var go = Press(ui, screen, sheet, T("Continue"), Cbb.Ui.Look.Accent,
            () => _ = ui.Model.Press(MV.Screen, sheet, p => p.Sheet = new ProcessAnswer.Types.Sheet { Text = given.Grid.Text }))!;
        go.Enabled = go.Enabled && !given.Grid.IsEmpty;
        bool sees = ui.Camera is not null && ui.Model.System.HasCamera;
        int focus = given.Focus;
        return
        [
            !sees ? null : given.Scanned ? Push.Of("MV.scan", T("Scan again"), () => given.Scanned = false) : able ? Camera(ui, Reads) : null,
            new Column
            {
                Gap = 6,
                Kids =
                [
                    .. Enumerable.Range(0, RecoveryGrid.Rows).Select(row => new Row
                    {
                        Gap = 6,
                        Kids =
                        [
                            .. Enumerable.Range(row * RecoveryGrid.GroupsPerRow, RecoveryGrid.GroupsPerRow).Select(i => new Field(given.Grid.Cells[i], text =>
                            {
                                int next = given.Grid.Take(text, i);
                                given.Focus = next != i ? next : given.Focus;
                            })
                            {
                                Id = "MV.group." + i, Name = T("The recovery key") + " " + (i + 1), Mono = true, Align = TextAlignment.Center, Grows = true, Enabled = able, Focus = focus == i, MinWidth = 40,
                            }),
                        ],
                    }),
                ],
            },
            go, other,
            Dim(sees ? T("Scan the code on the group's recovery sheet, or type its text. The key stays on this device only for this change.")
                : T("Type the recovery key from the sheet, or paste its QR code's text. The key stays on this device only for this change."), 13),
        ];
    }

    private static bool Pin(string pin) => System.Text.Encoding.UTF8.GetByteCount(pin) is >= 6 and <= 8;

    /// <summary>Who stays. This device is there without a choice.</summary>
    private static Node?[] Who(Ui ui, Screen screen, Given given)
    {
        var move = screen.Move;
        string[] from = [.. ((string[])[move.From, move.MadeMs > 0 ? Date(Moment(move.MadeMs)) : ""]).Where(s => s.Length > 0)];
        static Node Note(string id, Drawing icon, string text) => Line(icon, new Label(text) { Id = id }, icon == Shapes.Warning ? Paint.Danger : Paint.Dim);
        var earlier = Cards.Link("MV.earlier", T("Add an earlier key"), () => given.Earlier = true);
        (earlier.Enabled, earlier.Across) = (screen.Can(MV.EarlierSheet), HorizontalAlignment.Left);
        return
        [
            Strong(T("Who stays in the group")),
            move.Older ? Note("MV.older", Shapes.Warning, T("The group has changed since this copy was made: a device that was removed meanwhile may be in the list again. Untick it.")) : null,
            move.Alone ? Note("MV.alone", Shapes.Warning, T("No other device of the group answered, so the group may have changed since this copy was made.")) : null,
            move.Again ? Note("MV.again", Shapes.Info, T("The devices that the lost main device added are not in this list. Add them again after the move.")) : null,
            Rows([.. move.Devices.Select(row => Stays(ui, screen, row))]),
            from.Length == 0 ? null : new Label(T("The copy of the group: %@", string.Join(", ", from))) { Id = "MV.copy", Color = Paint.Dim, Size = 13 },
            Dim(T("An unticked device is removed, and joins again only as a new device."), 13),
            Press(ui, screen, MV.MoveAgain, T("Make this device the main device"), Cbb.Ui.Look.Accent),
            Press(ui, screen, MV.DevicesNext, T("Continue"), Cbb.Ui.Look.Accent),
            screen.Has(MV.EarlierSheet) ? earlier : null,
        ];
    }

    private static Row Stays(Ui ui, Screen screen, MoveScreen.Types.Row row)
    {
        string name = row.Device.Shown();
        return new Row
        {
            Key = row.Device.Id, Gap = Small, Margin = new(Medium, 6, Medium, 6),
            Kids =
            [
                new Check("", row.Stays, stays => _ = ui.Model.Press(MV.Screen, MV.Device, p => p.Device = new ScreenPress.Types.DeviceChoice { Device = row.Device.Id, Stays = stays }))
                {
                    Id = MV.Device + "." + row.Device.Id.Hex(), Name = name, Enabled = !row.Me && screen.Can(MV.Device), Down = VerticalAlignment.Center, Width = 28,
                },
                new Column
                {
                    Grows = true,
                    Kids =
                    [
                        new Label(name), row.Main ? Dim(T("Main device until now"), 12) : null,
                        Dim(row.Me ? T("This device") : row.Stays ? T("Stays") : T("Removed"), 12),
                    ],
                },
            ],
        };
    }

    // MARK: The new key

    private static Node NewKeyOf(Ui ui, Sheet sheet, Screen screen, NewKey key)
    {
        var model = ui.Model;
        bool rests = model.Busy || screen.Wait is not null;
        string name = screen.Name;
        void Keep(bool kept) => _ = model.KeepKey(kept);
        Push Able(Push push, bool can = true)
        {
            push.Enabled = can && !rests;
            return push;
        }
        string? problem = model.ProblemOf(screen);
        var done = key.OnCard
            ? Push.Of(name + ".done", T("Done"), () => Keep(true), Cbb.Ui.Look.Accent)
            : Push.Of(name + ".done", T("I kept it"), () => model.Ask(
                new Sheet.Question("kept", T("Did you keep the sheet?"), T("I kept it"), _ => Keep(true)) { No = T("Back") }), Cbb.Ui.Look.Accent);
        return Sheets.Frame(ui, sheet, "new-key", T("Save the group's recovery key"), 500, new Column
        {
            Gap = Medium,
            Kids =
            [
                Dim(T("Only with it can the group move to another main device if this device is lost. It is shown only now.")),
                key.Moves && !key.OnCard ? new Label(T("This is the group's new recovery key. The group moves to this device when you are done here.")) : null,
                key.Modules.Count == 0 ? null : new QrPicture(key.Modules) { Id = name + ".qr", Name = T("QR code"), Width = 200, Height = 200, Across = HorizontalAlignment.Center },
                new Column { Id = name + ".key", Gap = 4, Across = HorizontalAlignment.Center, Kids = [.. key.Lines.Select(l => new Label(l) { Mono = true, Size = 16 })] },
                new Label(T("Print this sheet or save it as a PDF now. It shows only this once.")) { Size = 13 },
                screen.Wait is null ? null : Waits(name + ".wait", Waiting(screen.Waits())),
                Problem(name + ".problem", problem),
                problem is null && model.Message is { } message ? new Label(message) { Id = name + ".message", Size = 13, Live = true } : null,
                new Row
                {
                    Gap = Small, Across = HorizontalAlignment.Left,
                    Kids =
                    [
                        Able(Push.Of(name + ".print", T("Print"), () => _ = Print(model, key))),
                        Able(Push.Of(name + ".yubikey", T("Write to YubiKey"), () => model.Ask(
                            new Sheet.Question("pin", T("Write to YubiKey"), T("Continue"), pin => _ = model.SealKey(pin))
                            {
                                Text = T("Plug the YubiKey in and type its PIN. Touch it when it blinks."), Field = new Sheet.Line(T("The YubiKey's PIN"), "", Secret: true, Pin),
                            })), !key.OnCard),
                        model.Busy && screen.Wait is null ? new Ring { Size = 18, Down = VerticalAlignment.Center } : null,
                    ],
                },
            ],
        },
        [
            sheet is Sheet.Move && screen.Has(MV.Cancel) ? Sheets.Close(ui, sheet, MV.Cancel, T("Cancel")) : null, Space,
            key.OnCard ? null : Able(Push.Of(name + ".skip", T("Leave without saving"), () => model.Ask(
                new Sheet.Question("unsaved", T("Leave without saving the recovery key?"), T("Leave without saving"), _ => Keep(false))
                {
                    Text = T("Without it, losing this device means making a new group and joining every device to it again."), No = T("Back"), Danger = true,
                }))),
            Able(done),
        ]);
    }

    private static async Task Print(AppModel model, NewKey key)
    {
        try
        {
            await model.System.PrintRecovery(key.Lines, key.Modules);
        }
        catch (Exception e)
        {
            model.Says(model.Tell.Error(e));
        }
    }
}
