// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The transfers that carry contents ([`crate::bus::message::protocol::CONTENT`]).
//! The bus has their numbers, their packets and their ends; which bytes a packet
//! has, and what goes again, the layer above says ([`crate::bus::content`]).

use alloc::vec::Vec;

use cpb::device::events::Event as BusEvent;
use cpb::device::log::KeyReference;
use cpb::device::transfers::Direction;
use cpb::status::Status;
use cpb_application_protocols::Refusal;
use zeroize::Zeroizing;

use super::{Happened, Node, reference};
use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::message::{Took, protocol};

/// The packets that are given to the layer above together, so that it does the
/// rest of its work between them.
pub(super) const TOGETHER: usize = 64;

/// One packet of a content.
pub struct Data {
    /// The device that sent it, as the bus proves.
    pub from: DeviceId,
    /// The number of the transfer.
    pub transfer: u32,
    /// The number of the packet in it, from 1.
    pub packet: u32,
    /// What it holds.
    pub bytes: Zeroizing<Vec<u8>>,
}

impl Node<'_> {
    /// Opens a transfer of `packets` to `to`, and gives its number.
    pub fn open(&mut self, now: u64, to: DeviceId, packets: u32) -> Result<u32, Error> {
        let opened = self.protocols.open_transfer(&mut self.core, now, &reference(to), packets, protocol::CONTENT);
        let opened = opened.map_err(|refusal| Error::Protocols { doing: "open a transfer", refusal })?;
        self.send_on(now)?;
        Ok(opened.transfer_number)
    }

    /// Gives the packet `packet` of the transfer `transfer` to the bus, which
    /// takes the one marked `last` once and nothing after it. False when there is
    /// no such transfer any more.
    pub fn give(
        &mut self,
        now: u64,
        to: DeviceId,
        (transfer, packet, last): (u32, u32, bool),
        bytes: &[u8],
    ) -> Result<bool, Error> {
        let to = reference(to);
        let mut given = self.core.send_data(now, to.as_bytes(), transfer, packet, last, bytes);
        if given == Err(Status::Blocked) {
            self.send_on(now)?;
            given = self.core.send_data(now, to.as_bytes(), transfer, packet, last, bytes);
        }
        match given {
            Ok(()) => Ok(true),
            Err(Status::UnknownTransfer | Status::Suspended) => Ok(false),
            Err(s) => self.check("send a packet of a content", Err(s)),
        }
    }

    /// Sends what the bus has queued. Whoever gave packets calls it, and
    /// [`Node::drive`] afterwards.
    pub fn send_on(&mut self, now: u64) -> Result<(), Error> {
        self.protocols.advance(&mut self.core, now);
        self.transmit_fed().map(drop)
    }

    /// Ends a transfer to `to`: nothing more of it goes.
    pub fn cancel(&mut self, now: u64, to: DeviceId, transfer: u32) {
        // One that ended by itself is as good.
        let _ = self.core.cancel_transfer(now, reference(to).as_bytes(), transfer);
    }

    /// This device wants nothing more of a transfer of `from`.
    pub fn discard(&mut self, now: u64, from: DeviceId, transfer: u32) {
        let _ = self.protocols.discard_transfer(&mut self.core, now, &reference(from), transfer);
    }

    /// Tells `to` how far a content of it came. Nobody hears whether that arrived,
    /// and the next one says all of it again.
    pub fn tell_took(&mut self, now: u64, to: DeviceId, took: &Took) {
        self.above("a notification", |library, core| {
            match library.send_notification(core, now, &reference(to), protocol::OBJECT, &took.encode()) {
                Ok(_) | Err(Refusal::NoRoom | Refusal::LogicalDeviceBusy) => Ok(()),
                Err(refusal) => Err(refusal),
            }
        });
    }

    /// The next packet of a content that came.
    pub fn data(&mut self) -> Option<Data> {
        self.data.pop_front()
    }

    /// Takes what the bus says of a transfer that the library of the protocols
    /// leaves to this device, which only contents have; `payload` is what its
    /// packet has.
    pub(super) fn content_event(&mut self, event: &BusEvent, payload: Zeroizing<Vec<u8>>) {
        let id = |r: &KeyReference| DeviceId::from_reference(r.as_bytes());
        match event {
            BusEvent::PacketAccepted { transfer: t, packet_number: packet, .. } => {
                let (transfer, packet, bytes) = (t.transfer_number.get(), packet.get(), payload);
                self.data.extend(id(&t.device).map(|from| Data { from, transfer, packet, bytes }));
            }
            BusEvent::TransferEnded { transfer: t, .. } => {
                let (transfer, mine) = (t.transfer_number.get(), t.direction == Direction::Outgoing);
                self.happened.extend(id(&t.device).map(|with| Happened::ContentOver { with, transfer, mine }));
            }
            _ => {}
        }
    }
}
