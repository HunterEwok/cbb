// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The ways to a phone's push platform: APNs for the iPhone and the iPad,
//! FCM for Android with Play services, UnifiedPush for Android without.
//! Each takes a sealed body of one size, a challenge for the token's holder,
//! or both, and says what the platform did with it. Who may send to which
//! token is the mailbox server's to decide, which is not written yet
//! (docs/bus.md, "Not built").

pub mod apns;
pub mod fcm;
pub mod h2;
mod shares;
mod target;
pub mod unifiedpush;

#[cfg(test)]
mod tests;

use std::time::Duration;

pub use target::UnifiedPush;

/// The platforms.
pub const ENV_APNS: u64 = 1;
pub const ENV_APNS_SANDBOX: u64 = 2;
pub const ENV_FCM: u64 = 3;
pub const ENV_UNIFIEDPUSH: u64 = 4;

/// The size of every body: base64 of it in each service's wrapper stays
/// under its 4096 bytes (APNs, FCM), and RFC 8291's encryption of it under
/// UnifiedPush's.
pub const MAX_BODY: usize = 2972;

/// What a platform did with a body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Sent,
    /// The token is dead (the app was removed): the members drop it.
    Gone,
    /// Not now; try after this long.
    Later(Duration),
    /// The service has no way to this platform.
    NoPath,
}

/// A challenge for the token's holder: the value it answers with, and 8
/// bytes that say which of its keys the challenge is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Challenge {
    pub value: [u8; 16],
    pub key: [u8; 8],
}

impl Challenge {
    /// The 24 bytes the platforms carry.
    pub fn bytes(&self) -> [u8; 24] {
        let mut out = [0u8; 24];
        out[..16].copy_from_slice(&self.value);
        out[16..].copy_from_slice(&self.key);
        out
    }
}

/// What the service hands a platform: a body, a challenge, or both.
#[derive(Debug, Clone, Copy)]
pub struct Delivery<'a> {
    pub env: u64,
    pub token: &'a [u8],
    pub body: Option<&'a [u8]>,
    pub challenge: Option<Challenge>,
    /// The body wakes the app and shows nothing:
    /// a platform that shows a notification for a body sends a background
    /// push instead.
    pub silent: bool,
    /// When the platform drops it if the phone is not reached (Unix
    /// seconds).
    pub expires_s: u64,
    /// Who asked, as a keyed hash, for the budgets a platform keeps of its
    /// own.
    pub tag: [u8; 32],
}

/// A platform's push service.
pub trait Platform: Send + Sync {
    fn send(&self, d: &Delivery<'_>) -> Outcome;
}
