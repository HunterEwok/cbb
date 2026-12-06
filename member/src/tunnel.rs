// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb's end of the group's WireGuard tunnel (docs/protocol.md,
//! section 11): its key and the hub's offer in tunnel.json, and the link to
//! the hub. The link runs GotaTun's WireGuard over a UDP socket and
//! smoltcp's TCP inside it, in one thread, and opens a port on the loopback
//! address that leads to the hub's member port: the node dials that port
//! with member TLS, as the phone apps do (docs/design.md, "Members").

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::net::{Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use bytes::BytesMut;
use gotatun::noise::index_table::IndexTable;
use gotatun::noise::rate_limiter::RateLimiter;
use gotatun::noise::{Tunn, TunnResult};
use gotatun::packet::Packet;
use gotatun::x25519::{PublicKey, StaticSecret};
use serde::{Deserialize, Serialize};
use smoltcp::iface::{Config, Interface, SocketHandle, SocketSet};
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::socket::tcp;
use smoltcp::wire::{HardwareAddress, IpAddress, IpCidr};

use crate::certs::DeviceId;
use crate::error::{Context, Error, Result};
use crate::files;
use crate::sys;
use crate::wire::TunnelOffer;
use cbb_core::bytes::b64;

/// The tunnel state's file in the state directory.
pub const FILE_NAME: &str = "tunnel.json";
/// Inside the tunnel the hub serves the member protocol on this port only.
pub(crate) const MEMBER_PORT: u16 = 8764;
pub(crate) const KEEPALIVE: u16 = 25;
/// The MTU inside the tunnel: IPv6's minimum, which fits in a UDP datagram
/// on any path, so nothing is fragmented.
pub(crate) const MTU: usize = 1280;

/// How long a TCP connection inside the tunnel may hear nothing from the
/// other end before it is dropped. smoltcp counts it from the last packet
/// that came in even while nothing waits to be sent, so a connection that
/// is only quiet (a join waiting for the admin's answer) would be dropped
/// too: TCP_KEEP_ALIVE has the other end answer meanwhile.
pub(crate) const TCP_TIMEOUT: smoltcp::time::Duration = smoltcp::time::Duration::from_secs(30);
/// How often a quiet TCP connection inside the tunnel sends a keep-alive,
/// well within TCP_TIMEOUT, so that a lost one or two do not drop it.
pub(crate) const TCP_KEEP_ALIVE: smoltcp::time::Duration = smoltcp::time::Duration::from_secs(10);

/// Sets a TCP socket inside the tunnel to drop a dead connection, never a
/// quiet one.
pub(crate) fn set_tcp_timeouts(sock: &mut tcp::Socket) {
    sock.set_timeout(Some(TCP_TIMEOUT));
    sock.set_keep_alive(Some(TCP_KEEP_ALIVE));
}
/// How long the link waits for the hub's answer at one endpoint before it
/// tries the next: counted from when it started there, last heard the hub or
/// began a rekey, so a rekey, which WireGuard starts once a session is two
/// minutes old, does not leave an endpoint that works.
pub(crate) const ENDPOINT_WAIT: Duration = Duration::from_secs(10);
pub const MAX_ENDPOINTS: usize = 8;
pub(crate) const TCP_BUFFER: usize = 64 << 10;
/// The connections through the tunnel's local port at once; this member
/// makes one or two.
pub(crate) const MAX_BRIDGES: usize = 32;
pub(crate) const HANDSHAKE_RATE_LIMIT: u64 = 100;
pub(crate) const MAX_POLL: Duration = Duration::from_millis(250);

/// How long a bridge whose local side broke waits for its reset to go out.
const RESET_WAIT: Duration = Duration::from_secs(2);

/// The tunnel state, kept while sync away from home is on: the device's own
/// key and preshared key, made on it, and the offers of the group's hubs.
#[derive(Serialize, Deserialize, Clone)]
pub struct State {
    #[serde(rename = "v")]
    pub version: u32,
    /// The group this state belongs to; a state of another group is dropped.
    #[serde(default)]
    pub group: String,
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    key: Vec<u8>,
    /// The preshared key every hub uses for this device (docs/protocol.md,
    /// section 11, "Several hubs").
    #[serde(with = "b64")]
    pub psk: Vec<u8>,
    /// The offers of the group's hubs, one per hub.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hubs: Vec<Hub>,
    /// On the records of 0.6, the pre-shared keys toward each hub this
    /// device sent `tunnel` to (`cbb_core::hubkey::DeviceSide`), by the
    /// hub's device ID in hex.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub toward: std::collections::BTreeMap<String, Toward>,
    /// On a hub of the records of 0.6, each client's WireGuard key toward
    /// it and the pre-shared keys it holds for that client
    /// (`cbb_core::hubkey::HubSide`), by the client's device ID in hex.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub held: std::collections::BTreeMap<String, Held>,
    /// The key sealed by the TPM or the Secure Enclave, as Go keeps it;
    /// key stays out of the file then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key_tpm: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key_se: Option<serde_json::Value>,
    /// Whether this member is one of the group's hubs, which admit the
    /// other members' keys; endpoints are the addresses it gives its
    /// clients, listen_port its UDP port (0 for the member port).
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_hub: bool,
    /// It stopped being a hub and tells the peers that keep its offer to
    /// forget it (docs/protocol.md, section 11, "Stopping a hub").
    #[serde(default, skip_serializing_if = "is_false")]
    pub retired: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endpoints: Vec<SocketAddr>,
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub listen_port: u16,
    /// On a hub, its clients.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<Member>,
    /// The user agreed to sync away from home with the keys in files.
    #[serde(default, skip_serializing_if = "is_false")]
    pub keys_in_file: bool,
    /// Sync away from home, turned on once with the user's consent, is off
    /// here again, but the device keeps its keys and the hubs' offers: it
    /// still sends `tunnel` to the hubs it meets and keeps what they offer,
    /// so that it knows its hubs and reaches them as soon as its user turns
    /// sync away from home on again; it only does not go through them
    /// (docs/protocol.md, section 11).
    #[serde(default, skip_serializing_if = "is_false")]
    pub paused: bool,
    /// Where the hub registers for the clients that cannot reach it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forwarder: Option<Forwarder>,
    /// The blind relay this device meets its group at, without a hub.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<Forwarder>,
    /// On the hub, the group's AmneziaWG settings, which it gives its
    /// clients (src/awg.rs reads them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obfuscation: Option<serde_json::Value>,
    /// On a hub, the key it serves its clients with in the period
    /// serving_for, and the next one, from next_at_ms on (docs/protocol.md,
    /// section 11, "The hub's key"); empty for none.
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    serving: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    serving_tpm: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    serving_se: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub serving_for: String,
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    next: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next_tpm: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next_se: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub next_for: String,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub next_at_ms: i64,
    /// On a hub, the AmneziaWG settings and the VLESS user ID it serves
    /// with together with the next key, which its offers give its clients
    /// ahead of time (docs/protocol.md, section 11, "The hub's key"); none
    /// while it has no obfuscation or no VLESS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_obfuscation: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub next_vless_id: String,
    /// The keys the sealed blobs hold: key, serving and next.
    #[serde(skip)]
    sealed_for: [Vec<u8>; 3],
}

/// A client as its hub keeps it: its WireGuard key, its own preshared key,
/// and the chain it presented with the key, so that the hub drops it when
/// the records revoke it; empty for one another hub handed over.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Member {
    pub device: String,
    #[serde(with = "b64")]
    pub key: Vec<u8>,
    #[serde(with = "b64")]
    pub psk: Vec<u8>,
    #[serde(with = "b64_list", default)]
    pub chain: Vec<Vec<u8>>,
}

impl core::fmt::Debug for Member {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Member")
            .field("device", &self.device)
            .field("key", &self.key)
            .field("psk", &cbb_core::secret::Redacted(self.psk.len()))
            .field("chain", &self.chain)
            .finish()
    }
}

/// A hub's forwarder or a device's relay: its address, for UDP and TCP,
/// and the pin of its key; for a forwarder the group's VLESS user ID and
/// way once it registered, and whether it is the project's.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Forwarder {
    pub endpoint: SocketAddr,
    #[serde(rename = "key")]
    pub pin: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub vless_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vless: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub project: bool,
}

impl core::fmt::Debug for Forwarder {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Forwarder")
            .field("endpoint", &self.endpoint)
            .field("pin", &self.pin)
            .field("vless_id", &cbb_core::secret::Redacted(self.vless_id.len()))
            .field("vless", &self.vless.as_ref().map(|_| "<hidden>"))
            .field("project", &self.project)
            .finish()
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero_u16(n: &u16) -> bool {
    *n == 0
}

fn is_zero_i64(n: &i64) -> bool {
    *n == 0
}

/// A list of byte strings in standard base64, as Go's [][]byte: null is
/// none, both ways.
mod b64_list {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &[Vec<u8>], s: S) -> Result<S::Ok, S::Error> {
        if v.is_empty() {
            return s.serialize_none();
        }
        s.collect_seq(v.iter().map(|b| STANDARD.encode(b)))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<u8>>, D::Error> {
        let list: Option<Vec<String>> = Option::deserialize(d)?;
        list.unwrap_or_default().iter().map(|t| STANDARD.decode(t).map_err(serde::de::Error::custom)).collect()
    }
}

/// A client of a hub of 0.6, as `tunnel.json` keeps it: its WireGuard key
/// toward this hub, and `cbb_core::hubkey::HubSide`: the keys of the last
/// connections it sent `tunnel` over and of the last handshakes, newest
/// first.
#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct Held {
    #[serde(with = "b64")]
    pub key: Vec<u8>,
    #[serde(with = "b64_list", default, skip_serializing_if = "Vec::is_empty")]
    received: Vec<Vec<u8>>,
    #[serde(with = "b64_list", default, skip_serializing_if = "Vec::is_empty")]
    handshaked: Vec<Vec<u8>>,
}

impl std::fmt::Debug for Held {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Held").field("received", &self.received.len()).finish_non_exhaustive()
    }
}

impl Held {
    /// The keys as the core keeps them; a damaged entry is left out.
    pub fn side(&self) -> cbb_core::hubkey::HubSide {
        cbb_core::hubkey::HubSide {
            received: self.received.iter().filter_map(|k| key32(k).ok()).collect(),
            handshaked: self.handshaked.iter().filter_map(|k| key32(k).ok()).collect(),
        }
    }

    pub fn of(key: [u8; 32], side: &cbb_core::hubkey::HubSide) -> Held {
        Held {
            key: key.to_vec(),
            received: side.received.iter().map(|k| k.to_vec()).collect(),
            handshaked: side.handshaked.iter().map(|k| k.to_vec()).collect(),
        }
    }
}

/// The pre-shared keys toward one hub, as `tunnel.json` keeps
/// `cbb_core::hubkey::DeviceSide`: the keys of the last connections it sent
/// `tunnel` over with their tags, newest first, the one the hub confirmed and
/// the last handshake's.
#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct Toward {
    #[serde(with = "b64_list", default, skip_serializing_if = "Vec::is_empty")]
    sent: Vec<Vec<u8>>,
    #[serde(with = "b64_list", default, skip_serializing_if = "Vec::is_empty")]
    confirms: Vec<Vec<u8>>,
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    confirmed: Vec<u8>,
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    handshaked: Vec<u8>,
}

impl std::fmt::Debug for Toward {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Toward").field("sent", &self.sent.len()).finish_non_exhaustive()
    }
}

impl Toward {
    /// The keys as the core keeps them; a damaged entry is left out.
    pub fn side(&self) -> cbb_core::hubkey::DeviceSide {
        cbb_core::hubkey::DeviceSide {
            handshaked: key32(&self.handshaked).ok(),
            confirmed: key32(&self.confirmed).ok(),
            sent: self
                .sent
                .iter()
                .zip(&self.confirms)
                .filter_map(|(k, c)| Some(cbb_core::hubkey::Psk { key: key32(k).ok()?, confirm: key32(c).ok()? }))
                .collect(),
        }
    }

    pub fn of(side: &cbb_core::hubkey::DeviceSide) -> Toward {
        Toward {
            sent: side.sent.iter().map(|p| p.key.to_vec()).collect(),
            confirms: side.sent.iter().map(|p| p.confirm.to_vec()).collect(),
            confirmed: side.confirmed.map(|k| k.to_vec()).unwrap_or_default(),
            handshaked: side.handshaked.map(|k| k.to_vec()).unwrap_or_default(),
        }
    }
}

/// The offer of one of the group's hubs, as this member keeps it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct Hub {
    pub device: String,
    #[serde(with = "b64")]
    pub key: Vec<u8>,
    #[serde(with = "b64")]
    pub psk: Vec<u8>,
    #[serde(default)]
    pub endpoints: Vec<SocketAddr>,
    /// The key the hub serves with in its next period, which this member
    /// tries after `key`; empty for none.
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<u8>,
    /// The group's AmneziaWG settings when the hub hides its tunnel, as its
    /// offer gave them (src/awg.rs reads them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obfuscation: Option<serde_json::Value>,
    /// The way to the hub's forwarder over VLESS with XHTTP, as the offer
    /// gave it (src/vless.rs reads it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vless: Option<serde_json::Value>,
    /// The AmneziaWG settings and the way over VLESS the hub serves with
    /// together with `next`; none for the same as now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_obfuscation: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_vless: Option<serde_json::Value>,
    /// The hub's own key on each forwarder endpoint (its key for that
    /// face, the offer's field 9); an endpoint not named takes `key`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<Face>,
}

/// The key a hub serves WireGuard under on one forwarder endpoint.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Face {
    pub endpoint: SocketAddr,
    #[serde(with = "b64")]
    pub key: Vec<u8>,
}

impl core::fmt::Debug for Hub {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Hub")
            .field("device", &self.device)
            .field("key", &self.key)
            .field("psk", &cbb_core::secret::Redacted(self.psk.len()))
            .field("endpoints", &self.endpoints)
            .field("next", &self.next)
            .field("obfuscation", &self.obfuscation.as_ref().map(|_| "<hidden>"))
            .field("vless", &self.vless.as_ref().map(|_| "<hidden>"))
            .field("faces", &self.faces)
            .finish()
    }
}

/// The hubs that VLESS reached last, which try it first the next time
/// (docs/protocol.md, section 11, "VLESS").
static VLESS_FIRST: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The endpoint each hub's next link starts with, after a link that ended
/// before the hub answered: the next one in its list, None for its way over
/// VLESS, whose local address is new with each link. A dial gives up after
/// about as long as a link waits before it tries the next endpoint, so a
/// hub reached only by a later endpoint would otherwise never be reached.
static TRY_NEXT: Mutex<Vec<(String, Option<SocketAddr>)>> = Mutex::new(Vec::new());

