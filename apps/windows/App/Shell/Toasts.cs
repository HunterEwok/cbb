// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using Microsoft.Windows.AppNotifications;
using Microsoft.Windows.AppNotifications.Builder;
using static Cbb.Texts.Words;

namespace Cbb.Shell;

/// <summary>The notifications of Windows: a command that this computer refused, which needs the person. There are no others.</summary>
internal static class Toasts
{
    private const string Group = "refused", Allow = "allow", Empty = "-";
    private static bool s_works;

    /// <summary>The person pressed one: what to allow, or null for the notification itself.</summary>
    public static event Action<string?>? Pressed;

    /// <summary>Before anything asks how the app was started.</summary>
    public static void Begin()
    {
        try
        {
            if (AppNotificationManager.IsSupported())
            {
                AppNotificationManager.Default.NotificationInvoked += (_, args) => Press(args);
                AppNotificationManager.Default.Register();
                s_works = true;
            }
        }
        catch (COMException e)
        {
            // Without them the window says the same.
            System.Diagnostics.Debug.WriteLine("no notifications: " + e);
        }
    }

    public static void Press(AppNotificationActivatedEventArgs args) => Pressed?.Invoke(args.Arguments.TryGetValue(Allow, out string? why) ? why : null);

    public static void Show(string id, string text, string? allow, Action<string> log)
    {
        if (!s_works)
        {
            log("no notification: Windows shows none of this app");
            return;
        }
        var toast = new AppNotificationBuilder().AddText("CBB").AddText(text).SetTag(Tag(id)).SetGroup(Group);
        if (allow is not null)
        {
            toast.AddButton(new AppNotificationButton(T("Allow")).AddArgument(Allow, allow.Length > 0 ? allow : Empty));
        }
        try
        {
            AppNotificationManager.Default.Show(toast.BuildNotification());
        }
        catch (COMException e)
        {
            log("the notification: " + e);
        }
    }

    public static void TakeBack(IEnumerable<string> ids, Action<string> log) => _ = Task.Run(async () =>
    {
        try
        {
            foreach (string id in s_works ? ids : [])
            {
                await AppNotificationManager.Default.RemoveByTagAndGroupAsync(Tag(id), Group);
            }
        }
        catch (COMException e)
        {
            log("taking notifications back: " + e);
        }
    });

    /// <summary>A tag has 64 characters at most.</summary>
    private static string Tag(string id) => Convert.ToHexStringLower(SHA256.HashData(Encoding.UTF8.GetBytes(id)))[..32];
}
