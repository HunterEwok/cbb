// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The three messages by which a removed device learns of its removal (format 7.6 of
//! the bus). The bus says each of them once in a session and leaves it to the
//! transport to have it arrive (goals, "Outside the Bus"). The connection may end
//! with one of them, so each is kept with the device it is for, and goes again when
//! that one asks again.
//!
//! A session is announced by two messages, and the first one that came may have been
//! damaged where the host cannot see it, so the bytes of a question say little. The bus
//! names the device of a message only when it discards it, so it gets the answered one
//! once more. It says no session: a device gets all that is kept for it and takes the
//! one of its own.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use cpb::codec::MessageKind;
use cpb::device::names::Rule;
use cpb::status::Status;

use super::{Node, is};
use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::transport::{Address, To, announces};
use crate::bytes::sha256;

/// The answers kept, their length together, and how often each goes again: anybody
/// may repeat what it answers.
const MAX_ANSWERS: usize = 16;
const MAX_BYTES: usize = 512 << 10;
const TIMES: u32 = 16;
/// Over the connection it went to last an answer goes again only after this long: it
/// may be on its way.
const PAUSE_MS: u64 = 2_000;

/// An answer to a message that the bus takes once.
struct Answer {
    /// The hash of that message.
    to: [u8; 32],
    /// Its device, once the bus said so.
    device: Option<DeviceId>,
    message: Vec<u8>,
    sent: (Address, u64),
    times: u32,
}

/// A message that may get an answer.
struct Asked {
    from: Address,
    at: u64,
    hash: [u8; 32],
    message: Vec<u8>,
}

/// The answers of this session.
#[derive(Default)]
pub(super) struct Notice {
    /// The last message of another device that may get one.
    asked: Option<Asked>,
    /// The same of what this device itself is told. Its answer waits for the signature
    /// under its own session, and others may come meanwhile.
    told: Option<Asked>,
    answers: VecDeque<Answer>,
}

/// Whether `message` announces a session, to everybody or to this device.
fn of_session(message: &[u8]) -> bool {
    announces(message) || is(message, MessageKind::AddressedSessionAnnouncement)
}

/// Whether `message` may be the answer to one that `asks`.
fn answers(asks: &[u8], message: &[u8]) -> bool {
    is(message, MessageKind::KeyNotInGroup) && of_session(asks)
        || is(message, MessageKind::AnnouncementWithState) && is(asks, MessageKind::KeyNotInGroup)
        || is(message, MessageKind::HostLine) && is(asks, MessageKind::AnnouncementWithState)
}

impl Notice {
    /// The bus takes `message` from `from`.
    pub fn takes(&mut self, now: u64, from: Address, message: &[u8]) {
        let asked = || Some(Asked { from, at: now, hash: sha256(message), message: message.to_vec() });
        if is(message, MessageKind::KeyNotInGroup) {
            self.told = asked();
        } else if of_session(message) || is(message, MessageKind::AnnouncementWithState) {
            self.asked = asked();
        }
    }

    /// The bus answers the message that came from `to`.
    pub fn keep(&mut self, to: Address, message: &[u8]) {
        let own = is(message, MessageKind::AnnouncementWithState);
        let asked = if own { &self.told } else { &self.asked };
        let of = |a: &&Asked| (own || a.from == to) && answers(&a.message, message);
        let Some(a) = asked.as_ref().filter(of) else { return };
        // The answer to one session is the same whatever asked for it.
        self.answers.retain(|o| o.to != a.hash && o.message != message);
        let sent = (to, a.at);
        self.answers.push_back(Answer { to: a.hash, device: None, message: message.to_vec(), sent, times: 0 });
        let bytes = |all: &VecDeque<Answer>| all.iter().map(|a| a.message.len()).sum::<usize>();
        while self.answers.len() > MAX_ANSWERS || bytes(&self.answers) > MAX_BYTES {
            self.answers.pop_front();
        }
    }

    /// The message that the last answer is for, when the bus did not say yet whose it
    /// is.
    pub fn unnamed(&mut self) -> Option<(Address, Vec<u8>)> {
        let last = self.answers.back().filter(|a| a.device.is_none())?;
        let a = self.asked.take_if(|a| a.hash == last.to)?;
        Some((a.from, a.message))
    }

    /// The last answer is for `device`.
    pub fn names(&mut self, device: Option<DeviceId>) {
        if let Some(a) = self.answers.back_mut() {
            a.device = device;
        }
    }

    /// The bus discarded `message` of `device`, which came from `from`, since it answered
    /// its session before. What goes there once more.
    pub fn again(&mut self, now: u64, from: Address, message: &[u8], device: Option<DeviceId>) -> Vec<Vec<u8>> {
        let asked = sha256(message);
        let own = is(message, MessageKind::KeyNotInGroup);
        let of = |a: &Answer| answers(message, &a.message);
        let same = self.answers.iter().any(|a| of(a) && a.to == asked);
        let its =
            |a: &Answer| of(a) && if same { a.to == asked } else { own || device.is_some() && a.device == device };
        let mut go = Vec::new();
        for a in self.answers.iter_mut().filter(|a| its(a)) {
            let on_its_way = a.sent.0 == from && now < a.sent.1.saturating_add(PAUSE_MS);
            if !on_its_way && a.times < TIMES {
                (a.sent, a.times) = ((from, now), a.times.saturating_add(1));
                go.push(a.message.clone());
            }
        }
        go
    }
}

