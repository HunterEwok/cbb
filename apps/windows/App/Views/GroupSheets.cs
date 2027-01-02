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
using What = Cbb.Api.V1.Screen.Types.Wait.Types.What;

namespace Cbb.Views;

/// <summary>Why it does not sync (WH), the group's server (SV) and the copies of the group (GC).</summary>
internal static class GroupSheets
{
    private static Push Done(Ui ui, Sheet sheet, string id, bool focus = true)
    {
        var done = Push.Of(id, T("Done"), () => ui.Model.Leave(sheet), Cbb.Ui.Look.Accent);
        done.Focus = focus;
        return done;
    }

    private static Ring Loading => new() { Size = 30, Margin = new(0, 40, 0, 40), Across = HorizontalAlignment.Center };

    // MARK: Why it does not sync

    public static Node Why(Ui ui, Sheet.Why sheet)
    {
        var model = ui.Model;
        var screen = model.Screen(WH.Screen);
        List<Node?> kids = [Away(screen)];
        if (screen?.Why is not { } why)
        {
            kids.Add(Loading);
        }
        else if (why.Reasons.Count == 0)
        {
            kids.Add(Line(Shapes.Check, new Label(T("Everything syncs.")) { Id = "why-none", Bold = true, Size = 16 }, Paint.Accent));
        }
        else
        {
            kids.Add(Card(Reason(ui, sheet, screen, why.Reasons[0], first: true)));
            if (why.Reasons.Count > 1)
            {
                kids.Add(Strong(T("Also")));
                kids.Add(Card([.. why.Reasons.Skip(1).Select(r => Reason(ui, sheet, screen, r, first: false))]));
            }
        }
        kids.Add(Problem("WH.problem", model.ProblemOf(screen)));
        return Sheets.Frame(ui, sheet, "why-sheet", T("Why it does not sync"), 480, new Column { Gap = Medium, Kids = kids }, [Space, Done(ui, sheet, "why.done")]);
    }

    private static Column Reason(Ui ui, Sheet sheet, Screen screen, WhyScreen.Types.Row row, bool first)
    {
        var (model, r) = (ui.Model, row.Why);
        bool stops = r.Level == Api.V1.Why.Types.Level.Stop;
        // The main device brings its group back instead of leaving it.
        string? advice = row.Button == WH.Restore ? T("Restore the group on this device with its recovery key.") : Told.Advice(r);
        string code = r.Detail.Length > 0 ? r.Code + ": " + r.Detail : r.Code;
        bool updates = model.System.UpdatesItself || row.Button != WH.Update;
        return new Column
        {
            Key = r.Code, Id = "why-" + r.Code, Gap = 4,
            Kids =
            [
                Line(stops ? Shapes.Stop : r.Level == Api.V1.Why.Types.Level.Warn ? Shapes.Warning : Shapes.Info,
                    new Label(Told.Why(r)) { Bold = first, Size = first ? 16 : 14 }, stops ? Paint.Danger : Paint.Dim, 20),
                advice is null ? null : Dim(advice, 13),
                model.Tell.Details ? new Label(code) { Mono = true, Size = 12, Color = Paint.Dim, Selects = true } : null,
                row.Button.Length == 0 || !updates ? null
                    : At(Press(ui, screen, row.Button, Help(row.Button), row.Button == WH.Leave ? Cbb.Ui.Look.Danger : Cbb.Ui.Look.Normal, () => Go(ui, sheet, row.Button))!, HorizontalAlignment.Left),
            ],
        };
    }

    private static string Help(string button) => button switch
    {
        WH.On => T("Turn on"),
        WH.InternetOn => T("Turn on Internet"),
        WH.Server => T("Server"),
        WH.Trust => T("Trust this network"),
        WH.Restore => T("Restore the group"),
        WH.Update => T("Update CBB"),
        _ => T("Leave the group"),
    };

    private static void Go(Ui ui, Sheet sheet, string button)
    {
        var model = ui.Model;
        switch (button)
        {
            case WH.Server:
                model.Open(new Sheet.Server());
                break;
            case WH.Restore:
                model.Open(new Sheet.Move());
                break;
            case WH.Update:
                model.Leave(sheet);
                // The window's card has the command of a package manager.
                if (model.State?.Engine?.UpdateCommand.Length == 0)
                {
                    _ = model.InstallUpdate();
                }
                break;
            case WH.Leave:
                _ = model.AskLeave();
                break;
            default:
                _ = model.Press(WH.Screen, button);
                break;
        }
    }

