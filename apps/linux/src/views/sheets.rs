// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The sheets over the window, one on another, each over a darker window.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use cbb_desk::api::EngineBugResult;
use cbb_desk::model::sheet::{Join, Kind, Question, Sheet};
use cbb_desk::t;
use gtk::gdk::Key;

use super::parts::{LARGE, MEDIUM, SMALL, dim, link};
use super::{Ui, group, joining, keys, settings};
use crate::kids;
use crate::ui::panel::{Fill, edges};
use crate::ui::{Act, Align, Look, Node, button, check, column, field, label, paint, pile, row, scroll, space};

pub fn view(ui: &Rc<Ui>) -> Vec<Node> {
    let sheets = ui.app.sheets();
    let last = sheets.len();
    let one = |(i, s): (usize, &Sheet)| {
        let inside = match &*s.kind {
            Kind::Question(q) => question(ui, s, q),
            Kind::JoinNotice(join) => notice(ui, s, join),
            Kind::Bug(bug) => broke(ui, s, bug),
            Kind::Join(join) => joining::view(ui, s, join),
            Kind::Create => keys::create(ui, s),
            Kind::Move => keys::moves(ui, s),
            Kind::Settings => settings::view(ui, s),
            Kind::Why => group::why(ui, s),
            Kind::Server(_) => group::server(ui, s),
            Kind::Copies => group::copies(ui, s),
        };
        let covered = i + 1 < last;
        pile(kids![inside]).key(format!("sheet{}", s.number)).ground(Fill::Flat(paint().smoke)).covered(covered)
    };
    sheets.iter().enumerate().map(one).collect()
}

/// A sheet: its title, what is in it, which scrolls where it is long, and its
/// buttons. `enter` is what the Enter key does where no field or button takes it.
pub fn frame(
    ui: &Rc<Ui>,
    sheet: &Sheet,
    id: &str,
    title: String,
    body: Node,
    buttons: Vec<Option<Node>>,
    enter: Option<Act>,
) -> Node {
    let (p, s) = (paint(), paint().theme.style);
    let (app, leaves) = (ui.app.clone(), sheet.clone());
    let heading = label(title.clone()).id(format!("{id}.title")).size(20.0).bold().heading();
    pile(kids![column(LARGE, kids![heading, scroll(body).grow(), row(SMALL, buttons)])])
        .dialog()
        .id(id)
        .name(title)
        .max_height((ui.height.get() - 32.0).max(320.0))
        .margin(edges(8.0, 8.0))
        .across(Align::Middle)
        .down(Align::Middle)
        .ground(Fill::Flat(p.plate))
        .line(p.line, s.stroke.max(1.0))
        .radius(s.card.min(20.0))
        .pad(edges(LARGE, LARGE))
        .keys(move |chord| {
            match (chord.key, &enter) {
                (Key::Escape, _) => app.leave(&leaves),
                (Key::Return | Key::KP_Enter, Some(enter)) => enter(),
                _ => return false,
            }
            true
        })
}

/// The button that leaves the sheet.
pub fn close(ui: &Rc<Ui>, sheet: &Sheet, id: &str, text: String, focus: bool) -> Node {
    let (app, leaves) = (ui.app.clone(), sheet.clone());
    let may = ui.app.may_leave(&sheet.kind);
    button(id, text, Look::Normal, move || app.leave(&leaves)).enabled(may).focus(focus)
}

