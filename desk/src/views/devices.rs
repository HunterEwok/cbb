// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The devices of the group: tiles, a list or the orbits around this one,
//! with their search, their collections and the arranging (docs/apps.md,
//! "The order of devices"). A tile is a button; while the person arranges, it
//! is a handle that is dragged.

use std::f64::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

use crate::api::{Collection, Device, DevicesArrange, Tile, devices_arrange as change, devices_arrange::Op, tile};
use crate::clock;
use crate::look::shapes;
use crate::model::devices::{self, Reads};
use crate::model::logic::ScreenReads;
use crate::model::sheet::{self, Question};
use crate::model::shelves::{GAP, GRID_WIDTH, MOST_WIDTH, Metrics, Moves, Shelf, device_tile, over};
use crate::{names, t, words};

use super::Ui;
use super::parts::{LARGE, MEDIUM, SMALL, card, dim, icon_of, marks, note, online, rows, spoken, times};
use crate::kids;
use crate::ui::menu::{self, Line};
use crate::ui::plan::{Fill, edges, sides};
use crate::ui::touch;
use crate::ui::{
    Align, Chord, Color, Dragging, Key, Look, Node, button, column, field, icon, label, paint, picture, pile, places,
    push, row, scroll, tiles,
};

/// With more other devices than fit the window it offers a search.
const MANY: usize = 12;

/// How many devices the inner orbit holds before the outer one starts.
const INNER: usize = 6;

pub fn view(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let (others, shelves) = (app.others(), app.shelves());
    let open = ui.opened.borrow().clone();
    let opened = shelves.iter().find_map(|s| match s {
        Shelf::Many(c, devices) if open.as_deref() == Some(&c.id) => Some((c, devices)),
        _ => None,
    });
    if open.is_some() && opened.is_none() {
        // A collection that a move emptied goes, and its page with it.
        ui.opened.replace(None);
        ui.arranging.set(false);
    }
    let mut finds = ui.finds.get() || others.len() > MANY;
    let searching = finds && (!ui.query.borrow().is_empty() || ui.online_only.get());
    if searching {
        ui.arranging.set(false);
    }
    let layout = app.settings.layout();
    let list = ui.plain || layout == "list";
    let shown = if others.is_empty() && ui.plain {
        finds = false;
        column(0.0, kids![shelf(ui, &shelves, true, false), dim(t!("No other devices yet"), 14.0)])
    } else if others.is_empty() {
        finds = false;
        note(shapes::ADD, t!("No other devices yet"), t!("Add one with the + button."))
    } else if searching {
        found(ui, list)
    } else if let Some((collection, devices)) = opened {
        finds = false;
        page(ui, collection, devices, list)
    } else if layout == "orbit" && !ui.arranging.get() {
        orbit(ui, &others)
    } else {
        shelf(ui, &shelves, list, false)
    };
    let roomed = ui.clone();
    column(MEDIUM, kids![finds.then(|| search(ui)), ui.arranging.get().then(|| bar(ui)), shown.grow()])
        .key("devices")
        .grow()
        .sized(move |width, height| {
            if roomed.room.replace((width, height)) != (width, height) {
                touch();
            }
        })
}

fn metrics(ui: &Ui) -> Metrics {
    let (width, height) = ui.room.get();
    Metrics::choose(&ui.app.settings.tile_size(), ui.app.shelves().len().max(1), width, height)
}

// MARK: The search

fn found(ui: &Rc<Ui>, list: bool) -> Node {
    let query = ui.query.borrow().to_lowercase();
    let fits = |d: &Device| {
        let has = |text: &str| text.to_lowercase().contains(&query);
        (query.is_empty() || has(&d.shown()) || has(devices::system(d)))
            && (!ui.online_only.get() || devices::is_online(d))
    };
    let found: Vec<Shelf> = ui.app.devices().iter().filter(|d| fits(d)).cloned().map(Shelf::of).collect();
    if found.is_empty() {
        return dim(t!("No devices match."), 14.0).id("no-match").across(Align::Middle).down(Align::Middle);
    }
    shelf(ui, &found, list, true)
}

