// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! DC: one device, and what this one may do to it; PS: what goes to the place
//! where the person writes there. The engine says what may be pressed and what
//! waits; a refusal shows here, and its notice goes with it.

use std::collections::BTreeSet;

use cbb_api::v1::command_send::{self as command, Command, paste::What as Pastes};
use cbb_api::v1::device_screen::{Action, Grey};
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, request::Op};

use crate::names::{self, dc, ps};
use crate::page::{Ask, Asks, Base, Page, QUIET, button, hex};
use crate::{Known, problem};

/// The buttons, in the order of the card, with the action as the engine names
/// it (AppState.can) and whether the person confirms it.
const BUTTONS: [(Ask, &str, bool); 11] = [
    (dc::RENAME, "rename", true),
    (dc::MUTE, "mute", true),
    (dc::UNMUTE, "unmute", true),
    (dc::PASTE, "paste", false),
    (dc::ACTION, "actions", true),
    (dc::ACTIONS_OFF, "actions", true),
    (dc::SEND_FILES, "send_files", false),
    (dc::MAKE_ADMIN, "make_admin", true),
    (dc::TAKE_ADMIN, "take_admin", true),
    (dc::ASK_AGAIN, "ask_again", true),
    (dc::REMOVE, "remove", true),
];

/// The quick actions that every computer has, and whether the app asks twice.
/// Nobody tells which of them are on there: a refusal says it.
const ACTIONS: [(&str, bool); 7] = [
    ("lock", false),
    ("sleep", false),
    ("reboot", true),
    ("shutdown", true),
    ("cancel-shutdown", false),
    ("restart", false),
    ("keyboard-layout", false),
];

/// The notices that say how an action on a device ended.
pub const OUTCOMES: [&str; 3] = ["action_refused", "action_no_answer", "cancel_refused"];

#[derive(Debug, Default)]
pub struct Device {
    pub id: Vec<u8>,
    device: Option<api::Device>,
    allowed: Vec<api::Allowed>,
    waits: Option<api::Pending>,
    manages: bool,
    left: bool,
    done: Ask,
    stays: bool,
    /// The request that the person cancelled: its answer is news no longer.
    cancelled: Option<Ask>,
    /// The notices that the engine was told to drop.
    told: BTreeSet<String>,
    /// PS is open over the card and says what a paste came to.
    pub pastes: bool,
    base: Base,
}

impl Device {
    pub fn open(id: Vec<u8>, known: &Known) -> (Device, Asks) {
        let mut screen = Device { id, ..Device::default() };
        let asks = screen.state(known);
        (screen, asks)
    }

    /// PS brought what the person pasted there.
    pub fn pasted(&mut self) {
        self.done = dc::PASTE;
    }

    fn command(&self, command: Command) -> Op {
        to(&self.id, command)
    }
}

fn to(device: &[u8], command: Command) -> Op {
    Op::CommandSend(api::CommandSend { device: device.to_vec(), command: Some(command) })
}

/// The command that mutes a device or ends that.
pub fn mute(device: &[u8], on: bool, for_ms: u64) -> Op {
    to(device, if on { Command::Mute(command::Mute { for_ms }) } else { Command::Unmute(command::Empty {}) })
}

impl Page for Device {
    fn buttons(&self) -> Vec<Button> {
        let waits = self.waits.as_ref().filter(|w| w.can_cancel && w.stage() != api::pending::Stage::Cancelling);
        let cancel = waits.map(|_| button(dc::CANCEL, !self.base.gone && self.base.asked != Some(dc::CANCEL), false));
        // This device falls silent by Home's own switch.
        let own = self.device.as_ref().is_some_and(|d| d.self_);
        let row = |(name, action, confirm): (Ask, &str, bool)| {
            if own && name == dc::MUTE {
                return None;
            }
            let a = self.allowed.iter().find(|a| a.action == action)?;
            let there = a.allowed || !matches!(a.why.as_str(), "rights" | "off");
            there.then(|| button(name, a.allowed && self.base.free(), confirm))
        };
        cancel.into_iter().chain(BUTTONS.into_iter().filter_map(row)).collect()
    }

