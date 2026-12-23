// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The format between a device and the server with mailboxes
//! (docs/mailbox.md), without I/O. The server (`mailbox/`) and the device's
//! side share it: a server's address and a hub's link ([`address`]), the
//! names and tokens that follow from an owner's secret ([`names`]), what a
//! mailbox holds ([`tiers`]), the codes of the errors ([`code`]) and the
//! frames of a live connection ([`frames`]).
//!
//! The rest is the device's side alone: the requests ([`ask`], and for the
//! copy of a group [`place`]) and what comes back ([`answer`]). A program that has sockets writes a request as
//! HTTP/1.1; one whose system speaks HTTP itself, as on a watch, takes its
//! parts. Neither sends anything before the server's key or certificate is
//! checked.
//!
//! What a mailbox carries is sealed, and nothing here opens it.

pub mod address;
pub mod answer;
pub mod ask;
pub mod code;
pub mod frames;
pub mod names;
pub mod place;
pub mod tiers;
