// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The settings: the look, the language, the group's server and, under
//! "Advanced settings", what few people change (docs/apps.md).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::api::{KeyLevel, Settings, SettingsSet};
use crate::look::shapes::{self, Drawing};
use crate::look::{Theme, tokens::THEMES};
use crate::model::devices;
use crate::model::sheet::{Kind, Sheet};
use crate::{names, t, words};

use super::Ui;
use super::parts::{LARGE, MEDIUM, SMALL, card, dim, link, problem, rows};
use super::sheets::frame;
use super::{cards, group};
use crate::kids;
use crate::ui::plan::{edges, sides};
use crate::ui::skin::Skin;
use crate::ui::touch;
use crate::ui::{
    Align, Look, Node, button, column, icon_as, label, paint, pick, picture, pile, push, row, space, switch, tiles,
    wrap,
};

const COPY: [u64; 5] = [60_000, 300_000, 900_000, 1_800_000, 3_600_000];
const SECRET: [u64; 5] = [5_000, 15_000, 30_000, 60_000, 120_000];

/// In bytes: 25 MB to 1 GB, the most that goes at once.
const SIZES: [u64; 6] = [25 << 20, 50 << 20, 100 << 20, 250 << 20, 500 << 20, 1 << 30];

#[derive(Default)]
struct Own {
    clicks: Cell<u32>,
    sign_in_problem: RefCell<Option<String>>,
    /// The sizes of files as the engine has them; nothing until it said.
    sizes: RefCell<Option<Settings>>,
    sizes_problem: RefCell<Option<String>>,
    asked: Cell<bool>,
}

pub fn view(ui: &Rc<Ui>, sheet: &Sheet) -> Node {
    let app = &ui.app;
    let own = ui.of(sheet, "own", Own::default);
    let inside = app.in_group();
    let advanced = app.settings.advanced() && inside;
    if advanced && !own.asked.replace(true) {
        app.go(ask(ui.clone(), own.clone(), None));
    }
    let mut kids = kids![
        said(ui),
        (!ui.plain).then(|| looks(ui)),
        app.system.opens_at_sign_in().map(|opens| sign_in(ui, &own, opens))
    ];
    // Out of a group no server and no advanced settings (ST6).
    if inside {
        let server = app.state().map(|s| devices::server(s.internet.as_ref().and_then(|i| i.server.as_ref())));
        let (opens, turns) = (app.clone(), app.clone());
        let server = link(names::SV, server.unwrap_or_default(), move || opens.open(Kind::Server(String::new())));
        kids.push(Some(rows(kids![
            fact(t!("Server"), server, None),
            toggle("advanced", t!("Advanced settings"), app.settings.advanced(), None, move |on| {
                turns.settings.set_advanced(on);
                turns.settings_changed();
            }),
        ])));
    }
    if advanced {
        kids.extend(advanced_ones(ui, &own));
    }
    if inside {
        let foot = if app.closes() {
            t!("This is the group's main device: closing the group ends it for every device.")
        } else {
            t!("Deletes this device's keys and the group's files here; the settings stay.")
        };
        kids.push(Some(section(None, Some(foot), kids![cards::leave(ui).across(Align::Start)])));
    }
    kids.push(Some(about(ui, &own)));
    let (leaves, this) = (app.clone(), sheet.clone());
    let done = button("settingsDone", t!("Done"), Look::Accent, move || leaves.leave(&this)).focus(true);
    frame(ui, sheet, "settings-sheet", t!("Settings"), column(LARGE, kids), kids![space(), done], None).width(480.0)
}

/// What the last change made here said, a refusal above all.
fn said(ui: &Rc<Ui>) -> Option<Node> {
    let text = label(ui.app.message()?).id("settings.message").selects().live().grow();
    let app = ui.app.clone();
    let close =
        icon_as("settings.message.close", shapes::CLOSE, t!("Close"), 16.0, Look::Plain, move || app.says(None));
    Some(card(kids![row(SMALL, kids![text, close.down(Align::Start)])]).key("said"))
}

/// Rows under a title, with what they mean below.
fn section(title: Option<String>, foot: Option<String>, inside: Vec<Option<Node>>) -> Node {
    let mut kids = kids![title.map(|text| label(paint().title(&text)).size(13.0).bold().heading())];
    kids.extend(inside);
    kids.push(foot.map(|text| dim(text, 12.0)));
    column(6.0, kids)
}

