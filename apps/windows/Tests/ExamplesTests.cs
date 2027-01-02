// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Model;
using Cbb.Screens;
using Google.Protobuf;
using What = Cbb.Api.V1.Screen.Types.Wait.Types.What;

namespace Cbb.Tests;

/// <summary>
/// Draws every example of the shared screens (docs/screens.md) with the
/// app's own views, in English and Russian: exactly the buttons that the
/// logic names are there, and those can be pressed that it says can.
/// </summary>
[TestClass]
public sealed class ExamplesTests
{
    /// <summary>What another part of the system shows on a phone: a computer has no such screens.</summary>
    private static readonly string[] s_elsewhere = [PS.Screen, SF.Screen];

    private static readonly string[] s_typed = [AD.Code, JN.Code, JI.Code, MV.KeySheet, MV.KeyCard, MV.EarlierSheet, MV.EarlierCard, SV.Link];

    /// <summary>
    /// Buttons that this app has nowhere: a computer's keyboard and pointer are
    /// at hand, so it pastes and acts by itself and no window asks another
    /// device to; files that came are saved without a press; and files are
    /// sent from the device's card or by dropping them.
    /// </summary>
    private static readonly string[] s_never = [DC.Paste, DC.Action, DC.ActionsOff, FL.Open, FL.Saved, FL.Photos, FL.Share, FL.Delete, FL.Close, FL.Send];

    /// <summary>CBB_EXAMPLES names the ones to draw while a view is worked on, as "dc-en"; all of them without it.</summary>
    private static bool Chosen(object[] one) => Environment.GetEnvironmentVariable("CBB_EXAMPLES") is not { Length: > 0 } which || which.Split(' ').Contains($"{one[0]}-{one[1]}");

    public static IEnumerable<object[]> Cases => Examples.Files.Where(f => !s_elsewhere.Contains(f.ToUpperInvariant())).SelectMany(f => new[] { new object[] { f, "en" }, [f, "ru"] }).Where(Chosen);

    /// <summary>The app's own library says what the example expects, so the app speaks the same Protobuf.</summary>
    [TestMethod]
    public void TheLibraryAgrees()
    {
        int seen = 0;
        foreach (var example in Examples.Files.SelectMany(Examples.Read))
        {
            using var library = new ScreenLibrary();
            foreach (var input in example.Begins)
            {
                Assert.IsNull(library.Take(input).Bug);
            }
            foreach (var step in example.Steps)
            {
                var output = library.Take(step.Input);
                Assert.IsNull(output.Bug, example.Name);
                if (step.Expected is { } expected)
                {
                    Assert.AreEqual(expected, output.Screens.Single(s => s.Name == expected.Name), $"{example.File}: {example.Name}");
                    seen++;
                }
            }
        }
        Assert.IsGreaterThan(400, seen);
    }

    [TestMethod]
    [DynamicData(nameof(Cases))]
    public Task EveryExample(string file, string language) => Desk.Run(async () =>
    {
        var examples = Examples.Read(file);
        string[] names = [.. examples.SelectMany(e => e.Steps).SelectMany(s => s.Expected?.Buttons.Select(b => b.Name) ?? []).Distinct()];
        List<string> wrong = [];
        int seen = 0;
        foreach (var (at, example) in examples.Index())
        {
            var (engine, screens) = (new FakeEngine(), new FakeScreens());
            using var library = new ScreenLibrary();
            using var app = new Shown(engine, screens, language: language);
            app.Model.Start();
            ulong revision = 0;
            async Task Give(ScreenInput input)
            {
                if (input.Event?.StateChanged is { } state)
                {
                    state = state.Clone();
                    (state.Revision, state.Engine) = (++revision, state.Engine ?? new EngineStatusResult { Group = state.Devices.Count > 0 ? "group" : "" });
                    if (state.View is null)
                    {
                        state.View = new DevicesViewResult();
                        state.View.Tiles.AddRange(state.Devices.Select(d => new Tile { Device = d.Id }));
                    }
                    engine.Says(state);
                }
                foreach (var screen in library.Take(input).Screens)
                {
                    screens.Shown[screen.Name] = screen;
                    if (screen.Name == LV.Screen)
                    {
                        continue;
                    }
                    if (screen.Device?.Device is { } about)
                    {
                        app.Model.Select(about.Key());
                    }
                    if (SheetOf(screen) is { } sheet && !app.Model.Sheets.Any(s => s.GetType() == sheet.GetType()))
                    {
                        app.Model.Open(sheet);
                    }
                    screens.Coming.Enqueue(screen);
                    engine.Say(new EngineSays.Came(new Event { Process = new ProcessState() }));
                }
            }
            foreach (var input in example.Begins)
            {
                await Give(input);
            }
            foreach (var (n, step) in example.Steps.Index())
            {
                await Give(step.Input);
                if (step.Expected is not { } screen)
                {
                    continue;
                }
                if (screen.Name == LV.Screen)
                {
                    if (!screen.Buttons.Any(b => b.Can) || screen.Problem is not null)
                    {
                        continue;
                    }
                    app.Model.Sheets.OfType<Sheet.Question>().ToList().ForEach(app.Model.Leave);
                    await app.Model.AskLeave();
                }
                await app.Now();
                string which = $"{file}-{language}-{at + 1:00}-{n + 1:00}";
                await Pictures.Take(app.Stage.Root, which);
                wrong.AddRange(Looked(app, screen, names).Concat(app.Nameless()).Select(w => $"{which}: {w}"));
                seen++;
            }
        }
        Assert.IsEmpty(wrong, string.Join("\n", wrong));
        Assert.IsGreaterThan(4, seen);
    });

