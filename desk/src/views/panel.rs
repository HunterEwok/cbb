// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The card of the chosen device (DC), beside the devices.

use std::rc::Rc;
use std::time::Duration;

use crate::api::pending::Stage;
use crate::api::screen_press::With;
use crate::api::{Device, DeviceScreen, Screen};
use crate::clock;
use crate::look::shapes::{self, Drawing};
use crate::model::devices::{self, Form, Reads};
use crate::model::logic::ScreenReads;
use crate::model::sheet::{Line, Question};
use crate::model::{App, about};
use crate::{aside, content, names, t};

use super::Ui;
use super::parts::{
    LARGE, MEDIUM, SMALL, away, card, chips, dim, icon_of, line, online, press, problem, rows, times, waits,
};
use crate::kids;
use crate::ui::menu;
use crate::ui::plan::{Fill, edges, sides};
use crate::ui::touch;
use crate::ui::{Align, Look, Node, column, label, paint, picture, pile, push, row, scroll};

pub fn view(ui: &Rc<Ui>, d: &Device) -> Node {
    let (p, s) = (paint(), paint().theme.style);
    // The screen of the device chosen before is not this one's.
    let screen = ui
        .app
        .screen(names::DC)
        .filter(|s| content!(Some(&**s), Device).and_then(|c| c.device.as_ref()).is_some_and(|about| about.id == d.id));
    let inside = column(LARGE, kids![head(ui, d), screen.as_ref().and_then(|s| of_screen(ui, s)), more(ui, d)]);
    if ui.plain {
        return scroll(inside).key(d.id_hex()).id("panel");
    }
    pile(kids![scroll(inside.margin(edges(LARGE, LARGE))).key(d.id_hex())])
        .key("panel")
        .id("panel")
        .width(360.0)
        .margin(sides(0.0, 0.0, MEDIUM, MEDIUM))
        .ground(Fill::Flat(p.background))
        .line(p.line, s.stroke.max(1.0))
        .radius(s.card)
}

fn head(ui: &Rc<Ui>, d: &Device) -> Node {
    let version = if d.version.is_empty() { String::new() } else { format!("CBB {}", d.version) };
    let open = d.self_ && ui.app.system.keys_lie_open();
    let keys = if open { t!("Keys in an unencrypted file") } else { devices::keys(d.key()) };
    let about = [devices::system_with_version(d), version, keys];
    let about = about.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    let color = if devices::is_online(d) { paint().accent } else { paint().dim };
    let words = kids![
        label(d.shown()).id("panel.name").mono().bold().size(20.0).lines(2).heading(),
        label(online(d)).id("panel.online").size(13.0).color(color),
        chips(d),
        dim(about, 12.0),
    ];
    row(MEDIUM, kids![icon_of(d, 56.0).down(Align::Start), column(4.0, words).grow()])
}

// MARK: What this device may do to it

fn of_screen(ui: &Rc<Ui>, screen: &Rc<Screen>) -> Option<Node> {
    let card = content!(Some(&**screen), Device)?;
    let why = ui.app.problem_of(Some(screen));
    let accent = paint().accent;
    let done = said(&card.done).filter(|_| why.is_none());
    let done = done.map(|text| line(shapes::CHECK, label(text).id("DC.done").color(accent).live(), accent, 18.0));
    let me = card.device.as_ref().is_some_and(|d| d.self_);
    let admins = t!("This device is no admin of the group: only the main device and admins add devices.");
    let kids = kids![
        away(Some(screen)),
        muted(ui, screen, card),
        card.waits.as_ref().map(|w| pending(ui, screen, w.stage())),
        problem("DC.problem", why),
        done,
        icons(ui, screen, card),
        actions(ui, screen),
        why_grey(card).map(|text| dim(text, 12.0).id("DC.why")),
        (!card.manages && !me).then(|| dim(admins, 12.0)),
    ];
    Some(column(MEDIUM, kids).key("card"))
}

