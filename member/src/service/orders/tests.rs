// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

use cbb_api::v1::command_send::{self, Paste};

use super::super::world::World;
use cbb_core::refusal as reasons;

use super::*;

/// The device numbered n, which sends a command. The limits count each
/// device's by itself, so a test sends each from another one.
fn sender(n: u8) -> Commander {
    Commander {
        device: api::DeviceRef { id: vec![n; 32], name: "phone".into() },
        host: false,
        kind: api::DeviceKind::Phone,
    }
}

fn paste(text: &str) -> Paste {
    Paste { what: Some(What::Text(text.into())), ..Default::default() }
}

/// A command's end as a test compares it: the engine's code, empty for
/// done, and the target's own reason.
fn end(r: Result<(), api::Error>) -> (String, String) {
    r.map_or_else(|e| (e.code, e.details), |()| Default::default())
}

/// The code of a refusal for the catalogue's word.
fn refusal(word: &str) -> String {
    format!("command/{word}")
}

/// What a paste target was handed: text, method, enter, kind, sender's name,
/// and whether a grant for the keys came with it.
type Handed = (String, String, bool, String, String, bool);

/// Answers every paste with `status`, `reason` and the catalogue's `word`;
/// with no reason it hangs up instead.
fn pastes(
    rx: Receiver<ToWatcher>,
    status: &'static str,
    reason: Option<&'static str>,
    word: &'static str,
) -> JoinHandle<Vec<Handed>> {
    std::thread::spawn(move || {
        let mut got = Vec::new();
        while let Ok(ToWatcher::Inject(i)) = rx.recv() {
            got.push((i.text, i.method, i.enter, i.kind, i.name, !i.keys.is_empty()));
            if let Some(r) = reason {
                let _ = i.done.send(Ended { status: status.into(), reason: r.into(), why: word.into() });
            }
        }
        got
    })
}

/// A quick action goes to CBB's agent in the user's session, and the first
/// agent that answers decides (docs/protocol.md, section 15): nobody
/// signed in, or nobody at the screen, refuses it; an agent's refusal
/// stays a refusal, its failure a failure, and an agent that cannot take
/// it leaves it to the next one.
#[test]
fn a_quick_action_runs_in_the_session_of_an_agent() {
    let w = World::alone("act");
    let cmd = vec!["true".to_string()];
    let mut set = actions::load(&w.dir).unwrap();
    set.set(actions::Action {
        name: "backup".into(),
        on: true,
        any_key: true,
        command: cmd.clone(),
        ..Default::default()
    });
    set.set(actions::Action { name: "off".into(), command: cmd.clone(), ..Default::default() });
    actions::save(&w.dir, &set).unwrap();
    let mut n = 0;
    let mut act = |name: &str| {
        n += 1;
        let c = Command::Action(command_send::Action { id: name.into() });
        end(w.svc.carry_out(&sender(n), c))
    };
    // An agent that answers every action with status and reason, and keeps
    // what it was asked.
    let answers = |rx: Receiver<ToWatcher>, status: &'static str, reason: &'static str| {
        std::thread::spawn(move || {
            let mut asked = Vec::new();
            while let Ok(ToWatcher::Act(a)) = rx.recv() {
                asked.push((a.name, a.command));
                let _ = a.done.send(Ended { status: status.into(), reason: reason.into(), ..Default::default() });
            }
            asked
        })
    };

    assert_eq!(act("nothing").0, refusal(reasons::ACTION_MISSING));
    assert_eq!(act("off").0, refusal(reasons::ACTION_OFF));
    assert!(act("backup").1.contains("nobody is signed in"));
    // An agent whose user nobody knows is at no screen.
    let _unknown = w.agent(None, 1);
    let (code, reason) = act("backup");
    assert!(code == "command/refused" && reason.contains("not signed in at the screen"), "{code}: {reason}");

    // An agent that cannot take more is passed over: with no other, the
    // agent is busy.
    let full = w.agent(Some(0), 0);
    let (code, reason) = act("backup");
    assert!(code == "command/failed" && reason.contains("busy"), "{code}: {reason}");
    drop(full);
    w.clear_watchers();

    // Two agents that fail say so once.
    let a = answers(w.agent(Some(0), 1), "failed", "no display");
    let b = answers(w.agent(Some(0), 1), "failed", "no display");
    assert_eq!(act("backup"), ("command/failed".into(), "no display".into()));
    w.clear_watchers();
    assert_eq!(a.join().unwrap(), [("backup".to_string(), cmd.clone())]);
    assert_eq!(b.join().unwrap().len(), 1);

    // A refusal decides at once; so does a run.
    let r = answers(w.agent(Some(0), 1), "refused", "the user said no");
    assert_eq!(act("backup"), ("command/refused".into(), "the user said no".into()));
    w.clear_watchers();
    r.join().unwrap();
    let ok = answers(w.agent(Some(0), 1), "done", "");
    assert_eq!(act("backup"), Default::default());
    // At most one a second from one device.
    let again = Command::Action(command_send::Action { id: "backup".into() });
    assert_eq!(end(w.svc.carry_out(&sender(100), again.clone())), Default::default());
    assert_eq!(end(w.svc.carry_out(&sender(100), again)).0, refusal(reasons::TOO_MANY));
    w.clear_watchers();
    assert_eq!(ok.join().unwrap(), vec![("backup".to_string(), cmd); 2]);

    let log = actions::read_log(&w.dir).unwrap();
    assert_eq!(log.iter().filter(|e| e.result == "done").count(), 2);
    assert!(log.iter().all(|e| e.name == "phone" && e.by.len() == 64), "each is kept with its sender");
}