fn search(ui: &Rc<Ui>) -> Node {
    let focus = ui.find_focus.take();
    let (types, leaves, turns) = (ui.clone(), ui.clone(), ui.clone());
    let text = ui.query.borrow().clone();
    let entry = field(text, move |text| _ = types.query.replace(text))
        .id("search")
        .name(t!("Search devices"))
        .hollow(t!("Search devices"))
        .focus(focus)
        .grow()
        .keys(move |chord| {
            if chord.key != Key::Escape {
                return false;
            }
            leaves.query.take();
            leaves.finds.set(false);
            touch();
            true
        });
    let on = ui.online_only.get();
    let only = push(Look::Normal, label(t!("Online")).quiet(), move || turns.online_only.set(!on));
    row(SMALL, kids![entry, only.id("online-only").name(t!("Online")).on(on)]).key("search")
}

// MARK: Tiles and the list

fn shelf(ui: &Rc<Ui>, shelves: &[Shelf], list: bool, plain: bool) -> Node {
    // This device stays first: the moves leave it out.
    let mine = |s: &&Shelf| !matches!(s, Shelf::One(d) if d.self_);
    let level: Rc<Vec<Tile>> = Rc::new(shelves.iter().filter(mine).map(Shelf::tile).collect());
    let level = (!plain).then_some(level);
    if !list {
        return grid(ui, shelves.iter().map(|s| Some(item(ui, s, level.as_ref(), false))).collect());
    }
    let mut all = Vec::new();
    for shelf in shelves {
        all.push(Some(item(ui, shelf, level.as_ref(), true)));
        if let Shelf::Many(_, devices) = shelf {
            let inside: Rc<Vec<Tile>> = Rc::new(devices.iter().map(|d| device_tile(d.id.clone())).collect());
            let one =
                |d: &Device| item(ui, &Shelf::of(d.clone()), Some(&inside), true).margin(sides(LARGE, 0.0, 0.0, 0.0));
            all.extend(devices.iter().map(|d| Some(one(d))));
        }
    }
    scroll(rows(all)).key("list")
}

fn grid(ui: &Ui, kids: Vec<Option<Node>>) -> Node {
    let size = metrics(ui);
    let grid =
        tiles(size.least_width(), MOST_WIDTH, size.height(), GAP, kids).max_width(GRID_WIDTH).across(Align::Fill);
    // The edge of the focus and of the chosen tile needs room inside the scrolled part.
    scroll(grid.margin(edges(2.0, 2.0))).key("tiles")
}

/// A device or a collection, with its menu and what moves it among the others of its level.
fn item(ui: &Rc<Ui>, shelf: &Shelf, level: Option<&Rc<Vec<Tile>>>, list: bool) -> Node {
    let app = &ui.app;
    let arranging = ui.arranging.get();
    let (look, name) = match shelf {
        Shelf::One(d) => {
            let chosen = !arranging && app.selected().is_some_and(|id| id == d.id_hex());
            let look = match (ui.plain, list) {
                (true, _) => plain_line(d),
                (_, true) => line_of(d, chosen),
                _ => tile_of(ui, d, chosen),
            };
            (look, spoken(d))
        }
        Shelf::Many(c, devices) => {
            let on = devices.iter().filter(|d| devices::is_online(d)).count();
            let name = format!("{}, {}", c.name, t!("collection, %lld of %lld online", on, devices.len()));
            (if list { line_of_many(ui, c, devices) } else { tile_of_many(ui, c, devices) }, name)
        }
    };
    let radius = if list { 4.0 } else { paint().theme.style.tile };
    let mine = matches!(shelf, Shelf::One(d) if d.self_);
    let item = match level.filter(|_| arranging) {
        Some(level) if !mine => handle(ui, look, shelf.tile(), level, radius),
        Some(_) => pile(kids![look.opacity(0.6)]).takes_focus(),
        None => opens(ui, look, shelf, radius),
    };
    let item = item.id("tile").name(name);
    let item = match level {
        Some(level) => {
            let (ui, shelf, level) = (ui.clone(), shelf.clone(), level.clone());
            item.menu(move || menu_of(&ui, &shelf, &level))
        }
        None => item,
    };
    // The mute stands on the tile, a button of its own.
    let mutes = |d: &&Device| !list && !arranging && !d.self_ && (devices::may(d, "mute") || devices::may(d, "unmute"));
    match shelf {
        Shelf::One(d) if mutes(&&**d) => pile(kids![item, corner(ui, d)]).key(shelf.key()),
        _ => item.key(shelf.key()),
    }
}

