// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The names, tags, IDs and tokens of the format: lower-case hexadecimal of
//! a fixed length, and what follows from an owner's secret (docs/mailbox.md,
//! "Who may do what"), and the slots of a mailbox.

use core::fmt;

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::secret::ct_eq;

/// A mailbox's name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name(pub [u8; 32]);

/// A sender's tag in one mailbox.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tag(pub [u8; 16]);

/// The ID of an item.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub [u8; 16]);

/// The place of a group's copy.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Place(pub [u8; 32]);

/// A token or an entry as a request shows it; it is wiped when it goes.
pub type Token = Zeroizing<[u8; 32]>;

// None of them is ever written to the log, also by mistake.
macro_rules! hidden {
    ($($t:ident)*) => {$(
        impl fmt::Debug for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($t), "(..)"))
            }
        }
    )*};
}
hidden!(Name Tag Id Place);

/// The N bytes of their one spelling: 2N lower-case hexadecimal digits.
pub fn unhex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let digit = |b: u8| match b {
        b'0'..=b'9' => Some(b.wrapping_sub(b'0')),
        b'a'..=b'f' => Some(b.wrapping_sub(b'a').wrapping_add(10)),
        _ => None,
    };
    if s.len() != N.saturating_mul(2) {
        return None;
    }
    let mut out = [0u8; N];
    for (to, [a, b]) in out.iter_mut().zip(s.as_bytes().as_chunks().0) {
        *to = digit(*a)? << 4 | digit(*b)?;
    }
    Some(out)
}

fn follows(secret: &[u8; 32], label: &str) -> [u8; 32] {
    // HMAC takes a key of any length.
    let mut out = [0u8; 32];
    if let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(secret) {
        mac.update(label.as_bytes());
        out.copy_from_slice(&mac.finalize().into_bytes());
    }
    out
}

/// The name of the mailbox of an owner's secret.
pub fn name_of(secret: &[u8; 32]) -> Name {
    Name(follows(secret, "cbb mailbox name v1"))
}

/// The token that a putter of this owner's mailbox shows.
pub fn put_token_of(secret: &[u8; 32]) -> Token {
    Zeroizing::new(follows(secret, "cbb mailbox put v1"))
}

/// What the server remembers of a token.
pub fn hash(token: &[u8; 32]) -> [u8; 32] {
    crate::bytes::sha256(token)
}

/// Whether secret is the one that name follows from.
pub fn owns(secret: &[u8; 32], name: &Name) -> bool {
    ct_eq(&name_of(secret).0, &name.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytes::hex;

    /// The example of docs/mailbox.md, which the devices' side follows too.
    #[test]
    fn the_example_of_the_page() {
        let secret: [u8; 32] = core::array::from_fn(|i| i as u8);
        let page = include_str!("../../../docs/mailbox.md");
        let said =
            |what: &str| page.lines().find_map(|l| l.strip_prefix(what)).map(str::trim).unwrap_or_default().to_string();
        assert_eq!(hex(&name_of(&secret).0), said("NAME  "));
        assert_eq!(hex(&*put_token_of(&secret)), said("put token  "));
        let another = core::array::from_fn(|i| i as u8 + 1);
        assert!(owns(&secret, &name_of(&secret)) && !owns(&another, &name_of(&secret)));
    }

    #[test]
    fn hexadecimal_has_one_spelling() {
        assert_eq!(unhex::<2>("0aff"), Some([0x0a, 0xff]));
        for bad in ["0AFF", "0af", "0aff0", "0ag0", "", "é0f"] {
            assert_eq!(unhex::<2>(bad), None, "{bad}");
        }
    }

    #[test]
    fn no_name_is_written() {
        let text = format!("{:?} {:?} {:?} {:?}", Name([0xab; 32]), Tag([0xab; 16]), Id([0xab; 16]), Place([0xab; 32]));
        assert_eq!(text, "Name(..) Tag(..) Id(..) Place(..)");
    }
}
