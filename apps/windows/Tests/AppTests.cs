// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Cbb.Views;
using Microsoft.UI.Xaml.Controls;
using Windows.System;

namespace Cbb.Tests;

/// <summary>
/// The whole app, from the button to the engine: the real window, the real
/// logic of the screens and the engine's own library, with the made-up groups
/// that it has for this (docs/scenario.md names the steps).
/// </summary>
[TestClass]
public sealed class AppTests
{
    private const string Key = "ABCD EFGH IJKL MNOP\nQRST UVWX YZ23 4567\nABCD EFGH IJKL MNOP\nQRST UVWX YZ23 4567";

    /// <summary>The engine with a group of its own making: no_group, member, admin, root or root_key_lost.</summary>
    private static Task With(string scenario, Func<Shown, Task> walk, AppSettings? settings = null) => Desk.Run(async () =>
    {
        await using var engine = new InsideEngine(() => new EngineConfig
        {
            Name = "Desk", Os = "windows", Version = "0.7.0", Fake = new EngineConfig.Types.Fake { Scenario = scenario, StepMs = 30 },
            Host = { InsideEngine.Host },
        }, new FakeHost());
        using var screens = new ScreenLibrary();
        using var app = new Shown(engine, screens, settings);
        app.Model.Tell.Details = false;
        app.Model.Start();
        await app.Until(() => app.Model.State is not null, "the state");
        if (scenario != "no_group")
        {
            await app.Until(() => app.Model.Screen(HM.Screen) is not null && app.Model.Screen(DC.Screen) is not null, "the screens of a group");
        }
        await walk(app);
        // Nothing broke unseen.
        Assert.IsEmpty(app.Logged.Where(l => l.Contains("bug", StringComparison.OrdinalIgnoreCase)).ToList());
    });

    private static async Task Chosen(Shown app, string device)
    {
        string id = app.Model.Devices.First(d => d.Shown() == device).Key();
        app.Model.Select(id);
        await app.Until(() => app.Model.Screen(DC.Screen)?.Device?.Device?.Key() == id, "the card of " + device);
    }

    // MARK: A group is made, and a device added

    [TestMethod]
    public Task AGroupIsMadeAndADeviceAdded() => With("no_group", async app =>
    {
        int asked = 0;
        app.Model.WindowAsked += () => asked++;
        Assert.IsFalse(app.Has("add"));
        await app.Go("start.create");
        await app.Until("CR.key");
        Assert.AreEqual(Key.ReplaceLineEndings(" "), app.Text("CR.key"));
        // The key does not go without the person's word.
        Assert.IsFalse(app.Model.MayLeave(app.Model.Sheets[0]));
        await app.Go("CR.print");
        Assert.Contains("print", app.System.Asked);
        await app.Go("CR.skip");
        await app.Yes("question.no");
        await app.Go("CR.done");
        await app.Yes("kept");
        await app.Says("The group is made");
        await app.IsRoot();
        Assert.IsTrue(app.Model.HighlightsAdd);
        Assert.IsNull(app.Model.NewKey);

        await app.Go("add");
        Assert.IsFalse(app.Model.HighlightsAdd);
        await app.Go(AD.Add);
        await app.Says("Pixel joined the group.");
        Assert.IsEmpty(app.Model.Sheets);
        await app.Until(() => app.With("tile").Count == 2, "the tile of the new device");
    });

    [TestMethod]
    public Task AGroupIsMadeWithoutKeepingTheKey() => With("no_group", async app =>
    {
        await app.Go("start.create");
        await app.Go("CR.yubikey");
        await app.Until("question");
        Assert.IsFalse(Shown.Can(app.The("pin")));
        await app.Type("question.field", "123456");
        await app.Go("pin");
        // A YubiKey took it: the sheet stays, to be printed too.
        await app.Until(() => app.Model.NewKey?.OnCard == true, "the key on the card");
        Assert.IsFalse(app.Has("CR.skip"));
        StringAssert.Contains(app.Text("CR.message"), "YubiKey");
        await app.Go("CR.done");
        await app.Says("The group is made");
    });

    /// <summary>An admin gives the new device's code, and the person at the main device answers.</summary>
    [TestMethod]
    public Task AnAdminAddsADeviceByItsDigits() => With("admin", async app =>
    {
        await app.Go("add");
        await app.Until("AD.main");
        Assert.IsFalse(Shown.Can(app.The(AD.Code)));
        await app.Type("AD.field", "1111 1111");
        await app.Go(AD.Code);
        await app.Until("AD.problem");
        await app.Until("AD.field");
        await app.Type("AD.field", "12345678");
        await app.Go(AD.Code);
        await app.Says("Pixel joined the group.");
    });

