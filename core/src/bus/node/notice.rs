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
use crate::bus::memory::value;
use crate::bus::transport::{Address, To, announces};
use crate::bytes::sha256;

/// The answers kept, those of one device among them, and their length together. A
/// device has two in a session, and one that begins session after session pushes out
/// its own first ones, not those of the others.
const MAX_ANSWERS: usize = 64;
const MAX_OF_ONE: usize = 4;
const MAX_BYTES: usize = 2 << 20;
/// How often each goes again in `EACH_MS`: anybody may repeat what it answers. It goes
/// for as long as it is kept, since a bad connection may last for hours.
const TIMES: u32 = 16;
const EACH_MS: u64 = 60_000;
/// Over the connection it went to last an answer goes again only after this long: it
/// may be on its way.
const PAUSE_MS: u64 = 2_000;

/// The questions at most that wait for an answer. The bus gives one before it takes the
/// next, but gives none before this device has announced its own session, and may take
/// the announcements of other devices of the group meanwhile.
const MAX_ASKED: usize = 64;
const MAX_ASKED_BYTES: usize = 512 << 10;

/// A message that the bus took and may answer.
struct Asked {
    from: Address,
    at: u64,
    message: Vec<u8>,
}

/// An answer to a message that the bus takes once.
struct Answer {
    /// The hash of that message.
    to: [u8; 32],
    /// The message, until the bus said whose it is.
    asked: Option<Asked>,
    device: Option<DeviceId>,
    message: Vec<u8>,
    sent: (Address, u64),
    /// How often it went again since that moment.
    times: (u64, u32),
}

/// The answers of one session of this device.
#[derive(Default)]
pub(super) struct Notice {
    /// The session, by the number the bus gives it.
    session: u32,
    asked: VecDeque<Asked>,
    answers: VecDeque<Answer>,
}

/// Forgets the first ones until there are `most` at most, of `length` together.
fn forget<T>(all: &mut VecDeque<T>, most: usize, length: usize, bytes: impl Fn(&T) -> usize) {
    while all.len() > most || all.iter().map(&bytes).sum::<usize>() > length {
        all.pop_front();
    }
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
    /// This device is in this `session`. What the bus said in another one says nothing in
    /// it, but the bus takes messages in it before it is announced.
    pub fn within(&mut self, session: u32) {
        if self.session != session {
            *self = Notice { session, ..Notice::default() };
        }
    }

    /// The bus took `message` from `from`.
    pub fn took(&mut self, now: u64, from: Address, message: &[u8]) {
        let told = |m: &[u8]| is(m, MessageKind::KeyNotInGroup);
        if told(message) || of_session(message) || is(message, MessageKind::AnnouncementWithState) {
            // The one who told this device something also announces itself.
            self.asked.retain(|a| a.from != from || told(&a.message) != told(message));
            self.asked.push_back(Asked { from, at: now, message: message.to_vec() });
            forget(&mut self.asked, MAX_ASKED, MAX_ASKED_BYTES, |a| a.message.len());
        }
    }

    /// The bus answers the message that came from `to`.
    pub fn keep(&mut self, to: Address, message: &[u8]) {
        let of = |a: &Asked| a.from == to && answers(&a.message, message);
        let Some(asked) = self.asked.iter().position(of).and_then(|n| self.asked.remove(n)) else { return };
        let (hash, sent) = (sha256(&asked.message), (to, asked.at));
        // What the device itself was asked is of its own session.
        let asked = Some(asked).filter(|a| !is(&a.message, MessageKind::KeyNotInGroup));
        self.answers.retain(|o| o.to != hash && (asked.is_some() || o.message != message));
        let times = (sent.1, 0);
        self.answers.push_back(Answer { to: hash, asked, device: None, message: message.to_vec(), sent, times });
        forget(&mut self.answers, MAX_ANSWERS, MAX_BYTES, |a| a.message.len());
    }

    /// Once this device has announced its session, the bus answers at once, except where
    /// it waits for the signature under that announcement.
    pub fn announced(&mut self) {
        self.asked.retain(|a| is(&a.message, MessageKind::KeyNotInGroup));
    }

    /// The next answered message that the bus did not say yet whose it is; `whose` says it.
    /// False when there is none.
    fn name(&mut self, whose: impl FnOnce(&Asked) -> Result<Option<DeviceId>, Error>) -> Result<bool, Error> {
        let waits = |(n, a): (usize, &mut Answer)| a.asked.take().map(|asked| (n, asked));
        let Some((n, asked)) = self.answers.iter_mut().enumerate().find_map(waits) else { return Ok(false) };
        let Some(device) = whose(&asked)? else { return Ok(true) };
        let Some(mut a) = self.answers.remove(n) else { return Ok(true) };
        a.device = Some(device);
        // The answer to one session is the same whatever asked for it. A host says the
        // same line to other devices too, and they need theirs.
        self.answers.retain(|o| o.device != a.device || o.message != a.message);
        if self.answers.iter().filter(|o| o.device == a.device).count() >= MAX_OF_ONE
            && let Some(first) = self.answers.iter().position(|o| o.device == a.device)
        {
            self.answers.remove(first);
        }
        self.answers.push_back(a);
        Ok(true)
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
            if now >= a.times.0.saturating_add(EACH_MS) {
                a.times = (now, 0);
            }
            if !on_its_way && a.times.1 < TIMES {
                (a.sent, a.times.1) = ((from, now), a.times.1.saturating_add(1));
                go.push(a.message.clone());
            }
        }
        go
    }
}

