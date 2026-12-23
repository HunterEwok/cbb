// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A secret sealed in the TPM (docs/tpm.md): the commands, the templates of
//! the objects, and which key is the parent. Whoever sits on the wires may
//! change every answer: what one outside a session says is believed only as
//! far as the Name of the root key goes.

use std::fmt;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use cbb_core::bytes::b64;
use p256::PublicKey;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::Log;
use super::codes::{self, Command, Refusal};
use super::session::{self, NONCE, Session, WeakKey, hash};
use super::wire::{Reader, Writer};

/// The way to a chip: sends one command and gives the whole answer.
pub trait Way: Send {
    fn send(&mut self, command: &[u8]) -> io::Result<Vec<u8>>;
}

#[derive(Debug)]
pub enum Error {
    /// The way to the chip failed.
    Way(Command, io::Error),
    /// The chip refused the command.
    Refused(Command, Refusal),
    /// The HMAC of the answer is wrong.
    Forged(Command),
    /// The answer, or what it brought, is not what it has to be.
    Malformed(Command, &'static str),
    /// The Name of the root key is not the one that was kept.
    Another {
        found: Vec<u8>,
        kept: Vec<u8>,
    },
    /// The session made a key that is forbidden.
    WeakKey(Command),
    Random(String),
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Way(c, e) => write!(f, "{c}: {e} ({:?})", e.kind()),
            Error::Refused(c, rc) => write!(f, "the TPM refused {c}: {rc}"),
            Error::Forged(c) => write!(f, "{c}: the answer was changed on its way"),
            Error::Malformed(c, what) => write!(f, "{c}: the answer has no right form: {what}"),
            Error::Another { found, kept } => {
                write!(f, "another TPM: the Name of its storage root key is {}, not {}", hex(found), hex(kept))
            }
            Error::WeakKey(c) => write!(f, "{c}: the session made a weak key"),
            Error::Random(e) => write!(f, "no random bytes: {e}"),
        }
    }
}

type Result<T> = std::result::Result<T, Error>;

const NO_SESSIONS: u16 = 0x8001;
const SESSIONS: u16 = 0x8002;
const OWNER: u32 = 0x4000_0001;
const NOBODY: u32 = 0x4000_0007;
const PASSWORD: u32 = 0x4000_0009;
/// Where a system keeps its storage root key (TCG's Provisioning Guidance,
/// 7.8).
const SYSTEM_ROOT: u32 = 0x8100_0001;
const ECC: u16 = 0x23;
const KEYEDHASH: u16 = 0x08;
const SHA256: u16 = 0x0B;
const AES: u16 = 0x06;
const CFB: u16 = 0x43;
const NULL: u16 = 0x10;
const P256: u16 = 0x03;
const HMAC_SESSION: u8 = 0;
// The attributes of an object (TPMA_OBJECT).
const FIXED_TPM: u32 = 1 << 1;
/// fixedTPM, fixedParent, userWithAuth, noDA.
const OBJECT: u32 = FIXED_TPM | 1 << 4 | 1 << 6 | 1 << 10;
const SENSITIVE_DATA_ORIGIN: u32 = 1 << 5;
const RESTRICTED: u32 = 1 << 16;
const DECRYPT: u32 = 1 << 17;
// The attributes of a session (TPMA_SESSION).
const CONTINUE: u8 = 0x01;
/// The chip decrypts the command's first parameter.
const HIDDEN: u8 = 0x20;
/// The chip encrypts the answer's first parameter.
const HIDES: u8 = 0x40;

/// How long to wait before a command that the chip is too busy for goes
/// again; twice as long each time.
const PAUSE: Duration = Duration::from_millis(20);
/// The length of an object's password.
const PASSWORD_LEN: usize = 32;

/// The public area of a storage key without its unique part: P-256, with
/// AES-128-CFB for its children.
pub fn storage_key() -> Writer {
    let attributes = OBJECT | SENSITIVE_DATA_ORIGIN | RESTRICTED | DECRYPT;
    let t = Writer::default().u16(ECC).u16(SHA256).u32(attributes).sized(&[]);
    t.u16(AES).u16(128).u16(CFB).u16(NULL).u16(P256).u16(NULL)
}

