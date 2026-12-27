// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A web server's certificate chain compressed with Brotli (RFC 8879), which a
//! browser offers to take. A chain of 64 KiB is the largest that rustls takes
//! (docs/cryptography.md), and what unpacks it has a limit on its memory: the
//! server that sends it is not known yet.

use alloc::vec;
use alloc::vec::Vec;

use brotli_decompressor::{
    Allocator, BrotliDecompressStream, BrotliResult, BrotliState, SliceWrapper, SliceWrapperMut,
};
use rustls::CertificateCompressionAlgorithm;
use rustls::compress::{CertDecompressor, DecompressionFailed};

/// The most memory that each of the decoder's three allocators gives out: the
/// window of a chain and its code tables take under half of it.
const MOST: usize = 1 << 20;

#[derive(Debug)]
pub(super) struct Brotli;

impl CertDecompressor for Brotli {
    fn decompress(&self, input: &[u8], output: &mut [u8]) -> Result<(), DecompressionFailed> {
        unpack_chain(input, output)
    }

    fn algorithm(&self) -> CertificateCompressionAlgorithm {
        CertificateCompressionAlgorithm::Brotli
    }
}

/// Unpacks a chain that a server announced as long as `output`.
pub(crate) fn unpack_chain(input: &[u8], output: &mut [u8]) -> Result<(), DecompressionFailed> {
    unpack(input, output, MOST)
}

/// Unpacks `input`, which must fill `output` and end there.
pub(super) fn unpack(input: &[u8], output: &mut [u8], most: usize) -> Result<(), DecompressionFailed> {
    let mut state = BrotliState::new_strict(Limited(most), Limited(most), Limited(most));
    let (mut left, mut read, mut room, mut written, mut total) = (input.len(), 0, output.len(), 0, 0);
    let result =
        BrotliDecompressStream(&mut left, &mut read, input, &mut room, &mut written, output, &mut total, &mut state);
    match result {
        BrotliResult::ResultSuccess if left == 0 && room == 0 => Ok(()),
        _ => Err(DecompressionFailed),
    }
}

/// An allocator that has so many bytes left, and gives nothing when they do
/// not suffice: the decoder takes that for a failure.
struct Limited(usize);

#[derive(Default)]
struct Memory<T>(Vec<T>);

impl<T> SliceWrapper<T> for Memory<T> {
    fn slice(&self) -> &[T] {
        &self.0
    }
}

impl<T> SliceWrapperMut<T> for Memory<T> {
    fn slice_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

impl<T: Clone + Default> Allocator<T> for Limited {
    type AllocatedMemory = Memory<T>;

    fn alloc_cell(&mut self, len: usize) -> Memory<T> {
        match len.checked_mul(size_of::<T>()).and_then(|bytes| self.0.checked_sub(bytes)) {
            Some(rest) => {
                self.0 = rest;
                Memory(vec![T::default(); len])
            }
            None => Memory(Vec::new()),
        }
    }

    fn free_cell(&mut self, memory: Memory<T>) {
        self.0 = self.0.saturating_add(memory.0.len().saturating_mul(size_of::<T>()));
    }
}