/// Puts first the endpoint TRY_NEXT names for the hub, if it has one.
fn start_with_next(hub: &str, endpoints: &mut [SocketAddr], vless_at: Option<SocketAddr>) {
    if let Some((_, at)) = TRY_NEXT.lock().unwrap().iter().find(|(h, _)| h == hub)
        && let Some(i) = endpoints.iter().position(|e| Some(*e) == at.or(vless_at))
    {
        endpoints.rotate_left(i);
    }
}

/// Notes, as a link ends, where the hub's next link starts: after the
/// endpoint in use if the hub never answered, else where it always does.
fn note_next(hub: &str, endpoints: &[SocketAddr], current: usize, vless_at: Option<SocketAddr>, answered: bool) {
    let mut next = TRY_NEXT.lock().unwrap();
    next.retain(|(h, _)| h != hub);
    if !answered && endpoints.len() > 1 {
        let at = endpoints[(current + 1) % endpoints.len()];
        next.push((hub.to_string(), (Some(at) != vless_at).then_some(at)));
    }
}

impl Hub {
    /// Reports whether the offer gives a way to the hub: an address, or
    /// VLESS.
    pub fn reachable(&self) -> bool {
        !self.endpoints.is_empty() || self.vless.is_some()
    }

    /// The ways to the hub on the records of 0.6, one per key it serves
    /// under: its own key on the endpoints no face names, and each
    /// forwarder face's key on that face's endpoints; the way over VLESS
    /// goes with the face of its forwarder, the first face (else `key`).
    /// Each way has its key in `key` and no faces.
    pub fn ways(&self) -> Vec<Hub> {
        let vless_key = self.faces.first().map_or(&self.key, |f| &f.key).clone();
        let mut ways: Vec<Hub> = Vec::new();
        let way = |ways: &mut Vec<Hub>, key: &[u8]| -> usize {
            if let Some(i) = ways.iter().position(|w| w.key == key) {
                return i;
            }
            ways.push(Hub {
                key: key.to_vec(),
                endpoints: Vec::new(),
                vless: None,
                next_vless: None,
                faces: Vec::new(),
                ..self.clone()
            });
            ways.len() - 1
        };
        for e in &self.endpoints {
            let i = way(&mut ways, self.key_at(e));
            if let Some(w) = ways.get_mut(i) {
                w.endpoints.push(*e);
            }
        }
        if self.vless.is_some() {
            let i = way(&mut ways, &vless_key);
            if let Some(w) = ways.get_mut(i) {
                w.vless = self.vless.clone();
                w.next_vless = self.next_vless.clone();
            }
        }
        ways
    }

    /// The hub's key on the endpoint at: its key for that forwarder's face,
    /// or `key`.
    pub fn key_at(&self, at: &SocketAddr) -> &[u8] {
        self.faces.iter().find(|f| f.endpoint == *at).map_or(&self.key, |f| &f.key)
    }

    /// The offer as the hub serves it with its next key: that key, and the
    /// AmneziaWG settings and the way over VLESS that go with it, or the
    /// present ones from a hub that gives none.
    pub fn with_next(&self) -> Hub {
        // A face the hub serves under its own key (`endpoint-keys` naming
        // field 1) moves to the next key with it.
        let faces = self
            .faces
            .iter()
            .map(|f| Face {
                endpoint: f.endpoint,
                key: if f.key == self.key { self.next.clone() } else { f.key.clone() },
            })
            .collect();
        Hub {
            key: self.next.clone(),
            next: Vec::new(),
            obfuscation: self.next_obfuscation.clone().or_else(|| self.obfuscation.clone()),
            vless: self.next_vless.clone().or_else(|| self.vless.clone()),
            next_obfuscation: None,
            next_vless: None,
            faces,
            ..self.clone()
        }
    }
}

impl State {
    /// The addresses on the internet this device's tunnel reaches, as Go's
    /// State.Destinations: a hub's forwarder, the hubs it keeps offers of
    /// and the forwarders it reaches over VLESS, or the relay. A hub answers
    /// its clients wherever they are, but only those that proved the
    /// group's keys.
    pub fn destinations(&self) -> Vec<std::net::IpAddr> {
        let mut out = Vec::new();
        let mut add = |ep: SocketAddr| {
            let a = ep.ip().to_canonical();
            if !out.contains(&a) {
                out.push(a);
            }
        };
        let vless = |v: &Option<serde_json::Value>| {
            v.as_ref().and_then(|v| v.get("endpoint")?.as_str()?.parse::<SocketAddr>().ok())
        };
        if let Some(r) = &self.relay {
            add(r.endpoint);
            return out;
        }
        if let Some(f) = self.forwarder.as_ref().filter(|_| self.is_hub) {
            add(f.endpoint);
            if let Some(ep) = vless(&f.vless) {
                add(ep);
            }
        }
        for h in &self.hubs {
            for ep in &h.endpoints {
                add(*ep);
            }
            if let Some(ep) = vless(&h.vless) {
                add(ep);
            }
        }
        out
    }

    /// A new state with a new key and preshared key.
    pub fn new(group: &str) -> Result<State> {
        Ok(State { version: 1, group: group.to_string(), key: random_key()?, psk: random_key()?, ..State::empty() })
    }

    /// A state with a key the app keeps itself, as a phone does (ffi/).
    pub fn with_key(key: &[u8]) -> Result<State> {
        if key.len() != 32 || key.iter().all(|&b| b == 0) {
            return Err(Error::msg(cbb_core::en!("the tunnel key is not 32 bytes, or is zeros")));
        }
        Ok(State { version: 1, group: String::new(), key: key.to_vec(), psk: random_key()?, ..State::empty() })
    }

    /// The state of a device that meets its group at the relay r, as Go's
    /// away relay makes it: its own keys and nothing of a hub's.
    pub fn meeting_at(&self, r: Forwarder) -> State {
        let [key_sealed_for, _, _] = self.sealed_for.clone();
        State {
            group: self.group.clone(),
            key: self.key.clone(),
            key_tpm: self.key_tpm.clone(),
            key_se: self.key_se.clone(),
            psk: self.psk.clone(),
            keys_in_file: self.keys_in_file,
            relay: Some(r),
            sealed_for: [key_sealed_for, Vec::new(), Vec::new()],
            ..State::empty()
        }
    }

    fn empty() -> State {
        State {
            version: 1,
            group: String::new(),
            key: Vec::new(),
            psk: Vec::new(),
            hubs: Vec::new(),
            toward: Default::default(),
            held: Default::default(),
            key_tpm: None,
            key_se: None,
            is_hub: false,
            retired: false,
            endpoints: Vec::new(),
            listen_port: 0,
            members: Vec::new(),
            keys_in_file: false,
            paused: false,
            forwarder: None,
            relay: None,
            obfuscation: None,
            serving: Vec::new(),
            serving_tpm: None,
            serving_se: None,
            serving_for: String::new(),
            next: Vec::new(),
            next_tpm: None,
            next_se: None,
            next_for: String::new(),
            next_at_ms: 0,
            next_obfuscation: None,
            next_vless_id: String::new(),
            sealed_for: Default::default(),
        }
    }

    /// The key slots and their sealed blobs: key, serving and next.
    #[allow(clippy::type_complexity)]
    fn slots(
        &mut self,
    ) -> [(&mut Vec<u8>, &mut Option<serde_json::Value>, &mut Option<serde_json::Value>, &mut Vec<u8>); 3] {
        let [a, b, c] = &mut self.sealed_for;
        [
            (&mut self.key, &mut self.key_tpm, &mut self.key_se, a),
            (&mut self.serving, &mut self.serving_tpm, &mut self.serving_se, b),
            (&mut self.next, &mut self.next_tpm, &mut self.next_se, c),
        ]
    }

    /// Opens the keys the hardware sealed, through cbb-helper.
    fn unseal(&mut self) -> Result<()> {
        for (key, tpm, se, sealed_for) in self.slots() {
            if tpm.is_none() && se.is_none() {
                continue;
            }
            let b = crate::keys::Sealed { secret: Vec::new(), tpm: tpm.clone(), se: se.clone() };
            *key = crate::keys::unseal(&b)?;
            *sealed_for = key.clone();
        }
        Ok(())
    }

    /// Seals each key once, and again when it changed, where the hardware
    /// seals, as Go's State.seal; reports whether a blob changed.
    fn seal(&mut self) -> Result<bool> {
        let mut changed = false;
        for (key, tpm, se, sealed_for) in self.slots() {
            if (tpm.is_some() || se.is_some()) && *sealed_for == *key && !key.is_empty() {
                continue;
            }
            changed |= tpm.is_some() || se.is_some();
            (*tpm, *se, *sealed_for) = (None, None, Vec::new());
            if key.is_empty() {
                continue;
            }
            if let Some(b) =
                crate::keys::seal(key).map_err(|e| e.context(cbb_core::en!("cannot seal the tunnel key")))?
            {
                (*tpm, *se, *sealed_for) = (b.tpm, b.se, key.clone());
                changed = true;
            }
        }
        Ok(changed)
    }