/// The public area of a sealed secret without its unique part.
fn sealed_data() -> Writer {
    Writer::default().u16(KEYEDHASH).u16(SHA256).u32(OBJECT).sized(&[]).u16(NULL)
}

/// The Name of an object (P1 table 9): computed here, never read.
fn name(public: &[u8]) -> Vec<u8> {
    [&SHA256.to_be_bytes()[..], &hash(&[public])].concat()
}

/// The public key of a storage key that is made by its template.
fn point(cc: Command, public: &[u8]) -> Result<PublicKey> {
    let bad = |what| Error::Malformed(cc, what);
    let unique = public.strip_prefix(&storage_key().done()[..]).ok_or(bad("a storage key of another template"))?;
    let mut r = Reader(unique);
    let mut sec1 = [4; 65];
    for to in sec1[1..].chunks_mut(32) {
        // A coordinate may come without its leading zeros.
        let from = r.sized().filter(|b| b.len() <= 32).ok_or(bad("a coordinate"))?;
        let (zeros, rest) = to.split_at_mut(32 - from.len());
        zeros.fill(0);
        rest.copy_from_slice(from);
    }
    r.end().ok_or(bad("bytes after a point"))?;
    PublicKey::from_sec1_bytes(&sec1).map_err(|_| bad("a point that is not on the curve"))
}

/// An object as it is kept: its public part, and its private part, which its
/// parent encrypted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blob {
    #[serde(with = "b64")]
    pub public: Vec<u8>,
    #[serde(with = "b64")]
    pub private: Vec<u8>,
}

/// A sealed secret, as `key.json` keeps it.
#[derive(Serialize, Deserialize)]
pub struct Kept {
    /// The Name of the storage root key: it tells this chip from another.
    #[serde(with = "b64")]
    pub root: Vec<u8>,
    /// CBB's storage key under the root key that the system keeps; none
    /// where the root key is the parent itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<Blob>,
    /// The password of the sealed object.
    #[serde(with = "b64")]
    pub password: Vec<u8>,
    #[serde(flatten)]
    pub sealed: Blob,
}

/// What a chip works under: until when it may be asked again, the command it
/// has now, for whoever waits, and the log.
#[derive(Clone)]
pub struct Watch {
    pub until: Instant,
    pub now: Arc<AtomicU32>,
    /// Takes a line for each command, in debug mode.
    pub log: Option<Log>,
}

#[derive(Clone)]
struct Object {
    handle: u32,
    public: Vec<u8>,
}

enum Auth<'a> {
    None,
    /// An empty password.
    Empty,
    /// The session, and which way it encrypts.
    Session(&'a mut Session, u8),
}

/// An open chip. What it loaded into the chip goes with it.
pub struct Chip {
    way: Box<dyn Way>,
    watch: Watch,
    /// The objects and the session that the chip holds for this program.
    held: Vec<u32>,
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(|e| Error::Random(e.to_string()))?;
    Ok(b)
}

impl Chip {
    pub fn new(way: Box<dyn Way>, watch: Watch) -> Chip {
        Chip { way, watch, held: Vec::new() }
    }

    /// Sends a command until the chip has the time for it, and gives the
    /// answer to it with the response code zero.
    fn send(&mut self, cc: Command, frame: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
        self.watch.now.store(cc as u32, Ordering::Relaxed);
        let mut pause = PAUSE;
        loop {
            let began = Instant::now();
            let answer = Zeroizing::new(self.way.send(frame).map_err(|e| Error::Way(cc, e))?);
            let mut r = Reader(&answer);
            let (Some(_tag), Some(len), Some(rc)) = (r.u16(), r.u32(), r.u32()) else {
                return Err(Error::Malformed(cc, "a header that is cut short"));
            };
            if len as usize != answer.len() {
                return Err(Error::Malformed(cc, "another length than it says"));
            }
            let rc = Refusal(rc);
            if let Some(log) = &self.watch.log {
                let says = if rc.0 == 0 { "done".into() } else { rc.to_string() };
                log(&cbb_core::said!("cbb: the TPM: {cc}: {says}, {} ms", began.elapsed().as_millis()));
            }
            if rc.0 == 0 {
                return Ok(answer);
            }
            if !rc.is_busy() || Instant::now() + pause >= self.watch.until {
                return Err(Error::Refused(cc, rc));
            }
            std::thread::sleep(pause);
            pause *= 2;
        }
    }

