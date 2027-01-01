// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! GC: which devices keep a copy of the group, from which the recovery key
//! brings it back (docs/bus-owner.md), on the main device.

use cbb_api::v1::copies_screen::{Row, State};
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, request::Op};

use crate::names::{self, gc};
use crate::page::{Ask, Asks, Base, Page, button};
use crate::{Known, shown_name};

#[derive(Debug, Default)]
pub struct Copies {
    devices: Vec<Row>,
    recovery: bool,
    base: Base,
}

impl Copies {
    pub fn open(known: &Known) -> (Copies, Asks) {
        let mut screen = Copies::default();
        let asks = screen.state(known);
        (screen, asks)
    }
}

impl Page for Copies {
    fn buttons(&self) -> Vec<Button> {
        let of = |keeps: bool| self.devices.iter().filter(move |r| r.keeps == keeps);
        let one = |name: &str, keeps| {
            let can = of(keeps).any(|r| r.can) && self.base.free();
            of(keeps).next().map(|_| button(name, can, true))
        };
        one(gc::KEEP, false).into_iter().chain(one(gc::DROP, true)).collect()
    }

    fn press(&mut self, p: api::ScreenPress) -> Asks {
        let Some(With::Device(api::screen_press::DeviceChoice { device, .. })) = p.with else { return Vec::new() };
        let on = p.button == gc::KEEP;
        let is = |r: &Row| r.can && r.keeps != on && r.device.as_ref().is_some_and(|d| d.id == device);
        if !self.devices.iter().any(is) {
            return Vec::new();
        }
        let ask = if on { gc::KEEP } else { gc::DROP };
        self.base.ask(ask, Op::MembersKeepCopy(api::MembersKeepCopy { device, on }))
    }

    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        self.base.answered(ask, result.as_ref());
        Vec::new()
    }

    fn state(&mut self, known: &Known) -> Asks {
        let row = |d: &api::Device| {
            let keep = known.allowed(&d.id, "keep_copy");
            let drop = known.allowed(&d.id, "drop_copy");
            let can = keep.or(drop).filter(|_| known.main)?;
            let state = match d.group_copy {
                None => State::None,
                Some(false) => State::Old,
                Some(true) => State::Present,
            };
            let device = api::DeviceRef { id: d.id.clone(), name: shown_name(d) };
            Some(Row { device: Some(device), state: state as i32, keeps: drop.is_some(), can: can.allowed })
        };
        self.devices = known.state.devices.iter().filter(|d| !d.self_).filter_map(row).collect();
        self.recovery = known.recovery;
        Vec::new()
    }

    fn gone(&mut self, gone: bool) {
        self.base.went(gone);
    }

    fn shown(&mut self) -> Option<api::Screen> {
        let alone = !self.devices.iter().any(|r| r.state() == State::Present);
        let content = api::CopiesScreen { devices: self.devices.clone(), alone, recovery: self.recovery };
        self.base.show(names::GC, self.buttons(), What::Moment, Content::Copies(content))
    }
}
