// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The menus of the window, in the system's own look.

use gtk::gdk::Rectangle;
use gtk::gio::{Menu, MenuItem, SimpleAction, SimpleActionGroup};
use gtk::glib;
use gtk::prelude::*;

use crate::guard::guard;

pub use cbb_desk::ui::menu::*;
use cbb_desk::ui::touch;

const GROUP: &str = "cbb-menu";

/// Opens the lines at a place of the widget, or under it.
pub fn open(widget: &gtk::Widget, lines: &[Line], at: Option<(f64, f64)>) -> gtk::PopoverMenu {
    let actions = SimpleActionGroup::new();
    let menu = menu(lines, &actions, &mut 0);
    let popover = gtk::PopoverMenu::from_model_full(&menu, gtk::PopoverMenuFlags::NESTED);
    popover.insert_action_group(GROUP, Some(&actions));
    popover.set_parent(widget);
    popover.set_has_arrow(false);
    popover.set_halign(gtk::Align::Start);
    if let Some((x, y)) = at {
        popover.set_pointing_to(Some(&Rectangle::new(x as i32, y as i32, 1, 1)));
    }
    popover.connect_closed(|p| {
        // The action of a line runs after the menu closed.
        let p = p.clone();
        glib::idle_add_local_once(move || p.unparent());
    });
    popover.popup();
    popover
}

fn menu(lines: &[Line], actions: &SimpleActionGroup, count: &mut usize) -> Menu {
    let all = Menu::new();
    for group in lines.split(|l| l.text.is_empty()).filter(|g| !g.is_empty()) {
        let section = Menu::new();
        for line in group {
            if !line.lines.is_empty() {
                section.append_submenu(Some(&line.text), &menu(&line.lines, actions, count));
                continue;
            }
            *count += 1;
            let name = format!("line{count}");
            let action = match line.on {
                Some(on) => SimpleAction::new_stateful(&name, None, &on.to_variant()),
                None => SimpleAction::new(&name, None),
            };
            action.set_enabled(line.does.is_some());
            if let Some(does) = line.does.clone() {
                action.connect_activate(move |_, _| {
                    guard(|| does());
                    touch();
                });
            }
            actions.add_action(&action);
            section.append_item(&MenuItem::new(Some(&line.text), Some(&format!("{GROUP}.{name}"))));
        }
        all.append_section(None, &section);
    }
    all
}