impl Node<'_> {
    /// Has the bus say whose the message is that it just answered. It answers none
    /// twice, and names the device as it discards it.
    pub(super) fn name_notice(&mut self, now: u64) -> Result<(), Error> {
        let Some((from, message)) = self.notice.unnamed() else { return Ok(()) };
        let length = u64::try_from(message.len()).unwrap_or(u64::MAX);
        match self.core.receive(now, &from, length, 0, &message) {
            Err(Status::Discarded) => {
                let last = self.core.last_error().filter(|l| l.rule == Rule::Once);
                self.notice.names(last.and_then(|l| DeviceId::from_reference(l.device.as_bytes())));
                Ok(())
            }
            r => r.map_err(|s| Error::bus("take a message", s, self.core.last_error())),
        }
    }

    /// Sends the answers of the notice once more, when the bus discarded `message` for
    /// the reason that it has answered it.
    pub(super) fn notice_again(&mut self, now: u64, from: Address, message: &[u8]) {
        let Some(l) = self.core.last_error().filter(|l| l.rule == Rule::Once) else { return };
        let device = DeviceId::from_reference(l.device.as_bytes());
        let straight = self.straight();
        for answer in self.notice.again(now, from, message, device) {
            self.go(&straight, To::Reply(from), &answer);
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    const D: Option<DeviceId> = Some(DeviceId([1; 32]));

    fn message(kind: MessageKind, n: u8) -> Vec<u8> {
        vec![1, 0, kind.value(), n, 0, 0, 0]
    }

    fn at(n: u8) -> Address {
        Address::new(&[n]).unwrap()
    }

    /// The bus answers `asks` with `message` and says whose it was.
    fn answered(n: &mut Notice, from: u8, asks: &[u8], message: &[u8], device: Option<DeviceId>) {
        n.takes(0, at(from), asks);
        n.keep(at(from), message);
        assert_eq!(n.unnamed(), Some((at(from), asks.to_vec())));
        n.names(device);
        assert_eq!(n.unnamed(), None);
    }

    /// An answer goes again at once over another connection, and later over the same
    /// one; so many times and no more, for anybody may ask.
    #[test]
    fn an_answer_goes_again_but_not_for_ever() {
        let mut n = Notice::default();
        let session = message(MessageKind::AnnouncementWithLine, 1);
        let no = message(MessageKind::KeyNotInGroup, 0);
        answered(&mut n, 1, &session, &no, D);
        let none = Vec::<Vec<u8>>::new();
        assert_eq!(n.again(PAUSE_MS - 1, at(1), &session, D), none, "it is on its way");
        assert_eq!(n.again(1, at(2), &session, D), core::slice::from_ref(&no));
        assert_eq!(n.again(1, at(1), &message(MessageKind::KeyNotInGroup, 1), D), none);
        let more = (1..100).filter(|k| !n.again(k * PAUSE_MS + 1, at(2), &session, D).is_empty()).count();
        assert_eq!(more, usize::try_from(TIMES).unwrap() - 1);
        // What answers another message is no part of it.
        n.keep(at(3), &no);
        n.keep(at(1), &message(MessageKind::Packet, 0));
        assert_eq!(n.answers.len(), 1);
    }

    /// The first message of a session was damaged, or somebody else made it: the next
    /// one gets the answer by its device, and no other device does.
    #[test]
    fn an_answer_is_found_by_its_device() {
        let mut n = Notice::default();
        let (damaged, whole) =
            (message(MessageKind::AnnouncementWithLine, 1), message(MessageKind::AddressedSessionAnnouncement, 2));
        let (no, made_up) = (message(MessageKind::KeyNotInGroup, 0), message(MessageKind::KeyNotInGroup, 1));
        answered(&mut n, 1, &damaged, &no, D);
        answered(&mut n, 1, &message(MessageKind::SessionAnnouncement, 9), &made_up, D);
        assert_eq!(n.again(1, at(2), &whole, Some(DeviceId([2; 32]))), Vec::<Vec<u8>>::new());
        assert_eq!(n.again(1, at(2), &whole, None), Vec::<Vec<u8>>::new());
        // Whichever is of its session, it takes that one.
        assert_eq!(n.again(1, at(2), &whole, D), [no.clone(), made_up]);
        // The same answer to another message is the same one.
        answered(&mut n, 1, &whole, &no, D);
        assert_eq!(n.answers.len(), 2);

        // The device itself has one session, and says its state once.
        let mut n = Notice::default();
        let state = message(MessageKind::AnnouncementWithState, 0);
        n.takes(0, at(1), &no);
        n.keep(at(1), &state);
        assert_eq!(n.unnamed(), None);
        assert_eq!(n.again(1, at(2), &message(MessageKind::KeyNotInGroup, 7), None), core::slice::from_ref(&state));
        // Before it signed that, somebody else announced a session.
        let mut n = Notice::default();
        n.takes(0, at(1), &no);
        n.takes(0, at(2), &whole);
        n.keep(at(1), &state);
        assert_eq!(n.again(1, at(2), &no, None), [state]);
    }

    /// However many devices were removed, only so much is kept.
    #[test]
    fn the_answers_have_little_room() {
        let mut n = Notice::default();
        let shown = |k: u8| message(MessageKind::AnnouncementWithState, k);
        let long = |k: u8, length: usize| [message(MessageKind::HostLine, k), vec![0; length]].concat();
        for k in 0..100 {
            n.takes(0, at(k), &shown(k));
            n.keep(at(k), &long(k, MAX_BYTES / if k < 50 { 4 } else { 100 }));
            let most = if k < 50 { 3 } else { MAX_ANSWERS };
            assert!((usize::from(k).min(2)..=most).contains(&n.answers.len()));
        }
        assert!(n.again(1, at(0), &shown(1), None).is_empty());
        assert_eq!(n.again(1, at(0), &shown(99), None).len(), 1);
    }
}
