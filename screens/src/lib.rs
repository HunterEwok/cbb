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
use cbb_api::v1::{self as api, event::Event as E, request::Op};

pub mod c;
mod joining;
mod mv;
pub mod names;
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
    /// The link of the group's server has a secret path.
    secret_path: bool,
    /// The new device that waits for the person of this main one.
    request: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum For {
    Mv(mv::Ask),
    Joining(joining::Ask),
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
            Input::Open(o) => {
                if let Some((screen, first)) = joining::Joining::open(o, known) {
                    self.leave_joining(&mut asks);
                    self.joining = Some(screen);
                    asks.extend(first.into_iter().map(|(ask, op)| (For::Joining(ask), op)));
                }
            }
            Input::Close(c) if c.screen == names::MV => self.leave(&mut asks),
            Input::Close(c) if self.is_joining(&c.screen) => self.leave_joining(&mut asks),
            Input::Press(p) if p.screen == names::MV && p.button == names::mv::CANCEL => {
                if self.mv.as_ref().is_some_and(mv::Move::can_cancel) {
                    self.leave(&mut asks);
                }
            }
            Input::Press(p) if p.screen == names::MV => self.mv(&mut asks, |mv| mv.press(p)),
            Input::Press(p) if self.is_joining(&p.screen) => self.joining(&mut asks, |j| j.press(p)),
            Input::Answer(a) => match self.asked.remove(&a.id) {
                Some(For::Mv(ask)) => self.mv(&mut asks, |mv| mv.answer(ask, a.result, &known)),
                Some(For::Joining(ask)) => self.joining(&mut asks, |j| j.answer(ask, a.result, &known)),
                Some(For::Nobody) => {
                    if let Some(R::ProcessOpen(o)) = a.result {
                        asks.push((For::Nobody, close(o.process)));
                    }
                }
                None => {}
            },
            Input::Event(e) => match e.event {
                Some(E::StateChanged(s)) => self.known = Known::of(&s),
                Some(E::Process(p)) => {
                    self.joining(&mut asks, |j| j.event(p.clone()));
                    self.mv(&mut asks, |mv| mv.event(p));
                }
                _ => {}
            },
            Input::EngineGone(_) => {
                self.asked.clear();
                self.mv(&mut asks, mv::Move::gone);
                self.joining(&mut asks, joining::Joining::gone);
            }
            Input::EngineBack(_) => {
                self.mv(&mut asks, mv::Move::back);
                self.joining(&mut asks, joining::Joining::back);
            }
            Input::Press(mut p) => wipe::press(&mut p),
            Input::Close(_) => {}
        }
        let requests = asks.into_iter().map(|(who, op)| self.request(who, op)).collect();
        let joining = self.joining.as_mut().and_then(joining::Joining::shown);
        let screens = self.mv.as_mut().and_then(mv::Move::shown).into_iter().chain(joining).collect();
        api::ScreenOutput { requests, screens, bug: None }
    }

    fn mv(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut mv::Move) -> Asks<mv::Ask>) {
        if let Some(mv) = &mut self.mv {
            asks.extend(f(mv).into_iter().map(|(ask, op)| (For::Mv(ask), op)));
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
            secret_path: s.internet.as_ref().and_then(|i| i.server.as_ref()).is_some_and(|s| s.secret_path),
            request: asks.filter_map(|n| n.args.get("request").cloned()).next(),
        }
    }
}

fn close(process: String) -> Op {
    Op::ProcessClose(api::ProcessClose { process })
}

/// Why a step did not work, where the engine has no word of it.
fn problem(code: &str, message: &str) -> api::Error {
    let kind = if code == "engine/bug" { Kind::Bug } else { Kind::Refused };
    api::Error { code: code.into(), kind: kind as i32, message: message.into(), details: String::new() }
}