    /// Runs a command: the handle that its answer gives, and the answer's
    /// parameters.
    fn run(
        &mut self,
        cc: Command,
        handles: &[(u32, &[u8])],
        auth: Auth<'_>,
        mut params: Zeroizing<Vec<u8>>,
    ) -> Result<(u32, Zeroizing<Vec<u8>>)> {
        let bad = |what| Error::Malformed(cc, what);
        let code = (cc as u32).to_be_bytes();
        let mut guard = None;
        let (tag, entry) = match auth {
            Auth::None => (NO_SESSIONS, None),
            Auth::Empty => (SESSIONS, Some(Writer::default().u32(PASSWORD).sized(&[]).u8(CONTINUE).sized(&[]))),
            Auth::Session(s, way) => {
                let nonce = random::<NONCE>()?;
                s.next(nonce);
                if way == HIDDEN {
                    let size = Reader(&params).sized().map_or(0, <[u8]>::len);
                    s.hide(&mut params[2..2 + size]).map_err(|WeakKey| Error::WeakKey(cc))?;
                }
                let sent = CONTINUE | way;
                let mut parts = vec![&code[..]];
                parts.extend(handles.iter().map(|h| h.1));
                parts.push(&params);
                let hmac = s.sign(&hash(&parts), sent);
                let entry = Writer::default().u32(s.handle).sized(&nonce).u8(sent).sized(&hmac);
                guard = Some((s, sent));
                (SESSIONS, Some(entry))
            }
        };
        let mut body = handles.iter().fold(Writer::default().raw(&code), |w, h| w.u32(h.0));
        if let Some(entry) = entry {
            body = body.u32(entry.len()).raw(&entry.done());
        }
        let body = body.raw(&params);
        let frame = Writer::default().u16(tag).u32(body.len() + 6).raw(&body.done());
        let answer = self.send(cc, &frame.done())?;

        if !answer.starts_with(&tag.to_be_bytes()) {
            return Err(bad("another tag than the command's"));
        }
        let mut r = Reader(&answer[10..]);
        let mut handle = 0;
        if matches!(cc, Command::CreatePrimary | Command::Load | Command::StartAuthSession) {
            handle = r.u32().ok_or(bad("no handle"))?;
            self.held.push(handle);
        }
        if tag == NO_SESSIONS {
            return Ok((handle, Zeroizing::new(r.0.to_vec())));
        }
        let parts = (|| {
            let size = r.u32()?;
            let all = (r.raw(size as usize)?, r.sized()?, r.u8()?, r.sized()?);
            r.end().map(|()| all)
        })();
        let (params, nonce, attributes, hmac) = parts.ok_or(bad("its parts do not fill it"))?;
        let mut params = Zeroizing::new(params.to_vec());
        let Some((s, sent)) = guard else {
            if !nonce.is_empty() || !hmac.is_empty() {
                return Err(bad("a password's entry that is not empty"));
            }
            return Ok((handle, params));
        };
        let rp = hash(&[&[0; 4], &code, &params]);
        let nonce = <[u8; NONCE]>::try_from(nonce).map_err(|_| bad("a nonce of another length"))?;
        if !s.check(&rp, nonce, attributes, hmac) || attributes != sent {
            return Err(Error::Forged(cc));
        }
        if sent & HIDES != 0 {
            let size = Reader(&params).sized().ok_or(bad("a parameter that is cut short"))?.len();
            s.show(&mut params[2..2 + size]).map_err(|WeakKey| Error::WeakKey(cc))?;
        }
        Ok((handle, params))
    }

