// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

using Cbb.Api.V1;
using Cbb.Engines;
using Cbb.Local;
using Cbb.Screens;
using static Cbb.Texts.Words;

namespace Cbb.Model;

/// <summary>
/// What the window and the icon of the notification area show, and what they
/// do: the state of the engine as it sends it (docs/api.md, "The app's
/// state"), the screens of the shared logic, and the sheets over the window.
/// Everything here runs on the window's thread.
/// </summary>
public sealed partial class AppModel
{
    private readonly IEngine _engine;
    private readonly ScreenLogic _logic;
    private readonly ISystem _system;
    private readonly Action<Action> _post;
    private readonly List<Sheet> _sheets = [];
    private readonly HashSet<string> _opening = [];

    /// <summary>How many times a defect of the logic closed the screens. After many they stay closed.</summary>
    private int _defects;

    /// <summary>The tries that did not reach the engine, one after the other.</summary>
    private int _gone;
    private bool _askingBug;

    /// <param name="post">Runs something on the window's thread, in the order given.</param>
    public AppModel(IEngine engine, IScreenFunction screens, ISystem system, AppSettings settings, Log log, Action<Action> post)
    {
        (_engine, _system, Settings, Log, _post) = (engine, system, settings, log, post);
        _logic = new ScreenLogic(screens, engine.Call, log.Write) { Changed = ScreenChanged, Broke = ScreensBroke };
        Tell = new Teller(settings, log);
    }

    public AppSettings Settings { get; }

    public Log Log { get; }

    public Teller Tell { get; }

    public ISystem System => _system;

    /// <summary>Something that shows changed.</summary>
    public event Action? Changed;

    /// <summary>The window is asked for, by a link, a notification or the first start without a group.</summary>
    public event Action? WindowAsked;

    /// <summary>What <c>engine.hello</c> said; null until the engine answered.</summary>
    public EngineHelloResult? Hello { get; private set; }

    /// <summary>This device may hold a group: make one, or take it over with its recovery key. The engine of a sandbox holds none.</summary>
    public bool MayHold => Hello?.Capabilities.Contains("group.create") == true;

    /// <summary>The state of the engine; null until it answered.</summary>
    public AppState? State { get; private set; }

    /// <summary>Why the engine is out of reach; null while it answers.</summary>
    public string? Problem { get; private set; }

    /// <summary>What came of the last action.</summary>
    public string? Message { get; private set; }

    /// <summary>An action runs, and no other begins.</summary>
    public bool Busy { get; private set; }

    /// <summary>What covers the window while a change of the whole of it runs, as "Leaving the group…".</summary>
    public string? Covering { get; private set; }

    /// <summary>The group was just made here: "+" is highlighted until it is pressed (CR6).</summary>
    public bool HighlightsAdd { get; private set; }

    public NewKey? NewKey { get; private set; }

    public IReadOnlyList<Sheet> Sheets => _sheets;

    /// <summary>The tiles in the order of the person, this device first.</summary>
    public IReadOnlyList<Shelf> Shelves { get; private set; } = [];

    /// <summary>Each device of the group once, in the order of the tiles.</summary>
    public IReadOnlyList<Device> Devices { get; private set; } = [];

    public bool CustomOrder { get; private set; }

    public bool InGroup => State?.Engine is { Group.Length: > 0 };

    public Device? This => Devices.FirstOrDefault(d => d.Self);

    public IEnumerable<Device> Others => Devices.Where(d => !d.Self);

    public bool IsRoot => This?.Root == true;

    public bool IsAdmin => This is { Root: true } or { Admin: true };

    /// <summary>The group is closed and this device still in it, so that the devices that were off learn it.</summary>
    public bool GroupClosed => InGroup && State!.Why.Any(w => w.Code == "group_closed");

    /// <summary>Leaving means closing: this is the main device of a group with other devices.</summary>
    public bool Closes => IsRoot && !GroupClosed && Others.Any();

