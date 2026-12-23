// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The service's readers of what reaches it from outside its own code, for
//! the cargo fuzz targets in fuzz/ (the feature `fuzzing`): each reads one
//! input and checks what holds of every input it takes.

use crate::control::{self, Reader};

/// The control socket's messages, which cbb-helper's channel uses too: each
/// one read is within the limits, and written again it reads back the same.
pub fn control(data: &[u8]) {
    let mut r = Reader::new(data);
    for _ in 0..64 {
        let Ok(Some(m)) = r.read() else { return };
        assert!(m.payload.len() == m.header.len, "a payload of another length than its header says");
        let _ = control::needs_admin(&m.header);
        let mut wire = Vec::new();
        if control::write(&mut wire, &m).is_ok() {
            let again = Reader::new(wire.as_slice()).read().expect("a message written reads").expect("not the end");
            assert_eq!(again.payload, m.payload, "the payload changed on the way back");
            assert_eq!(
                serde_json::to_value(&again.header).ok(),
                serde_json::to_value(&m.header).ok(),
                "the header changed on the way back"
            );
        }
    }
}

/// The frames from the ZX Spectrum Next's driver on the Pi's UART and the
/// text in its character set, in pieces whose sizes the first byte picks:
/// the frames do not depend on how the bytes came, and each frame encoded
/// decodes to itself.
#[cfg(unix)]
pub fn next_frames(data: &[u8]) {
    use crate::nextlink::frame::{Decoder, encode};
    let Some((&step, data)) = data.split_first() else { return };
    let step = usize::from(step).max(1);
    let mut d = Decoder::new();
    let got: Vec<_> = data.chunks(step).flat_map(|c| d.push(c)).collect();
    assert_eq!(got, Decoder::new().push(data), "the frames depend on how the bytes came");
    for f in &got {
        assert_eq!(Decoder::new().push(&encode(f.kind, &f.data)), vec![f.clone()], "a frame did not read back");
    }
    let text = crate::next::from_spectrum(data);
    let _ = crate::next::to_spectrum(&text);
}

/// What the TPM of this computer answers, or somebody on its wires: nothing
/// is sealed and nothing opens without the key of the session.
pub fn tpm(data: &[u8]) {
    crate::tpm::answers::hold(data);
}

#[cfg(test)]
mod seeds {
    use crate::control::{self, Header, Message};

    /// Flips, cuts and random bytes over seeds, as the fuzzer starts.
    fn mutate(all: &[u8], target: impl Fn(&[u8])) {
        target(all);
        let mut x = 0x2545_f491_u32;
        for i in 0..2000 {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let mut m = all.to_vec();
            let at = (x as usize) % m.len();
            m[at] ^= (x >> 8) as u8 | 1;
            m.truncate(m.len() - i % m.len().min(64));
            target(&m);
            target(&x.to_be_bytes().repeat(i % 32 + 1));
        }
    }

    /// Requests and answers of the control socket, one after another, then
    /// mutated: each one read stays within its limits and reads back the
    /// same.
    #[test]
    fn the_control_target_holds_on_its_seeds() {
        let mut all = Vec::new();
        for m in [
            Message::new(Header { op: "status".into(), ..Default::default() }, Vec::new()),
            Message::new(Header { op: "copy".into(), kind: "secret".into(), ..Default::default() }, b"hello".to_vec()),
            control::reply(Header { name: "pi".into(), done: true, ..Default::default() }, b"{}".to_vec()),
            control::failure(&crate::Error::msg("the session is locked")),
        ] {
            control::write(&mut all, &m).unwrap();
        }
        super::control(&all);
        mutate(&all, super::control);
    }

    /// Frames of the ZX Spectrum Next's driver and text in its character
    /// set: the frames do not depend on how the bytes came.
    #[cfg(unix)]
    #[test]
    fn the_next_frames_target_holds_on_its_seeds() {
        use crate::nextlink::frame::encode;
        let mut all = vec![3u8];
        for (kind, data) in [(1u8, &b"hello"[..]), (2, &[0x7e, 0x7d, 0][..]), (3, &[][..]), (9, &[0xff; 40][..])] {
            all.extend(encode(kind, data));
        }
        all.extend_from_slice(b"\x7f text \x60");
        super::next_frames(&all);
        mutate(&all, super::next_frames);
    }

    /// The answers of a chip up to the first one whose HMAC is wrong.
    #[test]
    fn the_tpm_target_holds_on_its_seeds() {
        for all in crate::tpm::answers::seeds() {
            super::tpm(&all);
            mutate(&all, super::tpm);
        }
    }
}
