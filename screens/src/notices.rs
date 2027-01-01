// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! NT: the notices of the group that Home shows. Those that stay until their
//! cause is gone show together; of the others one shows at a time.

use cbb_api::v1::notices_screen::Row;
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, request::Op};

use crate::device::OUTCOMES;
use crate::names::{self, nt};
use crate::page::{Ask, Asks, Base, Page, QUIET, button, hex};
use crate::{Known, unhex};

/// The notices that have words in the apps, besides [`OUTCOMES`].
const KINDS: [&str; 11] = [
    ROOT_CHANGED,
    "change_arriving",
    "asks_to_join",
    "device_left",
    "last_recovery_key",
    FORMER_KEY,
    "recovery_not_saved",
    "admins_chip_key",
    "group_conflict",
    "device_key_copied",
    "refused",
];
const ROOT_CHANGED: &str = "root_changed";
/// It goes once the person is rid of the key, never by a cross.
const FORMER_KEY: &str = "former_recovery_key";

/// The IDs that come again with a later notice. The engine numbers its own from the
/// start each time that it starts; a computer's service names a refused command by
/// its reason and its sender. Both forget a notice once it is closed.
const COME_AGAIN: [&str; 2] = ["state/", "refused:"];

/// How many closed notices the app keeps.
const MOST_CLOSED: usize = 200;

#[derive(Debug, Default)]
pub struct Notices {
    all: Vec<(api::Notice, String)>,
    closed: Vec<String>,
    /// The device whose card is open, which shows how its actions ended.
    pub covered: Option<Vec<u8>>,
    base: Base,
}

impl Notices {
    pub fn open(closed: Vec<String>, known: &Known) -> (Notices, Asks) {
        let mut screen = Notices { closed, ..Notices::default() };
        let asks = screen.state(known);
        (screen, asks)
    }

    fn rows(&self) -> Vec<Row> {
        let covered = self.covered.as_ref().map(|id| hex(id));
        let mut one = false;
        let shown = self.all.iter().filter(|(n, _)| {
            if OUTCOMES.contains(&n.kind.as_str()) && covered.is_some() && n.args.get("device") == covered.as_ref() {
                return false;
            }
            if !n.dismissable || n.kind == FORMER_KEY {
                return true;
            }
            let first = !one && !self.closed.contains(&n.id);
            one |= first;
            first
        });
        shown.map(|(n, device)| Row { notice: Some(n.clone()), device: device.clone(), buttons: buttons(n) }).collect()
    }
}

fn buttons(n: &api::Notice) -> Vec<String> {
    let own: &[&str] = match n.kind.as_str() {
        ROOT_CHANGED => &[nt::NOT_ME],
        "asks_to_join" => &[nt::ANSWER],
        "group_conflict" => &[nt::MOVE],
        "device_key_copied" => &[nt::DEVICE],
        FORMER_KEY if n.args.contains_key("yubikey") => &[nt::ERASE, nt::GONE],
        FORMER_KEY => &[nt::GONE],
        _ => &[],
    };
    let close = (n.dismissable && n.kind != FORMER_KEY).then_some(nt::CLOSE);
    own.iter().copied().chain(close).map(String::from).collect()
}

impl Page for Notices {
    fn buttons(&self) -> Vec<Button> {
        let mut out: Vec<Button> = Vec::new();
        for name in self.rows().into_iter().flat_map(|r| r.buttons) {
            if !out.iter().any(|b| b.name == name) {
                let asks = [nt::CLOSE, nt::ERASE, nt::GONE].contains(&name.as_str());
                out.push(button(&name, !asks || self.base.free(), false));
            }
        }
        out
    }

    fn press(&mut self, mut p: api::ScreenPress) -> Asks {
        let about = |p: &api::ScreenPress| {
            let Some(With::Notice(of)) = &p.with else { return None };
            let row = |r: &Row| r.notice.as_ref().is_some_and(|n| n.id == of.id) && r.buttons.contains(&p.button);
            self.rows().iter().any(row).then(|| of.id.clone())
        };
        let Some(id) = about(&p) else {
            crate::wipe::press(&mut p);
            return Vec::new();
        };
        let dismiss = Op::GroupDismiss(api::GroupDismiss { id: id.clone() });
        match (p.button.as_str(), p.with) {
            (nt::CLOSE, _) => {
                if !COME_AGAIN.iter().any(|a| id.starts_with(a)) {
                    self.closed.push(id.clone());
                    let over = self.closed.len().saturating_sub(MOST_CLOSED);
                    self.closed.drain(..over);
                }
                self.all.retain(|(n, _)| n.id != id);
                self.base.problem = None;
                vec![(QUIET, dismiss)]
            }
            (nt::GONE, _) => self.base.ask(nt::GONE, dismiss),
            (nt::ERASE, Some(With::Notice(of))) => match of.card {
                Some(card) => self.base.ask(nt::ERASE, Op::RecoveryErase(api::RecoveryErase { id, card: Some(card) })),
                None => Vec::new(),
            },
            // The app opens the screen that the notice leads to.
            _ => Vec::new(),
        }
    }

    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        self.base.answered(ask, result.as_ref());
        Vec::new()
    }

    fn state(&mut self, known: &Known) -> Asks {
        let named = |n: &api::Notice| {
            let id = n.args.get("device").and_then(|d| unhex(d)).unwrap_or_default();
            let name = known.name(&id);
            if name.is_empty() { n.args.get("name").cloned().unwrap_or_default() } else { name }
        };
        let words = |n: &&api::Notice| [&KINDS[..], &OUTCOMES].concat().contains(&n.kind.as_str());
        self.all = known.state.notices.iter().filter(words).map(|n| (n.clone(), named(n))).collect();
        Vec::new()
    }

    fn gone(&mut self, gone: bool) {
        self.base.went(gone);
    }

    fn shown(&mut self) -> Option<api::Screen> {
        let content = api::NoticesScreen { notices: self.rows(), closed: self.closed.clone() };
        let waits = if self.base.asked == Some(nt::ERASE) { What::Card } else { What::Moment };
        self.base.show(names::NT, self.buttons(), waits, Content::Notices(content))
    }
}
