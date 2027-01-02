// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app's log: a file of the user's that stays small. What the person is
//! told of an error stands here with its cause. No key and no copy comes here.

use std::cell::RefCell;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::clock;

const MOST: u64 = 1 << 20;

type Also = Rc<dyn Fn(&str)>;

pub struct Log {
    file: Option<PathBuf>,
    also: RefCell<Also>,
}

impl Log {
    /// Without a file the lines go only to `also`.
    pub fn new(file: Option<PathBuf>) -> Log {
        Log { file, also: RefCell::new(Rc::new(|_| {})) }
    }

    /// Where the log is, for the person who looks for it.
    pub fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    /// Hands on each line as it comes: to the terminal in a debug build, and to the tests.
    pub fn also(&self, takes: impl Fn(&str) + 'static) {
        *self.also.borrow_mut() = Rc::new(takes);
    }

    pub fn write(&self, text: &str) {
        let also = self.also.borrow().clone();
        also(text);
        let Some(file) = &self.file else { return };
        if let Err(e) = append(file, text) {
            // A full disk stops no work of the app.
            also(&format!("the log does not write: {e}"));
        }
    }
}

fn append(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    if fs::metadata(file).is_ok_and(|m| m.len() > MOST) {
        fs::rename(file, file.with_extension("log.old"))?;
    }
    let now = clock::now_ms();
    let at = clock::local(now);
    let line = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {}\n",
        at.year,
        at.month,
        at.day,
        at.hour,
        at.minute,
        at.second,
        now % 1000,
        text.replace('\n', "\n  ")
    );
    OpenOptions::new().create(true).append(true).open(file)?.write_all(line.as_bytes())
}

#[cfg(test)]
mod tests;