    /// <summary>The version that the group passed around, when this device runs an older one; empty otherwise.</summary>
    public string Update => _system.UpdatesItself ? State?.Engine?.Update ?? "" : "";

    public Screen? Screen(string name) => _logic[name];

    private void Show() => Changed?.Invoke();

    // MARK: The engine

    public void Start() => _engine.Start(says => _post(() => Took(says)));

    private void Took(EngineSays says)
    {
        switch (says)
        {
            case EngineSays.Back:
                _gone = 0;
                _ = Back();
                break;
            case EngineSays.Gone gone:
                if (_gone++ == 0)
                {
                    _logic.EngineGone();
                }
                // A service that only starts again is back before that.
                if (State is null || _gone >= 3)
                {
                    // Said again after every try, and logged once.
                    Problem = Tell.Error(gone.Why ?? new ServiceAway(ServiceAway.Reason.Broken, "the connection ended"), log: Problem is null);
                }
                break;
            case EngineSays.Came { Event: { } e }:
                if (e.StateChanged is { } state)
                {
                    Take(state);
                }
                else
                {
                    _logic.Event(e);
                }
                break;
            default:
                break;
        }
        Show();
    }

    private async Task Back()
    {
        await Refresh();
        // The screens go on with the state of now.
        _logic.EngineBack();
        await OpenFiles();
        Show();
    }

    /// <summary>Reads the whole state anew: when the engine is there again, and after an action.</summary>
    public async Task Refresh()
    {
        try
        {
            Hello = await _engine.Ask(new Request { EngineHello = new EngineHello() }, r => r.EngineHello);
            var state = await _engine.Ask(new Request { StateGet = new StateGet() }, r => r.State);
            if (State is { } shown && shown.Epoch == state.Epoch && shown.Revision == state.Revision)
            {
                Problem = null;
            }
            Take(state);
            Problem = null;
        }
        catch (Exception e)
        {
            Problem = Tell.Error(e);
        }
        Show();
    }

    /// <summary>Shows a revision of the state; one older than the shown is dropped.</summary>
    private void Take(AppState state)
    {
        if (Hello is null || (State is { } shown && shown.Epoch == state.Epoch && shown.Revision > state.Revision))
        {
            return;
        }
        bool first = State is null;
        string? was = State?.Engine?.Group;
        State = state;
        _logic.Event(new Event { StateChanged = state });
        Arranged(InGroup ? state.View ?? new DevicesViewResult() : new DevicesViewResult(), InGroup ? state.Devices : []);
        if (_failedIn is { } then && then != Situation)
        {
            // A refusal says how things stood, as before the internet was on.
            (Message, _failedIn) = (null, null);
        }
        _ = Stay();
        Follow();
        NotifyRefusals();
        if (state.Engine?.Bug == true && !_askingBug && !_sheets.OfType<Sheet.Bug>().Any())
        {
            _ = AskBug();
        }
        if (first && !InGroup)
        {
            WindowAsked?.Invoke();
        }
        if (was is { Length: > 0 } && !InGroup)
        {
            // What belongs to the group goes with it.
            CloseWhere(s => s is Sheet.Settings or Sheet.Server or Sheet.Copies or Sheet.Why);
        }
        OpenWaitingLink();
        Show();
    }

    private void Arranged(DevicesViewResult view, IEnumerable<Device> devices)
    {
        Shelves = Model.Shelves.Of(view, devices);
        Devices = [.. Shelves.Flat()];
        CustomOrder = view.Custom;
    }

    // MARK: The screens

    /// <summary>Hands the press of a button to the logic, and returns once the engine answered all that followed.</summary>
    public async Task Press(string screen, string button, Action<ScreenPress>? with = null)
    {
        if (Screen(screen)?.Can(button) == true)
        {
            await _logic.Press(screen, button, with);
        }
    }

    /// <summary>The same for a press whose outcome shows in the screen, so that the last message goes.</summary>
    public Task Say(string screen, string button, Action<ScreenPress>? with = null)
    {
        Message = null;
        Show();
        return Press(screen, button, with);
    }

