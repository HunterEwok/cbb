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

/// <summary>Settings: the look and the language, the start at sign-in, the server, the advanced ones, leaving, and what CBB this is.</summary>
internal static class SettingsSheet
{
    private static readonly ulong[] s_copy = [60_000, 300_000, 900_000, 1_800_000, 3_600_000], s_secret = [5_000, 15_000, 30_000, 60_000, 120_000];

    /// <summary>In bytes: 25 MB to 1 GB, the most that goes at once.</summary>
    private static readonly ulong[] s_sizes = [.. ((ulong[])[25, 50, 100, 250, 500, 1024]).Select(n => n << 20)];

    private sealed class Own
    {
        public int Clicks { get; set; }
        public string? SignInProblem { get; set; }

        /// <summary>The sizes of files as the engine has them; null until it said.</summary>
        public Settings? Sizes { get; set; }
        public string? SizesProblem { get; set; }
        public bool Asked { get; set; }
    }

    public static Node Of(Ui ui, Sheet.Settings sheet)
    {
        var model = ui.Model;
        var own = ui.Of(sheet, () => new Own());
        bool advanced = model.Settings.Advanced && model.InGroup;
        if (advanced && !own.Asked)
        {
            own.Asked = true;
            _ = Ask(ui, own, null);
        }
        var done = Push.Of("settingsDone", T("Done"), () => model.Leave(sheet), Cbb.Ui.Look.Accent);
        done.Focus = true;
        return Sheets.Frame(ui, sheet, "settings-sheet", T("Settings"), 480, new Column
        {
            Gap = Large, Margin = new(0, 0, 2, 0),
            Kids =
            [
                Said(ui), Look(ui),
                model.System.OpensAtSignIn is { } opens ? SignIn(ui, own, opens) : null,
                // Out of a group no server and no advanced settings (ST6).
                !model.InGroup ? null : Rows(
                    Fact(T("Server"), Cards.Link(SV.Screen, model.State?.Internet?.Server.Title() ?? "cbb.tools", () => model.Open(new Sheet.Server()))),
                    Toggle("advanced", T("Advanced settings"), model.Settings.Advanced, on =>
                    {
                        model.Settings.Advanced = on;
                        model.SettingsChanged();
                    })),
                .. advanced ? Advanced(ui, own) : [],
                !model.InGroup ? null : Section(null, model.Closes ? T("This is the group's main device: closing the group ends it for every device.")
                    : T("Deletes this device's keys and the group's files here; the settings stay."), At(Cards.Leave(ui), HorizontalAlignment.Left)),
                About(ui, own),
            ],
        }, [Space, done]);
    }

    /// <summary>What the last change made here said, a refusal above all.</summary>
    private static Box? Said(Ui ui) => ui.Model.Message is not { } message ? null : Card(new Row
    {
        Gap = Small,
        Kids =
        [
            new Label(message) { Id = "settings.message", Selects = true, Live = true, Grows = true },
            At(Push.Of("settings.message.close", Shapes.Close, T("Close"), () => ui.Model.Says(null), 16), down: VerticalAlignment.Top),
        ],
    });

    /// <summary>Rows under a title, with what they mean below.</summary>
    private static Column Section(string? title, string? foot, params IReadOnlyList<Node?> kids) => new()
    {
        Gap = 6, Kids = [title is null ? null : new Label(Paint.Label(title)) { Size = 13, Bold = true, Heading = true }, .. kids, foot is null ? null : Dim(foot, 12)],
    };

    private static Row Fact(string name, Node value, string? note = null) => new()
    {
        Gap = Medium, MinHeight = 44, Margin = new(Medium, 4, Medium, 4),
        Kids =
        [
            new Column { Grows = true, Down = VerticalAlignment.Center, Kids = [new Label(name), note is null ? null : Dim(note, 12)] },
            At(value, HorizontalAlignment.Right, VerticalAlignment.Center),
        ],
    };

    private static Row Toggle(string id, string name, bool on, Action<bool> changes, bool enabled = true, string? note = null) =>
        Fact(name, new Switch(on, changes) { Id = id, Name = name, Hint = note, Enabled = enabled }, note);

    private static Row Choice(string id, string name, IReadOnlyList<(string, string)> choices, string chosen, Action<string> changes, bool enabled = true) =>
        Fact(name, new Pick(choices, chosen, changes) { Id = id, Name = name, Enabled = enabled, MinWidth = 140 });

    // MARK: The look

