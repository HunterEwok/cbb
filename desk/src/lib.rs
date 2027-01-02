// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What stands behind the window of a computer's app: the other end of the
//! engine, what the app shows and does, its words, its themes and its files.
//! The window itself is drawn by the app (apps/linux), which hands in how its
//! system does things (`system::System`) and runs the futures on its own loop.
//! Everything here but the engines runs on the window's one thread.

pub mod cbb;
pub mod clock;
pub mod engine;
pub mod files;
pub mod grid;
pub mod guard;
pub mod log;
pub mod look;
pub mod model;
pub mod qr;
pub mod settings;
pub mod system;
pub mod ui;
pub mod views;
pub mod words;

#[cfg(test)]
mod testing;

pub use cbb_api::v1 as api;
pub use cbb_screens::names;

/// A future that runs on the window's thread.
pub type Later<T> = std::pin::Pin<Box<dyn Future<Output = T>>>;

/// Runs work that waits for the disk or the network beside the window's thread.
pub fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Later<T> {
    let (tell, told) = futures_channel::oneshot::channel();
    std::thread::spawn(move || _ = tell.send(work()));
    Box::pin(async move { told.await.expect("the work beside the window gives its end") })
}
