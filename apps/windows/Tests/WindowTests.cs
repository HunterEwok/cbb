// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Model;
using Cbb.Screens;
using Cbb.Ui;
using Cbb.Views;
using Google.Protobuf;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Windows.System;

namespace Cbb.Tests;

/// <summary>
/// What the window does with a state that the engine sends: groups of the
/// tests' own making, with the real logic of the screens and an engine that
/// keeps what it was asked.
/// </summary>
[TestClass]
public sealed class WindowTests
{
    private static ByteString Id(int n) => ByteString.CopyFrom((byte)n);

    private static string Key(int n) => Id(n).Hex();

    private static Device Of(int n, string name, bool online = true, params string[] may)
    {
        var d = new Device { Id = Id(n), Name = name, Os = n % 2 == 0 ? "android" : "linux", Kind = n % 2 == 0 ? DeviceKind.Phone : DeviceKind.Computer, Online = online, Key = KeyLevel.KeyHardware };
        d.Actions.AddRange(may.Length > 0 ? may : ["rename", "remove", "mute", "send_files"]);
        return d;
    }

    /// <summary>This device, which is the group's main one, and others.</summary>
    private static AppState Group(params Device[] others)
    {
        var me = Of(1, "Desk");
        (me.Self, me.Root, me.Os) = (true, true, "windows");
        var state = new AppState
        {
            Revision = 1, Engine = new EngineStatusResult { Group = "7f3a" }, Standing = new Standing(), View = new DevicesViewResult(),
            Group = new GroupSnapshotResult { Group = "7f3a", Role = EngineHelloResult.Types.Role.Root, Root = new DeviceRef { Id = me.Id, Name = "Desk" } },
            Internet = new Away { On = true, Server = new Endpoint { Connected = true, Project = true } }, Can = new Can(),
        };
        state.Devices.Add(me);
        state.Devices.AddRange(others);
        state.View.Tiles.AddRange(state.Devices.Select(d => new Tile { Device = d.Id }));
        return state;
    }

    /// <summary>The line above with its Close goes: what the person chose keeps the focus, and the next Enter falls on it.</summary>
    [TestMethod]
    public Task TheFocusStaysWhenSomethingAboveItGoes() => Desk.Run(async () =>
    {
        var panel = new StackPanel();
        Desk.Room.Children.Clear();
        Desk.Room.Children.Add(panel);
        static Row Line(string id) => new() { Kids = [new Push { Id = id, Kid = new Label(id) }] };
        static Button Of(UIElement line) => (Button)((Panel)line).Children[0];
        Tree.Children(panel.Children, [Line("message"), Line("b"), Line("c")]);
        var b = Of(panel.Children[1]);
        await Desk.Until(() => b.Focus(FocusState.Programmatic), "the focus");
        int lost = 0;
        b.LostFocus += (_, _) => lost++;
        foreach (string[] now in (string[][])[["b", "c"], ["message", "b", "c"], ["new", "message", "b", "c"], ["b", "c"]])
        {
            Tree.Children(panel.Children, [.. now.Select(Line)]);
            Assert.AreSame(b, Of(panel.Children[Array.IndexOf(now, "b")]));
        }
        await Desk.Settle();
        Assert.AreEqual(0, lost);
        Assert.AreNotEqual(FocusState.Unfocused, b.FocusState);
    });

    private static Tile Collection(string id, string name, params int[] devices)
    {
        var c = new Collection { Id = id, Name = name };
        c.Devices.AddRange(devices.Select(Id));
        return new Tile { Collection = c };
    }

    private static Task With(AppState state, Func<Shown, FakeEngine, Task> walk, Action<FakeEngine>? first = null, AppSettings? settings = null) => Desk.Run(async () =>
    {
        var engine = new FakeEngine { State = state };
        engine.Hello.Capabilities.Add("paste.receive");
        first?.Invoke(engine);
        using var screens = new ScreenLibrary();
        using var app = new Shown(engine, screens, settings);
        app.Model.Tell.Details = false;
        app.Model.Start();
        await app.Until(() => app.Model.State is not null && (!app.Model.InGroup || app.Model.Screen(DC.Screen) is not null), "the state");
        await walk(app, engine);
    });

    /// <summary>The next state: what the test changes of the one before.</summary>
    private static async Task Next(Shown app, FakeEngine engine, Action<AppState> change)
    {
        var state = engine.State.Clone();
        state.Revision++;
        change(state);
        engine.Says(state);
        await app.Now();
    }

    private static List<DevicesArrange> Arranged(FakeEngine engine) => [.. engine.Asked.Select(r => r.DevicesArrange).OfType<DevicesArrange>()];

    // MARK: Tiles, the list, the orbits

