// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Screens;
using static Cbb.Texts.Words;

namespace Cbb.Model;

/// <summary>A line of the menu of the icon in the notification area.</summary>
/// <param name="Does">Nothing for a line that only says something.</param>
public sealed record TrayLine(string Text, Action? Does = null)
{
    /// <summary>A line between groups.</summary>
    public static TrayLine Between { get; } = new("");

    /// <summary>It is a switch, and how it stands.</summary>
    public bool? On { get; init; }

    public bool Enabled { get; init; } = true;

    public IReadOnlyList<TrayLine> Lines { get; init; } = [];
}

/// <summary>What the icon in the notification area shows: the state of this device, and the menu of a click.</summary>
public static class Tray
{
    public enum Face
    {
        /// <summary>In no group, or something is wrong.</summary>
        Alone,
        Group,

        /// <summary>Another device is online.</summary>
        Online,
    }

    public static Face FaceOf(AppModel model) => model.Problem is not null || !model.InGroup ? Face.Alone
        : model.Others.Any(d => d.Online) ? Face.Online : Face.Group;

    /// <summary>The state in one line, for the pointer's help.</summary>
    public static string State(AppModel model) => model.Problem is { } problem ? problem.Split('\n')[0]
        : model.State is null ? T("One moment…")
        : model.InGroup ? T("%lld of %lld online", model.Devices.Count(d => d.IsOnline()), model.Devices.Count)
        : T("This device is in no group yet");

    /// <param name="open">Shows the window.</param>
    public static IReadOnlyList<TrayLine> Menu(AppModel model, Action open, Action quit)
    {
        List<TrayLine> lines = [new(State(model))];
        if (model.Message is { } message)
        {
            // A menu has no room for more than the first line of it.
            string first = message.Split('\n')[0];
            lines.Add(new(first.Length > 90 ? first[..89] + "…" : first));
        }
        if (model.InGroup && model.Problem is null && model.Screen(HM.Screen) is { Home: { } home } screen)
        {
            lines.Add(TrayLine.Between);
            lines.AddRange(Switches(model, screen, home, open));
        }
        lines.Add(TrayLine.Between);
        lines.Add(new(T("Open CBB"), open));
        lines.Add(new(T("Settings…"), () =>
        {
            open();
            model.Open(new Sheet.Settings());
        }));
        if (model.Problem is null && model.Update is { Length: > 0 } version)
        {
            // What a package manager installed it updates itself: the window has its command.
            bool command = model.State!.Engine.UpdateCommand.Length > 0;
            lines.Add(new(T("Update to %@", version), command ? open : () => _ = model.InstallUpdate()) { Enabled = command || !model.Busy });
        }
        lines.Add(TrayLine.Between);
        lines.Add(new(T("Quit"), quit));
        return lines;
    }

    private static IEnumerable<TrayLine> Switches(AppModel model, Screen screen, HomeScreen home, Action open)
    {
        void Press(string button, ulong? forMs = null) => _ = PressNow(model, button, forMs, open);
        yield return new(home.On ? "CBB" : Until(home.OffUntilMs) is { } until ? T("Sync off until %@", until) : T("Sync off"), () => Press(home.On ? HM.Off : HM.On))
        {
            On = home.On, Enabled = screen.Can(HM.On) || screen.Can(HM.Off),
        };
        if (home.On)
        {
            yield return new(T("Turn sync off"))
            {
                Enabled = screen.Can(HM.Off), Lines = [.. Enum.GetValues<MuteTime>().Select(t => new TrayLine(t.Title(), () => Press(HM.Off, t.Ms())))],
            };
        }
        yield return new(T("Internet"), () => Press(home.Internet ? HM.InternetOff : HM.InternetOn))
        {
            On = home.Internet, Enabled = screen.Can(HM.InternetOn) || screen.Can(HM.InternetOff),
        };
    }

    private static async Task PressNow(AppModel model, string button, ulong? forMs, Action open)
    {
        await model.Say(HM.Screen, button, forMs is { } ms ? p => p.ForMs = ms : null);
        // The window asks whether the person agrees (HM8), and says what did not work.
        if (model.Screen(HM.Screen) is { } now && (now.Home?.Asks == true || now.Problem is not null))
        {
            open();
        }
    }
}