    /// <summary>Why the last step of a screen did not work, in the app's words.</summary>
    public string? ProblemOf(Screen? screen)
    {
        if (screen?.Problem is not { } problem)
        {
            return null;
        }
        string? text = screen.Name == DC.Screen && problem.Code == "api/args" ? T("A name has 1 to 64 characters.")
            : problem.Code.StartsWith("command/", StringComparison.Ordinal)
                ? Told.Command(screen.Device?.Stays == true ? "stays" : problem.Code["command/".Length..], About(screen))
                : null;
        // The logic wrote the cause into the log.
        return Tell.Shown(text ?? Told.Error(problem), EngineError.Tell(problem));
    }

    /// <summary>Why files did not go to this device.</summary>
    public string ProblemOf(Error problem, string device) => Tell.Shown(
        problem.Code.StartsWith("command/", StringComparison.Ordinal) ? Told.Command(problem.Code["command/".Length..], device) : Told.Error(problem),
        EngineError.Tell(problem));

    /// <summary>The name of the device that the screen is about.</summary>
    public static string About(Screen screen) => screen.Device?.Device?.Shown() ?? screen.Paste?.Device?.Name ?? "";

    private async Task OpenScreen(ScreenOpen open)
    {
        _opening.Add(open.Screen);
        try
        {
            await _logic.Open(open);
        }
        finally
        {
            _opening.Remove(open.Screen);
        }
    }

    private void ScreenChanged(string name)
    {
        if (Screen(name) is { } screen)
        {
            switch (name)
            {
                case AD.Screen or IN.Screen or JN.Screen or JI.Screen:
                    JoiningChanged(screen);
                    break;
                case CR.Screen:
                    CreateChanged(screen);
                    break;
                case MV.Screen:
                    MoveChanged(screen);
                    break;
                case LV.Screen:
                    LeaveChanged(screen);
                    break;
                case HM.Screen when screen.Home is { } home:
                    if (home.Agreed)
                    {
                        Settings.AgreedInternet = true;
                    }
                    AskInternet(home.Asks);
                    break;
                case NT.Screen when screen.Notices is { } notices:
                    Settings.ClosedNotices = [.. notices.Closed];
                    break;
                case WH.Screen when screen.Why?.Over == true:
                    CloseWhere(s => s is Sheet.Why);
                    break;
                case FL.Screen:
                    FilesChanged(screen);
                    break;
                default:
                    break;
            }
            if (screen.Now.Length > 0)
            {
                // The person pressed it already, by what they gave before.
                _ = Press(name, screen.Now);
            }
        }
        Show();
    }

    /// <summary>A defect of the shared logic closed its screens: what shows them goes, and the person reads why.</summary>
    private void ScreensBroke(Error why)
    {
        _defects++;
        foreach (var sheet in _sheets.Where(s => s.Opens is not null).ToList())
        {
            _sheets.Remove(sheet);
        }
        (Covering, NewKey, _openDevice) = (null, null, null);
        Message = Tell.Shown(Told.Error(why), EngineError.Tell(why));
        if (_defects < 10)
        {
            _ = OpenFiles();
            _ = Stay();
            Follow();
        }
        Show();
    }

    /// <summary>HM and NT are open for as long as this device is in a group; what the person said in them once the app keeps.</summary>
    private async Task Stay()
    {
        foreach (string name in (string[])[HM.Screen, NT.Screen])
        {
            if (!InGroup)
            {
                if (Screen(name) is not null)
                {
                    await _logic.Close(name);
                }
            }
            else if (Screen(name) is null && !_opening.Contains(name) && _defects < 10)
            {
                var open = new ScreenOpen { Screen = name, Agreed = Settings.AgreedInternet };
                open.Closed.AddRange(Settings.ClosedNotices);
                await OpenScreen(open);
            }
        }
    }

