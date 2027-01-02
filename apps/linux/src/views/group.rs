// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The sheets about the group itself: why it does not sync (WH), its server
//! (SV) and who keeps a copy of it (GC).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use cbb_desk::api::screen::wait::What;
use cbb_desk::api::screen_press::{DeviceChoice, With};
use cbb_desk::api::{Device, Screen, ServerScreen, copies_screen, server_screen, why, why_screen};
use cbb_desk::grid::SeenCode;
use cbb_desk::look::shapes;
use cbb_desk::model::devices::{self, Reads};
use cbb_desk::model::logic::ScreenReads;
use cbb_desk::model::sheet::{Kind, Sheet};
use cbb_desk::model::told;
use cbb_desk::{content, names, t, words};

use super::Ui;
use super::parts::{MEDIUM, SMALL, away, card, dim, line, press, press_as, problem, rows, strong, waiting, waits};
use super::sheets::frame;
use crate::kids;
use crate::ui::panel::{edges, sides};
use crate::ui::{Act, Align, Look, Node, button, column, field, label, paint, ring, row, space, switch, wrap};

fn done(ui: &Rc<Ui>, sheet: &Sheet, id: &str, focus: bool) -> Node {
    let (app, leaves) = (ui.app.clone(), sheet.clone());
    button(id, t!("Done"), Look::Accent, move || app.leave(&leaves)).focus(focus)
}

fn loading() -> Node {
    ring(30.0).margin(edges(0.0, 40.0)).across(Align::Middle).name(t!("One moment…"))
}

// MARK: Why it does not sync

pub fn why(ui: &Rc<Ui>, sheet: &Sheet) -> Node {
    let app = &ui.app;
    let screen = app.screen(names::WH);
    let mut kids = vec![away(screen.as_deref())];
    match screen.as_ref().zip(content!(screen.as_deref(), Why)) {
        None => kids.push(Some(loading())),
        Some((screen, why)) => match why.reasons.split_first() {
            None => {
                let text = label(t!("Everything syncs.")).id("why-none").bold().size(16.0);
                kids.push(Some(line(shapes::CHECK, text, paint().accent, 18.0)));
            }
            Some((first, others)) => {
                kids.push(Some(card(kids![reason(ui, sheet, screen, first, true)])));
                if !others.is_empty() {
                    kids.push(Some(strong(t!("Also"))));
                    kids.push(Some(card(others.iter().map(|r| reason(ui, sheet, screen, r, false)).collect())));
                }
            }
        },
    }
    kids.push(problem("WH.problem", app.problem_of(screen.as_deref())));
    let buttons = kids![space(), done(ui, sheet, "why.done", true)];
    frame(ui, sheet, "why-sheet", t!("Why it does not sync"), column(MEDIUM, kids), buttons, None).width(480.0)
}

fn reason(ui: &Rc<Ui>, sheet: &Sheet, screen: &Screen, r: &why_screen::Row, first: bool) -> Option<Node> {
    use names::wh;
    let (app, why) = (&ui.app, r.why.as_ref()?);
    let level = why.level();
    let (icon, color) = match level {
        why::Level::Stop => (shapes::STOP, paint().danger),
        why::Level::Warn => (shapes::WARNING, paint().dim),
        _ => (shapes::INFO, paint().dim),
    };
    // The main device brings its group back instead of leaving it.
    let advice = if r.button == wh::RESTORE {
        Some(t!("Restore the group on this device with its recovery key."))
    } else {
        told::advice(why)
    };
    let code = if why.detail.is_empty() { why.code.clone() } else { format!("{}: {}", why.code, why.detail) };
    let helps = !r.button.is_empty() && (app.system.updates_itself() || r.button != wh::UPDATE);
    let help = helps.then(|| {
        let (ui, sheet, button) = (ui.clone(), sheet.clone(), r.button.clone());
        let look = if r.button == wh::LEAVE { Look::Danger } else { Look::Normal };
        press_as(screen, &r.button, help_of(&r.button), look, move || go(&ui, &sheet, &button))
    });
    let text = label(told::why(why)).size(if first { 16.0 } else { 14.0 });
    let text = if first { text.bold() } else { text };
    let kids = kids![
        line(icon, text, color, 20.0),
        advice.map(|text| dim(text, 13.0)),
        app.tell.details().then(|| dim(code, 12.0).mono().selects()),
        help.flatten().map(|b| b.across(Align::Start)),
    ];
    Some(column(4.0, kids).key(why.code.clone()).id(format!("why-{}", why.code)))
}

fn help_of(button: &str) -> String {
    use names::wh;
    match button {
        wh::ON => t!("Turn on"),
        wh::INTERNET_ON => t!("Turn on Internet"),
        wh::SERVER => t!("Server"),
        wh::TRUST => t!("Trust this network"),
        wh::RESTORE => t!("Restore the group"),
        wh::UPDATE => t!("Update CBB"),
        _ => t!("Leave the group"),
    }
}

