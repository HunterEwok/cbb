use alloc::vec::Vec;
use core::fmt::Debug;

use crate::enums::HandshakeType;
use crate::error::Error;
use crate::msgs::codec::{Codec, u24};
use crate::msgs::enums::NamedGroup;

/// Lays out the `ClientHello`s of a connection.
///
/// Without one, rustls encodes its own hello as it always does.
/// See [`ClientConfig::hello_layout`](super::ClientConfig::hello_layout).
pub trait ClientHelloLayout: Debug + Send + Sync {
    /// Returns the hello to send in place of the one rustls made.
    fn lay_out(&self, own: &OwnClientHello<'_>) -> Result<LaidOutClientHello, Error>;
}

/// The parts of the `ClientHello` that rustls made.
#[derive(Debug)]
#[non_exhaustive]
pub struct OwnClientHello<'a> {
    /// The client random.
    pub random: &'a [u8; 32],
    /// The legacy session ID.
    pub session_id: &'a [u8],
    /// The type and body of each extension.
    pub extensions: Vec<(u16, Vec<u8>)>,
    /// Random bytes of this connection, the same for its first hello and
    /// for the one that answers a `HelloRetryRequest`.
    pub seed: &'a [u8; 32],
    /// The group that a `HelloRetryRequest` asked a key share for.
    pub requested_group: Option<NamedGroup>,
}

/// A `ClientHello` as a [`ClientHelloLayout`] wants it sent.
#[derive(Debug)]
#[allow(clippy::exhaustive_structs)]
pub struct LaidOutClientHello {
    /// The hello without the header of the handshake message.
    pub body: Vec<u8>,
    /// The types of the extensions that the server may answer.
    pub answerable: Vec<u16>,
}

impl LaidOutClientHello {
    pub(super) fn message(&self) -> Result<Vec<u8>, Error> {
        if self.body.len() > 0xffff {
            return Err(Error::General("the laid out ClientHello is too large".into()));
        }
        let mut message = Vec::with_capacity(4 + self.body.len());
        HandshakeType::ClientHello.encode(&mut message);
        u24(self.body.len() as u32).encode(&mut message);
        message.extend_from_slice(&self.body);
        Ok(message)
    }
}