    /// <summary>The question before this device syncs over the internet for the first time (HM8), over whatever screen asked for it.</summary>
    private void AskInternet(bool asks)
    {
        var shown = _sheets.OfType<Sheet.Question>().FirstOrDefault(q => q.Id == HM.Agree);
        if (asks && shown is null)
        {
            CloseWhere(s => s is Sheet.Why);
            Ask(new Sheet.Question(HM.Agree, T("Turn sync over the internet on?"), T("Turn on"), typed => _ = Say(HM.Screen, HM.Agree))
            {
                Text = T("When this device is not on the local network, it syncs through the group's server, encrypted end to end."),
                Declined = () => _ = Say(HM.Screen, HM.Decline),
            });
            WindowAsked?.Invoke();
        }
        else if (!asks && shown is not null)
        {
            _sheets.Remove(shown);
        }
    }

    // MARK: The sheets

    public void Open(Sheet sheet)
    {
        if (sheet is Sheet.Join or Sheet.JoinNotice)
        {
            CloseWhere(s => s is Sheet.Join or Sheet.JoinNotice);
        }
        if (sheet is Sheet.Join { Screen: AD.Screen or IN.Screen })
        {
            HighlightsAdd = false;
        }
        // One of a kind: two would share a screen of the logic.
        CloseWhere(s => sheet is not Sheet.Question && s.GetType() == sheet.GetType());
        if (sheet.Opens is not null)
        {
            Message = null;
        }
        _sheets.Add(sheet);
        Show();
        if (sheet.Opens is { } open)
        {
            _ = OpenOf(sheet, open);
        }
    }

    private async Task OpenOf(Sheet sheet, ScreenOpen open)
    {
        await OpenScreen(open);
        if (sheet is Sheet.Join { Code: { } code } join && _sheets.Contains(sheet))
        {
            await Press(join.Screen, join.CodeButton, p => p.Code = code);
        }
        Show();
    }

    public void Ask(Sheet.Question question) => Open(question);

    /// <summary>The person said yes to a question, with what they typed.</summary>
    public void Answer(Sheet.Question question, string typed = "")
    {
        if (_sheets.Remove(question))
        {
            Show();
            question.Do(typed);
        }
    }

    /// <summary>The person leaves a sheet; one that may not be left now stays.</summary>
    public void Leave(Sheet sheet)
    {
        if (!MayLeave(sheet) || !_sheets.Contains(sheet))
        {
            return;
        }
        if (sheet is Sheet.Question question)
        {
            _sheets.Remove(sheet);
            Show();
            question.Declined();
            return;
        }
        if (sheet is Sheet.Bug)
        {
            _ = AnswerBug(allow: false, always: false);
        }
        Close(sheet);
    }

    public bool MayLeave(Sheet sheet) => sheet switch
    {
        // A recovery key goes only with the person's word that it is kept.
        Sheet.Create => NewKey is null && Screen(CR.Screen)?.Can(CR.Cancel) != false,
        Sheet.Move => Screen(MV.Screen)?.Can(MV.Cancel) != false,
        _ => true,
    };

    private void Close(Sheet sheet)
    {
        if (!_sheets.Remove(sheet))
        {
            return;
        }
        if (sheet is Sheet.Create or Sheet.Move)
        {
            NewKey = null;
        }
        if (sheet.Opens is { } open)
        {
            _ = _logic.Close(open.Screen);
        }
        Show();
    }

    private void CloseWhere(Func<Sheet, bool> which) => _sheets.Where(which).ToList().ForEach(Close);

    // MARK: A device

    private string? _chosen, _openDevice;

    /// <summary>
    /// The device whose card shows: the one chosen last while it is in the
    /// group, else this one.
    /// </summary>
    public string? Selected => Devices.Any(d => d.Key() == _chosen) ? _chosen : This?.Key();

    public void Select(string device)
    {
        _chosen = device;
        Follow();
        Show();
    }

    /// <summary>DC is open for the selected device.</summary>
    private void Follow()
    {
        string? id = InGroup ? Selected : null;
        if (id == _openDevice)
        {
            return;
        }
        _openDevice = id;
        _ = id is null ? _logic.Close(DC.Screen) : OpenScreen(new ScreenOpen { Screen = DC.Screen, Device = Model.Devices.Bytes(id) });
    }

