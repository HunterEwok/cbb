// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The transfers of other devices that began and did not all come. The bus has
//! no clock for them: one whose packets were lost keeps its place among the open
//! transfers until the sender begins another session, or until this device
//! forgets it (api 6.2 of the bus). Without that a bad network takes all places
//! in some hours, and the device hears nobody.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec::Vec;

use cpb::codec::Number;
use cpb::device::events::Event as BusEvent;
use cpb::device::log::KeyReference;
use cpb::device::transfers::Direction;
use cpb::status::Status;

use super::Node;
use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::limits::UNFINISHED_MS;
use crate::bus::message::protocol;

/// How long a device that woke up has to hear that its mailbox is no longer
/// connected.
const AWAKE_MS: u64 = 60_000;

/// One transfer that is on its way.
struct Coming {
    from: KeyReference,
    number: Number,
    since: u64,
    /// The packets taken, and the number of the last one once it came.
    taken: u32,
    last: Option<Number>,
    /// It carries a content, whose packets go as the receiver takes them.
    content: bool,
}

/// All of them.
#[derive(Default)]
pub(super) struct Unfinished {
    coming: Vec<Coming>,
    /// When this device last looked for old ones, and until when it goes easy on
    /// them after a longer time without a look: it may have slept.
    looked: u64,
    awake: u64,
}

impl Unfinished {
    /// Follows what the bus says of transfers.
    pub(super) fn event(&mut self, now: u64, event: &BusEvent) {
        let at = |list: &[Coming], from: &KeyReference, number| {
            list.iter().position(|c| c.from == *from && c.number == number)
        };
        match event {
            BusEvent::TransferOpened { transfer: t, application_protocol, .. } => {
                // The number of an earlier session comes again.
                if let Some(at) = at(&self.coming, &t.device, t.transfer_number) {
                    self.coming.swap_remove(at);
                }
                self.coming.push(Coming {
                    from: t.device,
                    number: t.transfer_number,
                    since: now,
                    taken: 0,
                    last: None,
                    content: *application_protocol == protocol::CONTENT,
                });
            }
            BusEvent::PacketAccepted { transfer: t, packet_number, end_of_transfer, .. } => {
                let Some(at) = at(&self.coming, &t.device, t.transfer_number) else { return };
                let Some(c) = self.coming.get_mut(at) else { return };
                if c.content {
                    c.since = now;
                }
                c.taken = c.taken.saturating_add(1);
                c.last = c.last.or(end_of_transfer.then_some(*packet_number));
                if c.last.is_some_and(|last| last.get() == c.taken) {
                    self.coming.swap_remove(at);
                }
            }
            BusEvent::TransferEnded { transfer: t, .. } if t.direction == Direction::Incoming => {
                if let Some(at) = at(&self.coming, &t.device, t.transfer_number) {
                    self.coming.swap_remove(at);
                }
            }
            // The transfers of the session and of the group state before are over.
            BusEvent::SessionStarted | BusEvent::GroupStateAccepted { .. } | BusEvent::EpochChanged { .. } => {
                self.coming.clear();
            }
            BusEvent::PeerSessionStarted { device } => self.coming.retain(|c| c.from != *device),
            _ => {}
        }
    }

    /// Whether this device may just have woken up.
    fn slept(&mut self, now: u64) -> bool {
        if now.saturating_sub(core::mem::replace(&mut self.looked, now)) >= UNFINISHED_MS {
            self.awake = now.saturating_add(AWAKE_MS);
        }
        now < self.awake
    }

    /// What to forget once they hold half of the `places`, or three quarters
    /// while the rest of one may still `lie` in the mailbox: of each sender the
    /// number up to which no transfer is waited for any more. A few stay, because
    /// what lies in a mailbox has a lower number than what came straight, and
    /// goes with them, and so do all that are older than a content that comes.
    fn old(&mut self, now: u64, places: usize, lie: bool) -> BTreeMap<DeviceId, (KeyReference, Number)> {
        let mut old = BTreeMap::new();
        let (held, half) = (self.coming.len(), places.div_ceil(2));
        if held < if lie { half.saturating_add(places / 4) } else { half } {
            return old;
        }
        let lost = |c: &Coming| now.saturating_sub(c.since) >= UNFINISHED_MS;
        let mut comes = Vec::new();
        for c in self.coming.iter().filter(|c| c.content && !lost(c)) {
            comes.push((c.from, c.number));
        }
        self.coming.retain(|c| {
            let over = lost(c) && !comes.iter().any(|(from, number)| *from == c.from && *number < c.number);
            if let Some(id) = DeviceId::from_reference(c.from.as_bytes()).filter(|_| over) {
                let up_to = &mut old.entry(id).or_insert((c.from, c.number)).1;
                *up_to = c.number.max(*up_to);
            }
            !over
        });
        old
    }
}