/// A muted device: until when, and the way back.
fn muted(ui: &Rc<Ui>, screen: &Screen, of: &DeviceScreen) -> Option<Node> {
    let standing = of.device.as_ref().and_then(|d| d.standing.as_ref()).filter(|s| s.muted);
    if standing.is_none() && !screen.has(names::dc::UNMUTE) {
        return None;
    }
    let until = standing.and_then(|s| clock::until(s.muted_until_ms, clock::now_ms()));
    let text = until.map_or_else(|| t!("Muted"), |until| t!("Muted until %@", until));
    let danger = paint().danger;
    let says = line(shapes::SPEAKER_OFF, label(text).color(danger), danger, 18.0).grow().down(Align::Middle);
    let back = press(ui, screen, names::dc::UNMUTE, t!("Unmute"), Look::Normal);
    Some(card(kids![row(SMALL, kids![says, back])]))
}

/// Whom the action waits for, and Cancel where it has a way back.
fn pending(ui: &Rc<Ui>, screen: &Screen, stage: Stage) -> Node {
    let text = if stage == Stage::Cancelling {
        t!("Cancelling…")
    } else {
        t!("Waiting for %@ to confirm…", about(screen))
    };
    waits("DC.wait", text, press(ui, screen, names::dc::CANCEL, t!("Cancel"), Look::Normal))
}

fn said(what: &str) -> Option<String> {
    Some(match what {
        names::dc::PASTE => t!("Pasted."),
        names::dc::ACTION => t!("Done."),
        names::dc::ACTIONS_OFF => t!("The quick actions are off there."),
        _ => return None,
    })
}

/// What this app leaves out of the card: text is pasted from the phones, and
/// the quick actions go with it (docs/parity.md).
fn drawn(button: &str) -> bool {
    !matches!(button, names::dc::PASTE | names::dc::ACTION | names::dc::ACTIONS_OFF)
}

/// Why some buttons cannot be pressed now; what waits says so itself.
fn why_grey(card: &DeviceScreen) -> Option<String> {
    let offline = card.grey.iter().any(|g| g.why == "offline" && drawn(&g.button));
    let in_file = card.grey.iter().any(|g| g.why == "file_key");
    let why = [
        offline.then(|| t!("It is offline: some of this needs it online.")),
        in_file.then(|| t!("It cannot be an admin: its keys are in a file, which anybody can copy.")),
    ];
    let why: Vec<String> = why.into_iter().flatten().collect();
    (!why.is_empty()).then(|| why.join(" "))
}

fn icons(ui: &Rc<Ui>, screen: &Screen, of: &DeviceScreen) -> Option<Node> {
    use names::dc;
    let device = of.device.as_ref().map(Reads::id_hex).unwrap_or_default();
    let send = tall(screen, dc::SEND_FILES, shapes::SEND, t!("Send files")).map(|send| {
        let app = ui.app.clone();
        send.opens(move || {
            let picks = |folder: bool| {
                let (app, device) = (app.clone(), device.clone());
                move || {
                    let (picks, device) = (app.clone(), device.clone());
                    app.go(async move { picks.pick_for(device, folder).await });
                }
            };
            vec![
                menu::line(t!("Files"), picks(false)).id("send.files"),
                menu::line(t!("Folder"), picks(true)).id("send.folder"),
            ]
        })
    });
    let mute = tall(screen, dc::MUTE, shapes::SPEAKER_OFF, t!("Mute")).map(|mute| {
        let app = ui.app.clone();
        let means = || t!("Its copies then reach no device of the group; it still takes theirs.");
        mute.hint(means()).opens(move || {
            let app = app.clone();
            let mutes = move |ms| app.go(app.say(names::DC, dc::MUTE, Some(With::ForMs(ms))));
            let mut lines = vec![menu::says(means()), menu::between()];
            lines.extend(times(mutes));
            lines
        })
    });
    (send.is_some() || mute.is_some()).then(|| row(SMALL, vec![send, mute]))
}