    /// <summary>Mutes a device from its tile, for so long, 0 for until it is unmuted, or unmutes it (HM11).</summary>
    public Task Mute(string device, bool on, ulong forMs = 0) => Press(HM.Screen, HM.Mute, p => p.Mute = new ScreenPress.Types.Mute
    {
        Device = Model.Devices.Bytes(device), On = on, ForMs = forMs,
    });

    public void Arrange(DevicesArrange change) => _ = ArrangeNow(change);

    private async Task ArrangeNow(DevicesArrange change)
    {
        try
        {
            var view = await _engine.Ask(new Request { DevicesArrange = change }, r => r.DevicesView);
            Arranged(view, State?.Devices ?? []);
        }
        catch (Exception e)
        {
            Message = Tell.Error(e, T("The tiles stay as they were: that change does not fit."));
        }
        Show();
    }

    // MARK: Files for another device (FL)

    private async Task OpenFiles()
    {
        if (Screen(FL.Screen) is null && !_opening.Contains(FL.Screen))
        {
            await OpenScreen(new ScreenOpen { Screen = FL.Screen });
        }
    }

    /// <summary>Lets the person choose files for the device (DC8).</summary>
    public async Task PickFor(string device, bool folder = false)
    {
        var files = await _system.PickFiles(folder);
        if (files.Count > 0)
        {
            await Send(files, device);
        }
    }

    /// <summary>Sends files and folders to a device (FL10).</summary>
    public async Task Send(IReadOnlyList<string> paths, string device)
    {
        Message = null;
        try
        {
            var files = new ScreenFiles { Device = Model.Devices.Bytes(device) };
            files.Parts.AddRange((await Task.Run(() => new FileTree(paths))).Parts);
            await Press(FL.Screen, FL.Send, p => p.Files = files);
        }
        catch (Exception e)
        {
            Message = Tell.Error(e);
        }
        Show();
    }

    private bool _saving;

    /// <summary>The files that did not save: they wait for the app to start again, not for the next try.</summary>
    private readonly HashSet<Google.Protobuf.ByteString> _unsaved = [];

    /// <summary>
    /// The engine inside the app leaves files that came to the app, which puts
    /// them into Downloads at once; the service does that by itself.
    /// </summary>
    private void FilesChanged(Screen screen)
    {
        if (!_saving && Hello?.Place == "inapp" && screen.Can(FL.Open) && screen.Files?.Came.FirstOrDefault(c => !_unsaved.Contains(c.Id)) is { } came)
        {
            _ = Save(came);
        }
    }

    private async Task Save(FilesScreen.Types.Came came)
    {
        _saving = true;
        string folder = Path.Combine(_system.Incoming, Guid.NewGuid().ToString("N"));
        try
        {
            Directory.CreateDirectory(folder);
            // The engine makes the folder for the files itself.
            await Press(FL.Screen, FL.Open, p => p.Media = new ClipMedia { Copy = came.Id, Into = Path.Combine(folder, "files") });
            if (Screen(FL.Screen)?.Files?.Opened is not { } opened || opened.Id != came.Id)
            {
                throw new EngineError("clip/save", Error.Types.Kind.Failed, "The files did not open.", ProblemOf(Screen(FL.Screen)) ?? "");
            }
            var names = await Task.Run(() => Downloads.Take(opened.Parts, _system.Downloads));
            await Press(FL.Screen, FL.Delete);
            Message = T("Files from %@", came.Origin.Shown()) + "\n" + List(names);
        }
        catch (Exception e)
        {
            _unsaved.Add(came.Id);
            Message = Tell.Error(e is EngineError ? e : new EngineError("clip/save", Error.Types.Kind.Failed, "The files did not save.", e.ToString()));
            await Press(FL.Screen, FL.Close);
        }
        _saving = false;
        try
        {
            Directory.Delete(folder, recursive: true);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            Log.Write("the folder of files that came stays: " + e.Message);
        }
        Show();
        if (Screen(FL.Screen) is { } now)
        {
            FilesChanged(now);
        }
    }