/// A click chooses the device, or opens the collection.
fn opens(ui: &Rc<Ui>, look: Node, shelf: &Shelf, radius: f64) -> Node {
    let item = match shelf {
        Shelf::One(d) => {
            let (app, id) = (ui.app.clone(), d.id_hex());
            let (shows, chosen) = (ui.clone(), app.selected().is_some_and(|now| now == id));
            let does = move || {
                shows.card.set(true);
                app.select(&id);
            };
            let item = takes_files(ui, d, push(Look::Bare, look, does));
            if ui.plain { item.on(chosen) } else { item }
        }
        // Its devices stand under it in the list: what is left to do with it is in its menu.
        Shelf::Many(..) if ui.plain => {
            let (ui, shelf) = (ui.clone(), shelf.clone());
            let level: Vec<Tile> = ui.app.shelves().iter().map(Shelf::tile).collect();
            push(Look::Bare, look, || {}).opens(move || menu_of(&ui, &shelf, &level))
        }
        Shelf::Many(c, _) => {
            let (ui, id) = (ui.clone(), c.id.clone());
            push(Look::Bare, look, move || _ = ui.opened.replace(Some(id.clone())))
        }
    };
    item.filled().radius(radius)
}

/// Files dropped on a device go to it.
fn takes_files(ui: &Rc<Ui>, d: &Device, node: Node) -> Node {
    if d.self_ || !devices::may(d, "send_files") {
        return node;
    }
    let (app, id) = (ui.app.clone(), d.id_hex());
    node.takes_files(move |files| {
        let (sends, id) = (app.clone(), id.clone());
        app.go(async move { sends.send(files, id).await });
    })
}

/// What is dragged while the person arranges.
fn handle(ui: &Rc<Ui>, look: Node, me: Tile, level: &Rc<Vec<Tile>>, radius: f64) -> Node {
    let moves = Moves { item: me.clone(), level: level.to_vec() };
    let dragged = ui.dragged.borrow().as_ref() == Some(&me);
    let edge = pile(vec![]).line(paint().accent, 1.5).dashed(true).radius(radius).quiet();
    let with = |does: fn(&Rc<Ui>, &Tile, &[Tile])| -> Rc<dyn Fn()> {
        let (ui, me, level) = (ui.clone(), me.clone(), level.clone());
        Rc::new(move || does(&ui, &me, &level))
    };
    let (keys, may) = (ui.clone(), ui.clone());
    pile(kids![look.opacity(if dragged { 0.4 } else { 1.0 }), edge])
        .takes_focus()
        .keys(move |chord| moved(&keys, chord, &moves))
        .drag(Dragging {
            begins: with(|ui, me, _| _ = ui.dragged.replace(Some(me.clone()))),
            ends: with(|ui, _, _| ended(ui)),
            may: Rc::new(move || may.dragged.borrow().is_some()),
            enters: with(|ui, me, level| {
                let change = ui.dragged.borrow().as_ref().and_then(|dragged| over(dragged, me, level));
                arranges(ui, change);
            }),
            dropped: with(dropped),
        })
}

fn arranges(ui: &Ui, change: Option<DevicesArrange>) {
    if let Some(change) = change {
        ui.app.arrange(change);
    }
}

fn op(op: Op) -> DevicesArrange {
    DevicesArrange { op: Some(op) }
}