    private static Sheet? SheetOf(Screen screen) => screen.Name switch
    {
        AD.Screen or IN.Screen or JN.Screen or JI.Screen => new Sheet.Join(screen.Name, camera: true),
        CR.Screen => new Sheet.Create(),
        MV.Screen => new Sheet.Move(),
        SV.Screen => new Sheet.Server(),
        WH.Screen => new Sheet.Why(),
        Cbb.Screens.GC.Screen => new Sheet.Copies(),
        _ => null,
    };

    /// <summary>What does not agree with the logic.</summary>
    private static IEnumerable<string> Looked(Shown app, Screen screen, string[] names)
    {
        names = [.. names.Where(n => n.StartsWith(screen.Name, StringComparison.Ordinal) && n != HM.Mute)];
        bool key = app.Model.NewKey is not null;
        foreach (string name in names)
        {
            if (name is CR.KeySaved or CR.KeySkip or CR.KeyCard or MV.NewKeySaved or MV.NewKeySkip or MV.NewKeyCard)
            {
                // The sheet of a new key asks before it says any of them, by buttons of its own.
                continue;
            }
            if (s_typed.Contains(name))
            {
                // It goes on with what the person types, and nothing is typed here.
                if (app.With(name).Any(Shown.Can) || (app.Has(name) && !screen.Has(name)))
                {
                    yield return name + " goes on with nothing typed";
                }
                continue;
            }
            if (name == MV.Device)
            {
                foreach (var row in screen.Move.Devices.Where(r => Shown.Can(app.The(name + "." + r.Device.Id.Hex())) != (screen.Can(name) && !r.Me)))
                {
                    yield return $"{name} of {row.Device.Name}: {!screen.Can(name)}";
                }
                continue;
            }
            var there = app.With(name == HM.Decline ? "question.no" : name);
            bool can = there.Any(Shown.Can);
            bool has = screen.Has(name) && !s_never.Contains(name);
            if (there.Count > 0 != has || can != (has && screen.Can(name)))
            {
                yield return $"{name} is there {there.Count} times, can {can}; the logic: {screen.Has(name)}, {screen.Can(name)}";
            }
        }
        if (key)
        {
            var (saved, skip, card) = screen.Name == MV.Screen ? (MV.NewKeySaved, MV.NewKeySkip, MV.NewKeyCard) : (CR.KeySaved, CR.KeySkip, CR.KeyCard);
            foreach (var (own, name) in new[] { (".done", saved), (".skip", skip), (".yubikey", card) })
            {
                if (Shown.Can(app.The(screen.Name + own)) != screen.Can(name))
                {
                    yield return $"{own} can: {!screen.Can(name)}";
                }
            }
        }
        // A sheet that is over is gone, and the window says why; files that did not save are a message of the window too.
        bool problem = screen.Problem is not null && screen.Create?.Step != CreateScreen.Types.Step.Over && screen.Name != FL.Screen;
        if (app.Has(screen.Name + ".problem") != problem)
        {
            yield return $"the problem is there: {!problem}";
        }
    }
}
