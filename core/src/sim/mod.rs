// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A deterministic simulation of a group: 3 to 12 members in one process,
//! on a network and clocks the simulator plays, all of it drawn from one
//! seed, so that a failure replays from its seed alone (docs/testing.md,
//! "The simulation").
//!
//! The network delivers, drops, duplicates, delays and reorders messages,
//! splits the members into two sides and heals; a member crashes and
//! restarts from what it wrote; clocks move. Outside actions make copies,
//! admit, remove, freeze, thaw, make admins, checkpoint, change the root
//! by the recovery key (rule 33), write two changes at one seq, and keep a
//! member off for days. After the run the network goes quiet and the
//! checks run: the same record digest everywhere, no copy shown twice as
//! new, a last copy from a member reaches every reader, a removed member
//! opens nothing sealed after the others held its removal, a restart
//! rebuilds what was written, and every member that holds both heads of a
//! fork is halted.
//!
//! The members speak through `exchange`, which wave 5 replaces with the
//! core's own connection; the connections settling is checked then.
//! Sealing keys come from the system's randomness and decide nothing: the
//! schedule, the keys that sign and every copy's K are drawn from the seed.
//!
//! `SIM_SEEDS` sets how many seeds run (from `SIM_FIRST`, 0 by default),
//! `SIM_STEPS` the steps of each; `SIM_SEED` runs one seed.
//!
//! Records move as the protocol moves them: a session opens with the
//! digest, a peer whose digest differs answers with the IDs it gives, the
//! other asks for what it lacks, for what `missing()` names (up to its
//! rounds, across sessions) and for the list `missing_list()` waits for,
//! and the records come one by one, lost or reordered like any message.
//! `SIM_WHOLE=1` hands the whole offer at once instead, as before, so that
//! the seeds found that way replay; `SIM_TWINS=0` leaves out the root's
//! twin records. With `SIM_SMALL`, `SIM_ROOT_LOST` and `SIM_ROOT_DEVIATES`
//! see `small_seed`, `root_lost` and `deviating_checkpoint`. `SIM_CAP=1`
//! caps a small-room seed's group so that every device's records fit.

mod exchange;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::content::Content;
use crate::copies::fresh::{Fresh, Marks, Seen as SeenCopy};
use crate::copies::{self, Ask, Kept, Made, Opened};
use crate::format::cbor;
use crate::hlc::Timestamp;
use crate::keystore::{self, KeyStore as _, MemoryStore, ReadStatement};
use crate::records::body::*;
use crate::records::eval::{ConflictKind, DeviceState, State, Stop};
use crate::records::statement::{self, Statement};
use crate::records::{Body, DeviceId, GroupId, KeyHash, Record, RecordId, RecordSet};
use crate::testkit::{K, T0, k};

use exchange::Offer;

const SECOND: u64 = 1_000;
const DAY: u64 = 86_400_000;
/// How far a member's clock moves from the world's: under the copies'
/// allowance between any two of them.
const SKEW_MS: u64 = 120_000;
/// The days a long-off member may let pass, in all.
const MAX_DAYS_OFF: u64 = 28;
const MAX_CHANGES: usize = 4;
const MAX_ADMINS: usize = 3;
const MAX_WAITING: usize = 256;
const QUIET_ROUNDS: usize = 40;

/// splitmix64: small, and the same everywhere.
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// FNV-1a of bytes, mixed with a number: where a schedule's spare draws
/// start.
fn mix(bytes: &[u8], n: u64) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ n;
    for b in bytes {
        h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The bytes of a schedule's head (`Plan`), before the steps.
pub const HEAD: usize = 32;
/// The bytes of each step of a schedule.
pub const STEP: usize = 8;
/// The steps a schedule runs at least: those its bytes hold, and past
/// them draws from the whole input (`Rng::step`).
pub const MIN_STEPS: usize = 300;
/// The most steps a schedule runs.
pub const MAX_STEPS: usize = 400;

/// Where a run's draws come from: the seeded generator, as the seeds
/// always ran, or a schedule of bytes (the fuzzer's input).
///
/// A schedule is a head of `HEAD` bytes (`Plan`) and then `STEP` bytes
/// for each step: every draw of step k takes its byte from step k's own
/// bytes, one byte for a choice among up to 256 (two for a wider range),
/// so a changed byte changes one decision of one step and leaves the
/// others where they were. Draws past a step's bytes, and those that make
/// content rather than decide (keys, a copy's K), come from a generator
/// seeded by that step's bytes; for a step past the input's end, and after
/// the steps, by the whole input.
enum Rng {
    Seed(u64),
    Bytes { data: Vec<u8>, at: usize, end: usize, spare: u64 },
}

impl Rng {
    fn bytes_of(data: &[u8]) -> Rng {
        Rng::Bytes { data: data.to_vec(), at: 0, end: 0, spare: mix(data, 0) }
    }

    /// Step step (from 1) begins: its draws read its own bytes.
    fn step(&mut self, step: usize) {
        if let Rng::Bytes { data, at, end, spare } = self {
            let from = (HEAD + (step - 1) * STEP).min(data.len());
            let to = (from + STEP).min(data.len());
            (*at, *end) = (from, to);
            // A step past the input's end draws from the whole input, so a
            // short input is a whole run, as a seed is.
            *spare = if from < to { mix(&data[from..to], step as u64) } else { mix(data, step as u64) };
        }
    }

    /// The steps are over: what follows draws from the whole schedule.
    fn settle(&mut self) {
        if let Rng::Bytes { data, at, end, spare } = self {
            (*at, *end) = (0, 0);
            *spare = mix(data, u64::MAX);
        }
    }

    fn next(&mut self) -> u64 {
        match self {
            Rng::Seed(s) => splitmix(s),
            Rng::Bytes { spare, .. } => splitmix(spare),
        }
    }

    /// One decision's byte (a schedule only).
    fn byte(&mut self) -> u8 {
        match self {
            Rng::Seed(s) => splitmix(s) as u8,
            Rng::Bytes { data, at, end, spare } => {
                if *at < *end {
                    *at += 1;
                    data[*at - 1]
                } else {
                    splitmix(spare) as u8
                }
            }
        }
    }

    /// Two bytes as a fraction of 65536 (a schedule only).
    fn wide(&mut self) -> u64 {
        u64::from(self.byte()) << 8 | u64::from(self.byte())
    }

    fn below(&mut self, n: usize) -> usize {
        match self {
            // A seed draws for one choice too, as it always did.
            Rng::Seed(_) if n == 0 => 0,
            Rng::Seed(_) => (self.next() % n as u64) as usize,
            Rng::Bytes { .. } if n <= 1 => 0,
            Rng::Bytes { .. } if n <= 256 => usize::from(self.byte()) % n,
            Rng::Bytes { .. } => ((self.wide() * n as u64) >> 16) as usize,
        }
    }
    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        let span = hi - lo + 1;
        match self {
            Rng::Seed(_) => lo + self.next() % span,
            Rng::Bytes { .. } if span <= 256 => lo + u64::from(self.byte()) % span,
            Rng::Bytes { .. } => lo + ((u128::from(self.wide()) * u128::from(span)) >> 16) as u64,
        }
    }
    fn chance(&mut self, num: u64, den: u64) -> bool {
        match self {
            Rng::Seed(_) => self.next() % den < num,
            Rng::Bytes { .. } => u64::from(self.byte()) * den < num * 256,
        }
    }
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut b = [0u8; N];
        for c in b.chunks_mut(8) {
            let v = self.next().to_le_bytes();
            c.copy_from_slice(&v[..c.len()]);
        }
        b
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> Option<T> {
        if v.is_empty() { None } else { Some(v[self.below(v.len())]) }
    }
}

/// What a run turns on: the environment's switches for a seed, the
/// schedule's head for bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mode {
    /// Small rooms (`small_seed`), with these rooms.
    small: Option<(u64, u64, u64)>,
    /// SIM_CAP=1: a small-room group stays within its rooms.
    cap: bool,
    /// SIM_ROOT_LOST=1.
    root_lost: bool,
    /// SIM_ROOT_DEVIATES=1.
    deviates: bool,
    /// SIM_ADMIN_TWIN=1.
    admin_twin: bool,
    /// Root twins, unless SIM_TWINS=0.
    twins: bool,
    /// SIM_WHOLE=1.
    whole: bool,
    /// SIM_REAL=1.
    real: bool,
}

impl Mode {
    /// A seed's mode, from the environment as it always was.
    fn of_seed(seed: u64) -> Mode {
        Mode {
            small: small_seed(seed).then(small_rooms),
            cap: env("SIM_CAP") == Some(1),
            root_lost: env("SIM_ROOT_LOST") == Some(1),
            deviates: env("SIM_ROOT_DEVIATES") == Some(1),
            admin_twin: env("SIM_ADMIN_TWIN") == Some(1),
            twins: env("SIM_TWINS") != Some(0),
            whole: env("SIM_WHOLE") == Some(1),
            real: env("SIM_REAL") == Some(1),
        }
    }
}

/// The kinds of outside action, by the first roll of `World::act` that
/// picks each: a schedule weighs these, a seed rolls 0 to 99.
const ACTS: [usize; 16] = [0, 12, 16, 18, 20, 22, 24, 26, 27, 28, 29, 30, 31, 32, 42, 43];
/// The names of `ACTS`, for the coverage table.
pub const ACT_NAMES: [&str; 16] = [
    "copy",
    "admit",
    "remove",
    "freeze",
    "thaw",
    "make an admin",
    "checkpoint",
    "change the root",
    "two changes at one seq",
    "days off",
    "power loss",
    "root twin",
    "away over checkpoints",
    "checkpoint while away",
    "root lost",
    "admin flood",
];
/// The kinds of network fault, by the first roll of `World::fault`.
const FAULTS: [usize; 8] = [0, 35, 75, 80, 83, 87, 90, 95];
/// The names of `FAULTS`.
pub const FAULT_NAMES: [&str; 8] = ["session", "deliver", "drop", "split", "heal", "crash", "restart", "clock skew"];

/// A schedule's head (`HEAD` bytes, zeros past the input's end): the
/// group's size, what the run turns on and the share of each kind of
/// action and fault, so that every run has its own mix (swarm testing:
/// a kind left out lets the others go further).
///
/// - byte 0: members, 3 to 12; byte 1: how many the root admits first;
/// - byte 2: switches: small rooms, SIM_CAP, a root lost, a deviating root,
///   an admin twin, no root twins, whole sessions, the records model's
///   rooms (14, 8, 5) for small rooms in place of 56, 12, 2 (unless bytes 30
///   and 31 choose them);
/// - byte 3: the share of steps that act (n of 256), the rest fault;
/// - bytes 4 to 19: each kind of `ACTS`, bytes 20 to 27: each of `FAULTS`:
///   under 128 never, else weight 1 to 8 by the low three bits;
/// - byte 28: how often a save is cut between its two files (`World::save`),
///   n of 1024 saves;
/// - byte 29: the share (n of 256) of clock skews set at the edge of a
///   reader's allowance for an origin's clock (`copies::fresh::ALLOWANCE_MS`)
///   rather than anywhere within two minutes;
/// - bytes 30 and 31: with small rooms, the set's room (6 to 64 units), a
///   root's ceiling (2 to 17) and an admin key's (1 to 8); both 0 keeps
///   the two sets of byte 2.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Plan {
    members: usize,
    first: usize,
    mode: Mode,
    act: u8,
    acts: [u8; 16],
    faults: [u8; 8],
    torn: u8,
    edge: u8,
}

impl Plan {
    fn of(data: &[u8]) -> Plan {
        let mut h = [0u8; HEAD];
        let n = data.len().min(HEAD);
        h[..n].copy_from_slice(&data[..n]);
        let members = 3 + usize::from(h[0]) % 10;
        let bit = |i: u8| h[2] >> i & 1 == 1;
        let weight = |b: u8| if b < 128 { 0 } else { 1 + (b & 7) };
        Plan {
            members,
            first: 1 + usize::from(h[1]) % (members - 1),
            mode: Mode {
                small: bit(0).then_some(match (h[30], h[31]) {
                    (0, 0) if bit(7) => (14, 8, 5),
                    (0, 0) => (56, 12, 2),
                    (a, b) => (6 + u64::from(a) % 59, 2 + u64::from(b & 15), 1 + u64::from(b >> 4) % 8),
                }),
                cap: bit(1),
                root_lost: bit(2),
                deviates: bit(3),
                admin_twin: bit(4),
                twins: !bit(5),
                whole: bit(6),
                real: false,
            },
            act: h[3],
            acts: core::array::from_fn(|i| weight(h[4 + i])),
            faults: core::array::from_fn(|i| weight(h[20 + i])),
            torn: h[28],
            edge: h[29],
        }
    }

    /// One kind from weights by one byte, as the first roll of its range;
    /// 100 (nothing) when every weight is 0.
    fn roll(rng: &mut Rng, weights: &[u8], firsts: &[usize]) -> usize {
        let total: u32 = weights.iter().map(|w| u32::from(*w)).sum();
        if total == 0 {
            return 100;
        }
        let mut x = u32::from(rng.byte()) * total / 256;
        for (w, first) in weights.iter().zip(firsts) {
            if x < u32::from(*w) {
                return *first;
            }
            x -= u32::from(*w);
        }
        100
    }
}

/// What a member keeps in memory; a save writes all of it.
#[derive(Clone)]
struct Mem {
    set: RecordSet,
    state: State,
    /// The head of each key this member signs with.
    heads: BTreeMap<KeyHash, (u64, RecordId)>,
    /// The names of the root and admin keys it holds.
    keys: Vec<String>,
    marks: Marks,
    /// The other members' keys statements.
    statements: Vec<Vec<u8>>,
    /// The copies it holds and passes on, by origin and ID.
    copies: BTreeMap<(DeviceId, [u8; 16]), Vec<u8>>,
    /// Copies from an origin its records do not name yet.
    waiting: Vec<Vec<u8>>,
    kept: BTreeMap<[u8; 16], Kept>,
    last: Timestamp,
}

/// What a member wrote: its records and lists as the service keeps them,
/// and the rest as it was.
struct Saved {
    mem: Mem,
    records: Vec<Vec<u8>>,
    lists: Vec<Vec<u8>>,
    /// The checkpoints the set had compacted by, as the set file keeps
    /// them beside the records (`RecordSet::compacted`).
    compacted: Vec<RecordId>,
}

struct Member {
    key: K,
    id: DeviceId,
    /// The sealing keys: the system's keystore, which a crash keeps.
    store: MemoryStore<K>,
    on: bool,
    back_at: Option<usize>,
    offset: i64,
    live: Mem,
    saved: Saved,
    /// A save was cut between its two files: the process is going down,
    /// writes nothing more, and the step ends with its crash.
    dying: bool,
}

#[derive(Clone)]
enum Says {
    /// Statements and copies; with SIM_WHOLE=1 also every record and list,
    /// the whole-set sync of the first simulator.
    Sync(Offer),
    /// The records digest the sender holds; reply: an answer to one.
    Hello { digest: [u8; 32], reply: bool },
    /// The IDs the sender would give the receiver, once the digests
    /// differ.
    Ids(Vec<RecordId>),
    /// The records and the list the receiver asks for by ID.
    Want { ids: Vec<RecordId>, list: Option<[u8; 32]> },
    /// One record envelope.
    Record(Vec<u8>),
    /// One list of a change of root.
    List(Vec<u8>),
    /// Seal copy id of origin again for asker at its epoch.
    Ask { id: [u8; 16], asker: DeviceId, epoch: u64 },
}

struct Msg {
    from: usize,
    to: usize,
    says: Says,
}

/// What taking a message did, committed once the member saved.
enum Effect {
    Shown(DeviceId, [u8; 16]),
    Opened(DeviceId, [u8; 16]),
    Send(Msg),
}

type Check = Result<(), String>;

struct World {
    seed: u64,
    rng: Rng,
    mode: Mode,
    /// A schedule's shares of actions and faults; None for a seed.
    plan: Option<Plan>,
    step: usize,
    time: u64,
    gid: GroupId,
    root_name: String,
    recovery_name: String,
    members: Vec<Member>,
    admitted: Vec<bool>,
    /// Member keys a removal names.
    removed: BTreeSet<KeyHash>,
    /// The times a removed key was out by every other member's saved
    /// state: from the step all held its removal to the step one counted
    /// it a device again (a change of root by the recovery key can bring
    /// it back).
    out: BTreeMap<KeyHash, Vec<(usize, Option<usize>)>>,
    /// The step each copy was sealed at, by origin and ID.
    sealed_at: BTreeMap<(DeviceId, [u8; 16]), usize>,
    /// Copies each member showed as new.
    shown: BTreeSet<(usize, DeviceId, [u8; 16])>,
    freezes: Vec<RecordId>,
    /// The freezes of an admin key, and how many of them were thawed: a
    /// thaw that lifts a freeze for the key's records is a rule of its own.
    admin_freezes: BTreeSet<RecordId>,
    admin_thaws: usize,
    /// Saves are whole while set (`twin`).
    whole_saves: bool,
    forks: Vec<(RecordId, RecordId)>,
    /// Every change of root written, by its seq.
    heads: Vec<(u64, RecordId)>,
    /// Root records signed and lost to a power cut before they were
    /// stored: they never left the device, so no member may hold one.
    lost: Vec<RecordId>,
    /// Twins of a root record made on purpose (two writers with one key).
    twins: usize,
    /// The twins made, with the root key that signed them.
    twin_pairs: Vec<(RecordId, RecordId, KeyHash)>,
    /// Every record signed in the run, to find what a set keeps aside.
    signed: BTreeSet<RecordId>,
    net: Vec<Msg>,
    side: Vec<bool>,
    changes: usize,
    admins: usize,
    days_off: u64,
    copies_made: usize,
    /// A member kept off while the root checkpoints, and how many
    /// checkpoints it still waits for (small-room seeds only).
    away: Option<(usize, u32)>,
    /// The run has small rooms (`Mode::small`).
    small: bool,
    /// Members that came back after the checkpoints they were away for.
    came_back: usize,
    /// Some member kept a record aside at some point of the run.
    aside_seen: bool,
    /// The root lost for good (SIM_ROOT_LOST): the member, the checkpoint
    /// that left without the record it names, and the changes of root
    /// written by then.
    gone: Option<(usize, RecordId, usize)>,
    /// The members the next change of root is written on, when set
    /// (`change_root`): those that hold the change it goes over.
    writers: Option<Vec<usize>>,
    /// The root wrote a checkpoint with a free keep (SIM_ROOT_DEVIATES).
    deviated: bool,
    /// The records that counted where a deviating checkpoint was written
    /// and that it left out: what the core's writer would have kept.
    deviant_dropped: BTreeSet<RecordId>,
    /// An admin's records past its room (small-room seeds): the admin
    /// member and its key, and the stage: 1 flooded, 2 more records of that
    /// key and a fresh member after it.
    flood: Option<(usize, String, u8)>,
    /// Records their writer's own set did not keep.
    not_kept: BTreeSet<RecordId>,
    /// Each member's last admission record.
    admission: BTreeMap<usize, RecordId>,
    /// The record IDs each change of root's list names, in order.
    change_lists: Vec<Vec<RecordId>>,
    /// SIM_ADMIN_TWIN: the member an admin removed before a twin of its
    /// key, and the changes of root written by then.
    admin_twin: Option<(usize, usize)>,
    log: Vec<String>,
}

