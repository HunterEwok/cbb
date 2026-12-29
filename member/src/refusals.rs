// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The commands this computer refused for a switch its own user can turn
//! on here ([`refusal::LIFTED_HERE`]), kept for a while so that
//! its app tells the user and offers to turn it on (docs/apps.md,
//! "Refused commands"): one notice for each word and sender, the latest,
//! until the user dismisses it or turns the switch on. Only these: a
//! refusal the user can do nothing about, or a command carried out, is no
//! notice, as routine work tells nobody.

use std::sync::{Mutex, MutexGuard, PoisonError};

use cbb_api::v1 as api;
use cbb_core::refusal;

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
    /// The sender's device name.
    by: String,
    /// The quick action's name, for an action refused.
    action: String,
    at_ms: i64,
}

impl Refusal {
    fn id(&self) -> String {
        format!("{ID_PREFIX}{}:{}", self.word, self.by)
    }

    fn notice(&self) -> api::Notice {
        let action = (!self.action.is_empty()).then(|| ("action", self.action.clone()));
        let args = [("why", self.word.to_owned()), ("by", self.by.clone()), ("at_ms", self.at_ms.to_string())];
        let args = args.into_iter().chain(action).map(|(k, v)| (k.to_owned(), v)).collect();
        api::Notice { id: self.id(), kind: "refused".into(), args, dismissable: true }
    }
}

/// The refusals kept, latest last.
#[derive(Default)]
pub struct Refusals(Mutex<Vec<Refusal>>);

impl Refusals {
    fn kept(&self) -> MutexGuard<'_, Vec<Refusal>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps a refusal for word from by, if its user can lift it here; a
    /// newer one of the same word and sender takes the older one's place.
    /// The notice, or None for a refusal that is none.
    pub fn note(&self, word: &str, by: &str, action: &str, now_ms: i64) -> Option<api::Notice> {
        let word = refusal::LIFTED_HERE.iter().find(|w| **w == word).copied()?;
        let mut v = self.kept();
        v.retain(|r| !(r.word == word && r.by == by) && now_ms - r.at_ms < KEEP_MS);
        let r = Refusal { word, by: by.to_string(), action: action.to_string(), at_ms: now_ms };
        let notice = r.notice();
        v.push(r);
        let over = v.len().saturating_sub(MAX);
        v.drain(..over);
        Some(notice)
    }

    /// Forgets the notice id; false when it is no refusal's.
    pub fn dismiss(&self, id: &str) -> bool {
        if !id.starts_with(ID_PREFIX) {
            return false;
        }
        self.kept().retain(|r| r.id() != id);
        true
    }

    /// Forgets every refusal.
    pub fn clear(&self) {
        self.kept().clear();
    }

    /// Forgets every refusal of word, once its switch is on.
    pub fn lifted(&self, word: &str) {
        self.kept().retain(|r| r.word != word);
    }

    /// Forgets every refusal of `word` for the quick action `action`, once
    /// it is on.
    pub fn lifted_for(&self, word: &str, action: &str) {
        self.kept().retain(|r| r.word != word || r.action != action);
    }

    /// The refusals as notices of kind `refused`, with the word, the sender
    /// and the action as args.
    pub fn notices(&self, now_ms: i64) -> Vec<api::Notice> {
        self.kept().iter().filter(|r| now_ms - r.at_ms < KEEP_MS).map(Refusal::notice).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cbb_core::refusal as why;

    #[test]
    fn keeps_what_the_user_can_lift_here_once_per_sender() {
        let r = Refusals::default();
        r.note(why::PASTE_OFF, "iPhone", "", 1_000);
        r.note(why::PASTE_OFF, "iPhone", "", 2_000);
        assert_eq!(r.note(why::BUSY, "iPhone", "", 2_000), None);
        r.note(why::ACTION_OFF, "iPhone", "lock", 3_000);
        let n = r.notices(4_000);
        assert_eq!(n.len(), 2, "{n:?}");
        assert_eq!(n[0].id, "refused:paste_off:iPhone");
        assert_eq!(n[0].args["at_ms"], "2000");
        assert_eq!(n[1].args["action"], "lock");
        assert!(r.dismiss("refused:paste_off:iPhone"));
        assert!(!r.dismiss("abcd"), "a record's notice is not a refusal's");
        r.lifted_for(why::ACTION_OFF, "reboot");
        assert_eq!(r.notices(4_000).len(), 1);
        r.lifted_for(why::ACTION_OFF, "lock");
        assert!(r.notices(4_000).is_empty());
        r.note(why::SYNC_OFF, "Pixel", "", 0);
        assert!(r.notices(KEEP_MS).is_empty(), "an old refusal is no notice");
    }
}
