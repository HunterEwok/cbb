// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Why a device does not sync (docs/apps.md, "Why it does not sync"): the
//! reasons the screen shows, the one that matters most first, each with a
//! stable code, a level and its parameters. The apps only draw them, in
//! their own words for each code; `cbb status` prints the first.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// How much a reason stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Nothing syncs on this device.
    Stop,
    /// Some copies or some devices do not sync.
    Warn,
    /// Worth knowing; sync works.
    Info,
}

/// One reason, as the screen shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reason {
    /// The stable code the apps translate (docs/apps.md lists them).
    pub code: String,
    pub level: Level,
    /// A time, in Unix milliseconds: when sync turns on again, a mute ends
    /// or the certificate ends; 0 when the reason has none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub until_ms: i64,
    /// A device's name: the hub.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub device: String,
    /// The devices a reason is about, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<String>,
    /// A version, or a count of records as text.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// The member's own words for what went wrong, for the details.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}
