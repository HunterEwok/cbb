// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The same search and announcement through the system's own mDNS, by the
//! functions of Apple's dns_sd.h: iOS gives an app no multicast socket
//! without an entitlement, and asks the person before it answers here.
//!
//! The service is announced for a host of its own random name, with the
//! addresses as records of it. Without a host the system would name the
//! device itself, and that name is often its owner's.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};
use std::ptr;
use std::time::{Duration, Instant};

use cbb_core::bus::recognition::{Place as Announced, txt};
use cbb_core::bytes::{hex, random_bytes};

use super::{At, Change, MAX_NAMES, MAX_PLACES, Marker, Says, VERSION};
use crate::networks::Interface;

const SERVICE: &CStr = c"_cbb._tcp";
const LOCAL: &CStr = c"local.";

/// The places looked up at once, how long one look takes, and how often a
/// place that did not answer is looked up.
const MAX_LOOKS: usize = 16;
const LOOK: Duration = Duration::from_secs(5);
const MAX_TRIES: u32 = 5;
/// How often a place that was found is looked up again, for its new marks: as
/// often as it makes them.
const LOOK_AGAIN: Duration = Duration::from_secs(600);
/// How long more addresses of a place are waited for after the first one.
const MORE: Duration = Duration::from_millis(200);
/// How long after an error the search starts again, at first and at most: the
/// person may not have allowed the local network yet.
const FIRST_AGAIN: Duration = Duration::from_secs(1);
const MAX_AGAIN: Duration = Duration::from_secs(30);

type Ref = *mut c_void;
type Code = i32;

const FLAG_ADD: u32 = 0x2;
const FLAG_NO_RENAME: u32 = 0x8;
const FLAG_UNIQUE: u32 = 0x20;
const TYPE_A: u16 = 1;
const TYPE_AAAA: u16 = 28;
const CLASS_IN: u16 = 1;
const BOTH_IP: u32 = 0x3;
/// kDNSServiceErr_NoSuchRecord: a host has no address of one of the kinds.
const NO_SUCH_RECORD: Code = -65554;
/// kDNSServiceErr_PolicyDenied: the person did not allow the local network.
const DENIED: Code = -65570;

type OnBrowse = extern "C" fn(Ref, u32, u32, Code, *const c_char, *const c_char, *const c_char, *mut c_void);
type OnResolve = extern "C" fn(Ref, u32, u32, Code, *const c_char, *const c_char, u16, u16, *const u8, *mut c_void);
type OnAddress = extern "C" fn(Ref, u32, u32, Code, *const c_char, *const libc::sockaddr, u32, *mut c_void);
type OnService = extern "C" fn(Ref, u32, Code, *const c_char, *const c_char, *const c_char, *mut c_void);
type OnRecord = extern "C" fn(Ref, *mut c_void, u32, Code, *mut c_void);

unsafe extern "C" {
    fn DNSServiceCreateConnection(sd: *mut Ref) -> Code;
    fn DNSServiceRefSockFD(sd: Ref) -> c_int;
    fn DNSServiceProcessResult(sd: Ref) -> Code;
    fn DNSServiceRefDeallocate(sd: Ref);
    fn DNSServiceBrowse(
        sd: *mut Ref,
        flags: u32,
        interface: u32,
        kind: *const c_char,
        domain: *const c_char,
        heard: OnBrowse,
        context: *mut c_void,
    ) -> Code;
    fn DNSServiceResolve(
        sd: *mut Ref,
        flags: u32,
        interface: u32,
        name: *const c_char,
        kind: *const c_char,
        domain: *const c_char,
        heard: OnResolve,
        context: *mut c_void,
    ) -> Code;
    fn DNSServiceGetAddrInfo(
        sd: *mut Ref,
        flags: u32,
        interface: u32,
        protocol: u32,
        host: *const c_char,
        heard: OnAddress,
        context: *mut c_void,
    ) -> Code;
    fn DNSServiceRegister(
        sd: *mut Ref,
        flags: u32,
        interface: u32,
        name: *const c_char,
        kind: *const c_char,
        domain: *const c_char,
        host: *const c_char,
        port: u16,
        txt_len: u16,
        txt: *const c_void,
        heard: OnService,
        context: *mut c_void,
    ) -> Code;
    fn DNSServiceRegisterRecord(
        sd: Ref,
        record: *mut *mut c_void,
        flags: u32,
        interface: u32,
        name: *const c_char,
        kind: u16,
        class: u16,
        len: u16,
        data: *const c_void,
        ttl: u32,
        heard: OnRecord,
        context: *mut c_void,
    ) -> Code;
    fn DNSServiceUpdateRecord(
        sd: Ref,
        record: *mut c_void,
        flags: u32,
        len: u16,
        data: *const c_void,
        ttl: u32,
    ) -> Code;
}

