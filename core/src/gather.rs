// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Maps and sets made of a few entries, one after another. `collect` sorts the
//! entries first, with 4 to 6 KB of code for every type of them, which a small
//! device pays from its flash.

use alloc::collections::{BTreeMap, BTreeSet};

/// The map of these entries; of two with one key the later counts, as with
/// `collect`.
pub(crate) fn map<K: Ord, V>(all: impl IntoIterator<Item = (K, V)>) -> BTreeMap<K, V> {
    let mut map = BTreeMap::new();
    for (key, value) in all {
        map.insert(key, value);
    }
    map
}

/// The set of these.
pub(crate) fn set<K: Ord>(all: impl IntoIterator<Item = K>) -> BTreeSet<K> {
    let mut set = BTreeSet::new();
    for key in all {
        set.insert(key);
    }
    set
}