    // MARK: The server

    private sealed class Link
    {
        public string Typed { get; set; } = "";
        public bool Scans { get; set; }
        public SeenCode Seen { get; } = new();
    }

    public static Node Server(Ui ui, Sheet.Server sheet)
    {
        var model = ui.Model;
        var screen = model.Screen(SV.Screen);
        var own = ui.Of(sheet, () => new Link());
        IReadOnlyList<Node?> kids = [Loading];
        if (screen?.Server is { } at)
        {
            if (at.Next is not null)
            {
                (own.Typed, own.Scans) = ("", false);
            }
            kids =
            [
                Away(screen), Now(at), Problem("SV.problem", model.ProblemOf(screen)),
                .. at.Next is not null ? Next(ui, screen, at.Next) : at.Main ? Another(ui, screen, own) : [],
            ];
        }
        return Sheets.Frame(ui, sheet, "server", T("Server"), 480, new Column { Gap = Medium, Kids = kids }, [Space, Done(ui, sheet, "server.done", focus: false)]);
    }

    private static Row Fact(string id, string name, string value, bool bad = false) => new()
    {
        Gap = Medium, Margin = new(Medium, 9, Medium, 10),
        Kids = [Dim(name), new Label(value) { Id = id, Grows = true, Align = TextAlignment.End, Selects = true, Color = bad ? Paint.Danger : Paint.Text }],
    };

    /// <summary>The server of now, and how this device stands with it.</summary>
    private static Column Now(ServerScreen at)
    {
        var server = at.Server ?? new Endpoint();
        bool fails = !server.Connected && server.Error.Length > 0;
        return new Column
        {
            Gap = Small,
            Kids =
            [
                Rows(
                    Fact("SV.server", T("Server"), server.Title()),
                    Fact("SV.state", T("State"), server.Connected ? T("Connected") : fails ? T("Does not answer") : T("Not connected"), fails)),
                !at.Changed ? null : Line(Shapes.Check,
                    new Label(T("The group is on this server now. Its devices move by themselves once they meet the group.")) { Id = "SV.changed", Color = Paint.Accent, Live = true }, Paint.Accent),
                !server.SecretPath ? null : new Label(T("The link of this server has a secret path. Whoever knows the link can use the server.")) { Id = "SV.secret", Color = Paint.Dim, Size = 13 },
                at.Main ? null : new Label(T("The server is changed on the group's main device.")) { Id = "SV.main", Color = Paint.Dim, Size = 13 },
            ],
        };
    }

    /// <summary>The link of another server, and the way back to the project's.</summary>
    private static Node?[] Another(Ui ui, Screen screen, Link own)
    {
        void Gives(string link) => _ = ui.Model.Press(SV.Screen, SV.Link, p => p.Code = link);
        void Typed()
        {
            if (screen.Can(SV.Link) && own.Typed.Trim().Length > 0)
            {
                string link = own.Typed;
                own.Typed = "";
                Gives(link);
            }
        }
        void Reads(string text)
        {
            if (ui.Model.Screen(SV.Screen)?.Can(SV.Link) == true && own.Seen.Takes(text))
            {
                Gives(text);
            }
        }
        bool sees = ui.Camera is not null && ui.Model.System.HasCamera;
        var scan = Push.Of("SV.scan", T("Scan QR Code"), () =>
        {
            own.Scans = true;
            own.Seen.Again();
        });
        (scan.Enabled, scan.Across) = (screen.Can(SV.Link), HorizontalAlignment.Left);
        var go = Press(ui, screen, SV.Link, T("Continue"), Cbb.Ui.Look.Accent, Typed);
        if (go is not null)
        {
            (go.Enabled, go.Across) = (go.Enabled && own.Typed.Trim().Length > 0, HorizontalAlignment.Left);
        }
        return
        [
            Strong(T("Another server")),
            !sees ? null : own.Scans ? KeySheets.Camera(ui, Reads) : scan,
            new Field(own.Typed, text => own.Typed = text) { Id = "SV.field", Name = T("The server's link"), Hollow = "cbb://server?…", Mono = true, Enters = Typed },
            go, Press(ui, screen, SV.Project, T("Back to cbb.tools")) is { } back ? At(back, HorizontalAlignment.Left) : null,
            Dim(T("A server of your own prints its link and QR code when it starts."), 13),
        ];
    }