    [TestMethod]
    public Task TheThreeLayoutsShowTheSameDevices() => With(Group([.. Enumerable.Range(2, 8).Select(n => Of(n, "Device " + n, online: n % 3 != 0))]), async (app, _) =>
    {
        var view = app.The("view");
        foreach (var (line, key, layout) in new[] { ("List", VirtualKey.Number2, "list"), ("Orbit", VirtualKey.Number3, "orbit"), ("Tiles", VirtualKey.Number1, "tiles") })
        {
            await app.Choose(view, line);
            Assert.AreEqual(layout, app.Settings.Layout);
            Assert.HasCount(9, app.With("tile"), line);
            app.Settings.Layout = "";
            Assert.IsTrue(MainView.Pressed(app.Stage.Ui, new Chord(key, Ctrl: true)));
            Assert.AreEqual(layout, app.Settings.Layout);
            await app.Press("lost-phone.close", once: true);
            ((Push)app.NodeOf(app.Named("tile", "Device 4"))).Does!();
            await app.Now();
            Assert.AreEqual(Key(4), app.Model.Selected);
            ((Push)app.NodeOf(app.Named("tile", "Desk"))).Does!();
            await app.Now();
        }
        Assert.IsTrue(app.Settings.LostPhoneClosed);
        await app.Choose(view, "Large tiles");
        double large = app.Named("tile", "Desk").ActualHeight;
        await app.Choose(view, "Normal tiles");
        Assert.IsLessThan(large, app.Named("tile", "Desk").ActualHeight);
        await app.Choose(view, "Tile size to fit");
        Assert.AreEqual("auto", app.Settings.TileSize);
        Assert.IsFalse(MainView.Pressed(app.Stage.Ui, new Chord(VirtualKey.N)));
        Assert.IsFalse(MainView.Pressed(app.Stage.Ui, new Chord(VirtualKey.Q, Ctrl: true)));
        Assert.IsTrue(MainView.Pressed(app.Stage.Ui, new Chord(VirtualKey.N, Ctrl: true)));
        Assert.HasCount(1, app.Model.Sheets);
        // Over a sheet the keys of the window do nothing.
        Assert.IsFalse(MainView.Pressed(app.Stage.Ui, new Chord(VirtualKey.Number1, Ctrl: true)));
    });

    [TestMethod]
    public Task ManyDevicesAreSearched() => With(Group([.. Enumerable.Range(2, 14).Select(n => Of(n, "Device " + n, online: n < 5))]), async (app, _) =>
    {
        await app.Type("search", "DEVICE 1");
        Assert.HasCount(6, app.With("tile"));
        await app.Press("online-only");
        await app.Until("no-match");
        await app.Type("search", "android");
        Assert.HasCount(2, app.With("tile"));
        await app.Press("online-only");
        Assert.HasCount(7, app.With("tile"));
        Assert.IsTrue(await app.Key(app.The("search"), VirtualKey.Escape));
        Assert.IsFalse(await app.Key(app.The("search"), VirtualKey.A));
        Assert.HasCount(15, app.With("tile"));
    });

    [TestMethod]
    public Task AFewAreSearchedWhenThePersonAsks() => With(Group(Of(2, "Phone")), async (app, _) =>
    {
        Assert.IsFalse(app.Has("search"));
        Assert.IsTrue(MainView.Pressed(app.Stage.Ui, new Chord(VirtualKey.F, Ctrl: true)));
        await app.Until("search");
        await app.Key(app.The("search"), VirtualKey.Escape);
        Assert.IsFalse(app.Has("search"));
    });

    [TestMethod]
    public Task AnEmptyGroupSaysHowToGoOn() => With(Group(), async (app, engine) =>
    {
        StringAssert.Contains(app.Text(), "No other devices yet");
        await app.Press("lost-phone.guide");
        Assert.Contains("browse https://cbb.tools/en/docs/guide/lost-device.html", app.System.Asked);
        await Next(app, engine, s =>
        {
            s.Devices.Clear();
            s.View = null;
            s.Engine = new EngineStatusResult();
            s.Why.Add(new Why { Code = "removed", Level = Why.Types.Level.Stop });
        });
        StringAssert.Contains(app.Text("over"), "removed from the group");
        await Next(app, engine, s => s.Why[0].Code = "group_closed");
        StringAssert.Contains(app.Text("over"), "The group was closed");
    });

    // MARK: The order

    private static AppState Ordered()
    {
        var state = Group(Of(2, "Phone"), Of(3, "Server"), Of(4, "Tablet"));
        state.View.Tiles.Clear();
        state.View.Custom = true;
        state.View.Tiles.AddRange([new Tile { Device = Id(1) }, new Tile { Device = Id(2) }, Collection("c1", "Office", 3), new Tile { Device = Id(4) }, Collection("c2", "Empty")]);
        return state;
    }

    private static void Answers(FakeEngine engine) => engine.Answer = r => r.DevicesArrange is null ? null
        : r.DevicesArrange.Reset is not null ? new Response { Error = new Error { Code = "arrange/fit", Kind = Error.Types.Kind.Refused } } : new Response { DevicesView = engine.State.View };

