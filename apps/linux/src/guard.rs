// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A defect of the app ends the one step that it broke, not the app: the
//! person sees what broke instead of a window that is gone, and the log has
//! the rest.

use std::cell::RefCell;
use std::panic::{self, AssertUnwindSafe};
use std::pin::Pin;
use std::rc::Rc;
use std::task::Poll;

use cbb_desk::Later;
use cbb_desk::api::error::Kind;
use cbb_desk::engine::Failure;
use cbb_desk::log::Log;
use cbb_desk::model::Spawn;
use gtk::glib;

type Tells = Rc<dyn Fn(&str)>;

thread_local! {
    static TELLS: RefCell<Option<Tells>> = const { RefCell::new(None) };
    /// What the last panic of this thread said, with its place.
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
    static LOG: RefCell<Option<Rc<Log>>> = const { RefCell::new(None) };
}

/// Who tells the person what broke. The log gets each panic of this thread.
pub fn on_break(tells: impl Fn(&str) + 'static, log: Rc<Log>) {
    TELLS.set(Some(Rc::new(tells)));
    LOG.set(Some(log));
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        LAST.set(info.to_string());
        LOG.with_borrow(|log| {
            if let Some(log) = log {
                log.write(&format!("the app broke: {info}\n{}", std::backtrace::Backtrace::force_capture()));
            }
        });
        usual(info);
    }));
}

/// Runs a step of the app; the app outlives a defect in it.
pub fn guard(step: impl FnOnce()) {
    if panic::catch_unwind(AssertUnwindSafe(step)).is_err() {
        let why = LAST.take();
        let tells = TELLS.with_borrow(Clone::clone);
        if let Some(tells) = tells {
            // What tells it may be what is broken.
            _ = panic::catch_unwind(AssertUnwindSafe(|| tells(&why)));
        }
    }
}

pub fn failure(why: &str) -> Failure {
    Failure::new("app/panic", Kind::Bug, "The app broke.", why)
}

/// Runs the futures of the app on the window's loop, each guarded.
pub fn spawn() -> Spawn {
    Box::new(|future| _ = glib::spawn_future_local(guarded(future)))
}

async fn guarded(mut future: Later<()>) {
    std::future::poll_fn(move |cx| {
        let mut done = Poll::Ready(());
        guard(|| done = Pin::as_mut(&mut future).poll(cx));
        done
    })
    .await;
}

#[cfg(test)]
mod tests;
