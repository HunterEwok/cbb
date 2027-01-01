// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A minimal Wayland client: the wire protocol, the core objects it needs
//! (display, registry, callback) and nothing that draws. The desktop
//! connector uses it for the data-control protocols.
//!
//! A Wayland message is a 32-bit object ID, a 32-bit word with the size in
//! its upper and the opcode in its lower half, and the arguments, each
//! padded to 4 bytes; file descriptors travel beside the bytes as SCM_RIGHTS.
//! Integers are in the host's byte order.

use std::collections::{HashMap, VecDeque};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::error::{Context, Error, Result};
use crate::fds;

/// The display, and its requests and events.
const DISPLAY: u32 = 1;
const SYNC: u16 = 0;
const GET_REGISTRY: u16 = 1;
const ERROR: u16 = 0;
const DELETE_ID: u16 = 1;

/// The registry's request and event.
const BIND: u16 = 0;
const GLOBAL: u16 = 0;

/// The largest message that libwayland takes.
const MAX_MESSAGE: usize = 4096;

/// A request's arguments.
#[derive(Default)]
pub struct Request<'a> {
    bytes: Vec<u8>,
    fds: Vec<BorrowedFd<'a>>,
}

impl<'a> Request<'a> {
    pub fn new() -> Request<'a> {
        Request::default()
    }

    /// An unsigned integer, an object or a new ID.
    pub fn uint(mut self, v: u32) -> Self {
        self.bytes.extend_from_slice(&v.to_ne_bytes());
        self
    }

    pub fn string(self, s: &str) -> Self {
        let mut r = self.uint(u32::try_from(s.len() + 1).unwrap_or(u32::MAX));
        r.bytes.extend_from_slice(s.as_bytes());
        r.bytes.push(0);
        r.bytes.resize(r.bytes.len().next_multiple_of(4), 0);
        r
    }

    pub fn fd(mut self, fd: &'a OwnedFd) -> Self {
        self.fds.push(fd.as_fd());
        self
    }
}

/// An event's arguments, read in order. A Wayland string need not be UTF-8:
/// what is not is replaced, and then names nothing this client knows.
pub struct Args<'a> {
    bytes: &'a [u8],
    fds: &'a mut VecDeque<OwnedFd>,
}

impl Args<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        let Some((v, rest)) = self.bytes.split_at_checked(n) else {
            return Err(Error::msg("wayland: event too short"));
        };
        self.bytes = rest;
        Ok(v)
    }

    /// An unsigned integer, an object or a new ID.
    pub fn uint(&mut self) -> Result<u32> {
        Ok(self.take(4)?.try_into().map(u32::from_ne_bytes).unwrap_or_default())
    }

    pub fn string(&mut self) -> Result<String> {
        let n = self.uint()? as usize;
        if n == 0 {
            return Ok(String::new());
        }
        match self.take(n.checked_next_multiple_of(4).unwrap_or(usize::MAX))?[..n].split_last() {
            Some((0, s)) => Ok(String::from_utf8_lossy(s).into_owned()),
            _ => Err(Error::msg("wayland: string without its terminating zero")),
        }
    }

    /// The next descriptor that came.
    pub fn fd(&mut self) -> Result<OwnedFd> {
        self.fds
            .pop_front()
            .ok_or_else(|| Error::msg("wayland: an event expects a file descriptor that did not arrive"))
    }
}

/// An object of this connection: what its events mean.
#[derive(Clone)]
enum Object<K> {
    /// A sync's callback, which tells who waits for it.
    Callback(SyncSender<()>),
    Registry,
    Of(K),
}

/// The state that requests change, one at a time: the compositor takes new
/// IDs only in their order.
struct Requests {
    next: u32,
}

/// A connection to a Wayland compositor whose objects are of the kinds K.
pub struct Conn<K> {
    sock: UnixStream,
    requests: Mutex<Requests>,
    /// Everything whose events are read; none once the connection ended.
    objects: Mutex<Option<HashMap<u32, Object<K>>>>,
}

/// An object that the compositor announces in the registry.
#[derive(Clone, Debug)]
pub struct Global {
    name: u32,
    pub interface: String,
    version: u32,
}

