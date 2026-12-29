// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What this computer's clipboard holds, as its watchers say and as the
//! service writes it: a text that comes back from the clipboard after the
//! service wrote it is no copy of the user's, nor is the same text reported
//! again.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cbb_api::v1 as api;
use cbb_core::bytes::sha256;
use cbb_core::secret::Redacted;
use zeroize::Zeroizing;

use crate::clip::Kind;

/// How long after a write its text may come back as an echo: a clipboard
/// that several programs watch reports it more than once.
const ECHO: Duration = Duration::from_secs(10);
/// How many of the last writes are remembered.
const WRITTEN: usize = 16;
/// How long a hidden text counts as what the clipboard holds while nobody said
/// when it ends.
const HIDDEN: Duration = Duration::from_millis(cbb_core::clip::DEFAULT_HIDDEN_TTL_MS);

struct Text {
    text: Zeroizing<String>,
    kind: Kind,
    at: Instant,
    /// For a hidden text: how long after `at` it is there.
    lives: Duration,
}

/// What the text `c` is in a clipboard.
pub(super) fn kind(c: &api::Copy) -> Kind {
    if c.kind() == api::CopyKind::Secret { Kind::Secret } else { Kind::Text }
}

#[derive(Default)]
struct Inner {
    holds: Option<Text>,
    /// The hashes of the texts written lately, and when.
    written: VecDeque<([u8; 32], Instant)>,
    /// The place of the newest copy of the group that it held.
    place: u64,
}

impl Inner {
    /// Whether it holds the text, not images or files that go with it.
    fn holds(&self, text: &str) -> bool {
        self.holds.as_ref().is_some_and(|h| h.kind != Kind::Media && h.text.as_str() == text)
    }

    fn put(&mut self, text: &str, kind: Kind, now: Instant) {
        self.holds = Some(Text { text: Zeroizing::new(text.to_owned()), kind, at: now, lives: HIDDEN });
    }

    /// Whether the copy `c` may take the place of what it holds: one that a newer
    /// copy of the group followed may not, however late somebody hears of it.
    fn takes(&mut self, c: &api::Copy) -> bool {
        let takes = c.place >= self.place;
        self.place = self.place.max(c.place);
        takes
    }
}

