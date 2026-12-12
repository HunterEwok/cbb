// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The member connection of 0.6 on a computer (format section 9): the
//! connections to the group's members over TLS by key (`cbb/4`), and on
//! each the records exchange (`link`), the keys statements (`sealed`),
//! copies, commands and their results.
//!
//! Each connection has two threads: the one that dialed or accepted reads,
//! and a writer sends what is queued, and a ping after five seconds of
//! silence. Both use the TLS session under a lock; only the reader waits
//! on the socket without it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{self, Read};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::{Duration, Instant};

use cbb_core::commands::Keys;
use cbb_core::content::Content;
use cbb_core::copies::{self, fresh::Marks};
use cbb_core::format::cbor::Value;
use cbb_core::format::frame;
use cbb_core::hlc::{Clock, Timestamp};
use cbb_core::keystore;
use cbb_core::msg::member as m;
use cbb_core::peer::{Standing, standing};
use cbb_core::records::{DeviceId, Key, RecordSet, State};
use cbb_core::tls::bykey;

use crate::commands::{self, Book};
use crate::content::Store;
use crate::entries::Entries;
use crate::epochs::FileStore;
use crate::error::{Error, Result};
use crate::faces::{Faces, Signers};
use crate::hello::Hello;
use crate::link::{self, Exchange};
use crate::own::Own;
use crate::releases::Releases;
use crate::sealed::{self, Lifetimes, Statements, Taken};
use crate::tls;
use serde_json::value::RawValue;

const PING_EVERY: Duration = Duration::from_secs(5);
const TIMEOUT: Duration = Duration::from_secs(15);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// The most connections of keys this device does not know that wait for
/// their intro at once.
const MAX_INTROS_WAITING: usize = 8;
/// How long a member waits for a restoring device's change of root after
/// it sent the set: the device writes it with its new root key, which may
/// ask for a face or a finger.
const RESTORE_WAIT: Duration = Duration::from_secs(120);

/// One place among those counted by a counter, given back when dropped.
struct Waiting<'a>(&'a AtomicUsize);

impl<'a> Waiting<'a> {
    /// A place, if fewer than max are taken.
    fn take(n: &'a AtomicUsize, max: usize) -> Option<Waiting<'a>> {
        n.try_update(Ordering::SeqCst, Ordering::SeqCst, |v| (v < max).then_some(v + 1)).ok().map(|_| Waiting(n))
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const QUEUE_LEN: usize = 256;
/// At most this many peers' hubs messages wait for the records (a group has
/// at most 256 devices).
const MAX_HELD_HUBS: usize = 256;
/// The copies' IDs remembered, so each is passed on once.
const SEEN_COPIES: usize = 4096;
/// The marks file's name in the state directory.
pub const MARKS_FILE: &str = "marks.cbor";
/// How long a command's sender waits for its result.
pub const RESULT_WAIT: Duration = Duration::from_secs(30);

/// How long a command waits for the keys statement of a device connected
/// but just joined.
const STATEMENT_WAIT: Duration = Duration::from_secs(10);

/// New content a peer's copy brought.
#[derive(Clone, Debug)]
pub struct Arrived {
    /// The copy's ID.
    pub id: [u8; 16],
    pub content: Content,
    pub origin: DeviceId,
    /// Its age by the core's judgement of freshness.
    pub age_ms: u64,
    /// Its blob of images or files, to fetch (`Mesh::fetch`) and open.
    pub blob: Option<sealed::Blob>,
    /// The member it came from, which holds its blob when it has one.
    pub from: DeviceId,
}

/// New content a peer's copy brought, for the clipboard's engine.
pub type OnCopy = Box<dyn Fn(&Arrived) + Send + Sync>;
/// A command taken here, for the caller to carry out; an error is
/// answered as failed.
pub type OnCommand = Box<dyn Fn(&commands::Taken) -> Result<()> + Send + Sync>;
/// A message the member connection passes to the service: credentials,
/// tunnel, hubs, guest, reach, waiting and dismiss, or evidence on its own
/// hook (its type and body), from the peer named.
pub type OnOther = Box<dyn Fn(&DeviceId, u64, &[u8]) + Send + Sync>;

/// What runs when a member connection with a device is up, after the
/// hello went: the service sends `tunnel` to a hub then.
pub type OnConnected = Box<dyn Fn(&DeviceId) + Send + Sync>;
/// What runs when something an app's state shows may have changed: a
/// connection began or ended, a hello or a reach came, a hub spoke.
pub type OnChange = Box<dyn Fn() + Send + Sync>;
/// A pairing a device opened on the member port (ALPN `cbb-pair/3`), or
/// through a guest tunnel, once its first frame came: its socket, the TLS
/// session, the session's pairing exporter and message 64, for the pairing
/// window (`join::member`). A connection that sends no first frame in time
/// never reaches the window, so one that sends nothing holds no attempt.
pub struct Pairing {
    pub sock: TcpStream,
    pub session: tls::Session,
    pub exporter: cbb_core::join::PairExporter,
    pub first: Vec<u8>,
}

/// Where a pairing goes while a window is open.
pub type OnPair = Box<dyn Fn(Pairing) + Send + Sync>;
/// The set changed (new records came, or this device wrote one).
pub type OnSet = Box<dyn Fn(&RecordSet) + Send + Sync>;

/// The result of a command, as message `result` gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandResult {
    pub by: DeviceId,
    /// 1 done, 2 refused, 3 failed.
    pub status: u64,
    pub reason: String,
    /// For a refusal, a word of `cbb_core::wire::why`, or empty.
    pub why: String,
}

/// A device's member connection of 0.6.
pub struct Mesh {
    /// Replaced whole when this device's admin key is renewed (D-141).
    own: RwLock<Arc<Own>>,
    dir: PathBuf,
    local: [u8; 32],
    /// Lock order: set before statements. Whoever needs both takes set
    /// first (state() takes set: compute it before locking statements).
    set: Arc<Mutex<RecordSet>>,
    /// Lock order: statements after set, never set while statements is
    /// held (state() takes set).
    statements: Mutex<Statements>,
    /// Told each time a keys statement comes, for a command that waits
    /// for its receiver's (`Mesh::command`).
    statement_came: std::sync::Condvar,
    store: Mutex<FileStore>,
    book: Mutex<Book>,
    marks: Mutex<Marks>,
    kept: Mutex<HashMap<[u8; 16], copies::Kept>>,
    /// The last text this device copied while it held no other reader's
    /// keys (alone, or just joined), with when it was copied: it goes out
    /// once a reader's statement arrives, so the members that came later
    /// get the current copy.
    unsent: Mutex<Option<(Content, Timestamp)>>,
    /// The newest copy, not a secret, that this device made or took, by
    /// the time it was signed, with its ID and frame: sent to each peer as
    /// its connection opens, so that a pair that meets later converges, as
    /// the hello's current copy (docs/protocol.md, section 4, "The member
    /// protocol in 0.6").
    current: Mutex<Option<Current>>,
    seen: Mutex<Seen>,
    /// The sealed blobs this member made or fetched, which it serves.
    content: Arc<Store>,
    /// The fetches running, by blob.
    fetches: Mutex<HashMap<[u8; 32], SyncSender<media::Got>>>,
    conns: Mutex<HashMap<DeviceId, Arc<Conn>>>,
    /// The last hello of each device connected now, for the views.
    hellos: Mutex<HashMap<DeviceId, Hello>>,
    /// The group's end by its root while it runs (`farewell`): the peers
    /// keep their connections until they took their removals.
    farewell: Mutex<Option<Farewell>>,
    farewell_moved: Condvar,
    /// What each connected member said it reaches, and what this
    /// computer last told each connected phone (`reach`).
    reach_in: Mutex<HashMap<DeviceId, Vec<DeviceId>>>,
    reach_out: Mutex<HashMap<DeviceId, Vec<DeviceId>>>,
    /// The admin key this device offers the group's root on its connection
    /// (`admin-offer`, t 31): the key's point and the frame; None when it
    /// offers none.
    admin_offer: Mutex<Option<(Vec<u8>, Vec<u8>)>>,
    /// The release archive each device seen since the service started
    /// updates from, as its hello names it: a hub fetches those for the
    /// group (`archives`).
    archives: Mutex<HashMap<DeviceId, String>>,
    clock: Clock,
    hello: RwLock<Hello>,
    lifetimes: RwLock<Lifetimes>,
    on_copy: RwLock<Option<OnCopy>>,
    on_command: RwLock<Option<OnCommand>>,
    on_set: RwLock<Option<OnSet>>,
    on_other: RwLock<Option<OnOther>>,
    on_connected: RwLock<Vec<OnConnected>>,
    on_evidence: RwLock<Option<OnOther>>,
    on_peer_hello: RwLock<Option<OnConnected>>,
    on_change: RwLock<Vec<OnChange>>,
    on_pair: RwLock<Option<OnPair>>,
    /// By command ID: the device it went to and who waits for its result.
    waiting: Mutex<HashMap<[u8; 16], Awaited>>,
    /// The signed release and entry points this member holds and passes on.
    releases: RwLock<Option<Arc<Releases>>>,
    entries: RwLock<Option<Arc<Entries>>>,
    /// The group's server credentials, which this member keeps, brings up
    /// to date and passes on (`crate::faces`).
    faces: Faces,
    /// Held from a refresh of the faces until what it signed is sent, so
    /// that the peers take a period before what a later refresh signs in it.
    faces_sending: Mutex<()>,
    /// The forwarders of the group's hubs, as this device knows them as
    /// the root (`faces::HubForwarders`).
    hub_forwarders: crate::faces::HubForwarders,
    /// The push sender (`crate::pusher`), and where it keeps the phones'
    /// registrations (`mesh/push.rs`).
    push: push::Sender,
    #[cfg_attr(not(feature = "tunnel"), allow(dead_code))]
    push_saved: Arc<push::PushSaved>,
    push_faces: Arc<push::PushFaces>,
    /// This device's own registration for push (message `push`, t 28) as
    /// the app made it, byte for byte: sent to every member connected now
    /// and to each one that connects later; never passed on.
    own_push: Mutex<Option<Vec<u8>>>,
    /// The `push-renew` messages (t 29) members sent this device, as
    /// (slot, ahead), until the app takes them.
    renewed: Mutex<Vec<([u8; 16], bool)>>,
    /// What was applied when the phones' events were last looked for.
    #[cfg_attr(not(feature = "tunnel"), allow(dead_code))]
    applied: Mutex<push::Applied>,
    log: Arc<dyn Fn(&str) + Send + Sync>,
    closed: AtomicBool,
    /// The intros taken from the connections members made, by address and
    /// network (`cbb_core::join::intro::Limiter`).
    intros: Mutex<cbb_core::join::intro::Limiter>,
    /// The connections of unknown keys that wait for their intro now.
    intros_waiting: AtomicUsize,
    /// The last hubs message (t 16) of each peer that the records did not
    /// yet make a hub: a connection can come up before the records that
    /// name the peer a hub, so the message waits for them and is taken
    /// once they arrive, while that peer is still connected. Kept read:
    /// what the hub said, not the frame.
    held_hubs: Mutex<HashMap<DeviceId, cbb_core::hubkey::HubSays>>,
    /// The devices with a sealing key counted when this device last
    /// sealed or resealed its current copy: a device that gains one later
    /// (its keys statement or its record came after the copy) gets that
    /// copy sealed again to it alone (`reseal_for_new_readers`).
    sealed_to: Mutex<HashSet<DeviceId>>,
}

/// A command sent: the device it went to, and who waits for its result.
type Awaited = (DeviceId, SyncSender<CommandResult>);

/// The copies' IDs seen, and their order, to forget the oldest.
type Seen = (HashSet<[u8; 16]>, VecDeque<[u8; 16]>);

/// What the group's root that leaves with others in the group saw of
/// each peer since it wrote their removals (`Mesh::farewell`).
#[derive(Default)]
struct Farewell {
    /// Records went to it.
    told: HashSet<DeviceId>,
    /// Its hello came after the records went to it: it took them.
    answered: HashSet<DeviceId>,
    /// Its connection ended.
    gone: HashSet<DeviceId>,
}

struct Conn {
    peer: DeviceId,
    tls: Mutex<tls::Session>,
    sock: TcpStream,
    tx: SyncSender<Vec<u8>>,
    closed: AtomicBool,
    /// The device with the lower ID dialed it.
    lower_dialed: bool,
    /// The tunnel's pre-shared keys this connection gives (`crate::hubkey`).
    tunnel_psks: TunnelPsks,
    /// It came from away: the hub took it from its tunnel
    /// (`accept_tunneled`), or a blind relay or a guest's tunnel joined it
    /// (`accept_checked`). Its socket's address is the loopback's or the
    /// hub's then, not the peer's.
    away: bool,
    /// The peer's member key, as TLS showed it.
    point: [u8; 65],
}

impl Conn {
    /// Whether the peer and this member meet over the internet: a connection
    /// from away, or one with a tunnel address, fd00:cbb::/32.
    fn tunneled(&self) -> bool {
        self.away
            || matches!(self.sock.peer_addr().map(|a| a.ip()), Ok(std::net::IpAddr::V6(a)) if a.octets()[..4] == [0xfd, 0x00, 0x0c, 0xbb])
    }
}

/// The tunnel's pre-shared keys a member connection gives (A-22): one for
/// this device as the hub and the peer as its client, one for the peer as
/// the hub. None from a connection whose key exchange was not the hybrid
/// one, or whose secret could not be exported.
#[derive(Clone, Copy, Default)]
struct TunnelPsks {
    as_hub: Option<cbb_core::hubkey::Psk>,
    to_hub: Option<cbb_core::hubkey::Psk>,
}

impl TunnelPsks {
    fn of(x: &tls::Exporter, session: &tls::Session, me: &DeviceId, peer: &DeviceId) -> TunnelPsks {
        use cbb_core::hubkey;
        let hybrid = hubkey::hybrid(session.kx_group());
        let one = |hub: &DeviceId, device: &DeviceId| {
            let mut out = cbb_core::secret::Zeroizing::new([0u8; 32]);
            let (h, d) = (cbb_core::format::DeviceId(hub.0), cbb_core::format::DeviceId(device.0));
            x.export(hubkey::EXPORTER_LABEL, &hubkey::context(&h, &d), &mut out[..]).ok()?;
            hubkey::psk(&out, hybrid)
        };
        TunnelPsks { as_hub: one(me, peer), to_hub: one(peer, me) }
    }
}

impl Conn {
    fn close(&self) {
        if !self.closed.swap(true, Ordering::SeqCst) {
            let _ = self.sock.shutdown(Shutdown::Both);
        }
    }

    fn write(&self, frame: &[u8]) -> io::Result<()> {
        let mut s = self.tls.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        s.write(frame).map_err(|e| io::Error::other(e.for_log()))?;
        tls::flush(&mut s, &self.sock)
    }
}

/// Reads plaintext from a connection, waiting on the socket without the
/// TLS lock.
struct Reader<'a> {
    c: &'a Conn,
    buf: Vec<u8>,
    /// A deadline for all that is read, as for an intro; None waits as
    /// the socket's timeout says, read by read.
    until: Option<Instant>,
}

impl Read for Reader<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        loop {
            {
                let s = &mut *self.c.tls.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let n = s.read(out);
                if n > 0 || out.is_empty() || s.peer_closed() {
                    return Ok(n);
                }
            }
            self.buf.resize(16 << 10, 0);
            if let Some(until) = self.until {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "the intro did not come in time"));
                }
                self.c.sock.set_read_timeout(Some(left))?;
            }
            let n = (&self.c.sock).read(&mut self.buf).map_err(|e| match e.kind() {
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("nothing came for {} s, not even a ping", TIMEOUT.as_secs()),
                ),
                _ => e,
            })?;
            if n == 0 {
                return Ok(0);
            }
            let mut s = self.c.tls.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let fed = s.feed(&self.buf[..n]);
            tls::flush(&mut s, &self.c.sock)?;
            fed.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.for_log()))?;
        }
    }
}