impl Node<'_> {
    /// Frees the places of transfers that do not come any more, and says whether
    /// there were such. Later while this device did not take its mailbox yet: the
    /// rest of one may lie there, and the bus takes nothing with a lower number
    /// than one it forgot. Every event of the bus is taken before.
    pub(super) fn forget_unfinished(&mut self, now: u64) -> Result<bool, Error> {
        let slept = self.unfinished.slept(now);
        let lie = self.ways.lies(slept);
        let old = self.unfinished.old(now, self.places, lie);
        let some = !old.is_empty();
        for (device, (from, up_to)) in old {
            let up_to = up_to.get();
            self.say(&format!("packets of {device:?} were lost: its transfers up to {up_to} are over"));
            match self.core.forget_transfers(from.as_bytes(), up_to) {
                // Its session ended, and they with it.
                Err(Status::NoPeerSession) => {}
                forgot => self.check("forget lost transfers", forgot)?,
            }
        }
        Ok(some)
    }
}

#[cfg(test)]
mod tests {
    use cpb::device::transfers::{EndReason, TransferId};

    use super::*;

    const MINUTE: u64 = 60_000;

    fn from(n: u8) -> KeyReference {
        KeyReference::new(&[n; 32]).unwrap()
    }

    fn number(n: u32) -> Number {
        Number::new(n).unwrap()
    }

    fn id(n: u8, transfer: u32) -> TransferId {
        TransferId { device: from(n), direction: Direction::Incoming, transfer_number: number(transfer) }
    }

    fn opened(n: u8, transfer: u32) -> BusEvent {
        let transfer = id(n, transfer);
        BusEvent::TransferOpened { transfer, max_transfer_length: 2, receive_limit: 2, application_protocol: 1 }
    }

    /// Of each sender the highest old number, once half of the places are taken,
    /// and nothing that is still on its way.
    #[test]
    fn what_was_lost_is_forgotten() {
        let mut u = Unfinished::default();
        for (now, n, transfer) in [(0, 1, 5), (1, 1, 7), (2, 2, 3), (UNFINISHED_MS, 1, 9)] {
            u.event(now, &opened(n, transfer));
        }
        assert!(u.old(UNFINISHED_MS + 2, 9, false).is_empty(), "there is room");
        let old: Vec<_> = u.old(UNFINISHED_MS + 2, 8, false).into_values().collect();
        assert_eq!(old, [(from(1), number(7)), (from(2), number(3))]);
        assert_eq!(u.coming.len(), 1);
        assert!(u.old(UNFINISHED_MS + 2, 1, false).is_empty(), "transfer 9 is young");
        u.event(MINUTE, &BusEvent::PeerSessionStarted { device: from(1) });
        assert!(u.coming.is_empty());
    }

    /// The packets of a content go as they are taken, so a long one is on its way
    /// for as long as something of it comes; and what is older than it stays,
    /// because the bus forgets all numbers up to one.
    #[test]
    fn a_content_that_comes_is_not_forgotten() {
        let content = |transfer| {
            let transfer = id(1, transfer);
            let application_protocol = protocol::CONTENT;
            BusEvent::TransferOpened {
                transfer,
                max_transfer_length: 9_000,
                receive_limit: 9_000,
                application_protocol,
            }
        };
        let packet = |packet| BusEvent::PacketAccepted {
            transfer: id(1, 6),
            packet_number: number(packet),
            end_of_transfer: false,
            payload: Default::default(),
        };
        let mut u = Unfinished::default();
        u.event(0, &content(6));
        u.event(0, &opened(1, 7));
        u.event(MINUTE, &packet(1));
        u.event(2 * MINUTE, &packet(2));
        u.event(2 * MINUTE, &opened(1, 5));
        assert!(u.old(3 * MINUTE, 1, false).is_empty(), "a later one would take the content along");
        // It stops, and all of them are over.
        let old: Vec<_> = u.old(2 * MINUTE + UNFINISHED_MS, 1, false).into_values().collect();
        assert_eq!(old, [(from(1), number(7))]);
    }

    /// While the mailbox was not taken yet, the rest of a transfer may lie there: only
    /// where the places run out it is forgotten all the same.
    #[test]
    fn what_may_lie_in_the_mailbox_is_waited_for() {
        let mut u = Unfinished::default();
        for transfer in 1..=8 {
            u.event(0, &opened(1, transfer));
        }
        assert!(u.old(UNFINISHED_MS, 16, true).is_empty());
        assert!(u.old(UNFINISHED_MS, 10, true).len() == 1, "7 of 10 are three quarters");
        assert!(u.coming.is_empty());
        // A device that did not look for so long may have slept.
        assert!(!u.slept(MINUTE) && !u.slept(2 * MINUTE));
        let woke = 2 * MINUTE + UNFINISHED_MS;
        assert!(u.slept(woke) && u.slept(woke + AWAKE_MS - 1) && !u.slept(woke + AWAKE_MS));
    }

    #[test]
    fn what_ended_is_not_waited_for() {
        let mut u = Unfinished::default();
        u.event(0, &opened(1, 1));
        u.event(0, &BusEvent::TransferEnded { transfer: id(1, 1), reason: EndReason::Forgotten });
        assert!(u.coming.is_empty());
        for _ in 0..2 {
            u.event(0, &opened(1, 2));
        }
        assert_eq!(u.coming.len(), 1);
        u.event(0, &BusEvent::SessionStarted);
        assert!(u.coming.is_empty());
    }
}