/// What the system said.
#[derive(Debug)]
enum Said {
    Place {
        here: bool,
        name: String,
        interface: u32,
    },
    At {
        host: CString,
        port: u16,
        txt: Vec<u8>,
    },
    Address(SocketAddr),
    /// The announcement stands.
    Stands,
    Failed(Code),
}

type Heard = RefCell<Vec<Said>>;

/// One question to the system, or one announcement; it ends when dropped.
struct Talk {
    sd: Ref,
    /// The system's functions write here, only while
    /// [`DNSServiceProcessResult`] runs.
    heard: Box<Heard>,
}

// SAFETY: a reference belongs to no thread, only one at a time may use it; it
// is used, and `heard` written, only through the Talk, which is not Sync.
unsafe impl Send for Talk {}

impl Talk {
    /// Begins what `ask` asks for; it gets where to put the reference, and the
    /// context of its function.
    fn new(ask: impl FnOnce(*mut Ref, *mut c_void) -> Code) -> Result<Talk, Code> {
        let mut t = Talk { sd: ptr::null_mut(), heard: Box::default() };
        let context = ptr::from_ref::<Heard>(&t.heard).cast_mut().cast();
        match ask(&raw mut t.sd, context) {
            0 => Ok(t),
            code => {
                // Nothing began, so there is nothing to end.
                t.sd = ptr::null_mut();
                Err(code)
            }
        }
    }

    fn context(&self) -> *mut c_void {
        ptr::from_ref::<Heard>(&self.heard).cast_mut().cast()
    }

    fn socket(&self) -> c_int {
        // SAFETY: sd is a reference that began and did not end.
        unsafe { DNSServiceRefSockFD(self.sd) }
    }

    /// What came; the socket has something to read.
    fn take(&self) -> Vec<Said> {
        // SAFETY: as above; the functions it calls write to `heard`, which
        // lives as long as sd.
        let code = unsafe { DNSServiceProcessResult(self.sd) };
        let mut said = self.heard.take();
        if code != 0 {
            said.push(Said::Failed(code));
        }
        said
    }
}

impl Drop for Talk {
    fn drop(&mut self) {
        if !self.sd.is_null() {
            // SAFETY: as above; after it the system calls no function for sd.
            unsafe { DNSServiceRefDeallocate(self.sd) }
        }
    }
}

/// Notes what a function of the system got.
fn hear(context: *mut c_void, said: Said) {
    // SAFETY: the context is the `heard` of a Talk, which outlives its
    // reference; the system calls on the thread that asked it to.
    let heard = unsafe { &*context.cast::<Heard>() };
    heard.borrow_mut().push(said);
}

fn text(s: *const c_char) -> String {
    if s.is_null() {
        return String::new();
    }
    // SAFETY: the system gives a C string that lives for the call.
    unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
}

extern "C" fn on_browse(
    _: Ref,
    flags: u32,
    interface: u32,
    code: Code,
    name: *const c_char,
    _: *const c_char,
    _: *const c_char,
    context: *mut c_void,
) {
    let place = || Said::Place { here: flags & FLAG_ADD != 0, name: text(name), interface };
    hear(context, if code == 0 { place() } else { Said::Failed(code) });
}

