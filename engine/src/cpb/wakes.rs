// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The closed phones that this device wakes (docs/bus-exchange.md, "Waking a device").
//! The core says when one is needed and with which push; here the push service is asked
//! for it, once. What became of that the log says, and the person hears it with what
//! did not reach the phone.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use cbb_api::v1::{self as api, request::Op};
use cbb_core::bus::DeviceId;
use cbb_core::bus::member::Member;
use cbb_core::bus::waking::Push;
use cbb_core::wake::Wake;

use super::{Inner, bus_error, lock};
use crate::mailbox::api_error;

/// Why the last push to each device did not go.
#[derive(Default)]
pub(super) struct Wakes(Mutex<BTreeMap<DeviceId, String>>);

impl Wakes {
    /// The error of something that waited for a phone, which did not come: with why it
    /// was not woken, where that is so.
    pub fn why(&self, device: DeviceId, e: api::Error) -> api::Error {
        match lock(&self.0).get(&device) {
            Some(why) => api::Error { details: format!("{}; it was not woken: {why}", e.details), ..e },
            None => e,
        }
    }
}

/// Whether the person does something with this, at this device: the app or the terminal
/// sends it because of them, and never by itself.
pub(super) fn is_of_a_person(op: &Op) -> bool {
    matches!(
        op,
        Op::ClipSend(_)
            | Op::ClipSendMedia(_)
            | Op::ClipSync(_)
            | Op::CommandSend(_)
            | Op::AwaySet(_)
            | Op::AwayServer(_)
            | Op::ProcessOpen(_)
            | Op::ProcessReadInvite(_)
            | Op::ProcessAnswer(_)
    )
}

impl Inner {
    /// The core needs `device`, which is not there. It runs on the group's thread.
    pub(super) fn wakes(self: &Arc<Self>, m: &Member<'_>, device: DeviceId, push: Push) {
        lock(&self.wakes.0).remove(&device);
        // It may have taken its address back in this moment.
        let Some(address) = m.push_address(device) else { return };
        let body = Wake { address: address.to_vec(), loud: push == Push::Loud }.write();
        let (me, name) = (Arc::downgrade(self), self.names(m).device(device).name);
        self.mail.client(&self.place.push_service()).wake(body, move |r| {
            let (Some(me), Err(f)) = (me.upgrade(), r) else { return };
            (me.setup.log)(&cbb_core::said!("{name} was not woken: {f}"));
            let e = api_error(&f);
            lock(&me.wakes.0).insert(device, format!("{}: {} {}", e.code, e.message, e.details));
        });
    }

    /// The person does something here, or the app came on the screen or left it: the host
    /// may ring if this device waits for it while they do.
    pub(super) fn person(self: &Arc<Self>, screen: Option<bool>) {
        let told = self.ask(move |m, now, _| match screen {
            Some(on) => m.on_screen(now, on),
            None => m.person_did(now),
        });
        // Without a group, or with one that is over, nothing waits for a host.
        if let Ok(Err(e)) = told {
            let e = bus_error(&e);
            (self.setup.log)(&cbb_core::said!("the group: {}: {} ({})", e.code, e.message, e.details));
        }
    }
}
