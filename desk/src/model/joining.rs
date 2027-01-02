// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A group is made, joined, moved here, left (docs/scenario.md, CR, AD, IN, JN, JI, MV, LV).

use std::io::Read;
use std::path::PathBuf;
use std::rc::Rc;

use super::App;
use super::logic::ScreenReads;
use super::sheet::{Join, Kind, NewKey, Question};
use crate::api::{
    self, LeaveScreen, Screen, ScreenOpen, create_screen, error, joining_screen, leave_screen, move_screen,
    process_answer, screen::wait::What, screen_press::With,
};
use crate::engine::Failure;
use crate::system::{Allow, PasteConsent, Refused};
use crate::{aside, content, names, t, words};

/// The screen and the buttons of the new recovery key, of CR or of MV.
struct KeyNames {
    screen: &'static str,
    saved: &'static str,
    skip: &'static str,
    card: &'static str,
}

const MADE: KeyNames =
    KeyNames { screen: names::CR, saved: names::cr::KEY_SAVED, skip: names::cr::KEY_SKIP, card: names::cr::KEY_CARD };
const MOVED: KeyNames = KeyNames {
    screen: names::MV,
    saved: names::mv::NEW_KEY_SAVED,
    skip: names::mv::NEW_KEY_SKIP,
    card: names::mv::NEW_KEY_CARD,
};

fn no_internet() -> String {
    t!("Sync over the internet does not work on this computer until its administrator allows it.")
}

fn by_hand(off: String, command: String) -> Failure {
    let cause = format!("only the administrator may run {command}");
    Failure::Said(format!("{off} {}", t!("To allow it, run: %@", command)), cause)
}

impl App {
    // MARK: A device joins

    /// Opens the screen of a device that joins; on a new one after the notice
    /// of what it allows, unless the person hid it.
    pub fn join(&self, screen: &'static str) {
        self.join_with(screen, None, "");
    }

    /// The same with the code of a link, or for the new device that a notice names.
    pub fn join_with(&self, screen: &'static str, code: Option<String>, request: &str) {
        let join = Join { screen, camera: self.system.has_camera(), code, request: request.to_owned() };
        let notice = matches!(screen, names::JN | names::JI) && !self.settings.skips_join_notice();
        self.open(if notice { Kind::JoinNotice(join) } else { Kind::Join(join) });
    }

    /// The person read the notice.
    pub fn enter(&self, notice: &Join, hide: bool) {
        if hide {
            self.settings.set_skips_join_notice(true);
        }
        self.open(Kind::Join(notice.clone()));
    }

    pub(super) fn joining_changed(&self, screen: &Screen) {
        let Some(joining) = content!(Some(screen), Joining) else { return };
        let ended = matches!(joining.step(), joining_screen::Step::Done | joining_screen::Step::Closed);
        if ended {
            self.close_where(|k| matches!(k, Kind::Join(j) if j.screen == screen.name));
        }
        if joining.step() != joining_screen::Step::Done {
            return;
        }
        let text = match (screen.name.as_str(), joining.name.as_str()) {
            (names::AD | names::IN, "") | (names::IN, _) => {
                t!("The device joined the group; it appears in the list once it connects.")
            }
            (names::AD, name) => t!("%@ joined the group.", name),
            _ => t!("Joined the group."),
        };
        let came = !matches!(screen.name.as_str(), names::AD | names::IN);
        let app = self.shared();
        self.go(async move {
            app.refresh().await;
            app.says(Some(text));
            if came {
                app.came_in().await;
            }
        });
    }

    /// The service turns everything on for a device that came into a group (docs/api.md, "The engine on the bus").
    async fn came_in(&self) {
        self.allow_enter(PasteConsent { enter: true, no_lock_check: false });
        // The administrator allowed it all for the invitation: nobody is asked twice.
        let all = !self.allowed_all.take();
        self.allowed_then(if all { Allow::Joined } else { Allow::Internet }).await;
    }

    /// Has the system allow what the engine needs before it begins.
    pub(super) async fn allowed_first(&self, what: Option<Allow>) -> Result<(), Failure> {
        let Some(what) = what else { return Ok(()) };
        let joins = matches!(what, Allow::Invitation(_));
        match self.system.allow(what).await {
            Ok(asked) => {
                if joins {
                    self.allowed_all.set(asked);
                }
                Ok(())
            }
            // The screen says that nothing changed, and this why.
            Err(e) => {
                match e {
                    Refused::Closed => {}
                    Refused::ByHand(command) => self.failed(&by_hand(no_internet(), command)),
                    Refused::Failed(e) => self.failed(&e),
                }
                Err(Failure::Cancelled)
            }
        }
    }