extern "C" fn on_resolve(
    _: Ref,
    _: u32,
    _: u32,
    code: Code,
    _: *const c_char,
    host: *const c_char,
    port: u16,
    len: u16,
    txt: *const u8,
    context: *mut c_void,
) {
    if code != 0 || host.is_null() {
        return hear(context, Said::Failed(code));
    }
    let txt = if txt.is_null() || len == 0 {
        &[]
    } else {
        // SAFETY: the system gives len bytes that live for the call.
        unsafe { std::slice::from_raw_parts(txt, len.into()) }
    };
    // SAFETY: the system gives a C string that lives for the call.
    let host = unsafe { CStr::from_ptr(host) }.to_owned();
    hear(context, Said::At { host, port: u16::from_be(port), txt: txt.to_vec() });
}

extern "C" fn on_address(
    _: Ref,
    flags: u32,
    _: u32,
    code: Code,
    _: *const c_char,
    at: *const libc::sockaddr,
    _: u32,
    context: *mut c_void,
) {
    if code == NO_SUCH_RECORD {
        return;
    }
    if code != 0 {
        return hear(context, Said::Failed(code));
    }
    if flags & FLAG_ADD != 0
        && let Some(a) = address(at)
    {
        hear(context, Said::Address(a));
    }
}

extern "C" fn on_service(
    _: Ref,
    _: u32,
    code: Code,
    _: *const c_char,
    _: *const c_char,
    _: *const c_char,
    context: *mut c_void,
) {
    hear(context, if code == 0 { Said::Stands } else { Said::Failed(code) });
}

extern "C" fn on_record(_: Ref, _: *mut c_void, _: u32, code: Code, context: *mut c_void) {
    if code != 0 {
        hear(context, Said::Failed(code));
    }
}

/// The address the system gives, without a port; an IPv6 one has its
/// interface.
fn address(at: *const libc::sockaddr) -> Option<SocketAddr> {
    if at.is_null() {
        return None;
    }
    // SAFETY: the system gives a whole address of the family it names.
    match i32::from(unsafe { (*at).sa_family }) {
        libc::AF_INET => {
            // SAFETY: as above.
            let a = unsafe { ptr::read_unaligned(at.cast::<libc::sockaddr_in>()) };
            Some((Ipv4Addr::from(u32::from_be(a.sin_addr.s_addr)), 0).into())
        }
        libc::AF_INET6 => {
            // SAFETY: as above.
            let a = unsafe { ptr::read_unaligned(at.cast::<libc::sockaddr_in6>()) };
            let ip = Ipv6Addr::from(a.sin6_addr.s6_addr);
            let scope = if ip.is_unicast_link_local() { a.sin6_scope_id } else { 0 };
            Some(SocketAddrV6::new(ip, 0, 0, scope).into())
        }
        _ => None,
    }
}

/// A place the search has, until it is Found.
struct Look {
    talk: Talk,
    since: Instant,
    /// Its port, once the system said it; then the addresses come.
    port: Option<u16>,
    says: Option<Says>,
    addrs: BTreeSet<SocketAddr>,
    first: Option<Instant>,
}

impl Look {
    /// What it found as `name`.
    fn change(self, name: String) -> Change {
        let addrs = self.addrs.into_iter().collect();
        Change::found(name, addrs, self.port.unwrap_or(0), self.says.unwrap_or_else(|| Says::read(|_| None)))
    }
}

struct Place {
    interface: u32,
    tries: u32,
    look: Option<Look>,
    /// When it was passed on last.
    found: Option<Instant>,
}

/// The announcement of this device.
struct Own {
    place: Announced,
    /// What its marks are of.
    of: (u64, u64),
    /// The service on each interface.
    services: Vec<Talk>,
    /// The connection that holds the addresses of its host.
    hosts: Talk,
}

/// Looks for the devices and announces this one, where it is told to.
pub struct Finder {
    log: Box<dyn Fn(&str) + Send>,
    marker: Marker,
    at: At,
    browse: Option<Talk>,
    own: Option<Own>,
    names: VecDeque<String>,
    places: BTreeMap<String, Place>,
    changes: VecDeque<Change>,
    again: Option<Instant>,
    wait: Duration,
    /// What went wrong last, so that it is said once.
    said: Option<Code>,
}

