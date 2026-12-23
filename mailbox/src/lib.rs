// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server with mailboxes (docs/mailbox.md): it passes sealed messages
//! between devices that meet over the internet, and keeps sealed items for
//! a device that sleeps. It holds no key of a group and reads nothing that
//! it carries.
//!
//! - [`server`] accepts connections and answers requests ([`http`],
//!   [`net`]);
//! - [`boxes`] is the mailboxes and what lies in them, [`disk`] their files,
//!   and [`live`] the open connections of their owners;
//! - [`places`] is the copies of the groups;
//! - [`gate`] charges everything a stranger can take to its source, with the
//!   accounts of [`budget`] and the numbers of [`limits`];
//! - [`beside`] runs the server beside a hub's service, which [`confine`]
//!   closes to all else, and [`command`] as the program `cbb-mailbox`.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod beside;
pub mod boxes;
pub mod budget;
pub mod clock;
pub mod command;
pub mod confine;
pub mod disk;
pub mod fail;
pub mod frames;
pub mod gate;
pub mod http;
pub mod limits;
pub mod live;
pub mod net;
pub mod places;
pub mod server;
mod sys;
pub mod tls;

use std::sync::{Mutex, MutexGuard};

/// Where the server's log lines go.
pub type Log = std::sync::Arc<dyn Fn(&str) + Send + Sync>;

/// The lock, also after a thread that held it panicked: what it guards is
/// changed in steps that each leave it whole.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests;
