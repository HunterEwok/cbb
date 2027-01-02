// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The parts that the screens share.

use std::rc::Rc;

use cbb_desk::api::{Device, Screen, files_screen::Sum, screen::wait::What};
use cbb_desk::look::shapes::{self, Drawing};
use cbb_desk::model::devices::{self, MuteTime, Reads};
use cbb_desk::model::logic::ScreenReads;
use cbb_desk::{t, words};
use gtk::gdk::RGBA;

use super::Ui;
use crate::kids;
use crate::ui::menu::{self, Line};
use crate::ui::panel::{Fill, edges, sides};
use crate::ui::{Align, Look, Node, button, column, label, paint, picture, pile, ring, row, skin, wrap};

pub const SMALL: f64 = 8.0;
pub const MEDIUM: f64 = 12.0;
pub const LARGE: f64 = 20.0;

/// A card over the devices or beside them.
pub fn card(kids: Vec<Option<Node>>) -> Node {
    let (p, s) = (paint(), paint().theme.style);
    pile(kids![column(SMALL, kids)]).ground(p.surface).line(p.line, s.stroke).radius(s.card).pad(edges(MEDIUM, MEDIUM))
}

/// Rows under one another with lines between them.
pub fn rows(rows: Vec<Option<Node>>) -> Node {
    let (p, s) = (paint(), paint().theme.style);
    let mut kids = Vec::new();
    for row in rows.into_iter().flatten() {
        if !kids.is_empty() {
            kids.push(Some(pile(vec![]).ground(Fill::Flat(p.line)).height(1.0).opacity(0.5).quiet()));
        }
        kids.push(Some(row));
    }
    pile(kids![column(0.0, kids)]).ground(p.surface).line(p.line, s.stroke).radius(s.card).clips()
}

pub fn strong(text: impl Into<String>) -> Node {
    label(text).bold()
}

pub fn dim(text: impl Into<String>, size: f64) -> Node {
    label(text).color(paint().dim).size(size)
}

/// Why something did not work; a screen reader says it at once.
pub fn problem(id: &str, text: Option<String>) -> Option<Node> {
    let text = text.filter(|t| !t.is_empty())?;
    Some(label(text).id(id).key(id).color(paint().danger).selects().live())
}

/// A word with its icon before it.
pub fn line(icon: &'static Drawing, text: Node, color: RGBA, size: f64) -> Node {
    row(SMALL, kids![picture(icon, size, color).down(Align::Start).margin(sides(0.0, 1.0, 0.0, 0.0)), text.grow()])
}

/// A ring and what it waits for.
pub fn waits(id: &str, text: impl Into<String>, more: Option<Node>) -> Node {
    row(
        SMALL,
        kids![
            ring(18.0).down(Align::Middle).quiet(),
            label(text).id(id).color(paint().dim).live().grow().down(Align::Middle),
            more,
        ],
    )
    .id(format!("{id}.row"))
}

pub fn waiting(what: What) -> String {
    match what {
        What::Copy => t!("Looking for a copy of the group…"),
        What::Card => t!("Touch the YubiKey when it blinks, and keep it plugged in until this message goes."),
        What::Engine => t!("CBB does not answer. This goes on by itself once it is back."),
        What::Move => t!("Making this device the main device…"),
        _ => t!("One moment…"),
    }
}

/// The screen goes on once CBB is back.
pub fn away(screen: Option<&Screen>) -> Option<Node> {
    let screen = screen.filter(|s| s.waits() == What::Engine)?;
    Some(label(waiting(What::Engine)).id(format!("{}.away", screen.name)).color(paint().dim).live())
}

/// A button of a screen of the shared logic: there when the screen has it, and pressed only while it can be.
pub fn press_as(screen: &Screen, name: &str, text: String, look: Look, does: impl Fn() + 'static) -> Option<Node> {
    screen.has(name).then(|| button(name, text, look, does).enabled(screen.can(name)))
}

