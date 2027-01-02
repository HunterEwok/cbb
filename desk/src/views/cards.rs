// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The cards over the devices: an update, what stops the group here, its
//! notices (NT) and the files on their way (FL).

use std::rc::Rc;

use crate::api::process_answer::Card;
use crate::api::screen::wait::What;
use crate::api::screen_press::{OfNotice, With};
use crate::api::{Notice, Screen, files_screen, notices_screen};
use crate::clock;
use crate::look::shapes;
use crate::model::devices::{self, Reads};
use crate::model::logic::ScreenReads;
use crate::model::sheet::{Kind, Line, Question};
use crate::model::{may_allow, told};
use crate::{content, names, t, words};

use super::parts::{MEDIUM, SMALL, card, dim, line, link, press_as, problem, strong, sum, waiting, waits};
use super::{Ui, guide};
use crate::kids;
use crate::ui::plan::Edges;
use crate::ui::{Align, Look, Node, button, column, icon_as, label, paint, picture, progress, row, scroll, wrap};

pub fn view(ui: &Rc<Ui>) -> Option<Node> {
    let mut cards = vec![update(ui), alerts(ui), closed(ui), notices(ui), lost_phone(ui)];
    cards.extend(files(ui).into_iter().map(Some));
    // They never push the devices out of the window.
    let most = (ui.height.get() * 0.42).max(140.0);
    cards.iter().any(Option::is_some).then(|| scroll(column(MEDIUM, cards)).key("cards").max_height(most))
}

/// A newer release that the group passed around.
fn update(ui: &Rc<Ui>) -> Option<Node> {
    let app = &ui.app;
    let version = app.update();
    if version.is_empty() {
        return None;
    }
    let command = app.update_command();
    let mark = picture(shapes::DOWNLOAD, 24.0, paint().accent).down(Align::Middle);
    let out = label(t!("CBB %@ is out.", version));
    let inside = if command.is_empty() {
        let installs = app.clone();
        let does = move || {
            let app = installs.clone();
            installs.go(async move { app.install_update().await });
        };
        let does = button("update", t!("Update to %@", version), Look::Accent, does).enabled(!app.busy());
        kids![mark, out.grow().down(Align::Middle), does.down(Align::Middle)]
    } else {
        // A package manager installed CBB here and updates it: its command, to copy.
        let (copies, text) = (app.clone(), command.clone());
        let how = dim(t!("To install it, run in a terminal:"), 14.0);
        let words = column(SMALL, kids![out, how, label(command).mono().size(13.0).selects()]).grow();
        let copy = button("update.copy", t!("Copy"), Look::Normal, move || copies.system.copy_text(&text));
        kids![mark, words, copy.down(Align::Middle)]
    };
    Some(card(kids![row(MEDIUM, inside)]).key("update"))
}

/// What stops the group here, and the mute of this device, which it ends itself.
fn alerts(ui: &Rc<Ui>) -> Option<Node> {
    let app = &ui.app;
    let state = app.state()?;
    let engine = state.engine.as_ref()?;
    let mut lines = Vec::new();
    let danger = paint().danger;
    let says = |text: String| Some(line(shapes::WARNING, label(text).color(danger), danger, 18.0));
    if let Some(standing) = engine.standing.as_ref().filter(|s| s.muted) {
        lines.push(says(match clock::until(standing.muted_until_ms, clock::now_ms()) {
            Some(until) => t!("This device is muted until %@: its copies do not reach the group.", until),
            None => t!("This device is muted: its copies do not reach the group."),
        }));
        if let Some(me) = app.this().filter(|me| devices::may(me, "unmute")) {
            let can = app.screen(names::HM).is_some_and(|s| s.can(names::hm::MUTE));
            let mutes = app.clone();
            let does = move || mutes.go(mutes.mute(&me.id_hex(), false, 0));
            lines.push(Some(button("unmute", t!("Unmute"), Look::Normal, does).enabled(can).across(Align::Start)));
        }
    }
    let newer = state.why.iter().find(|w| w.code == "newer").and_then(|w| w.value.parse::<u64>().ok());
    if let Some(records) = newer.filter(|n| *n > 0) {
        lines.push(says(t!("The group holds %lld records of a later version: update CBB to read them.", records)));
    }
    (!lines.is_empty()).then(|| card(lines).key("alerts"))
}

/// The group is closed and this device still in it (LV3).
fn closed(ui: &Rc<Ui>) -> Option<Node> {
    let text = t!("Devices that were off learn it from this device. When they have all been on, leave the group here.");
    let kids = || kids![strong(t!("The group was closed.")), dim(text, 14.0), leave(ui).across(Align::Start)];
    ui.app.group_closed().then(|| card(kids()).key("closed"))
}

/// Leaves the group, or closes it on its main device, after the question.
pub fn leave(ui: &Rc<Ui>) -> Node {
    let app = ui.app.clone();
    let text = if app.closes() { t!("Close the group") } else { t!("Leave the group") };
    button("leave", text, Look::Danger, move || asks_leave(&app)).enabled(!ui.app.busy())
}

