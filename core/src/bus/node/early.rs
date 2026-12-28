// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The announcements that came too early. A device says who it is once on a connection,
//! and with the group state that it holds. One that has still an earlier state cannot
//! check that: the bus discards the announcement and asks the host for the state (format
//! 7.5 of the bus). Nobody says it again once the state came, so the connection would
//! stay without a name until it is closed as a stranger's. So the announcement is kept
//! here, and the bus gets it again with the next state. It is checked then as if it came
//! at that moment.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use cpb::device::names::Rule;

use super::Node;
use crate::bus::transport::{Address, announces};

/// How many are kept, and their length together. Each connection has its last one.
const MAX_EARLY: usize = 16;
const MAX_BYTES: usize = 256 << 10;

type Said = (Address, Vec<u8>);

#[derive(Default)]
pub(super) struct Early {
    /// The epoch and the number of the group state for which `kept` came too early.
    group: (u16, u32),
    kept: VecDeque<Said>,
    /// Those that the bus gets again now.
    due: VecDeque<Said>,
}

impl Early {
    fn keep(&mut self, from: Address, message: &[u8]) {
        self.kept.retain(|(a, _)| *a != from);
        self.kept.push_back((from, message.to_vec()));
        while self.kept.len() > MAX_EARLY || self.kept.iter().map(|(_, m)| m.len()).sum::<usize>() > MAX_BYTES {
            self.kept.pop_front();
        }
    }

    /// The device has this group state now.
    fn within(&mut self, group: (u16, u32)) {
        if self.group != group {
            self.group = group;
            self.due.append(&mut self.kept);
        }
    }
}

impl Node<'_> {
    /// Keeps `message`, which the bus just discarded, when that was an announcement of
    /// another group state and nobody knows yet whose the connection is.
    pub(super) fn keep_early(&mut self, from: Address, message: &[u8]) {
        let rule = self.core.last_error().map(|l| l.rule);
        let other = matches!(rule, Some(Rule::Epoch | Rule::GroupStateNumber | Rule::LineNotHeld));
        if other && announces(message) && self.asks(&from) {
            self.early.within(self.standing().group);
            self.early.keep(from, message);
        }
    }

    /// The next one that is not too early any more, if its connection is still there
    /// and without a name.
    pub(super) fn next_early(&mut self) -> Option<(Address, Vec<u8>)> {
        self.early.within(self.standing().group);
        while let Some(said) = self.early.due.pop_front() {
            if self.asks(&said.0) {
                return Some(said);
            }
        }
        None
    }

    /// Whether [`Node::next_early`] may give one.
    pub(super) fn has_early(&self) -> bool {
        !self.early.due.is_empty() || !self.early.kept.is_empty() && self.early.group != self.standing().group
    }
}