    /// <summary>Every change of a drag is in the menu of the tile too. This device is first and no part of any of them.</summary>
    [TestMethod]
    public Task TheTilesMoveByTheirMenus() => With(Ordered(), async (app, engine) =>
    {
        async Task<DevicesArrange> Chosen(string tile, params string[] line)
        {
            await app.Choose(app.Named("tile", tile), line);
            return Arranged(engine)[^1];
        }
        Assert.AreEqual(Id(4), (await Chosen("Phone", "Move later")).Move.Before.Device);
        Assert.IsNull((await Chosen("Phone", "Move to end")).Move.Before);
        Assert.AreEqual("c1", (await Chosen("Tablet", "Move earlier")).Move.Before.Collection.Id);
        Assert.AreEqual(Id(2), (await Chosen("Tablet", "Move to start")).Move.Before.Device);
        Assert.AreEqual("c1", (await Chosen("Phone", "Move to collection", "Office")).Into.Collection);
        string[] own = [.. app.Menu(app.Named("tile", "Desk")).Select(l => l.Text)];
        CollectionAssert.AreEqual((string[])["Arrange devices", "Back to the group's order"], own);
        int asked = Arranged(engine).Count;
        await app.Choose(app.Named("tile", "Phone"), "Move to collection", "New collection…");
        Assert.HasCount(asked, Arranged(engine));
        await app.Type("question.field", " ");
        Assert.IsFalse(Shown.Can(app.The("collection.save")));
        await app.Type("question.field", " Home ");
        await app.Press("collection.save");
        Assert.AreEqual("Home", Arranged(engine)[^1].New.Name);
        Assert.AreEqual(Id(2), Arranged(engine)[^1].New.Devices.Single());
        await app.Choose(app.Named("tile", "Office"), "Rename collection…");
        await app.Type("question.field", "Work");
        await app.Press("collection.save");
        Assert.AreEqual(("c1", "Work"), (Arranged(engine)[^1].Rename.Collection, Arranged(engine)[^1].Rename.Name));
        Assert.AreEqual("c1", (await Chosen("Office", "Ungroup")).Ungroup.Collection);
        // A change that does not fit leaves them as they are.
        await app.Choose(app.Named("tile", "Phone"), "Back to the group's order");
        await app.Says("The tiles stay as they were");
        Assert.DoesNotContain(a => a.Move?.Item.Device == Id(1), Arranged(engine));
    }, Answers);

    [TestMethod]
    public Task TheTilesAreDraggedWhileTheyAreArranged() => With(Ordered(), async (app, engine) =>
    {
        await app.Choose(app.The("view"), "Arrange devices");
        await app.Until("arrange.done");
        Dragging Drag(string tile) => app.NodeOf(app.Named("tile", tile)).Drag!;
        Assert.IsNull(app.NodeOf(app.Named("tile", "Desk")).Drag);
        Assert.IsFalse(Drag("Phone").May());
        Drag("Phone").Begins();
        Assert.IsTrue(Drag("Tablet").May());
        Drag("Phone").Enters();
        Drag("Office").Enters();
        Assert.IsEmpty(Arranged(engine));
        Drag("Tablet").Enters();
        Assert.AreEqual("c2", Arranged(engine).Single().Move.Before.Collection.Id);
        Drag("Office").Dropped();
        Assert.AreEqual((Id(2), "c1"), (Arranged(engine)[^1].Into.Device, Arranged(engine)[^1].Into.Collection));
        Drag("Tablet").Begins();
        Drag("Phone").Enters();
        Assert.AreEqual(Id(2), Arranged(engine)[^1].Move.Before.Device);
        Drag("Tablet").Ends();
        Assert.IsNull(app.Stage.Ui.Dragged);
        int asked = Arranged(engine).Count;
        // By the keyboard too.
        var phone = app.Named("tile", "Phone");
        Assert.IsFalse(await app.Key(phone, VirtualKey.Right));
        Assert.IsFalse(await app.Key(phone, VirtualKey.A, alt: true));
        foreach (var key in (VirtualKey[])[VirtualKey.Right, VirtualKey.Down, VirtualKey.End])
        {
            Assert.IsTrue(await app.Key(app.Named("tile", "Phone"), key, alt: true));
        }
        foreach (var key in (VirtualKey[])[VirtualKey.Left, VirtualKey.Up, VirtualKey.Home])
        {
            Assert.IsTrue(await app.Key(app.Named("tile", "Tablet"), key, alt: true));
        }
        Assert.HasCount(asked + 6, Arranged(engine));
        await app.Press("arrange.done");
        Assert.IsFalse(app.Has("arrange.done"));
    }, Answers);

    [TestMethod]
    public Task ACollectionHasItsPage() => With(Ordered(), async (app, engine) =>
    {
        ((Push)app.NodeOf(app.Named("tile", "Office"))).Does!();
        await app.Until("collection.back");
        Assert.HasCount(1, app.With("tile"));
        await app.Choose(app.Named("tile", "Server"), "Take out of collection");
        Assert.AreEqual(Id(3), Arranged(engine)[^1].Out.Device);
        await app.Choose(app.The("collection.menu"), "Arrange");
        await app.Press("collection.back");
        Assert.IsFalse(app.Stage.Ui.Arranging);
        ((Push)app.NodeOf(app.Named("tile", "Empty"))).Does!();
        await app.Until(() => app.Text().Contains("Drag devices here, or add them", StringComparison.Ordinal), "the empty page");
        // A collection that is gone takes its page along.
        await Next(app, engine, s => s.View.Tiles.RemoveAt(4));
        Assert.IsFalse(app.Has("collection.back"));
        await app.Choose(app.The("view"), "List");
        // Its devices are in the list under it.
        Assert.HasCount(5, app.With("tile"));
    }, Answers);