    /// <summary>What the change means, before the person says yes.</summary>
    private static Node?[] Next(Ui ui, Screen screen, ServerScreen.Types.Next next) =>
    [
        Strong(T("Change the group's server?")),
        Rows(Fact("SV.next", T("New server"), next.Project ? "cbb.tools" : next.Address)),
        new Label(T("Every device of the group moves to this server. One that is off now moves once it meets the group on the local network, or while the earlier server still runs.")),
        screen.Wait is null || screen.Waits() == What.Engine ? null
            : Waits("SV.wait", screen.Waits() == What.Server ? T("Connecting to the server…") : Waiting(screen.Waits())),
        new Row
        {
            Gap = Small, Across = HorizontalAlignment.Left,
            Kids = [Press(ui, screen, SV.Change, T("Change the server"), Cbb.Ui.Look.Accent), Press(ui, screen, SV.Stay, T("Cancel"))],
        },
    ];

    // MARK: The copies of the group

    /// <summary>The devices with a copy, for the row in Settings.</summary>
    public static string CopiesOf(IEnumerable<Device> devices)
    {
        string[] names = [.. devices.Where(d => d.HasGroupCopy && d.GroupCopy).Select(d => d.Shown())];
        return names.Length == 0 ? T("Only on this device") : List(names);
    }

    public static Node Copies(Ui ui, Sheet.Copies sheet)
    {
        var model = ui.Model;
        var screen = model.Screen(Cbb.Screens.GC.Screen);
        IReadOnlyList<Node?> kids = screen?.Copies is not { } copies ? [Loading] :
        [
            Away(screen),
            copies.Devices.Count == 0 ? Dim(T("No other computer or phone is in the group.")) : Rows([.. copies.Devices.Select(r => Keeps(ui, screen, r))]),
            Dim(T("If this device is lost, the recovery key brings the group back from a copy on another device."), 13),
            !copies.Recovery ? new Label(T("The group has no recovery key, so a copy brings nothing back.")) { Id = "GC.recovery", Color = Paint.Danger, Size = 13 }
                : copies.Alone ? new Label(T("No other device has the present copy: if this device is lost now, the group is lost.")) { Id = "GC.alone", Color = Paint.Danger, Size = 13 } : null,
            Problem("GC.problem", model.ProblemOf(screen)),
        ];
        return Sheets.Frame(ui, sheet, "copies", T("Copy of the group"), 480, new Column { Gap = Medium, Kids = kids }, [Space, Done(ui, sheet, "copies.done")]);
    }

    private static Row Keeps(Ui ui, Screen screen, CopiesScreen.Types.Row r)
    {
        string button = r.Keeps ? Cbb.Screens.GC.Drop : Cbb.Screens.GC.Keep;
        string state = r.State switch
        {
            CopiesScreen.Types.State.Present => T("Has the present copy"),
            CopiesScreen.Types.State.Old => T("Has an old copy"),
            _ => r.Keeps ? T("No copy yet: it comes once the two devices meet") : T("Keeps no copy"),
        };
        return new Row
        {
            Key = r.Device.Id, Gap = Medium, Margin = new(Medium, 6, Medium, 6),
            Kids =
            [
                new Column { Gap = 2, Grows = true, Down = VerticalAlignment.Center, Kids = [new Label(r.Device.Shown()), Dim(state, 12)] },
                new Switch(r.Keeps, _ => ui.Model.Press(Cbb.Screens.GC.Screen, button, p => p.Device = new ScreenPress.Types.DeviceChoice { Device = r.Device.Id }))
                {
                    Id = button, Name = r.Device.Shown(), Hint = state, Enabled = r.Can && screen.Can(button), Down = VerticalAlignment.Center,
                },
            ],
        };
    }
}
