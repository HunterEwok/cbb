// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How long a device waits and how much it takes in the exchange with the
//! others (docs/bus-exchange.md, "Times and limits"). The devices of a group have to
//! agree on them, so they are here and nowhere else, and no device sets its
//! own. What a mailbox takes its server says ([`crate::mailbox::tiers::Tier`]).

use cpb::codec::MAX_PAYLOAD_LENGTH;
use cpb_application_protocols::REQUEST_HEADER_LENGTH;

/// A thing that was not answered for this long goes to the mailbox of the
/// device, or is given up where it has none.
pub const ANSWER_MS: u64 = 2_000;
/// A long thing takes this much longer for each 64 KiB.
pub const LONG_MS: u64 = 1_000;
/// The bytes of such a step.
pub const LONG_STEP: usize = 64 << 10;
/// A thing that did not go out yet, because the bus has no room for it, the
/// group is changing or the device has not said what it takes, waits this long.
/// Nothing waits for a device to come, but for one that is woken: [`WAKE_MS`].
pub const TAKES_MS: u64 = 10_000;

/// What is for one phone alone waits this long for it to come after it was woken, and
/// goes once then ([`crate::bus::waking`]).
pub const WAKE_MS: u64 = 300_000;
/// A host that a silent push did not bring in this time gets a loud one.
pub const LOUD_MS: u64 = 30_000;
/// A person counts as acting at a device for this long after they did something there.
pub const ACTS_MS: u64 = 60_000;
/// A phone asks the push service for a new address after this long: 30 days.
pub const ADDRESS_MS: u64 = 2_592_000_000;
/// After a failure it asks again after this long, then after twice the time, up to
/// [`ADDRESS_MOST_MS`].
pub const ADDRESS_AGAIN_MS: u64 = 60_000;
/// The longest such wait: an hour.
pub const ADDRESS_MOST_MS: u64 = 3_600_000;

/// What a device says of itself is asked again after this long when no answer
/// came, then after twice the time, up to [`STATE_MOST_MS`].
pub const STATE_AGAIN_MS: u64 = 3_000;
/// The longest such wait.
pub const STATE_MOST_MS: u64 = 60_000;
/// The same after so many tries without an answer: a message lost on the way has come
/// by then. One of the two missed too many changes of the owner key, or was removed.
/// Whatever changes between them, or a word of the other one, begins from the start.
pub const SILENT_TRIES: u32 = 15;
pub const SILENT_MOST_MS: u64 = 3_600_000;

/// The clock of another device is read again after this long.
pub const CLOCK_EVERY_MS: u64 = 3_600_000;
/// An answer about a clock that took longer than this says too little.
pub const CLOCK_WAY_MS: u64 = 4_000;
/// What came before the clock of its sender is known waits this long for it.
pub const CLOCK_WAIT_MS: u64 = 10_000;
/// How many such things of one device wait.
pub const CLOCK_WAITING: usize = 8;
/// How much two clocks drift apart, in millionths.
pub const DRIFT_PPM: u64 = 100;

/// A command is carried out only when it is at most this old.
pub const COMMAND_MS: u64 = 10_000;
/// How long a device waits for the outcome of its command.
pub const OUTCOME_MS: u64 = 30_000;
/// The commands of others a device carries out at once.
pub const COMMANDS: usize = 8;
/// How long a device that leaves its group waits for the others to know it.
pub const LEAVE_MS: u64 = 3_000;

/// The order stamp of a copy that is so far ahead of this device's clock is
/// none.
pub const AHEAD_MS: u64 = 120_000;
/// How many hidden texts a device knows again when they are copied once more.
pub const HIDDEN_KNOWN: usize = 64;