fn statement_of(env: &[u8]) -> Option<Statement> {
    match keystore::read_statement(env) {
        Ok(ReadStatement::Take(st)) => Some(st),
        _ => None,
    }
}

/// Two histories of the current root: the group stops until the recovery
/// key changes the root.
fn root_forked(st: &State) -> bool {
    st.stop == Stop::Full
        && st.conflicts.iter().any(|c| c.kind == ConflictKind::TwoHistories && st.roots.last() == c.signers.first())
}

/// Stopped: for good by two changes of root at one seq, or until a change
/// of root by two histories of the root.
fn stopped(st: &State) -> bool {
    st.halted() || root_forked(st)
}

/// What a restart does: the core's own restore from the saved records and
/// lists, in any order.
fn rebuild(
    root: &crate::records::Key,
    recovery: &crate::records::Recovery,
    records: &[Vec<u8>],
    lists: &[Vec<u8>],
    compacted: &[RecordId],
) -> RecordSet {
    let records: Vec<Record> = records.iter().filter_map(|e| Record::decode(e).ok()).collect();
    RecordSet::restore_compacted(root.clone(), recovery.clone(), &records, lists, compacted)
}

/// SIM_TRACE_RESTART=1: what a member saved, what its live set held and
/// what the restore of the saved bytes keeps, record by record.
fn trace_restart(i: usize, records: &[Vec<u8>], lists: &[Vec<u8>], live: &RecordSet, restored: &RecordSet) {
    let short = |b: &[u8]| b.iter().take(3).map(|x| alloc::format!("{x:02x}")).collect::<String>();
    std::eprintln!(
        "TRACE m{i}: {} saved records, {} lists; live digest {}, restored {}",
        records.len(),
        lists.len(),
        short(&live.digest()),
        short(&restored.digest())
    );
    let (ls0, rs0) = (live.state(), restored.state());
    let why = |s: &State, id: &RecordId| -> String {
        if s.counting.contains(id) {
            String::from("counts")
        } else {
            s.ignored
                .iter()
                .find(|x| x.record == *id)
                .map(|x| alloc::format!("{:?}", x.why))
                .unwrap_or_else(|| String::from("-"))
        }
    };
    std::eprintln!("TRACE   saved order (restore takes the lists, then the records in this order, round by round):");
    for e in records {
        let Ok(r) = Record::decode(e) else {
            std::eprintln!("TRACE   (undecodable record)");
            continue;
        };
        let b = r.body();
        let kind = alloc::format!("{:?}", b.kind);
        let kind: String = kind.chars().take(160).collect();
        std::eprintln!(
            "TRACE   id {} signer {} seq {} prev {} | live {} {} restored {} {} | {}",
            short(&r.id().0),
            short(&b.signer.0),
            b.seq,
            b.prev.map(|p| short(&p.0)).unwrap_or_else(|| String::from("-")),
            if live.contains(&r.id()) { "kept" } else { "no" },
            why(&ls0, &r.id()),
            if restored.aside().any(|x| *x == r.id()) {
                "early"
            } else if restored.waits_aside(&r.id()) {
                "aside"
            } else if restored.contains(&r.id()) {
                "kept"
            } else {
                "no"
            },
            why(&rs0, &r.id()),
            kind
        );
    }
    for l in lists {
        match crate::records::body::List::decode(l) {
            Ok(list) => {
                std::eprintln!("TRACE   list [{}]", list.0.iter().map(|x| short(&x.0)).collect::<Vec<_>>().join(" "))
            }
            Err(e) => std::eprintln!("TRACE   list undecodable: {e:?}"),
        }
    }
    let ls = live.state();
    let rs = restored.state();
    std::eprintln!(
        "TRACE   live state: roots {} chain {} counting {} devices {} stop {:?}",
        ls.roots.len(),
        ls.chain().len(),
        ls.counting.len(),
        ls.devices.len(),
        ls.stop
    );
    std::eprintln!(
        "TRACE   restored state: roots {} chain {} counting {} devices {} stop {:?}",
        rs.roots.len(),
        rs.chain().len(),
        rs.counting.len(),
        rs.devices.len(),
        rs.stop
    );
}

/// A seed's recovery key: K1 named by the seed, K2 the tests' fixed
/// SLH-DSA key (the Group ID still differs by the root and K1).
fn recovery_pair(name: &str) -> crate::records::Recovery {
    crate::records::Recovery { k1: k(name).key, k2: crate::testkit::rk2().key() }
}

impl World {
    #[cfg(test)]
    fn new(seed: u64) -> World {
        World::seeded(seed, Mode::of_seed(seed))
    }

    fn seeded(seed: u64, mode: Mode) -> World {
        World::with(seed, Rng::Seed(seed ^ 0x5157_0000_c0de), mode, None)
    }

    /// The world of a schedule of bytes (`Rng`, `Plan`).
    fn of_bytes(data: &[u8]) -> World {
        let plan = Plan::of(data);
        World::with(0, Rng::bytes_of(data), plan.mode, Some(plan))
    }

    fn with(seed: u64, mut rng: Rng, mode: Mode, plan: Option<Plan>) -> World {
        // With SIM_CAP=1 a small-room group stays within its rooms: at most
        // 6 devices, whose device records (one unit each) the root signs
        // with a checkpoint and one more record inside its ceiling of 8,
        // and with up to 3 admin keys' records inside the room of 14.
        let capped = mode.small.is_some() && mode.cap;
        let n = match &plan {
            Some(p) if capped => 3 + (p.members - 3) % 4,
            Some(p) => p.members,
            None if capped => 3 + rng.below(4),
            None => 3 + rng.below(10),
        };
        let root_name = format!("sim{seed}/root");
        let recovery_name = format!("sim{seed}/recovery");
        let root = k(&root_name);
        let pair = recovery_pair(&recovery_name);
        let gid = crate::records::group_id(&root.key, &pair);
        let mut members = Vec::new();
        for i in 0..n {
            let name = format!("sim{seed}/m{i}");
            let key = k(&name);
            let id = key.key.device_id();
            let mut store = MemoryStore::new(k(&name));
            keystore::rotate(&mut store, &gid, T0, Some(T0)).unwrap();
            let set = RecordSet::new(root.key.clone(), pair.clone());
            let mem = Mem {
                state: set.state(),
                set,
                heads: BTreeMap::new(),
                keys: Vec::new(),
                marks: Marks::default(),
                statements: Vec::new(),
                copies: BTreeMap::new(),
                waiting: Vec::new(),
                kept: BTreeMap::new(),
                last: Timestamp::default(),
            };
            let saved = Saved { mem: mem.clone(), records: Vec::new(), lists: Vec::new(), compacted: Vec::new() };
            members.push(Member { key, id, store, on: true, back_at: None, offset: 0, live: mem, saved, dying: false });
        }
        let mut w = World {
            seed,
            rng,
            mode,
            plan,
            step: 0,
            time: T0,
            gid,
            root_name: root_name.clone(),
            recovery_name,
            admitted: alloc::vec![false; n],
            members,
            removed: BTreeSet::new(),
            out: BTreeMap::new(),
            sealed_at: BTreeMap::new(),
            shown: BTreeSet::new(),
            freezes: Vec::new(),
            admin_freezes: BTreeSet::new(),
            admin_thaws: 0,
            whole_saves: false,
            forks: Vec::new(),
            heads: Vec::new(),
            lost: Vec::new(),
            twins: 0,
            twin_pairs: Vec::new(),
            signed: BTreeSet::new(),
            net: Vec::new(),
            side: alloc::vec![false; n],
            changes: 0,
            admins: 0,
            days_off: 0,
            copies_made: 0,
            away: None,
            small: mode.small.is_some(),
            came_back: 0,
            aside_seen: false,
            gone: None,
            writers: None,
            deviated: false,
            deviant_dropped: BTreeSet::new(),
            flood: None,
            not_kept: BTreeSet::new(),
            admission: BTreeMap::new(),
            change_lists: Vec::new(),
            admin_twin: None,
            log: Vec::new(),
        };
        // The root's phone is member 0; it admits a first few.
        w.members[0].live.keys.push(root_name.clone());
        let mut d = Device::new(w.members[0].key.key.clone(), "m0", ROLE_PHONE);
        d.rights = RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS;
        d.holds_root = true;
        w.sign(0, &root_name, Kind::device(d));
        w.admitted[0] = true;
        let first = match &w.plan {
            Some(p) => 1 + (p.first - 1) % (n - 1),
            None => 1 + w.rng.below(n - 1),
        };
        for t in 1..=first {
            w.admit_by(0, &root_name, t);
        }
        if w.mode.real {
            w.prefill();
        }
        w.note(format!("{n} members, {} admitted", first + 1));
        w
    }

    /// SIM_REAL: the group starts at the real sizes of table A. The root
    /// admits 200 more devices and 12 phone admins, signs settings and
    /// copies up to some 64 units under its ceiling, and each admin fills
    /// its room to some 4 units under its own; the records are signed
    /// here, as groupgen does, and the members admitted so far take them
    /// at once. What the run then does meets the real ceilings.
    fn prefill(&mut self) {
        use crate::records::keep;
        let root = k(&self.root_name);
        let mut heads: BTreeMap<KeyHash, (u64, RecordId)> = BTreeMap::new();
        {
            let set = &self.members[0].live.set;
            for r in set.ids().filter_map(|id| set.get(id)) {
                let b = r.body();
                if heads.get(&b.signer).is_none_or(|(s, _)| b.seq > *s) {
                    heads.insert(b.signer, (b.seq, r.id()));
                }
            }
        }
        let mut units: BTreeMap<KeyHash, u64> = BTreeMap::new();
        for id in self.members[0].live.set.ids() {
            if let Some(r) = self.members[0].live.set.get(id) {
                *units.entry(r.body().signer).or_insert(0) += keep::units(r.size());
            }
        }
        let gid = self.gid;
        let time_ms = self.time;
        let mut out: Vec<Record> = Vec::new();
        let mut rec = |by: &K, kind: Kind, out: &mut Vec<Record>, units: &mut BTreeMap<KeyHash, u64>| {
            let (seq, prev) = match heads.get(&by.hash) {
                Some((s, id)) => (s + 1, Some(*id)),
                None => (1, None),
            };
            let body = Body { group: gid, signer: by.hash, seq, prev, time_ms, kind, held: false };
            let r = Record::sign(body, by).unwrap();
            heads.insert(by.hash, (seq, r.id()));
            *units.entry(by.hash).or_insert(0) += keep::units(r.size());
            out.push(r);
        };
        for j in 0..200 {
            let m = k(&format!("sim{}/fill device {j}", self.seed));
            let mut d = Device::new(m.key.clone(), &format!("fill device {j}"), ROLE_MEMBER);
            d.rights = RIGHT_READ | RIGHT_SEND;
            rec(&root, Kind::device(d), &mut out, &mut units);
        }
        let (powers, commands) = admin_grants();
        let admins: Vec<K> = (0..12).map(|a| k(&format!("sim{}/fill admin {a}", self.seed))).collect();
        for (a, ak) in admins.iter().enumerate() {
            let phone = k(&format!("sim{}/fill admin phone {a}", self.seed));
            let mut d = Device::new(phone.key.clone(), &format!("fill admin phone {a}"), ROLE_PHONE);
            d.rights = RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS;
            d.admin = Some(ak.key.clone());
            d.powers = powers;
            d.commands = commands;
            rec(&root, Kind::device(d), &mut out, &mut units);
        }
        let mut f = 0u64;
        while units.get(&root.hash).copied().unwrap_or(0) + 64 < keep::ceiling(true) {
            let kind = if f % 4 == 3 {
                Kind::settings(Settings { shared: f % 8 == 3, ..Settings::default() })
            } else {
                Kind::Copies { secret_ttl_ms: 0, ttl_ms: MIN_COPY_TTL_MS + f % 1000, seen: Vec::new() }
            };
            rec(&root, kind, &mut out, &mut units);
            f += 1;
        }
        for ak in &admins {
            let mut f = 0u64;
            while units.get(&ak.hash).copied().unwrap_or(0) + 4 < keep::ceiling(false) {
                rec(
                    ak,
                    Kind::Copies { secret_ttl_ms: 0, ttl_ms: MIN_COPY_TTL_MS + f % 1000, seen: Vec::new() },
                    &mut out,
                    &mut units,
                );
                f += 1;
            }
        }
        self.signed.extend(out.iter().map(Record::id));
        for i in 0..self.members.len() {
            if !self.admitted[i] {
                continue;
            }
            let (_, refused) = self.members[i].live.set.insert_all(out.iter().cloned());
            assert!(refused.is_empty(), "sim: the real-size records refused on m{i}: {}", refused.len());
            self.refresh(i);
            self.save(i);
        }
        REAL_UNITS.fetch_max(units.values().sum::<u64>() as usize, Ordering::Relaxed);
    }

    fn note(&mut self, s: String) {
        self.log.push(format!("{:>4} {s}", self.step));
        if self.log.len() > 40 {
            self.log.remove(0);
        }
    }

    fn now(&self, i: usize) -> u64 {
        self.time.saturating_add_signed(self.members[i].offset)
    }

    /// Recomputes a member's state after it took records (the set drops
    /// what a counting checkpoint leaves out by itself).
    fn refresh(&mut self, i: usize) {
        let m = &mut self.members[i].live;
        m.state = m.set.state();
        if !self.aside_seen {
            let set = &self.members[i].live.set;
            self.aside_seen = self.signed.iter().any(|id| set.waits_aside(id));
        }
    }

    fn save(&mut self, i: usize) {
        if self.members[i].dying {
            return;
        }
        // A member writes its records (with the statements and the heads
        // it signs at) and its store of copies as two files, each whole
        // (member/src/set.rs, sealed.rs); it writes the marks of the copies
        // it showed before it shows one, and its keys live in the system's
        // key store from the moment they are made. A schedule may cut a
        // save between the two files, in either order.
        // Not while the group is made (step 0): only in the run.
        let torn = if self.step == 0 || self.whole_saves { 0 } else { self.plan.as_ref().map_or(0, |p| p.torn) };
        let cut = torn > 0 && u32::from(self.rng.byte()) * 4 + u32::from(self.rng.byte() & 3) < u32::from(torn);
        let records_first = cut && self.rng.byte() & 1 == 0;
        let elsewhere: BTreeSet<RecordId> = if cut && !records_first {
            let others = self.members.iter().enumerate().filter(|(j, _)| *j != i);
            others.flat_map(|(_, o)| o.live.set.ids().copied()).collect()
        } else {
            BTreeSet::new()
        };
        let m = &mut self.members[i];
        let records: Vec<Vec<u8>> = m.live.set.in_dependency_order().into_iter().map(Record::envelope).collect();
        let lists: Vec<Vec<u8>> = m.live.set.lists().map(<[u8]>::to_vec).collect();
        let compacted = m.live.set.compacted();
        if !cut {
            m.saved = Saved { mem: m.live.clone(), records, lists, compacted };
            return;
        }
        let (live, old) = (&m.live, &m.saved.mem);
        let (rec, copies) = if records_first { (live, old) } else { (old, live) };
        let mem = Mem {
            set: rec.set.clone(),
            state: rec.state.clone(),
            heads: rec.heads.clone(),
            keys: live.keys.clone(),
            statements: rec.statements.clone(),
            marks: live.marks.clone(),
            copies: copies.copies.clone(),
            waiting: copies.waiting.clone(),
            kept: copies.kept.clone(),
            last: live.last,
        };
        // Records the member signed since its last whole save and did not
        // write are lost with it, as a power cut after signing loses them
        // (`power_loss`): nobody may hold one. A record of its own keys that
        // another member holds was written before it left (a record leaves
        // only once stored) and came back since: that one is not lost.
        let own: Vec<KeyHash> = live.keys.iter().map(|n| k(n).hash).collect();
        let lost: Vec<RecordId> = if records_first {
            Vec::new()
        } else {
            live.set
                .ids()
                .filter(|id| !old.set.contains(id))
                .filter(|id| live.set.get(id).is_some_and(|r| own.contains(&r.body().signer)))
                .filter(|id| !elsewhere.contains(id))
                .copied()
                .collect()
        };
        let (records, lists, compacted) = if records_first {
            (records, lists, compacted)
        } else {
            (m.saved.records.clone(), m.saved.lists.clone(), m.saved.compacted.clone())
        };
        m.saved = Saved { mem, records, lists, compacted };
        m.dying = true;
        TORN.fetch_add(1, Ordering::Relaxed);
        self.lost.extend(lost);
        let first = if records_first { "its records, not its copies" } else { "its copies, not its records" };
        self.note(format!("m{i} loses power after writing {first}"));
    }

    /// Signs a record with the key named key_name on member i, takes it
    /// and saves: an act counts once it is written. None when the core's
    /// writer refuses it (`RecordSet::write_record`): nothing was written.
    fn sign(&mut self, i: usize, key_name: &str, kind: Kind) -> Option<Record> {
        let r = self.sign_unsaved(i, key_name, kind)?;
        self.save(i);
        Some(r)
    }

    /// Signs and takes a record on member i without storing it: what is
    /// in memory between the signature and the durable store.
    fn sign_unsaved(&mut self, i: usize, key_name: &str, kind: Kind) -> Option<Record> {
        let time_ms = self.now(i);
        let kk = k(key_name);
        // An ordinary record goes through the core's writer, as a kit's
        // does; a checkpoint signed here is a deviating root's.
        if !matches!(kind, Kind::Checkpoint { .. } | Kind::Recovery { .. }) {
            let first = {
                let m = &mut self.members[i].live;
                let st = m.state.clone();
                m.set.write_record(&st, &kk, kind.clone(), time_ms).map_err(|e| alloc::format!("{e:?}"))
            };
            let written = match first {
                Err(e) if e.contains("would pass its room") => {
                    // Checkpoint first, as the apps do: the root writes a
                    // checkpoint and tries once more; an admin waits for the
                    // root's checkpoint (here it arrives at once, when the
                    // root is on) and tries once more.
                    REFUSED_FIRST.fetch_add(1, Ordering::Relaxed);
                    self.checkpoint_for(i, key_name);
                    let m = &mut self.members[i].live;
                    let st = m.state.clone();
                    m.set.write_record(&st, &kk, kind, time_ms).map_err(|e| alloc::format!("{e:?}"))
                }
                x => x,
            };
            let added = match written {
                Ok(added) => added,
                Err(e) => {
                    REFUSED.fetch_add(1, Ordering::Relaxed);
                    refused_why(&e).fetch_add(1, Ordering::Relaxed);
                    return None;
                }
            };
            // The writer gives back every record it added, in the order they
            // go out: a seen line's acknowledgement first, the record asked
            // for last.
            let m = &mut self.members[i].live;
            for r in &added {
                if r.body().signer == kk.hash {
                    m.heads.insert(kk.hash, (r.body().seq, r.id()));
                }
                self.signed.insert(r.id());
            }
            self.refresh(i);
            return added.into_iter().last();
        }
        let m = &mut self.members[i].live;
        let (seq, prev) = m.heads.get(&kk.hash).map_or((1, None), |(s, id)| (s + 1, Some(*id)));
        let body = Body { group: self.gid, signer: kk.hash, seq, prev, time_ms, kind, held: false };
        let r = Record::sign(body, &kk).unwrap();
        self.signed.insert(r.id());
        let m = &mut self.members[i].live;
        m.heads.insert(kk.hash, (seq, r.id()));
        let _ = m.set.insert(r.clone());
        // A record its writer's own set does not keep never leaves it.
        if !m.set.contains(&r.id()) {
            NOT_KEPT.fetch_add(1, Ordering::Relaxed);
            self.not_kept.insert(r.id());
        }
        self.refresh(i);
        Some(r)
    }