    /// The same after it, where a refusal leaves a part of it off: the person
    /// hears which, and how to allow it later.
    pub(super) async fn allowed_then(&self, what: Allow) {
        let joined = what == Allow::Joined;
        let Err(e) = self.system.allow(what).await else { return };
        let off = if joined {
            t!(
                "Sync over the internet, and a restart or shutdown from another device, may not work on this computer until its administrator allows them."
            )
        } else {
            no_internet()
        };
        let again =
            |cause| Failure::Said(format!("{off} {}", t!("To be asked again, turn Internet off and on.")), cause);
        self.failed(&match e {
            Refused::Closed => again("the administrator did not allow it".to_owned()),
            Refused::Failed(e) => again(e.to_string()),
            Refused::ByHand(command) => by_hand(off, command),
        });
    }

    // MARK: Links

    /// A cbb:// link that the system opened in the app (docs/apps.md, "Links").
    pub fn open_link(&self, link: &str) {
        let link = link.trim();
        self.ask_window();
        if self.state().is_none() {
            // It waits for what the engine says of the group.
            self.link.replace(Some(link.to_owned()));
            return;
        }
        let refuse = |text: String| self.says(Some(text));
        match screen_of(link) {
            _ if begins(link, "cbb://server?") => match self.in_group() {
                true => self.open(Kind::Server(link.to_owned())),
                false => refuse(t!("This is the link of a server. Open it on your group's main device.")),
            },
            // Without what it holds, which may be a secret.
            None => {
                let kind = link.split(['?', '#']).next().unwrap_or_default();
                self.log.write(&format!("a link that this app does not open: {kind}"));
            }
            Some(names::AD) if !self.is_admin() => refuse(t!("Add the device on the group's main device.")),
            Some(screen) if screen != names::AD && self.in_group() => {
                refuse(t!("This device is in a group already. Leave it first to join another."));
            }
            Some(screen) => self.join_with(screen, Some(link.to_owned()), ""),
        }
    }

    pub(super) fn open_waiting_link(&self) {
        let link = self.link.take();
        if let Some(link) = link {
            self.open_link(&link);
        }
    }

    // MARK: A group is made (CR)

    pub(super) fn create_changed(&self, screen: &Screen) {
        let Some(create) = content!(Some(screen), Create) else { return };
        if let Some(key) = &create.key {
            self.keep_shown(NewKey::new(key, false));
        }
        match create.step() {
            create_screen::Step::Done if !self.seals.get() => self.created(),
            create_screen::Step::Over => self.ended(self.problem_of(Some(screen))),
            _ => {}
        }
    }

    /// The same key again is no new one.
    fn keep_shown(&self, key: NewKey) {
        if self.new_key().is_none_or(|shown| shown.lines != key.lines || shown.moves != key.moves) {
            self.new_key.replace(Some(Rc::new(key)));
        }
    }

    fn created(&self) {
        self.highlights_add.set(true);
        self.ended(Some(t!("The group is made: this device is its main device. Add a device with the + button.")));
    }

    /// The sheet goes, and with it the recovery key; the text says how it ended.
    fn ended(&self, text: Option<String>) {
        self.close_where(|k| matches!(k, Kind::Create));
        self.says(text);
        let app = self.shared();
        self.go(async move { app.refresh().await });
    }

    // MARK: The new recovery key, of CR and of MV