fn go(ui: &Rc<Ui>, sheet: &Sheet, button: &str) {
    use names::wh;
    let app = &ui.app;
    match button {
        wh::SERVER => app.open(Kind::Server(String::new())),
        wh::RESTORE => app.open(Kind::Move),
        wh::UPDATE => {
            app.leave(sheet);
            // The window's card has the command of a package manager.
            if app.update_command().is_empty() {
                let installs = app.clone();
                app.go(async move { installs.install_update().await });
            }
        }
        wh::LEAVE => super::cards::asks_leave(app),
        _ => app.go(app.press(names::WH, button, None)),
    }
}

// MARK: The server

/// The link that the person types or scans.
#[derive(Default)]
struct Link {
    typed: RefCell<String>,
    scans: Cell<bool>,
    seen: RefCell<SeenCode>,
}

pub fn server(ui: &Rc<Ui>, sheet: &Sheet) -> Node {
    let app = &ui.app;
    let screen = app.screen(names::SV);
    let own = ui.of(sheet, "link", Link::default);
    let kids = match screen.as_ref().zip(content!(screen.as_deref(), Server)) {
        None => kids![loading()],
        Some((screen, at)) => {
            let mut kids = vec![away(Some(screen)), Some(now(at)), problem("SV.problem", app.problem_of(Some(screen)))];
            if let Some(next) = &at.next {
                own.typed.take();
                own.scans.set(false);
                kids.extend(next_of(ui, screen, next));
            } else if at.main {
                kids.extend(another(ui, screen, &own));
            }
            kids
        }
    };
    let buttons = kids![space(), done(ui, sheet, "server.done", false)];
    frame(ui, sheet, "server", t!("Server"), column(MEDIUM, kids), buttons, None).width(480.0)
}

fn fact(id: &str, name: String, value: String, bad: bool) -> Node {
    let p = paint();
    let value = label(value).id(id).align(Align::End).selects().color(if bad { p.danger } else { p.text });
    row(MEDIUM, kids![dim(name, 14.0), value.grow()]).margin(sides(MEDIUM, 9.0, MEDIUM, 10.0))
}

/// The server of now, and how this device stands with it.
fn now(at: &ServerScreen) -> Node {
    let (connected, error, secret) =
        at.server.as_ref().map(|s| (s.connected, !s.error.is_empty(), s.secret_path)).unwrap_or_default();
    let fails = !connected && error;
    let state = match (connected, fails) {
        (true, _) => t!("Connected"),
        (_, true) => t!("Does not answer"),
        _ => t!("Not connected"),
    };
    let accent = paint().accent;
    let changed = || {
        let text = t!("The group is on this server now. Its devices move by themselves once they meet the group.");
        line(shapes::CHECK, label(text).id("SV.changed").color(accent).live(), accent, 18.0)
    };
    let path = || t!("The link of this server has a secret path. Whoever knows the link can use the server.");
    let main = || t!("The server is changed on the group's main device.");
    column(
        SMALL,
        kids![
            rows(kids![
                fact("SV.server", t!("Server"), devices::server(at.server.as_ref()), false),
                fact("SV.state", t!("State"), state, fails),
            ]),
            at.changed.then(changed),
            secret.then(|| dim(path(), 13.0).id("SV.secret")),
            (!at.main).then(|| dim(main(), 13.0).id("SV.main")),
        ],
    )
}

/// The link of another server, and the way back to the project's.
fn another(ui: &Rc<Ui>, screen: &Screen, own: &Rc<Link>) -> Vec<Option<Node>> {
    use names::sv;
    let can = screen.can(sv::LINK);
    let gives: Act = {
        let (app, own) = (ui.app.clone(), own.clone());
        Rc::new(move || {
            let can = app.screen(names::SV).is_some_and(|s| s.can(sv::LINK));
            if can && !own.typed.borrow().trim().is_empty() {
                let link = own.typed.take();
                app.go(app.press(names::SV, sv::LINK, Some(With::Code(link))));
            }
        })
    };
    let reads = {
        let (app, own) = (ui.app.clone(), own.clone());
        move |text: &str| {
            let can = app.screen(names::SV).is_some_and(|s| s.can(sv::LINK));
            if can && own.seen.borrow_mut().takes(text, Instant::now()) {
                app.go(app.press(names::SV, sv::LINK, Some(With::Code(text.to_owned()))));
            }
        }
    };
    let camera = ui.app.system.has_camera().then(|| {
        if own.scans.get() {
            return super::keys::camera(ui, Rc::new(reads));
        }
        let scans = own.clone();
        let does = move || {
            scans.scans.set(true);
            scans.seen.borrow_mut().again(Instant::now());
        };
        button("SV.scan", t!("Scan QR Code"), Look::Normal, does).enabled(can).across(Align::Start)
    });
    let typed = own.typed.borrow().clone();
    let empty = typed.trim().is_empty();
    let (takes, enters) = (own.clone(), gives.clone());
    let entry = field(typed, move |text| _ = takes.typed.replace(text))
        .id("SV.field")
        .name(t!("The server's link"))
        .hollow("cbb://server?…")
        .mono()
        .enters(enters);
    let go = press_as(screen, sv::LINK, t!("Continue"), Look::Accent, move || gives());
    vec![
        Some(strong(t!("Another server"))),
        camera,
        Some(entry),
        go.map(|b| b.enabled(can && !empty).across(Align::Start)),
        press(ui, screen, sv::PROJECT, t!("Back to cbb.tools"), Look::Normal).map(|b| b.across(Align::Start)),
        Some(dim(t!("A server of your own prints its link and QR code when it starts."), 13.0)),
    ]
}