    /// The root's own device as a record, signed again unchanged: an
    /// action of the root that changes nothing else.
    fn own_device(&self, i: usize) -> Option<Kind> {
        let ds = self.members[i].live.state.device(&self.members[i].id)?.clone();
        Some(Kind::device(self.device_of(i, &ds)))
    }

    /// Every root key of the run: the first and each change's.
    fn root_keys(&self) -> BTreeSet<KeyHash> {
        let mut out = BTreeSet::new();
        out.insert(k(&self.root_name).hash);
        for c in 1..=self.changes {
            out.insert(k(&format!("sim{}/root{c}", self.seed)).hash);
        }
        out
    }

    /// The root's power is cut between its signature and the durable
    /// store: the action was shown as done, the record never left (a
    /// root record leaves only once stored), and the root comes back
    /// without it.
    fn power_loss(&mut self) {
        let Some((i, key)) = self.signer(true) else { return };
        let Some(kind) = self.own_device(i) else { return };
        let Some(r) = self.sign_unsaved(i, &key, kind) else { return };
        self.lost.push(r.id());
        self.crash(i);
        self.note(format!("m{i} loses power after signing, before storing"));
    }

    /// Two writers with one key, forced: the root signs a record, and a
    /// second process with the same key signs another at the same seq,
    /// which reaches another member. The group halts until a change of
    /// root by the recovery key.
    fn twin(&mut self) -> Check {
        // The twin's model needs both records stored: no cut saves in it.
        self.whole_saves = true;
        let r = self.twin_both();
        self.whole_saves = false;
        r
    }

    fn twin_both(&mut self) -> Check {
        let Some((i, key)) = self.signer(true) else { return Ok(()) };
        // The second reaches a member of the group that knows the root key
        // (another refuses it, and it is lost): not one a removal named.
        let rk = k(&key).hash;
        let others: Vec<usize> = self
            .on_members()
            .into_iter()
            .filter(|j| {
                let x = &self.members[*j];
                *j != i
                    && self.admitted[*j]
                    && !self.removed.contains(&x.key.hash)
                    && x.live.state.roots.last() == Some(&rk)
            })
            .collect();
        let Some(j) = self.rng.pick(&others) else { return Ok(()) };
        let Some(kind) = self.own_device(i) else { return Ok(()) };
        let kk = k(&key);
        let Some(a) = self.sign(i, &key, kind.clone()) else { return Ok(()) };
        // The twin takes a's seq and prev, as a second device with the
        // same key would: the core's writer picks the seq, not the sim.
        let (seq, prev) = (a.body().seq, a.body().prev);
        let body =
            Body { group: self.gid, signer: kk.hash, seq, prev, time_ms: a.body().time_ms + 1, kind, held: false };
        let b = Record::sign(body, &kk).unwrap();
        self.signed.insert(b.id());
        if self.members[j].live.set.insert(b.clone()).is_err() {
            return Err(format!("m{j} refused a root record of the root it knows"));
        }
        self.refresh(j);
        self.save(j);
        self.forks.push((a.id(), b.id()));
        self.twin_pairs.push((a.id(), b.id(), kk.hash));
        self.twins += 1;
        self.note(format!("two writers with m{i}'s root key sign at seq {seq}; m{j} takes the second"));
        self.after_save(i)?;
        self.after_save(j)
    }

    /// The records member i keeps aside for a later checkpoint.
    fn aside(&self, i: usize) -> BTreeSet<RecordId> {
        let set = &self.members[i].live.set;
        self.signed.iter().filter(|id| set.waits_aside(id)).copied().collect()
    }

    /// No member holds a lost record, nor two records of a root key at
    /// one seq unless the run made a twin on purpose.
    fn no_twins(&self) -> Check {
        let roots = self.root_keys();
        for (i, m) in self.members.iter().enumerate() {
            let mut at: BTreeMap<(KeyHash, u64), RecordId> = BTreeMap::new();
            for id in m.live.set.ids() {
                if self.lost.contains(id) {
                    return Err(format!("m{i} holds a root record that was never stored"));
                }
                let b = m.live.set.get(id).unwrap().body();
                if !roots.contains(&b.signer) {
                    continue;
                }
                if let Some(other) = at.insert((b.signer, b.seq), *id)
                    && other != *id
                    && self.twins == 0
                {
                    return Err(format!("m{i} holds two records of a root key at seq {}", b.seq));
                }
            }
        }
        Ok(())
    }

    /// Each signer's newest record that member i holds.
    fn seen(&self, i: usize) -> Vec<Seen> {
        let set = &self.members[i].live.set;
        let mut heads: BTreeMap<KeyHash, (u64, RecordId)> = BTreeMap::new();
        for id in set.ids() {
            let b = set.get(id).unwrap().body();
            let e = heads.entry(b.signer).or_insert((b.seq, *id));
            if b.seq > e.0 {
                *e = (b.seq, *id);
            }
        }
        heads.into_iter().map(|(key, (seq, id))| Seen { key, seq, id }).collect()
    }

    /// The root key member i signs with, if its state has it as the root.
    fn root_key(&self, i: usize) -> Option<String> {
        let m = &self.members[i].live;
        let root = m.state.roots.last()?;
        m.keys.iter().find(|n| &k(n).hash == root).cloned()
    }

    /// An admin key member i signs with that its state counts.
    fn admin_key(&self, i: usize) -> Option<String> {
        let m = &self.members[i].live;
        m.keys
            .iter()
            .find(|n| {
                let h = k(n).hash;
                m.state.devices.iter().any(|d| d.admin == Some(h) && !d.frozen)
            })
            .cloned()
    }

    fn device_of(&self, i: usize, d: &DeviceState) -> Device {
        let mut x = Device::new(d.key.clone(), &d.name, d.role);
        x.rights = d.rights;
        x.skip = d.skip;
        x.caps = d.caps;
        x.os = d.os;
        x.store = d.store;
        x.proof = d.proof;
        x.powers = d.powers;
        x.commands = d.commands;
        x.guarded = d.guarded;
        x.admin = d.admin.and_then(|h| self.members[i].live.keys.iter().map(|n| k(n).key).find(|key| key.hash() == h));
        x
    }

    fn admit_by(&mut self, by: usize, key_name: &str, t: usize) {
        let mut d = Device::new(self.members[t].key.key.clone(), &format!("m{t}"), ROLE_PHONE);
        d.rights = RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS;
        if let Some(r) = self.sign(by, key_name, Kind::device(d)) {
            self.admission.insert(t, r.id());
            self.admitted[t] = true;
        }
    }

    fn on_members(&self) -> Vec<usize> {
        (0..self.members.len()).filter(|i| self.members[*i].on).collect()
    }

    /// Members on whose own state counts them as a device.
    fn in_group(&self) -> Vec<usize> {
        self.on_members()
            .into_iter()
            .filter(|i| {
                let m = &self.members[*i];
                m.live.state.device_by_key(&m.key.hash).is_some() && !stopped(&m.live.state)
            })
            .collect()
    }

    fn statements(&self, i: usize) -> Vec<Vec<u8>> {
        let m = &self.members[i];
        let mut out: Vec<Vec<u8>> = m.store.epochs().into_iter().map(|e| e.statement).collect();
        out.extend(m.live.statements.iter().cloned());
        out
    }

    fn sealing(&self, i: usize) -> BTreeMap<DeviceId, statement::Sealing> {
        let st: Vec<Statement> = self.statements(i).iter().filter_map(|e| statement_of(e)).collect();
        statement::choose(&self.members[i].live.state, st.iter())
    }

    fn rotate(&mut self, i: usize) {
        let now = self.now(i);
        let gid = self.gid;
        keystore::rotate(&mut self.members[i].store, &gid, now, Some(now)).unwrap();
    }

    fn tick(&mut self, i: usize, wall: u64) -> Timestamp {
        let m = &mut self.members[i].live;
        let wall = wall as i64;
        m.last = if wall > m.last.wall {
            Timestamp { wall, logical: 0 }
        } else {
            Timestamp { wall: m.last.wall, logical: m.last.logical + 1 }
        };
        m.last
    }

    /// Member i seals a copy to its readers, at wall when given; returns
    /// the copy's ID and its readers.
    fn copy(&mut self, i: usize, wall: Option<u64>) -> Option<([u8; 16], Vec<DeviceId>)> {
        self.rotate(i);
        let now = self.now(i);
        let me = self.members[i].id;
        let st = &self.members[i].live.state;
        let d = st.device(&me)?;
        if st.halted() || d.frozen || d.rights & RIGHT_SEND == 0 {
            return None;
        }
        self.copies_made += 1;
        let content = Content::text(&format!("copy {} of {}", self.copies_made, self.seed), false);
        let readers = copies::readers(st, &self.sealing(i), &content, &me, &[], Some(now));
        if readers.is_empty() {
            return None;
        }
        let time = self.tick(i, wall.unwrap_or(now));
        let made = Made { id: self.rng.bytes(), time, blob: None };
        let kk: [u8; 32] = self.rng.bytes();
        let seeds: Vec<[u8; 32]> = readers.iter().map(|_| self.rng.bytes()).collect();
        let sealed = copies::seal_with(&self.members[i].key, &readers, &made, &content, &kk, &seeds).unwrap();
        let m = &mut self.members[i].live;
        m.kept.insert(made.id, Kept::new(made, content, &readers));
        m.copies.insert((me, made.id), sealed);
        self.sealed_at.insert((me, made.id), self.step);
        self.save(i);
        Some((made.id, readers.iter().map(|r| r.id).collect()))
    }

    /// Member j takes one copy: checks it, holds it, opens it if it is a
    /// reader, and judges it.
    fn receive(&mut self, j: usize, bytes: &[u8], fx: &mut Vec<Effect>) -> Check {
        let Ok(v) = cbor::decode(bytes) else { return Err(String::from("a copy does not decode")) };
        let now = self.now(j);
        let me = self.members[j].id;
        let m = &self.members[j];
        let c = match copies::check(&v, &m.live.state) {
            Ok(c) => c,
            Err(r) if r == copies::RULE_ORIGIN || r == copies::RULE_SEND => {
                let m = &mut self.members[j].live;
                if !m.waiting.iter().any(|w| w == bytes) && m.waiting.len() < MAX_WAITING {
                    m.waiting.push(bytes.to_vec());
                }
                return Ok(());
            }
            Err(r) => return Err(format!("m{j} refused a copy: {r:?}")),
        };
        let key = (c.origin, c.id);
        match m.live.copies.get(&key) {
            Some(held) if held.as_slice() == bytes => return Ok(()),
            Some(_) if !c.readers.iter().any(|(d, _)| *d == me) => return Ok(()),
            Some(_) => {}
            None => {
                self.members[j].live.copies.insert(key, bytes.to_vec());
            }
        }
        let m = &self.members[j];
        match copies::open(&c, &me, &m.store, &m.live.state) {
            Ok(Opened::Content { content, .. }) => {
                fx.push(Effect::Opened(c.origin, c.id));
                let seen = SeenCopy::of(&c, &content, DAY, DAY);
                let state = m.live.state.clone();
                let marks = &mut self.members[j].live.marks;
                // A copy signed more than the allowance ahead of the
                // reader's clock is from the future (copies::fresh::ahead);
                // one within it is not.
                let ahead = u64::try_from(c.time.wall)
                    .is_ok_and(|wall| wall > now.saturating_add(crate::copies::fresh::ALLOWANCE_MS));
                match marks.judge(&seen, Some(now), &state) {
                    Fresh::New { .. } if ahead => {
                        return Err(format!("m{j} showed a copy signed past the allowance ahead of its clock"));
                    }
                    Fresh::New { .. } => {
                        marks.wrote(&c.origin, c.time);
                        fx.push(Effect::Shown(c.origin, c.id));
                    }
                    Fresh::Ahead if !ahead => {
                        return Err(format!("m{j} took a copy within the allowance for one from the future"));
                    }
                    Fresh::Ahead | Fresh::Behind | Fresh::SeenSecret => {}
                }
            }
            Ok(Opened::Reseal { .. }) => {
                let epoch = m.store.epochs().iter().map(|e| e.epoch).max().unwrap_or(0);
                if let Some(to) = self.members.iter().position(|x| x.id == c.origin) {
                    fx.push(Effect::Send(Msg { from: j, to, says: Says::Ask { id: c.id, asker: me, epoch } }));
                }
            }
            Ok(_) => {}
            Err(r) => return Err(format!("m{j} could not open a copy sealed to it: {r:?}")),
        }
        Ok(())
    }

    /// Member j takes a message. With crash, it goes down before it saves:
    /// what it took is lost, as nothing of it was written.
    fn deliver(&mut self, msg: Msg, crash: bool) -> Check {
        let j = msg.to;
        if !self.members[j].on {
            return Ok(());
        }
        self.rotate(j);
        let mut fx = Vec::new();
        match msg.says {
            Says::Sync(offer) => {
                // A peer that only gets the root's pair gives nothing but
                // what makes or completes one.
                let point: [u8; 65] = self.members[msg.from].key.key.public().to_vec().try_into().unwrap();
                let standing = crate::peer::standing(&self.members[j].live.state, &self.members[j].key.hash, &point);
                if standing == crate::peer::Standing::ForkProof {
                    exchange::take_proof(&mut self.members[j].live.set, &offer);
                } else {
                    exchange::take(&mut self.members[j].live.set, &offer);
                }
                self.refresh(j);
                let m = &mut self.members[j].live;
                for s in offer.statements {
                    if !m.statements.contains(&s) {
                        m.statements.push(s);
                    }
                }
                for c in &offer.copies {
                    self.receive(j, c, &mut fx)?;
                }
                let waiting = core::mem::take(&mut self.members[j].live.waiting);
                for c in &waiting {
                    self.receive(j, c, &mut fx)?;
                }
            }
            Says::Hello { digest, reply } => {
                let a = msg.from;
                if digest != self.members[j].live.set.digest() {
                    let ids = self.ids_for(j, a);
                    if !ids.is_empty() {
                        fx.push(Effect::Send(Msg { from: j, to: a, says: Says::Ids(ids) }));
                    }
                }
                // Equal digests say nothing of what both lack: what its
                // records name and the list it waits for, it still asks.
                let m = &mut self.members[j].live;
                let state = m.state.clone();
                let want = m.set.missing(&state);
                let list = m.set.missing_list();
                if !want.is_empty() || list.is_some() {
                    fx.push(Effect::Send(Msg { from: j, to: a, says: Says::Want { ids: want, list } }));
                }
                if !reply {
                    let digest = self.members[j].live.set.digest();
                    fx.push(Effect::Send(Msg { from: j, to: a, says: Says::Hello { digest, reply: true } }));
                }
            }
            Says::Ids(ids) => {
                // What it lacks of the peer's; what its records name and
                // the list it waits for it asked on the peer's Hello.
                let m = &self.members[j].live;
                let want: Vec<RecordId> = ids.into_iter().filter(|id| !m.set.contains(id)).collect();
                if !want.is_empty() {
                    fx.push(Effect::Send(Msg { from: j, to: msg.from, says: Says::Want { ids: want, list: None } }));
                }
            }
            Says::Want { ids, list } => {
                let a = msg.from;
                // Asked by ID, a record goes out only as for_peer_by_id
                // allows, never straight from get().
                let peer = self.members[a].key.hash;
                let m = &self.members[j].live;
                for id in &ids {
                    if let Some(r) = m.set.for_peer_by_id(&m.state, &peer, id) {
                        fx.push(Effect::Send(Msg { from: j, to: a, says: Says::Record(r.envelope()) }));
                    }
                }
                // A list goes out as lists_for_peer allows: every list to
                // a device, to a removed device or a proof-only peer the
                // lists of the recovery records it is given.
                if let Some(h) = list
                    && let Some(l) =
                        m.set.lists_for_peer(&m.state, &peer).into_iter().find(|l| List::of(l, &h).is_some())
                {
                    fx.push(Effect::Send(Msg { from: j, to: a, says: Says::List(l.to_vec()) }));
                }
            }
            Says::Record(env) => {
                if let Ok(r) = Record::decode(&env) {
                    let point: [u8; 65] = self.members[msg.from].key.key.public().to_vec().try_into().unwrap();
                    let standing =
                        crate::peer::standing(&self.members[j].live.state, &self.members[j].key.hash, &point);
                    let set = &mut self.members[j].live.set;
                    let _ =
                        if standing == crate::peer::Standing::ForkProof { set.insert_proof(r) } else { set.insert(r) };
                    self.refresh(j);
                }
            }
            Says::List(bytes) => {
                let _ = self.members[j].live.set.insert_list(&bytes);
                self.refresh(j);
            }
            Says::Ask { id, asker, epoch } => {
                let now = self.now(j);
                let sealing = self.sealing(j);
                let m = &mut self.members[j];
                let state = m.live.state.clone();
                if let Some(kept) = m.live.kept.get_mut(&id) {
                    let ask = Ask { asker, epoch, leaves: &[], now_ms: Some(now), group_ttl_ms: DAY };
                    if let Ok(again) = copies::reseal(&m.key, kept, &state, &sealing, &ask) {
                        let off = Offer { copies: alloc::vec![again], ..Offer::default() };
                        if let Some(to) = self.members.iter().position(|x| x.id == asker) {
                            fx.push(Effect::Send(Msg { from: j, to, says: Says::Sync(off) }));
                        }
                    }
                }
            }
        }
        if crash {
            self.crash(j);
            return Ok(());
        }
        self.save(j);
        for e in fx {
            match e {
                Effect::Shown(o, id) => {
                    if !self.shown.insert((j, o, id)) {
                        return Err(format!("m{j} showed a copy as new twice"));
                    }
                }
                Effect::Opened(o, id) => {
                    let h = self.members[j].key.hash;
                    let sealed = self.sealed_at.get(&(o, id)).copied().unwrap_or(0);
                    let out = self.out.get(&h).into_iter().flatten();
                    if let Some((from, _)) =
                        out.into_iter().find(|(from, to)| *from < sealed && to.is_none_or(|t| sealed < t))
                    {
                        return Err(format!(
                            "removed m{j} opened a copy sealed at step {sealed}, after the others held its removal at {from}"
                        ));
                    }
                }
                Effect::Send(m) => self.net.push(m),
            }
        }
        self.after_save(j)
    }

    /// The checks after member i saved: the fork, and who holds which
    /// removal.
    fn after_save(&mut self, i: usize) -> Check {
        let m = &self.members[i].live;
        for (a, b) in &self.forks {
            // Heads kept aside, for a root whose change waits, decide
            // nothing yet: once the change applies, the pair stops it.
            let aside = m.set.aside().any(|x| x == a || x == b);
            if m.set.contains(a) && m.set.contains(b) && !aside && !stopped(&m.state) {
                return Err(format!("m{i} holds both heads of a fork and is not halted"));
            }
        }
        let removed: Vec<KeyHash> = self.removed.iter().copied().collect();
        for h in removed {
            let open = self.out.get(&h).and_then(|v| v.last()).is_some_and(|(_, to)| to.is_none());
            let saved = |j: usize| &self.members[j].saved.mem.state;
            let inside = |j: usize| self.admitted[j] && saved(j).device_by_key(&self.members[j].key.hash).is_some();
            let others = (0..self.members.len()).filter(|j| self.members[*j].key.hash != h);
            if !open && others.clone().all(|j| !inside(j) || saved(j).revoked.contains(&h)) {
                self.out.entry(h).or_default().push((self.step, None));
            } else if open
                && others.clone().any(|j| inside(j) && saved(j).device_by_key(&h).is_some())
                && let Some(last) = self.out.get_mut(&h).and_then(|v| v.last_mut())
            {
                last.1 = Some(self.step);
            }
        }
        Ok(())
    }