fn moved(ui: &Ui, chord: Chord, moves: &Moves) -> bool {
    if !chord.alt {
        return false;
    }
    let (before, after) = if words::right_to_left() { (Key::Right, Key::Left) } else { (Key::Left, Key::Right) };
    let change = match chord.key {
        Key::Up => moves.earlier(),
        Key::Down => moves.later(),
        Key::Home => moves.to_start(),
        Key::End => moves.to_end(),
        key if key == before => moves.earlier(),
        key if key == after => moves.later(),
        _ => return false,
    };
    arranges(ui, change);
    true
}

fn dropped(ui: &Rc<Ui>, on: &Tile, _: &[Tile]) {
    let dragged = ui.dragged.borrow().clone().and_then(|t| t.tile);
    if let (Some(tile::Tile::Device(device)), Some(tile::Tile::Collection(c))) = (dragged, &on.tile) {
        ui.app.arrange(op(Op::Into(change::Into { device, collection: c.id.clone() })));
    }
    ended(ui);
}

fn ended(ui: &Ui) {
    ui.dragged.replace(None);
    touch();
}

fn framed(line: Color, stroke: f64, dashed: bool, kid: Node) -> Node {
    let p = paint();
    pile(kids![kid])
        .ground(p.surface)
        .line(line, stroke)
        .dashed(dashed)
        .radius(p.theme.style.tile)
        .pad(edges(MEDIUM, MEDIUM))
}

fn tile_of(ui: &Ui, d: &Device, chosen: bool) -> Node {
    let (p, stroke, size) = (paint(), paint().theme.style.stroke, metrics(ui));
    let muted = devices::is_muted(d);
    let off = d.standing.as_ref().filter(|s| d.self_ && s.sync_off);
    let small = if size.large { 13.0 } else { 12.0 };
    let word = |text: String, color: Color| label(text).color(color).size(small).lines(1);
    let state = if let Some(standing) = off {
        word(off_until(standing.sync_off_until_ms), p.danger)
    } else if muted {
        row(4.0, kids![picture(shapes::SPEAKER_OFF, 14.0, p.danger), word(t!("muted"), p.danger)])
    } else {
        word(devices::system(d).to_owned(), p.dim)
    };
    // What is off is dashed; the chosen one has a strong line.
    let quiet = muted || off.is_some();
    let (line, stroke) = match (chosen, quiet) {
        (true, _) => (p.accent, 2.0),
        (_, true) => (p.danger, stroke.max(1.0)),
        _ => (p.line, stroke),
    };
    let name = label(d.shown()).mono().bold().size(if size.large { 17.0 } else { 14.0 }).lines(1);
    let inside = column(6.0, kids![icon_of(d, size.icon()), name, row(SMALL, kids![state.grow(), marks(d, 16.0)])]);
    framed(line, stroke, !chosen && quiet, inside)
}

/// Sync is off on this device, and until when.
pub fn off_until(ms: u64) -> String {
    clock::until(ms, clock::now_ms()).map_or_else(|| t!("Sync off"), |until| t!("Sync off until %@", until))
}

/// The small button in a tile's corner (docs/apps.md, "Muting from the
/// tile"): a click mutes until undone or unmutes, a right click or a hold
/// offers a time.
fn corner(ui: &Rc<Ui>, d: &Device) -> Node {
    use names::hm;
    let app = &ui.app;
    let muted = devices::is_muted(d);
    let text = if muted { t!("Unmute") } else { t!("Mute") };
    let mutes = |on: bool| {
        let (app, id) = (app.clone(), d.id_hex());
        move |ms| app.go(app.mute(&id, on, ms))
    };
    let (drawing, color) = if muted { (shapes::SPEAKER_OFF, paint().danger) } else { (shapes::SPEAKER, paint().dim) };
    let turns = mutes(!muted);
    let corner = push(Look::Plain, picture(drawing, 18.0, color), move || turns(0))
        .key("mute")
        .id(hm::MUTE)
        .name(text.clone())
        .hint(d.shown())
        .tip(text)
        .pad(edges(6.0, 6.0))
        .radius(paint().theme.style.chip)
        .across(Align::End)
        .down(Align::Start)
        .margin(edges(6.0, 6.0))
        .enabled(app.screen(names::HM).is_some_and(|s| s.can(hm::MUTE)));
    let timed = mutes(true);
    if muted { corner } else { corner.menu(move || times(timed.clone())) }
}