/// An icon over its name.
fn tall(screen: &Screen, button: &str, icon: &'static Drawing, text: String) -> Option<Node> {
    if !screen.has(button) {
        return None;
    }
    let accent = paint().accent;
    let word = label(text.clone()).size(12.0).color(accent).centred().quiet();
    let kid = column(4.0, kids![picture(icon, 22.0, accent).across(Align::Middle), word]);
    let push = push(Look::Normal, kid, || {}).key(button).id(button).name(text).enabled(screen.can(button));
    Some(push.grow().filled().pad(edges(4.0, 10.0)).radius(paint().theme.style.card))
}

/// What an action asks before it goes.
type Asks = Rc<dyn Fn(&Rc<App>) -> Question>;

fn actions(ui: &Rc<Ui>, screen: &Rc<Screen>) -> Option<Node> {
    use names::dc;
    let name = about(screen);
    let wide = |button: &'static str, icon, text: String, danger: bool, asks: Asks| {
        let app = ui.app.clone();
        wide(screen, button, icon, text, danger, move || app.ask(asks(&app)))
    };
    // A question whose yes is the press.
    let asks = |button: &'static str, title: String, yes: String, text: String, danger: bool| {
        let question = move |app: &Rc<App>| {
            let app = app.clone();
            let does = move |_| app.go(app.say(names::DC, button, None));
            let question = Question::new(button, title.clone(), yes.clone(), does).text(text.clone());
            if danger { question.danger() } else { question }
        };
        Rc::new(question) as Rc<dyn Fn(&Rc<App>) -> Question>
    };
    let renames = {
        let name = name.clone();
        move |app: &Rc<App>| {
            let app = app.clone();
            let does = move |name| app.go(app.say(names::DC, dc::RENAME, Some(With::Name(name))));
            let line = Line {
                label: t!("Name"),
                first: name.clone(),
                secret: false,
                fits: Box::new(|name| !name.trim().is_empty()),
            };
            let question = Question::new(dc::RENAME, t!("Rename %@", name), t!("Rename"), does);
            question.text(t!("Every device of the group shows the new name.")).line(line)
        }
    };
    let (admin, take) = (t!("Make it an admin"), t!("Remove admin rights"));
    let (makes, again, takes) = (
        t!("It can then start adding devices; you confirm each one on the main device."),
        t!("You then confirm here each device that it adds."),
        t!("It stays in the group and syncs as before, but no longer adds devices."),
    );
    let removes = {
        let (app, screen) = (ui.app.clone(), screen.clone());
        move || ask_remove(&app, &screen)
    };
    let all = kids![
        wide(dc::RENAME, shapes::PENCIL, t!("Rename"), false, Rc::new(renames)),
        wide(
            dc::MAKE_ADMIN,
            shapes::STAR,
            admin.clone(),
            false,
            asks(dc::MAKE_ADMIN, t!("Make %@ an admin?", name), admin, makes, false),
        ),
        wide(
            dc::ASK_AGAIN,
            shapes::QUESTION,
            t!("Ask me again about its devices"),
            false,
            asks(dc::ASK_AGAIN, t!("Ask again about the devices that %@ adds?", name), t!("Ask again"), again, false,),
        ),
        wide(
            dc::TAKE_ADMIN,
            shapes::STAR_OFF,
            take.clone(),
            true,
            asks(dc::TAKE_ADMIN, t!("Remove admin rights from %@?", name), take, takes, true),
        ),
        self::wide(screen, dc::REMOVE, shapes::TRASH, t!("Remove"), true, removes),
    ];
    all.iter().any(Option::is_some).then(|| rows(all))
}

pub fn ask_remove(app: &Rc<App>, screen: &Screen) {
    let removes = app.clone();
    let does = move |_| removes.go(removes.say(names::DC, names::dc::REMOVE, None));
    let text = t!("It will no longer sync with your devices. To use it in the group again, add it again.");
    let question = Question::new(names::dc::REMOVE, t!("Remove %@?", about(screen)), t!("Remove"), does);
    app.ask(question.text(text).danger());
}

