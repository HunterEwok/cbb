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
//! The clipboard and the group's copy compare by the text itself.

use std::sync::{Mutex, PoisonError};

use cbb_api::v1 as api;
use zeroize::Zeroizing;

/// The text this phone sent from its clipboard or took into it last.
#[derive(Default)]
pub struct Own(Mutex<Zeroizing<String>>);

impl Own {
    /// The phone sent `text`, or took it into its clipboard.
    pub fn sent(&self, text: &str) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Zeroizing::new(text.to_owned());
    }

    fn is(&self, board: &str) -> bool {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).as_str() == board
    }
}

/// The gesture: the clipboard goes out when [`sends`] says so, and the
/// group's copy as it was comes in unless the clipboard holds it.
pub fn swap(board: &str, current: Option<api::Copy>, own: &Own) -> api::ClipButtonResult {
    api::ClipButtonResult { sends: sends(board, current.as_ref(), own), copy: takes(board, current) }
}

/// The app opened: a clipboard that changed since the app last saw it goes
/// out when [`sends`] says so, and nothing comes in; otherwise the group's
/// copy comes in unless the clipboard holds it.
pub fn opened(board: &str, changed: bool, current: Option<api::Copy>, own: &Own) -> api::ClipButtonResult {
    if changed && sends(board, current.as_ref(), own) {
        return api::ClipButtonResult { sends: true, copy: None };
    }
    api::ClipButtonResult { sends: false, copy: takes(board, current) }
}

/// The group's copy, when it has something the clipboard does not hold.
fn takes(board: &str, current: Option<api::Copy>) -> Option<api::Copy> {
    current.filter(|c| !c.text.is_empty() && c.text != board)
}

/// Whether the clipboard goes out: it is not empty, not the group's copy
/// already, and not what this phone itself sent or took last. Without the
/// last, a text the phone took would go back over a newer copy.
fn sends(board: &str, current: Option<&api::Copy>, own: &Own) -> bool {
    !board.is_empty() && current.is_none_or(|c| c.text != board) && !own.is(board)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(text: &str) -> Option<api::Copy> {
        Some(api::Copy { text: text.into(), ..Default::default() })
    }

    #[test]
    fn the_gesture_swaps() {
        let own = Own::default();
        let s = swap("on the phone", copy("from the pc"), &own);
        assert!(s.sends);
        assert_eq!(s.copy, copy("from the pc"));
        // An empty clipboard only takes the group's text, and an empty group
        // gives nothing.
        assert_eq!(swap("", copy("from the pc"), &own).copy, copy("from the pc"));
        assert!(!swap("", copy("from the pc"), &own).sends);
        assert_eq!(swap("on the phone", None, &own).copy, None);
        assert_eq!(swap("on the phone", copy(""), &own).copy, None);
        // The group's copy is in the clipboard already: nothing moves.
        assert_eq!(swap("same", copy("same"), &own), Default::default());
    }

    #[test]
    fn what_the_phone_sent_or_took_last_does_not_go_out_again() {
        let own = Own::default();
        own.sent("mine");
        let s = swap("mine", copy("newer"), &own);
        assert!(!s.sends, "the phone sent it already");
        assert_eq!(s.copy, copy("newer"));
        own.sent("newer");
        assert!(swap("mine", copy("newer"), &own).sends, "copied again after another");
    }

    #[test]
    fn the_opening_sends_only_a_changed_clipboard() {
        let own = Own::default();
        let s = opened("copied elsewhere", true, copy("from the pc"), &own);
        assert!(s.sends && s.copy.is_none(), "it swaps nothing");
        let s = opened("copied elsewhere", false, copy("from the pc"), &own);
        assert!(!s.sends);
        assert_eq!(s.copy, copy("from the pc"));
        own.sent("copied elsewhere");
        let s = opened("copied elsewhere", true, copy("from the pc"), &own);
        assert!(!s.sends, "the app's own write is no copy");
        assert_eq!(s.copy, copy("from the pc"));
    }
}
