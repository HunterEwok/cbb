// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Look;
using Cbb.Model;
using Cbb.Ui;
using Microsoft.UI.Xaml;
using Windows.System;
using static Cbb.Texts.Words;
using static Cbb.Views.Parts;

namespace Cbb.Views;

/// <summary>The sheets over the window, one on another, each over a darker window.</summary>
internal static class Sheets
{
    public static IEnumerable<Node> Of(Ui ui) => ui.Model.Sheets.Select(s => new Box
    {
        Key = s, Ground = Paint.Smoke,
        Kids =
        [
            s switch
            {
                Sheet.Question q => Question(ui, q),
                Sheet.JoinNotice n => Notice(ui, n),
                Sheet.Bug b => Bug(ui, b),
                Sheet.Join j => JoiningSheet.Of(ui, j),
                Sheet.Create c => KeySheets.Create(ui, c),
                Sheet.Move m => KeySheets.Move(ui, m),
                Sheet.Settings p => SettingsSheet.Of(ui, p),
                Sheet.Why w => GroupSheets.Why(ui, w),
                Sheet.Server v => GroupSheets.Server(ui, v),
                Sheet.Copies c => GroupSheets.Copies(ui, c),
                _ => throw new InvalidOperationException(s.GetType().Name),
            },
        ],
    });

    /// <summary>A sheet: its title, what is in it, which scrolls where it is long, and its buttons.</summary>
    /// <param name="enter">What the Enter key does where no field or button takes it.</param>
    public static Box Frame(Ui ui, Sheet sheet, string id, string title, double width, Node body, IReadOnlyList<Node?> buttons, Action? enter = null) => new()
    {
        Dialog = true, Id = id, Name = title, Width = width, MaxHeight = Math.Max(320, ui.Height - 32), Margin = new(8),
        Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center,
        Ground = Paint.Plate, Line = Paint.Line, Stroke = Math.Max(1, Paint.Style.Stroke), Radius = Math.Min(Paint.Style.Card, 20), Padding = new(Large),
        Keys = chord =>
        {
            switch (chord.Key)
            {
                case VirtualKey.Escape:
                    ui.Model.Leave(sheet);
                    break;
                case VirtualKey.Enter when enter is not null:
                    enter();
                    break;
                default:
                    return false;
            }
            Tree.Touch();
            return true;
        },
        Kids =
        [
            new Column
            {
                Gap = Large,
                Kids =
                [
                    new Label(title) { Id = id + ".title", Size = 20, Bold = true, Heading = true },
                    new Scroll(body) { Grows = true },
                    buttons.Count == 0 ? null : new Row { Gap = Small, Kids = buttons },
                ],
            },
        ],
    };

    /// <summary>The button that leaves the sheet.</summary>
    public static Push Close(Ui ui, Sheet sheet, string id, string text, bool focus = false)
    {
        var push = Push.Of(id, text, () => ui.Model.Leave(sheet));
        (push.Enabled, push.Focus) = (ui.Model.MayLeave(sheet), focus);
        return push;
    }

    private static Node Question(Ui ui, Sheet.Question q)
    {
        var typed = ui.Of(q, () => new Held<string>(q.Field?.First ?? ""));
        bool fits = q.Field?.Fits(typed.Value) != false;
        void Yes()
        {
            if (q.Field?.Fits(typed.Value) != false)
            {
                string text = typed.Value;
                typed.Value = "";
                ui.Model.Answer(q, text);
            }
        }
        var yes = Push.Of(q.Id, q.Yes, Yes, q.Danger ? Cbb.Ui.Look.Danger : Cbb.Ui.Look.Accent);
        (yes.Enabled, yes.Focus) = (fits, q.Field is null && !q.Danger);
        return Frame(ui, q, "question", q.Title, 420, new Column
        {
            Gap = Medium,
            Kids =
            [
                q.Text.Length == 0 ? null : new Label(q.Text) { Id = "question.text", Color = Paint.Dim, Selects = true },
                q.Field is not { } line ? null : new Column
                {
                    Gap = 4,
                    Kids =
                    [
                        Dim(line.Label, 13),
                        new Field(typed.Value, text => typed.Value = text) { Id = "question.field", Name = line.Label, Secret = line.Secret, Focus = true, Enters = Yes },
                    ],
                },
            ],
        }, [Space, yes, q.No.Length == 0 ? null : Close(ui, q, "question.no", q.No, focus: q.Field is null && q.Danger)], enter: q.Danger ? null : Yes);
    }

    /// <summary>What a new device allows from the start, before it joins.</summary>
    private static Node Notice(Ui ui, Sheet.JoinNotice notice)
    {
        var hide = ui.Of(notice, () => new Held<bool>(false));
        void Go() => ui.Model.Enter(notice, hide.Value);
        var go = Push.Of("join-notice.go", T("Continue"), Go, Cbb.Ui.Look.Accent);
        go.Focus = true;
        return Frame(ui, notice, "join-notice", T("Before you join"), 420, new Column
        {
            Gap = Medium,
            Kids =
            [
                Dim(T("All devices in your group are yours, so this one allows everything from the start: your other devices can paste here and press Enter, and run quick actions such as restart and shut down. Sync over the internet is on too. You can turn any of this off in Settings.")),
                new Check(T("Don't show again"), hide.Value, on => hide.Value = on) { Id = "join-notice.hide" },
            ],
        }, [Space, go, Close(ui, notice, "join-notice.close", T("Cancel"))], Go);
    }

    /// <summary>The report of what broke in the engine, before it goes.</summary>
    private static Node Bug(Ui ui, Sheet.Bug bug)
    {
        var always = ui.Of(bug, () => new Held<bool>(false), "always");
        var details = ui.Of(bug, () => new Held<bool>(false), "details");
        var offer = bug.Offer;
        void Allow() => _ = ui.Model.AnswerBug(allow: true, always.Value);
        var allow = Push.Of("bug.allow", T("Allow"), Allow, Cbb.Ui.Look.Accent);
        allow.Focus = true;
        return Frame(ui, bug, "bug", T("Oops, something broke"), 460, new Column
        {
            Gap = Medium,
            Kids =
            [
                Dim(T("Sorry! Allow us to send a short report so that we can fix it? It holds only what broke, the versions of CBB and the system, the device's model and CBB's own records. Your texts, files, keys, device names and addresses are not in it. The report is anonymous.")),
                offer.FixedIn.Length == 0 ? null : new Label(T("Version %@ fixes this: update CBB.", offer.FixedIn)),
                !offer.OfferAlways ? null : new Check(T("Always allow"), always.Value, on => always.Value = on) { Id = "bug.always" },
                At(Cards.Link("bug.details", T("Technical details"), () => details.Value = !details.Value), HorizontalAlignment.Left),
                !details.Value ? null : new Label(offer.Report) { Id = "bug.report", Mono = true, Size = 12, Selects = true },
            ],
        }, [Space, allow, Close(ui, bug, "bug.close", T("Cancel"))], Allow);
    }
}
