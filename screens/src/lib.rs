// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The shared logic of the apps' screens (docs/screens.md). An app hands
//! [`Screens`] what the person presses and what the engine says, sends the
//! engine the requests that come out, and draws the screens. Here is no
//! thread, no clock, no network and no disk: the same inputs make the same
//! outputs, which `examples/` has for every platform.
//!
//! Rights, reasons and what a device may do come from the engine; nothing
//! here works them out again. Keys pass through: a recovery key that the
//! person gives goes into the request, a new one from the engine into the
//! screen, and neither stays.

use std::collections::BTreeMap;

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::error::Kind;
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen_input::Input;
use cbb_api::v1::send_screen::Row;
use cbb_api::v1::{self as api, event::Event as E, request::Op};

pub mod c;
mod create;
mod files;
mod joining;
mod leave;
mod mv;
pub mod names;
mod send;
mod wipe;

pub use wipe::wipe;

/// The screens of one app.
#[derive(Debug, Default)]
pub struct Screens {
    known: Known,
    /// The ID of the last request.
    last: u64,
    /// The requests that the engine has not answered, and who asked.
    asked: BTreeMap<u64, For>,
    mv: Option<mv::Move>,
    /// The one of AD, IN, JN and JI that is open.
    joining: Option<joining::Joining>,
    cr: Option<create::Create>,
    lv: Option<leave::Leave>,
    fl: Option<files::Files>,
    sf: Option<send::Send>,
}