impl Finder {
    pub fn new(log: Box<dyn Fn(&str) + Send>, marker: Marker) -> Finder {
        Finder {
            log,
            marker,
            at: At::default(),
            browse: None,
            own: None,
            names: VecDeque::new(),
            places: BTreeMap::new(),
            changes: VecDeque::new(),
            again: None,
            wait: FIRST_AGAIN,
            said: None,
        }
    }

    /// Goes on in other networks, or none. The name changes, and the places
    /// found before are gone.
    pub fn go(&mut self, at: At) {
        self.end();
        (self.at, self.wait) = (at, FIRST_AGAIN);
        self.start();
    }

    fn end(&mut self) {
        // The system says goodbye for the announcement.
        self.own = None;
        self.browse = None;
        self.again = None;
        let found = std::mem::take(&mut self.places).into_iter().filter(|(_, p)| p.found.is_some());
        self.changes.extend(found.map(|(name, _)| Change::Lost(name)));
    }

    fn start(&mut self) {
        if self.at.looks.is_empty() {
            return;
        }
        if let Err(code) = self.try_start() {
            self.failed(code);
        }
    }

    fn try_start(&mut self) -> Result<(), Code> {
        self.announce()?;
        // SAFETY: the strings live for the call, and the context as long as
        // the reference.
        let browse = |sd, c| unsafe { DNSServiceBrowse(sd, 0, 0, SERVICE.as_ptr(), LOCAL.as_ptr(), on_browse, c) };
        self.browse = Some(Talk::new(browse)?);
        Ok(())
    }

    /// Announces this device, and changes what it says whenever that is
    /// something else. With nothing to say nobody would connect to it.
    fn announce(&mut self) -> Result<(), Code> {
        let Some((port, at)) = self.at.announces() else { return Ok(()) };
        match &mut self.own {
            None => {
                let place = Announced { name: random_bytes(), port };
                let Some((of, says)) = (self.marker)(&place) else { return Ok(()) };
                self.names.push_front(hex(&place.name));
                self.names.truncate(MAX_NAMES);
                let (services, hosts) = announce(&place, &says, at)?;
                self.own = Some(Own { place, of, services, hosts });
            }
            Some(own) => {
                let Some((of, says)) = (self.marker)(&own.place).filter(|(of, _)| *of != own.of) else {
                    return Ok(());
                };
                let txt = record(&says);
                for t in &own.services {
                    // SAFETY: t.sd is a service that is announced, whose TXT
                    // record goes without a reference; txt lives for the call.
                    let code = unsafe {
                        DNSServiceUpdateRecord(t.sd, ptr::null_mut(), 0, txt.len() as u16, txt.as_ptr().cast(), 0)
                    };
                    if code != 0 {
                        return Err(code);
                    }
                }
                own.of = of;
            }
        }
        Ok(())
    }

    /// Everything starts again after a while.
    fn failed(&mut self, code: Code) {
        if self.said.replace(code) != Some(code) {
            let why = if code == DENIED { "the person did not allow the local network" } else { "Bonjour ended" };
            (self.log)(&cbb_core::said!("the search for devices stopped: {} ({}); it starts again", why, code));
        }
        self.end();
        self.again = Some(Instant::now() + self.wait);
        self.wait = (self.wait * 2).min(MAX_AGAIN);
    }

    /// The next change, waited for `wait` at most.
    pub fn next(&mut self, wait: Duration) -> Option<Change> {
        if let Some(c) = self.changes.pop_front() {
            return Some(c);
        }
        if self.again.is_some_and(|t| t <= Instant::now()) {
            self.again = None;
            self.start();
        }
        if self.browse.is_some()
            && let Err(code) = self.announce()
        {
            self.failed(code);
        }
        self.look_up();
        // A look that has its first address ends soon.
        let soon = self.places.values().any(|p| p.look.as_ref().is_some_and(|l| l.first.is_some()));
        let ready = ready(&self.sockets(), if soon { wait.min(MORE / 4) } else { wait });
        self.hear(&ready);
        self.changes.pop_front()
    }