    /// Reads dir/tunnel.json; None if there is none.
    pub fn load(dir: &Path) -> Result<Option<State>> {
        let path = dir.join(FILE_NAME);
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(Error::with(cbb_core::en!("cannot read {}", path.display()), e)),
        };
        let mut st: State = serde_json::from_slice(&data).context(cbb_core::en!("{} is damaged", path.display()))?;
        if st.version != 1 {
            return Err(Error::msg(cbb_core::en!("{} is of unknown version {}", path.display(), st.version)));
        }
        st.unseal().map_err(|e| e.context(path.display().to_string()))?;
        if st.key.len() != 32 {
            return Err(Error::msg(cbb_core::en!("{} is damaged: the key is not 32 bytes", path.display())));
        }
        if st.psk.len() != 32 {
            return Err(Error::msg(cbb_core::en!("{} is damaged: the preshared key is not 32 bytes", path.display())));
        }
        if [&st.serving, &st.next].iter().any(|k| !k.is_empty() && k.len() != 32) {
            return Err(Error::msg(cbb_core::en!("{} is damaged: a hub's key is not 32 bytes", path.display())));
        }
        // A key from the file is sealed when the device has the hardware.
        if st.key_tpm.is_none() && st.key_se.is_none() && st.seal()? {
            st.save(dir)?;
        }
        Ok(Some(st))
    }

    /// The offer of the hub `device`, if this member keeps one.
    pub fn hub(&self, device: &str) -> Option<&Hub> {
        self.hubs.iter().find(|h| h.device == device)
    }

    /// The offers this member tries, in the group's order of hubs `order`:
    /// those of hubs in the order, with an address, each hub that gave its
    /// key for the next period once more with that key, right after.
    pub fn hubs_to_try(&self, order: &[String]) -> Vec<Hub> {
        let mut hubs: Vec<&Hub> = self.hubs.iter().filter(|h| order.contains(&h.device) && h.reachable()).collect();
        hubs.sort_by_key(|h| order.iter().position(|d| *d == h.device));
        let mut out = Vec::new();
        for h in hubs {
            out.push(h.clone());
            if !h.next.is_empty() {
                out.push(h.with_next());
            }
        }
        out
    }

    /// Writes dir/tunnel.json, readable only by its owner.
    pub fn save(&mut self, dir: &Path) -> Result<()> {
        self.seal()?;
        let mut f = self.clone();
        for (key, tpm, se, _) in f.slots() {
            if tpm.is_some() || se.is_some() {
                key.clear();
            }
        }
        let data = serde_json::to_vec_pretty(&f).context(cbb_core::en!("cannot encode the tunnel state"))?;
        files::write_atomic(&dir.join(FILE_NAME), &data, 0o600)
    }

    /// Removes dir/tunnel.json, if there is one.
    pub fn remove(dir: &Path) -> Result<()> {
        let path = dir.join(FILE_NAME);
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                Err(Error::with(cbb_core::en!("cannot remove {}", path.display()), e))
            }
            _ => Ok(()),
        }
    }

    fn secret(&self) -> StaticSecret {
        let mut k = [0u8; 32];
        k.copy_from_slice(&self.key);
        StaticSecret::from(k)
    }

    /// The device's public key, which its hellos offer the hub.
    pub fn public_key(&self) -> Vec<u8> {
        PublicKey::from(&self.secret()).as_bytes().to_vec()
    }

    /// The device's own private key, with which it registers with its
    /// relay.
    pub fn private_key(&self) -> Result<[u8; 32]> {
        key32(&self.key)
    }

    /// The key the hub serves its clients with: the period's, else its own.
    pub fn serving_key(&self) -> Result<[u8; 32]> {
        key32(if self.serving.len() == 32 { &self.serving } else { &self.key })
    }

    /// The public key of the hub's next period, empty for none.
    pub fn next_public(&self) -> Vec<u8> {
        public_of(&self.next)
    }

    /// Whether pub is one of this device's public keys.
    pub(crate) fn own_key(&self, public: &[u8]) -> bool {
        [&self.key, &self.serving, &self.next].iter().any(|k| !k.is_empty() && public_of(k) == public)
    }

    /// The addresses the hub gives its clients: its own, then its
    /// forwarder's, which they try last.
    pub fn hub_endpoints(&self) -> Vec<SocketAddr> {
        let mut eps = self.endpoints.clone();
        if let Some(f) = &self.forwarder
            && !eps.contains(&f.endpoint)
        {
            eps.push(f.endpoint);
        }
        eps
    }

    /// The offers this member tries, as hubs_to_try, on a hub only those of
    /// the hubs above self in the group's order (Go's hubsToTry).
    pub fn hubs_above(&self, order: &[String], me: &str) -> Vec<Hub> {
        let limit = if self.is_hub { order.iter().position(|d| d == me).unwrap_or(order.len()) } else { order.len() };
        let above: Vec<String> = order.iter().take(limit).filter(|d| *d != me).cloned().collect();
        self.hubs_to_try(&above)
    }

    /// The hub's clients as the running hub takes them.
    pub fn peers(&self) -> Result<Vec<crate::hub::Peer>> {
        self.members
            .iter()
            .map(|m| {
                let addr =
                    addr(&m.device).ok_or_else(|| Error::msg(cbb_core::en!("{} is not a device ID", m.device)))?;
                let key: [u8; 32] =
                    m.key.as_slice().try_into().context(cbb_core::en!("a client's key is not 32 bytes"))?;
                let psk: [u8; 32] =
                    m.psk.as_slice().try_into().context(cbb_core::en!("a client's preshared key is not 32 bytes"))?;
                if self.own_key(&key) {
                    return Err(Error::msg(cbb_core::en!("a client has the hub's key")));
                }
                Ok(crate::hub::Peer { key, psk, older_psks: Vec::new(), addr, until: None, source: None })
            })
            .collect()
    }

    /// Adds or updates the client device with the key and preshared key it
    /// offered and the chain it presented, as Go's State.Admit, and returns
    /// the client as the hub keeps it and whether the state changed. An
    /// empty psk keeps the client's, or makes one for a new key.
    pub fn admit(&mut self, device: &str, public: &[u8], psk: &[u8], chain: Vec<Vec<u8>>) -> Result<(Member, bool)> {
        addr(device).ok_or_else(|| Error::msg(cbb_core::en!("{} is not a device ID", device)))?;
        if chain.is_empty() {
            return Err(Error::msg(cbb_core::en!("a client without a certificate")));
        }
        if public.len() != 32 || public.iter().all(|&b| b == 0) || self.own_key(public) {
            return Err(Error::msg(cbb_core::en!("a client offered no key or the hub's own")));
        }
        if !psk.is_empty() && psk.len() != 32 {
            return Err(Error::msg(cbb_core::en!("a client offered a preshared key that is not 32 bytes")));
        }
        let psk = if psk.iter().all(|&b| b == 0) { &[][..] } else { psk };
        let i = self.members.iter().position(|m| m.device == device);
        if let Some(o) = self.members.iter().enumerate().find(|(j, m)| Some(*j) != i && m.key == public) {
            return Err(Error::msg(cbb_core::en!("{} offered the key of {}", device, o.1.device)));
        }
        if let Some(i) = i {
            let c = &mut self.members[i];
            if c.key == public && (psk.is_empty() || cbb_core::secret::ct_eq(&c.psk, psk)) && c.chain == chain {
                return Ok((c.clone(), false));
            }
            if !psk.is_empty() {
                c.psk = psk.to_vec();
            } else if c.key != public {
                c.psk = random_key()?;
            }
            c.key = public.to_vec();
            c.chain = chain;
            return Ok((c.clone(), true));
        }
        if self.members.len() >= MAX_MEMBERS {
            return Err(Error::msg(cbb_core::en!("the hub has too many clients")));
        }
        let psk = if psk.is_empty() { random_key()? } else { psk.to_vec() };
        let c = Member { device: device.to_string(), key: public.to_vec(), psk, chain };
        self.members.push(c.clone());
        Ok((c, true))
    }

    /// Adds a client another hub shared or handed over, with its key and
    /// preshared key and no chain yet, as Go's State.Take: a client this hub
    /// met itself stays as it is. Returns whether the state changed.
    pub fn take(&mut self, device: &str, public: &[u8], psk: &[u8]) -> Result<bool> {
        addr(device).ok_or_else(|| Error::msg(cbb_core::en!("{} is not a device ID", device)))?;
        let zero = |k: &[u8]| k.len() != 32 || k.iter().all(|&b| b == 0);
        if zero(public) || zero(psk) {
            return Err(Error::msg(cbb_core::en!("a client without a key")));
        }
        if self.own_key(public) {
            return Err(Error::msg(cbb_core::en!("{} has the hub's own key", device)));
        }
        let mut i = None;
        for (j, o) in self.members.iter().enumerate() {
            if o.device == device {
                i = Some(j);
            } else if o.key == public {
                return Err(Error::msg(cbb_core::en!("{} has the key of {}", device, o.device)));
            }
        }
        if let Some(i) = i {
            let c = &mut self.members[i];
            if !c.chain.is_empty() || c.key == public && cbb_core::secret::ct_eq(&c.psk, psk) {
                return Ok(false);
            }
            (c.key, c.psk) = (public.to_vec(), psk.to_vec());
            return Ok(true);
        }
        if self.members.len() >= MAX_MEMBERS {
            return Err(Error::msg(cbb_core::en!("the hub has too many clients")));
        }
        self.members.push(Member {
            device: device.to_string(),
            key: public.to_vec(),
            psk: psk.to_vec(),
            chain: Vec::new(),
        });
        Ok(true)
    }

    /// Keeps the offer of a hub in place of its earlier one, as Go's
    /// State.SetHub; returns whether the state changed.
    pub fn set_hub(&mut self, h: Hub) -> Result<bool> {
        if self.own_key(&h.key) || !h.next.is_empty() && self.own_key(&h.next) {
            return Err(Error::msg(cbb_core::en!("the hub offered this device's own key")));
        }
        let full = self.hubs.len() >= MAX_MEMBERS;
        match self.hubs.iter_mut().find(|o| o.device == h.device) {
            Some(o) if *o == h => Ok(false),
            Some(o) => {
                *o = h;
                Ok(true)
            }
            None if full => Err(Error::msg(cbb_core::en!("too many hubs"))),
            None => {
                self.hubs.push(h);
                Ok(true)
            }
        }
    }

    /// Forgets the offers of the hubs keep refuses and returns their
    /// devices.
    pub fn forget_hubs(&mut self, keep: &dyn Fn(&Hub) -> bool) -> Vec<String> {
        let mut gone = Vec::new();
        self.hubs.retain(|h| {
            let k = keep(h);
            if !k {
                gone.push(h.device.clone());
            }
            k
        });
        gone
    }

    /// Brings the hub's key for its clients up to the period tagged period
    /// (docs/protocol.md, section 11, "The hub's key"). The hub always holds
    /// the next key, with the AmneziaWG settings and the VLESS user ID that
    /// go with it, which its offers give its clients ahead of time; it
    /// serves with them as soon as a period it serves with no key for has
    /// come, once ahead_ms have passed since it made them, so that the
    /// forwarder sees each period with keys and settings of its own. It
    /// returns whether the state must be saved and the offers given again,
    /// and whether the hub must start again with the new key; until the
    /// first period, and in a group without server credentials, it serves
    /// with the key its hello offers.
    pub fn rotate(&mut self, period: &str, now_ms: i64, ahead_ms: i64) -> Result<(bool, bool)> {
        if !self.is_hub || period.is_empty() {
            return Ok((false, false));
        }
        let (mut changed, mut switched) = (false, false);
        if !self.next.is_empty() && period != self.serving_for && now_ms >= self.next_at_ms {
            self.serving = std::mem::take(&mut self.next);
            self.serving_tpm = self.next_tpm.take();
            self.serving_se = self.next_se.take();
            self.sealed_for[1] = std::mem::take(&mut self.sealed_for[2]);
            self.serving_for = period.to_string();
            self.next_for.clear();
            self.next_at_ms = 0;
            if self.obfuscation.is_some()
                && let Some(o) = self.next_obfuscation.take()
            {
                self.obfuscation = Some(o);
            }
            if let Some(f) = self.forwarder.as_mut().filter(|f| !f.vless_id.is_empty())
                && !self.next_vless_id.is_empty()
            {
                f.vless_id = std::mem::take(&mut self.next_vless_id);
                // The way the forwarder's answer gives for the new ID, which
                // the clients already hold; the answer replaces it if not.
                f.vless = f.vless.as_ref().and_then(|v| cbb_core::vless::with_id(v, &f.vless_id));
            }
            (changed, switched) = (true, true);
        }
        if self.next.is_empty() {
            self.next =
                random_key().map_err(|e| e.context(cbb_core::en!("making the hub's key for the next period")))?;
            (self.next_tpm, self.next_se) = (None, None);
            self.sealed_for[2] = Vec::new();
            self.next_for = period.to_string();
            self.next_at_ms = now_ms.saturating_add(ahead_ms);
            (self.next_obfuscation, self.next_vless_id) = (None, String::new());
            changed = true;
        }
        // The next settings follow the hub's: made when it hides its tunnel
        // or has VLESS, dropped when it no longer does.
        if self.obfuscation.is_some() != self.next_obfuscation.is_some() {
            self.next_obfuscation = match self.obfuscation {
                Some(_) => {
                    Some(new_obfuscation().map_err(|e| e.context(cbb_core::en!("making the hub's next obfuscation")))?)
                }
                None => None,
            };
            changed = true;
        }
        let vless = self.forwarder.as_ref().is_some_and(|f| !f.vless_id.is_empty());
        if vless == self.next_vless_id.is_empty() {
            self.next_vless_id = if vless { new_vless_id() } else { String::new() };
            changed = true;
        }
        Ok((changed, switched))
    }

    /// Gives the hub's forwarder a new VLESS user ID in place of the one it
    /// has, with the way the forwarder's answer gives for it, and a next one
    /// that is neither; false when the hub has no VLESS.
    pub fn new_vless_id(&mut self) -> bool {
        let Some(f) = self.forwarder.as_mut().filter(|f| !f.vless_id.is_empty()) else { return false };
        let old = std::mem::replace(&mut f.vless_id, new_vless_id());
        f.vless = f.vless.as_ref().and_then(|v| cbb_core::vless::with_id(v, &f.vless_id));
        if !self.next_vless_id.is_empty() {
            self.next_vless_id = new_vless_id();
        }
        old != f.vless_id
    }

    /// The hub's VLESS settings for its next key, which its offers carry
    /// beside next_key; None without VLESS or before the forwarder answered.
    pub fn next_vless(&self) -> Option<serde_json::Value> {
        if self.next.is_empty() || self.next_vless_id.is_empty() {
            return None;
        }
        let f = self.forwarder.as_ref().filter(|f| !f.vless_id.is_empty())?;
        cbb_core::vless::with_id(f.vless.as_ref()?, &self.next_vless_id)
    }

    /// The hub's AmneziaWG settings for its next key; None without them.
    pub fn next_obfuscation(&self) -> Option<serde_json::Value> {
        self.next_obfuscation.clone().filter(|_| !self.next.is_empty() && self.obfuscation.is_some())
    }

    /// Forgets the hub's keys for the server credentials' periods, once
    /// it is no hub.
    pub fn clear_periods(&mut self) {
        for (key, tpm, se, sealed_for) in self.slots().into_iter().skip(1) {
            (*key, *tpm, *se, *sealed_for) = (Vec::new(), None, None, Vec::new());
        }
        self.serving_for.clear();
        self.next_for.clear();
        self.next_at_ms = 0;
        (self.next_obfuscation, self.next_vless_id) = (None, String::new());
    }

    /// Forgets the clients keep refuses and returns their devices.
    pub fn prune(&mut self, keep: &dyn Fn(&Member) -> bool) -> Vec<String> {
        let mut gone = Vec::new();
        self.members.retain(|m| {
            let k = keep(m);
            if !k {
                gone.push(m.device.clone());
            }
            k
        });
        gone
    }
}

/// A key of 32 bytes, or an error for a damaged one: a key is never
/// replaced by zeros.
pub(crate) fn key32(k: &[u8]) -> Result<[u8; 32]> {
    k.try_into().map_err(|_| Error::msg(cbb_core::en!("the tunnel's key is damaged: it is not 32 bytes")))
}

/// The public key of a private key.
pub fn public_key_of(key: &[u8; 32]) -> Vec<u8> {
    public_of(key)
}

/// The public key of a private key, empty for none.
pub(crate) fn public_of(key: &[u8]) -> Vec<u8> {
    match <[u8; 32]>::try_from(key) {
        Ok(k) => PublicKey::from(&StaticSecret::from(k)).as_bytes().to_vec(),
        Err(_) => Vec::new(),
    }
}

/// The clients a hub keeps at most, as Go's.
const MAX_MEMBERS: usize = 256;

/// A new tunnel key, which a phone's app keeps (ffi/).
pub fn new_key() -> Result<Vec<u8>> {
    random_key()
}

/// New AmneziaWG settings for a hub, as the offers carry them.
pub fn new_obfuscation() -> Result<serde_json::Value> {
    Ok(crate::awg::Obfuscation::random()?.to_value())
}

/// A new VLESS user ID for a hub, a random UUID as internal/tunnel's
/// NewVLESSID makes it.
pub fn new_vless_id() -> String {
    crate::vless::random_uuid()
}

/// A random port of the dynamic range, where a link's connections start.
fn first_port() -> u16 {
    let mut b = [0u8; 2];
    let _ = getrandom::fill(&mut b);
    49152 + u16::from_le_bytes(b) % (u16::MAX - 49152)
}

/// 32 random bytes, for a key.
fn random_key() -> Result<Vec<u8>> {
    let mut key = vec![0u8; 32];
    getrandom::fill(&mut key)
        .map_err(|_| Error::msg(cbb_core::en!("cannot make a key: the system has no randomness")))?;
    Ok(key)
}

/// Checks the offer of the hub `from` and returns what this member keeps of
/// it: with AmneziaWG's settings (src/awg.rs) and the way over VLESS with
/// XHTTP (src/vless.rs), if it has them; an older forwarder's REALITY is
/// refused.
pub fn hub_from_offer(from: &DeviceId, o: &TunnelOffer) -> Result<Hub> {
    if let Some(v) = &o.vless {
        crate::vless::check_offer(v)?;
    }
    if let Some(v) = &o.obfuscation {
        crate::awg::Obfuscation::from_offer(v)?;
    }
    if o.next_key.is_empty() && (o.next_obfuscation.is_some() || o.next_vless.is_some()) {
        return Err(Error::msg(cbb_core::en!("the hub's offer has settings for its next key without the key")));
    }
    if let Some(v) = &o.next_vless {
        if o.vless.is_none() {
            return Err(Error::msg(cbb_core::en!("the hub's offer has VLESS for its next key alone")));
        }
        crate::vless::check_offer(v)?;
    }
    if let Some(v) = &o.next_obfuscation {
        if o.obfuscation.is_none() {
            return Err(Error::msg(cbb_core::en!("the hub's offer has obfuscation for its next key alone")));
        }
        crate::awg::Obfuscation::from_offer(v)?;
    }
    if o.hub_key.len() != 32 || o.psk.len() != 32 || !o.next_key.is_empty() && o.next_key.len() != 32 {
        return Err(Error::msg(cbb_core::en!("the hub's offer does not have 32-byte keys")));
    }
    // As in Go: a key of zeros is no key.
    if o.hub_key.iter().all(|&b| b == 0) || o.psk.iter().all(|&b| b == 0) {
        return Err(Error::msg(cbb_core::en!("the hub's offer has a key of zeros")));
    }
    if o.endpoints.len() > MAX_ENDPOINTS {
        return Err(Error::msg(cbb_core::en!("the hub's offer has more than {} addresses", MAX_ENDPOINTS)));
    }
    let endpoints = o
        .endpoints
        .iter()
        .map(|e| match e.parse::<SocketAddr>() {
            Ok(a) if a.port() != 0 => Ok(a),
            _ => Err(Error::msg(cbb_core::en!("the hub's offer has a bad address {}", format!("{:?}", e)))),
        })
        .collect::<Result<Vec<_>>>()?;
    addr(from.as_str()).ok_or_else(|| Error::msg(cbb_core::en!("{} is not a device ID", from)))?;
    Ok(Hub {
        device: from.to_string(),
        key: o.hub_key.clone(),
        psk: o.psk.clone(),
        endpoints,
        next: o.next_key.clone(),
        obfuscation: o.obfuscation.clone(),
        vless: o.vless.clone(),
        next_obfuscation: o.next_obfuscation.clone(),
        next_vless: o.next_vless.clone(),
        faces: Vec::new(),
    })
}