fn question(ui: &Rc<Ui>, sheet: &Sheet, q: &Question) -> Node {
    let typed = ui.of(sheet, "typed", || RefCell::new(q.line.as_ref().map(|l| l.first.clone()).unwrap_or_default()));
    let fits = q.line.as_ref().is_none_or(|l| (l.fits)(&typed.borrow()));
    let yes: Act = {
        let (app, sheet, typed) = (ui.app.clone(), sheet.clone(), typed.clone());
        Rc::new(move || {
            let Kind::Question(q) = &*sheet.kind else { return };
            if q.line.as_ref().is_none_or(|l| (l.fits)(&typed.borrow())) {
                let text = typed.take();
                app.answer(&sheet, &text);
            }
        })
    };
    let presses = yes.clone();
    let accept = button(&q.id, q.yes.clone(), if q.danger { Look::Danger } else { Look::Accent }, move || presses())
        .enabled(fits)
        .focus(q.line.is_none() && !q.danger);
    let line = q.line.as_ref().map(|line| {
        let takes = typed.clone();
        let text = typed.borrow().clone();
        let entry = field(text, move |text| _ = takes.replace(text))
            .id("question.field")
            .name(line.label.clone())
            .secret(line.secret)
            .focus(true)
            .enters(yes.clone());
        column(4.0, kids![dim(line.label.clone(), 13.0), entry])
    });
    let text = (!q.text.is_empty()).then(|| dim(q.text.clone(), 14.0).id("question.text").selects());
    let no = (!q.no.is_empty()).then(|| close(ui, sheet, "question.no", q.no.clone(), q.line.is_none() && q.danger));
    let enter = (!q.danger).then_some(yes);
    frame(ui, sheet, "question", q.title.clone(), column(MEDIUM, kids![text, line]), kids![space(), accept, no], enter)
        .width(420.0)
}

/// A box to tick whose mark the sheet keeps.
fn kept(id: &str, text: String, on: &Rc<Cell<bool>>) -> Node {
    let takes = on.clone();
    check(text, on.get(), move |now| takes.set(now)).id(id).across(Align::Start)
}

/// What a new device allows from the start, before it joins.
fn notice(ui: &Rc<Ui>, sheet: &Sheet, join: &Join) -> Node {
    let hide = ui.of(sheet, "hide", || Cell::new(false));
    let go: Act = {
        let (app, join, hide) = (ui.app.clone(), join.clone(), hide.clone());
        Rc::new(move || app.enter(&join, hide.get()))
    };
    let goes = go.clone();
    let next = button("join-notice.go", t!("Continue"), Look::Accent, move || goes()).focus(true);
    let text = if ui.app.inside() {
        t!(
            "All devices in your group are yours, so this one allows everything from the start: sync over the internet is on, and your other devices can manage it. You can turn any of this off in Settings."
        )
    } else {
        t!(
            "All devices in your group are yours, so this one allows everything from the start: your other devices can paste here and press Enter, and run quick actions such as restart and shut down. Sync over the internet is on too. You can turn any of this off in Settings."
        )
    };
    let body = column(MEDIUM, kids![dim(text, 14.0), kept("join-notice.hide", t!("Don't show again"), &hide)]);
    let buttons = kids![space(), next, close(ui, sheet, "join-notice.close", t!("Cancel"), false)];
    frame(ui, sheet, "join-notice", t!("Before you join"), body, buttons, Some(go)).width(420.0)
}

/// The report of what broke in the engine, before it goes.
fn broke(ui: &Rc<Ui>, sheet: &Sheet, bug: &EngineBugResult) -> Node {
    let always = ui.of(sheet, "always", || Cell::new(false));
    let details = ui.of(sheet, "details", || Cell::new(false));
    let allow: Act = {
        let (app, always) = (ui.app.clone(), always.clone());
        Rc::new(move || app.go(app.answer_bug(true, always.get())))
    };
    let (allows, turns) = (allow.clone(), details.clone());
    let more = link("bug.details", t!("Technical details"), move || turns.set(!turns.get())).across(Align::Start);
    let body = column(
        MEDIUM,
        kids![
            dim(
                t!(
                    "Sorry! Allow us to send a short report so that we can fix it? It holds only what broke, the versions of CBB and the system, the device's model and CBB's own records. Your texts, files, keys, device names and addresses are not in it. The report is anonymous."
                ),
                14.0
            ),
            (!bug.fixed_in.is_empty()).then(|| label(t!("Version %@ fixes this: update CBB.", bug.fixed_in))),
            bug.offer_always.then(|| kept("bug.always", t!("Always allow"), &always)),
            more,
            details.get().then(|| label(bug.report.clone()).id("bug.report").mono().size(12.0).selects()),
        ],
    );
    let yes = button("bug.allow", t!("Allow"), Look::Accent, move || allows()).focus(true);
    let buttons = kids![space(), yes, close(ui, sheet, "bug.close", t!("Cancel"), false)];
    frame(ui, sheet, "bug", t!("Oops, something broke"), body, buttons, Some(allow)).width(460.0)
}