    fn key_names(&self) -> &'static KeyNames {
        if self.new_key().is_some_and(|k| k.moves) { &MOVED } else { &MADE }
    }

    /// A YubiKey took the key already, which made or moved the group.
    fn key_done(&self) -> bool {
        let screen = self.screen(self.key_names().screen);
        content!(screen.as_deref(), Move).is_some_and(|m| m.step() == move_screen::Step::Done)
            || content!(screen.as_deref(), Create).is_some_and(|c| c.step() == create_screen::Step::Done)
    }

    /// The person is done with the new key, kept or not: the group is made, or
    /// moves here, unless a YubiKey that took the key did it already. After an
    /// error the key stays, since the answer can be given again.
    pub async fn keep_key(&self, kept: bool) {
        let Some(key) = self.new_key().filter(|_| !self.busy()) else { return };
        if !self.key_done() {
            self.busy.set(true);
            self.says(None);
            let n = self.key_names();
            self.press(n.screen, if kept { n.saved } else { n.skip }, None).await;
            self.busy.set(false);
        } else if key.moves {
            self.move_ended().await;
        } else {
            self.created();
        }
        self.show();
    }

    /// Writes the new key to a YubiKey, which makes or moves the group.
    pub async fn seal_key(&self, pin: String) {
        if self.busy() || self.new_key().is_none() {
            return;
        }
        self.busy.set(true);
        self.seals.set(true);
        self.says(None);
        let n = self.key_names();
        self.press(n.screen, n.card, Some(With::Card(process_answer::Card { pin, ..Default::default() }))).await;
        if let Some(key) = self.new_key().filter(|_| self.key_done()) {
            key.on_card.set(true);
            self.message.replace(Some(t!(
                "The recovery key is on the YubiKey. The YubiKey and the sheet hold the same key: keep both, in different places."
            )));
        }
        self.busy.set(false);
        self.seals.set(false);
        self.show();
    }

    // MARK: The group moves here (MV)

    pub(super) fn move_changed(&self, screen: &Screen) {
        let Some(moves) = content!(Some(screen), Move) else { return };
        if let Some(key) = &moves.key {
            self.keep_shown(NewKey::new(key, true));
        }
        match moves.step() {
            move_screen::Step::NewKey => {}
            move_screen::Step::Done => {
                // Written to a YubiKey, the person may print the sheet yet.
                if !self.seals.get() {
                    let app = self.shared();
                    self.go(async move { app.move_ended().await });
                }
            }
            _ => _ = self.new_key.replace(None),
        }
    }

    async fn move_ended(&self) {
        let screen = self.screen(names::MV);
        let Some(restored) = content!(screen.as_deref(), Move).map(|m| m.restores) else { return };
        self.close_where(|k| matches!(k, Kind::Move));
        self.refresh().await;
        self.says(Some(if restored {
            t!("The group is restored: this device is its main device. Check the list of devices. Keep the recovery key you used until another phone or computer of the group has the new copy, then destroy it.")
        } else {
            t!("This device is the group's main device now. Check the list of devices. Keep the recovery key you used until another phone or computer of the group has the new copy, then destroy it.")
        }));
        if restored {
            self.came_in().await;
        }
    }

    // MARK: This device leaves (LV)

    /// Asks before this device leaves its group, or closes it as its main one.
    pub async fn ask_leave(&self) {
        if self.busy() {
            return;
        }
        self.open_screen(ScreenOpen { screen: names::LV.to_owned(), ..Default::default() }).await;
        self.ask_leave_now();
    }

    fn ask_leave_now(&self) {
        let Some(screen) = self.screen(names::LV) else { return };
        let Some(leave) = content!(Some(&*screen), Leave) else { return };
        let Some(button) = screen.buttons.iter().find(|b| b.can).map(|b| b.name.clone()) else { return };
        let others = words::list(&leave.others);
        let (title, yes, text) = match leave.step() {
            leave_screen::Step::Close => (
                t!("Close the group?"),
                t!("Close the group"),
                t!(
                    "This is the group's main device, so the group ends for every device: %@. Devices that are on erase it now, those that are off when they next reach this device. Nothing undoes this. This device stays in the closed group until you leave it.",
                    others
                ),
            ),
            leave_screen::Step::Behind => {
                (t!("Leave the group without closing it?"), t!("Leave without closing"), behind(leave, &others))
            }
            _ if leave.closed => (
                t!("Leave the group?"),
                t!("Leave the group"),
                t!(
                    "The group is closed. Devices that were off learn it only from this device: once it leaves, they do not. The keys and the group's data on this device are deleted; the settings stay."
                ),
            ),
            _ => (
                t!("Leave the group?"),
                t!("Leave"),
                t!(
                    "This device's keys and the group's files here are deleted, and remote paste and the quick actions are turned off; the rest of the settings stay. It can then join this group or another one. The group lists it until an admin removes it."
                ),
            ),
        };
        let app = self.shared();
        let does = button.clone();
        let question = Question::new(&button, title, yes, move |_| {
            let leaves = app.clone();
            app.go(async move { leaves.leave_now(&does).await });
        });
        self.ask(question.text(text).danger());
    }

    async fn leave_now(&self, button: &str) {
        self.busy.set(true);
        self.show();
        self.press(names::LV, button, None).await;
        let leaving = self.leaving.take();
        if let Some(leaving) = leaving {
            _ = leaving.await;
        }
        self.busy.set(false);
        self.show();
        let Some(screen) = self.screen(names::LV) else { return };
        let Some(problem) = self.problem_of(Some(&screen)) else {
            self.ask_leave_now();
            return;
        };
        let closes = content!(Some(&*screen), Leave).is_some_and(|l| l.step() == leave_screen::Step::Close);
        let title = if closes { t!("The group is not closed yet") } else { t!("This device did not leave the group") };
        self.ask(Question::new("LV.failed", title, t!("OK"), |_| {}).text(problem).only_yes());
    }

    pub(super) fn leave_changed(&self, screen: &Screen) {
        let Some(leave) = content!(Some(screen), Leave) else { return };
        let text = match leave.step() {
            leave_screen::Step::Left => t!("Left the group. This device can join a group again."),
            leave_screen::Step::Closed => {
                t!("The group is closed. Keep this device on until the others have all been on, then leave the group.")
            }
            _ => {
                match screen.waits() {
                    What::Leaves => _ = self.covering.replace(Some(t!("Leaving the group…"))),
                    What::Closes => _ = self.covering.replace(Some(t!("Closing the group…"))),
                    What::Unspecified => _ = self.covering.replace(None),
                    _ => {}
                }
                return;
            }
        };
        let (tell, told) = futures_channel::oneshot::channel();
        self.leaving.replace(Some(told));
        let app = self.shared();
        self.go(async move {
            app.refresh().await;
            // The settings close: the window says what happened.
            app.close_where(|k| matches!(k, Kind::Settings | Kind::Why));
            app.covering.replace(None);
            app.logic_close(names::LV).await;
            app.says(Some(text));
            _ = tell.send(());
        });
    }
}

