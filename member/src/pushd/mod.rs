// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb-wake, the service on cbb.tools that wakes closed phones (docs/wake.md),
//! behind nginx. A phone gives it the token of its push platform and gets a sealed
//! address ([`address`]); who has the address asks to wake the phone once, and the
//! service asks the platform: APNs for the iPhone and the iPad, FCM for Android
//! with Play services, UnifiedPush for Android without, Push Kit for HarmonyOS. A push
//! carries nothing but whether it is loud, and to Push Kit one phrase, always the same.
//!
//! - [`serve`] takes the requests, [`settings`] is its file, [`command`] the program;
//! - [`budget`] says who asks too often, [`voids`] which addresses are over;
//! - [`apns`], [`fcm`], [`unifiedpush`] and [`pushkit`] are the ways to the platforms.

pub mod address;
pub mod apns;
pub mod budget;
pub mod command;
pub mod fcm;
mod h1;
pub mod h2;
pub mod pushkit;
pub mod serve;
pub mod settings;
mod shares;
mod target;
mod tls12;
pub mod unifiedpush;
pub mod voids;

#[cfg(test)]
mod tests;

use std::time::Duration;

pub use cbb_core::wake::Platform;
pub use target::{Huawei, UnifiedPush};

/// What a platform did with a push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Sent,
    /// The token is dead: the app was removed, or has another one.
    Gone,
    /// Not now; it may take one after this long.
    Later(Duration),
    /// The service has no way to this platform.
    NoPath,
}

/// The outcome and, when it is not [`Outcome::Sent`], why, for the log: never with
/// the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    pub outcome: Outcome,
    pub why: String,
}

impl Done {
    fn new(outcome: Outcome, why: impl Into<String>) -> Done {
        Done { outcome, why: why.into() }
    }

    /// The same after this long, for a cause that is likely to pass.
    fn later(seconds: u64, why: impl Into<String>) -> Done {
        Done::new(Outcome::Later(Duration::from_secs(seconds)), why)
    }

    fn no_path(why: impl Into<String>) -> Done {
        Done::new(Outcome::NoPath, why)
    }
}

/// One push.
#[derive(Debug, Clone, Copy)]
pub struct Push<'a> {
    pub token: &'a [u8],
    /// The person sees a notification; without it only the app wakes.
    pub loud: bool,
    /// When the platform drops it if the phone is not reached (Unix seconds).
    pub expires_s: u64,
    /// Who asked, as a keyed hash, for the budgets a way keeps of its own.
    pub source: [u8; 32],
}

/// The way to a platform's push service. It sends a push once.
pub trait Way: Send + Sync {
    fn send(&self, p: &Push<'_>) -> Done;
}

/// The seconds since 1970.
fn now_s() -> u64 {
    u64::try_from(crate::uptime::wall_ms() / 1000).unwrap_or(0)
}