    fn sockets(&self) -> Vec<c_int> {
        let looks = self.places.values().filter_map(|p| p.look.as_ref()).map(|l| &l.talk);
        self.browse.iter().chain(self.announced()).chain(looks).map(Talk::socket).collect()
    }

    fn announced(&self) -> impl Iterator<Item = &Talk> {
        self.own.iter().flat_map(|o| o.services.iter().chain([&o.hosts]))
    }

    /// Takes what the system said on the sockets `ready`.
    fn hear(&mut self, ready: &[c_int]) {
        let has = |t: &Talk| ready.contains(&t.socket());
        let own: Vec<Said> = self.announced().filter(|t| has(t)).flat_map(Talk::take).collect();
        for said in own {
            match said {
                Said::Failed(code) => return self.failed(code),
                Said::Stands => self.said = None,
                _ => {}
            }
        }
        for said in self.browse.as_ref().filter(|t| has(t)).map(Talk::take).unwrap_or_default() {
            match said {
                Said::Failed(code) => return self.failed(code),
                Said::Place { here, name, interface } => self.place(here, name, interface),
                _ => {}
            }
        }
        for (name, p) in &mut self.places {
            let Some(l) = p.look.as_mut().filter(|l| has(&l.talk)) else { continue };
            for said in l.talk.take() {
                match said {
                    Said::At { txt: t, .. } if txt(&t, VERSION.0) != Some(VERSION.1) => {
                        // Nobody this device could connect to.
                        (p.look, p.tries) = (None, MAX_TRIES);
                        break;
                    }
                    Said::At { host, port, txt: t } if l.port.is_none() => match addresses(&host, p.interface) {
                        Ok(talk) => {
                            (l.talk, l.port) = (talk, Some(port));
                            l.says = Some(Says::read(|key| txt(&t, key)));
                        }
                        Err(_) => p.look = None,
                    },
                    Said::Address(mut a) => {
                        a.set_port(l.port.unwrap_or(0));
                        l.addrs.insert(a);
                        l.first.get_or_insert_with(Instant::now);
                        continue;
                    }
                    Said::Failed(_) => p.look = None,
                    _ => continue,
                }
                // The talk is another one now.
                break;
            }
            if let Some(l) = p.look.take_if(|l| l.first.is_some_and(|t| t.elapsed() >= MORE)) {
                (p.found, p.tries) = (Some(Instant::now()), 0);
                self.changes.push_back(l.change(name.clone()));
            }
        }
    }

    fn place(&mut self, here: bool, name: String, interface: u32) {
        (self.said, self.wait) = (None, FIRST_AGAIN);
        if self.names.contains(&name) {
            return;
        }
        if here {
            if self.places.len() < MAX_PLACES {
                self.places.entry(name).or_insert(Place { interface, tries: 0, look: None, found: None });
            }
        } else if self.places.get(&name).is_some_and(|p| p.interface == interface)
            && self.places.remove(&name).is_some_and(|p| p.found.is_some())
        {
            self.changes.push_back(Change::Lost(name));
        }
    }