    fn press(&mut self, p: api::ScreenPress) -> Asks {
        let device = self.id.clone();
        let (ask, op) = match (p.button.as_str(), p.with) {
            (dc::RENAME, Some(With::Name(name))) if !name.trim().is_empty() => {
                let name = name.trim().into();
                (dc::RENAME, Op::DevicesDisplayName(api::DevicesDisplayName { device, name }))
            }
            (dc::MUTE, Some(With::ForMs(ms))) => (dc::MUTE, mute(&device, true, ms)),
            (dc::UNMUTE, _) => (dc::UNMUTE, mute(&device, false, 0)),
            (dc::ACTION, Some(With::Action(id))) if !id.is_empty() => {
                (dc::ACTION, self.command(Command::Action(command::Action { id })))
            }
            (dc::ACTIONS_OFF, _) => (dc::ACTIONS_OFF, self.command(Command::ActionsOff(command::Empty {}))),
            (dc::MAKE_ADMIN, _) => (dc::MAKE_ADMIN, Op::AdminsMake(api::AdminsMake { device })),
            (dc::TAKE_ADMIN, _) => (dc::TAKE_ADMIN, Op::AdminsTake(api::AdminsTake { device })),
            (dc::ASK_AGAIN, _) => (dc::ASK_AGAIN, Op::AdminsAskAgain(api::AdminsAskAgain { device })),
            (dc::REMOVE, _) => (dc::REMOVE, Op::MembersRemove(api::MembersRemove { device, others: Vec::new() })),
            (dc::CANCEL, _) => {
                self.cancelled = self.base.asked;
                let id = self.waits.as_ref().map(|w| w.id.clone()).unwrap_or_default();
                (dc::CANCEL, Op::IntentCancel(api::IntentCancel { id }))
            }
            // The app opens PS, or hands the files to FL.
            _ => return Vec::new(),
        };
        (self.done, self.stays) = (QUIET, false);
        self.base.ask(ask, op)
    }

    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        if self.cancelled == Some(ask) {
            self.cancelled = None;
            return Vec::new();
        }
        // What the person cancels too late is done.
        if matches!(&result, Some(R::Error(e)) if ask == dc::CANCEL && e.code == "intent/unknown") {
            self.base.asked = None;
            return Vec::new();
        }
        if self.base.answered(ask, result.as_ref()) && [dc::ACTION, dc::ACTIONS_OFF].contains(&ask) {
            self.done = ask;
        }
        Vec::new()
    }

    fn state(&mut self, known: &Known) -> Asks {
        let s = &known.state;
        let is = |id: &[u8]| id == self.id;
        self.device = s.devices.iter().find(|d| is(&d.id)).cloned();
        self.left = known.in_group && self.device.is_none();
        let can = s.can.as_ref().and_then(|c| c.devices.iter().find(|c| is(&c.device)));
        self.allowed = can.map(|c| c.actions.clone()).unwrap_or_default();
        self.waits = s.pending.iter().find(|p| is(&p.device)).cloned();
        self.manages = known.main || known.admin;
        let me = hex(&self.id);
        let about = |n: &&api::Notice| OUTCOMES.contains(&n.kind.as_str()) && n.args.get("device") == Some(&me);
        let mut asks = Vec::new();
        for n in s.notices.iter().filter(about) {
            if !self.told.insert(n.id.clone()) {
                continue;
            }
            let of_paste = self.pastes && n.args.get("action").is_some_and(|a| a == "paste");
            if self.base.problem.is_none() && !of_paste {
                let code = n.args.get("code").map_or("command/no_answer", String::as_str);
                self.base.problem = Some(problem(code, "The device did not do it."));
                self.stays = n.kind == "cancel_refused";
            }
            asks.push((QUIET, Op::GroupDismiss(api::GroupDismiss { id: n.id.clone() })));
        }
        asks
    }

    fn gone(&mut self, gone: bool) {
        self.cancelled = None;
        self.base.went(gone);
    }

    fn shown(&mut self) -> Option<api::Screen> {
        let buttons = self.buttons();
        let greys = BUTTONS.iter().filter(|(name, ..)| buttons.iter().any(|b| b.name == *name));
        let grey = greys.filter_map(|(name, action, _)| {
            let a = self.allowed.iter().find(|a| a.action == *action && !a.allowed)?;
            Some(Grey { button: (*name).into(), why: a.why.clone() })
        });
        let runs = buttons.iter().any(|b| b.name == dc::ACTION);
        let actions = ACTIONS.iter().filter(|_| runs).map(|(id, twice)| Action { id: (*id).into(), twice: *twice });
        let content = api::DeviceScreen {
            device: self.device.clone(),
            left: self.left,
            waits: self.waits.clone(),
            grey: grey.collect(),
            actions: actions.collect(),
            done: self.done.into(),
            stays: self.stays,
            manages: self.manages,
        };
        self.base.show(names::DC, buttons, What::Moment, Content::Device(content))
    }
}