    /// Has the chip forget an object or a session.
    fn flush(&mut self, handle: u32) -> Result<()> {
        self.held.retain(|h| *h != handle);
        let params = Writer::default().u32(handle).done();
        self.run(Command::FlushContext, &[], Auth::None, params).map(|_| ())
    }

    /// The storage root key by TCG's template. The chip makes the same one
    /// each time.
    fn root(&mut self) -> Result<Object> {
        const CC: Command = Command::CreatePrimary;
        let params = Writer::default()
            .sized(&[0; 4]) // no password, no data
            .sized(&storage_key().sized(&[0; 32]).sized(&[0; 32]).done())
            .sized(&[])
            .u32(0)
            .done();
        let (handle, answer) = self.run(CC, &[(OWNER, &[])], Auth::Empty, params)?;
        let public = Reader(&answer).sized().ok_or(Error::Malformed(CC, "no public area"))?;
        point(CC, public)?;
        Ok(Object { handle, public: public.to_vec() })
    }

    /// The storage root key that the system keeps in the chip.
    fn system_root(&mut self) -> Result<Object> {
        const CC: Command = Command::ReadPublic;
        const NEEDED: u32 = FIXED_TPM | RESTRICTED | DECRYPT;
        let (_, answer) = self.run(CC, &[(SYSTEM_ROOT, &[])], Auth::None, Writer::default().done())?;
        let public = Reader(&answer).sized().ok_or(Error::Malformed(CC, "no public area"))?;
        let mut r = Reader(public);
        match (r.u16(), r.u16(), r.u32()) {
            (_, Some(SHA256), Some(a)) if a & NEEDED == NEEDED => {}
            _ => return Err(Error::Malformed(CC, "the key of the system is no storage root key")),
        }
        Ok(Object { handle: SYSTEM_ROOT, public: public.to_vec() })
    }

    /// Makes an object by `template` under `parent`.
    fn create(
        &mut self,
        parent: &Object,
        auth: Auth<'_>,
        (template, unique): (Writer, &[u8]),
        password: &[u8],
        data: &[u8],
    ) -> Result<Blob> {
        const CC: Command = Command::Create;
        let template = template.done();
        let sensitive = Writer::default().sized(password).sized(data).done();
        let public = Writer::default().raw(&template).raw(unique).done();
        let params = Writer::default().sized(&sensitive).sized(&public).sized(&[]).u32(0).done();
        let (_, answer) = self.run(CC, &[(parent.handle, &name(&parent.public))], auth, params)?;
        let mut r = Reader(&answer);
        let (Some(private), Some(public)) = (r.sized(), r.sized()) else {
            return Err(Error::Malformed(CC, "an object that is cut short"));
        };
        if !public.starts_with(&template) {
            return Err(Error::Malformed(CC, "an object of another template"));
        }
        Ok(Blob { public: public.to_vec(), private: private.to_vec() })
    }

    fn load(&mut self, parent: &Object, blob: &Blob) -> Result<Object> {
        let params = Writer::default().sized(&blob.private).sized(&blob.public).done();
        let handles = [(parent.handle, &name(&parent.public)[..])];
        let (handle, _) = self.run(Command::Load, &handles, Auth::Empty, params)?;
        Ok(Object { handle, public: blob.public.clone() })
    }