/// What the engine said of the group last.
#[derive(Debug, Default, Clone)]
struct Known {
    in_group: bool,
    /// This device is the main one.
    main: bool,
    /// It is an admin.
    admin: bool,
    main_name: String,
    /// The group is closed.
    closed: bool,
    /// The names of the other devices.
    others: Vec<String>,
    /// Somebody kept the recovery key of the group.
    recovery: bool,
    /// The link of the group's server has a secret path.
    secret_path: bool,
    /// The new device that waits for the person of this main one.
    request: Option<String>,
    /// The names of all devices, by their IDs.
    names: BTreeMap<Vec<u8>, String>,
    /// The other devices that take files.
    takes: Vec<Row>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum For {
    Mv(mv::Ask),
    Joining(joining::Ask),
    Cr(create::Ask),
    Lv(leave::Ask),
    Fl(files::Ask),
    /// A screen that was closed meanwhile: a process that begins ends at once.
    Nobody,
}

/// What a screen asks of the engine.
type Asks<A> = Vec<(A, Op)>;

impl Screens {
    /// Takes one input and says what follows from it.
    pub fn take(&mut self, input: api::ScreenInput) -> api::ScreenOutput {
        let Some(input) = input.input else { return api::ScreenOutput::default() };
        let mut asks = Vec::new();
        let known = self.known.clone();
        match input {
            Input::Open(o) if o.screen == names::MV => {
                self.leave(&mut asks);
                let (mv, first) = mv::Move::open(&known);
                self.mv = Some(mv);
                asks.extend(first.into_iter().map(|(ask, op)| (For::Mv(ask), op)));
            }
            Input::Open(o) if o.screen == names::CR => {
                self.leave_cr(&mut asks);
                self.cr = Some(create::Create::open(o.name));
            }
            Input::Open(o) if o.screen == names::LV => {
                self.leave_lv();
                self.lv = Some(leave::Leave::open(&known));
            }
            Input::Open(o) if o.screen == names::FL => self.open_fl(&mut asks),
            Input::Open(o) if o.screen == names::SF => {
                self.sf = Some(send::Send::open(o.files.unwrap_or_default(), &known));
            }
            Input::Open(o) => {
                if let Some((screen, first)) = joining::Joining::open(o, known) {
                    self.leave_joining(&mut asks);
                    self.joining = Some(screen);
                    asks.extend(first.into_iter().map(|(ask, op)| (For::Joining(ask), op)));
                }
            }
            Input::Close(c) if c.screen == names::MV => self.leave(&mut asks),
            Input::Close(c) if c.screen == names::CR => self.leave_cr(&mut asks),
            Input::Close(c) if c.screen == names::LV => self.leave_lv(),
            Input::Close(c) if c.screen == names::FL => self.leave_fl(),
            Input::Close(c) if c.screen == names::SF => self.sf = None,
            Input::Close(c) if self.is_joining(&c.screen) => self.leave_joining(&mut asks),
            Input::Press(mut p) if !self.is_open(&p.screen) => wipe::press(&mut p),
            Input::Press(p) if p.screen == names::MV && p.button == names::mv::CANCEL => {
                if self.mv.as_ref().is_some_and(mv::Move::can_cancel) {
                    self.leave(&mut asks);
                }
            }
            Input::Press(p) if p.screen == names::MV => self.mv(&mut asks, |mv| mv.press(p)),
            Input::Press(p) if p.screen == names::CR && p.button == names::cr::CANCEL => {
                if self.cr.as_ref().is_some_and(create::Create::can_cancel) {
                    self.leave_cr(&mut asks);
                }
            }
            Input::Press(p) if p.screen == names::CR => self.cr(&mut asks, |cr| cr.press(p)),
            Input::Press(p) if p.screen == names::LV => self.lv(&mut asks, |lv| lv.press(&p)),
            Input::Press(p) if p.screen == names::FL => self.fl(&mut asks, |fl| fl.press(p, &known)),
            Input::Press(mut p) if p.screen == names::SF => match self.sf.as_mut().and_then(|sf| sf.press(&p)) {
                Some(files) => {
                    // FL shows them on their way.
                    if self.fl.is_none() {
                        self.open_fl(&mut asks);
                    }
                    self.fl(&mut asks, |fl| fl.send(files, &known));
                }
                None => wipe::press(&mut p),
            },
            Input::Press(p) => self.joining(&mut asks, |j| j.press(p)),
            Input::Answer(a) => match self.asked.remove(&a.id) {
                Some(For::Mv(ask)) => self.mv(&mut asks, |mv| mv.answer(ask, a.result, &known)),
                Some(For::Joining(ask)) => self.joining(&mut asks, |j| j.answer(ask, a.result, &known)),
                Some(For::Cr(ask)) => self.cr(&mut asks, |cr| cr.answer(ask, a.result, &known)),
                Some(For::Lv(ask)) => self.lv(&mut asks, |lv| lv.answer(ask, a.result)),
                Some(For::Fl(ask)) => self.fl(&mut asks, |fl| fl.answer(ask, a.result)),
                Some(For::Nobody) => {
                    if let Some(R::ProcessOpen(o)) = a.result {
                        asks.push((For::Nobody, close(o.process)));
                    }
                }
                None => {}
            },
            Input::Event(e) => match e.event {
                Some(E::StateChanged(s)) => {
                    self.known = Known::of(&s);
                    if let Some(sf) = &mut self.sf {
                        sf.state(&self.known);
                    }
                }
                Some(E::Process(p)) => {
                    self.joining(&mut asks, |j| j.event(p.clone()));
                    self.cr(&mut asks, |cr| cr.event(p.clone()));
                    self.mv(&mut asks, |mv| mv.event(p));
                }
                Some(e) => {
                    if let Some(fl) = &mut self.fl {
                        fl.event(e);
                    }
                }
                None => {}
            },
            Input::EngineGone(_) => {
                self.asked.clear();
                self.mv(&mut asks, mv::Move::gone);
                self.joining(&mut asks, joining::Joining::gone);
                self.cr(&mut asks, create::Create::gone);
                self.lv(&mut asks, leave::Leave::gone);
                self.fl(&mut asks, files::Files::gone);
                self.sf.iter_mut().for_each(|sf| sf.gone(true));
            }
            Input::EngineBack(_) => {
                self.mv(&mut asks, mv::Move::back);
                self.joining(&mut asks, joining::Joining::back);
                self.cr(&mut asks, create::Create::back);
                self.lv(&mut asks, leave::Leave::back);
                self.fl(&mut asks, files::Files::back);
                self.sf.iter_mut().for_each(|sf| sf.gone(false));
            }
            Input::Close(_) => {}
        }
        let requests = asks.into_iter().map(|(who, op)| self.request(who, op)).collect();
        let joining = self.joining.as_mut().and_then(joining::Joining::shown);
        let mv = self.mv.as_mut().and_then(mv::Move::shown);
        let cr = self.cr.as_mut().and_then(create::Create::shown);
        let lv = self.lv.as_mut().and_then(leave::Leave::shown);
        let sf = self.sf.as_mut().and_then(send::Send::shown);
        let fl = self.fl.as_mut().and_then(files::Files::shown);
        let screens = [mv, joining, cr, lv, sf, fl].into_iter().flatten().collect();
        api::ScreenOutput { requests, screens, bug: None }
    }

    fn mv(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut mv::Move) -> Asks<mv::Ask>) {
        if let Some(mv) = &mut self.mv {
            asks.extend(f(mv).into_iter().map(|(ask, op)| (For::Mv(ask), op)));
        }
    }

