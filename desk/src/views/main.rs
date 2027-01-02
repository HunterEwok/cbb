// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The one window: the devices of the group as tiles, a list or on orbits
//! around this one, the card of the chosen device beside them, and over them
//! where the group stands with the two switches, Internet and CBB
//! (docs/apps.md, "The reference apps").

use std::collections::BTreeSet;
use std::rc::Rc;

use crate::api::{HomeScreen, Screen, why::Level};
use crate::look::shapes::{self, Drawing};
use crate::model::devices::{self, Connection, Reads};
use crate::model::logic::ScreenReads;
use crate::model::{sheet::Kind, told};
use crate::{content, names, t};

use super::parts::{LARGE, MEDIUM, SMALL, dim, note, problem};
use super::{Ui, cards, panel, sheets, start};
use crate::kids;
use crate::ui::menu::{self, Line};
use crate::ui::plan::{Edges, Fill, sides};
use crate::ui::touch;
use crate::ui::{
    Align, Chord, Foreign, Key, Look, Node, column, connection, foreign, icon, icon_as, label, paint, picture, pile,
    push, ring, row, skin, space, struck,
};

pub fn view(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let sheets = sheets::view(ui);
    let inside = match app.covering() {
        Some(text) => covering(text),
        None => {
            let keys = ui.clone();
            let body = column(MEDIUM, body(ui)).key("main").margin(sides(LARGE, 4.0, LARGE, MEDIUM)).grow();
            column(0.0, kids![top(ui), row(0.0, kids![body, beside(ui)]).grow()])
                .keys(move |chord| chord.key == Key::Delete && deletes_selected(&keys))
        }
    };
    let taller = ui.clone();
    let mut kids = kids![
        pile(vec![]).ground(Fill::Window).key("ground").quiet(),
        // No key goes under a sheet.
        inside.covered(!sheets.is_empty()),
    ];
    kids.extend(sheets.into_iter().map(Some));
    pile(kids).id("window").sized(move |_, height| {
        if taller.height.replace(height) != height {
            touch();
        }
    })
}

fn body(ui: &Rc<Ui>) -> Vec<Option<Node>> {
    let app = &ui.app;
    if let Some(problem) = app.problem() {
        let title = if app.inside() { t!("CBB does not answer") } else { t!("The service does not answer") };
        return kids![note(shapes::WARNING, title, problem).id("away")];
    }
    if app.state().is_none() {
        return kids![ring(36.0).grow().across(Align::Middle).down(Align::Middle).name(t!("One moment…"))];
    }
    if !app.in_group() {
        return kids![start::view(ui)];
    }
    let said = app.message().map(|m| dim(m, 13.0).id("message").key("message").selects().live());
    kids![header(ui), cards::view(ui), super::devices::view(ui), said, foot(ui)]
}

fn beside(ui: &Rc<Ui>) -> Option<Node> {
    let app = &ui.app;
    let chosen = app.selected().and_then(|id| app.devices().iter().find(|d| d.id_hex() == id).cloned());
    chosen.filter(|_| app.in_group() && app.problem().is_none()).map(|d| panel::view(ui, &d))
}

/// While a change of the whole window runs, such as leaving, the old screen goes at once.
pub(super) fn covering(text: String) -> Node {
    column(MEDIUM, kids![ring(36.0).across(Align::Middle), label(text).size(18.0).bold().live().centred()])
        .key("covering")
        .id("covering")
        .across(Align::Middle)
        .down(Align::Middle)
}

