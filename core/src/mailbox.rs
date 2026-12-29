// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The format between a device and the server with mailboxes
//! (docs/mailbox.md), without I/O. The server (`mailbox/`) and the device's
//! side share it: a server's address and link ([`address`]), the
//! names and tokens that follow from an owner's secret ([`names`]), what a
//! mailbox holds ([`tiers`]), the codes of the errors ([`code`]) and the frames
//! of a live answer ([`frames`]), and the bytes that hide a length ([`pad`]).
//!
//! The rest is the device's side alone: the requests ([`ask`]), how many units
//! it puts ([`unit`]) and what comes back ([`answer`]). A program that has sockets
//! speaks HTTP/2 ([`crate::http2`]); one whose system speaks HTTP itself, as on a
//! watch, takes the parts of a request. Neither sends anything before the
//! server's key or certificate is checked.
//!
//! What a mailbox carries is sealed, and nothing here opens it.

pub mod address;
pub mod answer;
pub mod ask;
pub mod code;
pub mod frames;
pub mod names;
pub mod pad;
pub mod tiers;
pub mod unit;
