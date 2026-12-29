// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The server with mailboxes (docs/mailbox.md): it passes sealed messages
//! between devices that meet over the internet, and keeps sealed items for
//! a device that sleeps. It holds no key of a group and reads nothing that
//! it carries.
//!
//! - [`server`] accepts connections; [`line`] is one of a device, over HTTP/2,
//!   and [`net`] with [`http`] one of a web server in front;
//! - [`desk`] does what a request asks;
//! - [`boxes`] is the mailboxes and what lies in them, [`disk`] their files,
//!   and [`live`] what their owners hear, with the threads that watch the
//!   connections;
//! - [`gate`] charges everything a stranger can take to its source, with the
//!   accounts of [`budget`] and the numbers of [`limits`];
//! - [`command`] is the program `cbb-mailbox`, and [`confine`] closes its
//!   process to all but its folder and its port.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod boxes;
pub mod budget;
pub mod clock;
pub mod command;
pub mod confine;
pub mod crew;
pub mod desk;
pub mod disk;
pub mod fail;
pub mod gate;
pub mod http;
pub mod limits;
pub mod line;
pub mod link;
pub mod live;
pub mod net;
pub mod server;
pub mod settings;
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