    [TestMethod]
    public Task ATileMutesItsDevice() => With(Group(Of(2, "Phone"), Of(3, "Server")), async (app, engine) =>
    {
        await app.Until(() => app.With(HM.Mute).Count == 2, "the mutes");
        var mute = app.With(HM.Mute)[0];
        await app.Choose(mute, "For 8 hours");
        Assert.AreEqual(28_800_000ul, engine.Asked.Select(r => r.CommandSend?.Mute).OfType<CommandSend.Types.Mute>().Single().ForMs);
        await Next(app, engine, s => s.Devices[1].Standing = new Standing { Muted = true, MutedUntilMs = 1_900_000_000_000 });
        StringAssert.Contains(app.Text(), "muted");
        Assert.IsNull(app.NodeOf(app.With(HM.Mute)[0]).Menu);
        await Next(app, engine, s => s.Devices[0].Standing = new Standing { SyncOff = true });
        StringAssert.Contains(app.Text(), "Sync off");
    });

    // MARK: The cards

    [TestMethod]
    public Task ARefusalNeedsThePersonOnce() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        static Notice Refused(string id, string why) => new() { Id = id, Kind = "refused", Dismissable = true, Args = { ["by"] = Key(2), ["why"] = why } };
        await Next(app, engine, s =>
        {
            s.Engine.Paste = new ComputerPasteReceive { On = true, NoLockCheck = true };
            s.Notices.AddRange([Refused("r1", "enter_off"), Refused("r2", "app_closed")]);
        });
        CollectionAssert.AreEqual((bool[])[true, false], app.System.Asked.Where(a => a.StartsWith("notify", StringComparison.Ordinal)).Select(a => a.Contains("True", StringComparison.Ordinal)).ToList());
        await Next(app, engine, _ => { });
        Assert.HasCount(2, app.System.Asked);
        await app.Go("allow");
        var paste = engine.Asked.Select(r => r.ComputerPasteReceive).OfType<ComputerPasteReceive>().Single();
        Assert.IsTrue(paste.On && paste.Enter && !paste.Console);
        await app.Model.Allow("console_off");
        await app.Model.Allow("paste_off");
        await app.Model.Allow("app_closed");
        Assert.HasCount(3, engine.Asked.Where(r => r.ComputerPasteReceive is not null).ToList());
        // The session follows the switches, and nothing of a change that the service refused.
        await app.Model.SetPaste(false, enter: true);
        engine.Answer = r => r.ComputerPasteReceive is null ? null : new Response { Error = new Error { Code = "host/authorize", Kind = Error.Types.Kind.Refused } };
        await app.Model.SetPaste(true, enter: true);
        engine.Answer = _ => null;
        CollectionAssert.AreEqual((PasteConsent[])[new(true, true), new(false, true), new(false, true), new(false)], app.System.Consents);
        await app.Go(NT.Close);
        Assert.AreEqual("r1", engine.Asked.Select(r => r.GroupDismiss).OfType<GroupDismiss>().Single().Id);
        await Next(app, engine, s => s.Notices.Clear());
        Assert.Contains("take back r1", app.System.Asked);
        Assert.IsEmpty(app.Settings.NotifiedRefusals);
    });

    [TestMethod]
    public Task TheNoticesOfTheGroupLeadOn() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        async Task Comes(Notice notice)
        {
            await Next(app, engine, s =>
            {
                s.Notices.Clear();
                s.Notices.Add(notice);
            });
        }
        await Comes(new Notice { Id = "root", Kind = "root_changed", Dismissable = true, Args = { ["from"] = "Phone", ["name"] = "Desk" } });
        await app.Go(NT.NotMe);
        await app.Yes("question.no");
        await Comes(new Notice { Id = "asks", Kind = "asks_to_join", Args = { ["request"] = "q7", ["name"] = "TV", ["by"] = Key(2) } });
        await app.Go(NT.Answer);
        Assert.AreEqual("q7", ((Sheet.Join)app.Model.Sheets.Single()).Request);
        await app.Go("joining.close");
        await Comes(new Notice { Id = "copied", Kind = "device_key_copied", Args = { ["device"] = Key(2), ["name"] = "Phone" } });
        await app.Go(NT.Device);
        Assert.AreEqual(Key(2), app.Model.Selected);
        await Comes(new Notice { Id = "conflict", Kind = "group_conflict" });
        await app.Go(NT.Move);
        Assert.IsInstanceOfType<Sheet.Move>(app.Model.Sheets.Single());
        app.Model.Leave(app.Model.Sheets[0]);
        await Comes(new Notice { Id = "former_recovery_key/1", Kind = "former_recovery_key", Args = { ["yubikey"] = "77" } });
        await app.Go(NT.Erase);
        await app.Until("question");
        await app.Type("question.field", "123456");
        await app.Yes(NT.Erase);
        Assert.AreEqual("123456", engine.Asked.Select(r => r.RecoveryErase).OfType<RecoveryErase>().Single().Card.Pin);
        await app.Go(NT.Gone);
        await app.Yes(NT.Gone);
        Assert.AreEqual("former_recovery_key/1", engine.Asked.Select(r => r.GroupDismiss).OfType<GroupDismiss>().Single().Id);
    });

    [TestMethod]
    public Task AnUpdateIsInstalledOrNamed() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        await Next(app, engine, s => s.Engine.Update = "0.8.0");
        await app.Go("update");
        Assert.Contains("update", app.System.Asked);
        await app.Says("CBB is updated.");
        app.System.Breaks = new SaidError("no network", "code 7");
        await app.Go("update");
        await app.Says("no network");
        // What stood against it is over, and so is its message.
        await Next(app, engine, s => s.Internet.On = false);
        Assert.IsNull(app.Model.Message);
        app.System.Breaks = new CancelledByPerson();
        await app.Model.InstallUpdate();
        Assert.IsNull(app.Model.Message);
        await Next(app, engine, s => s.Engine.UpdateCommand = "winget upgrade cbb");
        await app.Go("update.copy");
        Assert.AreEqual("winget upgrade cbb", app.System.Copied);
        app.System.UpdatesItself = false;
        await app.Now();
        app.Model.SettingsChanged();
        await app.Now();
        Assert.IsFalse(app.Has("update.copy"));
    });

    [TestMethod]
    public Task WhatStopsTheGroupHereIsSaid() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        await Next(app, engine, s =>
        {
            s.Engine.Standing = new Standing { Muted = true };
            s.Devices[0].Actions.Add("unmute");
            s.Engine.Why.Add(new Why { Code = "newer", Value = "3" });
        });
        StringAssert.Contains(app.Text(), "This device is muted: its copies do not reach the group.");
        StringAssert.Contains(app.Text(), "3 records of a later version");
        await app.Go("unmute");
        Assert.IsTrue(engine.Asked.Any(r => r.CommandSend?.Unmute is not null));
        await Next(app, engine, s => s.Engine.Standing.MutedUntilMs = 1_900_000_000_000);
        StringAssert.Contains(app.Text(), "This device is muted until");
    });

    [TestMethod]
    public Task TheReasonsLeadToWhatHelps() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        async Task Because(string code, Why.Types.Level level = Why.Types.Level.Stop)
        {
            await Next(app, engine, s =>
            {
                s.Why.Clear();
                (s.Standing.SyncOff, s.Internet.On) = (code == "sync_off", code != "internet_off");
                s.Why.Add(new Why { Code = code, Level = level, Detail = "detail of it", Value = "1.2.3" });
                s.Why.Add(new Why { Code = "clock_off", Level = Why.Types.Level.Warn, Device = new DeviceRef { Name = "Phone" } });
            });
            if (!app.Has("why-sheet"))
            {
                await app.Go("why");
            }
            await app.Until("why-" + code);
        }
        await Because("internet_off", Why.Types.Level.Warn);
        await app.Press("why.done");
        foreach (var (code, button, leads) in new (string, string, Func<bool>)[]
        {
            ("sync_off", WH.On, () => engine.Asked.Any(r => r.ClipSync?.On == true)), ("internet_off", WH.InternetOn, () => app.Has(HM.Agree)),
            ("new_network", WH.Trust, () => engine.Asked.Any(r => r.NetworkHome is not null)), ("server", WH.Server, () => app.Has("server")),
            ("damaged", WH.Restore, () => app.Has("move")), ("update", WH.Update, () => app.System.Asked.Contains("update")), ("behind", WH.Leave, () => app.Has("question")),
        })
        {
            await Because(code);
            await app.Go(button);
            await app.Until(leads, "what follows from " + button);
            app.Model.Sheets.ToList().ForEach(app.Model.Leave);
            await app.Now();
        }
        app.Model.Tell.Details = true;
        await Because("sync_off");
        StringAssert.Contains(app.Text("why-sync_off"), "sync_off: detail of it");
        app.Model.Tell.Details = false;
        await Next(app, engine, s =>
        {
            s.Why.Clear();
            s.Standing.SyncOff = false;
        });
        Assert.IsFalse(app.Has("why"));
        Assert.IsTrue(app.Has("connection"));
    });

    // MARK: The engine goes and breaks

    [TestMethod]
    public Task AnEngineThatIsAwayIsSaidAfterAWhile() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        var away = new EngineSays.Gone(new ServiceAway(ServiceAway.Reason.NotRunning, "no socket"));
        engine.Say(away);
        engine.Say(away);
        await app.Now();
        // A service that only starts again is back before that.
        Assert.IsNull(app.Model.Problem);
        engine.Say(away);
        await app.Now();
        StringAssert.Contains(app.Text(), "The service does not answer");
        Assert.IsFalse(app.Has("panel"));
        Assert.AreEqual(Tray.Face.Alone, Tray.FaceOf(app.Model));
        Assert.HasCount(1, app.Logged.Where(l => l.Contains("no socket", StringComparison.Ordinal)).ToList());
        engine.Say(new EngineSays.Back());
        await app.Until(() => app.Model.Problem is null, "the engine again");
        Assert.IsTrue(app.Has("panel"));
        engine.Answer = _ => throw new ServiceAway(ServiceAway.Reason.Denied, "no");
        await app.Model.Refresh();
        await app.Now();
        Assert.IsNotNull(app.Model.Problem);
    });

    [TestMethod]
    public Task AReportOfWhatBrokeGoesOnlyWithAYes() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        EngineBugAnswer[] Answered() => [.. engine.Asked.Select(r => r.EngineBugAnswer).OfType<EngineBugAnswer>()];
        var bug = new EngineBugResult { Report = "{the report}", Action = "ask", OfferAlways = true, FixedIn = "0.7.1", Details = "line 7" };
        engine.Answer = r => r.EngineBug is null ? null : new Response { EngineBug = bug };
        await Next(app, engine, s => s.Engine.Bug = true);
        await app.Until("bug");
        Assert.IsFalse(app.Has("bug.report"));
        await app.Press("bug.details");
        Assert.AreEqual("{the report}", app.Text("bug.report"));
        await app.Press("bug.always");
        await app.Press("bug.allow");
        Assert.IsTrue(Answered()[^1] is { Allow: true, Always: true });
        await Next(app, engine, _ => { });
        await app.Until("bug");
        await app.Press("bug.close");
        Assert.IsTrue(Answered()[^1] is { Allow: false, Always: false });
        // With the details on, they show at once and nothing is asked.
        app.Model.Tell.Details = true;
        await Next(app, engine, _ => { });
        await app.Says("line 7");
        Assert.IsEmpty(app.Model.Sheets);
        app.Model.Tell.Details = false;
        bug.Report = "";
        await Next(app, engine, _ => { });
        engine.Answer = r => r.EngineBug is null && r.EngineBugAnswer is null ? null : throw new EngineError("bug/unknown", Error.Types.Kind.Refused, "no");
        await Next(app, engine, _ => { });
        await app.Model.AnswerBug(allow: true, always: false);
        Assert.IsNotNull(app.Model.Message);
    });

    /// <summary>A defect of the shared logic closes its screens, and the app says so and goes on.</summary>
    [TestMethod]
    public Task ADefectOfTheLogicIsSaid() => Desk.Run(async () =>
    {
        using var library = new ScreenLibrary();
        var screens = new BreakingScreens(library);
        using var app = new Shown(new FakeEngine { State = Group(Of(2, "Phone")) }, screens);
        app.Model.Tell.Details = false;
        app.Model.Start();
        await app.Until(() => app.Model.Screen(DC.Screen) is not null, "the state");
        app.Model.Open(new Sheet.Why());
        screens.Breaks = true;
        app.Model.Join(AD.Screen);
        await app.Until(() => app.Model.Sheets.Count == 0 && app.Model.Message is not null, "the word of it");
        await app.Until(() => app.Model.Screen(HM.Screen) is not null && app.Model.Screen(DC.Screen) is not null, "the screens again");
        Assert.Contains(l => l.StartsWith("the screens: screens/panic", StringComparison.Ordinal), app.Logged);
    });

    private sealed class BreakingScreens(ScreenLibrary library) : IScreenFunction
    {
        public bool Breaks { get; set; }

        public ScreenOutput Take(ScreenInput input)
        {
            if (Breaks)
            {
                Breaks = false;
                return new ScreenOutput { Bug = new Error { Code = "screens/panic", Kind = Error.Types.Kind.Bug, Message = "odd" } };
            }
            return library.Take(input);
        }
    }

    [TestMethod]
    public async Task AnAnswerThatDoesNotComeIsOneToo()
    {
        Exception fails = new CancelledByPerson();
        using var library = new ScreenLibrary();
        var logic = new ScreenLogic(library, _ => Task.FromException<Response>(fails), _ => { });
        logic.Event(new Event { StateChanged = Group(Of(2, "Phone")) });
        // Nothing is open yet.
        await logic.Press(HM.Screen, HM.Off);
        await logic.Open(new ScreenOpen { Screen = HM.Screen });
        foreach (var (why, code) in new (Exception, string)[]
        {
            (fails, "owner/declined"), (new IOException("the pipe"), "host/unreachable"), (new EngineError("group/closed", Error.Types.Kind.Refused, "no"), "group/closed"),
        })
        {
            fails = why;
            await logic.Press(HM.Screen, HM.Off);
            Assert.AreEqual(code, logic[HM.Screen]!.Problem?.Code ?? "owner/declined");
        }
        await logic.Close(HM.Screen);
        Assert.IsNull(logic[HM.Screen]);
    }

    /// <summary>Why files did not go stands beside them, and each time in the log.</summary>
    [TestMethod]
    public async Task WhyFilesDidNotGoIsInTheLog()
    {
        using var library = new ScreenLibrary();
        List<string> lines = [];
        var logic = new ScreenLogic(library, _ => Task.FromResult(new Response { Error = new Error { Code = "clip/disk", Message = "full", Details = "no room" } }), lines.Add);
        logic.Event(new Event { StateChanged = Group(Of(2, "Phone")) });
        await logic.Open(new ScreenOpen { Screen = FL.Screen });
        lines.Clear();
        await logic.Press(FL.Screen, FL.Send, p => p.Files = new ScreenFiles { Device = Id(2), Parts = { new MediaPart { Path = "a.txt", File = "/a.txt", Size = 1 } } });
        var going = logic[FL.Screen]!.Files.Going.Single();
        Assert.AreEqual("clip/disk", going.Problem.Code);
        StringAssert.Contains(lines.Single(), "clip/disk");
        StringAssert.Contains(lines.Single(), "no room");
        await logic.Press(FL.Screen, FL.SendAgain, p => p.Going = going.Number);
        Assert.HasCount(2, lines);
    }

    // MARK: Files that came

    /// <summary>The engine inside the app leaves files to the app, which saves them at once; one that does not save says why, and is not tried again and again.</summary>
    [TestMethod]
    public Task FilesThatCameAreSaved() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        await app.Until(() => Directory.Exists(app.System.Downloads) && File.Exists(Path.Combine(app.System.Downloads, "a.txt")), "the file");
        await app.Says("Files from Phone");
        StringAssert.Contains(app.Model.Message, "a.txt");
        await app.Until(() => engine.Asked.Any(r => r.ClipFilesTook is not null), "the word that it is taken");
        Assert.IsEmpty(Directory.GetDirectories(app.System.Incoming));
    }, engine =>
    {
        engine.Hello.Place = "inapp";
        var files = new ClipFilesResult { Files = { new Files { Id = Id(9), Origin = new DeviceRef { Id = Id(2), Name = "Phone" }, Parts = { new MediaPart { Path = "a.txt", Size = 1 } } } } };
        engine.Answer = r => r.OpCase switch
        {
            Request.OpOneofCase.ClipFiles => new Response { ClipFiles = files },
            Request.OpOneofCase.ClipMedia => new Response { ClipMedia = new ClipMediaResult { Parts = { new MediaPart { Path = "a.txt", Data = ByteString.CopyFromUtf8("x") } } } },
            Request.OpOneofCase.ClipFilesTook => Took(files),
            _ => null,
        };
    });

    private static Response Took(ClipFilesResult files)
    {
        files.Files.Clear();
        return new Response { Done = new Done() };
    }

    [TestMethod]
    public Task FilesThatDoNotSaveSayWhy() => With(Group(Of(2, "Phone")), async (app, engine) =>
    {
        await app.Until(() => app.Model.Message is not null, "why");
        await app.Until("FL.came");
        int tried = engine.Asked.Count(r => r.ClipMedia is not null);
        await Next(app, engine, _ => { });
        Assert.AreEqual(tried, engine.Asked.Count(r => r.ClipMedia is not null));
    }, engine =>
    {
        engine.Hello.Place = "inapp";
        var files = new ClipFilesResult { Files = { new Files { Id = Id(9), Origin = new DeviceRef { Id = Id(2), Name = "Phone" }, Parts = { new MediaPart { Path = "a.txt", Size = 1 } } } } };
        engine.Answer = r => r.ClipFiles is not null ? new Response { ClipFiles = files }
            : r.ClipMedia is not null ? new Response { Error = new Error { Code = "clip/disk", Kind = Error.Types.Kind.Failed, Message = "full" } } : null;
    });

    // MARK: The icon of the notification area

    [TestMethod]
    public Task TheMenuOfTheIcon() => With(Group(Of(2, "Phone"), Of(3, "Server", online: false)), async (app, engine) =>
    {
        int opened = 0, quit = 0;
        IReadOnlyList<TrayLine> Menu() => Tray.Menu(app.Model, () => opened++, () => quit++);
        TrayLine Line(string text) => Menu().Single(l => l.Text == text);
        await app.Until(() => app.Model.Screen(HM.Screen) is not null, "home");
        Assert.AreEqual("2 of 3 online", Menu()[0].Text);
        Assert.IsNull(Menu()[0].Does);
        Assert.AreEqual(Tray.Face.Online, Tray.FaceOf(app.Model));
        Assert.IsTrue(Line("CBB").On);
        Assert.IsTrue(Line("Internet").On);
        Line("Turn sync off").Lines.Single(l => l.Text == "For an hour").Does!();
        await app.Until(() => engine.Asked.Any(r => r.ClipSync is { On: false, ForMs: 3_600_000 }), "the sync off");
        await Next(app, engine, s => (s.Standing.SyncOff, s.Internet.On) = (true, false));
        Assert.IsFalse(Line("Sync off").On);
        Assert.DoesNotContain(l => l.Text == "Turn sync off", Menu());
        // The internet asks the person, in the window.
        await Next(app, engine, s => s.Standing.SyncOff = false);
        Line("Internet").Does!();
        await app.Until(() => app.Has("question") && opened == 1, "the question");
        app.Model.Leave(app.Model.Sheets[0]);
        Line("Open CBB").Does!();
        Line("Settings…").Does!();
        Assert.AreEqual(3, opened);
        Assert.IsInstanceOfType<Sheet.Settings>(app.Model.Sheets.Single());
        Line("Quit").Does!();
        Assert.AreEqual(1, quit);
        app.Model.Says(new string('x', 200) + "\nsecond");
        Assert.AreEqual(90, Menu()[1].Text.Length);
        await Next(app, engine, s => (s.Engine.Update, s.Engine.UpdateCommand) = ("0.8.0", "winget upgrade cbb"));
        Line("Update to 0.8.0").Does!();
        Assert.AreEqual(4, opened);
        await Next(app, engine, s => s.Engine.UpdateCommand = "");
        Line("Update to 0.8.0").Does!();
        Assert.Contains("update", app.System.Asked);
        await Next(app, engine, s => s.Devices[1].Online = false);
        Assert.AreEqual(Tray.Face.Group, Tray.FaceOf(app.Model));
        await Next(app, engine, s =>
        {
            s.Engine = new EngineStatusResult();
            s.Devices.Clear();
        });
        Assert.AreEqual("This device is in no group yet", Tray.State(app.Model));
    });

    // MARK: Devices

    [TestMethod]
    public void WhatADeviceIs()
    {
        Texts.Words.Use("en");
        static Device D(DeviceKind kind, string os, string form = "", string version = "") => new() { Kind = kind, Os = os, Form = form, OsVersion = version };
        var forms = new (Device, DeviceForm)[]
        {
            (D(DeviceKind.Computer, "linux", "TV"), DeviceForm.Tv), (D(DeviceKind.Phone, ""), DeviceForm.Phone), (D(DeviceKind.Watch, ""), DeviceForm.Watch),
            (D(DeviceKind.Small, "x"), DeviceForm.Board), (D(DeviceKind.Computer, "macos"), DeviceForm.Laptop), (D(default, "aurora"), DeviceForm.Phone),
            (D(DeviceKind.Computer, "windows"), DeviceForm.Desktop),
        };
        foreach (var (device, form) in forms)
        {
            Assert.AreEqual(form, device.FormOf());
        }
        Assert.HasCount(Enum.GetValues<DeviceForm>().Length, Enum.GetValues<DeviceForm>().Select(f => f.Title()).Distinct().ToList());
        string[] systems = ["linux", "windows", "macos", "ios", "android", "aurora", "sailfish", "harmonyos", "watchos", "wearos", "other"];
        Assert.HasCount(systems.Length, systems.Select(s => D(default, s).System()).Distinct().ToList());
        Assert.AreEqual("Debian 13", D(default, "linux", version: "Debian 13").SystemWithVersion());
        Assert.AreEqual("macOS 27.1", D(default, "macos", version: "27.1").SystemWithVersion());
        Assert.AreEqual("macOS", D(default, "macos").SystemWithVersion());
        Assert.HasCount(5, Enum.GetValues<DeviceKind>().Select(k => Devices.Says(k, KeyLevel.KeyFiles)).Distinct().ToList());
        // Nothing a device says of its own key is proven yet.
        Assert.AreEqual("The device says: Phone · Key location unknown", Devices.Says(DeviceKind.Phone, KeyLevel.KeyProven));
        Assert.AreEqual("The device says: Phone · Keys in hardware", Devices.Says(DeviceKind.Phone, KeyLevel.KeyHardware));
        // The device that the app runs on is there, whatever the group hears of it.
        Assert.IsTrue(new Device { Self = true }.IsOnline());
        Assert.IsTrue(new Device { Online = true }.IsOnline());
        Assert.IsFalse(new Device().IsOnline());
        Assert.HasCount(4, Enum.GetValues<KeyLevel>().Select(Devices.Keys).Distinct().ToList());
        Assert.HasCount(4, Enum.GetValues<Connection>().Select(c => c.Title()).Distinct().ToList());
        Assert.AreEqual(0ul, MuteTime.Ever.Ms());
        Assert.AreEqual(9ul * 3_600_000, MuteTime.Tomorrow.Ms(new DateTime(2027, 1, 2, 23, 0, 0)));
        Assert.AreEqual(ByteString.Empty, Devices.Bytes("xyz"));
    }

    [TestMethod]
    public void TheTilesFitTheirWindow()
    {
        Assert.IsTrue(TileMetrics.Choose("large", 50, 10, 10).Large);
        Assert.IsFalse(TileMetrics.Choose("normal", 1, 2000, 2000).Large);
        Assert.IsFalse(TileMetrics.Choose("auto", 1, 0, 0).Large);
        Assert.IsTrue(TileMetrics.Choose("auto", 3, 900, 600).Large);
        Assert.IsFalse(TileMetrics.Choose("auto", 30, 900, 600).Large);
        Assert.AreEqual(1, new TileMetrics(false).Columns(10));
    }

    /// <summary>The engine of a sandbox holds no group: nothing offers to make one or to take one over.</summary>
    [TestMethod]
    [DataRow(true)]
    [DataRow(false)]
    public async Task ADeviceThatMayHoldNoGroupOnlyJoins(bool holds)
    {
        void First(FakeEngine engine)
        {
            if (holds)
            {
                engine.Hello.Capabilities.Add("group.create");
            }
        }
        await With(new AppState { Revision = 1 }, async (app, _) =>
        {
            await app.Until("start.join");
            Assert.IsTrue(app.Has("start.invitation"));
            Assert.AreEqual((holds, holds), (app.Has("start.create"), app.Has("start.restore")));
        }, First);
        var state = Group(Of(2, "Phone"));
        state.Devices[0].Root = false;
        await With(state, async (app, _) =>
        {
            app.Settings.Advanced = true;
            await app.Go("settings");
            await app.Until("max-copy");
            Assert.AreEqual(holds, app.Has("move.open"));
        }, First);
    }
}
