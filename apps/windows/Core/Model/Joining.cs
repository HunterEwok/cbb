// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Text;
using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Screens;
using static Cbb.Texts.Words;

namespace Cbb.Model;

/// <summary>A group is made, joined, moved here, left (docs/scenario.md, CR, AD, IN, JN, JI, MV, LV).</summary>
public sealed partial class AppModel
{
    // MARK: A device joins

    /// <summary>Opens the screen of a device that joins; on a new one after the notice of what it allows, unless the person hid it.</summary>
    public void Join(string screen, string? code = null, string request = "")
    {
        var join = new Sheet.Join(screen, _system.HasCamera) { Code = code, Request = request };
        Open(screen is JN.Screen or JI.Screen && !Settings.SkipsJoinNotice ? new Sheet.JoinNotice(join) : join);
    }

    /// <summary>The person read the notice.</summary>
    public void Enter(Sheet.JoinNotice notice, bool hide)
    {
        if (hide)
        {
            Settings.SkipsJoinNotice = true;
        }
        Open(notice.Next);
    }

    private void JoiningChanged(Screen screen)
    {
        switch (screen.Joining?.Step)
        {
            case JoiningScreen.Types.Step.Done:
                _ = Joined(screen);
                break;
            case JoiningScreen.Types.Step.Closed:
                CloseWhere(s => s is Sheet.Join j && j.Screen == screen.Name);
                break;
            default:
                break;
        }
    }

    private async Task Joined(Screen screen)
    {
        CloseWhere(s => s is Sheet.Join j && j.Screen == screen.Name);
        await Refresh();
        Message = (screen.Name, screen.Joining.Name) switch
        {
            (AD.Screen, { Length: > 0 } name) => T("%@ joined the group.", name),
            (AD.Screen or IN.Screen, _) => T("The device joined the group; it appears in the list once it connects."),
            _ => T("Joined the group."),
        };
        Show();
        if (screen.Name is not (AD.Screen or IN.Screen))
        {
            await CameIn();
        }
    }

    /// <summary>The service turns everything on for a device that came into a group (docs/api.md, "The engine on the bus").</summary>
    private async Task CameIn()
    {
        AllowEnter(new PasteConsent(Enter: true));
        // The administrator allowed it all for the invitation: nobody is asked twice.
        var what = _allowedAll ? Allowance.Internet : Allowance.Joined;
        _allowedAll = false;
        await AllowedThen(what);
    }

    // MARK: What the administrator allows

    /// <summary>The administrator allowed all that this device needs in the group it joins.</summary>
    private bool _allowedAll;

    /// <summary>Sends the engine a request of a screen, with what it needs of the system beside the service.</summary>
    private async Task<Response> Ask(Request request)
    {
        if (request switch
        {
            { ProcessOpen.Join: { Consent: true, HasInvite: true } join } => Allowance.Invitation(join.Invite),
            { AwayServer.Link: { Length: > 0 } link } => Allowance.Server(link),
            _ => null,
        } is { } first)
        {
            await AllowedFirst(first);
        }
        var answer = await _engine.Call(request);
        if (request is { AwayServer: not null } or { AwaySet.On: true })
        {
            _post(() => _ = AllowedThen(Allowance.Internet));
        }
        return answer;
    }

    /// <summary>Has the system allow what the engine needs before it begins.</summary>
    private async Task AllowedFirst(Allowance what)
    {
        bool asked;
        try
        {
            asked = await _system.Allow(what);
        }
        catch (Exception e) when (e is not CancelledByPerson)
        {
            // The screen says that nothing changed, and this why.
            Message = Tell.Error(e);
            Show();
            throw new CancelledByPerson();
        }
        if (what.What == Allowance.Invitation("").What)
        {
            _allowedAll = asked;
        }
    }

    /// <summary>The same after it, where a refusal leaves sync over the internet off: the person hears it, and how to allow it later.</summary>
    private async Task AllowedThen(Allowance what)
    {
        try
        {
            await _system.Allow(what);
        }
        catch (Exception e)
        {
            var (text, why) = Told.Of(e);
            string cause = e is CancelledByPerson ? "the administrator did not allow it" : text + "\n" + why;
            Message = Tell.Error(new SaidError(
                T("Sync over the internet does not work on this computer until its administrator allows it.") + " " + T("To be asked again, turn Internet off and on."), cause));
            Show();
        }
    }

    /// <summary>An invitation's file is one short line: a big file is none.</summary>
    public static async Task<string> ReadInvitation(string file)
    {
        byte[] bytes = new byte[4097];
        int n;
        try
        {
            await using var from = File.OpenRead(file);
            n = await from.ReadAtLeastAsync(bytes, bytes.Length, throwOnEndOfStream: false);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            throw new EngineError("join/file", Error.Types.Kind.Failed, "The file did not read.", e.ToString());
        }
        try
        {
            return n <= 4096 ? new UTF8Encoding(false, throwOnInvalidBytes: true).GetString(bytes, 0, n).Trim() : throw new DecoderFallbackException();
        }
        catch (DecoderFallbackException)
        {
            throw new EngineError("join/not_invite", Error.Types.Kind.Refused, "This file is no invitation.");
        }
    }

