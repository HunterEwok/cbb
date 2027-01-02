// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the person types or shows to the camera.

use std::time::{Duration, Instant};

/// The recovery key typed as the sheet shows it (docs/scenario.md, MV1): four
/// rows of four groups of four characters. A full group moves the typing to
/// the next, letters become capitals, and a key pasted as one text spreads
/// over all the groups. The core reads the text; the grid only lays it out.
#[derive(Default)]
pub struct RecoveryGrid {
    cells: [String; GROUPS],
}

pub const ROWS: usize = 4;
pub const GROUPS_PER_ROW: usize = 4;
pub const GROUP_LENGTH: usize = 4;
pub const GROUPS: usize = ROWS * GROUPS_PER_ROW;

impl RecoveryGrid {
    /// The groups, row by row.
    pub fn cells(&self) -> &[String; GROUPS] {
        &self.cells
    }

    /// Takes what the person typed or pasted into a group, and gives the group where the typing goes on.
    pub fn take(&mut self, text: &str, at: usize) -> usize {
        let clean = clean(text);
        if clean.len() <= GROUP_LENGTH {
            let full = clean.len() == GROUP_LENGTH;
            self.cells[at] = clean;
            return if full && at + 1 < GROUPS { at + 1 } else { at };
        }
        // The whole of a pasted key begins at the first group, what is left of
        // one at this.
        let mut i = if clean.len() >= GROUPS * GROUP_LENGTH { 0 } else { at };
        let mut rest = clean.as_str();
        while i < GROUPS && !rest.is_empty() {
            let (group, after) = rest.split_at(GROUP_LENGTH.min(rest.len()));
            group.clone_into(&mut self.cells[i]);
            (rest, i) = (after, i + 1);
        }
        i.min(GROUPS - 1)
    }

    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(String::is_empty)
    }

    pub fn clear(&mut self) {
        self.cells = Default::default();
    }

    /// The text as on the sheet: a row on a line of its own.
    pub fn text(&self) -> String {
        self.cells.chunks(GROUPS_PER_ROW).map(|row| row.join(" ")).collect::<Vec<_>>().join("\n")
    }
}

/// Capitals, and nothing between the characters.
pub fn clean(text: &str) -> String {
    text.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_uppercase()).collect()
}

/// The code that the camera read last. It counts again only once it was out
/// of sight for two seconds, so that one of no use is not sent again and
/// again.
#[derive(Default)]
pub struct SeenCode {
    code: String,
    last: Option<Instant>,
}

impl SeenCode {
    /// Whether the text is another code, or one that came back.
    pub fn takes(&mut self, text: &str, now: Instant) -> bool {
        let text = text.trim();
        let takes =
            text != self.code || self.last.is_none_or(|l| now.saturating_duration_since(l) > Duration::from_secs(2));
        (self.code, self.last) = (text.to_owned(), Some(now));
        takes
    }

    /// The camera opens again, maybe on the same code.
    pub fn again(&mut self, now: Instant) {
        self.last = Some(now);
    }

    pub fn forget(&mut self) {
        *self = SeenCode::default();
    }
}

#[cfg(test)]
mod tests;