    // MARK: Changes of the group and of this device

    /// <summary>How things stood when the last action failed, while its message shows.</summary>
    private string? _failedIn;

    private string Situation => string.Join(",", State?.Why.Select(w => w.Code) ?? []) + "|" + State?.Internet?.On + State?.Internet?.Server?.Connected;

    /// <summary>Runs a change and says what came of it; true once it is done.</summary>
    private async Task<bool> Act(Func<Task<string?>> work)
    {
        if (Busy)
        {
            return false;
        }
        (Busy, _failedIn) = (true, null);
        Show();
        bool done = false;
        try
        {
            Message = await work();
            done = true;
        }
        catch (CancelledByPerson)
        {
            Message = null;
        }
        catch (Exception e)
        {
            Message = Tell.Error(e);
            _failedIn = Situation;
        }
        Busy = false;
        await Refresh();
        return done;
    }

    private Task<bool> Change(Request request, string? done = null) => Act(async () =>
    {
        await _engine.Call(request);
        return done;
    });

    private static string Saved => T("Saved. Every device of the group follows it.");

    /// <summary>How long a copy and a secret live in the group; null keeps one as it is.</summary>
    public Task SetLifetimes(ulong? copyMs, ulong? secretMs)
    {
        var l = new GroupLifetimes();
        if (copyMs is { } c)
        {
            l.CopyMs = c;
        }
        if (secretMs is { } s)
        {
            l.SecretMs = s;
        }
        return Change(new Request { GroupLifetimes = l }, Saved);
    }

    /// <summary>Requires attestation of the keys of the main device and the admins, or not.</summary>
    public Task SetAttestation(bool on) =>
        Change(new Request { GroupKeyLevel = new GroupKeyLevel { Level = on ? KeyLevel.KeyProven : KeyLevel.KeyHardware } }, Saved);

    /// <summary>Lets the devices that admins bring in without the question here, or not.</summary>
    public Task SetAdminsAlone(bool on) => Change(new Request { AdminsAlone = new AdminsAlone { On = on } }, Saved);

    /// <summary>Paste from other devices; what is not given stays.</summary>
    public async Task SetPaste(bool on, bool? enter = null, bool? console = null)
    {
        var p = State?.Engine?.Paste?.Clone() ?? new ComputerPasteReceive();
        (p.On, p.Enter, p.Console) = (on, enter ?? p.Enter, console ?? p.Console);
        if (await Change(new Request { ComputerPasteReceive = p }))
        {
            AllowEnter(new PasteConsent(on && p.Enter, on && p.NoLockCheck));
        }
    }

    /// <summary>Enter needs the person's own word in their session beside the service's switch.</summary>
    private void AllowEnter(PasteConsent consent)
    {
        try
        {
            _system.AllowEnter(consent);
        }
        catch (Exception e)
        {
            Message = Tell.Error(new SaidError(
                T("Enter and line breaks stay off: this computer did not save your choice. Turn them on again in Settings."), e.ToString()));
            Show();
        }
    }

    /// <summary>The settings of the engine, after it took the change.</summary>
    public Task<Api.V1.Settings> EngineSettings(SettingsSet? change = null) =>
        _engine.Ask(change is null ? new Request { SettingsGet = new SettingsGet() } : new Request { SettingsSet = change }, r => r.Settings);

    /// <summary>Installs the newest release of the group. The new app opens by itself.</summary>
    public Task InstallUpdate() => Act(async () =>
    {
        await _system.Update();
        return T("CBB is updated.");
    });

    // MARK: The refusals

    /// <summary>What Allow turns on for a command that this computer refused; nothing for one that the app cannot turn on.</summary>
    public static bool MayAllow(string why) => why is "paste_off" or "enter_off" or "console_off";

