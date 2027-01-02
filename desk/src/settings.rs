// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the app keeps for itself on this computer: a JSON file of the user's.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::{Map, Value};

use crate::log::Log;
use crate::look::tokens::THEMES;

pub struct Settings {
    file: Option<PathBuf>,
    log: Rc<Log>,
    values: RefCell<Map<String, Value>>,
}

/// A setting that is a text, a yes or no, or a list of texts.
macro_rules! settings {
    ($($(#[$doc:meta])* $get:ident, $set:ident: $kind:ident = $key:literal $(, $none:expr)?;)+) => {
        $(settings!(@ $kind $(#[$doc])* $get, $set, $key $(, $none)?);)+
    };
    (@ text $(#[$doc:meta])* $get:ident, $set:ident, $key:literal, $none:expr) => {
        $(#[$doc])*
        pub fn $get(&self) -> String {
            self.values.borrow().get($key).and_then(Value::as_str).unwrap_or($none).to_owned()
        }
        pub fn $set(&self, value: &str) {
            self.put($key, Some(value.into()));
        }
    };
    (@ flag $(#[$doc:meta])* $get:ident, $set:ident, $key:literal) => {
        $(#[$doc])*
        pub fn $get(&self) -> bool {
            self.values.borrow().get($key).and_then(Value::as_bool) == Some(true)
        }
        pub fn $set(&self, value: bool) {
            self.put($key, Some(value.into()));
        }
    };
    (@ list $(#[$doc:meta])* $get:ident, $set:ident, $key:literal) => {
        $(#[$doc])*
        pub fn $get(&self) -> Vec<String> {
            let values = self.values.borrow();
            let list = values.get($key).and_then(Value::as_array);
            list.into_iter().flatten().filter_map(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned).collect()
        }
        pub fn $set(&self, value: Vec<String>) {
            self.put($key, Some(value.into()));
        }
    };
}

impl Settings {
    /// Without a file they stay only while the app runs.
    pub fn new(file: Option<PathBuf>, log: Rc<Log>) -> Settings {
        let values = file.as_deref().map(read).unwrap_or(Ok(Map::new())).unwrap_or_else(|e| {
            // The app goes on with what a new one has.
            log.write(&format!("the settings of the app do not read: {e}"));
            Map::new()
        });
        Settings { file, log, values: RefCell::new(values) }
    }

    settings! {
        /// "system", "dark" or "light".
        appearance, set_appearance: text = "appearance", "system";
        theme, set_theme: text = "theme", THEMES[0].name;
        /// The language of the app by its code; empty for the system's.
        language, set_language: text = "language", "";
        /// "tiles", "list" or "orbit".
        layout, set_layout: text = "layout", "tiles";
        /// "auto", "normal" or "large".
        tile_size, set_tile_size: text = "tileSize", "auto";
        /// The sheet before joining is not shown again (JN3).
        skips_join_notice, set_skips_join_notice: flag = "skipJoinNotice";
        /// The advanced rows of Settings show.
        advanced, set_advanced: flag = "advanced";
        /// The person closed the card about a lost device.
        lost_phone_closed, set_lost_phone_closed: flag = "lostPhoneClosed";
        /// The person agreed once to sync over the internet (HM8).
        agreed_internet, set_agreed_internet: flag = "agreedInternet";
        /// The notices that the person closed here (NT).
        closed_notices, set_closed_notices: list = "closedNotices";
        /// The refusals that were notifications already.
        notified_refusals, set_notified_refusals: list = "notifiedRefusals";
        /// The app in a sandbox: it asked the desktop to open at the sign-in.
        opens_at_sign_in, set_opens_at_sign_in: flag = "opensAtSignIn";
        /// The engine inside the app: the name of this device.
        device_name, set_device_name: text = "deviceName", "";
    }

    /// Show error details; nothing follows the build.
    pub fn error_details(&self) -> Option<bool> {
        self.values.borrow().get("errorDetails").and_then(Value::as_bool)
    }

    pub fn set_error_details(&self, value: Option<bool>) {
        self.put("errorDetails", value.map(Value::from));
    }

    fn put(&self, key: &str, value: Option<Value>) {
        {
            let mut values = self.values.borrow_mut();
            if values.get(key) == value.as_ref() {
                return;
            }
            match value {
                Some(v) => values.insert(key.to_owned(), v),
                None => values.remove(key),
            };
        }
        let Some(file) = &self.file else { return };
        if let Err(e) = write(file, &self.values.borrow()) {
            self.log.write(&format!("the settings of the app are not kept, {}: {e}", file.display()));
        }
    }
}

fn read(file: &Path) -> Result<Map<String, Value>, String> {
    let bytes = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(e) => return Err(format!("{}: {e}", file.display())),
    };
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", file.display()))
}

/// Whole or not at all.
fn write(file: &Path, values: &Map<String, Value>) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let next = file.with_extension("new");
    fs::write(&next, serde_json::to_vec_pretty(values)?)?;
    fs::rename(&next, file)
}

#[cfg(test)]
mod tests;
