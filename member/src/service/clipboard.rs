// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What this computer's clipboard holds, as its watchers say and as the
//! service writes it: a text that comes back from the clipboard after the
//! service wrote it is no copy of the user's, nor is the same text reported
//! again.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cbb_core::bytes::sha256;
use cbb_core::secret::Redacted;
use zeroize::Zeroizing;

use crate::clip::Kind;

/// How long after a write its text may come back as an echo: a clipboard
/// that several programs watch reports it more than once.
const ECHO: Duration = Duration::from_secs(10);
/// How many of the last writes are remembered.
const WRITTEN: usize = 16;
/// How long a secret counts as what the clipboard holds.
const SECRET: Duration = Duration::from_millis(cbb_core::records::body::DEFAULT_SECRET_TTL_MS);

struct Text {
    text: Zeroizing<String>,
    kind: Kind,
    at: Instant,
}

#[derive(Default)]
struct Inner {
    holds: Option<Text>,
    /// The hashes of the texts written lately, and when.
    written: VecDeque<([u8; 32], Instant)>,
}

impl Inner {
    fn holds(&self, text: &str) -> bool {
        self.holds.as_ref().is_some_and(|h| h.text.as_str() == text)
    }

    fn put(&mut self, text: &str, kind: Kind, now: Instant) {
        self.holds = Some(Text { text: Zeroizing::new(text.to_owned()), kind, at: now });
    }
}

#[derive(Default)]
pub(super) struct Clipboard(Mutex<Inner>);

impl std::fmt::Debug for Clipboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let len = self.lock().holds.as_ref().map_or(0, |h| h.text.len());
        f.debug_tuple("Clipboard").field(&Redacted(len)).finish()
    }
}

impl Clipboard {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A watcher reported that the user copied `text`: whether it is news
    /// for the group.
    pub fn copied(&self, text: &str, kind: Kind) -> bool {
        self.copied_at(text, kind, Instant::now())
    }

    fn copied_at(&self, text: &str, kind: Kind, now: Instant) -> bool {
        let mut b = self.lock();
        let sum = sha256(text.as_bytes());
        let echo = b.written.iter().any(|(w, at)| *w == sum && now.saturating_duration_since(*at) <= ECHO);
        if echo || b.holds(text) {
            return false;
        }
        b.put(text, kind, now);
        true
    }

    /// `text` goes into the clipboard: whether it is not there yet.
    pub fn write(&self, text: &str, kind: Kind) -> bool {
        self.write_at(text, kind, Instant::now())
    }

    fn write_at(&self, text: &str, kind: Kind, now: Instant) -> bool {
        let mut b = self.lock();
        let new = !b.holds(text);
        b.put(text, kind, now);
        if new {
            b.written.push_back((sha256(text.as_bytes()), now));
            while b.written.len() > WRITTEN {
                b.written.pop_front();
            }
        }
        new
    }

    /// A watcher said what the clipboard holds, which nobody copied now;
    /// nothing for a text the group does not carry.
    pub fn is(&self, text: &str, kind: Kind) {
        let mut b = self.lock();
        b.holds = None;
        if kind != Kind::Media && cbb_core::clip::check_text(text).is_ok() {
            b.put(text, kind, Instant::now());
        }
    }

    /// The text it holds, while a secret has not outlived its time.
    pub fn text(&self) -> Option<(Zeroizing<String>, Kind)> {
        self.text_at(Instant::now())
    }

    fn text_at(&self, now: Instant) -> Option<(Zeroizing<String>, Kind)> {
        let b = self.lock();
        let h = b.holds.as_ref()?;
        let gone = h.kind == Kind::Secret && now.saturating_duration_since(h.at) >= SECRET;
        (!gone && !h.text.is_empty()).then(|| (h.text.clone(), h.kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_is_news_once_and_the_echo_of_a_write_is_none() {
        let (b, t) = (Clipboard::default(), Instant::now());
        assert!(b.copied_at("hello", Kind::Text, t));
        assert!(!b.copied_at("hello", Kind::Text, t), "the same text again");
        assert!(b.write_at("from another", Kind::Text, t), "it is not there yet");
        assert!(b.copied_at("hello", Kind::Text, t), "copied again after another");
        assert!(!b.copied_at("from another", Kind::Text, t + ECHO), "the echo of the write");
        assert!(b.copied_at("from another", Kind::Text, t + ECHO * 2), "the user copied it later");
        assert!(!b.write_at("from another", Kind::Text, t), "the clipboard holds it already");
    }

    #[test]
    fn it_forgets_old_writes() {
        let (b, t) = (Clipboard::default(), Instant::now());
        for i in 0..=WRITTEN {
            b.write_at(&format!("text {i}"), Kind::Text, t);
        }
        assert!(b.copied_at("text 0", Kind::Text, t));
        assert!(!b.copied_at("text 1", Kind::Text, t));
    }

    #[test]
    fn it_knows_what_the_clipboard_holds() {
        let (b, t) = (Clipboard::default(), Instant::now());
        assert!(b.text().is_none());
        b.is("told", Kind::Text);
        assert_eq!(b.text().map(|h| h.0.to_string()), Some("told".into()));
        assert!(!b.copied_at("told", Kind::Text, t), "nobody copied it now");
        b.write_at("pin", Kind::Secret, t);
        assert_eq!(b.text_at(t).map(|h| h.1), Some(Kind::Secret));
        assert!(b.text_at(t + SECRET).is_none(), "a secret past its time");
        b.is("a picture", Kind::Media);
        assert!(b.text().is_none(), "no text the group carries");
        assert!(!format!("{b:?}").contains("told"));
    }
}