/// The window's own line: its name, by which it is moved, and its buttons.
fn top(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let there = app.in_group() && app.problem().is_none();
    let look = if app.highlights_add() { Look::Accent } else { Look::Plain };
    let (adds, sets, views) = (app.clone(), app.clone(), ui.clone());
    let add = icon_as("add", shapes::ADD, t!("Add a device"), 18.0, look, move || adds.join(names::AD));
    let view = icon("view", shapes::TILES, t!("View"), || {}).opens(move || view_menu(&views));
    row(
        2.0,
        kids![
            controls(Align::Start),
            foreign(Foreign::Grip).key("grip").grow().quiet(),
            there.then_some(view),
            (there && app.is_admin()).then(|| add.tip(format!("{} (Ctrl+N)", t!("Add a device")))),
            icon("settings", shapes::SETTINGS, t!("Settings"), move || sets.open(Kind::Settings)),
            controls(Align::End),
        ],
    )
    .height(48.0)
    .margin(sides(LARGE, 0.0, 6.0, 0.0))
}

/// The system's own buttons of a window, on the side where the person has them.
fn controls(side: Align) -> Node {
    foreign(Foreign::Controls(side)).key(format!("{side:?}")).down(Align::Middle)
}

/// How the window shows the devices.
fn view_menu(ui: &Rc<Ui>) -> Vec<Line> {
    let app = &ui.app;
    let (layout, size) = (app.settings.layout(), app.settings.tile_size());
    let shows_as = |value: &'static str, text: String| {
        let ui = ui.clone();
        menu::line(text, move || shows(&ui, value)).on(layout == value).id(format!("view.{value}"))
    };
    let sized = |value: &'static str, text: String| {
        let app = app.clone();
        let sets = move || {
            app.settings.set_tile_size(value);
            app.settings_changed();
        };
        menu::line(text, sets).on(size == value).id(format!("size.{value}"))
    };
    let arranges = ui.clone();
    let arrange = if ui.arranging.get() { t!("Done arranging") } else { t!("Arrange devices") };
    vec![
        shows_as("tiles", t!("Tiles")),
        shows_as("list", t!("List")),
        shows_as("orbit", t!("Orbit")),
        menu::between(),
        sized("auto", t!("Tile size to fit")),
        sized("large", t!("Large tiles")),
        sized("normal", t!("Normal tiles")),
        menu::between(),
        menu::line(arrange, move || arranges.arranging.set(!arranges.arranging.get())).id("arrange"),
    ]
}

fn shows(ui: &Ui, layout: &str) {
    ui.app.settings.set_layout(layout);
    ui.app.settings_changed();
}

/// The keys of the window: Ctrl with N, F and 1 to 3, and Escape for the
/// sheet on top. True when one of them did something.
pub fn pressed(ui: &Rc<Ui>, chord: Chord) -> bool {
    let app = &ui.app;
    if let Some(sheet) = app.sheets().last() {
        if chord.key != Key::Escape {
            return false;
        }
        app.leave(sheet);
        touch();
        return true;
    }
    if !chord.ctrl || !app.in_group() || app.problem().is_some() || app.covering().is_some() {
        return false;
    }
    match chord.key {
        Key::Char('n') if app.is_admin() => app.join(names::AD),
        Key::Char('f') => {
            ui.finds.set(true);
            ui.find_focus.set(true);
        }
        Key::Char('1' | '2' | '3') if ui.plain => return false,
        Key::Char('1') => shows(ui, "tiles"),
        Key::Char('2') => shows(ui, "list"),
        Key::Char('3') => shows(ui, "orbit"),
        _ => return false,
    }
    touch();
    true
}

/// Delete removes the chosen device, after the same question as its card's Remove.
pub(super) fn deletes_selected(ui: &Ui) -> bool {
    let Some(screen) = ui.app.screen(names::DC) else { return false };
    let about = content!(Some(&*screen), Device).and_then(|d| d.device.as_ref()).map(Reads::id_hex);
    if about.is_none() || about != ui.app.selected() || !screen.can(names::dc::REMOVE) {
        return false;
    }
    panel::ask_remove(&ui.app, &screen);
    true
}

/// How many devices of the group are online.
pub(super) fn online(ui: &Ui) -> String {
    let all = ui.app.devices();
    t!("%lld of %lld online", all.iter().filter(|d| devices::is_online(d)).count(), all.len())
}

