// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The same screens in the cells of a terminal, one page at a time: a sheet,
//! else the card of the chosen device where the terminal is too narrow for it
//! beside the list, else the group. What a window says with icons stands in
//! words here.

use std::rc::Rc;

use crate::api::Device;
use crate::model::devices::Connection;
use crate::model::devices::Reads;
use crate::model::sheet::Kind;
use crate::{content, names, t};

use super::parts::{LARGE, MEDIUM, SMALL, dim, problem};
use super::{Ui, cards, devices, main, panel, sheets, start};
use crate::kids;
use crate::ui::{Chord, Key, Look, Node, button, column, label, paint, ring, row, scroll, space, touch};

pub fn view(ui: &Rc<Ui>, wide: bool) -> Node {
    sheets::view(ui).pop().unwrap_or_else(|| page(ui, wide))
}

/// All that is open, the page under the sheets first.
pub fn pages(ui: &Rc<Ui>, wide: bool) -> Vec<Node> {
    std::iter::once(page(ui, wide)).chain(sheets::view(ui)).collect()
}

fn page(ui: &Rc<Ui>, wide: bool) -> Node {
    let app = &ui.app;
    if let Some(text) = app.covering() {
        return main::covering(text);
    }
    let there = app.in_group() && app.problem().is_none();
    let chosen = app.selected().and_then(|id| app.devices().iter().find(|d| d.id_hex() == id).cloned());
    let keys = ui.clone();
    let page = match chosen.filter(|_| there) {
        Some(d) if !wide && ui.card.get() => card(ui, &d),
        Some(d) if wide => {
            let list = group(ui).grow();
            let beside = panel::view(ui, &d).key("panel").width(370.0);
            column(MEDIUM, kids![top(ui), row(LARGE, kids![list, beside]).grow(), foot(ui)]).key("main")
        }
        _ => column(MEDIUM, kids![top(ui), group(ui).grow(), there.then(space), there.then(|| foot(ui))]).key("main"),
    };
    page.keys(move |chord| chord.key == Key::Delete && main::deletes_selected(&keys))
}

/// The keys of a page: those of the window, and Escape from a card to the list.
pub fn pressed(ui: &Rc<Ui>, chord: Chord) -> bool {
    if main::pressed(ui, chord) {
        return true;
    }
    chord.key == Key::Escape && ui.app.covering().is_none() && ui.card.replace(false) && {
        touch();
        true
    }
}

/// The card of one device on a page of its own.
fn card(ui: &Rc<Ui>, d: &Device) -> Node {
    let backs = ui.clone();
    let back = button("card.back", t!("Back"), Look::Normal, move || _ = backs.card.replace(false));
    let mut kids = kids![panel::view(ui, d).grow()];
    kids.extend(cards::going_to(ui, &d.id).into_iter().map(Some));
    kids.extend(kids![said(ui), row(SMALL, kids![back])]);
    column(MEDIUM, kids).key(format!("card{}", d.id_hex()))
}

/// The name of the program, with what is always at hand.
fn top(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let adds = (app.in_group() && app.problem().is_none() && app.is_admin()).then(|| {
        let (app, look) = (app.clone(), if app.highlights_add() { Look::Accent } else { Look::Normal });
        button("add", t!("Add a device"), look, move || app.join(names::AD))
    });
    let sets = app.clone();
    let sets = button("settings", t!("Settings"), Look::Normal, move || sets.open(Kind::Settings));
    row(MEDIUM, kids![label("CBB").bold().grow(), adds, sets]).key("top")
}

/// The group, or why there is none to show.
fn group(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    if let Some(problem) = app.problem() {
        let title = if app.inside() { t!("CBB does not answer") } else { t!("The service does not answer") };
        let title = label(title).bold().heading();
        return scroll(column(MEDIUM, kids![title, label(problem).selects()])).id("away").key("away");
    }
    if app.state().is_none() {
        return row(SMALL, kids![ring(18.0), label(t!("One moment…"))]);
    }
    if !app.in_group() {
        return start::view(ui);
    }
    let all = column(MEDIUM, kids![cards::view(ui), devices::view(ui)]);
    column(MEDIUM, kids![header(ui), scroll(all).key("all").grow(), said(ui)])
}

fn said(ui: &Rc<Ui>) -> Option<Node> {
    Some(label(ui.app.message()?).id("message").key("message").color(paint().dim).live())
}

/// How many devices are online, with the two switches.
fn header(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let screen = app.screen(names::HM);
    let home = content!(screen.as_deref(), Home);
    let both = screen.as_ref().zip(home).map(|(screen, home)| main::switches(ui, screen, home));
    let online = label(main::online(ui)).id("online").bold().heading().grow();
    let group = dim(main::group(ui), 12.0).id("group").mono();
    column(0.0, kids![row(LARGE, kids![online, both]), group, problem("HM.problem", app.problem_of(screen.as_deref()))])
        .key("header")
}

/// How the exchange stands, and the way to the reason why it does not.
fn foot(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let screen = app.screen(names::HM);
    let state = Connection::of(content!(screen.as_deref(), Home));
    let why = state.explained().then(|| {
        let app = app.clone();
        button("why", t!("Why it does not sync"), Look::Normal, move || app.open(Kind::Why))
    });
    row(MEDIUM, kids![label(state.title()).id("connection").color(paint().dim), why]).key("foot")
}
