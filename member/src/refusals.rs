// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The commands this computer refused for a switch its own user can turn
//! on here (`cbb_core::wire::why::LIFTED_HERE`), kept for a while so that
//! its app tells the user and offers to turn it on (docs/apps.md,
//! "Refused commands"): one notice for each word and sender, the latest,
//! until the user dismisses it or turns the switch on. Only these: a
//! refusal the user can do nothing about, or a command carried out, is no
//! notice, as routine work tells nobody.

use std::sync::Mutex;

use serde_json::{Value, json};

/// How long a refusal stays a notice: long enough for the user to come to
/// the computer, short enough that an old one does not linger.
pub const KEEP_MS: i64 = 60 * 60 * 1000;

/// The prefix of a refusal notice's ID, which `dismiss` takes.
pub const ID_PREFIX: &str = "refused:";

/// The most refusals kept.
const MAX: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Refusal {
    word: &'static str,
    /// The sender's device name, or its ID where the records name none.
    by: String,
    /// The quick action's name, for an action refused.
    action: String,
    at_ms: i64,
}

impl Refusal {
    fn id(&self) -> String {
        format!("{ID_PREFIX}{}:{}", self.word, self.by)
    }
}

/// The refusals kept, latest last.
#[derive(Default)]
pub struct Refusals(Mutex<Vec<Refusal>>);

impl Refusals {
    /// Keeps a refusal for word from by, if its user can lift it here; a
    /// newer one of the same word and sender takes the older one's place.
    pub fn note(&self, word: &str, by: &str, action: &str, now_ms: i64) {
        let Some(word) = cbb_core::wire::why::LIFTED_HERE.iter().find(|w| **w == word).copied() else { return };
        let mut v = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        v.retain(|r| !(r.word == word && r.by == by) && now_ms - r.at_ms < KEEP_MS);
        v.push(Refusal { word, by: by.to_string(), action: action.to_string(), at_ms: now_ms });
        let over = v.len().saturating_sub(MAX);
        v.drain(..over);
    }

    /// Forgets the notice id; false when it is no refusal's.
    pub fn dismiss(&self, id: &str) -> bool {
        if !id.starts_with(ID_PREFIX) {
            return false;
        }
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).retain(|r| r.id() != id);
        true
    }

    /// Forgets every refusal of word, once its switch is on.
    pub fn lifted(&self, word: &str) {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).retain(|r| r.word != word);
    }

    /// The refusals as notices of kind `refused` (Status::notices), with
    /// the word, the sender and the action as args.
    pub fn notices(&self, now_ms: i64) -> Vec<Value> {
        let v = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        v.iter()
            .filter(|r| now_ms - r.at_ms < KEEP_MS)
            .map(|r| {
                let mut args = json!({ "why": r.word, "by": r.by, "at_ms": r.at_ms.to_string() });
                if !r.action.is_empty() {
                    args["action"] = json!(r.action);
                }
                json!({ "id": r.id(), "kind": "refused", "args": args, "dismissable": true })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cbb_core::wire::why;

    #[test]
    fn keeps_what_the_user_can_lift_here_once_per_sender() {
        let r = Refusals::default();
        r.note(why::PASTE_OFF, "iPhone", "", 1_000);
        r.note(why::PASTE_OFF, "iPhone", "", 2_000);
        r.note(why::BUSY, "iPhone", "", 2_000);
        r.note(why::ACTION_OFF, "iPhone", "lock", 3_000);
        let n = r.notices(4_000);
        assert_eq!(n.len(), 2, "{n:?}");
        assert_eq!(n[0]["id"], "refused:paste_off:iPhone");
        assert_eq!(n[0]["args"]["at_ms"], "2000");
        assert_eq!(n[1]["args"]["action"], "lock");
        assert!(r.dismiss("refused:paste_off:iPhone"));
        assert!(!r.dismiss("abcd"), "a record's notice is not a refusal's");
        r.lifted(why::ACTION_OFF);
        assert!(r.notices(4_000).is_empty());
        r.note(why::HUB_OFF, "Pixel", "", 0);
        assert!(r.notices(KEEP_MS).is_empty(), "an old refusal is no notice");
    }
}
