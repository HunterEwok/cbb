// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app opens when the person signs in. The installer's entry in
//! /etc/xdg/autostart says so for everybody; the person's own entry of the
//! same name turns it off for them (Desktop Application Autostart
//! Specification, "Hidden").

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub const ENTRY: &str = "cbb-tray.desktop";

const OFF: &str = "[Desktop Entry]\nType=Application\nName=CBB\nHidden=true\n";

pub struct SignIn {
    /// The folders of the entries for everybody.
    pub all: Vec<PathBuf>,
    /// The person's own.
    pub own: PathBuf,
}

impl SignIn {
    /// Nothing where the app is not installed, as a build that a developer runs.
    pub fn is_on(&self) -> Option<bool> {
        if !self.all.iter().any(|folder| folder.join(ENTRY).is_file()) {
            return None;
        }
        Some(!fs::read_to_string(self.own.join(ENTRY)).is_ok_and(|entry| is_hidden(&entry)))
    }

    pub fn set(&self, on: bool) -> io::Result<()> {
        let file = self.own.join(ENTRY);
        if !on {
            fs::create_dir_all(&self.own)?;
            return fs::write(file, OFF);
        }
        match fs::read_to_string(&file) {
            // Only the entry that this app wrote goes; one that the person wrote stays.
            Ok(entry) if entry == OFF => fs::remove_file(file),
            Ok(entry) if is_hidden(&entry) => Err(other(&file)),
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

fn is_hidden(entry: &str) -> bool {
    entry.lines().any(|line| line.trim() == "Hidden=true")
}

fn other(file: &Path) -> io::Error {
    io::Error::other(format!("{} is another entry than this app's, and it says Hidden=true", file.display()))
}

#[cfg(test)]
mod tests;
