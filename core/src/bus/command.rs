// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What one device tells another to do (docs/bus-group.md, "Commands"): to turn
//! something off or on, a remote paste, or a quick action.
//!
//! A command is a request of the bus of the mode at most once, and how it ended is
//! the answer. One that was under way for longer than
//! [`crate::bus::limits::COMMAND_MS`] is not begun: the person who gave it no longer
//! waits for it.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::bus::limits::{COMMANDS, OUTCOME_MS};
use crate::bus::message::{Code, Id, Text, code_of, word_of};
use crate::bus::node::{Answer, RequestHandle};

/// The longest while something is turned off for from another device: 30
/// days.
pub const MAX_FOR_MS: u64 = 2_592_000_000;
/// The longest text of a paste, in bytes.
pub const MAX_PASTE: usize = 1 << 20;
/// The longest name of a quick action, in bytes.
pub const MAX_ACTION: usize = 64;

/// What another device can turn off or on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    /// The device gives no copies of its own.
    Mute,
    /// It exchanges copies.
    Exchange,
    /// It takes remote pastes.
    Paste,
    /// It runs quick actions.
    Actions,
    /// It exchanges over the internet.
    Internet,
    /// It serves the group as its hub.
    Hub,
}

impl Switch {
    const ALL: [(Switch, u64); 6] = [
        (Switch::Mute, 1),
        (Switch::Exchange, 2),
        (Switch::Paste, 3),
        (Switch::Actions, 4),
        (Switch::Internet, 5),
        (Switch::Hub, 6),
    ];

    /// Its number in a message.
    pub fn number(self) -> u64 {
        Switch::ALL.iter().find(|(s, _)| *s == self).map_or(0, |(_, n)| *n)
    }

    /// The switch with this number, if this version knows it.
    pub fn from_number(number: u64) -> Option<Switch> {
        Switch::ALL.iter().find(|(_, n)| *n == number).map(|(s, _)| *s)
    }
}

/// `set`: turns something of a device off or on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Set {
    /// What.
    pub switch: Switch,
    /// On or off.
    pub on: bool,
    /// For how long, in milliseconds; 0 until somebody turns it back.
    pub for_ms: u64,
}

/// What a remote paste pastes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// This text.
    Text(Text),
    /// The images or files of the offer with this ID, which are there.
    Offer(Id),
}

/// A remote paste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paste {
    /// What to paste.
    pub what: What,
    /// The person hid the text: no screen shows it.
    pub hidden: bool,
    /// Typed key by key, not pasted.
    pub typed: bool,
    /// Enter after it.
    pub enter: bool,
}

/// What a device tells another to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// To turn something off or on.
    Set(Set),
    /// To paste.
    Paste(Paste),
    /// To run the quick action of this name.
    Action(String),
}

/// How it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The device did it.
    Done,
    /// The device did not. The word is one of [`crate::refusal`] or empty,
    /// the reason is for the log.
    Refused {
        /// The word.
        word: String,
        /// The reason.
        reason: String,
    },
    /// The text is longer than the only way there takes: nothing happened.
    TooLong {
        /// How long it is, in bytes.
        length: usize,
        /// The most that goes there.
        limit: usize,
    },
    /// Files, and the only way there takes none: nothing happened.
    NoFiles,
    /// The device was not reached: nothing happened there.
    Away,
    /// No answer came, and the device may have done it.
    Unknown,
}

impl Outcome {
    /// The refusal of this device with a word of [`crate::refusal`].
    pub fn refused(word: &str) -> Outcome {
        Outcome::Refused { word: word.into(), reason: String::new() }
    }

    /// The code of a refusal and its reason; None once it was done.
    pub(crate) fn code(&self) -> Option<(Code, &str)> {
        match self {
            Outcome::Done => None,
            Outcome::Refused { word, reason } => Some((code_of(word), reason)),
            Outcome::TooLong { .. } | Outcome::NoFiles | Outcome::Away | Outcome::Unknown => {
                Some((Code::EXECUTION_FAILED, ""))
            }
        }
    }