    // MARK: Links

    /// <summary>The screen that takes the code of a link: that of a new device AD, of a main device JN, an invitation JI; null for another link.</summary>
    public static string? ScreenOf(string link)
    {
        bool Begins(string with) => link.StartsWith(with, StringComparison.OrdinalIgnoreCase);
        return Begins("cbb://joiner?") || Begins("cbb://watch?") ? AD.Screen : Begins("cbb://pair?") ? JN.Screen : Begins("cbb://join#") ? JI.Screen : null;
    }

    private string? _link;

    /// <summary>A cbb:// link that the system opened in the app (docs/apps.md, "Links").</summary>
    public async Task OpenLink(string link)
    {
        link = link.Trim();
        WindowAsked?.Invoke();
        if (State is null)
        {
            // It waits for what the engine says of the group.
            _link = link;
            return;
        }
        await Task.Yield();
        string? screen = ScreenOf(link);
        if (link.StartsWith("cbb://server?", StringComparison.OrdinalIgnoreCase))
        {
            if (InGroup)
            {
                Open(new Sheet.Server(link));
            }
            else
            {
                Message = T("This is the link of a server. Open it on your group's main device.");
            }
        }
        else if (screen is null)
        {
            // Without what it holds, which may be a secret.
            Log.Write("a link that this app does not open: " + link.Split('?', '#')[0]);
        }
        else if (screen == AD.Screen && !IsAdmin)
        {
            Message = T("Add the device on the group's main device.");
        }
        else if (screen != AD.Screen && InGroup)
        {
            Message = T("This device is in a group already. Leave it first to join another.");
        }
        else
        {
            Join(screen, link);
        }
        Show();
    }

    private void OpenWaitingLink()
    {
        if (_link is { } link)
        {
            _link = null;
            _ = OpenLink(link);
        }
    }

    // MARK: A group is made (CR)

    public void CreateGroup() => Open(new Sheet.Create());

    /// <summary>A YubiKey takes the key: the sheet stays, to be printed too.</summary>
    private bool _seals;

    private void CreateChanged(Screen screen)
    {
        if (screen.Create is not { } create)
        {
            return;
        }
        if (create.Key is { } key)
        {
            NewKey = new NewKey(key, moves: false);
        }
        switch (create.Step)
        {
            case CreateScreen.Types.Step.Done when !_seals:
                Created();
                break;
            case CreateScreen.Types.Step.Over:
                _ = Ended(ProblemOf(screen));
                break;
            default:
                break;
        }
    }

    private void Created()
    {
        HighlightsAdd = true;
        _ = Ended(T("The group is made: this device is its main device. Add a device with the + button."));
    }

    /// <summary>The sheet goes, and with it the recovery key; the text says how it ended.</summary>
    private async Task Ended(string? text)
    {
        CloseWhere(s => s is Sheet.Create);
        Message = text;
        await Refresh();
    }

    // MARK: The new recovery key, of CR and of MV

    private (string Screen, string Saved, string Skip, string Card) KeyNames =>
        NewKey?.Moves == true ? (MV.Screen, MV.NewKeySaved, MV.NewKeySkip, MV.NewKeyCard) : (CR.Screen, CR.KeySaved, CR.KeySkip, CR.KeyCard);

    private bool KeyDone => NewKey?.Moves == true ? Screen(MV.Screen)?.Move?.Step == MoveScreen.Types.Step.Done
        : Screen(CR.Screen)?.Create?.Step == CreateScreen.Types.Step.Done;

    /// <summary>
    /// The person is done with the new key, kept or not: the group is made, or
    /// moves here, unless a YubiKey that took the key did it already. After an
    /// error the key stays, since the answer can be given again.
    /// </summary>
    public async Task KeepKey(bool kept)
    {
        if (Busy || NewKey is not { } key)
        {
            return;
        }
        if (!KeyDone)
        {
            (Busy, Message) = (true, null);
            Show();
            var n = KeyNames;
            await Press(n.Screen, kept ? n.Saved : n.Skip);
            Busy = false;
        }
        else if (key.Moves)
        {
            await MoveEnded();
        }
        else
        {
            Created();
        }
        Show();
    }

    /// <summary>Writes the new key to a YubiKey, which makes or moves the group.</summary>
    public async Task SealKey(string pin)
    {
        if (Busy || NewKey is not { } key)
        {
            return;
        }
        (Busy, _seals, Message) = (true, true, null);
        Show();
        var n = KeyNames;
        await Press(n.Screen, n.Card, p => p.Card = new ProcessAnswer.Types.Card { Pin = pin });
        if (KeyDone)
        {
            key.OnCard = true;
            Message = T("The recovery key is on the YubiKey. The YubiKey and the sheet hold the same key: keep both, in different places.");
        }
        (Busy, _seals) = (false, false);
        Show();
    }

    // MARK: The group moves here (MV)