/// The reading side, which one thread has.
pub struct Events<K> {
    conn: Arc<Conn<K>>,
    /// Descriptors that came and no event has taken yet.
    fds: VecDeque<OwnedFd>,
    buf: Vec<u8>,
    pub globals: Vec<Global>,
}

fn gone() -> Error {
    Error::msg(cbb_core::en!("wayland: the connection to the compositor ended"))
}

impl<K: Copy> Conn<K> {
    /// Connects to the compositor named by $WAYLAND_DISPLAY in
    /// $XDG_RUNTIME_DIR, as every Wayland client does.
    pub fn connect() -> Result<(Arc<Conn<K>>, Events<K>)> {
        let name = std::env::var_os("WAYLAND_DISPLAY").filter(|n| !n.is_empty()).unwrap_or("wayland-0".into());
        let mut path = PathBuf::from(name);
        if !path.is_absolute() {
            let dir = std::env::var_os("XDG_RUNTIME_DIR")
                .filter(|d| !d.is_empty())
                .ok_or_else(|| Error::msg("wayland: XDG_RUNTIME_DIR is not set"))?;
            path = PathBuf::from(dir).join(path);
        }
        let sock =
            UnixStream::connect(&path).context(cbb_core::en!("wayland: cannot connect to {}", path.display()))?;
        Ok(Self::on(sock))
    }

    /// The connection on sock.
    pub(crate) fn on(sock: UnixStream) -> (Arc<Conn<K>>, Events<K>) {
        let conn = Arc::new(Conn {
            sock,
            requests: Mutex::new(Requests { next: DISPLAY + 1 }),
            objects: Mutex::new(Some(HashMap::new())),
        });
        let events = Events { conn: Arc::clone(&conn), fds: VecDeque::new(), buf: Vec::new(), globals: Vec::new() };
        (conn, events)
    }

    /// Ends the connection, which the reading side hears.
    pub fn close(&self) {
        let _ = self.sock.shutdown(std::net::Shutdown::Both);
    }

    fn objects(&self) -> MutexGuard<'_, Option<HashMap<u32, Object<K>>>> {
        self.objects.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn put(&self, id: u32, o: Object<K>) -> Result<()> {
        self.objects().as_mut().ok_or_else(gone)?.insert(id, o);
        Ok(())
    }

    /// Takes the events of an object that the compositor made, such as a data
    /// offer, or gives one of this side's another meaning.
    pub fn becomes(&self, id: u32, kind: K) {
        let _ = self.put(id, Object::Of(kind));
    }

    /// Forgets an object that the compositor made, once it is destroyed.
    pub fn forget(&self, id: u32) {
        if let Some(all) = self.objects().as_mut() {
            all.remove(&id);
        }
    }

    /// Sends the request op to the object id.
    pub fn send(&self, id: u32, op: u16, r: &Request) -> Result<()> {
        let _order = self.requests.lock().unwrap_or_else(|e| e.into_inner());
        self.put_out(id, op, r)
    }

    fn put_out(&self, id: u32, op: u16, r: &Request) -> Result<()> {
        let size = 8 + r.bytes.len();
        if size > MAX_MESSAGE {
            return Err(Error::msg("wayland: request too large"));
        }
        let mut m = Vec::with_capacity(size);
        m.extend_from_slice(&id.to_ne_bytes());
        m.extend_from_slice(&((size as u32) << 16 | u32::from(op)).to_ne_bytes());
        m.extend_from_slice(&r.bytes);
        fds::send(&self.sock, &m, &r.fds).map_err(|e| Error::with("wayland: cannot send a request", e))
    }

    /// Sends the request op to the object id, which makes a new object of
    /// kind with the ID that args gets, and returns that ID.
    pub fn create<'a>(&self, id: u32, op: u16, kind: K, args: impl FnOnce(u32) -> Request<'a>) -> Result<u32> {
        self.make(id, op, Object::Of(kind), args)
    }

    fn make<'a>(&self, id: u32, op: u16, o: Object<K>, args: impl FnOnce(u32) -> Request<'a>) -> Result<u32> {
        let mut r = self.requests.lock().unwrap_or_else(|e| e.into_inner());
        let new = r.next;
        let args = args(new);
        self.put(new, o)?;
        self.put_out(id, op, &args).inspect_err(|_| self.forget(new))?;
        r.next += 1;
        Ok(new)
    }

    /// Asks the compositor to answer once it has handled every request before
    /// this one: by then the events that it sent before are read too. What it
    /// returns hears the answer, or the end of the connection.
    pub fn sync(&self) -> Result<Receiver<()>> {
        let (tx, rx) = sync_channel(1);
        self.make(DISPLAY, SYNC, Object::Callback(tx), |id| Request::new().uint(id))?;
        Ok(rx)
    }
}