fn fact(name: String, value: Node, note: Option<String>) -> Node {
    let words = column(0.0, kids![label(name), note.map(|text| dim(text, 12.0))]).grow().down(Align::Middle);
    row(MEDIUM, kids![words, value.down(Align::Middle)]).min_height(44.0).margin(edges(MEDIUM, 4.0))
}

fn toggle(id: &str, name: String, on: bool, note: Option<String>, changes: impl Fn(bool) + 'static) -> Node {
    toggle_if(true, id, name, on, note, changes)
}

fn toggle_if(
    enabled: bool,
    id: &str,
    name: String,
    on: bool,
    note: Option<String>,
    changes: impl Fn(bool) + 'static,
) -> Node {
    let turns = switch(on, changes).id(id).name(name.clone()).hint(note.clone().unwrap_or_default()).enabled(enabled);
    fact(name, turns, note)
}

fn choice(
    enabled: bool,
    id: &str,
    name: String,
    choices: Vec<(String, String)>,
    chosen: &str,
    changes: impl Fn(&str) + 'static,
) -> Node {
    let one = pick(choices, chosen, changes).id(id).name(name.clone()).enabled(enabled).min_width(140.0);
    fact(name, one, None)
}

// MARK: The look

fn looks(ui: &Rc<Ui>) -> Node {
    let app = &ui.app;
    let now = app.settings.appearance();
    let appears = |value: &'static str, icon: &'static Drawing, name: String| {
        let app = app.clone();
        let does = move || {
            app.settings.set_appearance(value);
            app.settings_changed();
        };
        let on = now == value;
        let kid = picture(icon, 18.0, Look::Normal.ink());
        let push = push(Look::Normal, kid, does).key(value).id(format!("appearance.{value}"));
        Some(push.name(name.clone()).tip(name).on(on).pad(edges(12.0, 6.0)))
    };
    let languages = app.clone();
    let mut choices = vec![(String::new(), t!("System language"))];
    choices.extend(words::LANGUAGES.iter().map(|(code, name)| ((*code).to_owned(), (*name).to_owned())));
    let language = app.settings.language();
    let chooses = move |code: &str| {
        languages.settings.set_language(code);
        languages.settings_changed();
    };
    section(
        Some(t!("Appearance")),
        None,
        kids![
            wrap(
                6.0,
                vec![
                    appears("system", shapes::AUTO, t!("System")),
                    appears("dark", shapes::MOON, t!("Dark")),
                    appears("light", shapes::SUN, t!("Light")),
                ],
            ),
            tiles(92.0, 140.0, 66.0, 4.0, THEMES.iter().map(|t| Some(swatch(ui, t))).collect()),
            rows(kids![choice(true, "language", t!("Language"), choices, &language, chooses)]),
        ],
    )
}

/// A theme with its name under it.
fn swatch(ui: &Ui, theme: &'static Theme) -> Node {
    let p = paint();
    let chosen = p.theme.name == theme.name;
    let name = title_of(theme.name);
    let app = ui.app.clone();
    let does = move || {
        app.settings.set_theme(theme.name);
        app.settings_changed();
    };
    let circle = pile(vec![])
        .width(28.0)
        .height(28.0)
        .radius(14.0)
        .ground(Skin::swatch(theme, p.palette.dark))
        .line(if chosen { p.accent } else { p.line }, 2.0)
        .across(Align::Middle);
    let word = label(name.clone()).size(12.0).centred().color(if chosen { p.text } else { p.dim }).lines(1).quiet();
    push(Look::Plain, column(4.0, kids![circle, word]), does)
        .key(theme.name)
        .id(format!("theme.{}", theme.name))
        .name(name)
        .on(chosen)
        .filled()
        .down(Align::Fill)
        .pad(sides(2.0, 6.0, 2.0, 4.0))
}

fn title_of(theme: &str) -> String {
    match theme {
        "board" => t!("Chalkboard"),
        "blueprint" => t!("Blueprint"),
        "precise" => t!("Precise"),
        "glass" => t!("Glass"),
        "soft" => t!("Soft"),
        "swiss" => t!("Swiss"),
        "hardware" => t!("Hardware"),
        "deco" => t!("Art Deco"),
        "liquid" => t!("Liquid Glass"),
        "terminal" => t!("Terminal"),
        "retro" => t!("Retro"),
        "paper" => t!("Paper"),
        _ => theme.to_owned(),
    }
}