pub fn asks_leave(app: &Rc<crate::model::App>) {
    let leaves = app.clone();
    app.go(async move { leaves.ask_leave().await });
}

/// How not to lose the group with its main device, told once (NT7).
fn lost_phone(ui: &Rc<Ui>) -> Option<Node> {
    let app = &ui.app;
    if !app.is_root() || app.settings.lost_phone_closed() {
        return None;
    }
    let (browses, closes) = (app.clone(), app.clone());
    let text = t!(
        "Keep the recovery key apart from this device: if the device is lost, only that key moves the group to another one."
    );
    let opens = move || browses.system.browse(&guide("lost-device"));
    let words = kids![
        strong(t!("Lost a phone?")),
        dim(text, 14.0),
        link("lost-phone.guide", t!("If a device is lost or stolen"), opens).across(Align::Start),
    ];
    let close = icon_as("lost-phone.close", shapes::CLOSE, t!("Close"), 16.0, Look::Plain, move || {
        closes.settings.set_lost_phone_closed(true);
        closes.settings_changed();
    });
    Some(card(kids![row(SMALL, kids![column(4.0, words).grow(), close.down(Align::Start)])]).key("lost-phone"))
}

// MARK: The notices of the group (NT)

fn notices(ui: &Rc<Ui>) -> Option<Node> {
    let app = &ui.app;
    let screen = app.screen(names::NT)?;
    let notices = content!(Some(&*screen), Notices)?;
    let why = app.problem_of(Some(&screen));
    if notices.notices.is_empty() && why.is_none() {
        return None;
    }
    let mut kids: Vec<Option<Node>> = notices.notices.iter().map(|row| notice(ui, &screen, row)).collect();
    kids.push((screen.waits() == What::Card).then(|| waits("NT.wait", waiting(What::Card), None)));
    kids.push(problem("NT.problem", why));
    Some(card(kids).key("notices"))
}

fn arg(n: &Notice, name: &str) -> String {
    n.args.get(name).cloned().unwrap_or_default()
}

fn notice(ui: &Rc<Ui>, screen: &Screen, r: &notices_screen::Row) -> Option<Node> {
    use names::nt;
    let app = &ui.app;
    let n = r.notice.as_ref()?;
    let why = arg(n, "why");
    let close = r.buttons.iter().any(|b| b == nt::CLOSE).then(|| {
        let (app, id) = (app.clone(), n.id.clone());
        let this = move || Some(With::Notice(OfNotice { id: id.clone(), card: None }));
        let does = move || app.go(app.press(names::NT, nt::CLOSE, this()));
        icon_as(nt::CLOSE, shapes::CLOSE, t!("Close"), 16.0, Look::Plain, does)
            .enabled(screen.can(nt::CLOSE))
            .down(Align::Start)
    });
    let mut buttons: Vec<Option<Node>> =
        r.buttons.iter().filter(|b| *b != nt::CLOSE).map(|name| Some(of_notice(ui, screen, n, name))).collect();
    if n.kind == "refused" && may_allow(&why) {
        let allows = app.clone();
        let does = move || {
            let (app, why) = (allows.clone(), why.clone());
            allows.go(async move { app.allow(&why).await });
        };
        buttons.push(Some(button("allow", t!("Allow"), Look::Normal, does).enabled(!app.busy())));
    }
    let text = label(told::notice(r, &app.device_names())).selects();
    let first = row(SMALL, kids![line(shapes::INFO, text, paint().dim, 18.0).grow(), close]);
    Some(column(SMALL, kids![first, (!buttons.is_empty()).then(|| wrap(SMALL, buttons))]).key(n.id.clone()))
}