/// A remote paste goes to the paste targets here, a desktop session first,
/// then tmux, then a console where its user allowed consoles, until one
/// pastes it; the words of a refusal are those of docs/reference/errors.md,
/// "Refused commands".
#[test]
fn a_remote_paste_goes_to_the_targets_in_their_order() {
    let w = World::alone("inject");
    let on = remotepaste::Settings { on: true, ..Default::default() };
    remotepaste::save(&w.dir, on).unwrap();
    let mut n = 0;
    let mut send = |p: Paste| {
        n += 1;
        end(w.svc.carry_out(&sender(n), Command::Paste(p)))
    };

    // Nothing here pastes; a console its user did not allow is no target.
    let none = if cfg!(target_os = "macos") { reasons::APP_CLOSED } else { reasons::NO_TARGET };
    assert_eq!(send(paste("hi")).0, refusal(none));
    let _console = w.watcher(CONSOLE, Some(0), 1);
    assert_eq!(send(paste("hi")).0, refusal(reasons::CONSOLE_OFF));
    w.clear_watchers();

    // A text of control characters only, or with a line break where Enter
    // is not allowed, is refused before any target hears of it.
    let t = pastes(w.watcher(TMUX, Some(0), 1), "done", Some(""), "");
    let (code, reason) = send(paste("\u{1}\u{2}"));
    assert!(code == "command/refused" && reason.contains("only control characters"), "{code}: {reason}");
    assert_eq!(send(paste("ls\nrm")).0, refusal(reasons::ENTER_OFF));
    w.clear_watchers();
    assert!(t.join().unwrap().is_empty());

    // A target whose user is at no screen takes nothing.
    let _away = w.watcher(TMUX, None, 1);
    let (code, reason) = send(paste("hi"));
    assert_eq!(code, refusal(reasons::LOCKED));
    assert!(reason.contains("not at the screen"), "{reason}");
    w.clear_watchers();

    // A locked desktop session refuses; tmux, the next in order, pastes.
    let tmux = pastes(w.watcher(TMUX, Some(0), 1), "done", Some(""), "");
    let desk = pastes(w.watcher(DESKTOP, Some(0), 1), "refused", Some("the session is locked"), reasons::LOCKED);
    assert_eq!(send(Paste { r#type: true, ..paste("hi") }), Default::default());
    w.clear_watchers();
    let handed =
        |keys: bool| vec![("hi".to_string(), "type".to_string(), false, "text".to_string(), "phone".to_string(), keys)];
    assert_eq!(desk.join().unwrap(), handed(true));
    assert_eq!(tmux.join().unwrap(), handed(false));
    assert!(w.svc.grants.lock().unwrap().is_empty(), "a grant ends with the session's answer");

    // Only locked sessions: the sender hears it is locked.
    let desk = pastes(w.watcher(DESKTOP, Some(0), 1), "refused", Some("the session is locked"), reasons::LOCKED);
    assert_eq!(send(paste("hi")), (refusal(reasons::LOCKED), "the session is locked".into()));
    w.clear_watchers();
    desk.join().unwrap();

    // A target that hangs up failed; one that cannot take more is busy.
    let gone = pastes(w.watcher(TMUX, Some(0), 1), "", None, "");
    let (code, reason) = send(paste("hi"));
    assert!(code == "command/failed" && reason.contains("closed"), "{code}: {reason}");
    w.clear_watchers();
    gone.join().unwrap();
    let _full = w.watcher(TMUX, Some(0), 0);
    let (code, reason) = send(paste("hi"));
    assert!(code == refusal(reasons::BUSY) && reason.contains("busy"), "{code}: {reason}");
    w.clear_watchers();

    // With consoles allowed, a console pastes, and Enter lets a line break
    // through.
    remotepaste::save(&w.dir, remotepaste::Settings { console: true, enter: true, ..on }).unwrap();
    let console = pastes(w.watcher(CONSOLE, Some(0), 1), "done", Some(""), "");
    assert_eq!(send(paste("ls\nrm")), Default::default());
    w.clear_watchers();
    assert_eq!(console.join().unwrap().len(), 1);
}

/// A paste another device sends passes this device's own switches first
/// (docs/reference/cli.md, cbb paste-receive; docs/reference/errors.md,
/// "Refused commands"): off, Enter not allowed, too many from one device; a
/// paste that is let through reaches a target, and the paste log keeps
/// every one but a secret.
#[test]
fn a_paste_passes_this_devices_switches_first() {
    let w = World::alone("paste");
    let tmux = pastes(w.watcher(TMUX, Some(0), 4), "done", Some(""), "");
    let send = |n: u8, p: Paste| end(w.svc.carry_out(&sender(n), Command::Paste(p)));

    // Off until this device's user turns it on.
    assert_eq!(send(1, paste("hello")).0, refusal(reasons::PASTE_OFF));
    remotepaste::save(&w.dir, remotepaste::Settings { on: true, ..Default::default() }).unwrap();
    assert_eq!(send(2, Paste { enter: true, ..paste("hello") }).0, refusal(reasons::ENTER_OFF));

    // At most one paste a second from one device.
    assert_eq!(send(3, paste("hello")), Default::default());
    assert_eq!(send(3, paste("hello")).0, refusal(reasons::TOO_MANY));
    assert_eq!(send(4, Paste { secret: true, ..paste("hello") }), Default::default());

    // The log keeps the pastes but the secret, each as it ended.
    let entries = remotepaste::read_log(&w.dir).unwrap();
    let kept: Vec<_> = entries.iter().map(|e| (e.result.as_str(), e.reason.is_empty())).collect();
    assert_eq!(kept, [("refused", false), ("refused", false), ("done", true), ("refused", false)]);
    assert!(entries.iter().all(|e| e.len == 5 && e.method == "paste" && e.name == "phone"));
    assert_eq!(entries[0].by, "01".repeat(32));

    // Settings that do not read fail the paste rather than refuse it.
    std::fs::write(w.dir.join("paste-receive"), b"{").unwrap();
    assert_eq!(send(5, paste("hello")).0, "command/failed");
    w.clear_watchers();
    let kinds: Vec<String> = tmux.join().unwrap().into_iter().map(|h| h.3).collect();
    assert_eq!(kinds, ["text", "secret"]);
}

/// Another device may only turn this one's remote paste and quick actions
/// off; what CBB does not carry out yet says so.
#[test]
fn another_device_turns_the_switches_off() {
    let w = World::alone("off");
    remotepaste::save(&w.dir, remotepaste::Settings { on: true, ..Default::default() }).unwrap();
    let mut set = actions::load(&w.dir).unwrap();
    set.set(actions::Action { name: actions::RESTART.into(), on: true, ..Default::default() });
    actions::save(&w.dir, &set).unwrap();
    let tell = |c: Command| w.svc.carry_out(&sender(1), c);

    tell(Command::PasteOff(command_send::Empty {})).unwrap();
    assert!(!remotepaste::load(&w.dir).unwrap().on);
    assert!(w.said("phone turned remote paste off here"));
    tell(Command::ActionsOff(command_send::Empty {})).unwrap();
    assert!(actions::load(&w.dir).unwrap().all().iter().all(|a| !a.on));
    assert!(w.said("phone turned the quick actions off here"));

    let relay = |on| end(tell(Command::Relay(command_send::Relay { on })));
    assert_eq!(relay(true).0, refusal("not_a_hub"));
    assert!(w.svc.hub.allowed(), "it waits for an address");
    assert_eq!(w.svc.hub.error(), None);
    let c = command_send::Empty {};
    for c in [Command::Mute(command_send::Mute::default()), Command::SyncOn(c), Command::AwayOff(c)] {
        assert_eq!(end(tell(c.clone())).0, "engine/unavailable", "the group's own: {c:?}");
    }
    assert_eq!(end(tell(Command::Paste(Paste::default()))).0, "api/args");
    assert_eq!(end(tell(Command::Attest(Default::default()))).0, "engine/unavailable");
}

/// The group's copy, pasted by another device's command: images and files go
/// to a desktop whose clipboard takes them, a text as any other, and a copy
/// that is not here is refused.
#[test]
fn another_device_pastes_the_groups_copy_here() {
    use super::super::world::{HOST, ONE, TWO};
    use cbb_core::bus::command::{self, Order, Outcome};
    use cbb_core::bus::message::Id;
    use cbb_engine::cpb::content::Shelf;
    let mut w = World::with("paste-copy", ONE, &[HOST, TWO]);
    let tell = |w: &mut World, id: Id| {
        // One device may paste once a second.
        *w.svc.pastes.lock().unwrap() = Default::default();
        let what = command::What::Copy(id);
        w.told(TWO, Order::Paste(command::Paste { what, secret: false, typed: false, enter: false }))
    };
    let word = |o: Outcome| if let Outcome::Refused { word, .. } = o { word } else { format!("{o:?}") };
    w.group.now += 1_000;
    let text = w.group.copy(TWO, "from the laptop");
    assert_eq!(word(tell(&mut w, text)), reasons::PASTE_OFF);
    let on = Header { op: "paste_receive".into(), name: "on".into(), ..Default::default() };
    w.ask(on).unwrap();
    // The device hears that pastes are taken now.
    let tmux = pastes(w.watcher(TMUX, Some(0), 1), "done", Some(""), "");
    w.until("the paste is taken", |w| (tell(w, text) == Outcome::Done).then_some(()));
    w.clear_watchers();
    let got = tmux.join().unwrap();
    assert_eq!((got[0].0.as_str(), got[0].3.as_str(), got[0].4.as_str()), ("from the laptop", "text", "device 2"));

    let shelf = Shelf::new(w.dir.join("two"));
    std::fs::create_dir_all(w.dir.join("two")).unwrap();
    w.group.member(TWO).gives(Box::new(shelf.clone()));
    let mut o = shelf.outgoing(u64::MAX).unwrap();
    o.part("image/png", "").unwrap();
    o.write(b"a dog's picture").unwrap();
    let list = shelf.put(o).unwrap();
    w.group.now += 2_000;
    let now = w.group.now;
    let dog = w.group.member(TWO).media(now, String::from("a dog").into(), list).unwrap();
    assert_eq!(word(tell(&mut w, dog)), reasons::NO_TARGET, "no session at all");
    let images = media::Forms { images: true, ..Default::default() };
    let desk = pastes(w.watcher(DESKTOP, Some(0), 2), "done", Some(""), "");
    assert_eq!(word(tell(&mut w, dog)), reasons::NO_TARGET, "its clipboard takes text only");
    w.svc.watchers.lock().unwrap()[0].takes = images;
    assert_eq!(tell(&mut w, dog), Outcome::Done);
    w.clear_watchers();
    let got = desk.join().unwrap();
    assert_eq!((got.len(), got[0].0.clone(), got[0].3.as_str(), got[0].5), (1, hex(&dog.0), "media", true));
    assert!(w.said("device 2 pasted the group's copy"));
    assert_eq!(word(tell(&mut w, Id([9; 16]))), reasons::COPY_MISSING);
}
