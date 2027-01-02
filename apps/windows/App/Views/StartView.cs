// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Imaging;
using static Cbb.Texts.Words;
using static Cbb.Views.Parts;

namespace Cbb.Views;

/// <summary>The window of a device in no group: make one, join one, or bring a lost one back with its recovery key.</summary>
internal static class StartView
{
    public static Node Of(Ui ui)
    {
        var model = ui.Model;
        string? over = model.State!.Why.Select(w => w.Code).FirstOrDefault(c => c is "removed" or "group_closed") switch
        {
            "removed" => T("This device was removed from the group. It can join a group again."),
            "group_closed" => T("The group was closed. This device can join a group again."),
            _ => null,
        };
        Push Wide(string id, string text, Action does, Cbb.Ui.Look look = Cbb.Ui.Look.Normal)
        {
            var push = Push.Of(id, text, does, look);
            (push.Across, push.Enabled, push.Padding) = (HorizontalAlignment.Stretch, !model.Busy, new(14, 9, 14, 10));
            return push;
        }
        return new Scroll(new Column
        {
            Gap = Large, MaxWidth = 420, Across = HorizontalAlignment.Center, Down = VerticalAlignment.Center, Margin = new(0, Large, 0, Large),
            Kids =
            [
                new Foreign(() => new Image { Source = new BitmapImage(new Uri("ms-appx:///Assets/cbb.png")) })
                {
                    Width = 96, Height = 96, Across = HorizontalAlignment.Center, Silent = true,
                },
                new Label("Connect Beyond Borders") { Size = 26, Bold = true, Align = TextAlignment.Center, Heading = true },
                over is null ? null : Note("over", over),
                new Column
                {
                    Gap = Medium, Width = 260, Across = HorizontalAlignment.Center,
                    Kids =
                    [
                        Wide("start.create", T("Create a group"), model.CreateGroup, Cbb.Ui.Look.Accent),
                        Wide("start.join", T("Join a group"), () => model.Join(JN.Screen)),
                        Wide("start.invitation", T("Join with an invitation"), () => model.Join(JI.Screen)),
                    ],
                },
                At(Cards.Link("start.restore", T("Restore a group"), () => model.Open(new Sheet.Move())), HorizontalAlignment.Center),
                // Out of a group the message says here why a step failed.
                model.Message is { } message ? Note("message", message) : null,
            ],
        }) { Key = "start", Id = "start", Grows = true };
    }

    private static Label Note(string id, string text) => new(text) { Id = id, Key = id, Color = Paint.Dim, Align = TextAlignment.Center, Selects = true, Live = true };
}