/// PS.
#[derive(Debug, Default)]
pub struct Paste {
    device: api::DeviceRef,
    can: bool,
    enter: bool,
    pub done: bool,
    base: Base,
}

impl Paste {
    pub fn open(id: Vec<u8>, known: &Known) -> (Paste, Asks) {
        let mut screen = Paste { device: api::DeviceRef { id, ..Default::default() }, ..Paste::default() };
        let asks = screen.state(known);
        (screen, asks)
    }

    fn sends(&mut self, ask: Ask, what: Pastes, secret: bool) -> Asks {
        let paste = command::Paste { what: Some(what), secret, r#type: false, enter: self.enter };
        self.base.ask(ask, to(&self.device.id, Command::Paste(paste)))
    }
}

impl Page for Paste {
    fn buttons(&self) -> Vec<Button> {
        let can = self.can && self.base.free() && !self.done;
        vec![button(ps::PASTE, can, true), button(ps::FILES, can, true)]
    }

    fn press(&mut self, mut p: api::ScreenPress) -> Asks {
        match (p.button.as_str(), &mut p.with) {
            (ps::PASTE, Some(With::Paste(paste))) if !paste.text.is_empty() => {
                self.enter = paste.enter;
                let text = std::mem::take(&mut paste.text);
                self.sends(ps::PASTE, Pastes::Text(text), paste.secret)
            }
            (ps::PASTE, _) => {
                self.base.problem = Some(problem("command/empty", "There is no text to paste."));
                Vec::new()
            }
            (ps::FILES, Some(With::Paste(paste))) if !paste.parts.is_empty() => {
                self.enter = paste.enter;
                let parts = std::mem::take(&mut paste.parts);
                self.base.ask(ps::FILES, Op::ClipSendMedia(api::ClipSendMedia { parts, ..Default::default() }))
            }
            _ => {
                crate::wipe::press(&mut p);
                Vec::new()
            }
        }
    }

    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        if !self.base.answered(ask, result.as_ref()) {
            return Vec::new();
        }
        // The files are the group's copy now, which the device takes.
        if let Some(R::ClipSendMedia(m)) = result {
            return match m.copy {
                Some(copy) => self.sends(ask, Pastes::Copy(copy.id), false),
                None => {
                    self.base.problem = Some(problem("engine/bug", "The engine names no copy of the files."));
                    Vec::new()
                }
            };
        }
        self.done = true;
        Vec::new()
    }

    fn state(&mut self, known: &Known) -> Asks {
        self.device.name = known.name(&self.device.id);
        self.can = known.may(&self.device.id, "paste");
        Vec::new()
    }

    fn gone(&mut self, gone: bool) {
        // Nobody knows whether it is there: the text stays, and the person looks.
        if gone && self.base.asked.is_some() {
            self.base.problem = Some(problem("host/unreachable", "The engine went away before the device answered."));
        }
        self.base.went(gone);
    }

    fn shown(&mut self) -> Option<api::Screen> {
        let content = api::PasteScreen { device: Some(self.device.clone()), done: self.done };
        self.base.show(names::PS, self.buttons(), What::Device, Content::Paste(content))
    }
}
