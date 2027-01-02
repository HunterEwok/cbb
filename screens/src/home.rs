// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! HM: how the exchange of this device stands, with its two switches, and the
//! mute on a tile; WH: why it does not sync, with what helps.

use cbb_api::v1::home_screen::Mark;
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::why::Level;
use cbb_api::v1::why_screen::Row;
use cbb_api::v1::{self as api, request::Op};

use crate::Known;
use crate::names::{self, hm, wh};
use crate::page::{Ask, Asks, Base, Page, button};

/// A reason of the screens' own: the server of the group does not answer.
const SERVER: &str = "server";
const SYNC_OFF: &str = "sync_off";

/// The reasons that the other devices of the group are not met here, which
/// the internet helps with.
const NOBODY: [&str; 5] = ["alone", "host_silent", "not_met", "new_network", "away_off"];

/// A server whose certificate the system of a watch does not take.
const CERTIFICATE: &str = "server_certificate";
/// The internet is off on a watch that has no other way.
const INTERNET_OFF: &str = "internet_off";

/// Why this device does not sync, as the engine says it, and the server.
fn reasons(known: &Known) -> Vec<api::Why> {
    let mut all = known.state.why.clone();
    let internet = known.state.internet.as_ref().filter(|i| i.on);
    // Out of its phone's reach a watch has no other way: the server comes before the
    // devices that it does not meet.
    let watch = known.state.devices.iter().any(|d| d.self_ && d.kind() == api::DeviceKind::Watch);
    let alone = watch && !off(known) && all.iter().any(nobody);
    let server = internet.and_then(|i| i.server.as_ref()).filter(|s| !s.connected);
    if alone && (internet.is_none() || server.is_some()) {
        all.retain(|w| !nobody(w));
    }
    if alone && internet.is_none() {
        all.insert(0, api::Why { code: INTERNET_OFF.into(), level: Level::Stop as i32, ..Default::default() });
    }
    if let Some(s) = server.filter(|s| !s.error.is_empty() && !off(known)) {
        let detail =
            [s.error.as_str(), s.detail.as_str()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>();
        let code = if s.detail.starts_with("server/certificate") { CERTIFICATE } else { SERVER };
        let why = api::Why {
            code: code.into(),
            level: if alone { Level::Stop } else { Level::Warn } as i32,
            value: if s.project { String::new() } else { s.endpoint.clone() },
            detail: detail.join(": "),
            ..Default::default()
        };
        let warns = || all.iter().position(|w| w.level() != Level::Stop).unwrap_or(all.len());
        let at = if alone { 0 } else { warns() };
        all.insert(at, why);
    }
    all
}

/// Whether it says that this device does not meet the others.
fn nobody(w: &api::Why) -> bool {
    w.level() == Level::Stop && NOBODY.contains(&w.code.as_str())
}

fn off(known: &Known) -> bool {
    known.state.standing.as_ref().is_some_and(|s| s.sync_off)
}

fn stops(w: &api::Why) -> bool {
    w.level() != Level::Info
}

/// A switch, which shows what the person wants at once and what is so once
/// the engine said it.
#[derive(Debug, Default)]
struct Switch {
    is: bool,
    wants: Option<bool>,
    /// The engine did it, and its state does not show that yet.
    done: bool,
}

impl Switch {
    fn shows(&self) -> bool {
        self.wants.unwrap_or(self.is)
    }

    fn state(&mut self, is: bool) {
        self.is = is;
        if self.done {
            (self.wants, self.done) = (None, false);
        }
    }

    fn answered(&mut self, yes: bool) {
        self.done = yes && self.wants != Some(self.is);
        if !self.done {
            self.wants = None;
        }
    }
}

#[derive(Debug, Default)]
pub struct Home {
    sync: Switch,
    internet: Switch,
    until: u64,
    trouble: bool,
    closed: bool,
    agreed: bool,
    asks: bool,
    base: Base,
}

impl Home {
    pub fn open(agreed: bool, known: &Known) -> (Home, Asks) {
        let mut screen = Home { agreed, ..Home::default() };
        let asks = screen.state(known);
        (screen, asks)
    }

    fn set_internet(&mut self, on: bool) -> Asks {
        (self.asks, self.internet.wants) = (false, Some(on));
        let op = Op::AwaySet(api::AwaySet { on, consent: on });
        self.base.ask(if on { hm::INTERNET_ON } else { hm::INTERNET_OFF }, op)
    }

    fn mark(&self) -> Mark {
        if !self.sync.shows() {
            Mark::Off
        } else if self.trouble {
            Mark::Trouble
        } else if self.internet.shows() {
            Mark::Good
        } else {
            Mark::Local
        }
    }
}

impl Page for Home {
    fn buttons(&self) -> Vec<Button> {
        let free = self.base.free();
        let can = free && !self.closed;
        let on = self.sync.shows();
        let mut out = vec![button(if on { hm::OFF } else { hm::ON }, can, false)];
        let internet = if self.internet.shows() { hm::INTERNET_OFF } else { hm::INTERNET_ON };
        out.push(button(internet, can && on, false));
        if self.asks {
            out.extend([button(hm::AGREE, free, false), button(hm::DECLINE, true, false)]);
        }
        out.push(button(hm::MUTE, !self.base.gone, true));
        out
    }

    fn press(&mut self, p: api::ScreenPress) -> Asks {
        match (p.button.as_str(), p.with) {
            (hm::OFF, with) => {
                let for_ms = if let Some(With::ForMs(ms)) = with { ms } else { 0 };
                (self.sync.wants, self.until, self.asks) = (Some(false), 0, false);
                self.base.ask(hm::OFF, Op::ClipSync(api::ClipSync { on: false, for_ms }))
            }
            (hm::ON, _) => {
                self.sync.wants = Some(true);
                self.base.ask(hm::ON, Op::ClipSync(api::ClipSync { on: true, for_ms: 0 }))
            }
            (hm::INTERNET_ON, _) if !self.agreed => {
                self.asks = true;
                Vec::new()
            }
            (hm::INTERNET_ON, _) => self.set_internet(true),
            (hm::AGREE, _) => {
                self.agreed = true;
                self.set_internet(true)
            }
            (hm::INTERNET_OFF, _) => self.set_internet(false),
            (hm::MUTE, Some(With::Mute(m))) if !m.device.is_empty() => {
                // It waits for that device, and the switches do not wait for it.
                self.base.problem = None;
                vec![(hm::MUTE, crate::device::mute(&m.device, m.on, m.for_ms))]
            }
            (hm::DECLINE, _) => {
                self.asks = false;
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        if ask == hm::MUTE {
            // NT has what the device said.
            let said = |e: &api::Error| e.code.starts_with("command/") || e.code.starts_with("commands/");
            if let Some(R::Error(e)) = result.filter(|r| !matches!(r, R::Error(e) if said(e))) {
                self.base.problem = Some(e);
            }
            return Vec::new();
        }
        let yes = self.base.answered(ask, result.as_ref());
        if [hm::ON, hm::OFF].contains(&ask) {
            self.sync.answered(yes);
        } else {
            self.internet.answered(yes);
        }
        Vec::new()
    }

    fn state(&mut self, known: &Known) -> Asks {
        self.sync.state(!off(known));
        self.internet.state(known.state.internet.as_ref().is_some_and(|i| i.on));
        self.until = known.state.standing.as_ref().map_or(0, |s| s.sync_off_until_ms);
        self.trouble = reasons(known).iter().any(|w| stops(w) && w.code != SYNC_OFF);
        self.closed = known.closed;
        Vec::new()
    }

    fn gone(&mut self, gone: bool) {
        self.base.went(gone);
        (self.sync.wants, self.internet.wants) = (None, None);
    }

    fn shown(&mut self) -> Option<api::Screen> {
        let on = self.sync.shows();
        let content = api::HomeScreen {
            mark: self.mark() as i32,
            on: on && !self.closed,
            off_until_ms: if on { 0 } else { self.until },
            internet: self.internet.shows(),
            asks: self.asks,
            agreed: self.agreed,
        };
        self.base.show(names::HM, self.buttons(), What::Moment, Content::Home(content))
    }
}

/// WH. What turns something on goes to HM, which has the switches.
#[derive(Debug, Default)]
pub struct Why {
    reasons: Vec<Row>,
    /// There was a reason that stops or warns.
    had: bool,
    base: Base,
}

impl Why {
    pub fn open(known: &Known) -> (Why, Asks) {
        let mut screen = Why::default();
        let asks = screen.state(known);
        (screen, asks)
    }
}

impl Page for Why {
    fn buttons(&self) -> Vec<Button> {
        let mut out: Vec<Button> = Vec::new();
        for r in self.reasons.iter().filter(|r| !r.button.is_empty()) {
            if !out.iter().any(|b| b.name == r.button) {
                let can =
                    self.base.free() || [wh::SERVER, wh::RESTORE, wh::UPDATE, wh::LEAVE].contains(&r.button.as_str());
                out.push(button(&r.button, can, false));
            }
        }
        out
    }

    fn press(&mut self, p: api::ScreenPress) -> Asks {
        // The app opens the screen that the others lead to.
        if p.button != wh::TRUST {
            return Vec::new();
        }
        self.base.ask(wh::TRUST, Op::NetworkHome(api::NetworkHome {}))
    }

    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        self.base.answered(ask, result.as_ref());
        Vec::new()
    }

    fn state(&mut self, known: &Known) -> Asks {
        let internet = known.state.internet.as_ref().is_some_and(|i| i.on);
        let mut offers = !internet;
        let mut row = |why: api::Why| {
            let button = match why.code.as_str() {
                SYNC_OFF => wh::ON,
                "new_network" => wh::TRUST,
                SERVER | CERTIFICATE if !why.value.is_empty() => wh::SERVER,
                "damaged" | "key_lost" if known.main => wh::RESTORE,
                "update" | "newer" => wh::UPDATE,
                "group_closed" | "behind" | "key_copied" | "damaged" | "key_lost" => wh::LEAVE,
                INTERNET_OFF => wh::INTERNET_ON,
                _ if offers && nobody(&why) => {
                    offers = false;
                    wh::INTERNET_ON
                }
                _ => "",
            };
            Row { why: Some(why), button: button.into() }
        };
        self.reasons = reasons(known).into_iter().map(&mut row).collect();
        self.had |= self.stops();
        Vec::new()
    }

    fn gone(&mut self, gone: bool) {
        self.base.went(gone);
    }

    fn shown(&mut self) -> Option<api::Screen> {
        let content = api::WhyScreen { reasons: self.reasons.clone(), over: self.had && !self.stops() };
        self.base.show(names::WH, self.buttons(), What::Moment, Content::Why(content))
    }
}

impl Why {
    fn stops(&self) -> bool {
        self.reasons.iter().filter_map(|r| r.why.as_ref()).any(stops)
    }
}
