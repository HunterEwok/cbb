// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The three messages by which a removed device learns of its removal (format 7.6 of
//! the bus). The bus says each of them once in a session and leaves it to the
//! transport to have it arrive (goals, "Outside the Bus"). The connection may end
//! with one of them, so each is kept with the message it answers, and goes again when
//! that one comes again.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use cpb::codec::MessageKind;
use cpb::device::names::Rule;

use super::{Node, is};
use crate::bus::DeviceId;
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
    /// Its device, once the bus said so: a device has two messages that announce one
    /// session.
    device: Option<DeviceId>,
    message: Vec<u8>,
    sent: (Address, u64),
    times: u32,
}

/// The answers of this session.
#[derive(Default)]
pub(super) struct Notice {
    /// The last message that may get one: where it came from and when, and its hash.
    asked: Option<((Address, u64), [u8; 32])>,
    answers: VecDeque<Answer>,
}

/// Whether `message` may be the answer to one that `asks`.
fn answers(asks: &[u8], message: &[u8]) -> bool {
    is(message, MessageKind::KeyNotInGroup) && announces(asks)
        || is(message, MessageKind::AnnouncementWithState) && is(asks, MessageKind::KeyNotInGroup)
        || is(message, MessageKind::HostLine) && is(asks, MessageKind::AnnouncementWithState)
}

impl Notice {
    /// The bus takes `message` from `from`.
    pub fn takes(&mut self, now: u64, from: Address, message: &[u8]) {
        let asks = announces(message)
            || is(message, MessageKind::KeyNotInGroup)
            || is(message, MessageKind::AnnouncementWithState);
        if asks {
            self.asked = Some(((from, now), sha256(message)));
        }
    }

    /// The bus answers the message that came from `to`.
    pub fn keep(&mut self, to: Address, message: &[u8]) {
        let of_notice = is(message, MessageKind::KeyNotInGroup)
            || is(message, MessageKind::AnnouncementWithState)
            || is(message, MessageKind::HostLine);
        let Some((sent, asked)) = self.asked.filter(|((from, _), _)| of_notice && *from == to) else { return };
        self.answers.retain(|a| a.to != asked);
        self.answers.push_back(Answer { to: asked, device: None, message: message.to_vec(), sent, times: 0 });
        let bytes = |all: &VecDeque<Answer>| all.iter().map(|a| a.message.len()).sum::<usize>();
        while self.answers.len() > MAX_ANSWERS || bytes(&self.answers) > MAX_BYTES {
            self.answers.pop_front();
        }
    }

    /// The bus discarded `message`, which came from `from`, since it answered it, or
    /// another one of the same session of `device`. What goes there once more.
    pub fn again(&mut self, now: u64, from: Address, message: &[u8], device: Option<DeviceId>) -> Option<Vec<u8>> {
        let asked = sha256(message);
        let of = |a: &Answer| answers(message, &a.message);
        let same = self.answers.iter().rposition(|a| of(a) && a.to == asked);
        let its = || self.answers.iter().rposition(|a| of(a) && device.is_some() && a.device == device);
        let at = same.or_else(its)?;
        let a = self.answers.get_mut(at)?;
        a.device = device;
        let on_its_way = a.sent.0 == from && now < a.sent.1.saturating_add(PAUSE_MS);
        if on_its_way || a.times >= TIMES {
            return None;
        }
        (a.sent, a.times) = ((from, now), a.times.saturating_add(1));
        Some(a.message.clone())
    }
}

impl Node<'_> {
    /// Sends the answer of the notice once more, when the bus discarded `message` for
    /// the reason that it has answered it.
    pub(super) fn notice_again(&mut self, now: u64, from: Address, message: &[u8]) {
        let Some(l) = self.core.last_error().filter(|l| l.rule == Rule::Once) else { return };
        let device = DeviceId::from_reference(l.device.as_bytes());
        if let Some(answer) = self.notice.again(now, from, message, device) {
            let straight = self.straight();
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

    /// An answer goes again at once over another connection, and later over the same
    /// one; so many times and no more, for anybody may ask.
    #[test]
    fn an_answer_goes_again_but_not_for_ever() {
        let mut n = Notice::default();
        let (session, other) =
            (message(MessageKind::AnnouncementWithLine, 1), message(MessageKind::AnnouncementWithLine, 2));
        let no = message(MessageKind::KeyNotInGroup, 0);
        n.takes(0, at(1), &session);
        n.keep(at(1), &no);
        assert_eq!(n.again(PAUSE_MS - 1, at(1), &session, D), None, "it is on its way");
        assert_eq!(n.again(1, at(2), &session, D), Some(no.clone()));
        assert_eq!(n.again(1, at(1), &message(MessageKind::KeyNotInGroup, 1), D), None);
        // The other message of the session gets the same.
        assert_eq!(n.again(PAUSE_MS + 1, at(2), &other, D), Some(no.clone()));
        assert_eq!(n.again(PAUSE_MS + 1, at(2), &other, Some(DeviceId([2; 32]))), None);
        let more = (2..100).filter(|k| n.again(k * PAUSE_MS + 1, at(2), &session, D).is_some()).count();
        assert_eq!(more, usize::try_from(TIMES).unwrap() - 2);
        // What answers another message is no part of it.
        n.keep(at(3), &no);
        n.keep(at(1), &message(MessageKind::Packet, 0));
        assert_eq!(n.answers.len(), 1);
    }

    /// However many devices were removed, only so much is kept.
    #[test]
    fn the_answers_have_little_room() {
        let mut n = Notice::default();
        let shown = |k: u8| message(MessageKind::AnnouncementWithState, k);
        let long = [message(MessageKind::HostLine, 0), vec![0; MAX_BYTES / 4]].concat();
        for k in 0..100 {
            n.takes(0, at(k), &shown(k));
            n.keep(at(k), if k < 50 { &long } else { &long[..MAX_BYTES / 100] });
            assert!(n.answers.len() <= if k < 50 { 3 } else { MAX_ANSWERS });
        }
        assert_eq!(n.again(1, at(0), &shown(1), None), None);
        assert!(n.again(1, at(0), &shown(99), None).is_some());
    }
}