/// The tunnel address of a device: fd00:cbb::/32 followed by the first 96
/// bits of its ID (32 lowercase hex characters).
pub fn addr(id: &str) -> Option<Ipv6Addr> {
    crate::tunnel_addr(id)
}

/// The running link to the hub. Dropping it stops it.
pub struct Link {
    port: u16,
    /// The way over VLESS, which the pump's thread sends to; it stops
    /// after that thread.
    _vless: Option<crate::vless::Client>,
    stop: Arc<AtomicBool>,
    answered: Arc<AtomicBool>,
    /// The endpoint the app asked for, which the pump's thread takes.
    wanted: Arc<Mutex<Option<SocketAddr>>>,
    /// The hub is reached over VLESS alone, which has only the one way.
    vless_only: bool,
    thread: Option<JoinHandle<()>>,
}

impl Link {
    /// Starts the link of this device (me) to the hub.
    pub fn start(st: &State, hub: &Hub, me: &DeviceId, log: Arc<dyn Fn(&str) + Send + Sync>) -> Result<Link> {
        let own = addr(me.as_str()).ok_or_else(|| Error::msg(cbb_core::en!("{} is not a device ID", me)))?;
        let peer = addr(&hub.device).ok_or_else(|| Error::msg(cbb_core::en!("{} is not a device ID", hub.device)))?;
        Link::start_at(st, hub, own, peer, log)
    }

    /// Starts a link with the tunnel addresses given: own, this device's,
    /// and peer, the hub's, as the blind relay gives them.
    pub fn start_at(
        st: &State,
        hub: &Hub,
        own: Ipv6Addr,
        peer: Ipv6Addr,
        log: Arc<dyn Fn(&str) + Send + Sync>,
    ) -> Result<Link> {
        let hub_key: [u8; 32] =
            hub.key.as_slice().try_into().context(cbb_core::en!("the hub's key is not 32 bytes"))?;
        let psk: [u8; 32] =
            hub.psk.as_slice().try_into().context(cbb_core::en!("the tunnel's preshared key is not 32 bytes"))?;
        Link::start_with(st.secret(), hub_key, psk, hub, own, peer, log)
    }

    /// Starts a link of this device (me) to the hub on the records of 0.6,
    /// with this device's own key toward that hub (`hubkey::key_for`) and
    /// one of the pre-shared keys of its connections with it. `hub` is one
    /// way of `Hub::ways`: the endpoints under one key of the hub's.
    pub fn start_toward(
        secret: [u8; 32],
        psk: [u8; 32],
        hub: &Hub,
        me: &cbb_core::records::DeviceId,
        log: Arc<dyn Fn(&str) + Send + Sync>,
    ) -> Result<Link> {
        let own = crate::tunnel_addr(&cbb_core::bytes::hex(&me.0))
            .ok_or_else(|| Error::msg(cbb_core::en!("this device's ID gives no tunnel address")))?;
        let peer = addr(&hub.device).ok_or_else(|| Error::msg(cbb_core::en!("{} is not a device ID", hub.device)))?;
        let hub_key: [u8; 32] =
            hub.key.as_slice().try_into().context(cbb_core::en!("the hub's key is not 32 bytes"))?;
        Link::start_with(StaticSecret::from(secret), hub_key, psk, hub, own, peer, log)
    }

    fn start_with(
        secret: StaticSecret,
        hub_key: [u8; 32],
        psk: [u8; 32],
        hub: &Hub,
        own: Ipv6Addr,
        peer: Ipv6Addr,
        log: Arc<dyn Fn(&str) + Send + Sync>,
    ) -> Result<Link> {
        if !hub.reachable() {
            return Err(Error::msg(cbb_core::en!("the group's hub has no address away from home yet")));
        }
        // With VLESS, the hub's addresses are tried over UDP only when its
        // tunnel is hidden with AmneziaWG, and VLESS after them, or first
        // when it reached the hub the last time.
        // A host whose web carries VLESS has no other way to the internet
        // (D-146): the hub's own addresses are out of its reach.
        let host_web = crate::vless::host_web();
        if host_web && hub.vless.is_none() {
            return Err(Error::msg(cbb_core::en!(
                "the group's hub has no way through a forwarder over VLESS, the only one this device has"
            )));
        }
        // A way over VLESS that cannot start, as where the system gives no
        // CA certificates, leaves the hub's addresses over UDP, unless it
        // is the only way this device has.
        let vless = match &hub.vless {
            Some(v) => match crate::vless::Client::start(v, log.clone()) {
                Ok(c) => Some(c),
                Err(e) if host_web || hub.endpoints.is_empty() => return Err(e),
                Err(e) => {
                    log(&cbb_core::said!(
                        "cbb: the way over VLESS to the hub does not start ({}); the hub's addresses over UDP are tried alone",
                        e.for_log()
                    ));
                    None
                }
            },
            None => None,
        };
        let vless_only = vless.is_some() && (hub.obfuscation.is_none() || host_web);
        let mut endpoints = if vless_only { Vec::new() } else { hub.endpoints.clone() };
        // In tests, CBB_TEST_DEAD_UDP stands for a network that lets no UDP
        // through: the hub's addresses become one that never answers.
        if let Some(dead) = crate::testbuild::env("CBB_TEST_DEAD_UDP").and_then(|v| v.parse::<SocketAddr>().ok()) {
            endpoints.iter_mut().for_each(|e| *e = dead);
        }
        let vless_at = vless.as_ref().map(|v| v.addr());
        if let Some(at) = vless_at {
            if VLESS_FIRST.lock().unwrap().contains(&hub.device) {
                endpoints.insert(0, at);
            } else {
                endpoints.push(at);
            }
        }
        start_with_next(&hub.device, &mut endpoints, vless_at);
        let ln = TcpListener::bind("127.0.0.1:0").context(cbb_core::en!("cannot open the tunnel's local port"))?;
        ln.set_nonblocking(true).context(cbb_core::en!("cannot open the tunnel's local port"))?;
        let port = ln.local_addr().context(cbb_core::en!("cannot open the tunnel's local port"))?.port();

        let public = PublicKey::from(&secret);
        let awg = match &hub.obfuscation {
            Some(v) => Some(crate::awg::Awg::new(crate::awg::Obfuscation::from_offer(v)?, &hub_key, public.as_bytes())),
            None => None,
        };
        let limiter = Arc::new(RateLimiter::new(&public, HANDSHAKE_RATE_LIMIT));
        let tunn = Tunn::new(
            secret,
            PublicKey::from(hub_key),
            Some(psk),
            Some(KEEPALIVE),
            IndexTable::from_os_rng(),
            limiter.clone(),
        );
        #[cfg(test)]
        let tunn = tests::with_test_timers(tunn);
        let stop = Arc::new(AtomicBool::new(false));
        let answered = Arc::new(AtomicBool::new(false));
        let wanted = Arc::new(Mutex::new(None));
        let mut pump = Pump::new(tunn, limiter, endpoints, ln, own, peer, answered.clone(), log)?;
        pump.awg = awg;
        pump.vless = vless_at.map(|at| (hub.device.clone(), at));
        pump.hub = hub.device.clone();
        pump.wanted = wanted.clone();
        let thread = {
            let stop = stop.clone();
            std::thread::spawn(move || pump.run(&stop))
        };
        Ok(Link { port, _vless: vless, stop, answered, wanted, vless_only, thread: Some(thread) })
    }

    /// Points the link at another of the hub's endpoints, for example when
    /// the one in use does not answer; one the offer did not name is tried
    /// with them. Over VLESS alone there is only
    /// the one way, and it does nothing.
    pub fn set_endpoint(&self, at: SocketAddr) {
        if !self.vless_only {
            *self.wanted.lock().unwrap() = Some(at);
        }
    }

    /// The local port that leads to the hub's member port.
    pub fn local(&self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], self.port))
    }

    /// Reports whether the hub has answered through the tunnel.
    pub fn answered(&self) -> bool {
        self.answered.load(Ordering::SeqCst)
    }

    /// What answered reads, for a watch on another thread.
    pub fn answered_flag(&self) -> Arc<AtomicBool> {
        self.answered.clone()
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The IP packets between smoltcp and the tunnel.
#[derive(Default)]
pub(crate) struct Queues {
    pub(crate) rx: VecDeque<Vec<u8>>,
    pub(crate) tx: VecDeque<Vec<u8>>,
}

pub(crate) struct Rx(Vec<u8>);
pub(crate) struct Tx<'a>(&'a mut VecDeque<Vec<u8>>);

impl RxToken for Rx {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}

impl TxToken for Tx<'_> {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let mut buf = vec![0u8; len];
        let r = f(&mut buf);
        self.0.push_back(buf);
        r
    }
}

impl Device for Queues {
    type RxToken<'a> = Rx;
    type TxToken<'a> = Tx<'a>;

    fn receive(&mut self, _: smoltcp::time::Instant) -> Option<(Rx, Tx<'_>)> {
        let p = self.rx.pop_front()?;
        Some((Rx(p), Tx(&mut self.tx)))
    }

    fn transmit(&mut self, _: smoltcp::time::Instant) -> Option<Tx<'_>> {
        Some(Tx(&mut self.tx))
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut c = DeviceCapabilities::default();
        c.medium = Medium::Ip;
        c.max_transmission_unit = MTU;
        c
    }
}

/// One connection between a local TCP socket and one of smoltcp's.
pub(crate) struct Bridge {
    pub(crate) local: TcpStream,
    pub(crate) handle: SocketHandle,
    /// Read from the local side, not yet taken by smoltcp.
    pub(crate) up: Vec<u8>,
    /// From the tunnel, not yet written to the local side.
    pub(crate) down: Vec<u8>,
    pub(crate) local_eof: bool,
    /// The local side broke: the connection is aborted, and the bridge
    /// waits from then for smoltcp to send its reset.
    pub(crate) ending: Option<Instant>,
    pub(crate) done: bool,
    /// Since when the local side has ended and the client has taken
    /// nothing more: the client takes the rest and closes its half within
    /// CLOSE_WAIT, or the connection is cut.
    pub(crate) closed_at: Option<Instant>,
}

/// How long a client may take nothing of a connection the local side
/// ended, nor close its half.
pub(crate) const CLOSE_WAIT: Duration = Duration::from_secs(10);

struct Pump {
    tunn: Tunn,
    limiter: Arc<RateLimiter>,
    endpoints: Vec<SocketAddr>,
    current: usize,
    /// When the link started at the current endpoint, last heard the hub or
    /// began a rekey.
    since: Instant,
    /// Whether the session was active when the link last looked.
    active: bool,
    udp: UdpSocket,
    ln: TcpListener,
    iface: Interface,
    dev: Queues,
    sockets: SocketSet<'static>,
    bridges: Vec<Bridge>,
    peer: Ipv6Addr,
    next_port: u16,
    answered: Arc<AtomicBool>,
    log: Arc<dyn Fn(&str) + Send + Sync>,
    said: bool,
    /// AmneziaWG around the messages, for a hub that hides its tunnel.
    awg: Option<crate::awg::Awg>,
    /// The hub and the local address of its way over VLESS, if it has one.
    vless: Option<(String, SocketAddr)>,
    /// The hub's device ID.
    hub: String,
    /// The endpoint the app asked for (Link::set_endpoint).
    wanted: Arc<Mutex<Option<SocketAddr>>>,
}

/// A UDP socket of the endpoint's family.
fn udp_for(ep: &SocketAddr) -> Result<UdpSocket> {
    let any: SocketAddr = if ep.is_ipv4() { "0.0.0.0:0".parse().unwrap() } else { "[::]:0".parse().unwrap() };
    let s = UdpSocket::bind(any).context(cbb_core::en!("cannot open the tunnel's UDP socket"))?;
    s.set_nonblocking(true).context(cbb_core::en!("cannot open the tunnel's UDP socket"))?;
    Ok(s)
}

pub(crate) fn now() -> smoltcp::time::Instant {
    smoltcp::time::Instant::now()
}

impl Pump {
    #[allow(clippy::too_many_arguments)]
    fn new(
        tunn: Tunn,
        limiter: Arc<RateLimiter>,
        endpoints: Vec<SocketAddr>,
        ln: TcpListener,
        own: Ipv6Addr,
        peer: Ipv6Addr,
        answered: Arc<AtomicBool>,
        log: Arc<dyn Fn(&str) + Send + Sync>,
    ) -> Result<Pump> {
        let udp = udp_for(&endpoints[0])?;
        let mut dev = Queues::default();
        let mut iface = Interface::new(Config::new(HardwareAddress::Ip), &mut dev, now());
        // The hub's address is in the same /32, so it is reached directly.
        iface.update_ip_addrs(|a| {
            let _ = a.push(IpCidr::new(IpAddress::Ipv6(own), 32));
        });
        Ok(Pump {
            tunn,
            limiter,
            endpoints,
            current: 0,
            since: Instant::now(),
            active: false,
            udp,
            ln,
            iface,
            dev,
            sockets: SocketSet::new(Vec::new()),
            bridges: Vec::new(),
            peer,
            // A random first port: a link that starts again, as after a
            // restart or when the hub moved, would otherwise reuse the ports
            // of the last one, whose connections the hub's TCP may still
            // hold, and its SYNs would go unanswered.
            next_port: first_port(),
            answered,
            log,
            said: false,
            awg: None,
            vless: None,
            hub: String::new(),
            wanted: Arc::new(Mutex::new(None)),
        })
    }

    fn run(&mut self, stop: &AtomicBool) {
        // Start the handshake at once, so the first dial does not wait for it.
        if let Some(p) = self.tunn.format_handshake_initiation(false) {
            self.send(Packet::from(gotatun::packet::WgKind::from(p)).as_ref());
        }
        while !stop.load(Ordering::SeqCst) {
            let busy = self.step();
            if !busy {
                self.wait();
            }
        }
        for b in &self.bridges {
            let _ = b.local.shutdown(Shutdown::Both);
        }
        let vless_at = self.vless.as_ref().map(|(_, v)| *v);
        note_next(&self.hub, &self.endpoints, self.current, vless_at, self.answered.load(Ordering::SeqCst));
    }

