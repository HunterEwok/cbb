// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the tests share.

use std::cell::RefCell;
use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

use crate::log::Log;

/// A folder of a test's own that goes with it.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Folder {
        static LAST: AtomicU32 = AtomicU32::new(0);
        let name = format!("cbbd-{}-{}", std::process::id(), LAST.fetch_add(1, Ordering::Relaxed));
        let folder = std::env::temp_dir().join(name);
        fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    /// The file with this text, in folders that it makes.
    pub fn file(&self, path: &str, text: &str) -> PathBuf {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, text).unwrap();
        file
    }
}

impl Deref for Folder {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

struct Wakes(Thread);

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Waits for the end of a future on this thread.
pub fn wait<T>(future: impl Future<Output = T>) -> T {
    let waker = Waker::from(Arc::new(Wakes(thread::current())));
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut Context::from_waker(&waker)) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

/// A log without a file, and the lines that came to it.
pub fn log() -> (Rc<Log>, Rc<RefCell<Vec<String>>>) {
    let (log, lines) = (Rc::new(Log::new(None)), Rc::new(RefCell::new(Vec::new())));
    let keeps = lines.clone();
    log.also(move |line| keeps.borrow_mut().push(line.to_owned()));
    (log, lines)
}

/// A file of the repository.
pub fn repository(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
    fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Every source file of a folder of the repository but those of tests and examples.
pub fn sources(folder: &str) -> Vec<String> {
    fn under(folder: &Path, all: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                under(&path, all);
            } else if name.ends_with(".rs") && name != "tests.rs" && name != "testing.rs" {
                all.push(fs::read_to_string(path).unwrap());
            }
        }
    }
    let mut all = Vec::new();
    under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(folder), &mut all);
    all
}

/// The texts in quotes that follow a word of the source, as `t!(`.
pub fn quoted(source: &str, after: &str) -> Vec<String> {
    let mut all = Vec::new();
    for (at, _) in source.match_indices(after) {
        // `format!(` ends like `t!(` too.
        if source[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let rest = &source[at + after.len()..];
        let Some(text) = rest.trim_start().strip_prefix('"') else { continue };
        let mut end = 0;
        while !text[end..].starts_with('"') {
            end += if text[end..].starts_with('\\') { 2 } else { text[end..].chars().next().unwrap().len_utf8() };
        }
        all.push(unescaped(&text[..end]));
    }
    all
}

/// The text that a literal of Rust stands for.
fn unescaped(literal: &str) -> String {
    let (mut out, mut rest) = (String::new(), literal);
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some(code) = rest.strip_prefix("u{") {
            let (hex, after) = code.split_once('}').unwrap();
            out.push(char::from_u32(u32::from_str_radix(hex, 16).unwrap()).unwrap());
            rest = after;
        } else {
            let kind = rest.chars().next().unwrap();
            out.push(if kind == 'n' { '\n' } else { kind });
            rest = &rest[kind.len_utf8()..];
        }
    }
    out + rest
}