    [TestMethod]
    public Task AnInvitationBringsADevice() => With("root", async app =>
    {
        app.Model.Join(IN.Screen);
        await app.Go(IN.Accept);
        await app.Says("The device joined the group;");
        Assert.IsEmpty(app.System.Consents);
        Assert.IsEmpty(app.System.Allows);
    });

    // MARK: This device joins

    [TestMethod]
    public Task ThisDeviceJoinsByItsOwnCode() => With("no_group", async app =>
    {
        await app.Go("start.join");
        await app.Until("join-notice");
        await app.Go("join-notice.close");
        Assert.IsEmpty(app.Model.Sheets);
        await app.Go("start.join");
        await app.Go("join-notice.hide");
        await app.Go("join-notice.go");
        Assert.IsTrue(app.Settings.SkipsJoinNotice);
        await app.Says("Joined the group.");
        await app.Until(() => app.Model.InGroup, "the group");
        Assert.IsFalse(app.Model.IsAdmin);
        Assert.IsFalse(app.Has("add"));
        Assert.AreEqual(new PasteConsent(Enter: true), app.System.Consents.Single());
        await app.Until(() => app.System.Allows.Count > 0, "the administrator's part");
        Assert.AreEqual(Allowance.Joined, app.System.Allows.Single());
    });

    [TestMethod]
    public Task ThisDeviceJoinsByAnInvitation() => With("no_group", async app =>
    {
        app.Settings.SkipsJoinNotice = true;
        string file = Path.GetTempFileName();
        try
        {
            await app.Go("start.invitation");
            app.System.Invitation = file + ".none";
            await app.Go("JI.file");
            await app.Until("JI.problem");
            await File.WriteAllTextAsync(file, "cbb://join#fake\n");
            app.System.Invitation = file;
            await app.Go("JI.file");
            app.System.Breaks = new IOException("the folder is read-only");
            await app.Go(JI.Join);
            await app.Says("Enter and line breaks stay off");
            Assert.Contains(l => l.Contains("the folder is read-only", StringComparison.Ordinal), app.Logged);
            Assert.IsTrue(app.Model.InGroup);
            Assert.AreEqual(new PasteConsent(Enter: true), app.System.Consents.Single());
            // The server came first, and with it all the rest.
            await app.Until(() => app.System.Allows.Count == 2, "the administrator's part");
            CollectionAssert.AreEqual((Allowance[])[Allowance.Invitation("cbb://join#fake"), Allowance.Internet], app.System.Allows);
        }
        finally
        {
            File.Delete(file);
        }
    });

    [TestMethod]
    public Task TheAdministratorDoesNotAllowTheJoining() => With("no_group", async app =>
    {
        app.Settings.SkipsJoinNotice = true;
        app.System.Refuses = new CancelledByPerson();
        await app.Model.OpenLink("cbb://join#fake");
        await app.Go(JI.Join);
        // Nobody reached the server: the screen says so, and the way on is there.
        await app.Until("JI.problem");
        Assert.IsFalse(app.Model.InGroup);
        app.System.Refuses = null;
        await app.Go(JI.Again);
        await app.Until(() => app.Model.InGroup, "the group");
    });

    [TestMethod]
    public Task TheAdministratorDoesNotAllowTheInternet() => With("no_group", async app =>
    {
        app.Settings.SkipsJoinNotice = true;
        app.System.Refuses = new CancelledByPerson();
        await app.Go("start.join");
        await app.Says("turn Internet off and on");
        Assert.IsTrue(app.Model.InGroup);
        Assert.Contains(l => l.Contains("did not allow it", StringComparison.Ordinal), app.Logged);
        app.System.Refuses = new SaidError("no firewall", "cbb exited with 1");
        app.System.Allows.Clear();
        app.Logged.Clear();
        await app.Go(HM.InternetOn);
        await app.Yes(HM.Agree);
        await app.Until(() => app.Logged.Any(l => l.Contains("no firewall", StringComparison.Ordinal)), "the cause");
        await app.Says("does not work on this computer until its administrator allows it");
        Assert.AreEqual(Allowance.Internet, app.System.Allows.Single());
    });

    // MARK: Links

