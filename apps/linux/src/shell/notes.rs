// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The notifications of the app: a command that this computer refused, which
//! needs the person.

use cbb_desk::t;
use gtk::gio;
use gtk::gio::prelude::*;

/// The notification's name for the system, by which it is taken back.
pub fn name(notice: &str) -> String {
    format!("refused-{notice}")
}

/// `allow` is what the person can turn on for the refused command.
pub fn of(text: &str, allow: Option<&str>) -> gio::Notification {
    let note = gio::Notification::new("CBB");
    note.set_body(Some(text));
    note.set_default_action("app.open");
    if let Some(why) = allow {
        note.add_button_with_target_value(&t!("Allow"), "app.allow", Some(&why.to_variant()));
    }
    note
}
