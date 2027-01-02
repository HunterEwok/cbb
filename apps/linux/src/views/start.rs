// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The window of a device in no group: make one, join one, or bring a lost
//! one back with its recovery key.

use std::rc::Rc;

use cbb_desk::model::App;
use cbb_desk::model::sheet::Kind;
use cbb_desk::{names, t};
use gtk::prelude::*;

use super::Ui;
use super::parts::{LARGE, MEDIUM, link};
use crate::kids;
use crate::ui::panel::{edges, sides};
use crate::ui::{Align, Look, Node, button, column, foreign, label, paint, scroll};

/// The app's picture, which the window has in itself.
const PICTURE: &[u8] = include_bytes!("../../cbb.png");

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
    let buttons = column(
        MEDIUM,
        kids![
            wide("start.create", t!("Create a group"), Look::Accent, |app| app.open(Kind::Create)),
            wide("start.join", t!("Join a group"), Look::Normal, |app| app.join(names::JN)),
            wide("start.invitation", t!("Join with an invitation"), Look::Normal, |app| app.join(names::JI)),
        ],
    );
    let restores = app.clone();
    let all = column(
        LARGE,
        kids![
            foreign(app_picture).width(96.0).height(96.0).across(Align::Middle).quiet(),
            label("Connect Beyond Borders").size(26.0).bold().centred().heading(),
            over.map(|text| said("over", text)),
            buttons.width(260.0).across(Align::Middle),
            link("start.restore", t!("Restore a group"), move || restores.open(Kind::Move)).across(Align::Middle),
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

fn app_picture() -> gtk::Widget {
    let picture = gtk::Picture::new();
    match gtk::gdk::Texture::from_bytes(&gtk::glib::Bytes::from_static(PICTURE)) {
        Ok(texture) => picture.set_paintable(Some(&texture)),
        Err(e) => unreachable!("the app's own picture reads: {e}"),
    }
    picture.upcast()
}