    private static Column Look(Ui ui)
    {
        var model = ui.Model;
        var settings = model.Settings;
        Push Appears(string value, Drawing icon, string name) => new()
        {
            Key = value, Id = "appearance." + value, Name = name, Tip = name, On = settings.Appearance == value, Padding = new(12, 6, 12, 6),
            Does = () =>
            {
                settings.Appearance = value;
                model.SettingsChanged();
            },
            Kid = new Picture(icon, 18),
        };
        return Section(T("Appearance"), null,
            new Row
            {
                Gap = 6, Across = HorizontalAlignment.Left,
                Kids = [Appears("system", Shapes.Auto, T("System")), Appears("dark", Shapes.Moon, T("Dark")), Appears("light", Shapes.Sun, T("Light"))],
            },
            new Tiles { Least = 92, Most = 140, Tall = 66, Gap = 4, Kids = [.. Tokens.Themes.Select(t => Swatch(ui, t))] },
            Rows(Choice("language", T("Language"), [("", T("System language")), .. Languages.Select(l => (l.Code, l.Name))], settings.Language, code =>
            {
                settings.Language = code;
                model.SettingsChanged();
            })));
    }

    /// <summary>A theme with its name under it.</summary>
    private static Push Swatch(Ui ui, Theme theme)
    {
        var settings = ui.Model.Settings;
        bool chosen = settings.Theme == theme.Name;
        string name = ThemeTitle(theme.Name);
        return new Push
        {
            Key = theme.Name, Id = "theme." + theme.Name, Name = name, On = chosen, Look = Cbb.Ui.Look.Plain, Padding = new(2, 6, 2, 4), Inside = HorizontalAlignment.Stretch,
            Across = HorizontalAlignment.Stretch, Down = VerticalAlignment.Stretch,
            Does = () =>
            {
                settings.Theme = theme.Name;
                ui.Model.SettingsChanged();
            },
            Kid = new Column
            {
                Gap = 4,
                Kids =
                [
                    new Box
                    {
                        Width = 28, Height = 28, Radius = 14, Ground = Skin.Swatch(Paint.Palette.Dark ? theme.Dark : theme.Light), Line = chosen ? Paint.Accent : Paint.Line, Stroke = 2,
                        Across = HorizontalAlignment.Center,
                    },
                    new Label(name) { Size = 12, Align = TextAlignment.Center, Color = chosen ? Paint.Text : Paint.Dim, Lines = 1, Silent = true },
                ],
            },
        };
    }

    private static string ThemeTitle(string name) => name switch
    {
        "board" => T("Chalkboard"),
        "blueprint" => T("Blueprint"),
        "precise" => T("Precise"),
        "glass" => T("Glass"),
        "soft" => T("Soft"),
        "swiss" => T("Swiss"),
        "hardware" => T("Hardware"),
        "deco" => T("Art Deco"),
        "liquid" => T("Liquid Glass"),
        "terminal" => T("Terminal"),
        "retro" => T("Retro"),
        "paper" => T("Paper"),
        _ => name,
    };

    private static Column SignIn(Ui ui, Own own, bool opens) => Section(null, null,
        Rows(Toggle("sign-in", T("Open at sign-in"), opens, on =>
        {
            own.SignInProblem = null;
            try
            {
                ui.Model.System.OpensAtSignIn = on;
            }
            catch (Exception e)
            {
                own.SignInProblem = ui.Model.Tell.Error(e);
            }
        })),
        Problem("sign-in.problem", own.SignInProblem));

    // MARK: The advanced ones

