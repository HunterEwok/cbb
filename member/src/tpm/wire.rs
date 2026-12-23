// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The TPM's encoding: big-endian numbers, and buffers behind their length
//! (TPM 2.0 Library, Part 2, TPM2B).

use zeroize::Zeroizing;

/// The longest command that is written here.
const ROOM: usize = 2048;

/// What is written for the chip. It is wiped when it goes, and never moves
/// while it grows, so that no copy of a secret stays behind.
pub struct Writer(Zeroizing<Vec<u8>>);

impl Default for Writer {
    fn default() -> Writer {
        Writer(Zeroizing::new(Vec::with_capacity(ROOM)))
    }
}

impl Writer {
    pub fn raw(mut self, b: &[u8]) -> Writer {
        assert!(self.0.len() + b.len() <= ROOM, "a command for the TPM that is too long");
        self.0.extend_from_slice(b);
        self
    }

    pub fn u8(self, n: u8) -> Writer {
        self.raw(&[n])
    }

    pub fn u16(self, n: u16) -> Writer {
        self.raw(&n.to_be_bytes())
    }

    pub fn u32(self, n: u32) -> Writer {
        self.raw(&n.to_be_bytes())
    }

    /// A buffer: its length, then its bytes.
    pub fn sized(self, b: &[u8]) -> Writer {
        // raw refuses what is longer than ROOM.
        self.u16(b.len().min(ROOM) as u16).raw(b)
    }

    pub fn len(&self) -> u32 {
        self.0.len() as u32
    }

    pub fn done(self) -> Zeroizing<Vec<u8>> {
        self.0
    }
}

/// Reads what the chip answered; None past its end.
pub struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn raw(&mut self, n: usize) -> Option<&'a [u8]> {
        let (b, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(b)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.raw(N)?.try_into().ok()
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.array().map(u8::from_be_bytes)
    }

    pub fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_be_bytes)
    }

    pub fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_be_bytes)
    }

    pub fn sized(&mut self) -> Option<&'a [u8]> {
        let n = self.u16()?;
        self.raw(n.into())
    }

    /// Whether everything was read.
    pub fn end(&self) -> Option<()> {
        self.0.is_empty().then_some(())
    }
}
