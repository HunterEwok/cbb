// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The window of a device in no group: make one, join one, or bring a lost
//! one back with its recovery key.

use std::rc::Rc;

use crate::model::App;
use crate::model::sheet::Kind;
use crate::{names, t};

use super::Ui;
use super::parts::{LARGE, MEDIUM, link};
use crate::kids;
use crate::ui::plan::{edges, sides};
use crate::ui::{Align, Foreign, Look, Node, button, column, foreign, label, paint, scroll};

pub fn view(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let why = app.state().map(|s| s.why.iter().map(|w| w.code.clone()).collect::<Vec<_>>()).unwrap_or_default();
    let over = why.iter().find_map(|code| match code.as_str() {
        "removed" => Some(t!("This device was removed from the group. It can join a group again.")),
        "group_closed" => Some(t!("The group was closed. This device can join a group again.")),
        _ => None,
    });
    let wide = |id: &str, text: String, look: Look, does: fn(&App)| {
        let app = app.clone();
        button(id, text, look, move || does(&app)).across(Align::Fill).enabled(!ui.app.busy()).pad(edges(14.0, 9.0))
    };
    // A device that may not hold a group can only join one.
    let holds = app.may_hold();
    let first = if holds { Look::Normal } else { Look::Accent };
    let buttons = column(
        MEDIUM,
        kids![
            holds.then(|| wide("start.create", t!("Create a group"), Look::Accent, |app| app.open(Kind::Create))),
            wide("start.join", t!("Join a group"), first, |app| app.join(names::JN)),
            wide("start.invitation", t!("Join with an invitation"), Look::Normal, |app| app.join(names::JI)),
        ],
    );
    let restores = app.clone();
    let all = column(
        LARGE,
        kids![
            foreign(Foreign::Picture).width(96.0).height(96.0).across(Align::Middle).quiet(),
            label("Connect Beyond Borders").size(26.0).bold().centred().heading(),
            over.map(|text| said("over", text)),
            buttons.width(260.0).across(Align::Middle),
            holds.then(|| {
                link("start.restore", t!("Restore a group"), move || restores.open(Kind::Move)).across(Align::Middle)
            }),
            // Out of a group the message says here why a step failed.
            app.message().map(|text| said("message", text)),
        ],
    );
    scroll(all.max_width(420.0).down(Align::Middle).margin(sides(0.0, LARGE, 0.0, LARGE)))
        .key("start")
        .id("start")
        .grow()
}

fn said(id: &str, text: String) -> Node {
    label(text).id(id).key(id).color(paint().dim).centred().selects().live()
}