    /// What a opens a session with b with: its statements and copies,
    /// and its records digest (protocol-shaped), or everything at once
    /// with SIM_WHOLE=1.
    fn session(&self, a: usize, b: usize) -> Vec<Says> {
        let mut off = self.offer(a, b);
        if self.mode.whole {
            return alloc::vec![Says::Sync(off)];
        }
        off.records.clear();
        off.lists.clear();
        alloc::vec![Says::Sync(off), Says::Hello { digest: self.members[a].live.set.digest(), reply: false }]
    }

    /// The IDs member a gives member b: what for_peer hands it.
    fn ids_for(&self, a: usize, b: usize) -> Vec<RecordId> {
        let m = &self.members[a].live;
        m.set.for_peer(&m.state, &self.members[b].key.hash).into_iter().map(Record::id).collect()
    }

    fn offer(&self, a: usize, b: usize) -> Offer {
        let m = &self.members[a];
        let peer = self.members[b].key.hash;
        let copies: Vec<Vec<u8>> =
            if m.live.state.revoked.contains(&peer) { Vec::new() } else { m.live.copies.values().cloned().collect() };
        exchange::offer(&m.live.set, &m.live.state, &peer, &self.statements(a), &copies)
    }

    fn crash(&mut self, i: usize) {
        let m = &mut self.members[i];
        m.on = false;
        m.live = m.saved.mem.clone();
    }

    /// Member i comes back from what it wrote: the set built again from
    /// its records and lists must be the one it saved.
    fn restart(&mut self, i: usize) -> Check {
        if self.gone.is_some_and(|(g, _, _)| g == i) {
            return Ok(());
        }
        let (root, recovery) = (k(&self.root_name).key, recovery_pair(&self.recovery_name));
        let deviated = self.deviated;
        let m = &mut self.members[i];
        let set = rebuild(&root, &recovery, &m.saved.records, &m.saved.lists, &m.saved.compacted);
        // A deviating root's checkpoint the live set did not apply in the
        // order its records came (one that leaves the root's own device
        // out, say), applied by the rebuilt set: the same state, only
        // records that count for nothing differ. The device goes on with
        // the rebuilt set.
        let same_state = deviated && set.digest() != m.saved.mem.set.digest() && set.state() == m.saved.mem.state;
        if same_state {
            RESTART_DEVIATES.fetch_add(1, Ordering::Relaxed);
        }
        if set.digest() != m.saved.mem.set.digest() && !same_state {
            if env("SIM_TRACE_RESTART") == Some(1) {
                trace_restart(i, &m.saved.records, &m.saved.lists, &m.saved.mem.set, &set);
            }
            // The stated limit of a deviating root: a new root's checkpoint
            // pruned its own first records, and the rebuilt set, which
            // takes the change again, waits for them for good
            // (docs/threat-model.md).
            if deviated && set.state().chain().len() < m.saved.mem.state.chain().len() {
                return Err(format!(
                    "{LIMIT}m{i} restarted with records other than it wrote: a new root's checkpoint pruned its first records"
                ));
            }
            return Err(format!("m{i} restarted with records other than it wrote"));
        }
        let state = set.state();
        if state != m.saved.mem.state {
            if env("SIM_TRACE_RESTART") == Some(1) {
                trace_restart(i, &m.saved.records, &m.saved.lists, &m.saved.mem.set, &set);
                let live_now = m.saved.mem.set.state();
                std::eprintln!("TRACE m{i}: saved state == live set's state now: {}", live_now == m.saved.mem.state);
                std::eprintln!("TRACE saved {:#?}", m.saved.mem.state);
                std::eprintln!("TRACE restored {state:#?}");
            }
            return Err(format!("m{i} restarted with another state than it wrote"));
        }
        m.live = m.saved.mem.clone();
        m.live.set = set;
        m.live.state = state;
        m.on = true;
        m.back_at = None;
        Ok(())
    }

    fn signer(&mut self, root_only: bool) -> Option<(usize, String)> {
        let mut cands = Vec::new();
        for i in self.in_group() {
            if let Some(n) = self.root_key(i) {
                cands.push((i, n));
            } else if !root_only && let Some(n) = self.admin_key(i) {
                cands.push((i, n));
            }
        }
        if cands.is_empty() {
            return None;
        }
        let x = self.rng.below(cands.len());
        Some(cands.swap_remove(x))
    }

    /// A device of i's state, not i and not the root's phone, not removed.
    fn target(&mut self, i: usize, f: impl Fn(&DeviceState) -> bool) -> Option<usize> {
        let st = &self.members[i].live.state;
        let me = self.members[i].id;
        let cands: Vec<usize> = (0..self.members.len())
            .filter(|t| {
                let x = &self.members[*t];
                x.id != me
                    && st.root_device != Some(x.id)
                    && !self.removed.contains(&x.key.hash)
                    && st.device(&x.id).is_some_and(&f)
            })
            .collect();
        self.rng.pick(&cands)
    }