fn lined(ground: Option<Fill>, gap: f64, kids: Vec<Option<Node>>) -> Node {
    let row = row(gap, kids).down(Align::Middle);
    pile(kids![row]).ground(ground.unwrap_or_default()).min_height(46.0).pad(edges(MEDIUM, 0.0))
}

fn line_of(d: &Device, chosen: bool) -> Node {
    let p = paint();
    let muted = devices::is_muted(d)
        .then(|| picture(shapes::SPEAKER_OFF, 16.0, p.danger).down(Align::Middle).name(t!("muted")));
    let kids = kids![
        icon_of(d, 32.0),
        label(d.shown()).mono().lines(1).grow().down(Align::Middle),
        muted,
        dim(devices::system(d), 13.0).down(Align::Middle),
        marks(d, 16.0),
    ];
    lined(chosen.then_some(Fill::Flat(p.soft)), MEDIUM, kids)
}

/// A device in the cells of a terminal: what the icons of a tile say stands in words.
fn plain_line(d: &Device) -> Node {
    let muted = devices::is_muted(d).then(|| t!("muted"));
    let off = d.standing.as_ref().filter(|s| d.self_ && s.sync_off).map(|s| off_until(s.sync_off_until_ms));
    let bad = muted.is_some() || off.is_some();
    let first = [Some(online(d)), Some(devices::system(d).to_owned()), muted, off];
    let all = first.into_iter().flatten().chain(devices::marks(d).into_iter().map(devices::Mark::title));
    let about = all.filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
    let p = paint();
    let color = if bad { p.danger } else { p.dim };
    let name = label(d.shown()).color(if devices::is_online(d) { p.text } else { p.dim });
    row(MEDIUM, kids![name.min_width(200.0), label(about).color(color).grow()])
}

fn online_in(devices: &[Device]) -> String {
    t!("%lld of %lld online", devices.iter().filter(|d| devices::is_online(d)).count(), devices.len())
}

fn line_of_many(ui: &Ui, c: &Collection, devices: &[Device]) -> Node {
    if ui.plain {
        let name = label(c.name.clone()).bold().min_width(200.0);
        return row(MEDIUM, kids![name, dim(online_in(devices), 12.0).grow()]);
    }
    let kids = kids![
        picture(shapes::FOLDER, 20.0, paint().dim).down(Align::Middle),
        label(c.name.clone()).mono().bold().lines(1).grow().down(Align::Middle),
        dim(online_in(devices), 12.0).down(Align::Middle),
    ];
    lined(None, SMALL, kids)
}

/// A collection as a tile: up to four of its devices' icons, its name and how many are online.
fn tile_of_many(ui: &Ui, c: &Collection, devices: &[Device]) -> Node {
    let size = metrics(ui);
    let icon = size.icon() / 2.0 - 2.0;
    let pair = |from: usize| {
        let icons = devices.iter().skip(from).take(2).map(|d| Some(icon_of(d, icon))).collect();
        row(4.0, icons).height(icon).across(Align::Start)
    };
    let says = if devices.is_empty() { t!("Drag devices here") } else { online_in(devices) };
    let inside = kids![
        column(4.0, kids![pair(0), pair(2)]),
        label(c.name.clone()).mono().bold().size(if size.large { 17.0 } else { 14.0 }).lines(1),
        dim(says, if size.large { 13.0 } else { 12.0 }).lines(1),
    ];
    framed(paint().line, paint().theme.style.stroke, false, column(6.0, inside))
}

// MARK: Arranging

fn arrange(ui: &Ui, on: bool) {
    ui.arranging.set(on);
    touch();
}