    [TestMethod]
    public Task LinksWithoutAGroup() => With("no_group", async app =>
    {
        app.Settings.SkipsJoinNotice = true;
        int asked = 0;
        app.Model.WindowAsked += () => asked++;
        await app.Model.OpenLink("cbb://server?x");
        await app.Says("This is the link of a server.");
        await app.Model.OpenLink("cbb://joiner?x");
        await app.Says("Add the device on the group's main device.");
        await app.Model.OpenLink("cbb://other?secret");
        Assert.Contains(l => l.Contains("cbb://other", StringComparison.Ordinal), app.Logged);
        Assert.DoesNotContain(l => l.Contains("secret", StringComparison.Ordinal), app.Logged);
        await app.Model.OpenLink(" cbb://join#fake ");
        await app.Go(JI.Join);
        await app.Says("Joined the group.");
        Assert.AreEqual(4, asked);
        await app.Model.OpenLink("cbb://pair?x");
        await app.Says("This device is in a group already.");
    });

    [TestMethod]
    public Task LinksInAGroup() => With("root", async app =>
    {
        await app.Model.OpenLink("cbb://joiner?x");
        await app.Go(AD.Refuse);
        await app.Until(() => app.Has(AD.Again) || app.Model.Sheets.Count == 0, "the end of it");
        if (app.Model.Sheets.Count > 0)
        {
            await app.Go("joining.close");
        }
        await app.Model.OpenLink("cbb://server?x");
        await app.Until("server");
        await app.Go("server.done");
        Assert.IsEmpty(app.Model.Sheets);
    });

    // MARK: The devices

    [TestMethod]
    public Task ADeviceIsMutedRenamedAndRemoved() => With("root", async app =>
    {
        Assert.AreEqual("2 of 3 online", app.Text("online"));
        await Chosen(app, "Mac");
        Assert.AreEqual("Mac", app.Text("panel.name"));
        await app.Choose(app.The(DC.Mute), "For an hour");
        await app.Until(() => !app.Model.Screen(DC.Screen)!.Has("x"), "the answer");
        await app.Go(DC.Rename);
        await app.Until("question");
        await app.Type("question.field", " ");
        Assert.IsFalse(Shown.Can(app.The(DC.Rename)));
        await app.Type("question.field", "Studio");
        await app.Yes(DC.Rename);
        await app.Until(() => app.Text("panel.name") == "Studio", "the new name");

        await Ask(app, DC.TakeAdmin);
        await app.Until(DC.MakeAdmin);
        await Ask(app, DC.MakeAdmin);
        await app.Until(DC.TakeAdmin);
        await Ask(app, DC.Remove);
        await app.Until(() => app.Model.Devices.Count == 2, "the device gone");
        // Its card goes with it: this device's is there.
        Assert.AreEqual(app.Model.This!.Key(), app.Model.Selected);
    });

    /// <summary>A button of the card, and the yes to its question.</summary>
    private static async Task Ask(Shown app, string button)
    {
        await app.Go(button);
        await app.Yes(button);
    }

    [TestMethod]
    public Task ADeviceOffTheGroupAndAMember() => With("member", async app =>
    {
        // A member changes nothing of another device.
        await Chosen(app, "Mac");
        Assert.IsFalse(app.Has(DC.Rename) || app.Has(DC.Remove) || app.Has("add"));
        Assert.IsFalse(MainKeys(app, VirtualKey.N));
        await Chosen(app, "Office PC");
        Assert.AreEqual("offline", app.Text("panel.online"));
        Assert.IsFalse(app.Has(DC.SendFiles) && Shown.Can(app.The(DC.SendFiles)));
        await app.Press("more");
        Assert.IsFalse(app.Has("device-id"));
        await app.Press("more");
        await app.Press("device-id");
        Assert.AreEqual(app.Model.Selected, app.System.Copied);
        StringAssert.Contains(app.Text("device-id"), "Copied");
        await app.Until(() => !app.Text("device-id").Contains("Copied", StringComparison.Ordinal), "the ID again");
    });

    private static bool MainKeys(Shown app, VirtualKey key) => MainView.Pressed(app.Stage.Ui, new Chord(key, Ctrl: true));

    // MARK: The switches and the files

    [TestMethod]
    public Task TheSwitchesOfHome() => With("member", async app =>
    {
        await app.Go(HM.Off);
        await app.Until(() => app.Has(HM.On) && Shown.Can(app.The(HM.On)), "sync off");
        Assert.AreEqual(Connection.Off, Connections.Of(app.Model.Screen(HM.Screen)));
        await app.Go("why");
        await app.Until(() => app.Has("why-sheet") && app.Model.Screen(WH.Screen) is not null, "the reasons");
        await app.Go("why.done");
        await app.Go(HM.On);
        await app.Until(HM.Off);
        // The internet asks once.
        await app.Go(HM.InternetOn);
        await app.Yes("question.no");
        Assert.IsFalse(app.Settings.AgreedInternet);
        await app.Go(HM.InternetOn);
        await app.Yes(HM.Agree);
        await app.Until(HM.InternetOff);
        Assert.IsTrue(app.Settings.AgreedInternet);
        await app.Until(() => app.System.Allows.Count > 0, "the administrator's part");
        Assert.AreEqual(Allowance.Internet, app.System.Allows.Single());
        await app.Go(HM.InternetOff);
        await app.Go(HM.InternetOn);
        await app.Until(HM.InternetOff);
        Assert.IsEmpty(app.Model.Sheets);
    });