    fn act(&mut self) -> Check {
        let roll = match &self.plan {
            Some(p) => Plan::roll(&mut self.rng, &p.acts.clone(), &ACTS),
            None => self.rng.below(100),
        };
        match roll {
            0..=11 => {
                let g = self.in_group();
                if let Some(i) = self.rng.pick(&g)
                    && let Some((id, _)) = self.copy(i, None)
                {
                    self.note(format!("m{i} copies {:02x}{:02x}", id[0], id[1]));
                }
            }
            12..=15 => {
                let free: Vec<usize> = (0..self.members.len()).filter(|t| !self.admitted[*t]).collect();
                if let Some(t) = self.rng.pick(&free)
                    && let Some((by, key)) = self.signer(false)
                {
                    self.admit_by(by, &key, t);
                    self.note(format!("m{by} admits m{t}"));
                    self.after_save(by)?;
                }
            }
            16..=17 => {
                if let Some((by, key)) = self.signer(false)
                    && let Some(t) = self.target(by, |_| true)
                {
                    let h = self.members[t].key.hash;
                    let seen = self.seen(by);
                    if self.sign(by, &key, Kind::Revoke(Removal { keys: alloc::vec![h], seen })).is_some() {
                        self.removed.insert(h);
                        self.note(format!("m{by} removes m{t}"));
                        self.after_save(by)?;
                        if self.mode.admin_twin
                            && self.root_key(by).as_deref() != Some(key.as_str())
                            && self.admin_twin.is_none()
                        {
                            self.admin_twin(by, &key, t);
                        }
                    }
                }
            }
            18..=19 => {
                if let Some((by, key)) = self.signer(false)
                    && let Some(t) = self.target(by, |d| !d.frozen)
                {
                    let h = self.members[t].key.hash;
                    let seen = self.seen(by);
                    let admin =
                        self.members[by].live.state.device(&self.members[t].id).is_some_and(|d| d.admin.is_some());
                    if let Some(r) = self.sign(by, &key, Kind::Freeze(Removal { keys: alloc::vec![h], seen })) {
                        self.freezes.push(r.id());
                        if admin {
                            self.admin_freezes.insert(r.id());
                        }
                        self.note(format!("m{by} freezes m{t}"));
                        self.after_save(by)?;
                    }
                }
            }
            20..=21 => {
                if let Some((by, key)) = self.signer(true) {
                    let held: Vec<RecordId> =
                        self.freezes.iter().filter(|f| self.members[by].live.set.contains(f)).copied().collect();
                    if let Some(f) = self.rng.pick(&held) {
                        let seen = self.seen(by);
                        if self.sign(by, &key, Kind::Thaw { ids: alloc::vec![f], seen }).is_some() {
                            self.freezes.retain(|x| *x != f);
                            self.admin_thaws += usize::from(self.admin_freezes.contains(&f));
                            self.note(format!("m{by} thaws"));
                            self.after_save(by)?;
                        }
                    }
                }
            }
            22..=23 if self.admins < MAX_ADMINS => self.make_admin()?,
            24..=25 => self.checkpoint()?,
            26 if self.changes < MAX_CHANGES => self.change_root(false, false)?,
            27 if self.changes < MAX_CHANGES && self.rng.chance(1, 3) => self.change_root(true, false)?,
            29 => self.power_loss(),
            30 if self.mode.twins && self.twins == 0 && self.changes < MAX_CHANGES && self.rng.chance(1, 4) => {
                self.twin()?
            }
            // A member away over two or three checkpoints, so that it
            // comes back to a checkpoint that may not be whole for it yet.
            31 if self.small && self.away.is_none() => self.go_away(),
            43..=50 if self.small => self.flood()?,
            42 if self.mode.root_lost && self.gone.is_none() && self.rng.chance(1, 2) => self.root_lost()?,
            32..=41 if self.away.is_some() => self.checkpoint()?,
            28 if self.days_off < MAX_DAYS_OFF => {
                let on = self.on_members();
                if on.len() > 2
                    && let Some(i) = self.rng.pick(&on)
                {
                    let days = (self.rng.range(1, 9)).min(MAX_DAYS_OFF - self.days_off);
                    self.days_off += days;
                    self.time += days * DAY;
                    self.crash(i);
                    self.members[i].back_at = Some(self.step + 50 + self.rng.below(200));
                    self.note(format!("m{i} is off; {days} days pass"));
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The root writes a checkpoint: it keeps what counts and every other
    /// signer's record; only the root's own that no longer count go.
    fn checkpoint(&mut self) -> Check {
        let Some((by, key)) = self.signer(true) else { return Ok(()) };
        if let Some(kind) = self.deviating_checkpoint(by, &key) {
            let _ = self.sign(by, &key, kind);
            self.note(format!("m{by} checkpoints, deviating"));
        } else if self.write_checkpoint(by, &key).is_some() {
            self.note(format!("m{by} checkpoints"));
        } else {
            return Ok(());
        }
        if let Some((i, left)) = self.away
            && by != i
        {
            if left <= 1 {
                self.away = None;
                self.came_back += 1;
                self.members[i].back_at = Some(self.step + 1 + self.rng.below(20));
            } else {
                self.away = Some((i, left - 1));
            }
        }
        self.after_save(by)
    }

    /// The honest root's checkpoint on member by, through the core's
    /// writer: taken into its set like any record it signs. None when the
    /// writer refuses.
    /// The root's checkpoint that a refusal "checkpoint first" on member i
    /// asks for: the root writes it, and an admin's member takes it.
    /// The units and the number of the live devices' admissions in m{w}'s
    /// set (the newest counting device record of each device a change
    /// keeps), what a change of root must carry for nobody to drop out.
    fn live_admissions(&self, w: usize, st: &State, remove: &[KeyHash]) -> (u64, usize) {
        let set = &self.members[w].live.set;
        let at = |k: &KeyHash| st.roots.iter().position(|r| r == k).unwrap_or(0);
        let mut newest: BTreeMap<KeyHash, ((usize, u64), u64)> = BTreeMap::new();
        for r in set.ids().filter(|id| st.counting.contains(id)).filter_map(|id| set.get(id)) {
            let b = r.body();
            let Kind::Device(d) = &b.kind else { continue };
            if remove.contains(&d.key.hash()) || d.admin.as_ref().is_some_and(|a| remove.contains(&a.hash())) {
                continue;
            }
            let pos = (at(&b.signer), b.seq);
            let units = crate::records::keep::units(r.size());
            let e = newest.entry(d.key.hash()).or_insert((pos, units));
            if pos > e.0 {
                *e = (pos, units);
            }
        }
        (newest.values().map(|(_, u)| u).sum(), newest.len())
    }

    /// SIM_TRACE_CHANGE: a refused change of root's room, the roots'
    /// removals in the writer's set with their seen entries, and which of
    /// them a newer removal names.
    fn trace_change(&self, w: usize, st: &State, remove: &[KeyHash], dev: (u64, usize), rm: (u64, usize)) {
        let set = &self.members[w].live.set;
        let short = |h: &KeyHash| h.0[..3].iter().map(|b| format!("{b:02x}")).collect::<String>();
        let name = |h: &KeyHash| {
            self.members.iter().position(|m| m.key.hash == *h).map(|i| format!("m{i}")).unwrap_or_else(|| short(h))
        };
        let root_at = |h: &KeyHash| st.roots.iter().position(|r| r == h);
        std::eprintln!(
            "CHANGE m{w} refused: rooms {:?}, reserve {}, live admissions {} units / {} records, roots' removals {} units / {} records; roots {:?}; the owner's removals {:?}",
            (crate::records::keep::room(), crate::records::keep::ceiling(true), crate::records::keep::ceiling(false)),
            crate::records::keep::reserve(),
            dev.0,
            dev.1,
            rm.0,
            rm.1,
            st.roots.iter().map(short).collect::<Vec<_>>(),
            remove.iter().map(name).collect::<Vec<_>>()
        );
        let rms: Vec<&Record> = set
            .ids()
            .filter_map(|id| set.get(id))
            .filter(|r| matches!(r.body().kind, Kind::Revoke(_)) && st.roots.contains(&r.body().signer))
            .collect();
        for r in &rms {
            let b = r.body();
            let Kind::Revoke(rm) = &b.kind else { continue };
            let newer: Vec<String> = rms
                .iter()
                .filter(|o| {
                    let ob = o.body();
                    matches!(&ob.kind, Kind::Revoke(x) if x.keys.iter().any(|k| rm.keys.contains(k)))
                        && (root_at(&ob.signer), ob.seq) > (root_at(&b.signer), b.seq)
                })
                .map(|o| format!("{:?}", o.id()))
                .collect();
            std::eprintln!(
                "CHANGE   removal {:?} by root {:?} seq {} units {} counting {} keys {:?} seen {:?} named by newer {:?}",
                r.id(),
                root_at(&b.signer),
                b.seq,
                crate::records::keep::units(r.size()),
                st.counting.contains(&r.id()),
                rm.keys.iter().map(name).collect::<Vec<_>>(),
                rm.seen.iter().map(|x| format!("{}@{}", name(&x.key), x.seq)).collect::<Vec<_>>(),
                newer
            );
        }
        for d in &st.devices {
            std::eprintln!("CHANGE   device {} admin {} frozen {}", name(&d.key.hash()), d.admin.is_some(), d.frozen);
        }
    }

    /// The units and the number of the roots' removals in m{w}'s set, which
    /// a change of root carries before the devices' admissions.
    fn root_removals(&self, w: usize, st: &State) -> (u64, usize) {
        let set = &self.members[w].live.set;
        let rs: Vec<u64> = set
            .ids()
            .filter_map(|id| set.get(id))
            .filter(|r| matches!(r.body().kind, Kind::Revoke(_)) && st.roots.contains(&r.body().signer))
            .map(|r| crate::records::keep::units(r.size()))
            .collect();
        (rs.iter().sum(), rs.len())
    }

    fn checkpoint_for(&mut self, i: usize, key_name: &str) {
        if self.root_key(i).as_deref() == Some(key_name) {
            let _ = self.write_checkpoint(i, key_name);
            return;
        }
        let root = (0..self.members.len())
            .filter(|j| self.members[*j].on && !self.is_gone(*j))
            .find_map(|j| self.root_key(j).map(|n| (j, n)));
        let Some((j, name)) = root else { return };
        let Some(c) = self.write_checkpoint(j, &name) else { return };
        // A record leaves only once stored: a checkpoint whose save the
        // power cut never leaves the root.
        if !self.members[j].saved.mem.set.contains(&c.id()) {
            return;
        }
        let _ = self.members[i].live.set.insert(c);
        self.refresh(i);
    }

    fn write_checkpoint(&mut self, by: usize, key: &str) -> Option<Record> {
        let now = self.now(by);
        let m = &self.members[by].live;
        let r = match m.set.write_checkpoint(&m.state, &k(key), now) {
            Ok(r) => r,
            Err(_) => {
                CP_REFUSED.fetch_add(1, Ordering::Relaxed);
                return None;
            }
        };
        self.signed.insert(r.id());
        let m = &mut self.members[by].live;
        m.heads.insert(r.body().signer, (r.body().seq, r.id()));
        let _ = m.set.insert(r.clone());
        if !m.set.contains(&r.id()) {
            NOT_KEPT.fetch_add(1, Ordering::Relaxed);
        }
        self.refresh(by);
        self.save(by);
        Some(r)
    }

    /// With SIM_ROOT_DEVIATES=1, one checkpoint in three is the root's own
    /// making instead of the core writer's: half of them keep what counts
    /// and every other signer's record under the root's own head alone
    /// (past the root's ceiling when that is much), half a free choice of
    /// the held records.
    fn deviating_checkpoint(&mut self, by: usize, key: &str) -> Option<Kind> {
        if !self.mode.deviates || !self.rng.chance(1, 3) {
            return None;
        }
        self.deviated = true;
        let h = k(key).hash;
        let live = &self.members[by].live;
        let mut keep: Vec<RecordId> = live
            .set
            .ids()
            .filter(|id| live.state.counting.contains(id) || live.set.get(id).is_some_and(|r| r.body().signer != h))
            .copied()
            .collect();
        if self.rng.chance(1, 2) {
            let all: Vec<RecordId> = self.members[by].live.set.ids().copied().collect();
            keep = all.into_iter().filter(|_| self.rng.chance(1, 2)).collect();
        }
        keep.sort();
        let live = &self.members[by].live;
        let dropped: Vec<RecordId> =
            live.state.counting.iter().filter(|id| keep.binary_search(id).is_err()).copied().collect();
        self.deviant_dropped.extend(dropped);
        let heads = self.members[by]
            .live
            .heads
            .get(&h)
            .map(|(seq, id)| Head { key: h, seq: *seq, id: *id })
            .into_iter()
            .collect();
        Some(Kind::Checkpoint { heads, keep })
    }

    /// SIM_ADMIN_TWIN=1: after the admin key key on member by removed
    /// member t, a second record of that key at seq 1 (the key's two
    /// histories). Its removal must keep barring t at every member.
    fn admin_twin(&mut self, by: usize, key: &str, t: usize) {
        let kk = k(key);
        let set = &self.members[by].live.set;
        let Some(first) =
            set.ids().filter_map(|id| set.get(id)).find(|r| r.body().signer == kk.hash && r.body().seq == 1)
        else {
            return;
        };
        let mut body = first.body().clone();
        body.time_ms += 1;
        let Ok(twin) = Record::sign(body, &kk) else { return };
        self.signed.insert(twin.id());
        // The twin reaches one other member of the group, as if a second
        // device had the admin key, and spreads from there.
        let others: Vec<usize> = self.in_group().into_iter().filter(|j| *j != by && *j != t).collect();
        let Some(to) = self.rng.pick(&others) else { return };
        let _ = self.members[to].live.set.insert(twin);
        self.refresh(to);
        self.save(to);
        self.admin_twin = Some((t, self.changes));
        ADMIN_TWINS.fetch_add(1, Ordering::Relaxed);
        self.note(format!("a twin of m{by}'s admin key at seq 1 reaches m{to} after it removed m{t}"));
    }

    fn is_gone(&self, i: usize) -> bool {
        self.gone.is_some_and(|(g, _, _)| g == i)
    }

    /// Whether member w holds a change of root it does not apply whose
    /// new root is the root lost for good: that change waits for records
    /// nobody will give.
    fn waits_on_gone(&self, w: usize) -> bool {
        let Some((g, _, _)) = self.gone else { return false };
        let lost: BTreeSet<KeyHash> = self.members[g].live.keys.iter().map(|n| k(n).hash).collect();
        let m = &self.members[w].live;
        let chain = m.state.chain();
        m.set
            .ids()
            .filter(|id| !chain.contains(id))
            .filter_map(|id| m.set.get(id))
            .any(|r| matches!(&r.body().kind, Kind::Recovery { root, .. } if lost.contains(&root.hash())))
    }

    /// SIM_ROOT_LOST=1: the root signs a record and a checkpoint that
    /// names it, the checkpoint alone reaches one member, and the root is
    /// lost for good before the record leaves.
    fn root_lost(&mut self) -> Check {
        let Some((by, key)) = self.signer(true) else { return Ok(()) };
        let Some(kind) = self.own_device(by) else { return Ok(()) };
        let others: Vec<usize> = self.in_group().into_iter().filter(|j| *j != by).collect();
        let Some(to) = self.rng.pick(&others) else { return Ok(()) };
        if self.sign(by, &key, kind).is_none() {
            return Ok(());
        }
        let Some(c) = self.write_checkpoint(by, &key) else { return Ok(()) };
        // A record leaves only once stored: a checkpoint whose save the
        // power cut never leaves the root.
        let reached = self.members[by].saved.mem.set.contains(&c.id());
        if reached {
            let _ = self.members[to].live.set.insert(c.clone());
            self.refresh(to);
            self.save(to);
        }
        self.crash(by);
        self.members[by].back_at = None;
        self.admitted[by] = false;
        self.gone = Some((by, c.id(), self.changes));
        if reached {
            self.note(format!("the root m{by} is lost; its checkpoint reached m{to} without the record it names"));
        } else {
            self.note(format!("the root m{by} is lost with its checkpoint, which it never stored"));
        }
        self.after_save(to)
    }

    /// With the root lost and no change of root since: every member that
    /// holds the checkpoint counts the one before, and once missing()
    /// gives up it tells the checkpoint as waiting for records nobody has.
    fn lost_root_holds(&mut self, group: &[usize]) -> Check {
        let Some((_, c, changes)) = self.gone else { return Ok(()) };
        if self.changes != changes {
            return Ok(());
        }
        for i in group {
            let m = &mut self.members[*i].live;
            if !m.set.contains(&c) {
                continue;
            }
            if m.state.counting.contains(&c) {
                // A checkpoint counts once every record of its keep is held;
                // the record a head names need not be (docs/protocol.md,
                // "Checkpoints"), so the lost record may stay lost.
                let keep = match m.set.get(&c).map(|r| &r.body().kind) {
                    Some(Kind::Checkpoint { keep, .. }) => keep.clone(),
                    _ => Vec::new(),
                };
                if keep.iter().any(|id| !m.set.contains(id)) {
                    return Err(format!("m{i} counts a checkpoint whose kept record was lost with the root"));
                }
                continue;
            }
            // A checkpoint of a root the member does not know yet (the
            // change of root went down with the root) waits for nothing;
            // nor one of a root with two histories, whose checkpoints count
            // for nothing until a change of root.
            if m.set.get(&c).map(|r| r.body().signer) != m.state.roots.last().copied() || stopped(&m.state) {
                continue;
            }
            let state = m.state.clone();
            for _ in 0..=crate::records::set::MISSING_ROUNDS {
                m.set.missing(&state);
            }
            if !m
                .set
                .stuck_checkpoints()
                .iter()
                .any(|(id, why)| *id == c && *why == crate::records::Stuck::NeverOffered)
            {
                return Err(format!("m{i} raised no notice for a checkpoint waiting for a record nobody has"));
            }
        }
        Ok(())
    }

    /// Whether a deviating root's checkpoint left the root's own device
    /// out: a member that holds the current root key of the longest chain
    /// of changes counts no device of its own.
    fn root_left_itself(&self) -> bool {
        let longest = self.members.iter().map(|m| m.live.state.chain().len()).max().unwrap_or(0);
        self.deviated
            && (0..self.members.len()).any(|i| {
                let m = &self.members[i];
                let st = &m.live.state;
                self.admitted[i]
                    && !self.is_gone(i)
                    && !st.halted()
                    && st.chain().len() == longest
                    && st.roots.last().is_some_and(|r| m.live.keys.iter().any(|n| k(n).hash == *r))
                    && st.device(&m.id).is_none()
            })
    }

    /// Whether a deviating root's checkpoint left nobody in at the newest
    /// root: a member that holds the current root key of the longest chain
    /// of changes counts no admitted member, itself included.
    fn root_left_nobody(&self) -> bool {
        let longest = self.members.iter().map(|m| m.live.state.chain().len()).max().unwrap_or(0);
        self.deviated
            && (0..self.members.len()).any(|i| {
                let m = &self.members[i];
                let st = &m.live.state;
                self.admitted[i]
                    && !self.is_gone(i)
                    && !st.halted()
                    && st.chain().len() == longest
                    && st.roots.last().is_some_and(|r| m.live.keys.iter().any(|n| k(n).hash == *r))
                    && (0..self.members.len())
                        .all(|j| !self.admitted[j] || st.device_by_key(&self.members[j].key.hash).is_none())
            })
    }

    /// Whether member i, with a deviating root, counts none of the
    /// admitted members, itself included, while it holds a checkpoint of
    /// its root: the stated limit of a checkpoint that left nobody in.
    fn counts_nobody(&self, i: usize) -> bool {
        let m = &self.members[i].live;
        self.deviated
            && m.state.roots.last().is_some_and(|root| {
                m.set.ids().any(|id| {
                    m.set
                        .get(id)
                        .is_some_and(|r| r.body().signer == *root && matches!(r.body().kind, Kind::Checkpoint { .. }))
                })
            })
            && (0..self.members.len())
                .all(|j| !self.admitted[j] || m.state.device_by_key(&self.members[j].key.hash).is_none())
    }

    /// Whether a checkpoint of a root that some member holds keeps more
    /// than one ROOM: the stated limit N-1, whether or not it waits at
    /// the end of the run.
    fn keeps_past_room(&self) -> bool {
        self.members.iter().any(|x| {
            x.live.set.ids().filter_map(|id| x.live.set.get(id)).any(|r| match &r.body().kind {
                Kind::Checkpoint { keep, .. } if x.live.state.roots.contains(&r.body().signer) => {
                    let units: u64 = keep
                        .iter()
                        .filter_map(|id| self.members.iter().find_map(|y| y.live.set.get(id)))
                        .map(|r| crate::records::keep::units(r.envelope().len()))
                        .sum();
                    units > crate::records::keep::room()
                }
                _ => false,
            })
        })
    }

    /// Whether what the waiting checkpoints of the current root keep
    /// passes one ROOM aside on member i: the stated limit N-1.
    fn past_one_room(&self, i: usize) -> bool {
        let m = &self.members[i].live;
        let Some(root) = m.state.roots.last() else { return false };
        let mut kept: BTreeSet<RecordId> = BTreeSet::new();
        for id in m.set.ids() {
            let Some(r) = m.set.get(id) else { continue };
            if r.body().signer != *root || m.state.counting.contains(id) {
                continue;
            }
            if let Kind::Checkpoint { keep, .. } = &r.body().kind {
                kept.extend(keep.iter().copied());
            }
        }
        let units: u64 = kept
            .iter()
            .filter_map(|id| self.members.iter().find_map(|x| x.live.set.get(id)))
            .map(|r| crate::records::keep::units(r.envelope().len()))
            .sum();
        units > crate::records::keep::room()
    }

    /// The root makes a device an admin.
    fn make_admin(&mut self) -> Check {
        if let Some((by, key)) = self.signer(true)
            && let Some(t) = self.target(by, |d| d.admin.is_none() && !d.frozen)
        {
            let name = format!("sim{}/admin{}", self.seed, self.admins);
            self.admins += 1;
            let ds = self.members[by].live.state.device(&self.members[t].id).unwrap().clone();
            let mut d = self.device_of(by, &ds);
            let (powers, commands) = admin_grants();
            d.admin = Some(k(&name).key);
            d.powers = powers;
            d.commands = commands;
            self.members[t].live.keys.push(name);
            self.save(t);
            if self.sign(by, &key, Kind::device(d)).is_some() {
                self.note(format!("m{by} makes m{t} an admin"));
                self.after_save(by)?;
            }
        }
        Ok(())
    }

    /// The shape of a cut: an admin's own device signs past its room, so
    /// that its own set turns some of them away and nobody else ever gets
    /// them; later the same key signs again (checkpoints may come between)
    /// and a fresh member joins when one is left; quiet compares them all.
    fn flood(&mut self) -> Check {
        match self.flood.clone() {
            None => {
                let admins: Vec<(usize, String)> =
                    self.in_group().into_iter().filter_map(|i| self.admin_key(i).map(|n| (i, n))).collect();
                if admins.is_empty() {
                    // The shape needs an admin: the root makes one first.
                    if self.admins < MAX_ADMINS {
                        self.make_admin()?;
                    }
                    return Ok(());
                }
                let (by, key) = admins[self.rng.below(admins.len())].clone();
                let n = self.rng.range(6, 9);
                let signed = self.resign(by, &key, n as usize);
                if signed > 0 {
                    self.note(format!("m{by} signs {signed} records with its admin key, past its room"));
                    self.flood = Some((by, key, 1));
                    self.after_save(by)?;
                }
            }
            Some((by, key, 1)) => {
                if !self.members[by].on {
                    return Ok(());
                }
                if self.admin_key(by).as_deref() != Some(key.as_str()) {
                    self.flood = None;
                    return Ok(());
                }
                let n = self.rng.range(2, 3);
                let signed = self.resign(by, &key, n as usize);
                if signed == 0 {
                    return Ok(());
                }
                self.flood = Some((by, key, 2));
                CUT_SHAPE.fetch_add(1, Ordering::Relaxed);
                // A fresh member, when one is left, gets it all at once.
                let free: Vec<usize> = (0..self.members.len()).filter(|t| !self.admitted[*t]).collect();
                if let Some(t) = self.rng.pick(&free)
                    && let Some((root, rk)) = self.signer(true)
                {
                    self.admit_by(root, &rk, t);
                    self.note(format!("m{by} signs {signed} more with its admin key; m{root} admits m{t} fresh"));
                    self.after_save(root)?;
                } else {
                    self.note(format!("m{by} signs {signed} more with its admin key"));
                }
                self.after_save(by)?;
            }
            Some(_) => {}
        }
        Ok(())
    }

    /// Member by signs n device records again, unchanged, with key: the
    /// devices it may edit (not itself, not the root's, not an admin's).
    /// Returns how many it signed: past the room the set drops some.
    fn resign(&mut self, by: usize, key: &str, n: usize) -> usize {
        let mut took = 0;
        for _ in 0..n {
            let Some(t) = self.target(by, |d| d.admin.is_none() && !d.frozen) else { break };
            let Some(ds) = self.members[by].live.state.device(&self.members[t].id).cloned() else { break };
            let d = self.device_of(by, &ds);
            if self.sign(by, key, Kind::device(d)).is_none() {
                break;
            }
            took += 1;
        }
        took
    }

    /// An admitted member goes off until the root has checkpointed two or
    /// three times.
    fn go_away(&mut self) {
        let root = self.signer(true).map(|(by, _)| by);
        let on: Vec<usize> = self
            .on_members()
            .into_iter()
            .filter(|i| self.admitted[*i] && Some(*i) != root && self.members[*i].back_at.is_none())
            .collect();
        if on.len() < 2 {
            return;
        }
        let Some(i) = self.rng.pick(&on) else { return };
        let left = self.rng.range(2, 3) as u32;
        self.crash(i);
        // Back on its own only if the checkpoints never come.
        self.members[i].back_at = Some(self.step + 400);
        self.away = Some((i, left));
        self.note(format!("m{i} is away over {left} checkpoints"));
    }

    /// The owner enters the recovery key on a member and makes it the
    /// root; with fork, on two members from the same seq; with halted, on
    /// a halted member, which ends the halt.
    fn change_root(&mut self, fork: bool, halted: bool) -> Check {
        let g: Vec<usize> = if let Some(w) = self.writers.take() {
            w
        } else if halted {
            self.on_members()
                .into_iter()
                .filter(|i| {
                    // Not one its own view has removed: the core's writer
                    // refuses that device (in a root fork one history may
                    // remove it and the other not).
                    let m = &self.members[*i];
                    self.admitted[*i] && !m.live.state.revoked.contains(&m.key.hash) && stopped(&m.live.state)
                })
                .collect()
        } else {
            self.in_group()
        };
        let Some(i) = self.rng.pick(&g) else { return Ok(()) };
        let tip = self.members[i].live.state.chain().len();
        let other = if fork {
            let same: Vec<usize> =
                g.iter().copied().filter(|j| *j != i && self.members[*j].live.state.chain().len() == tip).collect();
            match self.rng.pick(&same) {
                Some(j) => Some(j),
                None => return Ok(()),
            }
        } else {
            None
        };
        for w in core::iter::once(i).chain(other) {
            let st = self.members[w].live.state.clone();
            // A halted state lists no devices: the member is named anew.
            let device = match st.device(&self.members[w].id) {
                Some(ds) => self.device_of(w, &ds.clone()),
                None => {
                    let mut d = Device::new(self.members[w].key.key.clone(), &format!("m{w}"), ROLE_PHONE);
                    d.rights = RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS;
                    d
                }
            };
            let mut remove = Vec::new();
            if let Some(rd) = st.root_device
                && rd != self.members[w].id
                && self.rng.chance(1, 3)
                && let Some(t) = self.members.iter().position(|x| x.id == rd)
            {
                remove.push(self.members[t].key.hash);
            }
            self.changes += 1;
            let name = format!("sim{}/root{}", self.seed, self.changes);
            let (recovery, new_root) = (k(&self.recovery_name), k(&name));
            let now = self.now(w);
            // The heads of changes the writer holds, and those its state
            // does not apply (waiting for a list, unreadable or void): an
            // honest writer refuses over those and never writes a second
            // head at a seq it holds one for.
            let set = &self.members[w].live.set;
            let chain = st.chain();
            let held: Vec<(u64, RecordId)> = set
                .ids()
                .filter_map(|id| set.get(id))
                .filter(|r| matches!(r.body().kind, Kind::Recovery { .. }))
                .map(|r| (r.body().seq, r.id()))
                .collect();
            let unapplied = held.iter().any(|(_, id)| !chain.contains(id));
            // Its new root lost for good, a waiting change never applies:
            // the person makes another new root over it
            // (`write_change_over_waiting`). Otherwise waiting is the
            // writer's answer.
            let over = unapplied && !halted && self.waits_on_gone(w);
            let set = &mut self.members[w].live.set;
            let write = if over { RecordSet::write_change_over_waiting } else { RecordSet::write_change };
            let own_key = device.key.hash();
            let mut out = remove.clone();
            let mut tried =
                write(set, &st, &recovery, crate::testkit::rk2(), &new_root, device.clone(), &out, false, now);
            // Ending a halt in small rooms, the person leaves devices out
            // until the change fits, as the app asks ("leave out some
            // devices"): the newest first.
            while halted
                && tried.as_ref().err().is_some_and(|e| format!("{e:?}").contains(crate::records::set::CHANGE_TOO_BIG))
            {
                let Some(d) = st.devices.iter().rev().map(|d| d.key.hash()).find(|h| *h != own_key && !out.contains(h))
                else {
                    break;
                };
                out.push(d);
                tried = write(set, &st, &recovery, crate::testkit::rk2(), &new_root, device.clone(), &out, false, now);
            }
            // Ending a halt over a change of root that waits here: the
            // person makes the new root over it, as the writer offers.
            if halted
                && tried.as_ref().err().is_some_and(|e| format!("{e:?}").contains(crate::records::set::CHANGE_WAITING))
            {
                tried = RecordSet::write_change_over_waiting(
                    set,
                    &st,
                    &recovery,
                    crate::testkit::rk2(),
                    &new_root,
                    device.clone(),
                    &out,
                    false,
                    now,
                );
            }
            if out.len() > remove.len() {
                LEFT_TO_FIT.fetch_add(1, Ordering::Relaxed);
            }
            let written = match tried {
                Ok(x) => x,
                Err(e) if halted => return Err(format!("the recovery key could not end the halt on m{w}: {e:?}")),
                Err(_) if unapplied => {
                    self.note(format!("m{w} refuses a change over a change it does not apply"));
                    continue;
                }
                Err(e) if format!("{e:?}").contains(crate::records::set::CHANGE_TOO_BIG) => {
                    // Expected only where the live devices' admissions
                    // alone pass what a change carries.
                    let (units, n) = self.live_admissions(w, &st, &remove);
                    let (ru, rn) = self.root_removals(w, &st);
                    let (reserve, max) = (crate::records::keep::reserve(), crate::records::LIST_MAX);
                    if units > reserve || n > max {
                        CHANGE_TOO_BIG.fetch_add(1, Ordering::Relaxed);
                        self.note(format!("m{w} refuses a change whose live devices pass the reserve"));
                        continue;
                    }
                    if std::env::var("SIM_TRACE_CHANGE").is_ok() {
                        self.trace_change(w, &st, &remove, (units, n), (ru, rn));
                    }
                    // The cut roots' removals ride as the new root's own
                    // records, outside the reserve: a refusal where the live
                    // devices fit is a failure, removals or not.
                    if units + ru > reserve || n + rn > max {
                        CHANGE_TOO_BIG_REMOVALS.fetch_add(1, Ordering::Relaxed);
                    }
                    return Err(format!(
                        "m{w} refused a change of root though its live devices fit ({units} units of {reserve}, {n} records; the roots' removals {ru} units, {rn} records): {e:?}"
                    ));
                }
                Err(e) => return Err(format!("m{w} could not write a change of root: {e:?}")),
            };
            self.change_lists.push(written.list.0.clone());
            if let Some((s, _)) = held.iter().find(|(s, _)| *s == written.record.body().seq) {
                return Err(format!("m{w} wrote a second change at seq {s}, where it holds one"));
            }
            if unapplied && !halted && !over {
                return Err(format!("m{w} wrote a change over a change it does not apply"));
            }
            // Any two changes at one seq are a fork, whether written at
            // once on purpose or by members that did not know each other's.
            let (seq, id) = (written.record.body().seq, written.record.id());
            let mut forked = false;
            for (s, other) in &self.heads {
                if *s == seq {
                    self.forks.push((*other, id));
                    forked = true;
                }
            }
            if forked {
                // By which act: the recovery key used twice on purpose
                // (a change asked twice, two carriers), or by members of
                // a split network that did not know each other's change.
                let n = if fork { &FORKS_TWICE } else { &FORKS_SPLIT };
                n.fetch_add(1, Ordering::Relaxed);
            }
            self.heads.push((seq, id));
            let mut records = alloc::vec![written.record.clone()];
            records.extend(written.first.iter().cloned());
            self.signed.extend(records.iter().map(Record::id));
            let m = &mut self.members[w].live;
            m.set.insert_all(records.iter().cloned());
            let _ = m.set.insert_list(&written.list.encode());
            m.set.insert_all(records);
            let last = written.first.last().unwrap();
            m.heads.insert(new_root.hash, (last.body().seq, last.id()));
            m.keys.push(name);
            self.refresh(w);
            self.save(w);
            for h in &remove {
                self.removed.insert(*h);
            }
            self.note(format!("the recovery key makes m{w} the root{}", if fork { " (fork)" } else { "" }));
        }
        for w in core::iter::once(i).chain(other) {
            self.after_save(w)?;
        }
        Ok(())
    }

    fn fault(&mut self) -> Check {
        let n = self.members.len();
        let roll = match &self.plan {
            Some(p) => Plan::roll(&mut self.rng, &p.faults.clone(), &FAULTS),
            None => self.rng.below(100),
        };
        match roll {
            0..=34 => {
                let on = self.on_members();
                if let (Some(a), Some(b)) = (self.rng.pick(&on), self.rng.pick(&on))
                    && a != b
                    && self.side[a] == self.side[b]
                {
                    for says in self.session(a, b) {
                        self.net.push(Msg { from: a, to: b, says });
                    }
                }
            }
            35..=74 if !self.net.is_empty() => {
                // Any message, not the oldest: the network reorders.
                let x = self.rng.below(self.net.len());
                let msg = self.net.swap_remove(x);
                if self.rng.chance(1, 12) {
                    let again = Msg { from: msg.from, to: msg.to, says: msg.says.clone() };
                    self.net.push(again);
                }
                if self.side[msg.from] == self.side[msg.to] {
                    let crash = self.rng.chance(1, 40);
                    let to = msg.to;
                    self.deliver(msg, crash)?;
                    if crash {
                        self.note(format!("m{to} crashes while taking a message"));
                    }
                }
            }
            75..=79 if !self.net.is_empty() => {
                let x = self.rng.below(self.net.len());
                self.net.swap_remove(x);
            }
            80..=82 => {
                for s in &mut self.side {
                    *s = self.rng.chance(1, 2);
                }
                self.note(String::from("the network splits"));
            }
            83..=86 => {
                self.side = alloc::vec![false; n];
            }
            87..=89 => {
                let on = self.on_members();
                if on.len() > 2
                    && let Some(i) = self.rng.pick(&on)
                {
                    self.crash(i);
                    self.note(format!("m{i} crashes"));
                }
            }
            90..=94 => {
                let down: Vec<usize> = (0..n)
                    .filter(|i| !self.members[*i].on && self.members[*i].back_at.is_none() && !self.is_gone(*i))
                    .collect();
                if let Some(i) = self.rng.pick(&down) {
                    self.restart(i)?;
                    self.note(format!("m{i} restarts"));
                }
            }
            // A seed's roll that no arm above takes moves a clock, as it
            // always did; a schedule's only when it chose the skew.
            _ if self.plan.is_none() || (95..=99).contains(&roll) => {
                let i = self.rng.below(n);
                let edge = self.plan.as_ref().map_or(0, |p| p.edge);
                let skew = if edge > 0 && self.rng.byte() < edge {
                    // At the allowance, a millisecond or two seconds either
                    // side, or well past it, ahead or behind.
                    const NEAR: [i64; 6] = [-2_000, -1, 0, 1, 2_000, 30_000];
                    let near = NEAR[self.rng.below(NEAR.len())];
                    let at = crate::copies::fresh::ALLOWANCE_MS as i64 + near;
                    let skew = if self.rng.byte() & 1 == 0 { at } else { -at };
                    EDGE_SKEWS.fetch_add(1, Ordering::Relaxed);
                    self.note(format!("m{i}'s clock moves {skew} ms, at the edge of the allowance"));
                    skew
                } else {
                    self.rng.range(0, 2 * SKEW_MS) as i64 - SKEW_MS as i64
                };
                self.members[i].offset = skew;
            }
            _ => {}
        }
        Ok(())
    }

    fn run(&mut self, steps: usize) -> Check {
        while self.step < steps {
            self.step += 1;
            self.rng.step(self.step);
            self.time += self.rng.range(SECOND, 30 * SECOND);
            for i in 0..self.members.len() {
                if self.members[i].back_at.is_some_and(|s| s <= self.step) {
                    self.restart(i)?;
                    self.note(format!("m{i} is back"));
                }
            }
            let act = match &self.plan {
                Some(p) => self.rng.byte() < p.act,
                None => self.rng.chance(1, 4),
            };
            if act {
                self.act()?
            } else {
                self.fault()?
            }
            for i in 0..self.members.len() {
                if self.members[i].dying {
                    self.members[i].dying = false;
                    self.crash(i);
                }
            }
        }
        // Cut saves belong to the run; the quiet phase writes whole.
        if let Some(p) = &mut self.plan {
            p.torn = 0;
        }
        self.rng.settle();
        Ok(())
    }

    /// Heals the network, brings everyone back with the world's clock,
    /// and syncs every pair until nothing changes.
    fn quiet(&mut self) -> Check {
        let n = self.members.len();
        self.side = alloc::vec![false; n];
        for i in 0..n {
            if !self.members[i].on {
                self.restart(i)?;
            }
            self.members[i].offset = 0;
        }
        // A clock set past the allowance left copies stamped ahead of the
        // others (a member's clock never runs back): time passes until the
        // last of them is within the allowance, as it would once the
        // clocks were right. Seeds never move a clock that far.
        if self.plan.as_ref().is_some_and(|p| p.edge > 0) {
            self.time += 2 * crate::copies::fresh::ALLOWANCE_MS;
        }
        let print = |w: &World| -> Vec<([u8; 32], usize, usize, usize, usize)> {
            w.members
                .iter()
                .map(|m| {
                    (
                        m.live.set.version(),
                        m.live.copies.len(),
                        m.live.waiting.len(),
                        m.live.statements.len(),
                        w.shown.len(),
                    )
                })
                .collect()
        };
        for _ in 0..QUIET_ROUNDS {
            let before = print(self);
            while !self.net.is_empty() {
                let x = self.rng.below(self.net.len());
                let msg = self.net.swap_remove(x);
                self.deliver(msg, false)?;
            }
            for a in 0..n {
                for b in 0..n {
                    // A root lost for good stays off: it talks to nobody.
                    if a != b && self.members[a].on {
                        for says in self.session(a, b) {
                            self.deliver(Msg { from: a, to: b, says }, false)?;
                        }
                    }
                }
            }
            // A protocol-shaped session leaves its replies in the net: drain them
            // before comparing, so a quiet round ends only when nothing moves.
            while !self.net.is_empty() {
                let x = self.rng.below(self.net.len());
                let msg = self.net.swap_remove(x);
                self.deliver(msg, false)?;
            }
            if print(self) == before {
                return Ok(());
            }
        }
        Err(format!("the group did not settle in {QUIET_ROUNDS} rounds of sync"))
    }

    /// The checks once quiet: every member of the group holds the same
    /// records, and a restart of each gives back what it wrote. Returns
    /// the members of the group and its state.
    fn settled(&mut self) -> Result<(Vec<usize>, State), String> {
        for i in 0..self.members.len() {
            self.crash(i);
            self.restart(i)?;
        }
        // A fork's proof reaches every member that took one of its heads.
        let mut evidence_lost = false;
        for (i, m) in self.members.iter().enumerate() {
            for (a, b) in &self.forks {
                // Once a change of root ended them, a root's two histories
                // decide nothing and need not reach anyone.
                let ended =
                    self.twin_pairs.iter().any(|(x, y, h)| (x, y) == (a, b) && m.live.state.roots.last() != Some(h));
                let (ha, hb) = (m.live.set.contains(a), m.live.set.contains(b));
                // A removed device need not get the other head: nobody
                // answers it (docs/design.md).
                let removed = self.removed.contains(&m.key.hash);
                if ha != hb
                    && !ended
                    && !removed
                    && !self.is_gone(i)
                    && m.live.state.device_by_key(&m.key.hash).is_some()
                {
                    // A head that only devices out of m's view hold makes no
                    // split: a removed device, or one whose removal a
                    // checkpoint pruned with its admission, is never handed
                    // the pair; nor one that only a root lost for good held. Counted, as
                    // the evidence dies there.
                    let other = if ha { b } else { a };
                    let removed_only = self.members.iter().enumerate().all(|(k, x)| {
                        !x.live.set.contains(other)
                            || m.live.state.device_by_key(&x.key.hash).is_none()
                            || self.is_gone(k)
                    });
                    if removed_only {
                        evidence_lost = true;
                        continue;
                    }
                    return Err(format!("m{i} took one head of a fork and never the other"));
                }
            }
        }
        // Two changes of root at one seq: no member may live on either
        // head unhalted while another lives on the other. Each list may
        // leave the other side out, so the proof needs a road of its own.
        for (x, (sa, a)) in self.heads.iter().enumerate() {
            for (sb, b) in self.heads.iter().skip(x + 1) {
                if sa != sb {
                    continue;
                }
                let live_on = |h: &RecordId| {
                    (0..self.members.len()).find(|j| {
                        let st = &self.members[*j].live.state;
                        self.admitted[*j] && !self.is_gone(*j) && !st.halted() && st.chain().contains(h)
                    })
                };
                if let (Some(i), Some(j)) = (live_on(a), live_on(b)) {
                    RECOVERY_FORK_LIVE.fetch_add(1, Ordering::Relaxed);
                    return Err(format!(
                        "both heads of a recovery fork at seq {sa} live, nobody halted (m{i} on one, m{j} on the other)"
                    ));
                }
            }
        }
        let mut count: BTreeMap<[u8; 32], usize> = BTreeMap::new();
        // The members that count themselves in: a removed member that took
        // its removal does not.
        // A halted member lists no devices; it counts itself in all the same.
        let own = |m: &Member| m.live.state.halted() || m.live.state.device_by_key(&m.key.hash).is_some();
        // A root lost for good never comes back, even when a member that
        // never heard of the loss admits its key again.
        // With the root lost for good, a member whose removal counts in the
        // view of a member that was not removed has no vote either: it is
        // out, whatever it knows itself (docs/design.md: a removed device
        // need not learn it).
        let removed_seen = |i: usize| {
            let h = self.members[i].key.hash;
            self.gone.is_some()
                && self.removed.contains(&h)
                && (0..self.members.len()).any(|j| {
                    self.admitted[j]
                        && !self.is_gone(j)
                        && !self.removed.contains(&self.members[j].key.hash)
                        && (self.members[j].live.state.revoked.contains(&h)
                            || self.members[j].live.state.device_by_key(&h).is_none())
                })
        };
        for i in (0..self.members.len())
            .filter(|i| self.admitted[*i] && !self.is_gone(*i) && own(&self.members[*i]) && !removed_seen(*i))
        {
            *count.entry(self.members[i].live.set.digest()).or_default() += 1;
        }
        // The group's records: the longest chain of changes of root (a
        // member left behind by one is no reference), then those most
        // members hold, then the more records.
        let rank = |d: &[u8; 32]| {
            let m = self.members.iter().find(|m| m.live.set.digest() == *d).unwrap();
            // With a deviating root, the newer of its checkpoints first: a
            // device that one of them left out never learns it is out
            // (docs/threat-model.md), and it is no reference.
            let cp = if self.deviated {
                m.live.state.checkpoint.and_then(|c| m.live.set.get(&c)).map_or(0, |r| r.body().seq)
            } else {
                0
            };
            (m.live.state.chain().len(), cp, count[d], m.live.set.len())
        };
        if evidence_lost {
            EVIDENCE_LOST.fetch_add(1, Ordering::Relaxed);
        }
        // The reference is the root's own view: the member that holds the
        // current root key (the newest chain among those that hold theirs)
        // and whose state names at least one admitted member. Only without
        // one (the root lost for good, or a root that left nobody in) are
        // the members' sets ranked. A member the root's view names neither
        // as a device nor as removed is unknown to the group: it is checked
        // on its own (it must learn it is out), never counted toward the
        // group's records.
        let root_view = (0..self.members.len())
            .filter(|i| self.admitted[*i] && !self.is_gone(*i))
            .filter(|i| {
                let m = &self.members[*i];
                m.live.state.roots.last().is_some_and(|r| m.live.keys.iter().any(|n| k(n).hash == *r))
            })
            .filter(|i| {
                let st = &self.members[*i].live.state;
                st.halted()
                    || (0..self.members.len())
                        .any(|j| self.admitted[j] && st.device_by_key(&self.members[j].key.hash).is_some())
            })
            .max_by_key(|i| self.members[*i].live.state.chain().len())
            .map(|i| self.members[i].live.set.digest());
        if root_view.is_none() {
            RANKED.fetch_add(1, Ordering::Relaxed);
        }
        let Some(digest) = root_view.or_else(|| count.keys().max_by_key(|d| rank(d)).copied()) else {
            // A free keep that dropped the device records leaves nobody in:
            // the root key's power. Nobody may talk to anyone then, so the
            // views cannot meet; what is required is that nobody acts on
            // its own: no member seals a copy.
            if self.deviated {
                let held: Vec<usize> =
                    (0..self.members.len()).filter(|i| self.admitted[*i] && !removed_seen(*i)).collect();
                for i in held {
                    if self.copy(i, None).is_some() {
                        return Err(format!("m{i} sealed a copy after the root's checkpoint left nobody in"));
                    }
                }
                ROOT_POWER.fetch_add(1, Ordering::Relaxed);
                return Ok((Vec::new(), State::default()));
            }
            // Nobody counts itself in: every member was removed and took
            // its removal, or is out, with the root lost for good. A legal
            // end: what is required is that nobody acts as a member.
            let held: Vec<usize> = (0..self.members.len()).filter(|i| self.admitted[*i] && !removed_seen(*i)).collect();
            for i in held {
                if self.copy(i, None).is_some() {
                    return Err(format!("m{i} sealed a copy with nobody in the group"));
                }
            }
            return Ok((Vec::new(), State::default()));
        };
        let at = self.members.iter().position(|m| m.live.set.digest() == digest).unwrap();
        let state = self.members[at].live.state.clone();
        // With the root lost for good the reference may be a member that
        // never heard of a removal, as when only the lost root and removed
        // members held it (a member that took its removal, or that a
        // checkpoint made unknown, says nothing more): a member that counts
        // itself out is out all the same, and is checked on that alone. Not
        // a root: one whose own device is out is a deviating root's limit.
        let ranked = root_view.is_none() && self.gone.is_some();
        // A root lost for good after it removed every member left: each of
        // them is out, as is one whose removal a member still in counts.
        let everyone_removed = (0..self.members.len())
            .filter(|i| self.admitted[*i] && !self.is_gone(*i))
            .all(|i| self.removed.contains(&self.members[i].key.hash));
        let out = |i: usize| {
            let m = &self.members[i];
            let root = m.live.state.roots.last().is_some_and(|r| m.live.keys.iter().any(|n| k(n).hash == *r));
            ranked
                && ((!state.halted() && !own(m) && !root)
                    || removed_seen(i)
                    || (self.removed.contains(&m.key.hash) && everyone_removed))
        };
        let out_list: Vec<usize> = (0..self.members.len()).filter(|i| out(*i)).collect();
        // A fork's heads go to every peer: once the group is halted, every
        // member that was ever admitted must be halted on the same fork.
        let group: Vec<usize> = (0..self.members.len())
            .filter(|i| {
                self.admitted[*i]
                    && !self.is_gone(*i)
                    && (state.halted() || state.device_by_key(&self.members[*i].key.hash).is_some())
            })
            .collect();
        for i in &group {
            let st = &self.members[*i].live.state;
            // A halted group is compared on being halted and on its fork
            // alone: each member keeps what it held below the fork.
            if state.halted() {
                if !st.halted() || st.fork != state.fork {
                    return Err(format!("m{i} is not halted on the group's fork"));
                }
            } else if out(*i) {
                // It counts itself out, which is all it can know.
            } else if self.members[*i].live.set.digest() != digest {
                if self.root_left_nobody() {
                    // The stated limit of a deviating root: its checkpoint
                    // left nobody in, itself included, and with it the
                    // records its change of root's first checkpoint names;
                    // the others cannot follow it (docs/threat-model.md).
                    return Err(format!(
                        "{LIMIT}m{i} holds other records than the group: the root's checkpoint left nobody in"
                    ));
                }
                if self.root_left_itself() {
                    // The stated limit of a deviating root: its checkpoint
                    // left the root's own device out, so no member talks to
                    // it any more (docs/threat-model.md).
                    return Err(format!(
                        "{LIMIT}m{i} holds other records than the group: the root's checkpoint left the root's own device out"
                    ));
                }
                if self.counts_nobody(*i) {
                    // The stated limit of a deviating root: the checkpoint
                    // this member counted (as it joined, say) left nobody
                    // in, and it stays apart (docs/threat-model.md).
                    return Err(format!(
                        "{LIMIT}m{i} holds other records than the group: the root's checkpoint left nobody in"
                    ));
                }
                if self.deviated
                    && self.members[*i].live.set.aside().next().is_some()
                    && self.members[*i].live.state.chain().len() < state.chain().len()
                {
                    // The stated limit of a deviating root: a new root's
                    // checkpoint pruned its own first records, and a member
                    // that takes the change later waits for them for good.
                    return Err(format!(
                        "{LIMIT}m{i} holds other records than the group: a new root's checkpoint pruned its first records"
                    ));
                }
                return Err(format!("m{i} holds other records than the group after the network went quiet"));
            } else if self.aside(*i) != self.aside(at)
                && !(self.deviated && self.members[*i].live.state == self.members[at].live.state)
            {
                // With a deviating root the root may keep aside its own
                // records that its checkpoint above the counting one brings
                // back: they never sync, and count for nothing.
                return Err(format!("m{i} keeps other records aside than m{at} after the network went quiet"));
            }
        }
        if !self.aside(at).is_empty() {
            ASIDE_RUNS.fetch_add(1, Ordering::Relaxed);
        }
        for (i, m) in self.members.iter().enumerate() {
            // A root lost for good never learns anything, even a removal of
            // its key that a member that never heard of the loss admitted
            // again.
            if self.is_gone(i) {
                continue;
            }
            // A removed device need not learn it (docs/design.md): what
            // is required is that nobody answers it, and the last copy is
            // sealed to the group's readers alone (`last_copy`). Counted.
            if !state.halted() && state.revoked.contains(&m.key.hash) && !m.live.state.revoked.contains(&m.key.hash) {
                NOT_LEARNED.fetch_add(1, Ordering::Relaxed);
            }
            // A removed device that holds the root's counting checkpoint:
            // given with the root's removal (`RecordSet::for_peer`).
            if !state.halted()
                && state.revoked.contains(&m.key.hash)
                && state.checkpoints.iter().any(|c| m.live.set.contains(c))
            {
                REMOVED_GOT_CHECKPOINT.fetch_add(1, Ordering::Relaxed);
            }
        }
        // An admin's removal keeps barring after a twin of that admin key,
        // until a change of root.
        if let Some((t, changes)) = self.admin_twin
            && changes == self.changes
        {
            let h = self.members[t].key.hash;
            for j in group.iter().filter(|j| **j != t) {
                if self.members[*j].live.state.device_by_key(&h).is_some() {
                    return Err(format!(
                        "m{j} counts m{t} again after its admin's removal and a twin of that admin key"
                    ));
                }
            }
        }
        // A member the group's view does not know (its admission dropped by
        // a checkpoint, say) and that still counts itself in.
        for (i, m) in self.members.iter().enumerate() {
            let unknown = !state.halted()
                && !group.contains(&i)
                && !state.revoked.contains(&m.key.hash)
                && !self.is_gone(i)
                && self.admitted[i]
                && m.live.state.device_by_key(&m.key.hash).is_some();
            // Its admission was signed and its writer's own set never kept
            // it (the writer class, until the core's write_record).
            let never_kept = self.admission.get(&i).is_some_and(|r| self.not_kept.contains(r));
            if unknown && never_kept {
                return Err(format!("m{i}, whose admission the group never kept, never learned it is out"));
            } else if unknown && self.removed.contains(&m.key.hash) {
                // Removed, and a checkpoint later pruned the removal with
                // its admission (the rules allow it): it is unknown, never
                // told. Counted; whether it gets a notice is wave 5's.
                UNKNOWN_PRUNED.fetch_add(1, Ordering::Relaxed);
            } else if unknown
                && self.admission.get(&i).is_some_and(|r| !self.members[at].live.set.contains(r))
                && self.heads.is_empty()
            {
                // Kept when signed, never removed, and later dropped from
                // the root's own set by its rooms filling up; or by a
                // deviating root's checkpoint, the stated limit: a device
                // dropped without a removal is a stranger to the others,
                // who give it nothing (docs/threat-model.md).
                // A device out of the group need not learn it, as a
                // removed one: counted.
                NOT_LEARNED.fetch_add(1, Ordering::Relaxed);
            } else if unknown && !self.heads.is_empty() {
                // Kept by its writer, never removed, and a change of root
                // by the recovery key came after. Its list either left the
                // admission out (the recovery's choice, from the writer's
                // view) or named it and the view still lacks it.
                let named =
                    self.admission.get(&i).is_some_and(|r| self.change_lists.last().is_some_and(|l| l.contains(r)));
                if named {
                    return Err(format!("m{i}, named by the last change's list, is unknown to the group"));
                }
                // The recovery's choice, from the writer's view: counted
                // with the pruned removals, a notice question for wave 5.
                LEFT_OUT.fetch_add(1, Ordering::Relaxed);
            } else if unknown {
                // Admitted by an admin key the group's view has frozen:
                // its records stop counting, and the device with them.
                let by_frozen = self
                    .admission
                    .get(&i)
                    .and_then(|r| self.members[at].live.set.get(r))
                    .map(|r| r.body().signer)
                    .is_some_and(|signer| state.devices.iter().any(|d| d.frozen && d.admin.as_ref() == Some(&signer)));
                if by_frozen {
                    NOT_LEARNED.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
                // Admitted by an admin whose phone the group removed.
                let signer =
                    self.admission.get(&i).and_then(|r| self.members[at].live.set.get(r)).map(|r| r.body().signer);
                let by_removed = signer.is_some_and(|signer| {
                    self.members
                        .iter()
                        .any(|x| state.revoked.contains(&x.key.hash) && x.live.keys.iter().any(|n| k(n).hash == signer))
                });
                if by_removed {
                    NOT_LEARNED.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
                // Its admission is held and ignored by the group's view (a
                // freeze cut it, or its admin had no power for it): it is
                // out, and an out device need not learn it (docs/design.md).
                let ignored = self.admission.get(&i).is_some_and(|r| {
                    self.members[at].live.set.get(r).is_some() && state.ignored.iter().any(|x| x.record == *r)
                });
                if ignored {
                    NOT_LEARNED.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
                // Held by the reference but not counting: say why.
                let why = self
                    .admission
                    .get(&i)
                    .filter(|r| self.members[at].live.set.get(r).is_some())
                    .map(|r| match state.ignored.iter().find(|x| x.record == *r) {
                        Some(x) => format!(" (its admission is held and ignored: {:?})", x.why),
                        None => " (its admission is held, neither counting nor listed as ignored)".into(),
                    })
                    .unwrap_or_default();
                return Err(format!("m{i}, unknown to the group, never learned it is out{why}"));
            }
        }
        for i in 0..self.members.len() {
            self.after_save(i)?;
        }
        // The members out of the group are no part of its last copy.
        let group: Vec<usize> = group.into_iter().filter(|i| !out_list.contains(i)).collect();
        Ok((group, state))
    }

    /// A last copy from a member of the group, newer than any: after the
    /// network goes quiet every reader shows it.
    fn last_copy(&mut self, group: &[usize], state: &State) -> Check {
        let senders: Vec<usize> = group
            .iter()
            .copied()
            .filter(|i| state.device(&self.members[*i].id).is_some_and(|d| !d.frozen && d.rights & RIGHT_SEND != 0))
            .collect();
        let Some(i) = self.rng.pick(&senders) else { return Ok(()) };
        let newest = self.members.iter().map(|m| m.live.last.wall).max().unwrap_or(0).max(self.time as i64);
        // A root lost for good is still a device to the others: the copy
        // is sealed to it too while its keys statement lasts, and it never
        // shows it. Once that statement ages out, it is sealed to no more.
        let gone = self.gone.map(|(g, _, _)| g);
        let gone_id = gone.and_then(|g| state.device(&self.members[g].id)).map(|d| d.id);
        let expect: BTreeSet<DeviceId> = group
            .iter()
            .filter(|j| **j != i)
            .filter_map(|j| state.device(&self.members[*j].id))
            .filter(|d| !d.frozen && d.rights & RIGHT_READ != 0 && !state.nothing_to.contains(&d.id))
            .map(|d| d.id)
            .collect();
        let Some((id, readers)) = self.copy(i, Some(newest as u64 + 1)) else {
            if expect.is_empty() {
                return Ok(());
            }
            return Err(format!("m{i} could not seal its last copy"));
        };
        let mut readers: BTreeSet<DeviceId> = readers.into_iter().collect();
        if let Some(g) = gone_id {
            readers.remove(&g);
        }
        // With a deviating root, a member its checkpoint left out that the
        // sender never heard of: the stated limit that it never learns it
        // is out, seen from the sender (docs/threat-model.md).
        if self.deviated {
            for (j, m) in self.members.iter().enumerate() {
                if self.admitted[j]
                    && m.live.state.device_by_key(&m.key.hash).is_none()
                    && let Some(d) = state.device(&m.id)
                {
                    readers.remove(&d.id);
                }
            }
        }
        if readers != expect {
            return Err(format!("m{i} sealed its last copy to {} readers of {}", readers.len(), expect.len()));
        }
        self.quiet()?;
        let origin = self.members[i].id;
        for j in group.iter().filter(|j| expect.contains(&self.members[**j].id)) {
            if !self.shown.contains(&(*j, origin, id)) {
                return Err(format!("m{j} never showed m{i}'s last copy"));
            }
        }
        Ok(())
    }

    fn finish(&mut self) -> Check {
        self.quiet()?;
        self.no_twins()?;
        // A new root lost for good before its change spread: the person
        // makes another new root over the waiting change, on a device that
        // holds it (docs/protocol.md, a change over a waiting one).
        let waiting: Vec<usize> = self.in_group().into_iter().filter(|w| self.waits_on_gone(*w)).collect();
        if !waiting.is_empty() {
            self.writers = Some(waiting);
            self.change_root(false, false)?;
            self.writers = None;
            self.quiet()?;
            self.no_twins()?;
        }
        let (mut group, mut state) = self.settled()?;
        if group.is_empty() {
            return Ok(());
        }
        self.lost_root_holds(&group)?;
        let recovery_fork = state.fork.is_some_and(|(_, a, b)| {
            self.members.iter().any(|m| {
                [a, b]
                    .iter()
                    .any(|id| m.live.set.get(id).is_some_and(|r| matches!(r.body().kind, Kind::Recovery { .. })))
            })
        });
        if state.halted() && recovery_fork {
            // Two changes of root at one seq stop the group for good (rule
            // 33): every member that holds both heads is halted and seals
            // nothing, the recovery key cannot write past it, and the group
            // is made again.
            let (_, a, b) = state.fork.unwrap();
            for i in 0..self.members.len() {
                let m = &self.members[i].live;
                if m.set.contains(&a) && m.set.contains(&b) {
                    if !m.state.halted() {
                        return Err(format!("m{i} holds both changes of root at one seq and is not halted"));
                    }
                    if self.copy(i, None).is_some() {
                        return Err(format!("halted m{i} sealed a copy"));
                    }
                }
            }
            return match self.change_root(false, true) {
                Err(e) if e.starts_with("the recovery key could not end the halt") => Ok(()),
                Err(e) => Err(e),
                Ok(())
                    if self
                        .on_members()
                        .iter()
                        .all(|i| !self.admitted[*i] || !self.members[*i].live.state.halted()) =>
                {
                    Err(String::from("a change of root was written past two changes at one seq"))
                }
                Ok(()) => Ok(()),
            };
        }
        if root_forked(&state) {
            // Halted, records are still taken: every member holds the
            // same records and the same state.
            let first = &self.members[group[0]].live;
            for i in &group {
                let m = &self.members[*i].live;
                if !root_forked(&m.state) {
                    return Err(format!("m{i} is not halted with the group"));
                }
                if m.set.digest() != first.set.digest() || m.state != first.state {
                    return Err(format!("halted m{i} holds other records or another state than m{}", group[0]));
                }
            }
            // Nothing is sealed while halted; a change of root by the
            // recovery key ends it.
            for i in group.clone() {
                if self.copy(i, None).is_some() {
                    return Err(format!("halted m{i} sealed a copy"));
                }
            }
            self.change_root(false, true)?;
            self.quiet()?;
            self.no_twins()?;
            (group, state) = self.settled()?;
            if stopped(&state) {
                return Err(String::from("the group is still halted after a change of root"));
            }
        }
        for _ in 0..2 {
            self.last_copy(&group, &state)?;
        }
        Ok(())
    }
}

/// One seed's run: Ok, or what failed with the last events.
pub fn run_seed(seed: u64, steps: usize) -> Result<(), String> {
    run_case(seed, steps, Mode::of_seed(seed))
}

/// A seed's run in mode.
fn run_case(seed: u64, steps: usize, mode: Mode) -> Result<(), String> {
    let _rooms = rooms(&mode);
    let mut w = World::seeded(seed, mode);
    let r = w.run(steps).and_then(|()| w.finish());
    w.conclude(r, steps)
}

/// What a failure's text starts with when the simulator expects it: the
/// stated limit N-1 of a deviating root, its other stated limits
/// ([`LIMIT`]), and an admin key's twin after its removal, open in the core
/// (`World::conclude`).
pub const KNOWN: [&str; 3] = ["N-1: ", LIMIT, "admin twin (expected until the core's fix): "];

/// The start of a failure that is a stated limit of a deviating root other
/// than N-1 (docs/threat-model.md, "A faulty root"): a device its
/// checkpoint dropped without a removal never learns it is out, a
/// checkpoint that leaves nobody in leaves the others behind, and one that
/// leaves the root's own device out cuts the root off.
pub const LIMIT: &str = "deviating root limit: ";

/// What a run of a schedule ended with.
pub struct Outcome {
    /// What failed, with the last events; None when every check held.
    pub failure: Option<String>,
    /// The failure is one the simulator expects (`KNOWN`).
    pub known: bool,
    /// The kinds of group state the run reached (`World::facts`), as
    /// numbers below `FACTS`: a guided search keeps an input that reaches
    /// a new one even when it runs no new code.
    pub facts: BTreeSet<u32>,
}

/// The numbers `Outcome::facts` stays below.
pub const FACTS: u32 = 4096;

/// Runs the schedule data (`Rng`, `Plan`): `MIN_STEPS`, or the steps its
/// bytes hold up to `MAX_STEPS`, then the checks once the group is quiet.
pub fn run_bytes(data: &[u8]) -> Outcome {
    let plan = Plan::of(data);
    let steps = (data.len().saturating_sub(HEAD) / STEP).clamp(MIN_STEPS, MAX_STEPS);
    let _rooms = rooms(&plan.mode);
    // A schedule signs K2 with the stand-in (records::pq::stand_in): the
    // simulation is about the group's rules, and SLH-DSA took most of a
    // run. Seeds keep the real signer, so a seed replays as it always did.
    let _pq = crate::records::pq::stand_in::on();
    let before = COUNTERS.map(|c| c.load(Ordering::Relaxed));
    let mut w = World::of_bytes(data);
    let r = w.run(steps).and_then(|()| w.finish());
    let r = w.conclude(r, steps);
    let mut facts = w.facts();
    for (n, (c, b)) in COUNTERS.iter().zip(before).enumerate() {
        let d = c.load(Ordering::Relaxed).saturating_sub(b);
        facts.insert(fact(64 + n as u32, d));
    }
    let known = r.as_ref().err().is_some_and(|e| KNOWN.iter().any(|k| e.starts_with(k)));
    Outcome { failure: r.err(), known, facts }
}

/// The fuzz target's run (core/fuzz, target sim): panics on a failure the
/// simulator does not expect, with the failure and how to replay it.
pub fn fuzz(data: &[u8]) -> BTreeSet<u32> {
    let out = run_bytes(data);
    if let Some(e) = &out.failure
        && !out.known
    {
        panic!("sim schedule failed: {e}\nreplay: SIM_BYTES=<the input> cargo test -p cbb-core --lib sim::");
    }
    out.facts
}

/// The fact what, at value v bucketed by powers of two (0, 1, 2, 3-4,
/// 5-8, ... up to 15 buckets), as one number below `FACTS`.
fn fact(what: u32, v: usize) -> u32 {
    let bucket = (usize::BITS - v.leading_zeros()).min(15);
    (what * 16 + bucket) % FACTS
}

impl World {
    /// The kinds of group state the run reached: each member's view
    /// (roots, devices by state, admins, checkpoints, changes, conflicts,
    /// a stop) and the world's own (forks, twins, members away, root lost),
    /// each bucketed (`fact`).
    fn facts(&self) -> BTreeSet<u32> {
        let mut f = BTreeSet::new();
        let world = [
            self.members.len(),
            self.admitted.iter().filter(|a| **a).count(),
            self.removed.len(),
            self.freezes.len(),
            self.forks.len(),
            self.heads.len(),
            self.lost.len(),
            self.twins,
            self.changes,
            self.admins,
            self.days_off as usize,
            self.copies_made,
            self.came_back,
            usize::from(self.aside_seen),
            usize::from(self.gone.is_some()),
            usize::from(self.deviated),
            self.flood.as_ref().map_or(0, |(_, _, s)| usize::from(*s)),
            self.not_kept.len(),
            usize::from(self.admin_twin.is_some()),
            self.shown.len(),
            self.admin_freezes.len(),
            self.admin_thaws,
        ];
        for (n, v) in world.into_iter().enumerate() {
            f.insert(fact(n as u32, v));
        }
        for m in &self.members {
            let st = &m.live.state;
            let view = [
                st.roots.len(),
                st.devices.len(),
                st.devices.iter().filter(|d| d.frozen).count(),
                st.devices.iter().filter(|d| d.frozen && d.admin.is_some()).count(),
                st.devices.iter().filter(|d| d.admin.is_some()).count(),
                st.devices.iter().filter(|d| !d.by_root).count(),
                st.revoked.len(),
                st.changes.len(),
                st.conflicts.len(),
                st.ignored.len(),
                st.checkpoints.len(),
                st.newer.len(),
                st.counting.len(),
                usize::from(stopped(st)),
                usize::from(root_forked(st)),
                usize::from(st.list_missing.is_some()),
                usize::from(st.device(&m.id).is_none()),
                m.live.waiting.len(),
                m.live.copies.len(),
                self.aside(self.members.iter().position(|x| x.id == m.id).unwrap_or(0)).len(),
            ];
            for (n, v) in view.into_iter().enumerate() {
                f.insert(fact(22 + n as u32, v));
            }
        }
        f
    }

    /// The end of a run: a failure named for what the simulator knows of
    /// it, the run's counters, and the last events.
    fn conclude(&mut self, r: Check, steps: usize) -> Result<(), String> {
        let w = self;
        // A split after a deviating checkpoint is the stated limit N-1 when
        // the waiting checkpoints keep more than one ROOM aside.
        let r = r.map_err(|e| {
            if w.admin_twin.is_some() {
                return format!("admin twin (expected until the core's fix): {e}");
            }
            if !w.deviated || e.starts_with(LIMIT) {
                return e;
            }
            let n1 = (0..w.members.len()).any(|i| w.past_one_room(i)) || w.keeps_past_room();
            if n1 { format!("N-1: {e}") } else { format!("finding with a deviating root: {e}") }
        });
        SMALL_RUNS.fetch_add(usize::from(w.small), Ordering::Relaxed);
        CAME_BACK.fetch_add(w.came_back, Ordering::Relaxed);
        ASIDE_SEEN.fetch_add(usize::from(w.aside_seen), Ordering::Relaxed);
        r.map_err(|e| format!("{e}\n  at step {} of {steps}; last events:\n{}", w.step, w.log.join("\n")))
    }
}

#[cfg(test)]
/// The fewest steps of seed's run that still fail, by halving and then
/// stepping down: a run is the prefix of a longer one.
fn shrink(seed: u64, steps: usize) -> usize {
    let mut best = steps;
    let mut n = steps / 2;
    while n > 0 && run_seed(seed, n).is_err() {
        best = n;
        n /= 2;
    }
    let mut lo = n;
    let mut hi = best;
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if run_seed(seed, mid).is_err() { hi = mid } else { lo = mid }
    }
    hi
}

static FORKS_TWICE: AtomicUsize = AtomicUsize::new(0);
static FORKS_SPLIT: AtomicUsize = AtomicUsize::new(0);
/// Settled runs whose sets keep records aside for a later checkpoint.
static ASIDE_RUNS: AtomicUsize = AtomicUsize::new(0);
static SMALL_RUNS: AtomicUsize = AtomicUsize::new(0);
static CAME_BACK: AtomicUsize = AtomicUsize::new(0);
static ASIDE_SEEN: AtomicUsize = AtomicUsize::new(0);
static EVIDENCE_LOST: AtomicUsize = AtomicUsize::new(0);
static ROOT_POWER: AtomicUsize = AtomicUsize::new(0);
static CUT_SHAPE: AtomicUsize = AtomicUsize::new(0);
/// Saves cut between a member's two files.
static TORN: AtomicUsize = AtomicUsize::new(0);
/// Clocks moved to the edge of the allowance.
static EDGE_SKEWS: AtomicUsize = AtomicUsize::new(0);
static NOT_KEPT: AtomicUsize = AtomicUsize::new(0);
static CP_REFUSED: AtomicUsize = AtomicUsize::new(0);
/// Settled checks without a root's view to compare with (the sets ranked).
static RANKED: AtomicUsize = AtomicUsize::new(0);
/// Removed members a checkpoint later made unknown, still counting
/// themselves in.
static UNKNOWN_PRUNED: AtomicUsize = AtomicUsize::new(0);
/// Ordinary records the core's writer refused (nothing written).
static REFUSED: AtomicUsize = AtomicUsize::new(0);
/// Members a change of root's list left out that still count themselves in.
static LEFT_OUT: AtomicUsize = AtomicUsize::new(0);
/// Removed devices and devices out of the group that still count
/// themselves in: allowed, as nobody answers them.
static NOT_LEARNED: AtomicUsize = AtomicUsize::new(0);
/// Changes of root that end a halt and leave devices out to fit the new
/// root's room.
static LEFT_TO_FIT: AtomicUsize = AtomicUsize::new(0);
/// Restarts under a deviating root whose rebuilt set holds other records
/// than the live one, in the same state.
static RESTART_DEVIATES: AtomicUsize = AtomicUsize::new(0);
/// Removed devices that hold the root's counting checkpoint.
static REMOVED_GOT_CHECKPOINT: AtomicUsize = AtomicUsize::new(0);
/// The core writer's refusals by reason.
static REFUSED_CEILING: AtomicUsize = AtomicUsize::new(0);
static REFUSED_NO_ROOM: AtomicUsize = AtomicUsize::new(0);
static REFUSED_GROUP_FULL: AtomicUsize = AtomicUsize::new(0);
static REFUSED_STOPPED: AtomicUsize = AtomicUsize::new(0);
static REFUSED_TWO_HISTORIES: AtomicUsize = AtomicUsize::new(0);
static REFUSED_OTHER: AtomicUsize = AtomicUsize::new(0);
/// Runs where both heads of a recovery fork lived and nobody halted.
static RECOVERY_FORK_LIVE: AtomicUsize = AtomicUsize::new(0);
/// Ordinary records refused at the first try with "checkpoint first".
static REFUSED_FIRST: AtomicUsize = AtomicUsize::new(0);
/// Runs with a twin of an admin key after its removal (SIM_ADMIN_TWIN).
static ADMIN_TWINS: AtomicUsize = AtomicUsize::new(0);

/// Changes of root refused because the live devices' admissions alone
/// pass what a change carries.
static CHANGE_TOO_BIG: AtomicUsize = AtomicUsize::new(0);
/// The most units a real-size run's group started with (SIM_REAL).
static REAL_UNITS: AtomicUsize = AtomicUsize::new(0);
/// The same, where the devices fit alone and the roots' removals with them
/// do not.
static CHANGE_TOO_BIG_REMOVALS: AtomicUsize = AtomicUsize::new(0);

/// The counter of a refusal of the core's writer, by its message.
fn refused_why(e: &str) -> &'static AtomicUsize {
    if e.contains("would pass its room") {
        &REFUSED_CEILING
    } else if e.contains("has no room in the group") {
        &REFUSED_NO_ROOM
    } else if e.contains("have no room for the record") {
        &REFUSED_GROUP_FULL
    } else if e.contains("group is stopped") {
        &REFUSED_STOPPED
    } else if e.contains("two histories") {
        &REFUSED_TWO_HISTORIES
    } else {
        &REFUSED_OTHER
    }
}

const COUNTERS: [&AtomicUsize; 33] = [
    &REAL_UNITS,
    &CHANGE_TOO_BIG_REMOVALS,
    &CHANGE_TOO_BIG,
    &RECOVERY_FORK_LIVE,
    &REFUSED_FIRST,
    &ADMIN_TWINS,
    &REFUSED_CEILING,
    &REFUSED_NO_ROOM,
    &REFUSED_GROUP_FULL,
    &REFUSED_STOPPED,
    &REFUSED_TWO_HISTORIES,
    &REFUSED_OTHER,
    &LEFT_OUT,
    &REFUSED,
    &UNKNOWN_PRUNED,
    &RANKED,
    &NOT_KEPT,
    &CP_REFUSED,
    &FORKS_TWICE,
    &FORKS_SPLIT,
    &ASIDE_RUNS,
    &SMALL_RUNS,
    &CAME_BACK,
    &ASIDE_SEEN,
    &EVIDENCE_LOST,
    &ROOT_POWER,
    &CUT_SHAPE,
    &TORN,
    &EDGE_SKEWS,
    &NOT_LEARNED,
    &LEFT_TO_FIT,
    &RESTART_DEVIATES,
    &REMOVED_GOT_CHECKPOINT,
];

/// The names of `COUNTERS`, in their order, for the coverage table.
pub const COUNTER_NAMES: [&str; 33] = [
    "real_units",
    "change_too_big_removals",
    "change_too_big",
    "recovery_fork_live",
    "refused_first",
    "admin_twins",
    "refused_ceiling",
    "refused_no_room",
    "refused_group_full",
    "refused_stopped",
    "refused_two_histories",
    "refused_other",
    "left_out",
    "refused",
    "unknown_pruned",
    "ranked",
    "not_kept",
    "cp_refused",
    "forks_twice",
    "forks_split",
    "aside_runs",
    "small_runs",
    "came_back",
    "aside_seen",
    "evidence_lost",
    "root_power",
    "cut_shape",
    "torn_saves",
    "edge_skews",
    "not_learned",
    "left_to_fit",
    "restart_deviates",
    "removed_got_checkpoint",
];

/// Root twins (two writers with one key) are made unless SIM_TWINS=0.
/// Every SIM_SMALL-th seed (4 by default, 0 for none) runs with small
/// rooms, SIM_ROOMS="room,root,admin" (56,12,2 by default: table A's
/// 7168 : 1536 : 256, with the reserve for cut roots a root's ceiling, room
/// for every member's admission; 14,8,5 are the records model's traces),
/// and with a member away over checkpoints.
fn small_seed(seed: u64) -> bool {
    let k = env("SIM_SMALL").unwrap_or(4);
    k != 0 && seed % k == k - 1
}

fn small_rooms() -> (u64, u64, u64) {
    let v: Vec<u64> = std::env::var("SIM_ROOMS")
        .ok()
        .map(|s| s.split([',', '.', '/']).filter_map(|x| x.trim().parse().ok()).collect())
        .unwrap_or_default();
    match v[..] {
        [a, b, c] => (a, b, c),
        _ => (56, 12, 2),
    }
}

/// The small rooms of mode on this thread while the guard lives.
fn rooms(mode: &Mode) -> Option<crate::records::keep::small::Small> {
    mode.small.map(|(room, root, admin)| crate::records::keep::small::Small::new(room, root, admin))
}

fn env(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

/// The seeds that once found a failure, each with the steps and the mode it
/// failed in (`kept_mode`), run on every pull request beside the kept
/// schedules (`KEPT_DIR`): docs/testing.md, "The simulation".
#[cfg(test)]
const KEPT_SEEDS: &[(u64, usize, &str)] = &[
    (4, 300, ""),
    (8, 300, ""),
    (47, 300, ""),
    (61, 300, ""),
    (89, 40, ""),
    (153, 300, "small:14,8,5"),
    (162, 300, ""),
    (168, 300, ""),
    (216, 300, ""),
    (238, 300, ""),
    (242, 300, ""),
    (257, 300, ""),
    (307, 300, ""),
    (329, 300, ""),
    (368, 300, ""),
    (623, 300, ""),
    (695, 300, ""),
    (766, 300, ""),
    (777, 300, ""),
    (843, 300, ""),
    (1321, 401, "whole"),
    (1326, 500, "whole"),
    (1460, 300, ""),
    (5262, 300, ""),
    (44004, 300, ""),
    (64969, 300, ""),
];

/// The kept schedules: the inputs of the guided search that reached new
/// code or new group state, minimised (docs/testing.md).
#[cfg(test)]
const KEPT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/kept/sim");

/// A kept seed's mode: the defaults of a seed with no switches set, and
/// the flags "small:ROOM,ROOT,ADMIN" (small rooms whatever the seed),
/// "cap", "root-lost", "deviates", "admin-twin", "no-twins", "whole".
#[cfg(test)]
fn kept_mode(seed: u64, flags: &str) -> Mode {
    let mut m = Mode {
        small: (seed % 4 == 3).then_some((56, 12, 2)),
        cap: false,
        root_lost: false,
        deviates: false,
        admin_twin: false,
        twins: true,
        whole: false,
        real: false,
    };
    for f in flags.split_whitespace() {
        match f.split_once(':') {
            Some(("small", r)) => {
                let v: Vec<u64> = r.split(',').map(|x| x.parse().unwrap()).collect();
                m.small = Some((v[0], v[1], v[2]));
            }
            _ => match f {
                "cap" => m.cap = true,
                "root-lost" => m.root_lost = true,
                "deviates" => m.deviates = true,
                "admin-twin" => m.admin_twin = true,
                "no-twins" => m.twins = false,
                "whole" => m.whole = true,
                _ => panic!("unknown flag {f} of a kept seed"),
            },
        }
    }
    m
}

/// The schedules under path: the file, or every file of the folder.
#[cfg(test)]
fn schedules(path: &str) -> Vec<(String, Vec<u8>)> {
    let p = std::path::Path::new(path);
    if !p.exists() {
        return Vec::new();
    }
    let mut files: Vec<std::path::PathBuf> = if p.is_dir() {
        std::fs::read_dir(p).unwrap().map(|e| e.unwrap().path()).filter(|f| f.is_file()).collect()
    } else {
        alloc::vec![p.to_path_buf()]
    };
    files.sort();
    files
        .into_iter()
        .filter(|f| !f.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
        .map(|f| (f.display().to_string(), std::fs::read(&f).unwrap()))
        .collect()
}

/// The most bytes the kept schedules take together, and the most files.
#[cfg(test)]
const KEPT_BYTES: usize = 512 * 1024;
#[cfg(test)]
const KEPT_FILES: usize = 500;

#[test]
fn kept_schedules_stay_small() {
    let kept = schedules(KEPT_DIR);
    let bytes: usize = kept.iter().map(|(_, d)| d.len()).sum();
    assert!(kept.len() <= KEPT_FILES, "{} kept schedules, more than {KEPT_FILES}", kept.len());
    assert!(bytes <= KEPT_BYTES, "the kept schedules take {bytes} bytes, more than {KEPT_BYTES}");
}

/// Every kept seed and kept schedule (in parallel, one thread each per
/// core), or with `SIM_BYTES` the schedules of that file or folder.
#[cfg(test)]
fn kept_failures(bytes: Option<&str>) -> Vec<String> {
    let mut jobs: Vec<alloc::boxed::Box<dyn FnOnce() -> Option<String> + Send>> = Vec::new();
    if bytes.is_none() {
        for (seed, steps, flags) in KEPT_SEEDS {
            let (seed, steps, flags) = (*seed, *steps, *flags);
            jobs.push(alloc::boxed::Box::new(move || {
                run_case(seed, steps, kept_mode(seed, flags))
                    .err()
                    .map(|e| format!("kept seed {seed} ({steps} steps, \"{flags}\") failed: {e}"))
            }));
        }
    }
    // cargo runs the test in core/: a path from the repository's top works
    // as well as one from core/ or an absolute one.
    let bytes = bytes.map(|b| {
        let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(b);
        if std::path::Path::new(b).exists() || !top.exists() {
            std::string::String::from(b)
        } else {
            top.to_string_lossy().into_owned()
        }
    });
    if let Some(b) = &bytes {
        assert!(std::path::Path::new(b).exists(), "SIM_BYTES names {b}, which is not there");
    }
    for (name, data) in schedules(bytes.as_deref().unwrap_or(KEPT_DIR)) {
        jobs.push(alloc::boxed::Box::new(move || {
            let out = run_bytes(&data);
            out.failure.filter(|_| !out.known).map(|e| format!("schedule {name} failed: {e}"))
        }));
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let jobs = std::sync::Mutex::new(jobs);
    let failed = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some(job) = jobs.lock().unwrap().pop() else { break };
                    if let Some(e) = job() {
                        failed.lock().unwrap().push(e);
                    }
                }
            });
        }
    });
    let mut failed = failed.into_inner().unwrap();
    failed.sort();
    failed
}

#[test]
fn groups_under_faults_agree() {
    let steps = env("SIM_STEPS").unwrap_or(300) as usize;
    let given = ["SIM_SEED", "SIM_SEEDS", "SIM_FIRST"].iter().any(|v| std::env::var(v).is_ok());
    let bytes = std::env::var("SIM_BYTES").ok();
    if !given {
        // The kept seeds and schedules, or the schedules SIM_BYTES names.
        let failed = kept_failures(bytes.as_deref());
        print_counters(KEPT_SEEDS.len());
        assert!(failed.is_empty(), "{}", failed.join("\n\n"));
        return;
    }
    let seeds: Vec<u64> = match env("SIM_SEED") {
        Some(s) => alloc::vec![s],
        None => {
            let first = env("SIM_FIRST").unwrap_or(0);
            (first..first + env("SIM_SEEDS").unwrap_or(16)).collect()
        }
    };
    // SIM_ALL=1 runs every seed and lists each failure, for a nightly run.
    let all = env("SIM_ALL") == Some(1);
    let mut failed = Vec::new();
    let n = seeds.len();
    for seed in seeds {
        if let Err(e) = run_seed(seed, steps) {
            let counted = COUNTERS.map(|c| c.load(Ordering::Relaxed));
            let small = shrink(seed, steps);
            let e = run_seed(seed, small).err().unwrap_or(e);
            for (c, v) in COUNTERS.into_iter().zip(counted) {
                c.store(v, Ordering::Relaxed);
            }
            failed.push(format!(
                "sim seed {seed} failed: {e}\nreplay: SIM_SEED={seed} SIM_STEPS={small} cargo test -p cbb-core --lib sim::"
            ));
            if !all {
                break;
            }
        }
    }
    print_counters(n);
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// Prints the rare events' counters after n runs.
#[cfg(test)]
fn print_counters(n: usize) {
    std::eprintln!(
        "sim: {n} seeds; recovery forks: {} by the key used twice, {} by a split network; {} settled with records aside; {} with small rooms, {} members back after the checkpoints they were away for, {} runs kept a record aside on the way; {} runs where a root's twin lived only on removed devices; {} runs where a deviating root's checkpoint left nobody in; {} runs where an admin signed past its own room and later again beside a fresh member; {} records their writer's own set did not keep; {} checkpoints the core's writer refused; {} settled checks without a root's view; {} removed members a checkpoint made unknown that still count themselves in; {} ordinary records the core's writer refused; {} members a change of root's list left out that still count themselves in; {} members out of the group that never learned it",
        FORKS_TWICE.load(Ordering::Relaxed),
        FORKS_SPLIT.load(Ordering::Relaxed),
        ASIDE_RUNS.load(Ordering::Relaxed),
        SMALL_RUNS.load(Ordering::Relaxed),
        CAME_BACK.load(Ordering::Relaxed),
        ASIDE_SEEN.load(Ordering::Relaxed),
        EVIDENCE_LOST.load(Ordering::Relaxed),
        ROOT_POWER.load(Ordering::Relaxed),
        CUT_SHAPE.load(Ordering::Relaxed),
        NOT_KEPT.load(Ordering::Relaxed),
        CP_REFUSED.load(Ordering::Relaxed),
        RANKED.load(Ordering::Relaxed),
        UNKNOWN_PRUNED.load(Ordering::Relaxed),
        REFUSED.load(Ordering::Relaxed),
        LEFT_OUT.load(Ordering::Relaxed),
        NOT_LEARNED.load(Ordering::Relaxed)
    );
    std::eprintln!(
        "sim refusals: {} first tries past the key's ceiling (then checkpoint and retry); standing: {} past the key's ceiling, {} a key without a room, {} the group's records full, {} a stopped group, {} a key with two histories, {} other; {} runs with an admin key's twin after its removal; {} changes of root refused because the live devices pass the reserve, {} because the roots' removals with them do; real-size groups started at up to {} units",
        REFUSED_FIRST.load(Ordering::Relaxed),
        REFUSED_CEILING.load(Ordering::Relaxed),
        REFUSED_NO_ROOM.load(Ordering::Relaxed),
        REFUSED_GROUP_FULL.load(Ordering::Relaxed),
        REFUSED_STOPPED.load(Ordering::Relaxed),
        REFUSED_TWO_HISTORIES.load(Ordering::Relaxed),
        REFUSED_OTHER.load(Ordering::Relaxed),
        ADMIN_TWINS.load(Ordering::Relaxed),
        CHANGE_TOO_BIG.load(Ordering::Relaxed),
        CHANGE_TOO_BIG_REMOVALS.load(Ordering::Relaxed),
        REAL_UNITS.load(Ordering::Relaxed)
    );
    std::eprintln!(
        "sim counters: {}",
        COUNTER_NAMES
            .iter()
            .zip(COUNTERS)
            .map(|(name, c)| format!("{name}={}", c.load(Ordering::Relaxed)))
            .collect::<Vec<_>>()
            .join(" ")
    );
}

#[test]
fn a_seed_replays_exactly() {
    let trace = |seed| {
        let mut w = World::new(seed);
        w.run(120).unwrap();
        let digests: Vec<[u8; 32]> = w.members.iter().map(|m| m.live.set.digest()).collect();
        (w.log.clone(), digests, w.shown.clone())
    };
    assert_eq!(trace(7), trace(7));
}

#[test]
fn a_schedule_replays_exactly() {
    // Any bytes make a schedule; the same bytes, the same run.
    let data: Vec<u8> = (0..HEAD + 120 * STEP).map(|i| (i * 131 % 251) as u8 | 0x80).collect();
    let trace = |data: &[u8], steps: usize| {
        let plan = Plan::of(data);
        let _rooms = rooms(&plan.mode);
        let mut w = World::of_bytes(data);
        w.run(steps).unwrap();
        let digests: Vec<[u8; 32]> = w.members.iter().map(|m| m.live.set.digest()).collect();
        (w.log.clone(), digests, w.shown.clone())
    };
    let first = trace(&data, 120);
    assert_eq!(first, trace(&data, 120));
    assert!(first.0.len() > 20, "the schedule did little: {:?}", first.0);
    // A byte of step 60 changed: the 59 steps before it run as they did.
    let mut other = data.clone();
    other[HEAD + 59 * STEP + 3] ^= 0x55;
    assert_eq!(trace(&data, 59), trace(&other, 59));
}

#[test]
fn records_before_their_list_end_as_after() {
    // A member that gets a new root's records before the change's list
    // ends where the writer is after those two messages: no second round
    // of sync. A list that comes before its recovery record cannot be
    // known for that record's yet; the member asks for it
    // (`list_missing`) and ends there once it comes again.
    let mut w = (0u64..).map(World::new).find(|w| w.admitted.iter().filter(|a| **a).count() >= 3).unwrap();
    w.quiet().unwrap();
    w.change_root(false, false).unwrap();
    let writer = w.members.iter().position(|m| m.live.state.chain().len() == 1).unwrap();
    let mut others = w.in_group().into_iter().filter(|i| *i != writer && w.admitted[*i]);
    let (a, b) = (others.next().unwrap(), others.next().unwrap());
    let full = w.offer(writer, a);
    let records = Offer { records: full.records.clone(), ..Offer::default() };
    let lists = Offer { lists: full.lists.clone(), ..Offer::default() };
    assert!(!lists.lists.is_empty());
    let take = |w: &mut World, i: usize, o: &Offer| {
        exchange::take(&mut w.members[i].live.set, o);
        w.refresh(i);
    };
    take(&mut w, a, &records);
    take(&mut w, a, &lists);
    take(&mut w, b, &lists);
    take(&mut w, b, &records);
    assert!(w.members[b].live.state.list_missing.is_some(), "m{b} does not ask for the list");
    take(&mut w, b, &full);
    let want = &w.members[writer].live;
    for i in [a, b] {
        assert_eq!(w.members[i].live.set.digest(), want.set.digest(), "m{i}");
        assert_eq!(w.members[i].live.state, want.state, "m{i}");
    }
}