    /// Begins to look up places that wait for it, and ends what takes too
    /// long.
    fn look_up(&mut self) {
        let mut running = 0;
        for (name, p) in &mut self.places {
            if let Some(l) = p.look.take_if(|l| {
                let enough = l.first.is_some_and(|t| t.elapsed() >= MORE);
                enough || l.since.elapsed() >= LOOK
            }) && !l.addrs.is_empty()
            {
                (p.found, p.tries) = (Some(Instant::now()), 0);
                self.changes.push_back(l.change(name.clone()));
            }
            running += usize::from(p.look.is_some());
        }
        let due = |p: &Place| p.look.is_none() && p.found.is_none_or(|t| t.elapsed() >= LOOK_AGAIN);
        let mut waiting: Vec<(&String, &mut Place)> =
            self.places.iter_mut().filter(|(_, p)| due(p) && p.tries < MAX_TRIES).collect();
        waiting.sort_by_key(|(_, p)| p.tries);
        for (name, p) in waiting.into_iter().take(MAX_LOOKS.saturating_sub(running)) {
            p.tries += 1;
            let Ok(name) = CString::new(name.as_str()) else { continue };
            // SAFETY: the strings live for the call, and the context as long
            // as the reference.
            let resolve = |sd, c| unsafe {
                let (service, local) = (SERVICE.as_ptr(), LOCAL.as_ptr());
                DNSServiceResolve(sd, 0, p.interface, name.as_ptr(), service, local, on_resolve, c)
            };
            p.look = Talk::new(resolve).ok().map(|talk| Look {
                talk,
                since: Instant::now(),
                port: None,
                says: None,
                addrs: BTreeSet::new(),
                first: None,
            });
        }
    }
}

/// Asks for the addresses of `host`.
fn addresses(host: &CStr, interface: u32) -> Result<Talk, Code> {
    // SAFETY: the string lives for the call, and the context as long as the
    // reference.
    Talk::new(|sd, c| unsafe { DNSServiceGetAddrInfo(sd, 0, interface, BOTH_IP, host.as_ptr(), on_address, c) })
}

/// The TXT record of an announcement.
fn record(says: &Says) -> Vec<u8> {
    let of = |(key, value): (&str, &str)| {
        let one = format!("{key}={value}").into_bytes();
        [vec![one.len() as u8], one].concat()
    };
    let (key, value) = says.entry();
    [of(VERSION), of((key, &value))].concat()
}

/// Announces `place`, which says `says`, on each interface of `at`, with the
/// addresses it has there.
fn announce(place: &Announced, says: &Says, at: &[Interface]) -> Result<(Vec<Talk>, Talk), Code> {
    let c = |s: String| CString::new(s).unwrap_or_default();
    let (name, port, txt) = (hex(&place.name), place.port, record(says));
    let (host, service) = (c(format!("{name}.local.")), c(name));
    // SAFETY: the reference is written by the call alone.
    let hosts = Talk::new(|sd, _| unsafe { DNSServiceCreateConnection(sd) })?;
    let mut all = Vec::new();
    for f in at {
        for (ip, _) in &f.prefixes {
            let (kind, data) = match ip {
                IpAddr::V4(a) => (TYPE_A, a.octets().to_vec()),
                IpAddr::V6(a) => (TYPE_AAAA, a.octets().to_vec()),
            };
            let mut record = ptr::null_mut();
            // SAFETY: the name and the data live for the call, and the
            // context as long as the reference.
            let code = unsafe {
                let (data, len) = (data.as_ptr().cast(), data.len() as u16);
                let (sd, name, context) = (hosts.sd, host.as_ptr(), hosts.context());
                let record = &raw mut record;
                DNSServiceRegisterRecord(
                    sd,
                    record,
                    FLAG_UNIQUE,
                    f.index,
                    name,
                    kind,
                    CLASS_IN,
                    len,
                    data,
                    0,
                    on_record,
                    context,
                )
            };
            if code != 0 {
                return Err(code);
            }
        }
        // SAFETY: the strings and the TXT record live for the call, and the
        // context as long as the reference.
        let register = |sd, c| unsafe {
            let (name, kind, local) = (service.as_ptr(), SERVICE.as_ptr(), LOCAL.as_ptr());
            let (len, txt) = (txt.len() as u16, txt.as_ptr().cast());
            let port = port.to_be();
            DNSServiceRegister(
                sd,
                FLAG_NO_RENAME,
                f.index,
                name,
                kind,
                local,
                host.as_ptr(),
                port,
                len,
                txt,
                on_service,
                c,
            )
        };
        all.push(Talk::new(register)?);
    }
    Ok((all, hosts))
}