    public Task Allow(string why) => why switch
    {
        "paste_off" => SetPaste(true),
        "enter_off" => SetPaste(true, enter: true),
        "console_off" => SetPaste(true, console: true),
        _ => Task.CompletedTask,
    };

    public Dictionary<string, string> Names => Devices.ToDictionary(d => d.Key(), d => d.Shown());

    /// <summary>A refusal that was no notification yet becomes one, since it needs the person. Nothing else of the app is a notification.</summary>
    private void NotifyRefusals()
    {
        var refused = (InGroup ? State!.Notices : []).Where(n => n.Kind == "refused").ToList();
        var shown = Settings.NotifiedRefusals;
        string[] gone = [.. shown.Except(refused.Select(n => n.Id))];
        var fresh = refused.Where(n => !shown.Contains(n.Id)).ToList();
        if (gone.Length == 0 && fresh.Count == 0)
        {
            return;
        }
        Settings.NotifiedRefusals = [.. refused.Select(n => n.Id)];
        _system.TakeBack(gone);
        fresh.ForEach(n => _system.Notify(n, Told.Refused(n, Names), MayAllow(n.Args.GetValueOrDefault("why", ""))));
    }

    // MARK: What broke in the engine

    /// <summary>
    /// Reads the report of the engine's panic before its last start
    /// (docs/core-api.md, "Bug reports"). With the error details on the message
    /// shows what broke and nothing is asked; without them the window asks,
    /// unless the core says to send or to skip it.
    /// </summary>
    private async Task AskBug()
    {
        _askingBug = true;
        try
        {
            var bug = await _engine.Ask(new Request { EngineBug = new EngineBug() }, r => r.EngineBug);
            if (bug.Report.Length == 0)
            {
                return;
            }
            Log.Write("the engine broke and started again: " + bug.Details);
            if (!Tell.Details && bug.Action == "ask")
            {
                Open(new Sheet.Bug(bug));
                return;
            }
            if (Tell.Details)
            {
                Message = Tell.Shown(T("Something in CBB broke. It started again."), bug.Details);
            }
            await AnswerBug(allow: false, always: false);
        }
        catch (Exception e)
        {
            Log.Write("the bug report: " + e);
        }
        finally
        {
            _askingBug = false;
            Show();
        }
    }

    public async Task AnswerBug(bool allow, bool always)
    {
        _sheets.RemoveAll(s => s is Sheet.Bug);
        Show();
        try
        {
            await _engine.Call(new Request { EngineBugAnswer = new EngineBugAnswer { Allow = allow, Always = always } });
        }
        catch (Exception e)
        {
            Message = Tell.Error(e);
            Show();
        }
    }

    /// <summary>The window says what came of something that it did itself, such as printing.</summary>
    public void Says(string? text)
    {
        Message = text;
        Show();
    }

    /// <summary>The window shows a choice of the person's settings at once.</summary>
    public void SettingsChanged() => Show();
}

/// <summary>
/// What the person reads of an error. It is logged with its cause; the cause
/// shows too while the error details are on: in a debug build, or where
/// Settings or <c>CBB_DEBUG</c> say so.
/// </summary>
public sealed class Teller(AppSettings settings, Log log)
{
    public bool Details
    {
        get => settings.ErrorDetails ?? Environment.GetEnvironmentVariable("CBB_DEBUG") switch { "1" => true, "0" => false, _ => s_debug };
        set => settings.ErrorDetails = value;
    }

#if DEBUG
    private static readonly bool s_debug = true;
#else
    private static readonly bool s_debug = false;
#endif

    public string Error(Exception e, string? words = null, bool log = true)
    {
        var (text, cause) = Told.Of(e);
        if (log)
        {
            Log(text, cause);
        }
        return Shown(words ?? text, cause);
    }

    private void Log(string text, string cause) => log.Write(text + "\n" + cause);

    public string Shown(string text, string cause) => Details && cause.Length > 0 ? text + "\n\n" + cause : text;
}