    /// Does what can be done now; reports whether anything moved.
    fn step(&mut self) -> bool {
        let mut busy = false;
        self.accept();
        busy |= self.receive();
        if let Ok(Some(p)) = self.tunn.update_timers() {
            self.send(Packet::from(p).as_ref());
        }
        let wanted = self.wanted.lock().unwrap().take();
        if let Some(at) = wanted {
            let i = match self.endpoints.iter().position(|e| *e == at) {
                Some(i) => i,
                None => {
                    self.endpoints.push(at);
                    self.endpoints.len() - 1
                }
            };
            self.use_endpoint(i);
        }
        self.next_endpoint();
        busy |= self.bridge();
        self.iface.poll(now(), &mut self.dev, &mut self.sockets);
        busy |= self.bridge();
        busy |= self.transmit();
        busy
    }

    fn send(&mut self, data: &[u8]) {
        match self.awg.as_mut().map(|a| a.outgoing(data)) {
            Some(datagrams) => {
                for d in datagrams {
                    self.send_datagram(&d);
                }
            }
            None => self.send_datagram(data),
        }
    }

    fn send_datagram(&mut self, data: &[u8]) {
        let ep = self.endpoints[self.current];
        if let Err(e) = self.udp.send_to(data, ep)
            && !self.said
        {
            (self.log)(&cbb_core::said!("cbb: sending to the hub at {ep}: {e}"));
            self.said = true;
        }
    }

    /// Notes that the hub answered, and through which way.
    fn answer(&mut self) {
        self.since = Instant::now();
        if self.answered.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Some((hub, at)) = &self.vless {
            let mut first = VLESS_FIRST.lock().unwrap();
            first.retain(|h| h != hub);
            if self.endpoints[self.current] == *at {
                first.push(hub.clone());
            }
        }
    }

    /// Tries the next endpoint while the hub does not answer at this one.
    fn next_endpoint(&mut self) {
        if self.tunn.has_active_session() {
            self.active = true;
            return;
        }
        if std::mem::take(&mut self.active) {
            // The session is old enough for a rekey: its handshake gets
            // the whole wait at the endpoint that has worked.
            self.since = Instant::now();
        }
        if self.endpoints.len() < 2 || self.since.elapsed() < ENDPOINT_WAIT {
            return;
        }
        self.use_endpoint((self.current + 1) % self.endpoints.len());
    }

    /// Sends to the endpoint i from now on, starting with a handshake.
    fn use_endpoint(&mut self, i: usize) {
        let was = self.endpoints[self.current];
        self.current = i;
        self.since = Instant::now();
        let ep = self.endpoints[self.current];
        if was.is_ipv4() != ep.is_ipv4() {
            match udp_for(&ep) {
                Ok(s) => self.udp = s,
                Err(e) => (self.log)(&cbb_core::said!("cbb: {}", e.for_log())),
            }
        }
        if let Some(p) = self.tunn.format_handshake_initiation(true) {
            self.send(Packet::from(gotatun::packet::WgKind::from(p)).as_ref());
        }
    }

    fn accept(&mut self) {
        while let Ok((s, from)) = self.ln.accept() {
            // The port is on the loopback, where every local user may
            // connect: only this member's own user is let through, and only
            // so many at once.
            if self.bridges.len() >= MAX_BRIDGES || !own_user(&tcp_table(), from, self.ln.local_addr().ok()) {
                let _ = s.shutdown(Shutdown::Both);
                continue;
            }
            if s.set_nonblocking(true).is_err() {
                continue;
            }
            let _ = s.set_nodelay(true);
            let mut sock = tcp::Socket::new(
                tcp::SocketBuffer::new(vec![0; TCP_BUFFER]),
                tcp::SocketBuffer::new(vec![0; TCP_BUFFER]),
            );
            sock.set_nagle_enabled(false);
            set_tcp_timeouts(&mut sock);
            let port = self.next_port;
            self.next_port = if self.next_port == u16::MAX { 49152 } else { self.next_port + 1 };
            if sock.connect(self.iface.context(), (IpAddress::Ipv6(self.peer), MEMBER_PORT), port).is_err() {
                let _ = s.shutdown(Shutdown::Both);
                continue;
            }
            let handle = self.sockets.add(sock);
            self.bridges.push(Bridge {
                local: s,
                handle,
                up: Vec::new(),
                down: Vec::new(),
                local_eof: false,
                ending: None,
                done: false,
                closed_at: None,
            });
        }
    }

    /// Takes the datagrams from the hub through WireGuard.
    fn receive(&mut self) -> bool {
        let mut busy = false;
        let mut buf = BytesMut::zeroed(2048);
        loop {
            let (n, from) = match self.udp.recv_from(&mut buf) {
                Ok(r) => r,
                Err(_) => return busy,
            };
            busy = true;
            let packet = match self.awg.as_mut() {
                Some(a) => match a.incoming(&buf[..n]) {
                    Some(wg) => Packet::from_bytes(BytesMut::from(&wg[..])),
                    None => continue,
                },
                None => Packet::from_bytes(BytesMut::from(&buf[..n])),
            };
            let wg = match self.limiter.verify_packet(from, packet) {
                Ok(wg) => wg,
                Err(TunnResult::WriteToNetwork(p)) => {
                    self.send(Packet::from(p).as_ref());
                    continue;
                }
                Err(_) => continue,
            };
            match self.tunn.handle_incoming_packet(wg) {
                TunnResult::WriteToNetwork(p) => {
                    self.answer();
                    self.send(Packet::from(p).as_ref());
                    // A new session sends what waited for it.
                    let mut mtu = gotatun::tun::MtuWatcher::new(MTU as u16);
                    let queued: Vec<_> = self.tunn.get_queued_packets(&mut mtu).collect();
                    for p in queued {
                        self.send(Packet::from(p).as_ref());
                    }
                }
                TunnResult::WriteToTunnel(p) => {
                    self.answer();
                    let ip: &[u8] = p.as_ref();
                    // Only what comes from the hub's own address, as
                    // WireGuard's allowed IPs would have it.
                    if ip.len() >= 40 && ip[0] >> 4 == 6 && ip[8..24] == self.peer.octets() {
                        self.dev.rx.push_back(ip.to_vec());
                    }
                }
                TunnResult::Done | TunnResult::Err(_) => {}
            }
        }
    }

    /// Sends what smoltcp wrote through WireGuard.
    fn transmit(&mut self) -> bool {
        let mut busy = false;
        while let Some(ip) = self.dev.tx.pop_front() {
            busy = true;
            if let Some(p) = self.tunn.handle_outgoing_packet(Packet::from_bytes(BytesMut::from(&ip[..])), None) {
                self.send(Packet::from(p).as_ref());
            }
        }
        busy
    }

    /// Moves bytes between the local connections and smoltcp's sockets.
    fn bridge(&mut self) -> bool {
        let mut busy = false;
        let mut buf = [0u8; 16 << 10];
        for b in &mut self.bridges {
            busy |= move_bytes(b, self.sockets.get_mut::<tcp::Socket>(b.handle), &mut buf);
        }
        let sockets = &mut self.sockets;
        self.bridges.retain(|b| {
            if b.done {
                sockets.remove(b.handle);
            }
            !b.done
        });
        busy
    }

    /// Waits for a datagram, a local connection or byte, or smoltcp's next
    /// timer, at most MAX_POLL.
    fn wait(&mut self) {
        let delay = self.iface.poll_delay(now(), &self.sockets).map(|d| Duration::from_micros(d.total_micros()));
        let timeout = delay.map_or(MAX_POLL, |d| d.min(MAX_POLL));
        let mut socks = vec![(sys::raw(&self.udp), true, false), (sys::raw(&self.ln), true, false)];
        for b in &self.bridges {
            socks.push((sys::raw(&b.local), !b.local_eof && b.up.len() < TCP_BUFFER, !b.down.is_empty()));
        }
        sys::poll(&socks, timeout);
    }
}

