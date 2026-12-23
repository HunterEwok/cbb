// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A chip whose answers are the fuzzer's bytes (src/fuzzing.rs).

use std::collections::VecDeque;
use std::io;
use std::sync::Arc;
use std::time::Instant;

use super::chip::{Blob, Chip, Error, Kept, Watch, Way};
use super::wire::Reader;

/// One answer after another: the length of its body, then the body. A body
/// of an odd length is the whole answer; one of an even length goes behind
/// the header of a command that the chip did.
struct Script(VecDeque<u8>);

impl Way for Script {
    fn send(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
        let size = self.0.drain(..2.min(self.0.len())).fold(0, |n, b| n << 8 | usize::from(b));
        if size == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let body: Vec<u8> = self.0.drain(..size.min(self.0.len())).collect();
        if size % 2 == 1 {
            return Ok(body);
        }
        let len = (body.len() as u32 + 10).to_be_bytes();
        Ok([&command[..2], &len, &[0; 4], &body].concat())
    }
}

/// Whatever a chip answers that does not know the session's key, nothing is
/// sealed and nothing opens.
pub fn hold(data: &[u8]) {
    let chip = || {
        let watch = Watch { until: Instant::now(), now: Arc::default(), log: None };
        Chip::new(Box::new(Script(data.iter().copied().collect())), watch)
    };
    assert!(chip().seal(&[7; 32]).is_err(), "sealed by a chip that made up its answers");
    let blob = Blob { public: vec![0, 8, 0, 11], private: vec![1] };
    for storage in [None, Some(blob.clone())] {
        let mut kept = Kept { root: Vec::new(), storage, password: (0..32).collect(), sealed: blob.clone() };
        // The first answer gives the root key: with its Name the rest is read.
        match chip().unseal(&kept) {
            Err(Error::Another { found, .. }) => kept.root = found,
            Err(_) => continue,
            Ok(_) => panic!("opened under another root key"),
        }
        assert!(chip().unseal(&kept).is_err(), "opened by a chip that made up its answers");
    }
    let mut r = Reader(data);
    while r.sized().is_some() {}
}

/// The answers up to the first command in the session, as a chip gives them:
/// its root key, which is the base point of P-256, the objects that it loads,
/// the session's nonce, and an answer whose HMAC is wrong.
#[cfg(test)]
pub fn seeds() -> [Vec<u8>; 3] {
    use super::chip::storage_key;
    use super::session::NONCE;
    use p256::elliptic_curve::sec1::ToSec1Point as _;
    let sized = |b: &[u8]| [&(b.len() as u16).to_be_bytes()[..], b].concat();
    // An answer to a command with sessions, of an even length: a handle, the
    // parameters, and the session's entry.
    let answer = |handle: &[u8], params: &[u8], entry: &[u8]| {
        let mut params = params.to_vec();
        params.resize(params.len() + (params.len() + entry.len()) % 2, 0);
        sized(&[handle, &(params.len() as u32).to_be_bytes(), &params, entry].concat())
    };
    let password = [0, 0, 1, 0, 0];
    let point = p256::AffinePoint::GENERATOR.to_sec1_point(false);
    let (x, y) = point.as_bytes()[1..].split_at(32);
    let key = storage_key().sized(x).sized(y).done();
    let root = answer(&[0x80, 0, 0, 0], &sized(&key), &password);
    let object = answer(&[0x80, 0, 0, 1], &[0, 0], &password);
    let session = sized(&[&[2, 0, 0, 0][..], &sized(&[5; NONCE])].concat());
    let entry = [sized(&[6; NONCE]), vec![0x41], sized(&[7; 32])].concat();
    let last = answer(&[], &sized(&[8; 32]), &entry);
    // A sealing asks for no object, an opening for one or, under a storage
    // key of its own, two.
    [
        [&root[..], &session, &last].concat(),
        [&root[..], &object, &session, &last].concat(),
        [&root[..], &object, &object, &session, &last].concat(),
    ]
}

/// The seeds reach the check of the HMAC.
#[test]
fn a_seed_reaches_the_hmac() {
    let watch = Watch { until: Instant::now(), now: Arc::default(), log: None };
    let [sealing, ..] = seeds();
    let e = Chip::new(Box::new(Script(sealing.into())), watch).seal(&[7; 32]).err();
    assert!(matches!(e, Some(Error::Forged(_))), "{e:?}");
}