impl<K: Copy> Events<K> {
    /// Asks for the registry and waits until it has every global.
    pub fn registry(&mut self) -> Result<u32> {
        let id = self.conn.make(DISPLAY, GET_REGISTRY, Object::Registry, |id| Request::new().uint(id))?;
        self.roundtrip(&mut |_, _, _, _| Ok(()))?;
        Ok(id)
    }

    /// The first global with the interface.
    pub fn find(&self, interface: &str) -> Option<&Global> {
        self.globals.iter().find(|g| g.interface == interface)
    }

    /// Binds a global of the registry at a version no higher than most, as an
    /// object of kind.
    pub fn bind(&self, registry: u32, g: &Global, most: u32, kind: K) -> Result<u32> {
        self.conn.create(registry, BIND, kind, |id| {
            Request::new().uint(g.name).string(&g.interface).uint(g.version.min(most)).uint(id)
        })
    }

    /// Hands each event to take, until the compositor has handled every
    /// request before this one.
    pub fn roundtrip(&mut self, take: &mut dyn FnMut(K, u32, u16, &mut Args) -> Result<()>) -> Result<()> {
        let done = self.conn.sync()?;
        while let Err(TryRecvError::Empty) = done.try_recv() {
            self.next(take)?;
        }
        Ok(())
    }

    /// Reads one event and, if it is for an object of the kinds K, hands it
    /// to take with the object's kind and ID and the event's opcode. After an
    /// error the connection is over.
    pub fn next(&mut self, take: &mut dyn FnMut(K, u32, u16, &mut Args) -> Result<()>) -> Result<()> {
        let end = self.step(take);
        if end.is_err() {
            // Whoever waits for a sync hears of the end.
            self.conn.objects().take();
            self.conn.close();
        }
        end
    }

    fn step(&mut self, take: &mut dyn FnMut(K, u32, u16, &mut Args) -> Result<()>) -> Result<()> {
        let word = |b: &[u8], at: usize| {
            b.get(at..at + 4).and_then(|w| w.try_into().ok()).map(u32::from_ne_bytes).unwrap_or_default()
        };
        let size = loop {
            if self.buf.len() >= 8 {
                let size = (word(&self.buf, 4) >> 16) as usize;
                if size < 8 {
                    return Err(Error::msg("wayland: bad event size"));
                }
                if self.buf.len() >= size {
                    break size;
                }
            }
            let mut more = [0; MAX_MESSAGE];
            let n = fds::receive(&self.conn.sock, &mut more, &mut self.fds)
                .context(cbb_core::en!("wayland: the connection to the compositor broke"))?;
            if n == 0 {
                return Err(Error::msg(cbb_core::en!("wayland: the compositor closed the connection")));
            }
            self.buf.extend_from_slice(&more[..n]);
        };
        let event: Vec<u8> = self.buf.drain(..size).collect();
        let (id, op) = (word(&event, 0), word(&event, 4) as u16);
        let mut a = Args { bytes: &event[8..], fds: &mut self.fds };
        if id == DISPLAY {
            match op {
                ERROR => {
                    let (object, code, why) = (a.uint()?, a.uint()?, a.string()?);
                    return Err(Error::msg(format!("wayland: protocol error {} on object {}: {}", code, object, why)));
                }
                DELETE_ID => self.conn.forget(a.uint()?),
                _ => {}
            }
            return Ok(());
        }
        let object = self.conn.objects().as_ref().and_then(|all| all.get(&id).cloned());
        match object {
            Some(Object::Callback(told)) => {
                self.conn.forget(id);
                let _ = told.try_send(());
            }
            Some(Object::Registry) if op == GLOBAL => {
                let g = Global { name: a.uint()?, interface: a.string()?, version: a.uint()? };
                self.globals.push(g);
            }
            Some(Object::Of(kind)) => return take(kind, id, op, &mut a),
            Some(Object::Registry) | None => {}
        }
        Ok(())
    }
}