/// The longest message, in packets of the bus.
pub const MESSAGE: u32 = 128;
/// The longest text, formatting or list inside a message, in bytes. What is
/// longer the receiver asks for.
pub const INSIDE: usize = 120 << 10;
/// The longest state of a device, in packets.
pub const STATE: u32 = 8;
/// The longest content, in packets: the largest file, which is 1 GiB.
pub const CONTENT: u32 = 1 << 20;
/// The packets of a content that are on their way at once, at most. No more than
/// came in the last [`PACE_MS`], and never fewer than the second number: what else
/// goes to the device waits behind them, on a slow line as well.
pub const WINDOW: u32 = 512;
/// See [`WINDOW`].
pub const WINDOW_LEAST: u32 = 32;
/// See [`WINDOW`].
pub const PACE_MS: u64 = 2_000;
/// A device says how far a content came after so many packets, or with the next one
/// after this long.
pub const TOOK: u32 = 64;
/// The same at its start, while few are on their way.
pub const TOOK_FIRST: u32 = WINDOW_LEAST / 2;
/// See [`TOOK`].
pub const TOOK_MS: u64 = 500;
/// While it is not known yet which of two connections to a device stays, no content
/// goes there: it would go over both. So long it is until the next look.
pub const SETTLES_MS: u64 = 100;
/// A content, or the rest of one, up to this long comes in the answer and needs
/// no transfer of its own.
pub const SHORT: usize = 7 << 10;
/// The contents of one fetch that come at once, and those that a device gives at
/// once.
pub const COMING: usize = 8;
/// See [`COMING`].
pub const GIVING: usize = 24;
/// What was lost of a content is named again after this long.
pub const LOST_MS: u64 = 1_000;
/// A content of which nothing comes for this long is asked for again.
pub const QUIET_MS: u64 = 5_000;
/// And after so many times no more: a device that is there and silent is waited
/// for as long as one whose way is gone. A network that is cut looks like that
/// until the connection ends, which takes 15 seconds.
pub const QUIET_TIMES: u32 = 6;
/// How long a device whose way is gone is waited for in the middle of a
/// content, and one that takes nothing more of it.
pub const CONTENT_AWAY_MS: u64 = 30_000;
/// A transfer whose packets do not come for this long is lost, once such ones
/// take half of the places.
pub const UNFINISHED_MS: u64 = 120_000;
/// An offer of files ends when the other device asked for nothing of it for
/// this long.
pub const OFFER_MS: u64 = 60_000;
/// The files and folders of one offer at most.
pub const FILES: usize = 10_000;
/// The longest list of them, in bytes.
pub const LIST: usize = 2 << 20;

/// A device whose mailbox was open and is open again takes what is there first,
/// and waits this long for it at most before it hears the others.
pub const MAILBOX_FIRST_MS: u64 = 2_000;
/// A device that is only reached over a server is looked for again after this
/// long.
pub const RELAY_LOOK_MS: u64 = 120_000;
/// Once the person turned the way over the internet off, this device says so to those
/// that only a server reaches, for so long. After that nothing of it goes there.
pub const LAST_WORDS_MS: u64 = 2_000;
/// The devices without a session whose own word on their mailbox is held, at
/// most.
pub const MAX_SAID: usize = 8;
/// How often such a device gets the announcement of this one again. It looks for
/// this device every [`RELAY_LOOK_MS`], and two that do not know each other must
/// not answer without end.
pub const SAID_AGAIN_MS: u64 = 60_000;

/// The shares of one message that is longer than a unit of a server, at most.
pub const SHARES: usize = 132;
/// Such messages whose shares did not all come yet, at most.
pub const HALVES: usize = 8;
/// One of them is given up when none of its shares came for this long.
pub const HALF_MS: u64 = 30_000;

/// When the bus does not take a request now, it is asked again after this long,
/// then after twice the time, up to [`ROOM_MOST_MS`]: it has no room, or the
/// device is in an earlier group state, where it may stay.
const ROOM_MS: u64 = 250;
/// See [`ROOM_MS`].
const ROOM_MOST_MS: u64 = 8_000;

/// How long to wait for room after a wait of `last`, 0 for none.
pub fn room_again(last: u64) -> u64 {
    last.saturating_mul(2).clamp(ROOM_MS, ROOM_MOST_MS)
}

/// The most bytes of a request that a mailbox of so many packets takes: about
/// the longest text.
pub fn room(packets: u64) -> usize {
    bytes_of(u32::try_from(packets).unwrap_or(u32::MAX)).saturating_sub(REQUEST_HEADER_LENGTH)
}

/// The bytes of a message of so many packets.
pub const fn bytes_of(packets: u32) -> usize {
    (packets as usize).saturating_mul(MAX_PAYLOAD_LENGTH)
}