fn sign_in(ui: &Rc<Ui>, own: &Rc<Own>, opens: bool) -> Node {
    let (app, kept) = (ui.app.clone(), own.clone());
    let turns = toggle("sign-in", t!("Open at sign-in"), opens, None, move |on| {
        let (app, kept) = (app.clone(), kept.clone());
        app.clone().go(async move {
            let why = app.system.set_opens_at_sign_in(on).await.err().map(|e| app.tell.error(&e));
            kept.sign_in_problem.replace(why);
            app.settings_changed();
        });
    });
    section(None, None, kids![rows(kids![turns]), problem("sign-in.problem", own.sign_in_problem.borrow().clone())])
}

// MARK: The advanced ones

fn advanced_ones(ui: &Rc<Ui>, own: &Rc<Own>) -> Vec<Option<Node>> {
    let app = &ui.app;
    let free = !app.busy();
    let state = app.state();
    let mut kids = Vec::new();
    let paste = state.as_ref().and_then(|s| s.engine.as_ref()?.paste).filter(|_| app.can("paste.receive"));
    if let Some(paste) = paste {
        let sets = |enter: bool| {
            let app = app.clone();
            move |on| {
                let sets = app.clone();
                app.go(async move {
                    if enter {
                        sets.set_paste(true, Some(on), None).await
                    } else {
                        sets.set_paste(on, None, None).await
                    }
                });
            }
        };
        let means =
            t!("A paste from another device goes where this computer's keyboard focus is, while this app is open.");
        let pastes = toggle_if(free, "paste", t!("Paste from other devices"), paste.on, Some(means), sets(false));
        let enters = || toggle_if(free, "paste.enter", t!("Enter and line breaks"), paste.enter, None, sets(true));
        kids.push(Some(section(Some(t!("Advanced")), None, kids![rows(kids![pastes, paste.on.then(enters)])])));
    }
    let now = *own.sizes.borrow();
    let near = |n| SettingsSet { max_copy: Some(n), ..Default::default() };
    let far = |n| SettingsSet { max_copy_away: Some(n), ..Default::default() };
    kids.push(Some(section(
        Some(t!("Size of files")),
        Some(t!("The most that this device sends or takes at once, all files together.")),
        kids![
            rows(kids![
                sizes(ui, own, "max-copy", t!("On the local network"), now.map(|s| s.max_copy), near),
                sizes(ui, own, "max-copy-away", t!("Over the internet"), now.map(|s| s.max_copy_away), far),
            ]),
            problem("max-copy.problem", own.sizes_problem.borrow().clone()),
        ],
    )));
    if app.is_root() {
        kids.extend(of_group(ui, free).map(Some));
    } else if app.may_hold() {
        // The group moves here with its recovery key, for example when the main device is lost (AV12).
        let means = t!(
            "With the group's recovery key, this device becomes the main device, for example when the old one is lost."
        );
        let opens = app.clone();
        let open = move || opens.open(Kind::Move);
        let open = button("move.open", t!("Move the group to this device"), Look::Normal, open).across(Align::Start);
        kids.push(Some(section(None, Some(means), kids![open])));
    }
    kids
}

/// What the main device says for the whole group.
fn of_group(ui: &Rc<Ui>, free: bool) -> [Node; 2] {
    let app = &ui.app;
    let group = app.state().and_then(|s| s.group.clone()).unwrap_or_default();
    let or = |ms: u64, usual: u64| if ms > 0 { ms } else { usual };
    let (copy, secret) = (or(group.copy_ttl_ms, 300_000), or(group.secret_ttl_ms, 60_000));
    let lives = |secret: bool| {
        let app = app.clone();
        move |ms: &str| {
            let (sets, ms) = (app.clone(), ms.parse().ok());
            app.go(async move {
                if secret { sets.set_lifetimes(None, ms).await } else { sets.set_lifetimes(ms, None).await }
            });
        }
    };
    let (opens, attests, alone) = (app.clone(), app.clone(), app.clone());
    let copies = link(names::GC, group::copies_of(&app.devices()), move || opens.open(Kind::Copies));
    let attests = move |on| {
        let app = attests.clone();
        attests.go(async move { app.set_attestation(on).await });
    };
    let proven = group.key_level() == KeyLevel::KeyProven;
    let means = t!(
        "Only a device whose maker proves that its key is in hardware may be the main device or an admin. Admins already in the group stay."
    );
    let first = section(
        Some(t!("Group")),
        Some(means),
        kids![rows(kids![
            choice(free, "ttl", t!("Copy lifetime"), times(&COPY, copy), &copy.to_string(), lives(false)),
            choice(free, "secret-ttl", t!("Secret lifetime"), times(&SECRET, secret), &secret.to_string(), lives(true)),
            fact(t!("Copy of the group"), copies, None),
            toggle_if(free, "attestation", t!("Require attestation"), proven, None, attests),
        ])],
    );
    let never = group.owner_key == "chip";
    let means = if never {
        t!("Not available: the group's key is in the security chip of this device.")
    } else {
        t!(
            "CBB asks you once about each admin. After that, the admin's device can open the group's key and adds devices by itself."
        )
    };
    let sets = move |on| {
        let app = alone.clone();
        alone.go(async move { app.set_admins_alone(on).await });
    };
    let on = !never && group.admins_alone;
    let adds = toggle_if(free && !never, "admins-alone", t!("Add without asking"), on, None, sets);
    [first, section(Some(t!("Admins")), Some(means), kids![rows(kids![adds])])]
}