fn wide(
    screen: &Screen,
    button: &str,
    icon: &'static Drawing,
    text: String,
    danger: bool,
    does: impl Fn() + 'static,
) -> Option<Node> {
    if !screen.has(button) {
        return None;
    }
    let look = if danger { Look::PlainDanger } else { Look::Plain };
    let kid = line(icon, label(text.clone()).color(look.ink()).quiet(), look.ink(), 18.0);
    let push = push(look, kid, does).key(button).id(button).name(text).enabled(screen.can(button));
    Some(push.radius(0.0).min_height(40.0).filled().pad(edges(MEDIUM, 8.0)))
}

// MARK: What the group knows of it

fn more(ui: &Rc<Ui>, d: &Device) -> Node {
    let accent = paint().accent;
    let shows = ui.shows_more.get();
    let turns = ui.clone();
    let mark = picture(if shows { shapes::LESS } else { shapes::FORWARD }, 16.0, accent).down(Align::Middle);
    let word = label(t!("More")).color(accent).quiet();
    let turn = push(Look::Plain, row(4.0, kids![mark, word]), move || turns.shows_more.set(!shows))
        .id("more")
        .name(t!("More"))
        .on(shows)
        .across(Align::Start)
        .pad(sides(6.0, 4.0, 8.0, 4.0));
    let hidden = matches!(devices::form(d), Form::Phone | Form::Tablet);
    let address = if d.mac.is_empty() {
        hidden.then(|| fact(t!("MAC address"), t!("hidden by the system"), false))
    } else {
        Some(fact(t!("MAC address"), d.mac.clone(), true))
    };
    let facts = || {
        rows(kids![
            fact(t!("Type"), devices::form(d).title(), false),
            fact(t!("Role"), devices::role(d), false),
            d.group_copy.map(|copy| {
                fact(t!("Copy of the group"), if copy { t!("Up to date") } else { t!("Out of date") }, false)
            }),
            address,
            (!devices::is_online(d) && d.last_seen_ms > 0).then(|| fact(
                t!("Last seen"),
                devices::seen(d.last_seen_ms),
                false
            )),
            identity(ui, d),
        ])
    };
    column(SMALL, kids![turn, shows.then(facts)]).key("more")
}

fn fact(name: String, value: String, mono: bool) -> Node {
    let said = format!("{name}: {value}");
    let text = label(value.clone()).lines(1).align(Align::End).size(if mono { 13.0 } else { 14.0 });
    let text = if mono { text.mono() } else { text };
    row(SMALL, kids![dim(name, 14.0).down(Align::Middle), text.grow().down(Align::Middle).tip(value)])
        .name(said)
        .min_height(38.0)
        .margin(edges(MEDIUM, 0.0))
}

/// The device ID in one line; a click copies it whole.
fn identity(ui: &Rc<Ui>, d: &Device) -> Node {
    let id = d.id_hex();
    let copied = ui.copied.borrow().as_deref() == Some(&id);
    let (p, copies, tip) = (paint(), ui.clone(), id.clone());
    let value = if copied {
        label(t!("Copied")).color(p.accent).align(Align::End).live()
    } else {
        label(id.clone()).mono().size(13.0).lines(1)
    };
    let (drawing, color) = if copied { (shapes::CHECK, p.accent) } else { (shapes::COPY, p.dim) };
    let kid = row(
        SMALL,
        kids![
            dim(t!("Device ID"), 14.0).down(Align::Middle),
            value.grow().down(Align::Middle),
            picture(drawing, 16.0, color).down(Align::Middle),
        ],
    );
    let does = move || {
        copies.app.system.copy_text(&id);
        copies.copied.replace(Some(id.clone()));
        let ui = copies.clone();
        copies.app.go(async move {
            aside(|| std::thread::sleep(Duration::from_millis(1500))).await;
            ui.copied.replace(None);
            touch();
        });
    };
    push(Look::Plain, kid, does)
        .id("device-id")
        .name(t!("Device ID"))
        .hint(t!("Copies it"))
        .tip(tip)
        .radius(0.0)
        .min_height(38.0)
        .filled()
        .pad(edges(MEDIUM, 4.0))
}
