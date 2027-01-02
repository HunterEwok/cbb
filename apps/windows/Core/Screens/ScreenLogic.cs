// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using System.Runtime.InteropServices;
using System.Security.Cryptography;
using Cbb.Api.V1;
using Cbb.Engines;
using Google.Protobuf;
using Collector = System.GC;

namespace Cbb.Screens;

/// <summary>The one function of the shared logic: an input goes in, an output comes out.</summary>
public interface IScreenFunction
{
    ScreenOutput Take(ScreenInput input);
}

/// <summary>
/// The shared logic of the screens (docs/screens.md): it gets what the person
/// presses and what the engine says, sends the engine what follows, and has
/// the screens as they stand. Everything here runs on the window's thread.
/// </summary>
public sealed class ScreenLogic(IScreenFunction function, Func<Request, Task<Response>> send, Action<string> log)
{
    private readonly Dictionary<string, Screen> _screens = [];

    /// <summary>The open screens, by their names.</summary>
    public IReadOnlyDictionary<string, Screen> Screens => _screens;

    /// <summary>Runs after a screen changed, with its name.</summary>
    public Action<string> Changed { get; set; } = _ => { };

    /// <summary>Runs after a defect of the logic, which closed every screen: the app says so.</summary>
    public Action<Error> Broke { get; set; } = _ => { };

    public Screen? this[string name] => _screens.GetValueOrDefault(name);

    public Task Open(ScreenOpen open)
    {
        _screens.Remove(open.Screen);
        return Take(new ScreenInput { Open = open });
    }

    /// <summary>
    /// Hands the press of a button on, and returns once the engine answered
    /// all that followed from it.
    /// </summary>
    public Task Press(string screen, string button, Action<ScreenPress>? with = null)
    {
        if (this[screen] is not { } shown)
        {
            return Task.CompletedTask;
        }
        var press = new ScreenPress { Screen = screen, Version = shown.Version, Button = button };
        with?.Invoke(press);
        return Take(new ScreenInput { Press = press });
    }

    /// <summary>The person left the screen.</summary>
    public Task Close(string screen)
    {
        _screens.Remove(screen);
        return Take(new ScreenInput { Close = new ScreenClose { Screen = screen } });
    }

    /// <summary>An event of the engine, in the order they came.</summary>
    public void Event(Event e)
    {
        if (e.EventCase is Api.V1.Event.EventOneofCase.Process or Api.V1.Event.EventOneofCase.StateChanged
            or Api.V1.Event.EventOneofCase.ClipFilesArrived or Api.V1.Event.EventOneofCase.ClipFilesMoving)
        {
            Later(new ScreenInput { Event = e });
        }
    }

    /// <summary>The engine is out of reach, and is there again. What the app knows of its state goes in before the second.</summary>
    public void EngineGone() => Later(new ScreenInput { EngineGone = new ScreenInput.Types.EngineGone() });

    public void EngineBack() => Later(new ScreenInput { EngineBack = new ScreenInput.Types.EngineBack() });

    /// <summary>Takes the input at once, and sends what follows in its own time.</summary>
    private void Later(ScreenInput input)
    {
        var requests = Given(input);
        if (requests.Count > 0)
        {
            _ = Ask(requests);
        }
    }

    private Task Take(ScreenInput input) => Ask(Given(input));

    private async Task Ask(IReadOnlyList<Request> requests)
    {
        foreach (var request in requests)
        {
            ulong id = request.Id;
            Response answer;
            try
            {
                answer = (await send(request)).Clone();
            }
            catch (EngineError e)
            {
                answer = new Response { Error = e.Error };
            }
            catch (CancelledByPerson)
            {
                answer = new Response
                {
                    Error = new Error
                    {
                        Code = "owner/declined", Kind = Error.Types.Kind.Refused,
                        Message = "You did not confirm it, so nothing changed.",
                    },
                };
            }
            catch (Exception e)
            {
                // The way to the engine, not the engine.
                answer = new Response
                {
                    Error = new Error
                    {
                        Code = "host/unreachable", Kind = Error.Types.Kind.Failed,
                        Message = "CBB did not answer. Try again.", Details = e.ToString(),
                    },
                };
            }
            answer.Id = id;
            await Take(new ScreenInput { Answer = answer });
        }
    }