/// A pairing's first frame (`join::first_frame`) on sock: within
/// `discovery::HELLO_TIMEOUT` from another device of the local network, as
/// its handshake had to start; within the handshake's time from the
/// loopback address, where a joiner comes from far through a tunnel or a
/// relay.
fn first_frame(sock: TcpStream, session: tls::Session, exporter: cbb_core::join::PairExporter) -> Result<Pairing> {
    let near = sock.peer_addr().is_ok_and(|a| !a.ip().to_canonical().is_loopback());
    let wait = if near { crate::discovery::HELLO_TIMEOUT } else { HANDSHAKE_TIMEOUT };
    sock.set_read_timeout(Some(wait)).map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
    let mut conn = tls::Stream::new(session, sock);
    let first = crate::join::first_frame(&mut conn)?;
    let (session, sock) = conn.into_parts();
    Ok(Pairing { sock, session, exporter, first })
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn ping() -> Vec<u8> {
    frame::write(&Value::Map(vec![(frame::FIELD_T, Value::Uint(m::T_PING))]))
}

fn result_frame(id: &[u8; 16], by: &DeviceId, status: u64, reason: &str, why: &str) -> Vec<u8> {
    let mut f = vec![
        (frame::FIELD_T, Value::Uint(cbb_core::msg::tables::T_RESULT)),
        (2, Value::Bytes(id)),
        (3, Value::Bytes(&by.0)),
        (4, Value::Uint(status)),
    ];
    // A reason the message would not carry (a control character, over
    // 256 bytes) is cleaned to one it does (section 15).
    let reason = cbb_core::wire::clean_reason(reason);
    if !reason.is_empty() {
        f.push((5, Value::Text(&reason)));
    }
    if !why.is_empty() {
        f.push((7, Value::Text(why)));
    }
    frame::write(&Value::Map(f))
}

/// What opens a copy in a push while the phone's app is closed
/// (`Mesh::push_opening`).
pub struct PushOpening {
    /// The sealing secrets, by epoch.
    pub sealing: Vec<(u64, cbb_core::secret::Zeroizing<[u8; 32]>)>,
    /// Each device's member key (encoded), rights and whether it is frozen.
    pub origins: Vec<(Vec<u8>, u64, bool)>,
    /// How old an ordinary copy may be and still show.
    pub window_ms: u64,
    /// Whether the group is stopped here: nothing opens.
    pub halted: bool,
    pub too_old: bool,
}

impl Mesh {
    /// Opens the member of the group kept in dir, with the device's own
    /// keys; an error when the device is in no group.
    pub fn open(dir: &Path, own: Own, log: Arc<dyn Fn(&str) + Send + Sync>) -> Result<Arc<Mesh>> {
        let local = crate::set::local_key(dir)?;
        let set =
            crate::set::load(dir, &local)?.ok_or_else(|| Error::msg(cbb_core::en!("this device is in no group")))?;
        let store = FileStore::load(dir, &local, own.member.clone())?;
        let marks = match std::fs::read(dir.join(MARKS_FILE)) {
            Ok(b) => Marks::decode(&b).map_err(|r| Error::msg(cbb_core::en!("{} is damaged: {}", MARKS_FILE, r)))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Marks::default(),
            Err(e) => return Err(Error::with(cbb_core::en!("cannot read {}", MARKS_FILE), e)),
        };
        let clock = Clock::new(Box::new(crate::uptime::wall_ms), Timestamp::default(), None);
        let faces = Faces::open(dir, &set.state(), log.clone())?;
        let (saved, loaded) = push::PushSaved::open(dir, set.state().group, log.clone());
        let push_saved = Arc::new(saved);
        let (statements, book) = (Statements::load(dir)?, Book::load(dir)?);
        Ok(Arc::new_cyclic(|me| {
            let push_faces = Arc::new(push::PushFaces::new(me.clone()));
            Mesh {
                push: push::Sender::start(push_faces.clone(), push_saved.clone(), loaded, log.clone()),
                push_faces,
                push_saved,
                applied: Mutex::new(push::Applied::of(&set.state())),
                statements: Mutex::new(statements),
                statement_came: std::sync::Condvar::new(),
                book: Mutex::new(book),
                store: Mutex::new(store),
                marks: Mutex::new(marks),
                own: RwLock::new(Arc::new(own)),
                dir: dir.to_path_buf(),
                local,
                set: Arc::new(Mutex::new(set)),
                kept: Mutex::new(HashMap::new()),
                unsent: Mutex::new(None),
                current: Mutex::new(None),
                seen: Mutex::new((HashSet::new(), VecDeque::new())),
                content: Arc::new(Store::open(dir)),
                fetches: Mutex::new(HashMap::new()),
                conns: Mutex::new(HashMap::new()),
                intros: Mutex::new(cbb_core::join::intro::Limiter::default()),
                intros_waiting: AtomicUsize::new(0),
                held_hubs: Mutex::new(HashMap::new()),
                sealed_to: Mutex::new(HashSet::new()),
                hellos: Mutex::new(HashMap::new()),
                farewell: Mutex::new(None),
                farewell_moved: Condvar::new(),
                reach_in: Mutex::new(HashMap::new()),
                reach_out: Mutex::new(HashMap::new()),
                admin_offer: Mutex::new(None),
                archives: Mutex::new(HashMap::new()),
                clock,
                hello: RwLock::new(Hello::default()),
                lifetimes: RwLock::new(Lifetimes {
                    secret_ms: crate::board::SECRET_TTL_MS,
                    ttl_ms: crate::board::COPY_TTL_MS,
                }),
                on_copy: RwLock::new(None),
                on_command: RwLock::new(None),
                on_set: RwLock::new(None),
                on_other: RwLock::new(None),
                own_push: Mutex::new(None),
                renewed: Mutex::new(Vec::new()),
                on_connected: RwLock::new(Vec::new()),
                on_evidence: RwLock::new(None),
                on_peer_hello: RwLock::new(None),
                on_change: RwLock::new(Vec::new()),
                on_pair: RwLock::new(None),
                waiting: Mutex::new(HashMap::new()),
                releases: RwLock::new(None),
                entries: RwLock::new(None),
                faces,
                faces_sending: Mutex::new(()),
                hub_forwarders: crate::faces::HubForwarders::open(dir),
                log,
                closed: AtomicBool::new(false),
            }
        }))
    }

    fn logf(&self, s: &str) {
        (self.log)(s)
    }

    /// The state directory the group is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// This device's own keys.
    pub fn own(&self) -> Arc<Own> {
        self.own.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Takes this device's keys anew, as the state directory holds them
    /// after its admin key was renewed (D-141); the member key stays.
    pub fn set_own(&self, own: Own) {
        *self.own.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::new(own);
    }

    /// Keeps a keys statement a device brought (a joiner's first) and
    /// passes it on to every peer.
    pub fn take_statement(&self, envelope: &[u8]) -> Result<()> {
        let msgs = {
            let mut st = self.statements.lock().unwrap();
            if !st.add(envelope)? {
                return Ok(());
            }
            st.save()?;
            st.messages()
        };
        self.statement_came.notify_all();
        for f in msgs {
            self.broadcast(&f, None);
        }
        self.send_unsent();
        Ok(())
    }

    /// This device's ID.
    pub fn device(&self) -> DeviceId {
        self.own().device()
    }

    /// The group's state now.
    pub fn state(&self) -> State {
        self.set.lock().unwrap_or_else(std::sync::PoisonError::into_inner).state()
    }

    /// The set, under its lock.
    pub fn set(&self) -> Arc<Mutex<RecordSet>> {
        self.set.clone()
    }

    pub fn on_copy(&self, f: OnCopy) {
        *self.on_copy.write().unwrap() = Some(f);
    }

    pub fn on_command(&self, f: OnCommand) {
        *self.on_command.write().unwrap() = Some(f);
    }

    pub fn on_set(&self, f: OnSet) {
        *self.on_set.write().unwrap() = Some(f);
    }

    pub fn on_other(&self, f: OnOther) {
        *self.on_other.write().unwrap() = Some(f);
    }

    /// Adds what runs when a member connection is up: sync over the internet
    /// and the attestations each add one.
    pub fn on_connected(&self, f: OnConnected) {
        self.on_connected.write().unwrap().push(f);
    }

    /// Where an `evidence` message (t 19) goes, apart from the other
    /// messages the service takes, since attestations run without sync
    /// over the internet.
    pub fn on_evidence(&self, f: OnOther) {
        *self.on_evidence.write().unwrap() = Some(f);
    }

    /// Called with the peer each time a hello from it arrives, once
    /// `hellos` holds it.
    pub fn on_peer_hello(&self, f: OnConnected) {
        *self.on_peer_hello.write().unwrap() = Some(f);
    }

    /// Adds what runs when something an app's state shows may have
    /// changed (docs/api.md, "The app's state").
    pub fn on_change(&self, f: OnChange) {
        self.on_change.write().unwrap().push(f);
    }

    /// Tells the hooks of [`Mesh::on_change`].
    pub fn tell_change(&self) {
        for f in self.on_change.read().unwrap().iter() {
            f();
        }
    }

    /// Where a pairing on the member port goes while a window is open;
    /// None closes such connections.
    pub fn on_pair(&self, f: Option<OnPair>) {
        *self.on_pair.write().unwrap() = f;
    }

    /// Sends a frame to a connected device: false when it is not connected
    /// or its queue is full.
    pub fn send(&self, to: &DeviceId, frame: Vec<u8>) -> bool {
        self.send_to(to, frame)
    }

    /// What this device shows a relay of 0.6 whose key has one of pins, at
    /// now_ms (`Faces::for_relay`).
    pub fn relay_credentials(
        &self,
        state: &State,
        member: &[u8],
        pins: &[[u8; 32]],
        now_ms: u64,
    ) -> Option<(crate::faces::Server, crate::faces::ForRelay)> {
        self.faces.for_relay(state, member, pins, now_ms)
    }

    /// What this device, as a hub, shows the forwarder of pin `pin` now
    /// (`Faces::for_hub`).
    #[cfg(feature = "tunnel")]
    pub fn hub_credential(&self, pin: &[u8; 32]) -> Option<crate::forward::HubCredential> {
        self.faces.for_hub(pin, crate::uptime::wall_ms().max(0) as u64)
    }

    /// Whether a device may be a hub of this one: a device of the group,
    /// not frozen, that holds an admin key or that the root's hubs record
    /// names.
    pub fn may_be_hub(&self, id: &DeviceId) -> bool {
        self.state().may_be_hub(id)
    }

    /// The group's hubs in the order in which they serve (`State::hub_order`).
    pub fn hub_order(&self) -> Vec<DeviceId> {
        self.state().hub_order()
    }

    /// What this device's hellos say of it beyond the exchange's fields;
    /// a change goes to the peers connected in a new hello at once, as a
    /// mute or a quick action turned on must.
    pub fn set_hello(&self, h: Hello) {
        let changed = {
            let mut cur = self.hello.write().unwrap();
            let changed = *cur != h;
            *cur = h;
            changed
        };
        if changed {
            let hello = self.hello_frame(&self.set.lock().unwrap());
            self.broadcast(&hello, None);
        }
    }

    /// The signed release and entry points this member holds, which its
    /// hellos name and it passes to a peer that holds older ones.
    pub fn with_signed(&self, releases: Arc<Releases>, entries: Arc<Entries>) {
        *self.releases.write().unwrap() = Some(releases);
        *self.entries.write().unwrap() = Some(entries);
    }

    /// The signed entry points this member holds, once with_signed gave
    /// them.
    pub fn entries(&self) -> Option<Arc<Entries>> {
        self.entries.read().unwrap().clone()
    }

    /// The signed release this member holds, once with_signed gave it.
    pub fn releases(&self) -> Option<Arc<Releases>> {
        self.releases.read().unwrap().clone()
    }

    /// Takes a release the user gave (cbb update brings it), as
    /// put_entries takes entry points; a newer one that offers a version
    /// is logged, as the old member does. Whether it was newer.
    pub fn put_release(&self, v: &serde_json::value::RawValue) -> Result<bool> {
        let r = self.releases().ok_or_else(|| Error::msg(cbb_core::en!("this member keeps no release")))?;
        let now = crate::uptime::wall_ms();
        let newer = r.take(v, now).map_err(|e| e.context(cbb_core::en!("the release does not check out")))?;
        if newer {
            if let Some(v) = r.version(now).filter(|v| crate::releases::offered(v)) {
                self.logf(&cbb_core::said!("CBB {v} is available; cbb update installs it"));
            }
            let hello = self.hello_frame(&self.set.lock().unwrap());
            self.broadcast(&hello, None);
            self.offer_signed(None);
        }
        Ok(newer)
    }

    /// Takes entry points the user gave (cbb update brings them): when
    /// they are newer than those held, the peers hear of them in a new
    /// hello and ask, as for entry points a peer sent. Whether they were
    /// newer.
    pub fn put_entries(&self, v: &serde_json::value::RawValue) -> Result<bool> {
        let e = self.entries().ok_or_else(|| Error::msg(cbb_core::en!("this member keeps no entry points")))?;
        let newer = e
            .take(v, crate::uptime::wall_ms())
            .map_err(|e| e.context(cbb_core::en!("the entry points do not check out")))?;
        if newer {
            let hello = self.hello_frame(&self.set.lock().unwrap());
            self.broadcast(&hello, None);
            self.offer_signed(None);
            // A project's server with a new key gets its face now, not at
            // the next period's beat.
            self.refresh_faces(&self.state());
        }
        Ok(newer)
    }

    /// The lifetimes copies are judged by.
    pub fn set_lifetimes(&self, l: Lifetimes) {
        *self.lifetimes.write().unwrap() = l;
    }

    /// Sets the largest blob this member serves through the group's
    /// tunnel, and fetches as a hub for its clients (`cbb config
    /// max-copy-away`).
    pub fn set_away_limit(&self, n: u64) {
        self.content.set_away_limit(n);
    }

    /// The largest blob served through the group's tunnel.
    pub fn away_limit(&self) -> u64 {
        self.content.away_limit()
    }

    /// The last hello of each device connected now.
    pub fn hellos(&self) -> HashMap<DeviceId, Hello> {
        self.hellos.lock().unwrap().clone()
    }

    /// The release archives the devices seen since the service started
    /// update from, each once, in order: only names as
    /// packaging/archive.sh makes them (`cbb_core::wire::archive_name_valid`).
    pub fn archives(&self) -> Vec<String> {
        let mut out: Vec<String> = self.archives.lock().unwrap().values().cloned().collect();
        out.sort();
        out.dedup();
        out
    }

    /// The tunnel's pre-shared key the connection with `peer` gives
    /// (`crate::hubkey`): with this device as the hub (`as_hub`), or with
    /// the peer as the hub; None while not connected, or from a connection
    /// whose key exchange was not the hybrid one.
    pub fn tunnel_psk(&self, peer: &DeviceId, as_hub: bool) -> Option<cbb_core::hubkey::Psk> {
        let c = self.conns.lock().unwrap().get(peer)?.tunnel_psks;
        if as_hub { c.as_hub } else { c.to_hub }
    }

    /// The address the connection with peer comes from, while connected.
    pub fn peer_addr(&self, peer: &DeviceId) -> Option<std::net::SocketAddr> {
        self.conns.lock().unwrap().get(peer)?.sock.peer_addr().ok()
    }

    /// The devices connected now.
    pub fn connected(&self) -> Vec<DeviceId> {
        self.conns.lock().unwrap().keys().copied().collect()
    }

    /// Keeps this device's sealing keys current (`keystore::rotate`); a new
    /// epoch's statement is kept and goes to every peer.
    pub fn rotate(&self) -> Result<()> {
        // The server credentials' period is renewed on the same beat.
        self.refresh_faces(&self.state());
        let group = self.state().group;
        let now = crate::uptime::wall_ms().max(0) as u64;
        let made = keystore::rotate(&mut *self.store.lock().unwrap(), &group, now, Some(now))
            .map_err(|e| e.context(cbb_core::en!("cannot change the sealing key")))?
            .made;
        if let Some(env) = made {
            let msgs = {
                let mut st = self.statements.lock().unwrap();
                st.add(&env)?;
                st.save()?;
                st.messages()
            };
            for f in msgs {
                self.broadcast(&f, None);
            }
        }
        Ok(())
    }

    /// The group's server credentials this member keeps.
    pub fn faces(&self) -> &Faces {
        &self.faces
    }

    /// Brings the server credentials up to date as far as this device can
    /// (`Faces::refresh`), a face for each of the group's servers (the
    /// project's, the group's own relays and its hubs' forwarders,
    /// `faces::group_servers`), and sends what it signed to every peer.
    pub fn refresh_faces(&self, state: &State) {
        let own = self.own();
        let root = own.root.as_deref().filter(|r| state.is_root(&Key::es256(r.public()).hash()));
        self.refresh_faces_with(state, root);
    }

    /// refresh_faces with the group's root key that a phone's app holds and
    /// hands over for it (after Face ID or the passcode), so that a root
    /// phone signs the server credentials' period as the root computer
    /// does; an error when it is not the group's current root key.
    pub fn refresh_faces_by(&self, root: &dyn cbb_core::identity::ExternalKey) -> Result<()> {
        let state = self.state();
        if !state.is_root(&Key::es256(root.public()).hash()) {
            return Err(Error::msg(cbb_core::en!("the key is not the group's current root key")));
        }
        self.refresh_faces_with(&state, Some(root));
        Ok(())
    }

    /// Where the periods of the group's server credentials stand on its
    /// root (`Faces::periods`): due when the root should sign a new one,
    /// overdue when a server of the group has none that has not expired.
    /// Both false on a device that is not the root's.
    pub fn periods(&self) -> (bool, bool) {
        let state = self.state();
        if state.root_device != Some(self.device()) {
            return (false, false);
        }
        let servers = self.group_servers(&state, true);
        self.faces.periods(&state, &servers, crate::uptime::wall_ms().max(0) as u64)
    }

    /// The servers the group shows a face of its own (`faces::group_servers`);
    /// only the root makes faces, so only on it do its hubs' forwarders count.
    fn group_servers(&self, state: &State, root: bool) -> Vec<crate::faces::Server> {
        let project = crate::faces::project_servers(self.entries().as_deref(), crate::uptime::wall_ms());
        let forwarders = if root { self.hub_forwarders.servers(state) } else { Vec::new() };
        crate::faces::group_servers(state, project, forwarders)
    }

    fn refresh_faces_with(&self, state: &State, root: Option<&dyn cbb_core::identity::ExternalKey>) {
        // A removed or frozen device's push registration goes with it,
        // and the push service's previous face is kept for those under it.
        self.prune_push(state);
        let root_here = root.is_some() || state.root_device == Some(self.device());
        let own = self.own();
        let s = Signers { member: &*own.member, root, root_here, secret: self.faces.secret() };
        let servers = self.group_servers(state, root_here);
        let sending = self.faces_sending.lock().unwrap();
        match self.faces.refresh(state, &s, &servers) {
            Ok(signed) => {
                for (server, envs) in signed {
                    for f in Faces::messages(&server, &envs) {
                        self.broadcast(&f, None);
                    }
                }
            }
            Err(e) => self.logf(&cbb_core::said!("cbb: the server credentials: {}", e.for_log())),
        }
        drop(sending);
        self.push_faces.look(self, state);
    }

    /// Whether this device holds the group's current root key.
    pub fn is_root(&self) -> bool {
        self.own().root.as_deref().is_some_and(|r| self.state().is_root(&Key::es256(r.public()).hash()))
    }

    /// Notes the forwarders of the hub `hub` (none forgets them), as the
    /// root's hub command names them or its own hub serves with: each gets
    /// a face of its own.
    pub fn set_hub_forwarders(&self, hub: DeviceId, servers: Vec<crate::faces::Server>) -> Result<()> {
        if self.hub_forwarders.set(hub, servers)? {
            self.refresh_faces(&self.state());
        }
        Ok(())
    }

    /// Takes message `member-credentials` from a peer: the new ones go on
    /// to the other peers, and may want this device's server key or new
    /// lists.
    fn take_credentials(&self, conn: &Conn, msg: &[u8]) -> Result<()> {
        let (server, envs) = Faces::read_message(msg)?;
        let state = self.state();
        let fresh = self.faces.add(&state, &hex(&conn.peer.0[..4]), &server, &envs);
        if !fresh.is_empty() {
            for f in Faces::messages(&server, &fresh) {
                self.broadcast(&f, Some(&conn.peer));
            }
            self.refresh_faces(&state);
        }
        Ok(())
    }

    /// Writes records as this device's root or admin key
    /// (`writers::signer`): f writes them on the set under its lock, then
    /// they are kept and passed on. An error when this device signs none.
    pub fn write<T>(
        &self,
        f: impl FnOnce(&mut RecordSet, &dyn cbb_core::identity::ExternalKey) -> Result<T>,
    ) -> Result<T> {
        let out = {
            let mut set = self.set.lock().unwrap();
            let st = set.state();
            let own = self.own();
            let signer = crate::writers::signer(&own, &st).ok_or_else(|| {
                Error::msg(cbb_core::en!("this device holds neither the group's root key nor an admin key"))
            })?;
            self.noting(&mut set, signer, f)?
        };
        self.changed()?;
        Ok(out)
    }

    /// f on the set, with the records signer wrote in it added to the log
    /// of what this device signed (`signed`).
    fn noting<T>(
        &self,
        set: &mut RecordSet,
        signer: &dyn cbb_core::identity::ExternalKey,
        f: impl FnOnce(&mut RecordSet, &dyn cbb_core::identity::ExternalKey) -> Result<T>,
    ) -> Result<T> {
        let h = Key::es256(signer.public()).hash();
        let before = signed::ids_of(set, &h);
        let out = f(set, signer)?;
        signed::note(&self.dir, set, &h, &before, &|s| self.logf(s));
        Ok(out)
    }

    /// As write, with a key the caller holds (a phone's admin or root key,
    /// which its app signs with): the records judge whether it may.
    pub fn write_by<T>(
        &self,
        signer: &dyn cbb_core::identity::ExternalKey,
        f: impl FnOnce(&mut RecordSet, &dyn cbb_core::identity::ExternalKey) -> Result<T>,
    ) -> Result<T> {
        let out = {
            let mut set = self.set.lock().unwrap();
            self.noting(&mut set, signer, f)?
        };
        self.changed()?;
        Ok(out)
    }

    /// The group's end by its root, which leaves with others in the group
    /// (`cbb leave -force`, D-83): f writes the removals, signed by signer
    /// (an app's key) or else by this device's own (`writers::signer`).
    /// Unlike `write`, the connections stay: each peer connected now asks
    /// for what changed, as after any write, and takes what the records give
    /// a removed device, its own removal (docs/protocol.md, section 10).
    /// This waits until every one of them took it and said so with its
    /// hello, or hung up, or until wait passed. Gives f's result and the
    /// devices that took their removal. The caller closes the member then.
    pub fn farewell<T>(
        &self,
        signer: Option<&dyn cbb_core::identity::ExternalKey>,
        f: impl FnOnce(&mut RecordSet, &dyn cbb_core::identity::ExternalKey) -> Result<T>,
        wait: Duration,
    ) -> Result<(T, Vec<DeviceId>)> {
        *self.farewell.lock().unwrap() = Some(Farewell::default());
        let peers: Vec<DeviceId> = self.conns.lock().unwrap().keys().copied().collect();
        let written = (|| {
            let out = {
                let mut set = self.set.lock().unwrap();
                let st = set.state();
                let own = self.own();
                let signer = match signer {
                    Some(s) => s,
                    None => crate::writers::signer(&own, &st)
                        .ok_or_else(|| Error::msg("this device holds neither the group's root key nor an admin key"))?,
                };
                self.noting(&mut set, signer, f)?
            };
            self.changed()?;
            Ok(out)
        })();
        let out = match written {
            Ok(out) => out,
            Err(e) => {
                *self.farewell.lock().unwrap() = None;
                return Err(e);
            }
        };
        let fw = self.farewell_wait(&peers, wait);
        let reached: Vec<DeviceId> = peers
            .into_iter()
            .filter(|p| fw.told.contains(p) && (fw.answered.contains(p) || fw.gone.contains(p)))
            .collect();
        Ok((out, reached))
    }

    /// Waits until each of peers answered or hung up, or until wait
    /// passed, and ends the farewell: what the peers did.
    fn farewell_wait(&self, peers: &[DeviceId], wait: Duration) -> Farewell {
        let until = Instant::now().checked_add(wait).unwrap_or_else(Instant::now);
        let mut held = self.farewell.lock().unwrap();
        loop {
            let fw = held.as_ref().expect("the farewell runs");
            if peers.iter().all(|p| fw.answered.contains(p) || fw.gone.contains(p)) {
                break;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            held = self.farewell_moved.wait_timeout(held, left).unwrap().0;
        }
        held.take().expect("the farewell runs")
    }

    /// This device's word that it leaves the group (`cbb leave`, D-153),
    /// signed with its member key and sent to every peer connected now,
    /// which takes it out of the group and passes the word on, to the
    /// devices away too when they connect. This waits until every one of
    /// them sent the word back or hung up, or until wait passed, and gives
    /// those that sent it back. The group's root says nothing (it leaves
    /// alone or removes the others first, `farewell`), nor does a device the
    /// records do not list. The caller closes the member then.
    pub fn say_left(&self, wait: Duration) -> Result<Vec<DeviceId>> {
        let st = self.state();
        let me = self.device();
        if st.root_device == Some(me) || st.device(&me).is_none() {
            return Ok(Vec::new());
        }
        let now = crate::uptime::wall_ms().max(1) as u64;
        let word = cbb_core::left::sign(&*self.own().member, &st.group, now)
            .map_err(|e| Error::msg(cbb_core::en!("cannot sign the word that this device leaves: {}", e)))?;
        let f = cbb_core::left::message(&word).map_err(|r| Error::msg(r.to_string()))?;
        *self.farewell.lock().unwrap() = Some(Farewell::default());
        let peers: Vec<DeviceId> = self.conns.lock().unwrap().keys().copied().collect();
        self.broadcast(&f, None);
        let fw = self.farewell_wait(&peers, wait);
        Ok(peers.into_iter().filter(|p| fw.answered.contains(p)).collect())
    }

    /// The messages that carry the words of the devices that left, to pass
    /// on.
    fn left_messages(&self) -> Vec<Vec<u8>> {
        let set = self.set.lock().unwrap();
        set.lefts().filter_map(|(_, env)| cbb_core::left::message(env).ok()).collect()
    }

    /// A device's word that it left the group (D-153): taken when the
    /// records list it and the word checks, kept with the set, and passed
    /// on to every peer, the one it came from too, which so learns that it
    /// arrived; the device goes from the group's state, so its connection
    /// ends. This device's own word coming back tells that the peer took it
    /// (`say_left`).
    fn take_left(&self, conn: &Conn, msg: &[u8]) -> Result<()> {
        let from = hex(&conn.peer.0[..4]);
        let word = match cbb_core::left::of_message(msg) {
            Ok(w) => w,
            Err(e) => {
                self.logf(&cbb_core::said!("ignored message {} from {}: {e}", m::T_LEFT, from));
                return Ok(());
            }
        };
        if cbb_core::left::read(&word).is_ok_and(|(l, _)| l.device() == self.device()) {
            let peer = conn.peer;
            self.farewell_note(|fw| {
                fw.answered.insert(peer);
            });
            return Ok(());
        }
        let (device, new) = {
            let mut set = self.set.lock().unwrap();
            let device = cbb_core::left::read(&word)
                .ok()
                .and_then(|(l, _)| set.records_state().device(&l.device()).map(|d| d.name.clone()));
            let new = match set.take_left(&word) {
                Ok(n) => n,
                Err(e) => {
                    self.logf(&cbb_core::said!("ignored a word that a device left, from {}: {e}", from));
                    return Ok(());
                }
            };
            if new {
                self.save_set(&set)?;
                self.statements.lock().unwrap().prune(&set.state());
                if let Some(f) = &*self.on_set.read().unwrap() {
                    f(&set);
                }
                self.refresh_faces(&set.state());
                self.push_events(&set);
            }
            (device.unwrap_or_default(), new)
        };
        if !new {
            return Ok(());
        }
        self.logf(&cbb_core::said!("{} left the group by itself; the word came from {}", device, from));
        if let Ok(f) = cbb_core::left::message(&word) {
            // Back to the sender at once, before its connection ends below.
            let _ = conn.write(&f);
            self.broadcast(&f, Some(&conn.peer));
        }
        self.take_held_hubs();
        self.reseal_for_new_readers();
        self.drop_refused();
        Ok(())
    }

    /// Notes what a peer did while the group ends (`farewell`).
    fn farewell_note(&self, f: impl FnOnce(&mut Farewell)) {
        if let Some(fw) = self.farewell.lock().unwrap().as_mut() {
            f(fw);
            self.farewell_moved.notify_all();
        }
    }

    /// Records this device wrote (by its own keys, through the set's
    /// writers): kept and passed on with a hello to every peer.
    pub fn changed(&self) -> Result<()> {
        let set = self.set.lock().unwrap();
        self.save_set(&set)?;
        if let Some(f) = &*self.on_set.read().unwrap() {
            f(&set);
        }
        self.refresh_faces(&set.state());
        self.push_events(&set);
        let hello = self.hello_frame(&set);
        drop(set);
        self.take_held_hubs();
        self.reseal_for_new_readers();
        // The peers the records refuse now go first: they get nothing more,
        // not even the hello that would draw the new records.
        self.drop_refused();
        self.broadcast(&hello, None);
        Ok(())
    }

    /// Ends the connections with peers the records refuse now, such as a
    /// device just removed or frozen: the group keeps no connection with
    /// it, and it need not learn why (docs/protocol.md, section 10).
    fn drop_refused(&self) {
        // The group's end keeps them until they took their removals.
        if self.farewell.lock().unwrap().is_some() {
            return;
        }
        let state = self.state();
        let own = self.own().hash();
        for c in self.conns.lock().unwrap().values() {
            if let Standing::Refused(why) = standing(&state, &own, &c.point) {
                self.logf(&cbb_core::said!("ended the connection with {}: {why}", hex(&c.peer.0[..4])));
                c.close();
            }
        }
    }

    fn hello_frame(&self, set: &RecordSet) -> Vec<u8> {
        let mut h = self.hello.read().unwrap().clone();
        let now = crate::uptime::wall_ms();
        if let Some(r) = &*self.releases.read().unwrap() {
            (h.release_keys_seq, h.release_seq) = r.order(now);
        }
        if let Some(e) = &*self.entries.read().unwrap() {
            (h.entries_keys_seq, h.entries_seq) = e.order(now);
        }
        h.wall_ms = now.max(0) as u64;
        link::hello_with(set, h.fields())
    }

    /// On a peer's hello: the release and entry points this member holds,
    /// when the peer's are older.
    fn on_hello(&self, conn: &Conn, h: &Hello) {
        self.hellos.lock().unwrap().insert(conn.peer, h.clone());
        // A member is online, and so reached, once its hello came.
        self.send_reach();
        if cbb_core::wire::archive_name_valid(&h.device.archive) {
            self.archives.lock().unwrap().insert(conn.peer, h.device.archive.clone());
        }
        if let Some(f) = &*self.on_peer_hello.read().unwrap() {
            f(&conn.peer);
        }
        self.tell_change();
        self.offer_newer(conn, h);
    }

    /// The release and entry points this member holds, to the peers
    /// connected whose last hello names older ones (all but `except`, which
    /// sent them): once this member took newer ones, as a peer's hello
    /// that comes later gets them.
    fn offer_signed(&self, except: Option<&DeviceId>) {
        let hellos = self.hellos();
        let conns: Vec<Arc<Conn>> = self.conns.lock().unwrap().values().cloned().collect();
        for c in conns.iter().filter(|c| Some(&c.peer) != except) {
            if let Some(h) = hellos.get(&c.peer) {
                self.offer_newer(c, h);
            }
        }
    }

    /// Sends the peer of conn the release and entry points this member
    /// holds when its hello h names older ones.
    fn offer_newer(&self, conn: &Conn, h: &Hello) {
        let now = crate::uptime::wall_ms();
        if let Some(r) = &*self.releases.read().unwrap()
            && crate::releases::newer(r.order(now), (h.release_keys_seq, h.release_seq))
            && let Some(f) = r.current(now).and_then(|v| files_frame(m::T_RELEASE, RELEASE_FILES, &v))
        {
            let _ = conn.tx.try_send(f);
        }
        if let Some(e) = &*self.entries.read().unwrap()
            && crate::entries::newer(e.order(now), (h.entries_keys_seq, h.entries_seq))
            && let Some(f) = e.current(now).and_then(|v| files_frame(m::T_ENTRIES, ENTRIES_FILES, &v))
        {
            let _ = conn.tx.try_send(f);
        }
    }

    fn take_signed(&self, conn: &Conn, t: u64, msg: &[u8]) -> Result<()> {
        let now = crate::uptime::wall_ms();
        let (files, what) =
            if t == m::T_RELEASE { (RELEASE_FILES, "release") } else { (ENTRIES_FILES, "entry points") };
        let v = files_value(msg, files).ok_or_else(|| Error::msg(cbb_core::en!("the {} do not decode", what)))?;
        let taken = if t == m::T_RELEASE {
            self.releases.read().unwrap().as_ref().map(|r| r.take(&v, now))
        } else {
            self.entries.read().unwrap().as_ref().map(|e| e.take(&v, now))
        };
        match taken {
            Some(Ok(true)) => {
                if t == m::T_ENTRIES {
                    self.logf(&cbb_core::said!("cbb: took newer entry points from {}", hex(&conn.peer.0)));
                }
                // Newer here: passed on to the others with a new hello.
                let hello = self.hello_frame(&self.set.lock().unwrap());
                self.broadcast(&hello, Some(&conn.peer));
                self.offer_signed(Some(&conn.peer));
                if t == m::T_ENTRIES {
                    // As put_entries: the project's servers' faces follow.
                    self.refresh_faces(&self.state());
                }
            }
            Some(Err(e)) => self.logf(&cbb_core::said!(
                "the {what} from {} were not taken: {}",
                hex(&conn.peer.0[..4]),
                e.for_log()
            )),
            Some(Ok(false)) | None => {}
        }
        Ok(())
    }

    /// Sets this device's own registration for push: frame is message
    /// `push` (t 28) as the core's `push_registration` made it, sent as it
    /// is to every member connected now and to each one that connects
    /// later; None stops sending one. A frame members would refuse is
    /// refused here.
    pub fn set_own_push(&self, frame: Option<Vec<u8>>) -> Result<()> {
        if let Some(f) = &frame {
            let msg = cbb_core::format::frame::read(f, cbb_core::format::frame::LIMIT_MEMBER)
                .map_err(|_| Error::msg(cbb_core::en!("the push registration is no frame")))?;
            if msg.t != cbb_core::push::T_PUSH || cbb_core::push::Registration::read(&msg.map).is_err() {
                return Err(Error::msg(cbb_core::en!("the push registration is no message push")));
            }
            self.broadcast(f, None);
        }
        *self.own_push.lock().unwrap() = frame;
        Ok(())
    }

    /// Message `push-renew` (t 29) from a member: the push service asks
    /// this device to register again for the slot's group.
    fn take_renew(&self, msg: &[u8]) {
        let Ok((_, v, _)) = cbb_core::msg::read_noted(msg) else { return };
        let Ok(r) = cbb_core::push::read_renew(&v) else { return };
        let mut q = self.renewed.lock().unwrap();
        if let Some(old) = q.iter_mut().find(|(s, _)| *s == r.0) {
            // One per slot; `ahead` once said stays said.
            old.1 |= r.1;
        } else {
            q.push(r);
        }
    }

    /// What opens a copy in a push to this phone while its app is closed
    /// (`push_open`, docs/core-api.md, "Push"), for the app's push vault:
    /// the sealing secrets of the epochs this device holds, the group's
    /// devices as origins, the window of an ordinary copy and its standing.
    pub fn push_opening(&self) -> PushOpening {
        let state = self.state();
        let sealing = {
            use cbb_core::keystore::KeyStore as _;
            let store = self.store.lock().unwrap();
            store
                .epochs()
                .iter()
                .filter_map(|e| store.sealing(e.epoch).map(|s| (e.epoch, cbb_core::secret::Zeroizing::new(s))))
                .collect()
        };
        let origins = state.devices.iter().map(|d| (d.key.encode(), d.rights, d.frozen)).collect();
        PushOpening {
            sealing,
            origins,
            window_ms: state.ttl_ms.unwrap_or(cbb_core::records::body::DEFAULT_COPY_TTL_MS),
            halted: state.stopped(),
            too_old: state.too_old,
        }
    }

    /// The `push-renew` messages members sent since the last call, as
    /// (slot, ahead), one per slot.
    pub fn take_renewals(&self) -> Vec<([u8; 16], bool)> {
        std::mem::take(&mut *self.renewed.lock().unwrap())
    }

    fn broadcast(&self, f: &[u8], except: Option<&DeviceId>) {
        let conns: Vec<Arc<Conn>> = self.conns.lock().unwrap().values().cloned().collect();
        for c in conns {
            if Some(&c.peer) != except {
                let _ = c.tx.try_send(f.to_vec());
            }
        }
    }

    fn send_to(&self, id: &DeviceId, f: Vec<u8>) -> bool {
        match self.conns.lock().unwrap().get(id) {
            Some(c) => c.tx.try_send(f).is_ok(),
            None => false,
        }
    }

    /// Seals content to the group's readers and sends it to every peer.
    /// False when the group has no reader for it.
    pub fn copy(&self, content: &Content) -> Result<bool> {
        let time = self.clock.now();
        let sent = self.copy_at(content, time)?;
        // Kept until a reader's statement comes; a later copy replaces it.
        *self.unsent.lock().unwrap() = (!sent).then(|| (content.clone(), time));
        Ok(sent)
    }

    /// Sends the copy this device made while it held no reader's keys, at
    /// the time it was copied, now that a statement came: the readers
    /// judge it by that time, as any copy.
    fn send_unsent(&self) {
        let Some((content, time)) = self.unsent.lock().unwrap().clone() else { return };
        match self.copy_at(&content, time) {
            Ok(true) => {
                let mut u = self.unsent.lock().unwrap();
                // Unless a newer copy took its place meanwhile.
                if u.as_ref().is_some_and(|(_, t)| *t == time) {
                    *u = None;
                }
            }
            Ok(false) => {}
            Err(e) => {
                self.logf(&cbb_core::said!("cbb: sending the copy made before a reader was known: {}", e.for_log()))
            }
        }
    }

    /// Keeps the copy id, in frame, as the current copy when it was signed
    /// after the one kept.
    pub(crate) fn set_current(&self, time: Timestamp, id: [u8; 16], frame: &[u8]) {
        let mut c = self.current.lock().unwrap();
        if c.as_ref().is_none_or(|(t, _, _)| time > *t) {
            *c = Some((time, id, frame.to_vec()));
        }
    }

    /// The current copy for a peer whose connection just opened. One this
    /// device made is sealed again to the peer alone, by the records and
    /// statements as they are now: nothing when the peer reads it no more
    /// (`resealed`). One taken from another member goes as its maker
    /// sealed it, to its readers then; a peer not among them cannot open
    /// it and asks the maker, which seals it again as here. A peer the
    /// records refuse, removed or frozen, never gets this far: the TLS
    /// handshake refuses it (`judge`), and `drop_refused` ends a
    /// connection open when the records come to refuse it. The peer judges
    /// the copy as any other (`copies::fresh`): one older than a copy it
    /// holds, or one it has seen, it drops.
    fn current_for(&self, peer: &DeviceId) -> Option<Vec<u8>> {
        let (_, id, f) = self.current.lock().unwrap().clone()?;
        if self.kept.lock().unwrap().contains_key(&id) { self.resealed(&id, peer) } else { Some(f) }
    }

    /// Seals content, copied at time, to the group's readers and sends it:
    /// false when the group has no reader for it.
    fn copy_at(&self, content: &Content, time: Timestamp) -> Result<bool> {
        let state = self.state();
        let now = crate::uptime::wall_ms().max(0) as u64;
        let made =
            sealed::make(&*self.own().member, &state, &self.statements.lock().unwrap(), content, time, Some(now))?;
        let Some((frame, kept)) = made else { return Ok(false) };
        *self.sealed_to.lock().unwrap() = self.statements.lock().unwrap().sealing(&state).into_keys().collect();
        let kept_id = kept.made.id;
        self.see(&kept_id);
        self.kept.lock().unwrap().insert(kept_id, kept);
        if !content.is_secret() {
            self.set_current(time, kept_id, &frame);
        }
        self.broadcast(&frame, None);
        if let Ok(msg) = frame::read(&frame, frame::LIMIT_MEMBER) {
            self.push_copy(&msg.map, push::Role::Origin);
        }
        Ok(true)
    }

    /// Notes a copy's ID: true when it was not seen before.
    fn see(&self, id: &[u8; 16]) -> bool {
        let mut s = self.seen.lock().unwrap();
        if !s.0.insert(*id) {
            return false;
        }
        s.1.push_back(*id);
        while s.1.len() > SEEN_COPIES {
            if let Some(old) = s.1.pop_front() {
                s.0.remove(&old);
            }
        }
        true
    }

    /// Sends a command to device `to`, signed by `signer` (a key this
    /// device holds), and waits for its result.
    pub fn command(
        &self,
        signer: &dyn cbb_core::identity::ExternalKey,
        to: DeviceId,
        kind: u64,
        orders: Option<&[u8]>,
    ) -> Result<CommandResult> {
        let state = self.state();
        if orders.is_some() {
            self.wait_statement(&state, &to);
        }
        let now = crate::uptime::wall_ms().max(0) as u64;
        let f =
            self.book.lock().unwrap().send(signer, &state, &self.statements.lock().unwrap(), to, kind, orders, now)?;
        let id = command_id(&f).ok_or_else(|| Error::msg(cbb_core::en!("the command has no ID")))?;
        let (tx, rx) = mpsc::sync_channel(1);
        self.waiting.lock().unwrap().insert(id, (to, tx));
        if !self.send_to(&to, f) {
            self.waiting.lock().unwrap().remove(&id);
            return Err(Error::msg(cbb_core::en!("the device is not connected")));
        }
        let r = rx.recv_timeout(RESULT_WAIT);
        self.waiting.lock().unwrap().remove(&id);
        r.map_err(|_| Error::msg(cbb_core::en!("the device did not answer the command")))
    }

    /// Waits up to STATEMENT_WAIT for the keys statement of `to`, a
    /// device of the group that just joined: its statement comes soon
    /// after, over its connection once it is made or from a peer, and a
    /// command's orders are sealed to it.
    fn wait_statement(&self, state: &State, to: &DeviceId) {
        if state.device(to).is_none_or(|d| d.frozen) {
            return;
        }
        let until = Instant::now().checked_add(STATEMENT_WAIT);
        let mut st = self.statements.lock().unwrap();
        while !st.sealing(state).contains_key(to) {
            let left = until.map_or(Duration::ZERO, |u| u.saturating_duration_since(Instant::now()));
            if left.is_zero() {
                return;
            }
            st = self.statement_came.wait_timeout(st, left).unwrap().0;
        }
    }

    /// The TLS configuration this member's server side takes members with.
    pub fn server_config(&self) -> Result<tls::rustls::ServerConfig> {
        bykey::server(&self.own().tls_key()?, self.judge(), cbb_core::alpn::MEMBER, &tls::clock())
    }

    fn client_config(&self, expect: Option<DeviceId>) -> Result<tls::rustls::ClientConfig> {
        let expect = expect.map(|d| cbb_core::format::DeviceId(d.0));
        bykey::client(&self.own().tls_key()?, expect, self.judge(), cbb_core::alpn::MEMBER, &tls::clock())
    }

    fn judge(&self) -> bykey::Judge {
        let set = self.set.clone();
        let own = self.own().hash();
        bykey::by_standing(
            move |p| standing(&set.lock().unwrap_or_else(std::sync::PoisonError::into_inner).state(), &own, p),
            true,
        )
    }

    /// Dials a member at addr (the device `expect`, when known) and runs
    /// the connection until it ends: the device it was with.
    pub fn dial(self: &Arc<Self>, addr: SocketAddr, expect: Option<DeviceId>) -> Result<DeviceId> {
        self.dial_as(addr, expect, false)
    }

    /// As `dial`, for a member over the internet: addr is the local end of a
    /// way through the hub's tunnel or a blind relay.
    pub fn dial_away(self: &Arc<Self>, addr: SocketAddr, expect: Option<DeviceId>) -> Result<DeviceId> {
        self.dial_as(addr, expect, true)
    }

    fn dial_as(self: &Arc<Self>, addr: SocketAddr, expect: Option<DeviceId>, away: bool) -> Result<DeviceId> {
        let sock = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT)
            .map_err(|e| Error::with(cbb_core::en!("cannot reach {}", addr), e))?;
        sock.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        let (cfg, exporter) = bykey::exporting_client(self.client_config(expect)?);
        let mut s = tls::Session::client(Arc::new(cfg), bykey::unsent_name())?;
        tls::handshake(&mut s, &sock, "the handshake failed")?;
        self.run(sock, s, true, away, Some(&exporter))
    }

    /// Takes a connection a member made and runs it until it ends: the
    /// device it was with.
    pub fn accept(self: &Arc<Self>, sock: TcpStream) -> Result<DeviceId> {
        sock.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        let (cfg, exporter) = bykey::exporting_server(self.server_config()?);
        let mut s = tls::Session::server(Arc::new(cfg))?;
        tls::handshake(&mut s, &sock, "the handshake failed")?;
        self.run(sock, s, false, false, Some(&exporter))
    }

    /// As `accept`, for a connection this hub took from its tunnel: what it
    /// serves there is capped by its limit over the internet.
    #[cfg(feature = "tunnel")]
    pub fn accept_tunneled(self: &Arc<Self>, sock: TcpStream, from: std::net::Ipv6Addr) -> Result<DeviceId> {
        sock.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        let (cfg, exporter) = bykey::exporting_server(self.server_config()?);
        let mut s = tls::Session::server(Arc::new(cfg))?;
        tls::handshake(&mut s, &sock, "the handshake failed")?;
        // The device of the certificate must be the one whose tunnel the
        // connection came through, so that no device uses another's tunnel
        // key (docs/protocol.md, section 11).
        let point = bykey::peer_key(s.peer_certificates())
            .ok_or_else(|| Error::msg(cbb_core::en!("the peer showed no key")))?;
        let peer = Key::es256(point.to_vec()).device_id();
        if crate::tunnel::addr(&hex(&peer.0)) != Some(from) {
            let _ = sock.shutdown(std::net::Shutdown::Both);
            return Err(Error::msg(cbb_core::en!("{} came through another device's tunnel", hex(&peer.0[..4]))));
        }
        self.run(sock, s, false, true, Some(&exporter))
    }

    /// As `accept`, with a check of the device the peer's certificate
    /// names before the connection is served: a blind relay's call only from
    /// the device the relay said calls.
    pub fn accept_checked(self: &Arc<Self>, sock: TcpStream, check: &dyn Fn(&DeviceId) -> bool) -> Result<DeviceId> {
        sock.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        let (cfg, exporter) = bykey::exporting_server(self.server_config()?);
        let mut s = tls::Session::server(Arc::new(cfg))?;
        tls::handshake(&mut s, &sock, "the handshake failed")?;
        let point = bykey::peer_key(s.peer_certificates())
            .ok_or_else(|| Error::msg(cbb_core::en!("the peer showed no key")))?;
        let peer = Key::es256(point.to_vec()).device_id();
        if !check(&peer) {
            let _ = sock.shutdown(std::net::Shutdown::Both);
            return Err(Error::msg(cbb_core::en!("{} is not the caller this listener expects", hex(&peer.0[..4]))));
        }
        self.run(sock, s, false, true, Some(&exporter))
    }

    /// The server's side of a pairing handshake (`cbb-pair/3` alone) on a
    /// connection that may only pair: a guest's through the hub's tunnel
    /// (docs/protocol.md, section 12). Gives the connection, its session
    /// and the pairing exporter.
    pub fn pair_handshake(&self, sock: TcpStream) -> Result<Pairing> {
        sock.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        let cfg = bykey::server(&self.own().tls_key()?, bykey::any_key(), cbb_core::alpn::PAIR, &tls::clock())?;
        let (cfg, exporter) = bykey::exporting_server(cfg);
        let mut s = tls::Session::server(Arc::new(cfg))?;
        tls::handshake(&mut s, &sock, "the handshake failed")?;
        if !cbb_core::alpn::is_pair(s.alpn_protocol()) {
            return Err(Error::msg(cbb_core::en!("the device did not ask to pair")));
        }
        let x = bykey::pairing_exporter(&s, &exporter)?;
        first_frame(sock, s, x)
    }

    /// Takes a connection on the member port, where members connect
    /// (`cbb/4`) and a device that joins pairs (`cbb-pair/3`): a member by
    /// its standing in the records, a pairing to the open window. The
    /// device a member connection was with; None for a pairing.
    pub fn accept_port(self: &Arc<Self>, sock: TcpStream) -> Result<Option<DeviceId>> {
        self.accept_port_with(sock, &mut || {})
    }

    /// As `accept_port`; handshaken is called once the handshake is over,
    /// whether it worked or not.
    pub fn accept_port_with(
        self: &Arc<Self>,
        sock: TcpStream,
        handshaken: &mut dyn FnMut(),
    ) -> Result<Option<DeviceId>> {
        sock.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        let mut cfg = bykey::server(&self.own().tls_key()?, bykey::any_key(), cbb_core::alpn::MEMBER, &tls::clock())?;
        cfg.alpn_protocols = vec![cbb_core::alpn::MEMBER.to_vec(), cbb_core::alpn::PAIR.to_vec()];
        let (cfg, exporter) = bykey::exporting_server(cfg);
        let mut s = tls::Session::server(Arc::new(cfg))?;
        let shook = tls::handshake(&mut s, &sock, "the handshake failed");
        let pairs = shook.is_ok() && cbb_core::alpn::is_pair(s.alpn_protocol());
        if !pairs {
            handshaken();
        }
        shook?;
        if pairs {
            const CLOSED: &str = cbb_core::en!("a device asked to pair, but no pairing window is open");
            if self.on_pair.read().unwrap().is_none() {
                handshaken();
                return Err(Error::msg(CLOSED));
            }
            // The first frame comes while the connection holds its
            // handshake slot, which bounds the connections that wait.
            let p = bykey::pairing_exporter(&s, &exporter).and_then(|x| first_frame(sock, s, x));
            handshaken();
            let p = p?;
            return match &*self.on_pair.read().unwrap() {
                Some(f) => {
                    f(p);
                    Ok(None)
                }
                None => Err(Error::msg(CLOSED)),
            };
        }
        let point = bykey::peer_key(s.peer_certificates())
            .ok_or_else(|| Error::msg(cbb_core::en!("the peer showed no key")))?;
        (self.judge())(&point).map_err(|why| Error::msg(cbb_core::en!("the peer was refused: {}", why)))?;
        self.run(sock, s, false, false, Some(&exporter)).map(Some)
    }

    /// Runs a member connection until it ends; dialed says this device
    /// dialed it. A new connection to a peer replaces the old one, as a
    /// reconnect does, unless the old one was dialed by the device with the
    /// lower ID and this one was not: when both dial at once, the two keep
    /// the same connection, and neither is left without one.
    fn run(
        self: &Arc<Self>,
        sock: TcpStream,
        session: tls::Session,
        dialed: bool,
        away: bool,
        exporter: Option<&tls::Exporter>,
    ) -> Result<DeviceId> {
        let point = bykey::peer_key(session.peer_certificates())
            .ok_or_else(|| Error::msg(cbb_core::en!("the peer showed no key")))?;
        let peer_key = Key::es256(point.to_vec());
        let peer = peer_key.device_id();
        let tunnel_psks = exporter.map(|x| TunnelPsks::of(x, &session, &self.device(), &peer));
        let lower_dialed = dialed == (self.device().0 < peer.0);
        sock.set_read_timeout(Some(TIMEOUT)).map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        // A peer that stops reading ends the connection rather than holding
        // the writer, and the TLS lock with it, for ever.
        sock.set_write_timeout(Some(TIMEOUT)).map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
        let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(QUEUE_LEN);
        let w = sock.try_clone().map_err(|e| Error::with(cbb_core::en!("cannot use the connection"), e))?;
        let conn = Arc::new(Conn {
            peer,
            tls: Mutex::new(session),
            sock: w,
            tx,
            closed: AtomicBool::new(false),
            lower_dialed,
            tunnel_psks: tunnel_psks.unwrap_or_default(),
            away,
            point,
        });
        // The intro (docs/protocol.md, section 6, "The intro"): a peer whose
        // key this device does not know yet must send its intro before
        // anything else, and gets through only when its records make it a
        // member. To a member, this device first sends its own, since it
        // cannot tell whether the peer knows its key yet; a key no record
        // names gets nothing, not even that.
        let mut standing_now = standing(&self.state(), &self.own().hash(), &point);
        if matches!(standing_now, Standing::Unknown) {
            sock.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
                .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
            if let Err(e) = self.take_intro(&conn, dialed) {
                conn.close();
                return Err(e.context(cbb_core::en!("{} is not a device of the group here", hex(&peer.0[..4]))));
            }
            sock.set_read_timeout(Some(TIMEOUT))
                .map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
            standing_now = standing(&self.state(), &self.own().hash(), &point);
        }
        // A peer that stands only because the group is halted, or because
        // it holds the proof of a fork, connects only to give and take the
        // records (docs/protocol.md, section 6): no hello fields, statements,
        // copy, credentials or push, and it is no connected device.
        if matches!(standing_now, Standing::Halted | Standing::ForkProof) {
            return self.records_only(&conn, rx, point);
        }
        if matches!(standing_now, Standing::Member(_))
            && let Some(f) = self.intro_frame()
        {
            conn.write(&f).map_err(|e| Error::with(cbb_core::en!("cannot send the intro"), e))?;
        }
        {
            let mut conns = self.conns.lock().unwrap();
            // A member that stops takes no new connection: one made in its
            // last moments, as a peer dials it again after its goodbye,
            // would stay open on the peer's side behind a forwarder, the
            // member online there although it is gone.
            if self.is_closed() {
                conn.close();
                return Err(Error::msg(cbb_core::en!("this device is stopping")));
            }
            if let Some(old) = conns.get(&peer)
                && old.lower_dialed
                && !lower_dialed
                && !old.closed.load(Ordering::SeqCst)
            {
                conn.close();
                return Ok(peer);
            }
            if let Some(old) = conns.insert(peer, conn.clone()) {
                old.close();
            }
        }
        // Each connection with the address it went to or came from.
        if let Ok(addr) = sock.peer_addr() {
            self.logf(&cbb_core::said!("connected to {} at {addr}", hex(&peer.0)));
        }
        let writer = {
            let conn = conn.clone();
            std::thread::spawn(move || {
                loop {
                    match rx.recv_timeout(PING_EVERY) {
                        Ok(f) => {
                            if conn.write(&f).is_err() {
                                break;
                            }
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            if conn.closed.load(Ordering::SeqCst) || conn.write(&ping()).is_err() {
                                break;
                            }
                        }
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
                conn.close();
            })
        };
        // The hello, then every statement held.
        {
            let set = self.set.lock().unwrap();
            let _ = conn.tx.try_send(self.hello_frame(&set));
        }
        for f in self.statements.lock().unwrap().messages() {
            let _ = conn.tx.try_send(f);
        }
        // The words of the devices that left by themselves (D-153), which
        // a peer that was away has not heard.
        for f in self.left_messages() {
            let _ = conn.tx.try_send(f);
        }
        // The current copy, after the statements, which a peer that reads
        // it may need first; one it has seen it drops.
        if let Some(f) = self.current_for(&peer) {
            let _ = conn.tx.try_send(f);
        }
        for f in self.faces.all_messages() {
            let _ = conn.tx.try_send(f);
        }
        self.push.connected(&peer);
        for (_, f) in self.push.renewals(&peer) {
            let _ = conn.tx.try_send(f);
        }
        if let Some(f) = self.own_push.lock().unwrap().clone() {
            let _ = conn.tx.try_send(f);
        }
        for f in self.on_connected.read().unwrap().iter() {
            f(&peer);
        }
        self.offer_admin_to(&peer);
        self.send_reach();
        let mut x = Exchange::new(self.own().hash(), point);
        let mut reader = Reader { c: &conn, buf: Vec::new(), until: None };
        let end = loop {
            let msg = match media::read_any(&mut reader) {
                Ok(media::In::Msg(m)) => m,
                Ok(media::In::Chunk(c)) => {
                    self.take_chunk(peer, c);
                    continue;
                }
                Err(e) => break e,
            };
            if let Err(e) = self.take(&conn, &mut x, &msg) {
                break e;
            }
        };
        let gone = {
            let mut conns = self.conns.lock().unwrap();
            let ours = conns.get(&peer).is_some_and(|c| Arc::ptr_eq(c, &conn));
            if ours {
                conns.remove(&peer);
                self.hellos.lock().unwrap().remove(&peer);
            }
            ours
        };
        if gone {
            self.reach_gone(&peer);
            self.tell_change();
        }
        conn.close();
        self.farewell_note(|fw| {
            fw.gone.insert(peer);
        });
        self.push.left(&peer);
        drop(conn);
        let _ = writer.join();
        self.logf(&cbb_core::said!("the connection with {} ended: {}", hex(&peer.0[..4]), end.details()));
        Ok(peer)
    }

    /// Runs a connection that exchanges the records only: the hello with
    /// the set's digest alone and the exchange's answers. The peer's first
    /// ping (it had nothing more to send) or any other message ends it.
    fn records_only(
        self: &Arc<Self>,
        conn: &Arc<Conn>,
        rx: mpsc::Receiver<Vec<u8>>,
        point: [u8; 65],
    ) -> Result<DeviceId> {
        let peer = conn.peer;
        let writer = {
            let conn = conn.clone();
            std::thread::spawn(move || {
                loop {
                    match rx.recv_timeout(PING_EVERY) {
                        Ok(f) => {
                            if conn.write(&f).is_err() {
                                break;
                            }
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            if conn.closed.load(Ordering::SeqCst) || conn.write(&ping()).is_err() {
                                break;
                            }
                        }
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
                conn.close();
            })
        };
        let hello = link::hello_with(&self.set.lock().unwrap(), Vec::new());
        let _ = conn.tx.try_send(hello);
        let mut x = Exchange::new(self.own().hash(), point);
        let mut reader = Reader { c: conn, buf: Vec::new(), until: None };
        let end = loop {
            let msg = match media::read_any(&mut reader) {
                Ok(media::In::Msg(m)) => m,
                Ok(media::In::Chunk(_)) => {
                    break Error::msg(cbb_core::en!("a peer that only exchanges records sent a chunk"));
                }
                Err(e) => break e,
            };
            match self.take_records(conn, &mut x, &msg) {
                Ok(None) => {}
                // A peer pings once it had nothing to send for a while: the
                // exchange is over.
                Ok(Some(m::T_PING)) => break Error::msg(cbb_core::en!("the peer has nothing more to exchange")),
                Ok(Some(m::T_BYE)) => break Error::msg(cbb_core::en!("the peer said goodbye")),
                Ok(Some(t)) => {
                    break Error::msg(cbb_core::en!("a peer that only exchanges records sent message {}", t));
                }
                Err(e) => break e,
            }
        };
        conn.close();
        self.farewell_note(|fw| {
            fw.gone.insert(peer);
        });
        let _ = writer.join();
        self.logf(&cbb_core::said!("the records' exchange with {} ended: {}", hex(&peer.0[..4]), end.details()));
        Ok(peer)
    }

    /// This device's intro: its own record and the records that prove it
    /// up to the group's first root (`cbb_core::join::intro::Intro::of`),
    /// as a frame; none when the records do not make this device a member.
    fn intro_frame(&self) -> Option<Vec<u8>> {
        let msg = {
            let set = self.set.lock().unwrap();
            let state = set.state();
            cbb_core::join::intro::Intro::of(&set, &state, &self.own().hash(), None).ok()?.message()
        };
        let v = cbb_core::format::cbor::decode(&msg).ok()?;
        Some(frame::write(&v))
    }

    /// Takes the first message of a peer whose key the records do not name
    /// yet: its intro, whose records are kept only when every signature
    /// checks up to this device's root and the peer then stands as a member.
    /// A connection that a member made counts against the intros its
    /// address and network may send (`intro::Limiter`).
    fn take_intro(&self, conn: &Conn, dialed: bool) -> Result<()> {
        use cbb_core::join::intro::{Intro, Refusal};
        // From away the socket's address is the loopback's or the hub's,
        // shared by every device there: such an intro counts under the
        // address the peer's device has in the group's tunnel.
        let from = if conn.away {
            crate::tunnel_addr(&hex(&conn.peer.0)).map(std::net::IpAddr::V6)
        } else {
            conn.sock.peer_addr().ok().map(|a| a.ip())
        };
        if !dialed
            && let Some(a) = from
            && !self.intros.lock().unwrap().allow(a, crate::uptime::wall_ms().max(0) as u64)
        {
            return Err(Error::msg(cbb_core::en!("too many intros from {}", a)));
        }
        // A key this device does not know: at most a few such connections
        // wait at once, each for its intro within one deadline in all, and
        // an intro's frame is no larger than the widest intro.
        let Some(_waiting) = Waiting::take(&self.intros_waiting, MAX_INTROS_WAITING) else {
            return Err(Error::msg(cbb_core::en!("too many devices wait to show their intro")));
        };
        let mut reader = Reader { c: conn, buf: Vec::new(), until: Some(Instant::now() + HANDSHAKE_TIMEOUT) };
        let msg = match media::read_limited(&mut reader, cbb_core::join::intro::MAX_FRAME)? {
            media::In::Msg(m) => m,
            media::In::Chunk(_) => return Err(Error::msg(cbb_core::en!("it sent no intro first"))),
        };
        // A device in no group that restores it with the recovery key asks
        // for the set in place of an intro (docs/protocol.md, section 6).
        if cbb_core::join::restore::type_of(&msg) == Some(cbb_core::join::restore::T_ASK) {
            return self.serve_restore(conn, &msg, &mut reader);
        }
        let intro = Intro::read(&msg)
            .map_err(|r| Error::msg(cbb_core::en!("it sent no intro first, or one that breaks {}", r)))?;
        let hello = {
            let mut set = self.set.lock().unwrap();
            let new = intro.check(&set, &self.own().hash(), &conn.point).map_err(|r| {
                Error::msg(match r {
                    Refusal::TooBig => "its intro is too large",
                    Refusal::Broken => "its intro holds a record that does not check",
                    Refusal::NotMember => "its intro does not make it a member",
                })
            })?;
            if new.is_empty() {
                return Ok(());
            }
            for r in new {
                set.insert(r).map_err(|e| {
                    Error::msg(cbb_core::en!("cannot keep a record of its intro: {}", format!("{:?}", e)))
                })?;
            }
            self.save_set(&set)?;
            self.statements.lock().unwrap().prune(&set.state());
            if let Some(f) = &*self.on_set.read().unwrap() {
                f(&set);
            }
            self.refresh_faces(&set.state());
            self.push_events(&set);
            self.hello_frame(&set)
        };
        self.logf(&cbb_core::said!("took the intro of {}", hex(&conn.peer.0[..4])));
        self.broadcast(&hello, None);
        self.take_held_hubs();
        self.reseal_for_new_readers();
        Ok(())
    }

    /// Serves a device that restores the group with its recovery key
    /// (`cbb_core::join::restore`): its ask must prove the group's K1 over
    /// both TLS keys; it gets the whole set in a Welcome, as a device of the
    /// group would, and sends back a change of root that makes it the root,
    /// which is kept as any change of root and answered with `done`. The
    /// connection then ends: the device dials again as the root.
    fn serve_restore(&self, conn: &Conn, ask: &[u8], reader: &mut Reader<'_>) -> Result<()> {
        use cbb_core::join::{restore, welcome};
        let asker = Key::es256(conn.point.to_vec()).hash();
        let me = self.own().hash();
        let now = crate::uptime::wall_ms().max(0) as u64;
        let frames = {
            let set = self.set.lock().unwrap();
            restore::check_ask(ask, set.recovery(), &asker, &me)
                .map_err(|r| Error::msg(cbb_core::en!("its proof of the group's recovery key breaks {}", r)))?;
            let st = set.state();
            if st.stopped() {
                return Err(Error::msg(cbb_core::en!("the group is stopped: it cannot be restored from here")));
            }
            let (w, parts) = welcome::Welcome::build(&set, &st, &me, &me, now)
                .map_err(|_| Error::msg(cbb_core::en!("the group's records are too large to send")))?;
            let mut frames = vec![restore::set_message(&w)];
            frames.extend(parts.iter().map(welcome::part_message));
            frames
        };
        self.logf(&cbb_core::said!(
            "{} holds the group's recovery key and restores the group from here",
            hex(&conn.peer.0[..4])
        ));
        for f in &frames {
            conn.write(f).map_err(|e| Error::with(cbb_core::en!("cannot send the group's records"), e))?;
        }
        reader.until = Some(Instant::now() + RESTORE_WAIT);
        let msg = match media::read_limited(reader, frame::LIMIT_MEMBER)? {
            media::In::Msg(m) => m,
            media::In::Chunk(_) => return Err(Error::msg(cbb_core::en!("it sent no change of root"))),
        };
        let v = cbb_core::format::cbor::decode(&msg).map_err(|r| Error::msg(r.to_string()))?;
        if v.get(frame::FIELD_T).and_then(Value::as_uint) != Some(welcome::T_RECORDS) {
            return Err(Error::msg(cbb_core::en!("it sent no change of root")));
        }
        let v = cbb_core::msg::read_map(&cbb_core::msg::tables::RECORDS, &v).map_err(|r| Error::msg(r.to_string()))?;
        let (records, lists) = welcome::read_part(&v).map_err(|r| Error::msg(r.to_string()))?;
        {
            let mut set = self.set.lock().unwrap();
            let lists: Vec<&[u8]> = lists.iter().map(Vec::as_slice).collect();
            set.take_part(&records, &lists);
            let st = set.state();
            let root = st.root_device.and_then(|d| st.device(&d));
            if root.map(|d| d.key.hash()) != Some(asker) {
                return Err(Error::msg(cbb_core::en!("its change does not make it the group's root")));
            }
        }
        self.changed()?;
        conn.write(&restore::done_message())
            .map_err(|e| Error::with(cbb_core::en!("cannot say the change was kept"), e))?;
        self.logf(&cbb_core::said!("{} is the group's root now, by the group's recovery key", hex(&conn.peer.0[..4])));
        conn.close();
        Ok(())
    }

    /// Seals this device's current copy again to each device that has
    /// gained a sealing key since it was sealed: after a change of root, for
    /// one, a copy made before a device's keys statement or record arrived
    /// left that device out, and nothing else would bring it the copy.
    fn reseal_for_new_readers(&self) {
        let Some((_, id, _)) = self.current.lock().unwrap().clone() else { return };
        if !self.kept.lock().unwrap().contains_key(&id) {
            return;
        }
        // The state first: holding the statements while taking the set
        // would invert the lock order.
        let state = self.state();
        let now: HashSet<DeviceId> = self.statements.lock().unwrap().sealing(&state).into_keys().collect();
        let fresh: Vec<DeviceId> = {
            let mut sealed = self.sealed_to.lock().unwrap();
            let fresh = now.difference(&sealed).copied().filter(|d| *d != self.device()).collect();
            *sealed = now;
            fresh
        };
        // To a connected reader directly: the members between have seen the
        // copy's ID and pass it on no more; one not connected gets it
        // sealed again when its connection opens (`current_for`).
        for d in fresh {
            if let Some(f) = self.resealed(&id, &d)
                && self.send_to(&d, f)
            {
                self.logf(&cbb_core::said!("sealed the current copy again to {}, a reader since", hex(&d.0[..4])));
            }
        }
    }

    /// Takes each held hubs message whose sender the records now make a
    /// hub, while it is still connected; a message of a peer that left is
    /// dropped, and one whose sender may still not be a hub waits on.
    fn take_held_hubs(&self) {
        if self.held_hubs.lock().unwrap().is_empty() {
            return;
        }
        let state = self.state();
        let connected: HashSet<DeviceId> = self.conns.lock().unwrap().keys().copied().collect();
        let ready: Vec<(DeviceId, cbb_core::hubkey::HubSays)> = {
            let mut held = self.held_hubs.lock().unwrap();
            held.retain(|peer, _| connected.contains(peer));
            let ids: Vec<DeviceId> = held.keys().filter(|p| state.may_be_hub(p)).copied().collect();
            ids.into_iter().filter_map(|p| held.remove(&p).map(|m| (p, m))).collect()
        };
        for (peer, says) in ready {
            self.logf(&cbb_core::said!("took the held message 16 from {}", hex(&peer.0[..4])));
            if let Some(f) = &*self.on_other.read().unwrap() {
                f(&peer, cbb_core::msg::tables::T_HUBS, &cbb_core::hubkey::hubs_message(says));
            }
        }
    }

    fn take(&self, conn: &Conn, x: &mut Exchange, msg: &[u8]) -> Result<()> {
        let other = self.take_records(conn, x, msg)?;
        match other {
            None => {
                if let Ok((m::T_HELLO, v, _)) = cbb_core::msg::read_noted(msg) {
                    self.on_hello(conn, &Hello::read(&v));
                }
                Ok(())
            }
            Some(m::T_PING) => Ok(()),
            Some(cbb_core::msg::tables::T_CREDENTIALS) => self.take_credentials(conn, msg),
            Some(cbb_core::push::T_PUSH) => {
                self.take_push(&conn.peer, msg);
                Ok(())
            }
            Some(cbb_core::push::T_RENEW) => {
                self.take_renew(msg);
                Ok(())
            }
            Some(t @ (m::T_RELEASE | m::T_ENTRIES)) => self.take_signed(conn, t, msg),
            Some(m::T_BYE) => Err(Error::msg(cbb_core::en!("the peer said goodbye"))),
            Some(cbb_core::msg::wave4::T_KEYS) => self.take_keys(conn, msg),
            Some(copies::T_COPY) => self.take_copy(conn, msg),
            Some(cbb_core::commands::T_COMMAND) => self.take_command(conn, msg),
            Some(cbb_core::msg::tables::T_RESULT) => {
                self.take_result(conn, msg);
                Ok(())
            }
            Some(copies::T_RESEAL) => self.take_reseal(conn, msg),
            Some(m::T_GET) => self.take_get(conn, msg),
            Some(m::T_MISSING) => {
                self.take_missing(conn.peer, msg);
                Ok(())
            }
            // A device's key toward a hub from any current member of the
            // group (in the records, not frozen); what a hub tells the
            // other hubs only from a device that may be a hub, by the
            // records, not by what its hello claims.
            Some(t @ cbb_core::msg::tables::T_TUNNEL)
                if !self.state().device(&conn.peer).is_some_and(|d| !d.frozen) =>
            {
                self.logf(&cbb_core::said!(
                    "ignored message {t} from {}: it is no current member of the group",
                    hex(&conn.peer.0[..4])
                ));
                Ok(())
            }
            Some(t @ cbb_core::msg::tables::T_HUBS) if !self.may_be_hub(&conn.peer) => {
                self.logf(&cbb_core::said!(
                    "held message {t} from {}: the records do not make it a hub of the group yet",
                    hex(&conn.peer.0[..4])
                ));
                let says = match cbb_core::hubkey::read_hubs(msg) {
                    Ok(says) => says,
                    Err(e) => {
                        self.logf(&cbb_core::said!("ignored message {t} from {}: {e}", hex(&conn.peer.0[..4])));
                        return Ok(());
                    }
                };
                let mut held = self.held_hubs.lock().unwrap();
                if held.contains_key(&conn.peer) || held.len() < MAX_HELD_HUBS {
                    held.insert(conn.peer, says);
                }
                Ok(())
            }
            Some(m::T_REACH) => self.take_reach(&conn.peer, msg),
            Some(m::T_LEFT) => self.take_left(conn, msg),
            Some(m::T_ADMIN_OFFER) => {
                self.take_admin_offer(&conn.peer, msg);
                Ok(())
            }
            Some(
                t @ (cbb_core::msg::tables::T_TUNNEL
                | cbb_core::msg::tables::T_HUBS
                | cbb_core::msg::tables::T_GUEST
                | cbb_core::msg::tables::T_WAITING
                | cbb_core::msg::tables::T_DISMISS),
            ) => {
                if let Some(f) = &*self.on_other.read().unwrap() {
                    f(&conn.peer, t, msg);
                }
                Ok(())
            }
            Some(m::T_EVIDENCE) => {
                if let Some(f) = &*self.on_evidence.read().unwrap() {
                    f(&conn.peer, m::T_EVIDENCE, msg);
                }
                Ok(())
            }
            // A message of a later version, or one a member does not take.
            Some(_) => Ok(()),
        }
    }

    /// The records' exchange: a message of it taken, the records it brought
    /// kept and the answers sent; the type of a message that is not the
    /// exchange's, which the caller handles.
    fn take_records(&self, conn: &Conn, x: &mut Exchange, msg: &[u8]) -> Result<Option<u64>> {
        let out = {
            let mut set = self.set.lock().unwrap();
            let out = x.take(&mut set, msg)?;
            if out.changed {
                self.save_set(&set)?;
                self.statements.lock().unwrap().prune(&set.state());
                if let Some(f) = &*self.on_set.read().unwrap() {
                    f(&set);
                }
                self.refresh_faces(&set.state());
                self.push_events(&set);
            }
            out
        };
        if out.changed {
            self.take_held_hubs();
            self.reseal_for_new_readers();
        }
        if let Some((theirs, ours)) = out.stuck {
            self.logf(&cbb_core::said!(
                "the records' exchange passed its rounds: the peer's digest {}, ours {}",
                hex(&theirs),
                hex(&ours)
            ));
        }
        if out.gave || out.other.is_none() {
            let peer = conn.peer;
            self.farewell_note(|fw| {
                if out.gave {
                    fw.told.insert(peer);
                } else if fw.told.contains(&peer) && matches!(cbb_core::msg::read_noted(msg), Ok((m::T_HELLO, _, _))) {
                    fw.answered.insert(peer);
                }
            });
        }
        // The peers that the new records refuse, this one among them, go
        // first: they get nothing more, neither records nor the hello that
        // would draw them.
        if out.changed {
            self.drop_refused();
        }
        if !conn.closed.load(Ordering::SeqCst) {
            for f in out.send {
                let _ = conn.tx.try_send(f);
            }
        }
        if out.changed {
            let hello = self.hello_frame(&self.set.lock().unwrap());
            self.broadcast(&hello, None);
        }
        Ok(out.other)
    }

    fn take_keys(&self, conn: &Conn, msg: &[u8]) -> Result<()> {
        let new = {
            let mut st = self.statements.lock().unwrap();
            let n = st.take_message(msg)?;
            if n > 0 {
                st.save()?;
            }
            n
        };
        if new > 0 {
            // Passed on to the others, as every member does.
            let f = frame::write(&cbb_core::format::cbor::decode(msg).map_err(|r| Error::msg(r.to_string()))?);
            self.broadcast(&f, Some(&conn.peer));
            self.send_unsent();
            self.reseal_for_new_readers();
        }
        Ok(())
    }

    fn take_copy(&self, conn: &Conn, msg: &[u8]) -> Result<()> {
        let state = self.state();
        let now = crate::uptime::wall_ms().max(0) as u64;
        let taken = {
            let store = self.store.lock().unwrap();
            let mut marks = self.marks.lock().unwrap();
            sealed::take(msg, &self.device(), &state, &*store, &mut marks, *self.lifetimes.read().unwrap(), Some(now))
        };
        let taken = match taken {
            Ok(t) => t,
            Err(e) => {
                self.logf(&cbb_core::said!("a copy from {} was not taken: {}", hex(&conn.peer.0[..4]), e.for_log()));
                return Ok(());
            }
        };
        // The copy checked: passed on once to every other peer.
        let f = frame::write(&cbb_core::format::cbor::decode(msg).map_err(|r| Error::msg(r.to_string()))?);
        if let Some(id) = copy_id(msg)
            && self.see(&id)
        {
            self.broadcast(&f, Some(&conn.peer));
        }
        match taken {
            Taken::New { id, content, origin, signed, age_ms, blob } => {
                if !content.is_secret() {
                    self.set_current(signed, id, &f);
                }
                if let Ok((_, v, _)) = cbb_core::msg::read_noted(msg) {
                    self.push_copy(&v, self.push_role_received());
                }
                {
                    let mut marks = self.marks.lock().unwrap();
                    marks.wrote(&origin, signed);
                    let _ = crate::files::write_atomic(&self.dir.join(MARKS_FILE), &marks.encode(), 0o600);
                }
                if let Some(f) = &*self.on_copy.read().unwrap() {
                    f(&Arrived { id, content: *content, origin, age_ms, blob, from: conn.peer });
                }
            }
            Taken::Reseal(f) => {
                let _ = conn.tx.try_send(f);
            }
            Taken::Old(_) | Taken::PassedOn | Taken::Dropped => {}
        }
        Ok(())
    }

    fn take_reseal(&self, conn: &Conn, msg: &[u8]) -> Result<()> {
        let (_, v, _) = cbb_core::msg::read_noted(msg).map_err(|r| Error::msg(cbb_core::en!("reseal breaks {}", r)))?;
        let Some(id) = v.get(2).and_then(Value::as_bytes).and_then(|b| <[u8; 16]>::try_from(b).ok()) else {
            return Ok(());
        };
        // Each ask costs this device a signature and a seal: a reader is
        // sealed one copy again at most `MAX_RESEALS` times on its asking,
        // the bound the reader keeps itself.
        let asked = self.kept.lock().unwrap().get(&id).map(|k| k.resealed.get(&conn.peer).copied().unwrap_or(0));
        if asked.is_some_and(|n| n >= copies::MAX_RESEALS) {
            self.logf(&cbb_core::said!(
                "cbb: a copy was not sealed again for {}: asked too often",
                hex(&conn.peer.0[..4])
            ));
            return Ok(());
        }
        if let Some(f) = self.resealed(&id, &conn.peer) {
            if let Some(k) = self.kept.lock().unwrap().get_mut(&id) {
                let n = k.resealed.entry(conn.peer).or_insert(0);
                *n = n.saturating_add(1);
            }
            let _ = conn.tx.try_send(f);
        }
        Ok(())
    }

    /// The copy id this device made and keeps, sealed again to the peer's
    /// current statement only, when the peer was a reader and still reads:
    /// nothing otherwise.
    fn resealed(&self, id: &[u8; 16], peer: &DeviceId) -> Option<Vec<u8>> {
        let kept = self.kept.lock().unwrap().get(id).cloned()?;
        let state = self.state();
        let sealing = self.statements.lock().unwrap().sealing(&state);
        let readers = copies::readers(&state, &sealing, &kept.content, &self.device(), &[], None);
        let r = readers.into_iter().find(|r| r.id == *peer)?;
        // A copy with a blob keeps its copy key, so that its blob opens.
        let copy = match &kept.k {
            Some(k) => copies::seal_keyed(&*self.own().member, &[r], &kept.made, &kept.content, k),
            None => copies::seal(&*self.own().member, &[r], &kept.made, &kept.content),
        };
        let made = copy
            .map_err(|e| e.context(cbb_core::en!("cannot seal the copy again")))
            .and_then(|c| copies::message(&c).map_err(|r| Error::msg(cbb_core::en!("the copy breaks {}", r))));
        match made {
            Ok(f) => Some(f),
            Err(e) => {
                self.logf(&cbb_core::said!("cbb: {}", e.for_log()));
                None
            }
        }
    }

    fn take_command(&self, conn: &Conn, msg: &[u8]) -> Result<()> {
        let (state, keys) = {
            let set = self.set.lock().unwrap();
            (set.state(), Keys::of(&set))
        };
        let now = crate::uptime::wall_ms().max(0) as u64;
        let taken = {
            let store = self.store.lock().unwrap();
            self.book.lock().unwrap().take(msg, self.device(), &state, &keys, &*store, Some(now))
        };
        match taken {
            Ok(t) => {
                let r = match &*self.on_command.read().unwrap() {
                    Some(f) => f(&t),
                    None => Err(Error::msg(cbb_core::en!("this device carries out no command"))),
                };
                let f = match r {
                    Ok(()) => result_frame(&t.id, &self.device(), 1, "", ""),
                    Err(e) => match e.find::<commands::Refuse>() {
                        Some(r) => {
                            result_frame(&t.id, &self.device(), cbb_core::commands::STATUS_REFUSED, &e.to_string(), r.0)
                        }
                        None => result_frame(&t.id, &self.device(), 3, &e.to_string(), ""),
                    },
                };
                let _ = conn.tx.try_send(f);
            }
            Err(r) => {
                if let Some(e) = &r.fault {
                    self.logf(&cbb_core::said!("a command was not kept: {}", e.for_log()));
                }
                if let Some(f) = r.answer {
                    let _ = conn.tx.try_send(f);
                }
            }
        }
        Ok(())
    }

    /// A command's result, to the command waiting for it; one with a hub's
    /// offer (field 6), the answer to `tunnel`, goes to the service.
    fn take_result(&self, conn: &Conn, msg: &[u8]) {
        let Ok((_, v, _)) = cbb_core::msg::read_noted(msg) else { return };
        if v.get(6).is_some() {
            if let Some(f) = &*self.on_other.read().unwrap() {
                f(&conn.peer, cbb_core::msg::tables::T_RESULT, msg);
            }
            return;
        }
        let Some(id) = v.get(2).and_then(Value::as_bytes).and_then(|b| <[u8; 16]>::try_from(b).ok()) else { return };
        // Taken only from the connection the command went to, whose TLS
        // named the device: the message's own `by` decides nothing.
        let mut waiting = self.waiting.lock().unwrap();
        if waiting.get(&id).is_none_or(|(to, _)| *to != conn.peer) {
            return;
        }
        let Some((_, tx)) = waiting.remove(&id) else { return };
        drop(waiting);
        let r = CommandResult {
            by: conn.peer,
            status: v.get(4).and_then(Value::as_uint).unwrap_or(0),
            reason: v.get(5).and_then(Value::as_text).unwrap_or_default().to_string(),
            // A word this device does not know is as none: the reason says it.
            why: v
                .get(7)
                .and_then(Value::as_text)
                .filter(|w| cbb_core::wire::why::ALL.contains(w))
                .unwrap_or_default()
                .to_string(),
        };
        let _ = tx.try_send(r);
    }

    /// Where a peer stands in the group now.
    pub fn standing_of(&self, point: &[u8; 65]) -> Standing {
        standing(&self.state(), &self.own().hash(), point)
    }

    /// Closes every connection, and takes no more. The group's file is no
    /// longer written: once this returns, a write that began before has
    /// ended, so leaving can delete the file for good.
    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        // Every write holds the set and looks at closed under it: taking
        // the set waits for one that saw it open.
        drop(self.set.lock().unwrap());
        self.push.stop();
        self.close_connections();
    }

    /// Writes the set to the group's file, which the caller holds locked;
    /// nothing once the mesh is closed, as the device may be leaving.
    fn save_set(&self, set: &RecordSet) -> Result<()> {
        if self.is_closed() {
            return Ok(());
        }
        crate::set::save(&self.dir, set, &self.local)
    }

    /// Ends the connection with the device peer, if there is one; it may
    /// connect again.
    pub fn disconnect(&self, peer: &DeviceId) {
        if let Some(c) = self.conns.lock().unwrap().get(peer) {
            c.close();
        }
    }

    /// Ends every connection with a goodbye; new ones are still taken.
    pub fn close_connections(&self) {
        for c in self.conns.lock().unwrap().values() {
            let bye = frame::write(&Value::Map(vec![(frame::FIELD_T, Value::Uint(m::T_BYE))]));
            let _ = c.write(&bye);
            c.close();
        }
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }
}

/// The release's files and their fields in message `release`.
const RELEASE_FILES: &[(&str, u16)] = &[("keys", 2), ("channel", 3), ("release", 4)];
/// The entry points' files and their fields in message `entries`.
const ENTRIES_FILES: &[(&str, u16)] = &[("keys", 2), ("entries", 3)];

/// Message `release` or `entries` from the files held, `{name: file}`:
/// each file's bytes as published.
fn files_frame(t: u64, files: &[(&str, u16)], v: &RawValue) -> Option<Vec<u8>> {
    let map: HashMap<&str, &RawValue> = serde_json::from_str(v.get()).ok()?;
    let mut f = vec![(frame::FIELD_T, Value::Uint(t))];
    for (name, n) in files {
        f.push((*n, Value::Bytes(map.get(name)?.get().as_bytes())));
    }
    Some(frame::write(&Value::Map(f)))
}

/// The files of message `release` or `entries` (its body) as `{name: file}`,
/// each file's bytes kept as they came.
fn files_value(msg: &[u8], files: &[(&str, u16)]) -> Option<Box<RawValue>> {
    let (_, v, _) = cbb_core::msg::read_noted(msg).ok()?;
    let mut out = String::from("{");
    for (i, (name, n)) in files.iter().enumerate() {
        let file = RawValue::from_string(String::from_utf8(v.get(*n)?.as_bytes()?.to_vec()).ok()?).ok()?;
        if i > 0 {
            out.push(',');
        }
        out.push_str(&serde_json::to_string(name).ok()?);
        out.push(':');
        out.push_str(file.get());
    }
    out.push('}');
    RawValue::from_string(out).ok()
}

/// A command's ID from its message frame.
fn command_id(f: &[u8]) -> Option<[u8; 16]> {
    let (_, v, _) = cbb_core::msg::read_noted(f.get(4..)?).ok()?;
    let env = v.get(2)?.encode();
    cbb_core::commands::Command::read(&env).ok().map(|c| c.id)
}

/// A copy's ID from message `copy` (its body), as its header names it.
/// A current copy: when it was signed, its ID and its frame.
type Current = (Timestamp, [u8; 16], Vec<u8>);

fn copy_id(msg: &[u8]) -> Option<[u8; 16]> {
    let (_, v, _) = cbb_core::msg::read_noted(msg).ok()?;
    let c = cbb_core::format::copy::Copy::from_value(v.get(2)?).ok()?;
    c.header.get(1).and_then(Value::as_bytes).and_then(|b| b.try_into().ok())
}

mod media;
pub use media::SentMedia;
mod admin_offer;
mod reach;
mod signed;
pub use signed::FILE_NAME as SIGNED_FILE;
/// The file the phones' push registrations are kept in.
pub const PUSH_FILE: &str = "push.cbor";
/// The file the push service's previous face is kept in while it serves,
/// so that a restart does not lose it: the group, the service's pin and
/// address, the credentials, the period's tag and when they expire. The
/// server key is not kept: it comes again from the server secret and the
/// tag.
pub const PUSH_PREVIOUS_FILE: &str = "push-previous.cbor";
#[cfg(feature = "tunnel")]
mod push;
#[cfg(not(feature = "tunnel"))]
#[path = "mesh/push_off.rs"]
mod push;

#[cfg(all(test, feature = "tunnel"))]
#[path = "mesh/push_e2e.rs"]
mod push_e2e;
#[cfg(test)]
pub(crate) mod tests;