    [TestMethod]
    public Task FilesGoToADevice() => With("member", async app =>
    {
        string file = Path.Combine(app.System.Incoming, "notes.txt");
        await File.WriteAllTextAsync(file, "notes");
        await Chosen(app, "Mac");
        await app.Until(DC.SendFiles);
        await app.Choose(app.The(DC.SendFiles), "Files");
        Assert.Contains("files", app.System.Asked);
        app.System.Files = [file];
        await app.Choose(app.The(DC.SendFiles), "Folder");
        await app.Until("FL8");
        await app.Until(() => !app.Has("FL8"), "the end of it");
        // Dropped on its tile.
        app.NodeOf(app.Named("tile", "Mac")).TakesFiles!([file]);
        await app.Until("FL8");
        Assert.IsNull(app.NodeOf(app.Named("tile", "Desk")).TakesFiles);
        Assert.IsNull(app.NodeOf(app.Named("tile", "Office PC")).TakesFiles);
        await app.Model.Send([file + ".none"], app.Model.Selected!);
        await app.Says("The files could not be read.");
    });

    // MARK: The settings

    [TestMethod]
    public Task TheSettingsOfTheGroup() => With("root", async app =>
    {
        await app.Go("settings");
        await app.Go("advanced");
        await app.Until("ttl");
        await app.Pick("ttl", "15 min");
        await app.Says("Saved. Every device of the group follows it.");
        await app.Until(() => app.Model.State!.Group.CopyTtlMs == 900_000, "the new lifetime");
        await app.Press("settings.message.close");
        Assert.IsNull(app.Model.Message);
        await app.Pick("secret-ttl", "30 s");
        await app.Until(() => app.Model.State!.Group.SecretTtlMs == 30_000, "the new lifetime");
        await app.Go("attestation");
        await app.Until(() => !app.Model.Busy, "the answer");
        await app.Go("admins-alone");
        await app.Until(() => app.Model.State!.Group.AdminsAlone, "the admins");
        await app.Until(() => Shown.Can(app.The("max-copy")), "the sizes");
        await app.Pick("max-copy", "500\u00a0MB");
        await app.Until(() => ((ComboBox)app.The("max-copy")).SelectedItem as string == "500\u00a0MB", "the size");
        await app.Pick("max-copy-away", "25\u00a0MB");
        await app.Go(Cbb.Screens.GC.Screen);
        await app.Until("copies");
        await app.Go("copies.done");
        await app.Go(SV.Screen);
        await app.Until("SV.server");
        Assert.AreEqual("cbb.tools", app.Text("SV.server"));
        await app.Go("server.done");
        Assert.IsFalse(app.Has("move.open"));
        await app.Go("settingsDone");
        Assert.IsEmpty(app.Model.Sheets);
    });

    [TestMethod]
    public Task TheSettingsOfThisComputer() => With("no_group", async app =>
    {
        await app.Go("settings");
        Assert.IsFalse(app.Has("advanced") || app.Has("leave"));
        await app.Press("appearance.dark");
        Assert.IsTrue(Skin.Now.Palette.Dark);
        await app.Press("appearance.light");
        Assert.IsFalse(Skin.Now.Palette.Dark);
        foreach (var theme in Cbb.Look.Tokens.Themes)
        {
            await app.Press("theme." + theme.Name);
            Assert.AreEqual(theme.Name, app.Settings.Theme);
        }
        await app.Pick("language", "\u0420\u0443\u0441\u0441\u043a\u0438\u0439");
        Assert.AreEqual("ru", app.Settings.Language);
        await app.Press("sign-in");
        Assert.Contains("sign-in False", app.System.Asked);
        app.Settings.Language = "en";
        app.System.Breaks = new UnauthorizedAccessException("the registry");
        await app.Press("sign-in");
        Assert.IsTrue(app.Has("sign-in.problem"));
        app.System.Breaks = null;
        // The details of errors show after seven clicks.
        for (int i = 0; i < 7; i++)
        {
            Assert.IsFalse(app.Has("errorDetails"));
            await app.Press("version");
        }
        await app.Press("errorDetails");
        Assert.IsTrue(app.Model.Tell.Details);
        await app.Press("source");
        Assert.Contains("browse https://github.com/HunterEwok/cbb", app.System.Asked);
        app.Model.Tell.Details = false;
    });