/// The choices, with the group's own when it is none of them.
fn times(choices: &[u64], now: u64) -> Vec<(String, String)> {
    let all: BTreeSet<u64> = choices.iter().copied().chain([now]).collect();
    let text = |ms: u64| if ms.is_multiple_of(60_000) { t!("%d min", ms / 60_000) } else { t!("%d s", ms / 1000) };
    all.into_iter().map(|ms| (ms.to_string(), text(ms))).collect()
}

fn sizes(
    ui: &Rc<Ui>,
    own: &Rc<Own>,
    id: &str,
    name: String,
    now: Option<u64>,
    set: impl Fn(u64) -> SettingsSet + 'static,
) -> Node {
    let Some(now) = now else {
        return choice(false, id, name, vec![(String::new(), "…".to_owned())], "", |_| {});
    };
    let all: BTreeSet<u64> = SIZES.into_iter().chain([now]).collect();
    let text = |n: u64| if n >= 1 << 30 { format!("{}\u{a0}GB", n >> 30) } else { format!("{}\u{a0}MB", n >> 20) };
    let choices = all.into_iter().map(|n| (n.to_string(), text(n))).collect();
    let (ui, own) = (ui.clone(), own.clone());
    choice(true, id, name, choices, &now.to_string(), move |n| {
        if let Ok(n) = n.parse() {
            ui.app.go(ask(ui.clone(), own.clone(), Some(set(n))));
        }
    })
}

async fn ask(ui: Rc<Ui>, own: Rc<Own>, change: Option<SettingsSet>) {
    match ui.app.engine_settings(change).await {
        Ok(settings) => {
            own.sizes.replace(Some(settings));
            own.sizes_problem.replace(None);
        }
        Err(e) => _ = own.sizes_problem.replace(Some(ui.app.tell.error(&e))),
    }
    touch();
}

// MARK: What this is

fn about(ui: &Rc<Ui>, own: &Rc<Own>) -> Node {
    let app = &ui.app;
    let version = app.hello().map(|h| h.version.clone()).filter(|v| !v.is_empty()).unwrap_or_else(|| "–".to_owned());
    let word = label(version.clone()).mono().size(13.0).lines(1).align(Align::End).grow().down(Align::Middle);
    let kid = row(MEDIUM, kids![label(t!("Version")).down(Align::Middle), word]).down(Align::Middle);
    let clicks = own.clone();
    // Seven clicks show the switch of the error details, which stays in sight while it is on.
    let line = push(Look::Plain, kid, move || clicks.clicks.set(clicks.clicks.get() + 1))
        .id("version")
        .name(format!("{} {version}", t!("Version")))
        .tip(version)
        .radius(0.0)
        .min_height(44.0)
        .filled()
        .pad(edges(MEDIUM, 4.0));
    let details = app.tell.details();
    let (tells, kept) = (app.clone(), own.clone());
    let errors = toggle("errorDetails", t!("Show error details"), details, None, move |on| {
        tells.settings.set_error_details(Some(on));
        kept.clicks.set(7);
        tells.settings_changed();
    });
    let browses = app.clone();
    let source = move || browses.system.browse("https://github.com/HunterEwok/cbb");
    let source = link("source", t!("Source code and license (AGPL-3.0)"), source).across(Align::Start);
    let all =
        kids![line, (own.clicks.get() >= 7 || details).then_some(errors), pile(kids![source]).margin(edges(8.0, 6.0)),];
    section(Some(t!("About")), None, kids![rows(all)])
}