    private IReadOnlyList<Request> Given(ScreenInput input)
    {
        var output = function.Take(input);
        if (output.Bug is { } bug)
        {
            log("the screens: " + EngineError.Tell(bug));
            var open = _screens.Keys.ToList();
            _screens.Clear();
            open.ForEach(Changed);
            Broke(bug);
        }
        foreach (var screen in output.Screens)
        {
            foreach (var (_, problem) in Problems(screen).Except(Problems(this[screen.Name])))
            {
                log($"{screen.Name}: {EngineError.Tell(problem)}");
            }
            _screens[screen.Name] = screen;
            Changed(screen.Name);
        }
        return output.Requests;
    }

    /// <summary>What the screen shows as not done: of its last step, and of each lot of files that did not go.</summary>
    private static IEnumerable<(ulong Lot, Error Problem)> Problems(Screen? screen)
    {
        if (screen?.Problem is { } last)
        {
            yield return (0, last);
        }
        foreach (var lot in screen?.Files?.Going ?? [])
        {
            if (lot.Problem is { } problem)
            {
                yield return (lot.Number, problem);
            }
        }
    }
}

/// <summary>What a view reads of a screen.</summary>
public static class ScreenReads
{
    /// <summary>The button, where the screen has it.</summary>
    public static Screen.Types.Button? Button(this Screen screen, string name) => screen.Buttons.FirstOrDefault(b => b.Name == name);

    public static bool Has(this Screen screen, string name) => screen.Button(name) is not null;

    public static bool Can(this Screen screen, string name) => screen.Button(name)?.Can == true;

    /// <summary>What the screen waits for; nothing when it waits for the person.</summary>
    public static Screen.Types.Wait.Types.What Waits(this Screen screen) => screen.Wait?.What ?? Screen.Types.Wait.Types.What.Unspecified;
}

/// <summary>
/// The functions of the shared logic in the app's library. Their bytes may
/// have a key of the group, so none stay.
/// </summary>
public sealed unsafe partial class ScreenLibrary : IScreenFunction, IDisposable
{
    private nint _screens = cbb_screens_new();

    public ScreenOutput Take(ScreenInput input)
    {
        ObjectDisposedException.ThrowIf(_screens == 0, this);
        // Pinned, so that the collector leaves no copy behind.
        byte[] bytes = Collector.AllocateUninitializedArray<byte>(input.CalculateSize(), pinned: true);
        try
        {
            input.WriteTo(bytes.AsSpan());
            fixed (byte* p = bytes)
            {
                byte* output = cbb_screens_take(_screens, p, (nuint)bytes.Length, out nuint length);
                try
                {
                    return ScreenOutput.Parser.ParseFrom(new ReadOnlySpan<byte>(output, (int)length));
                }
                finally
                {
                    cbb_screens_done(output, length);
                }
            }
        }
        catch (InvalidProtocolBufferException e)
        {
            return new ScreenOutput
            {
                Bug = new Error { Code = "screens/bytes", Kind = Error.Types.Kind.Bug, Message = "The screens' bytes do not read.", Details = e.ToString() },
            };
        }
        finally
        {
            CryptographicOperations.ZeroMemory(bytes);
        }
    }

    public void Dispose()
    {
        cbb_screens_free(_screens);
        _screens = 0;
        Collector.SuppressFinalize(this);
    }

    [LibraryImport(Native.Core)]
    private static partial nint cbb_screens_new();

    [LibraryImport(Native.Core)]
    private static partial void cbb_screens_free(nint screens);

    [LibraryImport(Native.Core)]
    private static partial byte* cbb_screens_take(nint screens, byte* input, nuint length, out nuint outputLength);

    [LibraryImport(Native.Core)]
    private static partial void cbb_screens_done(byte* output, nuint length);
}