    // MARK: The group moves here, and its end

    private static async Task GivesKey(Shown app)
    {
        // Pasted into the first field, it fills them all.
        await app.Until("MV.group.0");
        await app.Type("MV.group.0", Field.OneLine(Key));
        await app.Until(() => ((TextBox)app.The("MV.group.15")).Text == "4567", "the whole key");
        await app.Go(MV.KeySheet);
    }

    [TestMethod]
    public Task TheGroupMovesHere() => With("member", async app =>
    {
        app.Settings.Advanced = true;
        await app.Go("settings");
        await app.Go("move.open");
        await app.Until("MV.other");
        await app.Go("MV.other");
        await app.Type("MV.pin", "123");
        Assert.IsFalse(Shown.Can(app.The(MV.KeyCard)));
        await app.Go("MV.other");
        await GivesKey(app);
        string office = MV.Device + "." + app.Model.Devices.Single(d => d.Shown() == "Office PC").Key();
        await app.Go(office);
        await app.Until(() => app.Model.Screen(MV.Screen)!.Move.Devices.Any(r => !r.Stays), "the device unticked");
        await app.Go(MV.DevicesNext);
        await app.Until("MV.key");
        Assert.IsTrue(app.Model.NewKey!.Moves);
        await app.Go("MV.skip");
        await app.Yes("unsaved");
        await app.Says("main device now");
        Assert.IsEmpty(app.System.Consents);
        Assert.IsEmpty(app.System.Allows);
        await app.IsRoot();
        await app.Until(() => app.Model.Devices.Count == 2, "the group without the unticked device");
    });

    [TestMethod]
    public Task AGroupIsRestored() => With("no_group", async app =>
    {
        await app.Go("start.restore");
        await app.Go(MV.Cancel);
        Assert.IsEmpty(app.Model.Sheets);
        await app.Go("start.restore");
        await app.Go("MV.other");
        await app.Type("MV.pin", "123456");
        await app.Go(MV.KeyCard);
        await app.Go(MV.DevicesNext);
        await app.Go("MV.yubikey");
        await app.Until("question");
        await app.Type("question.field", "123456");
        await app.Go("pin");
        await app.Until(() => app.Model.NewKey?.OnCard == true, "the key on the card");
        await app.Go("MV.done");
        await app.Says("The group is restored");
        Assert.AreEqual(new PasteConsent(Enter: true), app.System.Consents.Single());
        await app.Until(() => app.System.Allows.Count > 0, "the administrator's part");
        Assert.AreEqual(Allowance.Joined, app.System.Allows.Single());
        await app.IsRoot();
    });

    [TestMethod]
    public Task ThisDeviceLeaves() => With("member", async app =>
    {
        await app.Go("settings");
        await app.Go("leave");
        await app.Yes("question.no");
        Assert.IsTrue(app.Model.InGroup);
        await app.Go("leave");
        await app.Yes(LV.Leave);
        await app.Says("Left the group. This device can join a group again.");
        await app.Until(() => app.Model.Sheets.Count == 0 && app.Has("start.create"), "the window without a group");
    });

    [TestMethod]
    public Task TheMainDeviceClosesItsGroup() => With("root", async app =>
    {
        await app.Go("settings");
        await app.Go("leave");
        await app.Until("question");
        StringAssert.Contains(app.Text("question.text"), "Mac");
        await app.Yes(LV.Close);
        await app.Says("The group is closed.");
        // It stays there until it leaves by itself.
        await app.Until(() => app.Model.GroupClosed, "the closed group");
        await app.Go("leave");
        await app.Yes(LV.Leave);
        await app.Until("start.create");
    });

    [TestMethod]
    public Task TheKeyThatClosesTheGroupIsGone() => With("root_key_lost", async app =>
    {
        await app.Go("settings");
        await app.Go("leave");
        await app.Yes(LV.Close);
        await app.Until(() => app.Model.Sheets.OfType<Sheet.Question>().Any(q => q.Id != LV.Close), "why it did not close");
        if (app.Has("LV.failed"))
        {
            await app.Yes("LV.failed");
            await app.Go("leave");
        }
        await app.Yes(LV.LeaveOpen);
        await app.Until("start.create");
    });
}