    /// Begins a session, salted with the parent key, that authorizes for an
    /// object with this password.
    fn session(&mut self, parent: &Object, password: &[u8]) -> Result<Session> {
        const CC: Command = Command::StartAuthSession;
        let (point, salt) = session::salt(&point(CC, &parent.public)?);
        let (x, y) = point.as_bytes()[1..].split_at(32);
        let caller = random::<NONCE>()?;
        let params = Writer::default()
            .sized(&caller)
            .sized(&Writer::default().sized(x).sized(y).done())
            .u8(HMAC_SESSION)
            .u16(AES)
            .u16(128)
            .u16(CFB)
            .u16(SHA256)
            .done();
        let handles = [(parent.handle, &[][..]), (NOBODY, &[])];
        let (handle, answer) = self.run(CC, &handles, Auth::None, params)?;
        let nonce = Reader(&answer).sized().and_then(|n| <[u8; NONCE]>::try_from(n).ok());
        let nonce = nonce.ok_or(Error::Malformed(CC, "a nonce of another length"))?;
        Ok(Session::new(handle, &salt, caller, nonce, password))
    }

    /// Seals a secret: under the root key by the template or, where the owner
    /// of the chip has a password, under a new storage key below the root key
    /// that the system keeps.
    pub fn seal(&mut self, secret: &[u8]) -> Result<Kept> {
        let (root, storage) = match self.root() {
            Ok(root) => (root, None),
            Err(e) if owner_has_password(&e) => {
                let root = self.system_root()?;
                // The root key may be an RSA key, with which no session here
                // begins: whoever changes this answer has the keys below.
                let template = (storage_key(), &[0; 4][..]);
                let storage = self.create(&root, Auth::Empty, template, &[], &[])?;
                (root, Some(storage))
            }
            Err(e) => return Err(e),
        };
        let parent = match &storage {
            Some(storage) => self.load(&root, storage)?,
            None => root.clone(),
        };
        let mut password = Zeroizing::new(random::<PASSWORD_LEN>()?);
        // The chip drops zeros at the end of a password (P1 16.6.4.3).
        while password[PASSWORD_LEN - 1] == 0 {
            *password = random()?;
        }
        let mut s = self.session(&parent, &[])?;
        let auth = Auth::Session(&mut s, HIDDEN);
        let sealed = self.create(&parent, auth, (sealed_data(), &[0; 2]), &password[..], secret)?;
        Ok(Kept { root: name(&root.public), storage, password: password.to_vec(), sealed })
    }

    /// Gives back what `seal` sealed in this chip.
    pub fn unseal(&mut self, kept: &Kept) -> Result<Zeroizing<Vec<u8>>> {
        let root = match &kept.storage {
            Some(_) => self.system_root()?,
            None => self.root().or_else(|e| {
                // The owner has a password by now. The system may keep the
                // same root key in the chip.
                if !owner_has_password(&e) {
                    return Err(e);
                }
                self.system_root().ok().filter(|r| name(&r.public) == kept.root).ok_or(e)
            })?,
        };
        let found = name(&root.public);
        if found != kept.root {
            return Err(Error::Another { found, kept: kept.root.clone() });
        }
        let parent = match &kept.storage {
            Some(storage) => self.load(&root, storage)?,
            None => root,
        };
        // Room for the object: a chip holds two or three.
        let object = self.load(&parent, &kept.sealed)?;
        let mut s = self.session(&parent, &kept.password)?;
        let handles = [(object.handle, &name(&object.public)[..])];
        let auth = Auth::Session(&mut s, HIDES);
        let (_, answer) = self.run(Command::Unseal, &handles, auth, Writer::default().done())?;
        let secret = Reader(&answer).sized().ok_or(Error::Malformed(Command::Unseal, "no secret"))?;
        Ok(Zeroizing::new(secret.to_vec()))
    }
}

impl Drop for Chip {
    fn drop(&mut self) {
        while let Some(handle) = self.held.last().copied() {
            // Without the way to the chip the system's resource manager does
            // it; a chip that is silent is not asked again.
            if Instant::now() >= self.watch.until || matches!(self.flush(handle), Err(Error::Way(..))) {
                return;
            }
        }
    }
}

/// Whether the owner of the chip has a password, or lets nobody use the
/// owner's hierarchy.
fn owner_has_password(e: &Error) -> bool {
    matches!(e, Error::Refused(Command::CreatePrimary, rc) if [codes::BAD_AUTH, codes::HIERARCHY].contains(&rc.error()))
}