/// A button of a notice, after its question where the press is for good.
fn of_notice(ui: &Rc<Ui>, screen: &Screen, n: &Notice, name: &str) -> Node {
    use names::nt;
    let app = ui.app.clone();
    let (id, yubikey) = (n.id.clone(), arg(n, "yubikey"));
    let gone = if n.args.contains_key("yubikey") { t!("The YubiKey is gone") } else { t!("The sheet is destroyed") };
    let (text, does): (String, Rc<dyn Fn()>) = match name {
        nt::NOT_ME => {
            let asks = move || {
                let leaves = app.clone();
                let text = t!(
                    "Only the recovery key changes the main device, and nothing undoes it. Leave the group on each of your devices, then make a new group and join them to it."
                );
                let title = t!("Someone has the group's recovery key");
                let question = Question::new(nt::NOT_ME, title, t!("Leave the group"), move |_| asks_leave(&leaves));
                app.ask(question.text(text).danger());
            };
            (t!("This wasn't me"), Rc::new(asks))
        }
        nt::ANSWER => {
            let request = arg(n, "request");
            (t!("Answer"), Rc::new(move || app.join_with(names::AD, None, &request)))
        }
        nt::ERASE => {
            let asks = move || {
                let (erases, id) = (app.clone(), id.clone());
                let does = move |pin: String| {
                    let with = With::Notice(OfNotice { id, card: Some(Card { pin, ..Default::default() }) });
                    erases.go(erases.press(names::NT, nt::ERASE, Some(with)));
                };
                let text = t!(
                    "The recovery key that you used goes from the YubiKey %@. The new recovery key stays good.",
                    yubikey
                );
                let title = t!("Erase the recovery key from the YubiKey?");
                app.ask(Question::new(nt::ERASE, title, t!("Erase"), does).text(text).danger().line(Line {
                    label: t!("The YubiKey's PIN"),
                    first: String::new(),
                    secret: true,
                    fits: Box::new(|pin| !pin.is_empty()),
                }));
            };
            (t!("Erase from the YubiKey"), Rc::new(asks))
        }
        nt::GONE => {
            let yes = gone.clone();
            let asks = move || {
                let (drops, id) = (app.clone(), id.clone());
                let does = move |_| {
                    drops.go(drops.press(names::NT, nt::GONE, Some(With::Notice(OfNotice { id, card: None }))))
                };
                let text = t!("CBB asks about it no more. Whoever finds that key can take the group of its time over.");
                let title = t!("Is the recovery key that you used gone?");
                app.ask(Question::new(nt::GONE, title, yes.clone(), does).text(text).danger());
            };
            (gone, Rc::new(asks))
        }
        nt::MOVE => (t!("Move the group"), Rc::new(move || app.open(Kind::Move))),
        _ => {
            let device = arg(n, "device");
            (t!("Open the device"), Rc::new(move || app.select(&device)))
        }
    };
    button(name, text, Look::Normal, move || does()).key(name).enabled(screen.can(name))
}

// MARK: Files on their way (FL)

fn files(ui: &Rc<Ui>) -> Vec<Node> {
    let Some(screen) = ui.app.screen(names::FL) else { return Vec::new() };
    let Some(files) = content!(Some(&*screen), Files) else { return Vec::new() };
    // The service saves them by itself; the app with the engine inside does it at once.
    let came = files.came.iter().map(|came| {
        let from = came.origin.as_ref().map(Reads::shown).unwrap_or_default();
        let words = column(2.0, kids![strong(t!("Files from %@", from)), came.sum.as_ref().map(sum)]);
        let inside = line(shapes::DOWNLOAD, words, paint().accent, 22.0);
        card(kids![inside]).key(format!("came{}", hex(&came.id))).id("FL.came")
    });
    let coming = files.coming.iter().map(|m| {
        let from = m.device.as_ref().map(Reads::shown).unwrap_or_default();
        moving(format!("coming{}", hex(&m.id)), t!("On the way from %@", from), None, m.done, m.total)
    });
    came.chain(coming).chain(files.going.iter().map(|g| going(ui, &screen, g))).collect()
}

/// The files that go to one device, for a page where the cards of the group are not.
pub(super) fn going_to(ui: &Rc<Ui>, device: &[u8]) -> Vec<Node> {
    let Some(screen) = ui.app.screen(names::FL) else { return Vec::new() };
    let Some(files) = content!(Some(&*screen), Files) else { return Vec::new() };
    let to = |g: &&files_screen::Going| g.device.as_ref().is_some_and(|d| d.id == device);
    files.going.iter().filter(to).map(|g| going(ui, &screen, g)).collect()
}

fn hex(id: &[u8]) -> String {
    crate::files::hex(id)
}

fn going(ui: &Rc<Ui>, screen: &Screen, g: &files_screen::Going) -> Node {
    use names::fl;
    let app = &ui.app;
    let to = g.device.as_ref().map(Reads::shown).unwrap_or_default();
    let key = format!("going{}", g.number);
    let Some(why) = &g.problem else {
        return moving(key, t!("On the way to %@", to), g.sum.as_ref(), g.done, g.total);
    };
    let press = |name: &'static str, text: String, look: Look| {
        let (app, number) = (app.clone(), g.number);
        press_as(screen, name, text, look, move || app.go(app.press(names::FL, name, Some(With::Going(number)))))
    };
    let buttons =
        kids![press(fl::SEND_AGAIN, t!("Send again"), Look::Normal), press(fl::DROP, t!("Do not send"), Look::Danger),];
    let why = problem("FL9.problem", Some(app.problem_to(why, &to)));
    card(kids![strong(t!("Not sent to %@", to)), g.sum.as_ref().map(sum), why, wrap(SMALL, buttons)]).key(key)
}

fn moving(key: String, title: String, of: Option<&files_screen::Sum>, done: u64, total: u64) -> Node {
    let part = (total > 0).then(|| (done as f64 / total as f64).min(1.0));
    let sizes = || dim(t!("%@ of %@", words::size(done.min(total)), words::size(total)), 12.0);
    let bar = progress(part).name(title.clone()).margin(Edges::default());
    card(kids![strong(title), of.map(sum), bar, (total > 0).then(sizes)]).key(key).id("FL8")
}
