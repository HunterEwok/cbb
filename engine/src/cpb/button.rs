// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The one button of a phone's app and its opening (docs/design.md, "The
//! one button"), as one rule for every phone. The gesture swaps the phone's
//! clipboard and the group's copy: what the clipboard holds goes out,
//! unless it is empty, the group's copy already, or what this phone itself
//! sent or took last (the app's own writes are never copies), and the
//! group's copy comes in. Opening the app swaps nothing: a clipboard that
//! changed since the app last saw it goes out, as a watcher reports a copy;
//! otherwise the group's copy comes in.
//!
//! The clipboard and the group's copy compare by a key: a text by itself, an
//! image by `"\0image:"` and the hex SHA-256 of its PNG, JPEG or GIF, files
//! by `"\0files:"` and the copy's ID.

use std::sync::{Mutex, MutexGuard, PoisonError};

use cbb_api::v1 as api;
use cbb_core::bus::clip::Held;
use cbb_core::bytes::hex;
use zeroize::Zeroizing;

/// What the key of files begins with.
const FILES: &str = "\0files:";

/// The group's copy, and its key.
#[derive(Clone)]
pub struct Current {
    pub copy: api::Copy,
    pub key: Option<String>,
}

/// The key of a copy; None for one with nothing a phone's clipboard could
/// hold.
pub fn key(h: &Held) -> Option<String> {
    let Some(m) = &h.media else { return h.text.as_ref().map(|t| t.to_string()).filter(|t| !t.is_empty()) };
    if m.files() {
        return Some(format!("{FILES}{}", hex(&h.id.0)));
    }
    let image = m.parts.iter().find(|p| p.kind.starts_with("image/"))?;
    Some(format!("\0image:{}", hex(image.sha256.as_deref()?)))
}

/// The keys of what this phone sent from its clipboard or took into it last.
#[derive(Default)]
pub struct Own(Mutex<Last>);

#[derive(Default)]
struct Last {
    key: Zeroizing<String>,
    /// The image it sent since, which may not be from its clipboard: the
    /// clipboard may still hold the other.
    image: Option<String>,
}

impl Own {
    fn last(&self) -> MutexGuard<'_, Last> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The phone sent the text with this key, or took a copy with it into its
    /// clipboard. None changes nothing.
    pub fn sent(&self, key: Option<String>) {
        if let Some(key) = key {
            *self.last() = Last { key: Zeroizing::new(key), image: None };
        }
    }

    /// The phone sent an image, or files, whose key no clipboard has.
    pub fn sent_media(&self, key: Option<String>) {
        self.last().image = key;
    }

    fn is(&self, board: &str) -> bool {
        let last = self.last();
        last.key.as_str() == board || last.image.as_deref() == Some(board)
    }
}

/// The gesture: the clipboard goes out when [`sends`] says so, and the
/// group's copy as it was comes in unless the clipboard holds it.
pub fn swap(board: &str, current: Option<Current>, own: &Own) -> api::ClipButtonResult {
    api::ClipButtonResult { sends: sends(board, current.as_ref(), own), copy: takes(board, current) }
}

/// The app opened: a clipboard that changed since the app last saw it goes
/// out when [`sends`] says so, and nothing comes in; otherwise the group's
/// copy comes in unless the clipboard holds it.
pub fn opened(board: &str, changed: bool, current: Option<Current>, own: &Own) -> api::ClipButtonResult {
    if changed && sends(board, current.as_ref(), own) {
        return api::ClipButtonResult { sends: true, copy: None };
    }
    api::ClipButtonResult { sends: false, copy: takes(board, current) }
}

/// The group's copy, when it has something the clipboard does not hold.
fn takes(board: &str, current: Option<Current>) -> Option<api::Copy> {
    current.filter(|c| c.key.as_deref().is_some_and(|k| k != board)).map(|c| c.copy)
}

/// Whether the clipboard goes out: it is not empty, not the group's copy
/// already, and not what this phone itself sent or took last. Without the
/// last, a text the phone took would go back over a newer copy, and one it sent
/// before it shared files would go out again over them.
fn sends(board: &str, current: Option<&Current>, own: &Own) -> bool {
    !board.is_empty() && current.and_then(|c| c.key.as_deref()) != Some(board) && !own.is(board)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(text: &str) -> Option<Current> {
        let copy = api::Copy { text: text.into(), ..Default::default() };
        Some(Current { copy, key: Some(text.to_owned()).filter(|t| !t.is_empty()) })
    }

    fn text(s: api::ClipButtonResult) -> Option<String> {
        s.copy.map(|c| c.text)
    }

    #[test]
    fn the_gesture_swaps() {
        let own = Own::default();
        let s = swap("on the phone", copy("from the pc"), &own);
        assert!(s.sends);
        assert_eq!(text(s).as_deref(), Some("from the pc"));
        // An empty clipboard only takes the group's text, and an empty group
        // gives nothing.
        assert_eq!(text(swap("", copy("from the pc"), &own)).as_deref(), Some("from the pc"));
        assert!(!swap("", copy("from the pc"), &own).sends);
        assert_eq!(swap("on the phone", None, &own).copy, None);
        assert_eq!(swap("on the phone", copy(""), &own).copy, None);
        // The group's copy is in the clipboard already: nothing moves.
        assert_eq!(swap("same", copy("same"), &own), Default::default());
    }

    #[test]
    fn what_the_phone_sent_or_took_last_does_not_go_out_again() {
        let own = Own::default();
        own.sent(Some("mine".into()));
        let s = swap("mine", copy("newer"), &own);
        assert!(!s.sends, "the phone sent it already");
        assert_eq!(text(s).as_deref(), Some("newer"));
        own.sent(Some("newer".into()));
        assert!(swap("mine", copy("newer"), &own).sends, "copied again after another");
    }

    #[test]
    fn an_image_sent_since_leaves_what_the_clipboard_holds() {
        let own = Own::default();
        own.sent(Some("sent before".into()));
        own.sent_media(Some("\0image:ab".into()));
        for board in ["sent before", "\0image:ab"] {
            assert!(!swap(board, copy("newer"), &own).sends, "{board:?}");
        }
        own.sent(Some("newer".into()));
        assert!(swap("\0image:ab", copy("newer"), &own).sends, "copied again after another");
    }

    #[test]
    fn the_opening_sends_only_a_changed_clipboard() {
        let own = Own::default();
        let s = opened("copied elsewhere", true, copy("from the pc"), &own);
        assert!(s.sends && s.copy.is_none(), "it swaps nothing");
        let s = opened("copied elsewhere", false, copy("from the pc"), &own);
        assert!(!s.sends);
        assert_eq!(text(s).as_deref(), Some("from the pc"));
        own.sent(Some("copied elsewhere".into()));
        let s = opened("copied elsewhere", true, copy("from the pc"), &own);
        assert!(!s.sends, "the app's own write is no copy");
        assert_eq!(text(s).as_deref(), Some("from the pc"));
    }
}
