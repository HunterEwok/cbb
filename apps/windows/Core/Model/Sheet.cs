// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Screens;
using static Cbb.Texts.Words;

namespace Cbb.Model;

/// <summary>
/// What stands over the window and takes its keys. The last one is on top.
/// Each is one object from its opening to its end.
/// </summary>
public abstract class Sheet
{
    /// <summary>The screen of the shared logic that lives as long as the sheet; none for some.</summary>
    public virtual ScreenOpen? Opens => null;

    /// <summary>A device joins: AD, IN, JN or JI, opened by a button, a link or a notice.</summary>
    public sealed class Join(string screen, bool camera) : Sheet
    {
        public string Screen { get; } = screen;

        /// <summary>The code of a link.</summary>
        public string? Code { get; init; }

        /// <summary>The new device that a notice names.</summary>
        public string Request { get; init; } = "";

        public override ScreenOpen Opens => new()
        {
            Screen = Screen, Request = Request, Camera = camera ? ScreenOpen.Types.Camera.There : ScreenOpen.Types.Camera.Unspecified,
        };

        /// <summary>The button that takes the code.</summary>
        public string CodeButton => Screen switch { AD.Screen => AD.Code, JI.Screen => JI.Code, _ => JN.Code };
    }

    /// <summary>What this device allows once it joins, before the way that the person chose (JN3).</summary>
    public sealed class JoinNotice(Join next) : Sheet
    {
        public Join Next { get; } = next;
    }

    /// <summary>CR: this device makes a group.</summary>
    public sealed class Create : Sheet
    {
        public override ScreenOpen Opens => new() { Screen = CR.Screen };
    }

    /// <summary>MV: the group moves here, or comes back here.</summary>
    public sealed class Move : Sheet
    {
        public override ScreenOpen Opens => new() { Screen = MV.Screen };
    }

    public sealed class Server(string link = "") : Sheet
    {
        public override ScreenOpen Opens => new() { Screen = SV.Screen, Link = link };
    }

    public sealed class Why : Sheet
    {
        public override ScreenOpen Opens => new() { Screen = WH.Screen };
    }

    public sealed class Copies : Sheet
    {
        public override ScreenOpen Opens => new() { Screen = Cbb.Screens.GC.Screen };
    }

    public sealed class Settings : Sheet;

    /// <summary>The report of what broke in the engine, before it goes (docs/core-api.md, "Bug reports").</summary>
    public sealed class Bug(EngineBugResult offer) : Sheet
    {
        public EngineBugResult Offer { get; } = offer;
    }

    /// <summary>A question with one yes, and maybe a line to type.</summary>
    public sealed class Question(string id, string title, string yes, Action<string> does) : Sheet
    {
        /// <summary>The name of the button that says yes.</summary>
        public string Id { get; } = id;

        public string Title { get; } = title;

        public string Text { get; init; } = "";

        public string Yes { get; } = yes;

        /// <summary>The name of the other button; empty for a message with one button.</summary>
        public string No { get; init; } = T("Cancel");

        /// <summary>Runs when the person said no.</summary>
        public Action Declined { get; init; } = () => { };

        /// <summary>What it does takes something away.</summary>
        public bool Danger { get; init; }

        public Line? Field { get; init; }

        public void Do(string typed) => does(typed);
    }

    /// <summary>What the person types for a question.</summary>
    /// <param name="Label">Names the field.</param>
    /// <param name="First">What stands in it.</param>
    /// <param name="Secret">It shows as dots.</param>
    /// <param name="Fits">Whether the person may say yes to it.</param>
    public sealed record Line(string Label, string First, bool Secret, Func<string, bool> Fits);
}

/// <summary>The recovery key of a group that is made or moves here. It is shown once, until the person is done with it.</summary>
public sealed class NewKey(ProcessState.Types.ShowRecovery key, bool moves)
{
    public IReadOnlyList<string> Lines { get; } = [.. key.Text];

    /// <summary>The rows of its QR code, of 1 and 0. The service gives the text of the code alone.</summary>
    public IReadOnlyList<string> Modules { get; } = key.Qr.Length > 0 ? Qr.Make(key.Qr) : [];

    /// <summary>The group moves here with it.</summary>
    public bool Moves { get; } = moves;

    /// <summary>It is on a YubiKey too.</summary>
    public bool OnCard { get; internal set; }
}