/// The menu of a tile: every change that a drag makes, for the keyboard and a screen reader too.
fn menu_of(ui: &Rc<Ui>, shelf: &Shelf, level: &[Tile]) -> Vec<Line> {
    let app = &ui.app;
    let moves = Moves { item: shelf.tile(), level: level.to_vec() };
    let changes = |text: String, change: DevicesArrange| {
        let app = app.clone();
        menu::line(text, move || app.arrange(change.clone()))
    };
    let arranging = ui.arranging.get();
    let turns = ui.clone();
    let text = if arranging { t!("Done arranging") } else { t!("Arrange devices") };
    let mut lines = Vec::new();
    if !ui.plain {
        // Nothing is dragged in a terminal: the lines below move it.
        lines.push(menu::line(text, move || arrange(&turns, !arranging)).id("arrange"));
    }
    if app.custom_order() {
        lines.push(changes(t!("Back to the group's order"), op(Op::Reset(change::Reset {}))));
    }
    match shelf {
        Shelf::One(d) if !d.self_ => {
            let shelves = app.shelves();
            let mut held = false;
            let mut into = Vec::new();
            for shelf in shelves.iter() {
                let Shelf::Many(c, devices) = shelf else { continue };
                if devices.iter().any(|x| x.id == d.id) {
                    held = true;
                    continue;
                }
                let to = change::Into { device: d.id.clone(), collection: c.id.clone() };
                into.push(changes(c.name.clone(), op(Op::Into(to))));
            }
            let (asks, id) = (ui.clone(), d.id.clone());
            let new = move || {
                let id = id.clone();
                let made = move |name| op(Op::New(change::New { name, devices: vec![id] }));
                ask_name(&asks, t!("New collection"), "", made);
            };
            into.push(menu::line(t!("New collection…"), new).id("collection.new"));
            lines.push(menu::between());
            lines.push(menu::says(t!("Move to collection")).lines(into));
            if held {
                lines.push(changes(t!("Take out of collection"), op(Op::Out(change::Out { device: d.id.clone() }))));
            }
        }
        Shelf::One(_) => {}
        Shelf::Many(c, _) => {
            lines.push(menu::between());
            lines.extend(of_collection(ui, c));
        }
    }
    let all = [
        (t!("Move earlier"), moves.earlier()),
        (t!("Move to start"), moves.to_start()),
        (t!("Move later"), moves.later()),
        (t!("Move to end"), moves.to_end()),
    ];
    lines.extend(all.into_iter().filter_map(|(text, change)| Some(changes(text, change?))));
    lines
}

fn of_collection(ui: &Rc<Ui>, c: &Collection) -> [Line; 2] {
    let (asks, id, name) = (ui.clone(), c.id.clone(), c.name.clone());
    let renames = move || {
        let collection = id.clone();
        ask_name(&asks, t!("Rename collection"), &name, move |name| {
            op(Op::Rename(change::Rename { collection, name }))
        });
    };
    let (app, collection) = (ui.app.clone(), c.id.clone());
    let ungroups = move || app.arrange(op(Op::Ungroup(change::Ungroup { collection: collection.clone() })));
    [
        menu::line(t!("Rename collection…"), renames).id("collection.rename"),
        menu::line(t!("Ungroup"), ungroups).id("collection.ungroup"),
    ]
}

fn ask_name(ui: &Ui, title: String, first: &str, change: impl FnOnce(String) -> DevicesArrange + 'static) {
    let app = ui.app.clone();
    let does = move |name: String| app.arrange(change(name.trim().to_owned()));
    ui.app.ask(Question::new("collection.save", title, t!("Save"), does).line(sheet::Line {
        label: t!("Collection name"),
        first: first.to_owned(),
        secret: false,
        fits: Box::new(|name| !name.trim().is_empty()),
    }));
}

fn bar(ui: &Rc<Ui>) -> Node {
    let text = t!(
        "Drag to arrange. Drop a device on a collection to put it in. Alt and the arrow keys move the focused tile."
    );
    let done = ui.clone();
    let done = button("arrange.done", t!("Done"), Look::Normal, move || done.arranging.set(false)).down(Align::Middle);
    card(kids![row(SMALL, kids![dim(text, 13.0).grow(), done])]).key("arrange-bar")
}