/// The name of the group, which its devices have in common.
pub(super) fn group(ui: &Ui) -> String {
    ui.app.state().and_then(|s| s.engine.as_ref().map(|e| e.group.clone())).unwrap_or_default()
}

/// The group in a line: how many of its devices are online, with the two switches.
fn header(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let screen = app.screen(names::HM);
    let (online, group) = (online(ui), group(ui));
    let text = column(
        2.0,
        kids![
            label(online).id("online").size(22.0).bold().heading(),
            dim(group.clone(), 12.0).id("group").mono().lines(1).tip(group),
        ],
    );
    let home = content!(screen.as_deref(), Home);
    let both = screen.as_ref().zip(home).map(|(screen, home)| switches(ui, screen, home));
    column(SMALL, kids![row(LARGE, kids![text.grow(), both]), problem("HM.problem", app.problem_of(screen.as_deref()))])
        .key("header")
}

/// The two switches: Internet and CBB.
pub(super) fn switches(ui: &Rc<Ui>, screen: &Screen, home: &HomeScreen) -> Node {
    use names::hm;
    let internet = Turns { on: hm::INTERNET_ON, off: hm::INTERNET_OFF, icon: shapes::WEB };
    let cbb = Turns { on: hm::ON, off: hm::OFF, icon: shapes::POWER };
    let tip = t!("Sync with your devices over the internet when they are not on the local network");
    row(
        10.0,
        kids![
            round(ui, screen, home.internet, internet, t!("Internet")).tip(tip),
            round(ui, screen, home.on, cbb, "CBB".to_owned()).tip("CBB"),
        ],
    )
    .down(Align::Middle)
}

struct Turns {
    on: &'static str,
    off: &'static str,
    icon: &'static Drawing,
}

fn round(ui: &Rc<Ui>, screen: &Screen, on: bool, turns: Turns, name: String) -> Node {
    let app = ui.app.clone();
    let button = if on { turns.off } else { turns.on };
    let does = move || app.go(app.say(names::HM, button, None));
    // What is off is struck through, so that no colour has to say it.
    let kid = struck(turns.icon, 22.0, if on { paint().accent } else { paint().dim }, !on);
    push(Look::Plain, kid, does)
        .key(turns.on)
        .id(if screen.has(turns.on) { turns.on } else { turns.off })
        .name(name)
        .on(on)
        .enabled(screen.can(turns.on) || screen.can(turns.off))
        .radius(20.0)
        .width(40.0)
        .height(40.0)
        .pad(Edges::default())
}

/// Small at the bottom: how the exchange stands and what the icons of the tiles mean.
fn foot(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let screen = app.screen(names::HM);
    let state = Connection::of(content!(screen.as_deref(), Home));
    let first = app.state().and_then(|s| s.why.iter().find(|w| w.level() != Level::Info).map(told::why));
    let mark = pile(kids![connection(state, 30.0).across(Align::Middle).down(Align::Middle)])
        .width(34.0)
        .height(34.0)
        .radius(17.0)
        .ground(Fill::Flat(skin::color(shapes::connection_ground(state))));
    let opens = app.clone();
    let mark = if state.explained() {
        push(Look::Bare, mark, move || opens.open(Kind::Why))
            .id("why")
            .radius(17.0)
            .hint(t!("Why it does not sync"))
            .tip(first.unwrap_or_else(|| state.title()))
    } else {
        pile(kids![mark]).id("connection").tip(state.title()).down(Align::Middle)
    };
    let mut kids = kids![mark.key("connection").name(state.title())];
    let marks: BTreeSet<_> = app.devices().iter().flat_map(devices::marks).collect();
    kids.extend(marks.into_iter().map(|m| {
        let icon = picture(shapes::of_mark(m), 13.0, paint().dim).down(Align::Middle);
        Some(row(4.0, kids![icon, dim(m.title(), 12.0)]).key(format!("{m:?}")).down(Align::Middle))
    }));
    kids.push(Some(space()));
    row(MEDIUM, kids).key("foot")
}