/// What became of a copy of the group in the clipboard ([`Clipboard::write`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Put {
    /// It is there now.
    New,
    /// It was there already.
    There,
    /// A newer copy is there, and stays.
    Older,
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

    /// The copy `c` of the group, a text, goes into the clipboard. A hidden one
    /// ends there with the copy, and one that was hidden lately stays hidden,
    /// whoever copied it again and how.
    pub fn write(&self, c: &api::Copy) -> Put {
        self.write_at(c, Instant::now())
    }

    fn write_at(&self, c: &api::Copy, now: Instant) -> Put {
        let mut b = self.lock();
        if !b.takes(c) {
            return Put::Older;
        }
        let there = b.holds(&c.text);
        b.put(&c.text, kind(c), now);
        if let Some(h) = &mut b.holds {
            h.lives = Duration::from_millis(c.ttl_ms.saturating_sub(c.age_ms));
        }
        if there {
            return Put::There;
        }
        b.written.push_back((sha256(c.text.as_bytes()), now));
        while b.written.len() > WRITTEN {
            b.written.pop_front();
        }
        Put::New
    }

    /// The copy `c` of the group, images or files with its text as their plain
    /// text, goes into the clipboard; false when a newer copy is there.
    pub fn media(&self, c: &api::Copy) -> bool {
        let mut b = self.lock();
        let takes = b.takes(c);
        if takes {
            b.put(&c.text, Kind::Media, Instant::now());
        }
        takes
    }

    pub fn is_media(&self) -> bool {
        self.lock().holds.as_ref().is_some_and(|h| h.kind == Kind::Media)
    }

    /// Whether it still holds what a write put into it.
    pub fn still(&self, text: &str, kind: Kind) -> bool {
        if kind == Kind::Media { self.is_media() } else { self.text().is_some_and(|(t, _)| *t == text) }
    }

    /// A watcher said what the clipboard holds, which nobody copied now;
    /// nothing for a text the group does not carry. Images and files say
    /// their text, or none. A hidden text stays one, though the watcher sees no
    /// mark on it.
    pub fn is(&self, text: &str, kind: Kind) {
        let mut b = self.lock();
        if kind == Kind::Text && b.holds.as_ref().is_some_and(|h| h.kind != Kind::Text && h.text.as_str() == text) {
            return;
        }
        b.holds = None;
        if kind != Kind::Media && cbb_core::clip::check_text(text).is_ok() {
            b.put(text, kind, Instant::now());
        }
    }

    /// The text it holds, while a hidden one has not outlived its time.
    pub fn text(&self) -> Option<(Zeroizing<String>, Kind)> {
        self.text_at(Instant::now())
    }

    fn text_at(&self, now: Instant) -> Option<(Zeroizing<String>, Kind)> {
        let b = self.lock();
        let h = b.holds.as_ref()?;
        let gone = h.kind == Kind::Secret && now.saturating_duration_since(h.at) >= h.lives;
        (!gone && !h.text.is_empty()).then(|| (h.text.clone(), h.kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A text of the group, the `place`th copy.
    fn text(place: u64, text: &str) -> api::Copy {
        let kind = api::CopyKind::Text.into();
        api::Copy { place, text: text.into(), kind, ttl_ms: 300_000, ..Default::default() }
    }

    fn secret(place: u64, s: &str) -> api::Copy {
        api::Copy { kind: api::CopyKind::Secret.into(), ttl_ms: 60_000, ..text(place, s) }
    }

    #[test]
    fn a_copy_is_news_once_and_the_echo_of_a_write_is_none() {
        let (b, t) = (Clipboard::default(), Instant::now());
        let other = text(1, "from another");
        assert!(b.copied_at("hello", Kind::Text, t));
        assert!(!b.copied_at("hello", Kind::Text, t), "the same text again");
        assert_eq!(b.write_at(&other, t), Put::New, "it is not there yet");
        assert!(b.copied_at("hello", Kind::Text, t), "copied again after another");
        assert!(!b.copied_at("from another", Kind::Text, t + ECHO), "the echo of the write");
        assert!(b.copied_at("from another", Kind::Text, t + ECHO * 2), "the user copied it later");
        assert_eq!(b.write_at(&other, t), Put::There, "the clipboard holds it already");
    }

    #[test]
    fn an_older_copy_never_goes_over_a_newer_one() {
        let (b, t) = (Clipboard::default(), Instant::now());
        let holds = || b.text_at(t).map(|(t, _)| t.to_string()).unwrap();
        assert_eq!(b.write_at(&text(2, "newer"), t), Put::New);
        assert_eq!(b.write_at(&text(1, "older"), t), Put::Older);
        assert!(!b.media(&text(1, "an older picture")));
        assert_eq!((holds().as_str(), b.is_media()), ("newer", false));
        // The user copies here while a copy of another device goes in: the last
        // that was made stays, the user's own here.
        assert!(b.copied_at("own", Kind::Text, t));
        assert_eq!(b.write_at(&text(3, "came"), t), Put::New);
        assert_eq!(b.write_at(&text(4, "own"), t), Put::New);
        assert_eq!(holds(), "own");
        assert!(b.media(&text(5, "a newer picture")) && b.is_media());
        assert_eq!(b.write_at(&text(4, "own"), t), Put::Older);
        assert!(b.is_media());
    }

    #[test]
    fn a_hidden_text_that_is_copied_again_stays_hidden() {
        let (b, t) = (Clipboard::default(), Instant::now());
        let old = |c: api::Copy| api::Copy { age_ms: 59_000, ..c };
        assert!(b.copied_at("pin", Kind::Text, t));
        assert_eq!(b.text_at(t).map(|h| h.1), Some(Kind::Text));
        assert_eq!(b.write_at(&old(secret(1, "pin")), t), Put::There);
        assert_eq!(b.text_at(t).map(|h| h.1), Some(Kind::Secret));
        assert!(b.text_at(t + Duration::from_secs(1)).is_none(), "and ends with the copy");
    }

    #[test]
    fn it_forgets_old_writes() {
        let (b, t) = (Clipboard::default(), Instant::now());
        for i in 0..=WRITTEN {
            b.write_at(&text(i as u64, &format!("text {i}")), t);
        }
        assert!(b.copied_at("text 0", Kind::Text, t));
        assert!(!b.copied_at("text 1", Kind::Text, t));
    }

    #[test]
    fn images_and_files_are_no_text() {
        let (b, t) = (Clipboard::default(), Instant::now());
        b.media(&text(1, "a cat"));
        assert!(b.is_media() && b.still("", Kind::Media));
        assert_eq!(b.text().map(|h| h.0.to_string()), Some("a cat".into()), "what a program without images pastes");
        assert!(b.copied_at("a cat", Kind::Text, t), "the text alone is another copy");
        assert!(!b.is_media() && !b.still("", Kind::Media) && b.still("a cat", Kind::Text));
        b.media(&text(2, ""));
        b.is("", Kind::Text);
        assert!(b.text().is_none() && b.is_media(), "a watcher that comes back says no text");
        b.is("other", Kind::Text);
        assert!(!b.is_media());
    }

    #[test]
    fn it_knows_what_the_clipboard_holds() {
        let (b, t) = (Clipboard::default(), Instant::now());
        assert!(b.text().is_none());
        b.is("told", Kind::Text);
        assert_eq!(b.text().map(|h| h.0.to_string()), Some("told".into()));
        assert!(!b.copied_at("told", Kind::Text, t), "nobody copied it now");
        b.write_at(&secret(1, "pin"), t);
        assert_eq!(b.text_at(t).map(|h| h.1), Some(Kind::Secret));
        assert!(b.text_at(t + HIDDEN).is_none(), "a hidden text past its time");
        b.is("pin", Kind::Text);
        assert_eq!(b.text_at(t).map(|h| h.1), Some(Kind::Secret), "a watcher that comes back sees no mark");
        b.is("a picture", Kind::Media);
        assert!(b.text().is_none(), "no text the group carries");
        assert!(!format!("{b:?}").contains("told"));
    }
}