/// A collection's own page.
fn page(ui: &Rc<Ui>, c: &Collection, devices: &[Device], list: bool) -> Node {
    let (backs, opens, of) = (ui.clone(), ui.clone(), c.clone());
    let back = icon("collection.back", shapes::BACK, t!("Back"), move || {
        backs.opened.replace(None);
        backs.arranging.set(false);
    });
    let menu = icon("collection.menu", shapes::MORE, t!("Menu"), || {}).opens(move || {
        let (on, turns) = (opens.arranging.get(), opens.clone());
        let text = if on { t!("Done") } else { t!("Arrange") };
        let mut lines = vec![menu::line(text, move || arrange(&turns, !on))];
        lines.extend(of_collection(&opens, &of));
        lines
    });
    let title = label(c.name.clone()).size(18.0).bold().lines(1).heading().grow().down(Align::Middle);
    let inside = if devices.is_empty() {
        dim(t!("Drag devices here, or add them with Move to collection in a device's menu."), 14.0)
    } else {
        let all: Vec<Shelf> = devices.iter().cloned().map(Shelf::of).collect();
        shelf(ui, &all, list, false).grow()
    };
    column(MEDIUM, kids![row(SMALL, kids![back, title, menu]), inside]).key(format!("page{}", c.id))
}

// MARK: The orbits

fn orbit(ui: &Rc<Ui>, others: &[Device]) -> Node {
    let rings = if others.len() > INNER { vec![0.28, 0.43] } else { vec![0.36] };
    let mut kids = Vec::new();
    if let Some(me) = ui.app.this() {
        kids.push((centre(ui, &me), 0.0, 0.0));
    }
    for (i, d) in others.iter().enumerate() {
        let outer = i >= INNER;
        let count = if outer { others.len() - INNER } else { others.len().min(INNER) };
        // The outer ones stand half a step turned, between those of the inner orbit.
        let step = if outer { (i - INNER) as f64 + 0.5 } else { i as f64 };
        let (sin, cos) = (step / count as f64 * TAU - FRAC_PI_2).sin_cos();
        let r = rings[usize::from(outer)];
        kids.push((spot(ui, d), r * cos, r * sin));
    }
    places(rings, paint().line, kids).key("orbit")
}

fn centre(ui: &Ui, me: &Device) -> Node {
    let p = paint();
    let chosen = ui.app.selected().is_some_and(|id| id == me.id_hex());
    let inside = column(
        6.0,
        kids![
            picture(shapes::of_form(devices::form(me)), 36.0, p.on_accent).across(Align::Middle),
            label(t!("This device")).size(12.0).bold().color(p.on_accent).centred().max_width(104.0).lines(2),
        ],
    );
    let look = pile(kids![inside.across(Align::Middle).down(Align::Middle)])
        .width(124.0)
        .height(124.0)
        .radius(62.0)
        .ground(Fill::Flat(p.accent))
        .line(if chosen { p.text } else { p.soft }, if chosen { 3.0 } else { 1.0 });
    let (app, id) = (ui.app.clone(), me.id_hex());
    push(Look::Bare, look, move || app.select(&id)).key(me.id_hex()).id("tile").name(spoken(me)).radius(62.0)
}

fn spot(ui: &Rc<Ui>, d: &Device) -> Node {
    let p = paint();
    let chosen = ui.app.selected().is_some_and(|id| id == d.id_hex());
    let stroke = if chosen { 2.0 } else { p.theme.style.stroke.max(1.0) };
    let mark = pile(kids![icon_of(d, 48.0)])
        .ground(Fill::Flat(p.plate))
        .line(if chosen { p.accent } else { p.line }, stroke)
        .radius(20.0)
        .pad(edges(6.0, 6.0))
        .across(Align::Middle);
    let look = column(6.0, kids![mark, label(d.shown()).mono().bold().size(12.0).lines(1).centred()]).width(112.0);
    let (app, id) = (ui.app.clone(), d.id_hex());
    takes_files(ui, d, push(Look::Bare, look, move || app.select(&id))).key(d.id_hex()).id("tile").name(spoken(d))
}