/// What the change means, before the person says yes.
fn next_of(ui: &Rc<Ui>, screen: &Screen, next: &server_screen::Next) -> Vec<Option<Node>> {
    use names::sv;
    let to = if next.project { "cbb.tools".to_owned() } else { next.address.clone() };
    let means = t!(
        "Every device of the group moves to this server. One that is off now moves once it meets the group on the local network, or while the earlier server still runs."
    );
    let wait = screen.wait.as_ref().map(|_| screen.waits()).filter(|w| *w != What::Engine);
    let text = |what| if what == What::Server { t!("Connecting to the server…") } else { waiting(what) };
    vec![
        Some(strong(t!("Change the group's server?"))),
        Some(rows(kids![fact("SV.next", t!("New server"), to, false)])),
        Some(label(means)),
        wait.map(|what| waits("SV.wait", text(what), None)),
        Some(wrap(
            SMALL,
            kids![
                press(ui, screen, sv::CHANGE, t!("Change the server"), Look::Accent),
                press(ui, screen, sv::STAY, t!("Cancel"), Look::Normal),
            ],
        )),
    ]
}

// MARK: The copies of the group

/// The devices with a copy, for the row in Settings.
pub fn copies_of(devices: &[Device]) -> String {
    let names: Vec<String> = devices.iter().filter(|d| d.group_copy == Some(true)).map(Reads::shown).collect();
    if names.is_empty() { t!("Only on this device") } else { words::list(names) }
}

pub fn copies(ui: &Rc<Ui>, sheet: &Sheet) -> Node {
    let app = &ui.app;
    let screen = app.screen(names::GC);
    let kids = match screen.as_ref().zip(content!(screen.as_deref(), Copies)) {
        None => kids![loading()],
        Some((screen, copies)) => {
            let keepers = if copies.devices.is_empty() {
                dim(t!("No other computer or phone is in the group."), 14.0)
            } else {
                rows(copies.devices.iter().map(|r| keeps(ui, screen, r)).collect())
            };
            let bad = |id: &str, text: String| label(text).id(id).color(paint().danger).size(13.0);
            let lost = if !copies.recovery {
                Some(bad("GC.recovery", t!("The group has no recovery key, so a copy brings nothing back.")))
            } else if copies.alone {
                let text = t!("No other device has the present copy: if this device is lost now, the group is lost.");
                Some(bad("GC.alone", text))
            } else {
                None
            };
            let means =
                t!("If this device is lost, the recovery key brings the group back from a copy on another device.");
            kids![
                away(Some(screen)),
                keepers,
                dim(means, 13.0),
                lost,
                problem("GC.problem", app.problem_of(Some(screen)))
            ]
        }
    };
    let buttons = kids![space(), done(ui, sheet, "copies.done", true)];
    frame(ui, sheet, "copies", t!("Copy of the group"), column(MEDIUM, kids), buttons, None).width(480.0)
}

fn keeps(ui: &Rc<Ui>, screen: &Screen, r: &copies_screen::Row) -> Option<Node> {
    use copies_screen::State;
    let device = r.device.as_ref()?;
    let button = if r.keeps { names::gc::DROP } else { names::gc::KEEP };
    let state = match r.state() {
        State::Present => t!("Has the present copy"),
        State::Old => t!("Has an old copy"),
        _ if r.keeps => t!("No copy yet: it comes once the two devices meet"),
        _ => t!("Keeps no copy"),
    };
    let (app, id) = (ui.app.clone(), device.id.clone());
    let changes = move |_| {
        let with = With::Device(DeviceChoice { device: id.clone(), ..Default::default() });
        app.go(app.press(names::GC, button, Some(with)));
    };
    let keeps = switch(r.keeps, changes)
        .id(button)
        .name(device.shown())
        .hint(state.clone())
        .enabled(r.can && screen.can(button))
        .down(Align::Middle);
    let words = column(2.0, kids![label(device.shown()), dim(state, 12.0)]).grow().down(Align::Middle);
    Some(row(MEDIUM, kids![words, keeps]).key(device.id_hex()).margin(edges(MEDIUM, 6.0)))
}