/// The sockets that have something to read, waited for `wait` at most.
fn ready(sockets: &[c_int], wait: Duration) -> Vec<c_int> {
    let mut fds: Vec<libc::pollfd> =
        sockets.iter().map(|fd| libc::pollfd { fd: *fd, events: libc::POLLIN, revents: 0 }).collect();
    let ms = c_int::try_from(wait.as_millis()).unwrap_or(c_int::MAX);
    // SAFETY: fds has the length given.
    let n = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, ms) };
    if n <= 0 {
        return Vec::new();
    }
    fds.iter().filter(|p| p.revents != 0).map(|p| p.fd).collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use cbb_core::bus::recognition::Marks;

    use super::*;

    #[test]
    fn the_txt_record_of_an_announcement() {
        for says in [Says::Marks(Marks([[1; 16], [2; 16], [3; 16]])), Says::New] {
            let r = record(&says);
            assert_eq!(txt(&r, VERSION.0), Some(VERSION.1));
            assert_eq!(Says::read(|key| txt(&r, key)), says);
        }
    }

    /// Two devices on this computer find each other through the system's
    /// daemon, under names that tell nothing, and see each other go.
    #[test]
    fn two_devices_find_each_other() {
        let at: Vec<Interface> = crate::networks::of_phone();
        if at.is_empty() {
            // Without a private address there is nowhere to announce.
            return;
        }
        let mark = Arc::new(AtomicU64::new(1));
        let marks = |n: u64| Says::Marks(Marks([[n as u8; 16], [2; 16], [3; 16]]));
        let finder = || {
            let mark = mark.clone();
            let marker = move |_: &Announced| {
                let n = mark.load(Ordering::SeqCst);
                Some(((n, 0), marks(n)))
            };
            Finder::new(Box::new(|l: &str| println!("{l}")), Box::new(marker))
        };
        let go = |port| At { looks: at.clone(), serves: at.clone(), port };
        let (mut a, mut b) = (finder(), finder());
        a.go(go(Some(18_764)));
        b.go(go(Some(18_765)));
        let find = |f: &mut Finder, port: u16| {
            let until = Instant::now() + Duration::from_secs(30);
            loop {
                assert!(Instant::now() < until, "nothing at {port}");
                if let Some(Change::Found(name, addrs, place, m)) = f.next(Duration::from_millis(100))
                    && addrs.iter().any(|a| a.port() == port)
                {
                    assert_eq!(Announced::of(&name, port), Some(place));
                    return (name, addrs, m);
                }
            }
        };
        let (name, addrs, m) = find(&mut a, 18_765);
        assert_eq!(m, marks(1));
        assert!(name.len() == 16 && name.bytes().all(|b| b.is_ascii_hexdigit()), "{name}");
        let own: Vec<IpAddr> = at.iter().flat_map(|f| f.prefixes.iter().map(|(a, _)| *a)).collect();
        assert!(addrs.iter().all(|a| own.contains(&a.ip())), "{addrs:?} of {own:?}");
        find(&mut b, 18_764);

        // Its marks change under the same name; who has it looks again.
        mark.store(2, Ordering::SeqCst);
        b.next(Duration::from_millis(100));
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            assert!(Instant::now() < until, "never: the new marks");
            a.places.values_mut().for_each(|p| p.found = p.found.and_then(|t| t.checked_sub(LOOK_AGAIN)));
            if matches!(a.next(Duration::from_millis(100)), Some(Change::Found(n, .., m)) if n == name && m == marks(2))
            {
                break;
            }
        }

        // In another place it is another one.
        b.go(go(Some(18_766)));
        let mut gone = false;
        let until = Instant::now() + Duration::from_secs(30);
        let mut other = None;
        while !(gone && other.is_some()) {
            assert!(Instant::now() < until, "gone: {gone}, {other:?}");
            match a.next(Duration::from_millis(100)) {
                Some(Change::Lost(n)) => gone |= n == name,
                Some(Change::Found(n, addrs, ..)) if addrs[0].port() == 18_766 => other = Some(n),
                _ => {}
            }
        }
        assert_ne!(other, Some(name));
        // Told of no network, it is silent.
        b.go(At::default());
        assert!(b.browse.is_none() && b.own.is_none() && b.places.is_empty());
    }
}