    /// What the answer of another device means. Its reason comes in debug mode
    /// only, and is in its own log always. A code without a word is in the reason,
    /// so that nobody has to guess.
    pub(crate) fn of(answer: &Answer) -> Outcome {
        match answer {
            Answer::Body(_) => Outcome::Done,
            // The device did it before and no longer has the answer, or it began
            // again since and does not know.
            Answer::Error { code: Code::RESPONSE_NOT_KEPT | Code::OUTCOME_UNKNOWN, .. }
            | Answer::Version(_)
            | Answer::Nonsense => Outcome::Unknown,
            Answer::Error { code, reason } => {
                let word: String = word_of(*code).into();
                let reason = if word.is_empty() {
                    let gap = if reason.is_empty() { "" } else { ": " };
                    format!("code {:#06x}{gap}{reason}", code.value())
                } else {
                    reason.clone()
                };
                Outcome::Refused { word, reason }
            }
        }
    }
}

/// Who waits for the outcome.
pub type End = Box<dyn FnOnce(Outcome) + Send>;

/// The commands of others that this device carries out now, each with when it was
/// begun. The bus knows which ones it was given before.
#[derive(Default)]
pub(crate) struct Commands(Vec<(RequestHandle, u64)>);

impl Commands {
    /// The device begins one; false when too much is under way.
    pub fn begin(&mut self, now: u64, request: RequestHandle) -> bool {
        let room = self.0.len() < COMMANDS;
        if room {
            self.0.push((request, now));
        }
        room
    }

    /// It ended here; false when nobody waits for that any more.
    pub fn done(&mut self, request: RequestHandle) -> bool {
        let at = self.0.iter().position(|(r, _)| *r == request);
        at.map(|at| self.0.swap_remove(at)).is_some()
    }

    /// The next one that takes longer than the device that gave it waits.
    pub fn late(&mut self, now: u64) -> Option<RequestHandle> {
        let at = self.0.iter().position(|(_, at)| at.saturating_add(OUTCOME_MS) <= now)?;
        Some(self.0.swap_remove(at).0)
    }

    /// When [`Commands::late`] has one.
    pub fn deadline(&self) -> Option<u64> {
        self.0.iter().map(|(_, at)| at.saturating_add(OUTCOME_MS)).min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refusal;

    #[test]
    fn a_switch_has_one_number() {
        for (s, n) in Switch::ALL {
            assert_eq!((s.number(), Switch::from_number(n)), (n, Some(s)));
        }
        assert_eq!(Switch::from_number(99), None);
    }

    /// What the answer means, for the person who gave the command: whoever may
    /// have done it is never said to have refused it.
    #[test]
    fn an_answer_says_how_a_command_ended() {
        let of = |code, reason: &str| Outcome::of(&Answer::Error { code, reason: reason.into() });
        assert_eq!(Outcome::of(&Answer::Body(Default::default())), Outcome::Done);
        for may in [of(Code::RESPONSE_NOT_KEPT, ""), of(Code::OUTCOME_UNKNOWN, ""), Outcome::of(&Answer::Nonsense)] {
            assert_eq!(may, Outcome::Unknown);
        }
        for word in refusal::ALL.into_iter().filter(|w| *w != refusal::NO_ANSWER) {
            let (code, reason) = (Outcome::refused(word).code().unwrap().0, "why");
            assert_eq!(of(code, reason), Outcome::Refused { word: word.into(), reason: reason.into() });
        }
        let reason = |o| if let Outcome::Refused { word, reason } = o { (word, reason) } else { panic!("{o:?}") };
        assert_eq!(reason(of(Code::new(0x9999), "")), ("".into(), "code 0x9999".into()), "nobody has to guess");
        assert_eq!(reason(of(Code::new(0x9999), "why")), ("".into(), "code 0x9999: why".into()));
        assert_eq!(Outcome::Done.code(), None);
        assert_eq!(Outcome::Away.code(), Some((Code::EXECUTION_FAILED, "")));
    }
}