    private void MoveChanged(Screen screen)
    {
        if (screen.Move is not { } move)
        {
            return;
        }
        if (move.Key is { } key)
        {
            NewKey = new NewKey(key, moves: true);
        }
        switch (move.Step)
        {
            case MoveScreen.Types.Step.NewKey:
                break;
            case MoveScreen.Types.Step.Done:
                // Written to a YubiKey, the person may print the sheet yet.
                if (!_seals)
                {
                    _ = MoveEnded();
                }
                break;
            default:
                NewKey = null;
                break;
        }
    }

    private async Task MoveEnded()
    {
        bool restored = Screen(MV.Screen)?.Move?.Restores == true;
        CloseWhere(s => s is Sheet.Move);
        await Refresh();
        Message = restored
            ? T("The group is restored: this device is its main device. Check the list of devices. Keep the recovery key you used until another phone or computer of the group has the new copy, then destroy it.")
            : T("This device is the group's main device now. Check the list of devices. Keep the recovery key you used until another phone or computer of the group has the new copy, then destroy it.");
        Show();
        if (restored)
        {
            await CameIn();
        }
    }

    // MARK: This device leaves (LV)

    /// <summary>Asks before this device leaves its group, or closes it as its main one.</summary>
    public async Task AskLeave()
    {
        if (Busy)
        {
            return;
        }
        await OpenScreen(new ScreenOpen { Screen = LV.Screen });
        AskLeaveNow();
    }

    private void AskLeaveNow()
    {
        if (Screen(LV.Screen) is not { Leave: { } leave } screen || screen.Buttons.FirstOrDefault(b => b.Can) is not { } button)
        {
            return;
        }
        string names = List(leave.Others);
        var (title, yes, text) = leave.Step switch
        {
            LeaveScreen.Types.Step.Close => (T("Close the group?"), T("Close the group"),
                T("This is the group's main device, so the group ends for every device: %@. Devices that are on erase it now, those that are off when they next reach this device. Nothing undoes this. This device stays in the closed group until you leave it.", names)),
            LeaveScreen.Types.Step.Behind => (T("Leave the group without closing it?"), T("Leave without closing"), Behind(leave, names)),
            _ when leave.Closed => (T("Leave the group?"), T("Leave the group"),
                T("The group is closed. Devices that were off learn it only from this device: once it leaves, they do not. The keys and the group's data on this device are deleted; the settings stay.")),
            _ => (T("Leave the group?"), T("Leave"),
                T("This device's keys and the group's files here are deleted, and remote paste and the quick actions are turned off; the rest of the settings stay. It can then join this group or another one. The group lists it until an admin removes it.")),
        };
        Ask(new Sheet.Question(button.Name, title, yes, typed => _ = LeaveNow(button.Name)) { Text = text, Danger = true });
    }

    /// <summary>What leaving without closing means. The recovery key comes first, unless nobody kept one.</summary>
    private static string Behind(LeaveScreen leave, string names) => string.Join("\n\n", ((string?[])[
        T("The key that closes the group is gone from this device for good, so the group cannot be closed."),
        leave.Recovery ? T("If you have the group's recovery key, use it first: with it, another device of the group becomes the main one, and the group goes on.") : null,
        T("If this device leaves now, the others do not hear of it. They keep the group, without a main device, until you leave it on each of them: %@.", names),
    ]).OfType<string>());

    /// <summary>What follows once the engine did it.</summary>
    private Task _leaving = Task.CompletedTask;

    private async Task LeaveNow(string button)
    {
        Busy = true;
        Show();
        await Press(LV.Screen, button);
        await _leaving;
        Busy = false;
        Show();
        if (Screen(LV.Screen) is not { } screen)
        {
            return;
        }
        if (ProblemOf(screen) is { } problem)
        {
            Ask(new Sheet.Question("LV.failed", screen.Leave?.Step == LeaveScreen.Types.Step.Close ? T("The group is not closed yet") : T("This device did not leave the group"), T("OK"), _ => { })
            {
                Text = problem, No = "",
            });
        }
        else
        {
            AskLeaveNow();
        }
    }

    private void LeaveChanged(Screen screen)
    {
        string? text = screen.Leave?.Step switch
        {
            LeaveScreen.Types.Step.Left => T("Left the group. This device can join a group again."),
            LeaveScreen.Types.Step.Closed => T("The group is closed. Keep this device on until the others have all been on, then leave the group."),
            _ => null,
        };
        if (text is not null)
        {
            _leaving = Left(text);
            return;
        }
        Covering = screen.Waits() switch
        {
            Api.V1.Screen.Types.Wait.Types.What.Leaves => T("Leaving the group…"),
            Api.V1.Screen.Types.Wait.Types.What.Closes => T("Closing the group…"),
            Api.V1.Screen.Types.Wait.Types.What.Unspecified => null,
            _ => Covering,
        };
    }

    private async Task Left(string text)
    {
        await Refresh();
        // The settings close: the window says what happened.
        CloseWhere(s => s is Sheet.Settings or Sheet.Why);
        (Message, Covering) = (text, null);
        await _logic.Close(LV.Screen);
        Show();
    }
}
