// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the relay keeps of a group, in memory only: the period of its
//! server credentials, by the period's tag (docs/relay-budget.md).

use std::net::IpAddr;
use std::sync::Arc;

use cbb_core::certs::KeyHash;

use super::budget::Caps;
use super::server::{Inner, Member, State};

/// How long a period lasts: a credential that claims to last longer, which
/// no group makes, holds its entry no longer (the forwarder's
/// periodLifetime, docs/protocol.md, section 13).
pub const PERIOD_LIFETIME_MS: u64 = 35 * 24 * 3600 * 1000;

/// What the periods an open relay remembers may cost each source that
/// first registered them, and all together: the forwarder's numbers for
/// the same table (internal/forward/state.go, networkTags, wideTags,
/// providerTags and rememberedGroups; docs/relay-budget.md).
pub const REMEMBERED_CAPS: Caps = Caps { address: 0, network: 256, wide: 1024, provider: 4096, all: 100_000 };

/// What the relay holds of a group that registered with credentials: the
/// period key it first saw for the period's tag, the newest versions of its
/// credentials, and the members the newest members' credential lists. It
/// stays until the newest credential it took has expired, also while no
/// device of the group is on the relay, so that a member cannot take the
/// tag with a period key of its own while the group is away.
pub struct Period {
    pub signer: KeyHash,
    pub hubs: u64,
    pub members_version: u64,
    pub members: Option<Vec<KeyHash>>,
    /// When the newest credential taken expires, in Unix milliseconds.
    pub until_ms: u64,
    /// The members' credential taken was signed by the period key, not by
    /// an admin.
    pub members_by_period: bool,
    /// The source that registered the period first, which pays for it.
    pub payer: Option<IpAddr>,
}

/// What a registration's credentials show of their period: the key that signed the hubs' credential (the period key),
/// the hubs' credential's version, and the members' credential's version
/// with the server keys it lists.
pub struct Shown {
    pub signer: KeyHash,
    pub hubs: u64,
    pub members: Option<(u64, Vec<KeyHash>)>,
    /// When the later of the credentials expires, in Unix milliseconds.
    pub until_ms: u64,
    /// The members' credential is signed by the period key, not by an
    /// admin.
    pub by_period: bool,
}

impl Inner {
    /// Checks the credentials p against what the relay holds for their
    /// period: they are of the key that registered it first, and no older
    /// than the ones it saw. It changes nothing; take_period_locked does.
    pub fn check_period_locked(st: &State, tag: &str, p: &Shown, from: Option<IpAddr>) -> Option<String> {
        let Some(cur) = st.periods.get(tag) else {
            return st
                .remembered
                .full(from, 1)
                .map(|_| "this relay cannot remember another group now; try again later".into());
        };
        let members = p.members.as_ref().map_or(0, |m| m.0);
        if cur.signer != p.signer {
            return Some("another key registered this group's period first".into());
        }
        // A members' credential of the period key replaces an admin's
        // whatever its number, so that an admin's highest version cannot
        // keep the root's out for the rest of the period.
        let over_admin = p.by_period && !cur.members_by_period;
        if p.hubs < cur.hubs || (members < cur.members_version && !over_admin) {
            return Some("the group's credentials are older than ones this relay saw".into());
        }
        None
    }

    /// The devices of the period tag that the credentials p would leave out
    /// when taken.
    pub fn leaving_locked(st: &State, tag: &str, p: &Shown) -> Option<Vec<KeyHash>> {
        let (version, members) = p.members.as_ref()?;
        if let Some(cur) = st.periods.get(tag)
            && cur.members.is_some()
            && *version <= cur.members_version
            && !(p.by_period && !cur.members_by_period)
        {
            return None;
        }
        Some(members.clone())
    }

    /// Takes the credentials p, which check_period_locked let through, for
    /// their period; the devices a newer members' credential no longer
    /// lists go.
    pub fn take_period_locked(&self, st: &mut State, tag: &str, p: &Shown, from: Option<IpAddr>, now_ms: u64) {
        let (version, listed) = p.members.clone().unwrap_or_default();
        if !st.periods.contains_key(tag) {
            st.remembered.add(from, 1);
        }
        let cur = st.periods.entry(tag.to_string()).or_insert(Period {
            signer: p.signer,
            hubs: 0,
            members_version: 0,
            members: None,
            until_ms: 0,
            members_by_period: false,
            payer: from,
        });
        cur.hubs = p.hubs;
        cur.until_ms = cur.until_ms.max(p.until_ms.min(now_ms.saturating_add(PERIOD_LIFETIME_MS)));
        if version > cur.members_version || cur.members.is_none() || (p.by_period && !cur.members_by_period) {
            cur.members_version = version;
            cur.members_by_period = p.by_period;
            cur.members = Some(listed.clone());
            let gone: Vec<Arc<Member>> = st
                .groups
                .get(tag)
                .map(|g| g.values().filter(|o| !listed.contains(&o.leaf)).cloned().collect())
                .unwrap_or_default();
            for o in gone {
                self.drop_locked(st, &o);
            }
        }
    }

    /// Forgets the periods whose newest credential has expired by now_ms
    /// and of which no device is on the relay, giving back what their
    /// sources paid.
    pub fn prune_periods_locked(st: &mut State, now_ms: u64) {
        let gone: Vec<String> = st
            .periods
            .iter()
            .filter(|(tag, p)| p.until_ms <= now_ms && !st.groups.contains_key(*tag))
            .map(|(tag, _)| tag.clone())
            .collect();
        for tag in gone {
            if let Some(p) = st.periods.remove(&tag) {
                st.remembered.remove(p.payer, 1);
            }
        }
    }
}