/// The same for a press that says all by itself.
pub fn press(ui: &Rc<Ui>, screen: &Screen, name: &'static str, text: String, look: Look) -> Option<Node> {
    let (app, of) = (ui.app.clone(), screen.name.clone());
    press_as(screen, name, text, look, move || app.go(app.say(&of, name, None)))
}

/// What a device is, bright while it is online.
pub fn icon_of(d: &Device, size: f64) -> Node {
    let (p, on) = (paint(), devices::is_online(d));
    let inside = picture(shapes::of_form(devices::form(d)), size * 0.58, if on { p.accent } else { p.dim });
    pile(kids![inside.across(Align::Middle).down(Align::Middle)])
        .width(size)
        .height(size)
        .radius(size * 0.3)
        .ground(Fill::Flat(if on { p.soft } else { skin::shade(p.palette.line, 0.5) }))
        .opacity(if on { 1.0 } else { 0.5 })
        .across(Align::Start)
        .quiet()
}

/// The marks of a device as their icons alone; the legend under the tiles names them.
pub fn marks(d: &Device, size: f64) -> Option<Node> {
    let marks = devices::marks(d);
    let one =
        |m: &devices::Mark| Some(picture(shapes::of_mark(*m), size, paint().text).tip(m.title()).down(Align::Middle));
    (!marks.is_empty()).then(|| row(4.0, marks.iter().map(one).collect()).down(Align::Middle).quiet())
}

/// The same marks with their words.
pub fn chips(d: &Device) -> Option<Node> {
    let marks = devices::marks(d);
    let one = |m: &devices::Mark| {
        let text = label(m.title()).size(12.0);
        let inside = row(4.0, kids![picture(shapes::of_mark(*m), 12.0, paint().text).down(Align::Middle), text]);
        Some(pile(kids![inside]).ground(Fill::Flat(paint().soft)).radius(10.0).pad(sides(7.0, 2.0, 8.0, 3.0)))
    };
    (!marks.is_empty()).then(|| wrap(6.0, marks.iter().map(one).collect()))
}

/// What a device is for a screen reader: its name, whether it is online, its system and its marks.
pub fn spoken(d: &Device) -> String {
    let muted = if devices::is_muted(d) { t!("muted") } else { String::new() };
    let first = [d.shown(), online(d), devices::system(d).to_owned(), muted];
    let all = first.into_iter().chain(devices::marks(d).into_iter().map(devices::Mark::title));
    all.filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
}

pub fn online(d: &Device) -> String {
    if devices::is_online(d) { t!("online") } else { t!("offline") }
}

/// The names, the number and the size of files.
pub fn sum(sum: &Sum) -> Node {
    // Of thousands the first few are enough for one line.
    let names = sum.names.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    column(0.0, kids![dim(names, 13.0).lines(1), dim(t!("Files: %lld · %@", sum.files, words::size(sum.size)), 13.0)])
}

/// A note that fills the page, for what is empty or failed.
pub fn note(icon: &'static Drawing, title: String, text: String) -> Node {
    column(
        MEDIUM,
        kids![
            picture(icon, 44.0, paint().accent).across(Align::Middle),
            label(title).size(18.0).bold().centred().heading(),
            label(text).centred().selects(),
        ],
    )
    .max_width(420.0)
    .grow()
    .down(Align::Middle)
}

/// The times that a mute lasts.
pub fn times(mutes: impl Fn(u64) + Clone + 'static) -> Vec<Line> {
    let one = |time: MuteTime| {
        let mutes = mutes.clone();
        menu::line(time.title(), move || mutes(time.ms()))
    };
    MuteTime::ALL.map(one).to_vec()
}

/// A word that opens something else.
pub fn link(id: &str, text: String, does: impl Fn() + 'static) -> Node {
    button(id, text, Look::Plain, does).pad(edges(4.0, 2.0))
}