/// Moves bytes between one local connection and its smoltcp socket, both
/// ways, and closes each side when the other ended; reports whether
/// anything moved.
pub(crate) fn move_bytes(b: &mut Bridge, s: &mut tcp::Socket, buf: &mut [u8]) -> bool {
    if let Some(since) = b.ending {
        // smoltcp forgets the far end once its reset went out; dropping the
        // socket before that would leave the far end holding the connection
        // until its timeout. A reset that cannot go out is given up on.
        b.done = s.remote_endpoint().is_none() || since.elapsed() >= RESET_WAIT;
        return false;
    }
    let mut busy = false;
    // Local to the hub.
    if !b.local_eof && b.up.len() < TCP_BUFFER {
        match b.local.read(buf) {
            Ok(0) => b.local_eof = true,
            Ok(n) => {
                b.up.extend_from_slice(&buf[..n]);
                busy = true;
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(_) => b.ending = Some(Instant::now()),
        }
    }
    if !b.up.is_empty()
        && s.can_send()
        && let Ok(n) = s.send_slice(&b.up)
    {
        b.up.drain(..n);
        busy |= n > 0;
        if n > 0 && b.closed_at.is_some() {
            b.closed_at = Some(Instant::now());
        }
    }
    if b.local_eof {
        b.closed_at.get_or_insert_with(Instant::now);
    }
    if b.local_eof && b.up.is_empty() && s.may_send() {
        s.close();
    }
    // A client that keeps its half open, acknowledging and answering the
    // keep-alives but never closing, holds the connection no longer.
    if b.closed_at.is_some_and(|t| t.elapsed() >= CLOSE_WAIT) {
        b.done = true;
    }
    // The hub to local.
    if b.down.len() < TCP_BUFFER
        && s.can_recv()
        && let Ok(n) = s.recv_slice(buf)
    {
        b.down.extend_from_slice(&buf[..n]);
        busy |= n > 0;
    }
    if !b.down.is_empty() {
        match b.local.write(&b.down) {
            Ok(n) => {
                b.down.drain(..n);
                busy |= n > 0;
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(_) => b.ending = Some(Instant::now()),
        }
    }
    if b.down.is_empty() && !s.may_recv() && !s.can_recv() && s.state() != tcp::State::SynSent {
        let _ = b.local.shutdown(Shutdown::Write);
        // Both sides are done: close, and drop the bridge once smoltcp has
        // sent the FIN. Aborting here would take the socket away before
        // its reset went out, and the far end would hold the connection
        // until its timeout.
        if !s.is_open() || matches!(s.state(), tcp::State::TimeWait) {
            b.done = true;
        } else if b.local_eof {
            s.close();
        }
    }
    if b.done || b.ending.is_some() {
        s.abort();
        let _ = b.local.shutdown(Shutdown::Both);
    }
    busy
}

/// The kernel's tables of TCP sockets, IPv4's then IPv6's, or "" where
/// there are none. A client on a dual-stack socket (Java's, on a system
/// with IPv6) that dials the loopback port is in IPv6's table, by its
/// IPv4-mapped address.
pub(crate) fn tcp_table() -> String {
    let mut t = std::fs::read_to_string("/proc/net/tcp").unwrap_or_default();
    t.push_str(&std::fs::read_to_string("/proc/net/tcp6").unwrap_or_default());
    t
}

/// Reports whether the socket at from, connected to the listener at to,
/// belongs to this process's user by table, the text of /proc/net/tcp and
/// /proc/net/tcp6.
/// Without the table (a system without /proc) it cannot tell and lets the
/// connection through.
pub(crate) fn own_user(table: &str, from: SocketAddr, to: Option<SocketAddr>) -> bool {
    let (SocketAddr::V4(from), Some(SocketAddr::V4(to))) = (from, to) else { return true };
    if table.is_empty() {
        return true;
    }
    // Addresses are written as the kernel holds them: the IPv4 address in
    // the host's byte order, the port in network order.
    let hex = |a: std::net::SocketAddrV4| format!("{:08X}:{:04X}", u32::from_ne_bytes(a.ip().octets()), a.port());
    // IPv6's table writes the address as four such words: here the
    // IPv4-mapped one, ::ffff:a.b.c.d.
    let hex6 = |a: std::net::SocketAddrV4| {
        let words: String = a
            .ip()
            .to_ipv6_mapped()
            .octets()
            .chunks(4)
            .map(|w| format!("{:08X}", u32::from_ne_bytes([w[0], w[1], w[2], w[3]])))
            .collect();
        format!("{words}:{:04X}", a.port())
    };
    let pairs = [(hex(from), hex(to)), (hex6(from), hex6(to))];
    let me = sys::euid();
    table.lines().any(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        f.len() > 7
            && pairs.iter().any(|(local, remote)| f[1] == local && f[2] == remote)
            && f[7].parse::<u32>().ok() == Some(me)
    })
}

/// The kernel's tables of UDP sockets, IPv4's then IPv6's, or "" where
/// there are none.
pub(crate) fn udp_table() -> String {
    let mut t = std::fs::read_to_string("/proc/net/udp").unwrap_or_default();
    t.push_str(&std::fs::read_to_string("/proc/net/udp6").unwrap_or_default());
    t
}

/// Reports whether the UDP socket that sent from `from`, a loopback
/// address, belongs to this process's user by table, the text of
/// /proc/net/udp and /proc/net/udp6: a socket bound to that address, or
/// to every address, at its port. Where the system has no such table, or
/// for another kind of address, it cannot tell and says yes.
pub(crate) fn own_udp(table: &str, from: SocketAddr) -> bool {
    let SocketAddr::V4(from) = from else { return true };
    if table.is_empty() {
        return true;
    }
    let port = format!(":{:04X}", from.port());
    let ip = format!("{:08X}", u32::from_ne_bytes(from.ip().octets()));
    let ip6: String = from
        .ip()
        .to_ipv6_mapped()
        .octets()
        .chunks(4)
        .map(|w| format!("{:08X}", u32::from_ne_bytes([w[0], w[1], w[2], w[3]])))
        .collect();
    let me = sys::euid();
    table.lines().any(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        f.len() > 7
            && f[1].strip_suffix(port.as_str()).is_some_and(|a| a == ip || a == ip6 || a.bytes().all(|b| b == b'0'))
            && f[7].parse::<u32>().ok() == Some(me)
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The keys a hub holds and those toward a hub show in a log as how
    /// many there are, never the keys.
    #[test]
    fn held_keys_show_as_counts() {
        let side = cbb_core::hubkey::HubSide { received: vec![[7; 32], [8; 32]], handshaked: vec![[9; 32]] };
        let held = Held::of([6; 32], &side);
        assert_eq!(format!("{held:?}"), "Held { received: 2, .. }");
        let toward = Toward { sent: vec![vec![7; 32]], ..Default::default() };
        assert_eq!(format!("{toward:?}"), "Toward { sent: 1, .. }");
    }

    /// A datagram's sender counts as this user's only by a socket of this
    /// user at its port, bound to its address or to every address.
    #[test]
    fn a_udp_sender_is_this_users_by_the_table() {
        let me = sys::euid();
        let other = me + 1;
        let from = SocketAddr::from(([127, 0, 0, 1], 51820));
        let head = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";
        let line = |local: &str, uid: u32| {
            format!("{head}   0: {local} 00000000:0000 07 00000000:00000000 00:00000000 00000000 {uid:5} 0 1 2\n")
        };
        assert!(own_udp(&line("0100007F:CA6C", me), from));
        assert!(own_udp(&line("00000000:CA6C", me), from));
        assert!(!own_udp(&line("0100007F:CA6C", other), from));
        assert!(!own_udp(&line("0100007F:CA6D", me), from));
        assert!(own_udp("", from), "no table: it cannot tell");
    }

    std::thread_local! {
        /// The session age at which the links this thread starts rekey.
        static REKEY_AFTER: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
    }

    /// Gives a link's WireGuard the rekey time a test set for its thread.
    pub(super) fn with_test_timers(mut tunn: Tunn) -> Tunn {
        if let Some(d) = REKEY_AFTER.get() {
            tunn.dangerously_set_timer_params(gotatun::noise::TimerParams {
                rekey_after_time: d..=d,
                ..Default::default()
            });
        }
        tunn
    }

    /// A session old enough for a rekey keeps the link at the endpoint
    /// where the hub answers: the rekey's handshake gets the whole wait
    /// there, as the way over VLESS must not be left for a blocked UDP
    /// every time WireGuard renews its keys.
    /// A way over VLESS that cannot start leaves the hub's addresses over
    /// UDP, and says why; with no address it is the error itself.
    #[test]
    fn a_way_over_vless_that_does_not_start_leaves_udp() {
        let st = State::new("g").unwrap();
        let me = DeviceId::parse("0123456789abcdef0123456789abcdef").unwrap();
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let hub = Hub {
            device: "fedcba98765432100123456789abcd0e".into(),
            key: PublicKey::from(&StaticSecret::from([7u8; 32])).as_bytes().to_vec(),
            psk: st.psk.clone(),
            endpoints: vec![udp.local_addr().unwrap()],
            obfuscation: Some(crate::awg::Obfuscation::random().unwrap().to_value()),
            vless: Some(serde_json::json!({"not": "a way"})),
            ..Default::default()
        };
        let said = Arc::new(Mutex::new(Vec::<String>::new()));
        let s = said.clone();
        let link = Link::start(&st, &hub, &me, Arc::new(move |l: &str| s.lock().unwrap().push(l.into()))).unwrap();
        assert!(
            said.lock().unwrap().iter().any(|l| l.contains("over UDP are tried alone")),
            "{:?}",
            said.lock().unwrap()
        );
        drop(link);
        let alone = Hub { endpoints: vec![], ..hub };
        assert!(Link::start(&st, &alone, &me, Arc::new(|_: &str| {})).is_err());
    }

    #[test]
    fn rekey_keeps_the_endpoint_that_works() {
        let st = State::new("g").unwrap();
        let me = DeviceId::parse("0123456789abcdef0123456789abcdef").unwrap();
        let mut raw = [0u8; 32];
        raw.copy_from_slice(&random_key().unwrap());
        let hub_secret = StaticSecret::from(raw);
        let hub_public = PublicKey::from(&hub_secret);
        let good = UdpSocket::bind("127.0.0.1:0").unwrap();
        good.set_read_timeout(Some(Duration::from_millis(100))).unwrap();
        let blocked = UdpSocket::bind("127.0.0.1:0").unwrap();
        blocked.set_nonblocking(true).unwrap();
        let hub = Hub {
            device: "fedcba98765432100123456789abcd0e".into(),
            key: hub_public.as_bytes().to_vec(),
            psk: st.psk.clone(),
            endpoints: vec![good.local_addr().unwrap(), blocked.local_addr().unwrap()],
            next: vec![],
            obfuscation: None,
            vless: None,
            ..Default::default()
        };
        // A rekey once the session is a little older than the wait at an
        // endpoint, which a link counted from its start counts as gone.
        REKEY_AFTER.set(Some(ENDPOINT_WAIT + Duration::from_secs(1)));
        let link = Link::start(&st, &hub, &me, Arc::new(|_: &str| {})).unwrap();
        REKEY_AFTER.set(None);

        let mut psk = [0u8; 32];
        psk.copy_from_slice(&st.psk);
        let limiter = Arc::new(RateLimiter::new(&hub_public, HANDSHAKE_RATE_LIMIT));
        let mut tunn = Tunn::new(
            hub_secret,
            PublicKey::from(&st.secret()),
            Some(psk),
            None,
            IndexTable::from_os_rng(),
            limiter.clone(),
        );
        let until = Instant::now() + ENDPOINT_WAIT + Duration::from_secs(6);
        let mut buf = [0u8; 2048];
        while Instant::now() < until {
            assert!(
                blocked.recv_from(&mut buf).is_err(),
                "the link left the endpoint that works when its session became old enough for a rekey"
            );
            let Ok((n, from)) = good.recv_from(&mut buf) else { continue };
            let Ok(wg) = limiter.verify_packet(from, Packet::from_bytes(BytesMut::from(&buf[..n]))) else {
                continue;
            };
            if let TunnResult::WriteToNetwork(p) = tunn.handle_incoming_packet(wg) {
                let _ = good.send_to(Packet::from(p).as_ref(), from);
            }
        }
        assert!(link.answered(), "the hub never answered");
        drop(link);
    }

    // A link that ends before the hub answers makes the next one start at
    // the following endpoint; the way over VLESS is found again by its
    // role, as its local address is new with each link; an answer forgets it.
    #[test]
    fn next_link_starts_after_an_unanswered_endpoint() {
        let udp: SocketAddr = "192.0.2.1:51820".parse().unwrap();
        let first_vless: SocketAddr = "127.0.0.1:40001".parse().unwrap();
        let hub = "next-link-test-hub";
        note_next(hub, &[udp, first_vless], 0, Some(first_vless), false);
        let later_vless: SocketAddr = "127.0.0.1:40002".parse().unwrap();
        let mut endpoints = vec![udp, later_vless];
        start_with_next(hub, &mut endpoints, Some(later_vless));
        assert_eq!(endpoints, vec![later_vless, udp]);
        note_next(hub, &endpoints, 0, Some(later_vless), false);
        let mut endpoints = vec![udp, first_vless];
        start_with_next(hub, &mut endpoints, Some(first_vless));
        assert_eq!(endpoints, vec![udp, first_vless]);
        note_next(hub, &[udp, first_vless], 0, Some(first_vless), false);
        note_next(hub, &[udp, first_vless], 1, Some(first_vless), true);
        let mut endpoints = vec![udp, later_vless];
        start_with_next(hub, &mut endpoints, Some(later_vless));
        assert_eq!(endpoints, vec![udp, later_vless]);
    }

    /// A Go hub's state (testdata/interop/tunnel-state.json, which
    /// internal/tunnel's TestStateVectors writes) reads and saves again
    /// the same.
    #[test]
    fn a_go_hubs_state_saves_the_same() {
        // The file's own form: a Mac's Secure Enclave would seal the key.
        crate::keys::files_only_on_this_thread();
        let want: serde_json::Value =
            serde_json::from_str(include_str!("../../testdata/interop/tunnel-state.json")).unwrap();
        let dir = std::env::temp_dir().join(format!("cbb-tunnel-go-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(FILE_NAME), want.to_string()).unwrap();
        let mut st = State::load(&dir).unwrap().unwrap();
        assert!(st.is_hub && st.members.len() == 2 && st.members[0].chain.len() == 2 && st.forwarder.is_some());
        assert_eq!((st.serving.len(), st.next_for.as_str(), st.listen_port), (32, "2026-12", 51820));
        st.save(&dir).unwrap();
        let got: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join(FILE_NAME)).unwrap()).unwrap();
        assert_eq!(got, want);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The hub's key for each period, as Go's TestRotate: the next key
    /// comes with a new period and takes over once its time came.
    /// The hubs a member tries, in the group's order: all it keeps offers
    /// of, or on a hub those above it; never a device outside the order,
    /// itself or one without an address; a hub with a key for the next
    /// period once more with that key (Go's TestHubsToTry).
    #[test]
    fn hubs_to_try_in_the_group_s_order() {
        let hub = |d: &str, eps: bool| Hub {
            device: d.into(),
            key: vec![1; 32],
            psk: vec![0; 32],
            endpoints: if eps { vec!["192.0.2.1:8764".parse().unwrap()] } else { Vec::new() },
            next: Vec::new(),
            obfuscation: None,
            vless: None,
            ..Default::default()
        };
        let mut st = State::new("g").unwrap();
        st.hubs = vec![hub("pi", true), hub("stranger", true), hub("phone", true), hub("mac", false)];
        let order: Vec<String> = ["phone", "mac", "pi"].iter().map(|s| s.to_string()).collect();
        let devs = |hs: Vec<Hub>| hs.into_iter().map(|h| h.device).collect::<Vec<_>>();
        assert_eq!(devs(st.hubs_above(&order, "deck")), ["phone", "pi"], "a client");
        st.is_hub = true;
        assert_eq!(devs(st.hubs_above(&order, "pi")), ["phone"], "the lowest hub");
        assert!(st.hubs_above(&order, "phone").is_empty(), "the first hub");
        st.is_hub = false;
        st.hubs[2].next = vec![2; 32];
        let got = st.hubs_above(&order, "deck");
        assert_eq!(devs(got.clone()), ["phone", "phone", "pi"]);
        assert_eq!((got[0].key.clone(), got[1].key.clone()), (vec![1; 32], vec![2; 32]));
    }

    #[test]
    fn rotates_the_hubs_key() {
        let mut st = State::new("g").unwrap();
        assert_eq!(st.rotate("p1", 0, 10).unwrap(), (false, false), "no hub, no keys");
        st.is_hub = true;
        assert_eq!(st.rotate("", 0, 10).unwrap(), (false, false), "no period");
        assert_eq!(st.rotate("p1", 0, 10).unwrap(), (true, false));
        let next = st.next_public();
        assert!(
            next.len() == 32 && st.serving.is_empty() && st.next_obfuscation.is_none() && st.next_vless_id.is_empty()
        );
        assert_eq!(st.rotate("p1", 5, 10).unwrap(), (false, false), "not yet");
        assert_eq!(st.rotate("p1", 10, 10).unwrap(), (true, true), "the first period, once the clients had time");
        assert_eq!((public_of(&st.serving), st.serving_for.as_str()), (next.clone(), "p1"));
        let next = st.next_public();
        assert!(next.len() == 32 && st.next_at_ms == 20, "the next key comes at once");
        assert_eq!(st.rotate("p1", 40, 10).unwrap(), (false, false), "the same period");
        assert_eq!(st.rotate("p2", 40, 10).unwrap(), (true, true), "a new period switches at once");
        assert_eq!((public_of(&st.serving), st.serving_for.as_str(), st.next_at_ms), (next, "p2", 50));
        assert_eq!(st.rotate("p3", 45, 10).unwrap(), (false, false), "a next key the clients had no time for");
        assert_eq!(st.rotate("p3", 50, 10).unwrap(), (true, true));
    }

    /// The obfuscation and the VLESS user ID change with the key, and the
    /// offers give the next ones beside the next key.
    #[test]
    fn rotates_the_hubs_settings() {
        let mut st = State::new("g").unwrap();
        st.is_hub = true;
        st.obfuscation = Some(new_obfuscation().unwrap());
        let vless = serde_json::json!({
            "transport": "xhttp",
            "endpoint": "192.0.2.7:443",
            "server_name": "cbb.example.org",
            "path": "/AbC-12_xyz0123456/a-group-of-its-own",
            "id": "6f1c2b9e-3d4a-4f5b-8c7d-0e1f2a3b4c5d",
        });
        st.forwarder = Some(Forwarder {
            endpoint: "192.0.2.7:8764".parse().unwrap(),
            pin: String::new(),
            vless_id: "6f1c2b9e-3d4a-4f5b-8c7d-0e1f2a3b4c5d".into(),
            vless: Some(vless.clone()),
            project: false,
        });
        assert_eq!(st.rotate("p1", 0, 10).unwrap(), (true, false));
        let (obf, id) = (st.next_obfuscation().unwrap(), st.next_vless_id.clone());
        assert!(Some(&obf) != st.obfuscation.as_ref() && cbb_core::vless::parse_id(&id).is_ok());
        let nv = st.next_vless().unwrap();
        assert_eq!(
            (nv["id"].as_str(), nv["path"].as_str()),
            (Some(id.as_str()), Some(format!("/AbC-12_xyz0123456/{}", cbb_core::vless::group_path(&id)).as_str()))
        );
        assert_eq!(st.rotate("p1", 10, 10).unwrap(), (true, true));
        let f = st.forwarder.as_ref().unwrap();
        assert_eq!(
            (st.obfuscation.as_ref(), f.vless_id.as_str(), f.vless.as_ref()),
            (Some(&obf), id.as_str(), Some(&nv))
        );
        assert!(
            st.next_obfuscation().is_some_and(|o| o != obf) && !st.next_vless_id.is_empty() && st.next_vless_id != id
        );
        // Turned off, the next ones go too; the forwarder without VLESS too.
        st.obfuscation = None;
        st.forwarder.as_mut().unwrap().vless_id.clear();
        assert_eq!(st.rotate("p1", 11, 10).unwrap(), (true, false));
        assert!(st.next_obfuscation.is_none() && st.next_vless_id.is_empty() && st.next_vless().is_none());
        assert_eq!(st.rotate("p2", 30, 10).unwrap(), (true, true));
        assert!(st.obfuscation.is_none() && st.forwarder.as_ref().unwrap().vless_id.is_empty());
        st.clear_periods();
        assert!(st.next.is_empty() && st.serving_for.is_empty());
    }

    /// A hub that stops and starts again between a new period and its switch
    /// keeps its next key and settings, and switches when their time comes.
    #[test]
    fn a_restarted_hub_switches_on_time() {
        let dir = std::env::temp_dir().join(format!("cbb-tunnel-restart-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut st = State::new("g").unwrap();
        st.is_hub = true;
        st.obfuscation = Some(new_obfuscation().unwrap());
        assert_eq!(st.rotate("p1", 0, 10).unwrap(), (true, false));
        assert_eq!(st.rotate("p1", 10, 10).unwrap(), (true, true));
        let (next, obf) = (st.next_public(), st.next_obfuscation().unwrap());
        assert_eq!(st.rotate("p2", 15, 10).unwrap(), (false, false), "the next one is too young");
        st.save(&dir).unwrap();
        let mut again = State::load(&dir).unwrap().unwrap();
        assert_eq!(
            (again.next_public(), again.next_obfuscation(), again.serving_for.as_str()),
            (next.clone(), Some(obf.clone()), "p1")
        );
        assert_eq!(again.rotate("p2", 19, 10).unwrap(), (false, false));
        assert_eq!(again.rotate("p2", 20, 10).unwrap(), (true, true));
        assert_eq!(
            (public_of(&again.serving), again.obfuscation.as_ref(), again.serving_for.as_str()),
            (next, Some(&obf), "p2")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A VLESS user ID the forwarder holds for another group is replaced,
    /// with the path made for the new one; without VLESS nothing changes.
    #[test]
    fn takes_a_new_vless_id() {
        let mut st = State::new("g").unwrap();
        st.is_hub = true;
        assert!(!st.new_vless_id());
        let id = "6f1c2b9e-3d4a-4f5b-8c7d-0e1f2a3b4c5d";
        st.forwarder = Some(Forwarder {
            endpoint: "192.0.2.7:8764".parse().unwrap(),
            pin: String::new(),
            vless_id: id.into(),
            vless: Some(serde_json::json!({"transport": "xhttp", "endpoint": "192.0.2.7:443",
                "server_name": "cbb.example.org", "path": format!("/AbC-12_xyz0123456/{}", cbb_core::vless::group_path(id)), "id": id})),
            project: false,
        });
        st.rotate("p1", 0, 10).unwrap();
        let next = st.next_vless_id.clone();
        assert!(st.new_vless_id());
        let f = st.forwarder.as_ref().unwrap();
        let v = f.vless.as_ref().unwrap();
        assert!(f.vless_id != id && v["id"] == f.vless_id.as_str());
        assert_eq!(
            v["path"].as_str().unwrap(),
            format!("/AbC-12_xyz0123456/{}", cbb_core::vless::group_path(&f.vless_id))
        );
        assert!(!st.next_vless_id.is_empty() && st.next_vless_id != next && st.next_vless_id != f.vless_id);
    }

    #[test]
    fn local_port_takes_its_own_user() {
        let ln = TcpListener::bind("127.0.0.1:0").unwrap();
        let c = TcpStream::connect(ln.local_addr().unwrap()).unwrap();
        let (_s, from) = ln.accept().unwrap();
        assert_eq!(from, c.local_addr().unwrap());
        let to = ln.local_addr().ok();
        let table = tcp_table();
        if !table.is_empty() {
            assert!(own_user(&table, from, to), "this process's own connection");
        }
        // The same connection under another user's uid, and an unknown one.
        let hex = |a: SocketAddr| match a {
            SocketAddr::V4(a) => format!("{:08X}:{:04X}", u32::from_ne_bytes(a.ip().octets()), a.port()),
            _ => unreachable!(),
        };
        let other = sys::euid() + 1;
        let line = |uid: u32| {
            format!(
                "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: {} {} 01 00000000:00000000 00:00000000 00000000 {uid:5} 0 1 1\n",
                hex(from),
                hex(to.unwrap())
            )
        };
        assert!(!own_user(&line(other), from, to));
        assert!(own_user(&line(other - 1), from, to));
        // A dual-stack client, in IPv6's table by its IPv4-mapped address.
        let hex6 = |a: SocketAddr| match a {
            SocketAddr::V4(a) => {
                let w: String = a
                    .ip()
                    .to_ipv6_mapped()
                    .octets()
                    .chunks(4)
                    .map(|w| format!("{:08X}", u32::from_ne_bytes([w[0], w[1], w[2], w[3]])))
                    .collect();
                format!("{w}:{:04X}", a.port())
            }
            _ => unreachable!(),
        };
        let line6 = |uid: u32| {
            format!(
                "  sl  local_address                         remote_address                        st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: {} {} 01 00000000:00000000 00:00000000 00000000 {uid:5} 0 1 1\n",
                hex6(from),
                hex6(to.unwrap())
            )
        };
        assert!(own_user(&(line(other) + &line6(other - 1)), from, to), "a dual-stack client of this user");
        assert!(!own_user(&line6(other), from, to), "a dual-stack client of another user");
        assert!(line6(0).contains("0000000000000000"), "the mapped address's first words are zero");
        assert!(!own_user("header\n", from, to), "a connection the table does not show");
        assert!(own_user("", from, to), "no table");
    }

    #[test]
    fn addresses() {
        assert_eq!(
            addr("0123456789abcdef0123456789abcdef").unwrap().to_string(),
            "fd00:cbb:123:4567:89ab:cdef:123:4567"
        );
        assert!(addr("0123456789ABCDEF0123456789abcdef").is_none());
        assert!(addr("0123").is_none());
    }

    #[test]
    fn offers() {
        let id = DeviceId::parse("0123456789abcdef0123456789abcdef").unwrap();
        // As Go encodes node.TunnelOffer.
        let go = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","endpoints":["192.0.2.1:8764","[2001:db8::1]:51820"]}"#;
        let o: TunnelOffer = serde_json::from_str(go).unwrap();
        let hub = hub_from_offer(&id, &o).unwrap();
        assert_eq!(hub.key, vec![1; 32]);
        assert_eq!(hub.psk, vec![2; 32]);
        assert_eq!(hub.endpoints, vec!["192.0.2.1:8764".parse().unwrap(), "[2001:db8::1]:51820".parse().unwrap()]);
        let hidden = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","obfuscation":{"jc":4}}"#;
        let o: TunnelOffer = serde_json::from_str(hidden).unwrap();
        assert!(hub_from_offer(&id, &o).unwrap_err().message().contains("AmneziaWG"), "settings that do not read");
        let awg = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","obfuscation":{"jc":5,"jmin":50,"jmax":300,"s1":20,"s2":33,"s3":17,"s4":25,"h1":"1000016-1065551","h2":"1073741840-1073807375","h3":"2147483664-2147549199","h4":"3221225488-3221291023","header_protection_key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc="}}"#;
        let hub = hub_from_offer(&id, &serde_json::from_str(awg).unwrap()).unwrap();
        assert!(hub.obfuscation.is_some());
        let vless = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","vless":{}}"#;
        assert!(hub_from_offer(&id, &serde_json::from_str(vless).unwrap()).is_err(), "empty VLESS settings");
        let xhttp = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","vless":{"transport":"xhttp","endpoint":"192.0.2.7:443","server_name":"cbb.example.org","path":"/AbC-12_xyz0123456/a-group-of-its-own","id":"6f1c2b9e-3d4a-4f5b-8c7d-0e1f2a3b4c5d"}}"#;
        let hub = hub_from_offer(&id, &serde_json::from_str(xhttp).unwrap()).unwrap();
        assert!(hub.endpoints.is_empty() && hub.reachable(), "VLESS alone is a way");
        let reality = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","vless":{"endpoint":"192.0.2.7:443","public_key":"AAAA","short_id":"ab","server_name":"cbb.example.org","id":"6f1c2b9e-3d4a-4f5b-8c7d-0e1f2a3b4c5d"}}"#;
        assert!(hub_from_offer(&id, &serde_json::from_str(reality).unwrap()).is_err(), "REALITY");
        let short = r#"{"hub_key":"AQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI="}"#;
        assert!(hub_from_offer(&id, &serde_json::from_str(short).unwrap()).is_err());

        // The key for the next period is tried right after the key now.
        let next = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","endpoints":["192.0.2.1:8764"],"next_key":"AwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwM="}"#;
        let hub = hub_from_offer(&id, &serde_json::from_str(next).unwrap()).unwrap();
        assert_eq!(hub.next, vec![3; 32]);
        let mut st = State::new("abc").unwrap();
        st.hubs.push(hub);
        let tried = st.hubs_to_try(&[id.to_string()]);
        assert_eq!(tried.iter().map(|h| h.key[0]).collect::<Vec<_>>(), vec![1, 3]);
        assert!(tried[1].next.is_empty());
        let bad = r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","next_key":"AQE="}"#;
        assert!(hub_from_offer(&id, &serde_json::from_str(bad).unwrap()).is_err());
        // With the obfuscation and the way over VLESS that go with the next
        // key, which the try with that key takes; without them, the same.
        let vless = |id: &str| {
            serde_json::json!({"transport": "xhttp", "endpoint": "192.0.2.7:443", "server_name": "cbb.example.org",
                "path": format!("/AbC-12_xyz0123456/{}", cbb_core::vless::group_path(id)), "id": id})
        };
        let (o1, o2) = (new_obfuscation().unwrap(), new_obfuscation().unwrap());
        let (v1, v2) = (vless("6f1c2b9e-3d4a-4f5b-8c7d-0e1f2a3b4c5d"), vless("0b6e7f10-2a3b-4c5d-9e8f-112233445566"));
        let mut o: TunnelOffer = serde_json::from_str(next).unwrap();
        (o.obfuscation, o.vless, o.next_obfuscation, o.next_vless) =
            (Some(o1.clone()), Some(v1.clone()), Some(o2.clone()), Some(v2.clone()));
        let wire = serde_json::to_value(&o).unwrap();
        assert_eq!((&wire["next_obfuscation"], &wire["next_vless"]), (&o2, &v2));
        st.hubs = vec![hub_from_offer(&id, &o).unwrap()];
        let tried = st.hubs_to_try(&[id.to_string()]);
        assert_eq!((tried[0].obfuscation.as_ref(), tried[0].vless.as_ref()), (Some(&o1), Some(&v1)));
        assert_eq!((tried[1].obfuscation.as_ref(), tried[1].vless.as_ref()), (Some(&o2), Some(&v2)));
        assert!(tried[1].next_obfuscation.is_none() && tried[1].next_vless.is_none());
        let mut half = o.clone();
        half.next_vless = None;
        st.hubs = vec![hub_from_offer(&id, &half).unwrap()];
        assert_eq!(st.hubs_to_try(&[id.to_string()])[1].vless.as_ref(), Some(&v1), "an older hub's");
        for bad in [
            TunnelOffer { next_key: Vec::new(), ..o.clone() },
            TunnelOffer { obfuscation: None, ..o.clone() },
            TunnelOffer { vless: None, ..o.clone() },
            TunnelOffer { next_vless: Some(serde_json::json!({"transport": "grpc"})), ..o.clone() },
            TunnelOffer { next_obfuscation: Some(serde_json::json!({"jc": 99})), ..o.clone() },
        ] {
            assert!(hub_from_offer(&id, &bad).is_err(), "{bad:?}");
        }
        // Keys of zeros and a port 0, which Go refuses too.
        let zero = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        for bad in [
            format!(r#"{{"hub_key":"{zero}","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI="}}"#),
            format!(r#"{{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"{zero}"}}"#),
            r#"{"hub_key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","psk":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","endpoints":["192.0.2.1:0"]}"#.to_string(),
        ] {
            assert!(hub_from_offer(&id, &serde_json::from_str(&bad).unwrap()).is_err(), "{bad}");
        }
    }

    #[test]
    fn state_keeps_its_key() {
        let dir = std::env::temp_dir().join(format!("cbb-tunnel-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut st = State::new("abc").unwrap();
        st.save(&dir).unwrap();
        let back = State::load(&dir).unwrap().unwrap();
        assert_eq!(back.public_key(), st.public_key());
        assert_eq!(back.group, "abc");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(dir.join(FILE_NAME)).unwrap().permissions().mode() & 0o777, 0o600);
        }
        State::remove(&dir).unwrap();
        assert!(State::load(&dir).unwrap().is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The internet checksum over the IPv6 pseudo-header and the segment.
    fn checksum6(src: &Ipv6Addr, dst: &Ipv6Addr, proto: u8, seg: &[u8]) -> u16 {
        let mut sum: u32 = 0;
        let mut add = |b: &[u8]| {
            for c in b.chunks(2) {
                sum += u32::from(u16::from_be_bytes([c[0], *c.get(1).unwrap_or(&0)]));
            }
        };
        add(&src.octets());
        add(&dst.octets());
        add(&(seg.len() as u32).to_be_bytes());
        add(&[0, 0, 0, proto]);
        add(seg);
        while sum >> 16 != 0 {
            sum = (sum & 0xffff) + (sum >> 16);
        }
        !(sum as u16)
    }

    /// An IPv6 packet from src to dst carrying seg of protocol proto, its
    /// checksum filled in at sum_at.
    fn ip6(src: Ipv6Addr, dst: Ipv6Addr, proto: u8, mut seg: Vec<u8>, sum_at: usize) -> Vec<u8> {
        let c = checksum6(&src, &dst, proto, &seg);
        seg[sum_at..sum_at + 2].copy_from_slice(&c.to_be_bytes());
        let mut p = vec![0x60, 0, 0, 0];
        p.extend_from_slice(&(seg.len() as u16).to_be_bytes());
        p.extend_from_slice(&[proto, 64]);
        p.extend_from_slice(&src.octets());
        p.extend_from_slice(&dst.octets());
        p.extend_from_slice(&seg);
        p
    }

    /// An IPv6 packet with a TCP SYN from src's port 40000 to dst's port.
    pub(crate) fn syn(src: Ipv6Addr, dst: Ipv6Addr, port: u16) -> Vec<u8> {
        let mut t = vec![0u8; 20];
        t[0..2].copy_from_slice(&40000u16.to_be_bytes());
        t[2..4].copy_from_slice(&port.to_be_bytes());
        t[4..8].copy_from_slice(&1u32.to_be_bytes());
        t[12] = 5 << 4;
        t[13] = 0x02; // SYN
        t[14..16].copy_from_slice(&65535u16.to_be_bytes());
        ip6(src, dst, 6, t, 16)
    }

    /// An IPv6 packet with a UDP datagram from src's port 40000 to dst's port.
    pub(crate) fn udp(src: Ipv6Addr, dst: Ipv6Addr, port: u16) -> Vec<u8> {
        let mut u = vec![0u8; 8];
        u[0..2].copy_from_slice(&40000u16.to_be_bytes());
        u[2..4].copy_from_slice(&port.to_be_bytes());
        u.extend_from_slice(b"a packet");
        let n = u.len() as u16;
        u[4..6].copy_from_slice(&n.to_be_bytes());
        ip6(src, dst, 17, u, 6)
    }

    /// The app points a link at an endpoint the offer did not name, and
    /// the handshake goes there at once.
    #[test]
    fn link_takes_the_endpoint_it_is_given() {
        let st = State::new("g").unwrap();
        let me = DeviceId::parse("0123456789abcdef0123456789abcdef").unwrap();
        let first = UdpSocket::bind("127.0.0.1:0").unwrap();
        let other = UdpSocket::bind("127.0.0.1:0").unwrap();
        other.set_read_timeout(Some(Duration::from_millis(100))).unwrap();
        let hub = Hub {
            device: "fedcba9876543210fedcba9876543210".into(),
            key: public_of(&random_key().unwrap()),
            psk: st.psk.clone(),
            endpoints: vec![first.local_addr().unwrap()],
            next: vec![],
            obfuscation: None,
            vless: None,
            ..Default::default()
        };
        let link = Link::start(&st, &hub, &me, Arc::new(|_: &str| {})).unwrap();
        link.set_endpoint(other.local_addr().unwrap());
        let mut buf = [0u8; 2048];
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut got = None;
        while got.is_none() && Instant::now() < deadline {
            if let Ok((n, _)) = other.recv_from(&mut buf) {
                got = Some(n);
            }
        }
        assert_eq!(got, Some(148), "a handshake initiation at the endpoint given");
        assert_eq!(buf[0], 1);
    }

    /// The hub, or anyone holding its key, sends TCP and UDP through the
    /// tunnel to the member's address on any port, to other addresses
    /// and as IPv4: nothing is accepted, nothing answered but a reset, and
    /// nothing reaches the computer the member runs on. The member's end
    /// only dials the hub's member port and forwards nothing.
    #[test]
    fn link_reaches_nothing_from_the_tunnel() {
        // The computer's own services.
        let host_tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        host_tcp.set_nonblocking(true).unwrap();
        let host_udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        host_udp.set_nonblocking(true).unwrap();
        let (tcp_port, udp_port) = (host_tcp.local_addr().unwrap().port(), host_udp.local_addr().unwrap().port());

        let st = State::new("g").unwrap();
        let me = DeviceId::parse("0123456789abcdef0123456789abcdef").unwrap();
        let hub_dev = "fedcba9876543210fedcba9876543210";
        let mut raw = [0u8; 32];
        raw.copy_from_slice(&random_key().unwrap());
        let hub_secret = StaticSecret::from(raw);
        let hub_public = PublicKey::from(&hub_secret);
        let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        sock.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
        let hub = Hub {
            device: hub_dev.into(),
            key: hub_public.as_bytes().to_vec(),
            psk: st.psk.clone(),
            endpoints: vec![sock.local_addr().unwrap()],
            next: vec![],
            obfuscation: None,
            vless: None,
            ..Default::default()
        };
        let link = Link::start(&st, &hub, &me, Arc::new(|_: &str| {})).unwrap();
        let (own, peer) = (addr(me.as_str()).unwrap(), addr(hub_dev).unwrap());

        let mut psk = [0u8; 32];
        psk.copy_from_slice(&st.psk);
        let limiter = Arc::new(RateLimiter::new(&hub_public, HANDSHAKE_RATE_LIMIT));
        let mut tunn = Tunn::new(
            hub_secret,
            PublicKey::from(&st.secret()),
            Some(psk),
            None,
            IndexTable::from_os_rng(),
            limiter.clone(),
        );
        let mut member: Option<SocketAddr> = None;
        // Takes what the member sends: answers the handshake and returns
        // the IP packets that came through the tunnel.
        let take = |tunn: &mut Tunn, member: &mut Option<SocketAddr>, until: Instant| -> Vec<Vec<u8>> {
            let mut got = Vec::new();
            let mut buf = [0u8; 2048];
            while Instant::now() < until {
                let Ok((n, from)) = sock.recv_from(&mut buf) else { continue };
                *member = Some(from);
                let Ok(wg) = limiter.verify_packet(from, Packet::from_bytes(BytesMut::from(&buf[..n]))) else {
                    continue;
                };
                match tunn.handle_incoming_packet(wg) {
                    TunnResult::WriteToNetwork(p) => {
                        let _ = sock.send_to(Packet::from(p).as_ref(), from);
                    }
                    TunnResult::WriteToTunnel(p) => got.push(AsRef::<[u8]>::as_ref(&p).to_vec()),
                    _ => {}
                }
            }
            got
        };
        // The handshake, and the member's first packet, which makes the
        // session the hub's to send in.
        let deadline = Instant::now() + Duration::from_secs(10);
        while !(tunn.has_active_session() && link.answered()) && Instant::now() < deadline {
            take(&mut tunn, &mut member, Instant::now() + Duration::from_millis(300));
        }
        assert!(tunn.has_active_session(), "no session with the member");
        let to = member.unwrap();

        let v4 = {
            // An IPv4 header to the computer's own TCP port.
            let mut p = vec![0x45, 0, 0, 40, 0, 0, 0, 0, 64, 6, 0, 0, 10, 0, 0, 1, 127, 0, 0, 1];
            p.extend_from_slice(&[0x9c, 0x40]);
            p.extend_from_slice(&tcp_port.to_be_bytes());
            p.extend_from_slice(&[0, 0, 0, 1, 0, 0, 0, 0, 0x50, 0x02, 0xff, 0xff, 0, 0, 0, 0]);
            p
        };
        let packets = vec![
            syn(peer, own, MEMBER_PORT),
            syn(peer, own, 22),
            syn(peer, own, tcp_port),
            syn(peer, Ipv6Addr::LOCALHOST, tcp_port),
            syn(peer, "2606:4700:4700::1111".parse().unwrap(), 443),
            udp(peer, own, udp_port),
            udp(peer, Ipv6Addr::LOCALHOST, udp_port),
            v4,
        ];
        for p in &packets {
            if let Some(w) = tunn.handle_outgoing_packet(Packet::from_bytes(BytesMut::from(&p[..])), None) {
                sock.send_to(Packet::from(w).as_ref(), to).unwrap();
            }
        }
        let mut resets = 0;
        for ip in take(&mut tunn, &mut member, Instant::now() + Duration::from_secs(3)) {
            if ip.len() >= 54 && ip[6] == 6 {
                resets += usize::from(ip[40 + 13] & 0x04 != 0);
                // A reset may come back, never a SYN-ACK.
                assert_ne!(ip[40 + 13] & 0x12, 0x12, "the member accepted a stream through the tunnel");
            } else if ip.len() > 40 {
                assert_ne!(ip[6], 17, "the member answered a UDP packet through the tunnel");
            }
        }
        // The packets did arrive: the member's own ports answered with resets.
        assert!(resets > 0, "nothing came back through the tunnel");
        assert!(host_tcp.accept().is_err(), "a stream from the tunnel reached the computer");
        assert!(host_udp.recv_from(&mut [0u8; 64]).is_err(), "a packet from the tunnel reached the computer");
        drop(link);
    }

    /// A hub admits a client (docs/protocol.md, section 11): with a device
    /// ID, a certificate chain, a key of 32 bytes that is not zero nor the
    /// hub's own nor another client's, and a preshared key of 32 bytes or
    /// none, which the hub then makes; the same offer again changes
    /// nothing, a new key gets a new preshared key, and the hub keeps at
    /// most MAX_MEMBERS clients.
    #[test]
    fn a_hub_admits_its_clients_by_their_offers() {
        let mut st = State::new("g").unwrap();
        let own = public_of(&st.key);
        let (a, b) = ("ab".repeat(16), "cd".repeat(16));
        let (ka, kb, psk) = (vec![1u8; 32], vec![2u8; 32], vec![3u8; 32]);
        let chain = vec![vec![9u8; 4]];
        let err = |r: Result<(Member, bool)>| r.unwrap_err().to_string();

        assert!(err(st.admit("nope", &ka, &[], chain.clone())).contains("not a device ID"));
        assert!(err(st.admit(&a, &ka, &[], Vec::new())).contains("without a certificate"));
        for bad in [vec![0u8; 32], vec![1u8; 31], own.clone()] {
            assert!(err(st.admit(&a, &bad, &[], chain.clone())).contains("no key or the hub's own"));
        }
        assert!(err(st.admit(&a, &ka, &[3u8; 31], chain.clone())).contains("not 32 bytes"));

        let (m, changed) = st.admit(&a, &ka, &[], chain.clone()).unwrap();
        assert!(changed && m.psk.len() == 32 && m.psk.iter().any(|&x| x != 0), "the hub makes the preshared key");
        let made = m.psk.clone();
        assert!(!st.admit(&a, &ka, &[], chain.clone()).unwrap().1, "the same offer");
        assert!(!st.admit(&a, &ka, &made, chain.clone()).unwrap().1, "its own preshared key again");
        assert!(err(st.admit(&b, &ka, &[], chain.clone())).contains("offered the key of"));

        let (m, changed) = st.admit(&a, &ka, &psk, chain.clone()).unwrap();
        assert!(changed && m.psk == psk, "a preshared key it gives");
        let (m, changed) = st.admit(&a, &kb, &[], chain.clone()).unwrap();
        assert!(changed && m.key == kb && m.psk != psk, "a new key, a new preshared key");
        let (m, changed) = st.admit(&a, &kb, &[0u8; 32], vec![vec![8u8; 4]]).unwrap();
        assert!(changed && m.chain == [vec![8u8; 4]], "zeros are no preshared key; the chain changes");

        // The clients as the running hub takes them.
        let peers = st.peers().unwrap();
        assert_eq!(peers.len(), 1);
        assert_eq!((peers[0].key.to_vec(), peers[0].addr), (kb.clone(), addr(&a).unwrap()));

        // Full: one more is refused, one it has is still updated.
        while st.members.len() < MAX_MEMBERS {
            let n = st.members.len();
            let id = format!("{n:032x}");
            let mut k = vec![0u8; 32];
            k[..8].copy_from_slice(&(n as u64 + 100).to_be_bytes());
            st.admit(&id, &k, &[], chain.clone()).unwrap();
        }
        assert!(err(st.admit(&b, &[7u8; 32], &[], chain.clone())).contains("too many clients"));
        assert!(st.admit(&a, &[6u8; 32], &[], chain.clone()).unwrap().1);
    }

    /// A client another hub shared comes with its key and preshared key and
    /// no chain (Go's State.Take): one this hub met itself, with a chain,
    /// stays as it is; keys that are zero, the hub's own, or another
    /// client's are refused.
    #[test]
    fn a_hub_takes_the_clients_another_hub_shared() {
        let mut st = State::new("g").unwrap();
        let own = public_of(&st.key);
        let (a, b) = ("ab".repeat(16), "cd".repeat(16));
        let (ka, kb, psk) = (vec![1u8; 32], vec![2u8; 32], vec![3u8; 32]);
        let err = |r: Result<bool>| r.unwrap_err().to_string();
        assert!(err(st.take("nope", &ka, &psk)).contains("not a device ID"));
        assert!(err(st.take(&a, &[0u8; 32], &psk)).contains("without a key"));
        assert!(err(st.take(&a, &ka, &[0u8; 32])).contains("without a key"));
        assert!(err(st.take(&a, &own, &psk)).contains("the hub's own key"));

        assert!(st.take(&a, &ka, &psk).unwrap());
        assert!(!st.take(&a, &ka, &psk).unwrap(), "the same");
        assert!(err(st.take(&b, &ka, &psk)).contains("has the key of"));
        assert!(st.take(&a, &kb, &psk).unwrap(), "a new key");
        assert_eq!(st.members[0].key, kb);

        st.admit(&b, &[4u8; 32], &[], vec![vec![1]]).unwrap();
        assert!(!st.take(&b, &[5u8; 32], &psk).unwrap(), "met here: stays");
        assert_eq!(st.members[1].key, [4u8; 32]);
    }

    /// A member keeps one offer per hub, the newest (Go's State.SetHub),
    /// never one with its own key, and forgets the hubs its group no
    /// longer names.
    #[test]
    fn a_member_keeps_one_offer_per_hub() {
        let mut st = State::new("g").unwrap();
        let own = public_of(&st.key);
        let hub = |device: &str, key: u8| Hub {
            device: device.into(),
            key: vec![key; 32],
            psk: vec![3u8; 32],
            ..Default::default()
        };
        let (a, b) = ("ab".repeat(16), "cd".repeat(16));
        assert!(st.set_hub(hub(&a, 1)).unwrap());
        assert!(!st.set_hub(hub(&a, 1)).unwrap(), "the same offer");
        assert!(st.set_hub(hub(&a, 2)).unwrap(), "a newer offer");
        assert_eq!(st.hubs.len(), 1);
        let mut mine = hub(&b, 1);
        mine.key = own.clone();
        assert!(st.set_hub(mine).is_err());
        let mut next_mine = hub(&b, 1);
        next_mine.next = own;
        assert!(st.set_hub(next_mine).is_err());
        assert!(st.set_hub(hub(&b, 5)).unwrap());
        let gone = st.forget_hubs(&|h| h.device == a);
        assert_eq!((gone, st.hubs.len()), (vec![b.clone()], 1));
    }

    /// What a log line may show of the tunnel's state never holds a
    /// secret: the preshared keys, the VLESS user ID and way, and the
    /// AmneziaWG settings show only as their length or hidden.
    #[test]
    fn debug_output_hides_the_secrets() {
        let secret = vec![0x5au8; 32];
        let m = Member { device: "ab".repeat(16), key: vec![1u8; 32], psk: secret.clone(), chain: Vec::new() };
        let h = Hub {
            device: "ab".repeat(16),
            key: vec![1u8; 32],
            psk: secret.clone(),
            obfuscation: Some(serde_json::json!({ "jc": 4242 })),
            vless: Some(serde_json::json!({ "id": "hidden-way" })),
            ..Default::default()
        };
        let f = Forwarder {
            endpoint: "192.0.2.1:443".parse().unwrap(),
            pin: "pin".into(),
            vless_id: "0b0e0e0f-user-id".into(),
            vless: Some(serde_json::json!({ "path": "hidden-path" })),
            project: false,
        };
        let shown = format!("{m:?} {h:?} {f:?}");
        assert!(!shown.contains(&format!("{:?}", secret)), "{shown}");
        for s in ["90, 90", "4242", "hidden-way", "0b0e0e0f", "hidden-path"] {
            assert!(!shown.contains(s), "{s} in {shown}");
        }
        assert!(shown.contains("192.0.2.1:443") && shown.contains(&"ab".repeat(16)));
    }

    /// A device that meets its group at a relay keeps its own keys and
    /// nothing of a hub's; a hub forgets the clients its group no longer
    /// names.
    #[test]
    fn a_relay_state_keeps_only_the_devices_own_keys() {
        let mut st = State::new("g").unwrap();
        st.group = "home".into();
        st.admit(&"ab".repeat(16), &[1u8; 32], &[], vec![vec![1]]).unwrap();
        st.admit(&"cd".repeat(16), &[2u8; 32], &[], vec![vec![1]]).unwrap();
        let r = Forwarder {
            endpoint: "192.0.2.1:443".parse().unwrap(),
            pin: "pin".into(),
            vless_id: String::new(),
            vless: None,
            project: true,
        };
        let at = st.meeting_at(r.clone());
        assert_eq!((at.group.as_str(), &at.key, &at.psk), ("home", &st.key, &st.psk));
        assert!(at.members.is_empty() && at.hubs.is_empty());
        assert_eq!(at.relay, Some(r));
        let gone = st.prune(&|m| m.device == "ab".repeat(16));
        assert_eq!((gone, st.members.len()), (vec!["cd".repeat(16)], 1));
    }
}