    private static IEnumerable<Node?> Advanced(Ui ui, Own own)
    {
        var model = ui.Model;
        bool free = !model.Busy;
        if (model.State?.Engine?.Paste is { } paste && model.Hello?.Capabilities.Contains("paste.receive") == true)
        {
            yield return Section(T("Advanced"), null, Rows(
                Toggle("paste", T("Paste from other devices"), paste.On, on => _ = model.SetPaste(on), free,
                    T("A paste from another device goes where this computer's keyboard focus is, while this app is open.")),
                !paste.On ? null : Toggle("paste.enter", T("Enter and line breaks"), paste.Enter, on => _ = model.SetPaste(true, enter: on), free)));
        }
        yield return Section(T("Size of files"), T("The most that this device sends or takes at once, all files together."),
            Rows(
                Sizes(ui, own, "max-copy", T("On the local network"), own.Sizes?.MaxCopy, n => new SettingsSet { MaxCopy = n }),
                Sizes(ui, own, "max-copy-away", T("Over the internet"), own.Sizes?.MaxCopyAway, n => new SettingsSet { MaxCopyAway = n })),
            Problem("max-copy.problem", own.SizesProblem));
        if (!model.IsRoot)
        {
            if (!model.MayHold)
            {
                yield break;
            }
            // The group moves here with its recovery key, for example when the main device is lost (AV12).
            yield return Section(null, T("With the group's recovery key, this device becomes the main device, for example when the old one is lost."),
                At(Push.Of("move.open", T("Move the group to this device"), () => model.Open(new Sheet.Move())), HorizontalAlignment.Left));
            yield break;
        }
        var group = model.State!.Group ?? new GroupSnapshotResult();
        ulong copy = group.CopyTtlMs > 0 ? group.CopyTtlMs : 300_000, secret = group.SecretTtlMs > 0 ? group.SecretTtlMs : 60_000;
        yield return Section(T("Group"), T("Only a device whose maker proves that its key is in hardware may be the main device or an admin. Admins already in the group stay."), Rows(
            Choice("ttl", T("Copy lifetime"), Times(s_copy, copy), Text(copy), ms => _ = model.SetLifetimes(Number(ms), null), free),
            Choice("secret-ttl", T("Secret lifetime"), Times(s_secret, secret), Text(secret), ms => _ = model.SetLifetimes(null, Number(ms)), free),
            Fact(T("Copy of the group"), Cards.Link(Cbb.Screens.GC.Screen, GroupSheets.CopiesOf(model.Devices), () => model.Open(new Sheet.Copies()))),
            Toggle("attestation", T("Require attestation"), group.KeyLevel == KeyLevel.KeyProven, on => _ = model.SetAttestation(on), free)));
        bool never = group.OwnerKey == "chip";
        yield return Section(T("Admins"), never
            ? T("Not available: the group's key is in the security chip of this device.")
            : T("CBB asks you once about each admin. After that, the admin's device can open the group's key and adds devices by itself."),
            Rows(Toggle("admins-alone", T("Add without asking"), !never && group.AdminsAlone, on => _ = model.SetAdminsAlone(on), free && !never)));
    }

    private static string Text(ulong n) => n.ToString(System.Globalization.CultureInfo.InvariantCulture);

    private static ulong Number(string n) => ulong.Parse(n, System.Globalization.CultureInfo.InvariantCulture);

    /// <summary>The choices, with the group's own when it is none of them.</summary>
    private static IReadOnlyList<(string, string)> Times(ulong[] choices, ulong now) =>
        [.. choices.Append(now).Distinct().Order().Select(ms => (Text(ms), ms % 60_000 == 0 ? T("%d min", ms / 60_000) : T("%d s", ms / 1000)))];

    private static Row Sizes(Ui ui, Own own, string id, string name, ulong? now, Func<ulong, SettingsSet> set) => Choice(
        id, name, now is not { } value ? [("", "…")] : [.. s_sizes.Append(value).Distinct().Order().Select(n => (Text(n), n >= 1UL << 30 ? $"{n >> 30}\u00a0GB" : $"{n >> 20}\u00a0MB"))],
        now is { } chosen ? Text(chosen) : "", n => _ = Ask(ui, own, set(Number(n))), now is not null);

    private static async Task Ask(Ui ui, Own own, SettingsSet? change)
    {
        try
        {
            (own.Sizes, own.SizesProblem) = (await ui.Model.EngineSettings(change), null);
        }
        catch (Exception e)
        {
            own.SizesProblem = ui.Model.Tell.Error(e);
        }
        Tree.Touch();
    }

    // MARK: What this is

    private static Column About(Ui ui, Own own)
    {
        var model = ui.Model;
        string version = model.Hello?.Version is { Length: > 0 } v ? v : "–";
        return Section(T("About"), null, Rows(
            new Push
            {
                Id = "version", Look = Cbb.Ui.Look.Plain, Name = T("Version") + " " + version, Tip = version, Radius = 0, MinHeight = 44, Padding = new(Medium, 4, Medium, 4),
                Across = HorizontalAlignment.Stretch, Inside = HorizontalAlignment.Stretch,
                // Seven clicks show the switch of the error details, which stays in sight while it is on.
                Does = () => own.Clicks++,
                Kid = new Row { Gap = Medium, Down = VerticalAlignment.Center, Kids = [new Label(T("Version")), new Label(version) { Mono = true, Size = 13, Lines = 1, Grows = true, Align = TextAlignment.End }] },
            },
            own.Clicks < 7 && !model.Tell.Details ? null : Toggle("errorDetails", T("Show error details"), model.Tell.Details, on =>
            {
                model.Tell.Details = on;
                own.Clicks = 7;
                model.SettingsChanged();
            }),
            new Row
            {
                Margin = new(8, 6, 8, 6),
                Kids = [At(Cards.Link("source", T("Source code and license (AGPL-3.0)"), () => model.System.Browse(new Uri("https://github.com/HunterEwok/cbb"))), HorizontalAlignment.Left)],
            }));
    }
}