    fn cr(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut create::Create) -> Asks<create::Ask>) {
        if let Some(cr) = &mut self.cr {
            asks.extend(f(cr).into_iter().map(|(ask, op)| (For::Cr(ask), op)));
        }
    }

    fn lv(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut leave::Leave) -> Asks<leave::Ask>) {
        if let Some(lv) = &mut self.lv {
            asks.extend(f(lv).into_iter().map(|(ask, op)| (For::Lv(ask), op)));
        }
    }

    fn fl(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut files::Files) -> Asks<files::Ask>) {
        if let Some(fl) = &mut self.fl {
            asks.extend(f(fl).into_iter().map(|(ask, op)| (For::Fl(ask), op)));
        }
    }

    fn open_fl(&mut self, asks: &mut Asks<For>) {
        self.leave_fl();
        let (fl, first) = files::Files::open();
        self.fl = Some(fl);
        asks.extend(first.into_iter().map(|(ask, op)| (For::Fl(ask), op)));
    }

    /// The app leaves FL: what is on its way goes on, and nobody shows it.
    fn leave_fl(&mut self) {
        self.fl = None;
        self.asked.values_mut().filter(|who| matches!(who, For::Fl(_))).for_each(|who| *who = For::Nobody);
    }

    /// The person leaves CR: a process that makes a group ends without one.
    fn leave_cr(&mut self, asks: &mut Asks<For>) {
        let Some(cr) = self.cr.take() else { return };
        self.asked.values_mut().filter(|who| matches!(who, For::Cr(_))).for_each(|who| *who = For::Nobody);
        asks.extend(cr.closes().map(|op| (For::Nobody, op)));
    }

    /// The person leaves LV: nothing calls back what the engine does already.
    fn leave_lv(&mut self) {
        self.lv = None;
        self.asked.values_mut().filter(|who| matches!(who, For::Lv(_))).for_each(|who| *who = For::Nobody);
    }

    fn is_open(&self, screen: &str) -> bool {
        match screen {
            names::MV => self.mv.is_some(),
            names::CR => self.cr.is_some(),
            names::LV => self.lv.is_some(),
            names::FL => self.fl.is_some(),
            names::SF => self.sf.is_some(),
            _ => self.is_joining(screen),
        }
    }

    fn is_joining(&self, screen: &str) -> bool {
        self.joining.as_ref().is_some_and(|j| j.name() == screen)
    }

    fn joining(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut joining::Joining) -> Asks<joining::Ask>) {
        if let Some(j) = &mut self.joining {
            asks.extend(f(j).into_iter().map(|(ask, op)| (For::Joining(ask), op)));
        }
    }

    /// The person leaves the screen of a device that joins.
    fn leave_joining(&mut self, asks: &mut Asks<For>) {
        let Some(j) = self.joining.take() else { return };
        self.asked.values_mut().filter(|who| matches!(who, For::Joining(_))).for_each(|who| *who = For::Nobody);
        asks.extend(j.closes().into_iter().map(|op| (For::Nobody, op)));
    }

    /// The person leaves MV: what it asks the engine meanwhile is nobody's.
    fn leave(&mut self, asks: &mut Asks<For>) {
        let Some(mv) = self.mv.take() else { return };
        self.asked.values_mut().filter(|who| matches!(who, For::Mv(_))).for_each(|who| *who = For::Nobody);
        asks.extend(mv.closes().map(|op| (For::Nobody, op)));
    }

    fn request(&mut self, who: For, op: Op) -> api::Request {
        self.last += 1;
        self.asked.insert(self.last, who);
        api::Request { api: cbb_api::API, id: self.last, op: Some(op), ..Default::default() }
    }
}

impl Known {
    fn of(s: &api::AppState) -> Known {
        let role = s.group.as_ref().map(|g| g.role());
        let asks = s.notices.iter().filter(|n| n.kind == "asks_to_join");
        Known {
            in_group: role.is_some(),
            main: role == Some(Role::Root),
            admin: role == Some(Role::Admin),
            main_name: s.group.as_ref().and_then(|g| g.root.as_ref()).map(|d| d.name.clone()).unwrap_or_default(),
            closed: s.why.iter().any(|w| w.code == "group_closed"),
            others: s.devices.iter().filter(|d| !d.self_ && !d.unlisted).map(shown_name).collect(),
            recovery: !s.notices.iter().any(|n| n.kind == "recovery_not_saved"),
            secret_path: s.internet.as_ref().and_then(|i| i.server.as_ref()).is_some_and(|s| s.secret_path),
            request: asks.filter_map(|n| n.args.get("request").cloned()).next(),
            names: s.devices.iter().map(|d| (d.id.clone(), shown_name(d))).collect(),
            takes: takes(s),
        }
    }

    /// The name that screens show for the device; empty for a strange one.
    fn name(&self, device: &[u8]) -> String {
        self.names.get(device).cloned().unwrap_or_default()
    }
}

/// The other devices that take files, now or once what is in the way goes.
fn takes(s: &api::AppState) -> Vec<Row> {
    let can = |d: &api::Device| {
        let all = s.can.as_ref()?.devices.iter().find(|c| c.device == d.id)?;
        all.actions
            .iter()
            .find(|a| a.action == "send_files")
            .filter(|a| a.allowed || matches!(a.why.as_str(), "offline" | "waiting"))
    };
    let row = |d: &api::Device| {
        let a = can(d)?;
        let device = api::DeviceRef { id: d.id.clone(), name: shown_name(d) };
        Some(Row { device: Some(device), can: a.allowed, why: a.why.clone() })
    };
    s.devices.iter().filter(|d| !d.self_).filter_map(row).collect()
}

/// The name that screens show for a device.
fn shown_name(d: &api::Device) -> String {
    if d.display_name.is_empty() { d.name.clone() } else { d.display_name.clone() }
}

fn close(process: String) -> Op {
    Op::ProcessClose(api::ProcessClose { process })
}

/// Why a step did not work, where the engine has no word of it.
fn problem(code: &str, message: &str) -> api::Error {
    let kind = if code == "engine/bug" { Kind::Bug } else { Kind::Refused };
    api::Error { code: code.into(), kind: kind as i32, message: message.into(), details: String::new() }
}