impl Node<'_> {
    /// Has the bus say whose a message is that it answered: it answers none twice, and
    /// names the device as it discards it. False when there is none to name.
    pub(super) fn name_notice(&mut self, now: u64) -> Result<bool, Error> {
        let core = &mut self.core;
        self.notice.name(|asked| {
            let length = u64::try_from(asked.message.len()).unwrap_or(u64::MAX);
            match core.receive(now, &asked.from, length, 0, &asked.message) {
                Err(Status::Discarded) => {
                    Ok(core.last_error().and_then(|l| DeviceId::from_reference(l.device.as_bytes())))
                }
                r => r.map(|()| None).map_err(|s| Error::bus("take a message", s, core.last_error())),
            }
        })
    }

    /// Sends the answers of the notice once more, when the bus discarded `message` for
    /// the reason that it has answered it.
    pub(super) fn notice_again(&mut self, now: u64, from: Address, message: &[u8]) {
        let Some(l) = self.core.last_error().filter(|l| l.rule == Rule::Once) else { return };
        let device = DeviceId::from_reference(l.device.as_bytes());
        let straight = self.straight();
        self.notice.within(value(self.core.state().boot_count));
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
        n.took(0, at(from), asks);
        n.keep(at(from), message);
        let whose = |a: &Asked| {
            assert_eq!((a.from, a.message.as_slice()), (at(from), asks));
            Ok(device)
        };
        assert!(n.name(whose).unwrap());
        assert!(!n.name(|_| panic!("it is named")).unwrap());
    }

    /// An answer goes again at once over another connection, and later over the same
    /// one: so many times in a minute, for anybody may ask, and for as long as anybody
    /// does.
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
        let mut goes = |from: u64, every: u64, asks: u64| {
            (0..asks).filter(|k| !n.again(from + k * every, at((k % 2) as u8), &session, D).is_empty()).count()
        };
        assert_eq!(goes(EACH_MS, 100, EACH_MS / 100), usize::try_from(TIMES).unwrap());
        // A day of a bad connection, over which one ask in some minutes comes through.
        let (day, every) = (24 * 60 * EACH_MS, 3 * EACH_MS);
        assert_eq!(goes(2 * EACH_MS, every, day / every), usize::try_from(day / every).unwrap());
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
        n.took(0, at(1), &no);
        // Before it signed that, others announced a session, the one who told it too.
        n.took(0, at(1), &whole);
        n.took(0, at(2), &whole);
        n.announced();
        n.keep(at(1), &state);
        assert!(!n.name(|_| panic!("it is its own")).unwrap());
        assert_eq!(n.again(1, at(2), &message(MessageKind::KeyNotInGroup, 7), None), [state]);
    }

    /// The bus takes the question of a device and answers it later, when this one has
    /// announced its own session. The others announce theirs meanwhile.
    #[test]
    fn a_question_waits_for_its_answer_in_one_session() {
        let mut n = Notice::default();
        let (asks, no) = (message(MessageKind::AnnouncementWithLine, 1), message(MessageKind::KeyNotInGroup, 0));
        n.within(7);
        n.took(0, at(1), &asks);
        (2..20).for_each(|k| n.took(0, at(k), &message(MessageKind::AnnouncementWithLine, k)));
        n.within(7);
        n.keep(at(1), &no);
        assert!(n.name(|a| Ok(D.filter(|_| a.message == asks))).unwrap());
        assert_eq!(n.again(1, at(2), &message(MessageKind::SessionAnnouncement, 3), D), core::slice::from_ref(&no));
        // What nobody answered at once is not answered any more.
        n.announced();
        n.keep(at(2), &no);
        assert!(n.asked.is_empty() && n.answers.len() == 1);
        // In the next session the bus answers anew.
        n.within(8);
        assert!(n.again(PAUSE_MS, at(2), &asks, D).is_empty());
        for k in 0..100 {
            n.took(0, at(k), &[message(MessageKind::AnnouncementWithLine, k), vec![0; MAX_ASKED_BYTES / 10]].concat());
            assert!(n.asked.len() < 10);
        }
    }

    /// The host says the same line to every device that it removed, and each of them
    /// can have it again. One that begins session after session costs no other its own.
    #[test]
    fn each_device_keeps_its_answers() {
        let mut n = Notice::default();
        let line = message(MessageKind::HostLine, 0);
        let (shown, id) = (|k: u8| message(MessageKind::AnnouncementWithState, k), |k: u8| Some(DeviceId([k; 32])));
        (1..=20).for_each(|k| answered(&mut n, k, &shown(k), &line, id(k)));
        for k in 1..=20 {
            assert_eq!(n.again(1, at(90), &shown(k), id(k)), core::slice::from_ref(&line), "device {k}");
        }
        for k in 21..=200 {
            let no = message(MessageKind::KeyNotInGroup, k);
            answered(&mut n, 1, &message(MessageKind::AnnouncementWithLine, k), &no, id(1));
        }
        assert_eq!(n.answers.iter().filter(|a| a.device == id(1)).count(), MAX_OF_ONE);
        assert!((2..=20).all(|k| n.answers.iter().any(|a| a.device == id(k))));
    }

    /// However many devices were removed, only so much is kept.
    #[test]
    fn the_answers_have_little_room() {
        let mut n = Notice::default();
        let shown = |k: u8| message(MessageKind::AnnouncementWithState, k);
        let long = |k: u8, length: usize| [message(MessageKind::HostLine, k), vec![0; length]].concat();
        for k in 0..100 {
            n.took(0, at(k), &shown(k));
            n.keep(at(k), &long(k, MAX_BYTES / if k < 50 { 4 } else { 100 }));
            let most = if k < 50 { 3 } else { MAX_ANSWERS };
            assert!((usize::from(k).min(2)..=most).contains(&n.answers.len()));
        }
        assert!(n.again(1, at(0), &shown(1), None).is_empty());
        assert_eq!(n.again(1, at(0), &shown(99), None).len(), 1);
    }
}
