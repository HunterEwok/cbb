// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The portals of the desktop (XDG Desktop Portal), through which a program
//! in a sandbox asks for what is outside of it, and the desktop asks the
//! person.

use std::os::fd::OwnedFd;
use std::sync::atomic::{AtomicU32, Ordering};

use futures_channel::oneshot;
use gtk::gio::prelude::*;
use gtk::{gio, glib};

const DESKTOP: &str = "org.freedesktop.portal.Desktop";
const OBJECT: &str = "/org/freedesktop/portal/desktop";

/// How a portal answered a request.
#[derive(Debug)]
pub enum Refused {
    /// The person said no.
    Declined,
    Failed(String),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Declined => f.write_str("the person did not allow it"),
            Refused::Failed(why) => f.write_str(why),
        }
    }
}

fn failed(e: impl std::fmt::Display) -> Refused {
    Refused::Failed(e.to_string())
}

pub async fn bus() -> Result<gio::DBusConnection, Refused> {
    gio::bus_get_future(gio::BusType::Session).await.map_err(failed)
}

/// Asks by a method that gives a request, and waits for the desktop's answer
/// to it. `first` are the arguments before the options, and `fd` is what they
/// name as the handle 0.
pub async fn ask(
    bus: &gio::DBusConnection,
    portal: &str,
    method: &str,
    first: Vec<glib::Variant>,
    fd: Option<OwnedFd>,
    options: glib::VariantDict,
) -> Result<glib::VariantDict, Refused> {
    static LAST: AtomicU32 = AtomicU32::new(0);
    let token = format!("cbb{}", LAST.fetch_add(1, Ordering::Relaxed));
    options.insert("handle_token", &token);
    let name = bus.unique_name().unwrap_or_default().trim_start_matches(':').replace('.', "_");
    let request = format!("{OBJECT}/request/{name}/{token}");
    let (tells, told) = oneshot::channel();
    let tells = std::cell::Cell::new(Some(tells));
    let hears = bus.subscribe_to_signal(
        Some(DESKTOP),
        Some("org.freedesktop.portal.Request"),
        Some("Response"),
        Some(&request),
        None,
        gio::DBusSignalFlags::NONE,
        move |signal| {
            if let Some(tells) = tells.take() {
                _ = tells.send(signal.parameters.clone());
            }
        },
    );
    let arguments = first.into_iter().chain([options.end()]);
    call(bus, portal, method, glib::Variant::tuple_from_iter(arguments), fd).await?;
    let answer = told.await.map_err(failed)?;
    drop(hears);
    match answer.get::<(u32, glib::VariantDict)>() {
        Some((0, results)) => Ok(results),
        Some((1, _)) => Err(Refused::Declined),
        _ => Err(Refused::Failed(format!("{portal}.{method}: {answer}"))),
    }
}

/// Calls a method of a portal; what it gives, with a descriptor where it gives one.
pub async fn call(
    bus: &gio::DBusConnection,
    portal: &str,
    method: &str,
    arguments: glib::Variant,
    fd: Option<OwnedFd>,
) -> Result<(glib::Variant, Option<OwnedFd>), Refused> {
    let fds = fd.map(|fd| gio::UnixFDList::from_array([fd]));
    let asks = bus.call_with_unix_fd_list_future(
        Some(DESKTOP),
        OBJECT,
        &format!("org.freedesktop.portal.{portal}"),
        method,
        Some(&arguments),
        None,
        gio::DBusCallFlags::NONE,
        -1,
        fds.as_ref(),
    );
    let (answer, fds) = asks.await.map_err(failed)?;
    let fd = fds.filter(|f| f.length() > 0).map(|f| f.get(0)).transpose().map_err(failed)?;
    Ok((answer, fd))
}

/// A property of a portal; nothing where the desktop has no such portal.
pub fn property(portal: &str, name: &str) -> Option<glib::Variant> {
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
    let arguments = (format!("org.freedesktop.portal.{portal}"), name).to_variant();
    let answer = bus.call_sync(
        Some(DESKTOP),
        OBJECT,
        "org.freedesktop.DBus.Properties",
        "Get",
        Some(&arguments),
        None,
        gio::DBusCallFlags::NONE,
        1000,
        gio::Cancellable::NONE,
    );
    answer.ok()?.try_child_value(0)?.as_variant()
}

#[cfg(test)]
mod tests;
