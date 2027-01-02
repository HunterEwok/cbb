// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the icon in the tray shows: the state of this device, and the menu of a click.

use std::rc::Rc;

use super::App;
use super::devices::{MuteTime, is_online};
use super::logic::ScreenReads;
use super::sheet::Kind;
use crate::api::{HomeScreen, Screen, screen_press::With};
use crate::{clock, content, names, t};

/// A line of the menu.
#[derive(Clone, Default)]
pub struct Line {
    /// Empty for a line between groups.
    pub text: String,
    /// It is a switch, and how it stands.
    pub on: Option<bool>,
    pub enabled: bool,
    pub lines: Vec<Line>,
    /// Nothing for a line that only says something.
    pub does: Option<Rc<dyn Fn()>>,
}

impl Line {
    fn says(text: String) -> Line {
        Line { text, enabled: true, ..Default::default() }
    }

    fn does(text: String, does: impl Fn() + 'static) -> Line {
        Line { does: Some(Rc::new(does)), ..Line::says(text) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// In no group, or something is wrong.
    Alone,
    Group,
    /// Another device is online.
    Online,
}

pub fn face(app: &App) -> Face {
    match () {
        () if app.problem().is_some() || !app.in_group() => Face::Alone,
        () if app.others().iter().any(|d| d.online) => Face::Online,
        () => Face::Group,
    }
}

/// The state in one line, for the pointer's help.
pub fn state(app: &App) -> String {
    if let Some(problem) = app.problem() {
        return problem.lines().next().unwrap_or_default().to_owned();
    }
    match (app.state(), app.in_group()) {
        (None, _) => t!("One moment…"),
        (_, false) => t!("This device is in no group yet"),
        _ => {
            let devices = app.devices();
            t!("%lld of %lld online", devices.iter().filter(|d| is_online(d)).count(), devices.len())
        }
    }
}

pub fn menu(app: &Rc<App>, quit: impl Fn() + 'static) -> Vec<Line> {
    let mut lines = vec![Line::says(state(app))];
    if let Some(message) = app.message() {
        // A menu has no room for more than the first line of it.
        let first = message.lines().next().unwrap_or_default();
        let short: String = first.chars().take(89).collect();
        lines.push(Line::says(if short.len() < first.len() { short + "…" } else { short }));
    }
    if app.in_group()
        && app.problem().is_none()
        && let Some(screen) = app.screen(names::HM)
        && let Some(home) = content!(Some(&*screen), Home)
    {
        lines.push(Line::default());
        lines.extend(switches(app, &screen, home));
    }
    lines.push(Line::default());
    let (open, settings) = (app.clone(), app.clone());
    lines.push(Line::does(t!("Open CBB"), move || open.ask_window()));
    lines.push(Line::does(t!("Settings…"), move || {
        settings.ask_window();
        settings.open(Kind::Settings);
    }));
    let version = app.update();
    if app.problem().is_none() && !version.is_empty() {
        // What a package manager installed it updates itself: the window has its command.
        let command = !app.update_command().is_empty();
        let updates = app.clone();
        let line = Line::does(t!("Update to %@", version), move || {
            if command {
                updates.ask_window();
            } else {
                let app = updates.clone();
                updates.go(async move { app.install_update().await });
            }
        });
        lines.push(Line { enabled: command || !app.busy(), ..line });
    }
    lines.push(Line::default());
    lines.push(Line::does(t!("Quit"), quit));
    lines
}

fn switches(app: &Rc<App>, screen: &Screen, home: &HomeScreen) -> Vec<Line> {
    let press = |button: &'static str, for_ms: Option<u64>| {
        let app = app.clone();
        move || {
            let now = app.clone();
            app.go(async move {
                now.say(names::HM, button, for_ms.map(With::ForMs)).await;
                // The window says what did not work.
                if now.screen(names::HM).is_some_and(|s| s.problem.is_some()) {
                    now.ask_window();
                }
            });
        }
    };
    let title = match (home.on, clock::until(home.off_until_ms, clock::now_ms())) {
        (true, _) => "CBB".to_owned(),
        (_, Some(until)) => t!("Sync off until %@", until),
        _ => t!("Sync off"),
    };
    let (on, off) = (screen.can(names::hm::ON), screen.can(names::hm::OFF));
    let button = if home.on { names::hm::OFF } else { names::hm::ON };
    let mut lines = vec![Line { on: Some(home.on), enabled: on || off, ..Line::does(title, press(button, None)) }];
    if home.on {
        let times = MuteTime::ALL.map(|time| Line::does(time.title(), press(names::hm::OFF, Some(time.ms()))));
        lines.push(Line { enabled: off, lines: times.to_vec(), ..Line::says(t!("Turn sync off")) });
    }
    let button = if home.internet { names::hm::INTERNET_OFF } else { names::hm::INTERNET_ON };
    let enabled = screen.can(names::hm::INTERNET_ON) || screen.can(names::hm::INTERNET_OFF);
    lines.push(Line { on: Some(home.internet), enabled, ..Line::does(t!("Internet"), press(button, None)) });
    lines
}