/// What leaving without closing means. The recovery key comes first, unless nobody kept one.
fn behind(leave: &LeaveScreen, others: &str) -> String {
    let recovery = leave.recovery.then(|| {
        t!("If you have the group's recovery key, use it first: with it, another device of the group becomes the main one, and the group goes on.")
    });
    let first = t!("The key that closes the group is gone from this device for good, so the group cannot be closed.");
    let last = t!(
        "If this device leaves now, the others do not hear of it. They keep the group, without a main device, until you leave it on each of them: %@.",
        others
    );
    [Some(first), recovery, Some(last)].into_iter().flatten().collect::<Vec<_>>().join("\n\n")
}

fn begins(link: &str, with: &str) -> bool {
    link.get(..with.len()).is_some_and(|start| start.eq_ignore_ascii_case(with))
}

/// The screen that takes the code of a link: that of a new device AD, of a
/// main device JN, an invitation JI; nothing for another link.
pub fn screen_of(link: &str) -> Option<&'static str> {
    let any = |starts: &[&str]| starts.iter().any(|s| begins(link, s));
    match () {
        () if any(&["cbb://joiner?", "cbb://watch?"]) => Some(names::AD),
        () if any(&["cbb://pair?"]) => Some(names::JN),
        () if any(&["cbb://join#"]) => Some(names::JI),
        () => None,
    }
}

/// An invitation's file is one short line: a big file is none.
pub async fn read_invitation(file: PathBuf) -> Result<String, Failure> {
    const MOST: u64 = 4096;
    let read = aside(move || {
        let mut bytes = Vec::new();
        std::fs::File::open(file)?.take(MOST + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    });
    let bytes = read.await.map_err(|e: std::io::Error| {
        Failure::new("join/file", api::error::Kind::Failed, "The file did not read.", e.to_string())
    })?;
    let text = String::from_utf8(bytes).ok().filter(|t| t.len() as u64 <= MOST);
    let none = || Failure::new("join/not_invite", error::Kind::Refused, "This file is no invitation.", "");
    text.map(|t| t.trim().to_owned()).ok_or_else(none)
}
