// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The readers of network input, for the cargo fuzz targets in fuzz/ (the
//! feature `fuzzing`): each reads one body and checks what holds of every
//! body it takes.

use alloc::vec::Vec;

/// The CBOR reader: bytes it takes are the one encoding of their value.
pub fn cbor(data: &[u8]) {
    if let Ok(v) = crate::cbor::decode(data) {
        assert_eq!(v.encode(), data, "took a value that does not write back");
    }
}

/// The files of a release: keys.json, release.json and a channel's file.
pub fn release(data: &[u8]) {
    let _ = crate::release::decode_keys(data);
    let _ = crate::release::decode_release(data);
    let _ = crate::release::decode_channel(data);
}

/// A media copy's manifest.
pub fn wire(data: &[u8]) {
    let _ = crate::media::Manifest::parse(data);
}

/// The core's entry point (docs/core-api.md): any bytes get one answer, a
/// JSON object of this ABI with either `ok` or an `error` whose code is
/// one of the listed ones, and the same request gets the same answer.
pub fn api(data: &[u8]) {
    let answer = crate::api::call(data);
    let v: serde_json::Value = serde_json::from_slice(&answer).expect("the answer is not JSON");
    let o = v.as_object().expect("the answer is not an object");
    assert_eq!(o.get("abi").and_then(serde_json::Value::as_u64), Some(u64::from(crate::api::ABI)), "the answer's abi");
    match (o.get("ok"), o.get("error")) {
        (Some(_), None) => {}
        (None, Some(e)) => {
            let code = e.get("code").and_then(serde_json::Value::as_u64).expect("an error without a code");
            assert!(matches!(code, 1..=4 | 16), "an error with the unknown code {code}");
            assert!(
                e.get("name").and_then(serde_json::Value::as_str).is_some_and(|n| !n.is_empty()),
                "an error without a name"
            );
        }
        _ => panic!("an answer with both ok and error, or neither"),
    }
    assert_eq!(crate::api::call(data), answer, "the same request got another answer");
}

/// VLESS and XHTTP's answers from the forwarder (src/vless.rs), in pieces
/// whose sizes the first byte picks: an HTTP head, a chunked body, the
/// framed download and a stream's. Whatever the pieces, the framed packets
/// read back are those that the framing of the same packets gives in one go.
pub fn vless(data: &[u8]) {
    use crate::vless::{Chunked, Down, frame, parse_head};
    let Some((&step, data)) = data.split_first() else { return };
    let step = usize::from(step).max(1);
    let _ = parse_head(data);
    let mut chunked = Chunked::default();
    let mut body = Vec::new();
    let (mut down, mut whole, mut stream) = (Down::default(), Down::default(), Down::stream());
    let mut got = Vec::new();
    let mut broke = false;
    for piece in data.chunks(step) {
        let _ = chunked.push(piece, &mut body);
        let _ = stream.push(piece);
        match down.push(piece) {
            Ok(p) => got.extend(p),
            Err(_) => {
                broke = true;
                break;
            }
        }
    }
    // The same bytes at once give the same packets, unless the pieces
    // broke the reader first (a packet held past its limit).
    if !broke && let Ok(all) = whole.push(data) {
        assert_eq!(got, all, "the packets depend on how the bytes came");
    }
    // Packets framed and read back are themselves.
    let packets: Vec<&[u8]> = data.chunks(step.saturating_mul(3)).collect();
    let mut wire = alloc::vec![0u8, 0u8];
    for p in &packets {
        wire.extend(frame(p).expect("a piece under 64 KiB"));
    }
    let mut back = Down::default();
    let read: Vec<Vec<u8>> = wire.chunks(step).flat_map(|c| back.push(c).expect("framed packets read")).collect();
    assert_eq!(read, packets, "framed packets did not read back");
}

/// The recovery sheet's text or QR code, as typed or scanned: no input
/// panics, and one it takes is written again (`text`, and `qr` when it
/// named its group) and reads back as the same secret and group.
pub fn sheet(data: &[u8]) {
    let Ok(input) = core::str::from_utf8(data) else { return };
    let Ok(read) = crate::sheet::read(input) else { return };
    let again = crate::sheet::read(&crate::sheet::text(&read.secret)).expect("a sheet written again does not read");
    assert_eq!(*again.secret, *read.secret, "the sheet's text gives another secret");
    if let Some(group) = read.group {
        let qr = crate::sheet::read(&crate::sheet::qr(&read.secret, &group)).expect("a QR written again does not read");
        assert_eq!((*qr.secret, qr.group), (*read.secret, Some(group)), "the QR gives another secret or group");
    }
}

/// The hardware key's object (5FC121) as a card gives it back: no bytes
/// panic; an object that reads is cbb's of this version, and opening it
/// with any answer of the card either fails or gives 32 bytes, never a
/// panic (the fuzzer cannot forge the AEAD's tag, so it fails).
pub fn yubikey_object(data: &[u8]) {
    let read = crate::sheet::yubikey::read(data);
    if read.is_ok() {
        assert!(crate::sheet::yubikey::is_ours(data), "read an object that is not ours");
    }
    let card = data.get(..65).unwrap_or_default();
    let z = [7u8; 32];
    if let Ok(secret) = crate::sheet::yubikey::open(&z, card, data) {
        panic!("an object nobody sealed opened to {} bytes", secret.len());
    }
}
