// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Tells that this computer is on another network, or woke up
//! (docs/mailbox-client.md, "Another network"). The system says it when it
//! happens; nothing asks by the clock.
//!
//! The system says much more than that: a container that starts, or an address
//! whose time it prolongs, is news as well. So it is told only when this
//! computer's addresses or its way out are others than before.

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs, UdpSocket};
use std::sync::mpsc;

use system::open;

/// What the system said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum News {
    /// Something about its networks.
    Network,
    /// It slept, or its clock was set, which looks the same.
    Woke,
}

/// Has `told` called on a thread of its own each time, until it says that
/// nobody wants it any more. What the system does
/// not say goes to `log` once, with the system's own error; the service then
/// finds a dead connection as it does without this.
pub fn follow(log: &dyn Fn(&str), told: impl Fn() -> bool + Send + 'static) {
    let (tell, news) = mpsc::channel();
    let was = Place::now();
    let failed = open(&tell);
    if !failed.is_empty() {
        log(&cbb_core::said!(
            "cbb: the system does not say when the network changes or this computer wakes ({}): a dead connection is \
             found later",
            failed.join("; ")
        ));
    }
    std::thread::spawn(move || tells(news.iter(), was, Place::now, told));
}

fn tells(news: impl Iterator<Item = News>, mut was: Place, now: impl Fn() -> Place, told: impl Fn() -> bool) {
    for one in news {
        let is = now();
        if one == News::Woke || is != was {
            was = is;
            if !told() {
                return;
            }
        }
    }
}

/// Where this computer is: what a connection to the outside depends on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Place {
    /// The addresses that others can answer to, by the interface's name.
    addresses: BTreeSet<(String, IpAddr)>,
    /// The address from which a connection to the internet would go.
    from: [Option<IpAddr>; 2],
    /// The gateways, where the system says them in a file.
    gateways: BTreeSet<(String, String)>,
}

impl Place {
    fn now() -> Place {
        let addresses = if_addrs::get_if_addrs().unwrap_or_default().into_iter().map(|i| (i.ip(), i.name));
        let addresses = addresses.filter(|(ip, _)| far(*ip)).map(|(ip, name)| (name, ip)).collect();
        let routes = std::fs::read_to_string("/proc/net/route").unwrap_or_default();
        // Addresses for examples: nobody has them, so the way there is the
        // way to the internet.
        let from = [
            way((Ipv4Addr::UNSPECIFIED, 0), (Ipv4Addr::new(192, 0, 2, 1), 9)),
            way((Ipv6Addr::UNSPECIFIED, 0), (Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1), 9)),
        ];
        Place { addresses, from, gateways: gateways(&routes) }
    }
}

/// Whether others can answer to `ip` at all.
fn far(ip: IpAddr) -> bool {
    !ip.is_loopback()
        && match ip {
            IpAddr::V4(a) => !a.is_link_local(),
            IpAddr::V6(a) => !a.is_unicast_link_local(),
        }
}

/// The address from which this computer would go `to`; None without a way
/// there. A datagram's socket only picks it: nothing is sent.
fn way(any: impl ToSocketAddrs, to: impl ToSocketAddrs) -> Option<IpAddr> {
    let socket = UdpSocket::bind(any).ok()?;
    socket.connect(to).ok()?;
    socket.local_addr().ok().map(|a| a.ip())
}

/// The interface and the gateway of each IPv4 way to everywhere, from Linux's
/// /proc/net/route.
fn gateways(routes: &str) -> BTreeSet<(String, String)> {
    let fields = |l: &str| {
        let mut f = l.split_whitespace();
        Some((f.next()?.to_owned(), f.next()?.to_owned(), f.next()?.to_owned()))
    };
    let all = routes.lines().skip(1).filter_map(fields);
    all.filter(|(_, to, _)| to == "00000000").map(|(name, _, gate)| (name, gate)).collect()
}

/// What a call of the C library gave, or the system's error.
#[cfg(unix)]
fn done(n: libc::c_int) -> std::io::Result<libc::c_int> {
    if n < 0 { Err(std::io::Error::last_os_error()) } else { Ok(n) }
}

/// Netlink says what becomes of addresses and routes. A timer on the clock of
/// the day, which the kernel ends when that clock jumps, says that the computer
/// slept.
#[cfg(target_os = "linux")]
mod system {
    use std::io;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::sync::mpsc::Sender;

    use super::{News, done};

    pub(super) fn open(tell: &Sender<News>) -> Vec<String> {
        let (network, clock) = (network(), clock());
        let failed = [("netlink", network.as_ref().err()), ("timerfd", clock.as_ref().err())];
        let failed = failed.iter().filter_map(|(what, e)| e.map(|e| format!("{what}: {e}"))).collect();
        let (network, clock) = (network.ok(), clock.ok());
        if network.is_some() || clock.is_some() {
            let tell = tell.clone();
            std::thread::spawn(move || listen(network, clock, &tell));
        }
        failed
    }

    fn network() -> io::Result<OwnedFd> {
        let kind = libc::SOCK_RAW | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK;
        // SAFETY: a call without pointers; the descriptor is new and owned here alone.
        let fd = unsafe { OwnedFd::from_raw_fd(done(libc::socket(libc::AF_NETLINK, kind, libc::NETLINK_ROUTE))?) };
        // SAFETY: zeros are a value of this C structure.
        let mut to: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
        to.nl_family = libc::AF_NETLINK as libc::sa_family_t;
        let groups =
            libc::RTMGRP_IPV4_IFADDR | libc::RTMGRP_IPV6_IFADDR | libc::RTMGRP_IPV4_ROUTE | libc::RTMGRP_IPV6_ROUTE;
        to.nl_groups = groups as u32;
        let len = size_of::<libc::sockaddr_nl>() as libc::socklen_t;
        // SAFETY: the address is a sockaddr_nl of that length and lives through the call.
        done(unsafe { libc::bind(fd.as_raw_fd(), (&raw const to).cast(), len) })?;
        Ok(fd)
    }

    // libc deprecates time_t on musl and OpenHarmony (whose libc is musl) ahead of
    // its change to 64 bits; it is the type of the timer either way.
    #[cfg_attr(any(target_env = "musl", target_env = "ohos"), allow(deprecated))]
    fn clock() -> io::Result<OwnedFd> {
        let kind = libc::TFD_CLOEXEC | libc::TFD_NONBLOCK;
        // SAFETY: a call without pointers; the descriptor is new and owned here alone.
        let fd = unsafe { OwnedFd::from_raw_fd(done(libc::timerfd_create(libc::CLOCK_REALTIME, kind))?) };
        // SAFETY: zeros are a value of this C structure.
        let mut end: libc::itimerspec = unsafe { std::mem::zeroed() };
        end.it_value.tv_sec = libc::time_t::MAX;
        let how = libc::TFD_TIMER_ABSTIME | libc::TFD_TIMER_CANCEL_ON_SET;
        // SAFETY: the time lives through the call; the old one is not asked for.
        done(unsafe { libc::timerfd_settime(fd.as_raw_fd(), how, &raw const end, std::ptr::null_mut()) })?;
        Ok(fd)
    }

    fn listen(mut network: Option<OwnedFd>, mut clock: Option<OwnedFd>, tell: &Sender<News>) {
        while network.is_some() || clock.is_some() {
            let one = |fd: &Option<OwnedFd>| libc::pollfd {
                // The kernel passes over a negative one.
                fd: fd.as_ref().map_or(-1, AsRawFd::as_raw_fd),
                events: libc::POLLIN,
                revents: 0,
            };
            let mut both = [one(&network), one(&clock)];
            // SAFETY: the array has two entries and lives through the call.
            if let Err(e) = done(unsafe { libc::poll(both.as_mut_ptr(), 2, -1) }) {
                if e.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return;
            }
            for (fd, news) in [(&mut network, News::Network), (&mut clock, News::Woke)] {
                match fd.as_ref().map(heard) {
                    Some(Ok(true)) if tell.send(news).is_err() => return,
                    // One that is broken would be ready for ever.
                    Some(Err(_)) => *fd = None,
                    _ => {}
                }
            }
        }
    }

    /// Reads all that waits; whether anything did.
    fn heard(fd: &OwnedFd) -> io::Result<bool> {
        let (mut any, mut part) = (false, [0u8; 4096]);
        loop {
            // SAFETY: the buffer has that length and lives through the call.
            let n = unsafe { libc::read(fd.as_raw_fd(), part.as_mut_ptr().cast(), part.len()) };
            if n > 0 {
                any = true;
                continue;
            }
            let e = io::Error::last_os_error();
            match e.raw_os_error() {
                _ if n == 0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                // More came than the kernel kept, or the clock jumped.
                Some(libc::ENOBUFS | libc::ECANCELED) => any = true,
                Some(libc::EINTR) => {}
                Some(libc::EAGAIN) => return Ok(any),
                _ => return Err(e),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use std::os::unix::net::UnixDatagram;
        use std::sync::mpsc;
        use std::time::Duration;

        use super::*;

        /// A socket in the place of netlink's; the timer is a real one.
        #[test]
        fn listens_until_nobody_wants_it() {
            let (kernel, ours) = UnixDatagram::pair().unwrap();
            ours.set_nonblocking(true).unwrap();
            let (tell, news) = mpsc::channel();
            let clock = clock().unwrap();
            let thread = std::thread::spawn(move || listen(Some(ours.into()), Some(clock), &tell));
            for _ in 0..2 {
                kernel.send(b"a new address").unwrap();
                assert_eq!(news.recv_timeout(Duration::from_secs(10)), Ok(News::Network));
            }
            drop(news);
            kernel.send(b"one more").unwrap();
            thread.join().unwrap();
        }

        /// One that is broken is ready for ever, and is looked at no more.
        #[test]
        fn a_broken_source_ends() {
            let (kernel, ours) = std::os::unix::net::UnixStream::pair().unwrap();
            ours.set_nonblocking(true).unwrap();
            drop(kernel);
            listen(Some(ours.into()), None, &mpsc::channel().0);
        }
    }
}

/// The routing socket says what becomes of addresses and routes. macOS says
/// that it woke through IOKit; FreeBSD says it to no program, only to devd.
#[cfg(any(target_os = "macos", target_os = "freebsd"))]
mod system {
    use std::io;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::sync::mpsc::Sender;

    use super::{News, done};

    pub(super) fn open(tell: &Sender<News>) -> Vec<String> {
        let mut failed = Vec::new();
        #[cfg(target_os = "macos")]
        if !super::wake::follow(tell.clone()) {
            // It gives no reason.
            failed.push("IORegisterForSystemPower: refused".to_owned());
        }
        match network() {
            Ok(fd) => {
                let tell = tell.clone();
                std::thread::spawn(move || listen(&fd, &tell));
            }
            Err(e) => failed.push(format!("PF_ROUTE: {e}")),
        }
        failed
    }

    fn network() -> io::Result<OwnedFd> {
        // SAFETY: calls without pointers; the descriptor is new and owned here alone.
        unsafe {
            let fd = OwnedFd::from_raw_fd(done(libc::socket(libc::PF_ROUTE, libc::SOCK_RAW, libc::AF_UNSPEC))?);
            done(libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC))?;
            Ok(fd)
        }
    }

    fn listen(fd: &OwnedFd, tell: &Sender<News>) {
        let mut one = [0u8; 2048];
        loop {
            // SAFETY: the buffer has that length and lives through the call.
            let n = unsafe { libc::read(fd.as_raw_fd(), one.as_mut_ptr().cast(), one.len()) };
            let known = match usize::try_from(n) {
                Ok(0) => return,
                Ok(n) => one.get(..n).is_some_and(super::matters),
                Err(_) => match io::Error::last_os_error().raw_os_error() {
                    // More came than the kernel kept.
                    Some(libc::ENOBUFS) => true,
                    Some(libc::EINTR) => false,
                    _ => return,
                },
            };
            if known && tell.send(News::Network).is_err() {
                return;
            }
        }
    }
}

/// Whether a message of the routing socket is about an address, an interface
/// or a route. The rest are neighbours and lookups, many a second.
#[cfg(any(target_os = "macos", target_os = "freebsd", test))]
fn matters(message: &[u8]) -> bool {
    const ADD: u8 = 0x1;
    const DELETE: u8 = 0x2;
    const CHANGE: u8 = 0x3;
    const NEW_ADDRESS: u8 = 0xc;
    const NO_ADDRESS: u8 = 0xd;
    const INTERFACE: u8 = 0xe;
    // Each begins with its length, two bytes, and the version.
    matches!(message.get(3), Some(&(ADD | DELETE | CHANGE | NEW_ADDRESS | NO_ADDRESS | INTERFACE)))
}

/// IOKit tells each program that asked when the computer goes to sleep, which
/// waits for the program's leave, and when it woke.
#[cfg(target_os = "macos")]
mod wake {
    use std::ffi::{c_long, c_void};
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{self, Sender};

    use super::News;

    const CAN_SLEEP: u32 = 0xe000_0270;
    const WILL_SLEEP: u32 = 0xe000_0280;
    const POWERED_ON: u32 = 0xe000_0300;

    type Heard = extern "C" fn(*mut c_void, u32, u32, *mut c_void);

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IORegisterForSystemPower(own: *mut c_void, port: *mut *mut c_void, heard: Heard, notifier: *mut u32) -> u32;
        fn IOAllowPowerChange(root: u32, change: c_long) -> i32;
        fn IONotificationPortGetRunLoopSource(port: *mut c_void) -> *mut c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: *const c_void;
        fn CFRunLoopGetCurrent() -> *mut c_void;
        fn CFRunLoopAddSource(on: *mut c_void, source: *mut c_void, mode: *const c_void);
        fn CFRunLoopRun();
    }

    struct Own {
        tell: Sender<News>,
        /// The connection over which the system gets its leave.
        root: AtomicU32,
    }

    extern "C" fn heard(own: *mut c_void, _: u32, what: u32, change: *mut c_void) {
        // SAFETY: it is the Own that follow gave, which lives to the end.
        let own = unsafe { &*own.cast::<Own>() };
        match what {
            // SAFETY: a call without pointers; the number is the one that came.
            CAN_SLEEP | WILL_SLEEP => unsafe {
                IOAllowPowerChange(own.root.load(Ordering::SeqCst), change as c_long);
            },
            POWERED_ON => {
                let _ = own.tell.send(News::Woke);
            }
            _ => {}
        }
    }

    /// Whether the system took it; it tells over a run loop, which has a thread
    /// of its own.
    pub(super) fn follow(tell: Sender<News>) -> bool {
        let (says, took) = mpsc::channel();
        std::thread::spawn(move || {
            // For the rest of the process, as the thread is.
            let own: &'static Own = Box::leak(Box::new(Own { tell, root: AtomicU32::new(0) }));
            let (mut port, mut notifier) = (null_mut(), 0);
            // SAFETY: own lives to the end, the two places through the call.
            let root = unsafe {
                IORegisterForSystemPower((&raw const *own).cast_mut().cast(), &raw mut port, heard, &raw mut notifier)
            };
            own.root.store(root, Ordering::SeqCst);
            let _ = says.send(root != 0);
            if root != 0 {
                // SAFETY: the port is the one that the system made above.
                unsafe {
                    let source = IONotificationPortGetRunLoopSource(port);
                    CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopDefaultMode);
                    CFRunLoopRun();
                }
            }
        });
        took.recv().unwrap_or(false)
    }
}

/// The system calls these from threads of its own.
#[cfg(windows)]
mod system {
    use std::ffi::c_void;
    use std::io;
    use std::ptr::null_mut;
    use std::sync::mpsc::Sender;

    use windows_sys::Win32::NetworkManagement::IpHelper::{
        MIB_IPFORWARD_ROW2, MIB_IPINTERFACE_ROW, MIB_NOTIFICATION_TYPE, MIB_UNICASTIPADDRESS_ROW,
        NotifyIpInterfaceChange, NotifyRouteChange2, NotifyUnicastIpAddressChange,
    };
    use windows_sys::Win32::Networking::WinSock::AF_UNSPEC;
    use windows_sys::Win32::System::Power::{
        DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, PowerRegisterSuspendResumeNotification,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC};

    use super::News;

    /// # Safety
    /// `own` is the sender that `open` gave the system, which lives to the end.
    unsafe fn tell(own: *const c_void, news: News) {
        // SAFETY: as above; a sender may be used from any thread.
        let _ = unsafe { &*own.cast::<Sender<News>>() }.send(news);
    }

    unsafe extern "system" fn interface(own: *const c_void, _: *const MIB_IPINTERFACE_ROW, _: MIB_NOTIFICATION_TYPE) {
        // SAFETY: the system gives back what open gave it.
        unsafe { tell(own, News::Network) }
    }

    unsafe extern "system" fn address(
        own: *const c_void,
        _: *const MIB_UNICASTIPADDRESS_ROW,
        _: MIB_NOTIFICATION_TYPE,
    ) {
        // SAFETY: the system gives back what open gave it.
        unsafe { tell(own, News::Network) }
    }

    unsafe extern "system" fn route(own: *const c_void, _: *const MIB_IPFORWARD_ROW2, _: MIB_NOTIFICATION_TYPE) {
        // SAFETY: the system gives back what open gave it.
        unsafe { tell(own, News::Network) }
    }

    unsafe extern "system" fn power(own: *const c_void, what: u32, _: *const c_void) -> u32 {
        if what == PBT_APMRESUMEAUTOMATIC {
            // SAFETY: the system gives back what open gave it.
            unsafe { tell(own, News::Woke) }
        }
        0
    }

    pub(super) fn open(to: &Sender<News>) -> Vec<String> {
        // For the rest of the process, as the notifications are.
        let own: *mut Sender<News> = Box::leak(Box::new(to.clone()));
        let own: *mut c_void = own.cast();
        let (mut a, mut b, mut c, mut d) = (null_mut(), null_mut(), null_mut(), null_mut());
        // SAFETY: own lives to the end, the handles through the calls, and each
        // function is of the kind that its call takes.
        let network = unsafe {
            [
                ("NotifyIpInterfaceChange", NotifyIpInterfaceChange(AF_UNSPEC, Some(interface), own, 0, &raw mut a)),
                (
                    "NotifyUnicastIpAddressChange",
                    NotifyUnicastIpAddressChange(AF_UNSPEC, Some(address), own, 0, &raw mut b),
                ),
                ("NotifyRouteChange2", NotifyRouteChange2(AF_UNSPEC, Some(route), own, 0, &raw mut c)),
            ]
        };
        let asks = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(power), Context: own }));
        // SAFETY: with this flag the recipient is such a structure; it lives to the end.
        let slept = unsafe {
            let asks: *mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS = asks;
            PowerRegisterSuspendResumeNotification(DEVICE_NOTIFY_CALLBACK, asks.cast(), &raw mut d)
        };
        let all = network.into_iter().chain([("PowerRegisterSuspendResumeNotification", slept)]);
        let failed = all.filter(|(_, code)| *code != 0);
        failed.map(|(what, code)| format!("{what}: {}", io::Error::from_raw_os_error(code as i32))).collect()
    }
}

/// A phone's app says it itself, through its engine (`host.network`).
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "freebsd", windows)))]
mod system {
    use std::sync::mpsc::Sender;

    use super::News;

    pub(super) fn open(_: &Sender<News>) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::time::Duration;

    use super::*;

    fn at(name: &str, ip: &str) -> Place {
        let ip = ip.parse().unwrap();
        Place { addresses: BTreeSet::from([(name.to_owned(), ip)]), from: [Some(ip), None], ..Place::default() }
    }

    /// How many times each of `news` was told, when the computer was at each place.
    fn told(places: &[(News, Place)]) -> Vec<usize> {
        let (place, n, all) = (RefCell::new(at("w", "10.0.0.2")), Cell::new(0), RefCell::new(Vec::new()));
        let news = places.iter().map(|(news, is)| {
            all.borrow_mut().push(n.get());
            *place.borrow_mut() = is.clone();
            *news
        });
        let was = place.borrow().clone();
        tells(
            news,
            was,
            || place.borrow().clone(),
            || {
                n.set(n.get() + 1);
                true
            },
        );
        all.borrow_mut().push(n.get());
        all.into_inner().windows(2).map(|w| w[1] - w[0]).collect()
    }

    #[test]
    fn only_another_place_and_waking_count() {
        let (home, away) = (at("w", "10.0.0.2"), at("w", "10.9.0.2"));
        let behind = |gate: &str| Place { gateways: BTreeSet::from([("w".into(), gate.into())]), ..home.clone() };
        use News::{Network, Woke};
        assert_eq!(told(&[(Network, home.clone()), (Network, home.clone())]), [0, 0], "the same place");
        assert_eq!(told(&[(Network, away.clone()), (Network, away), (Network, home.clone())]), [1, 0, 1]);
        // No network, then one with the same address.
        assert_eq!(told(&[(Network, Place::default()), (Network, home.clone())]), [1, 1]);
        assert_eq!(told(&[(Network, behind("0100000A")), (Network, behind("FE00000A"))]), [1, 1]);
        assert_eq!(told(&[(Woke, home.clone()), (Woke, home)]), [1, 1], "it slept in one place");
    }

    /// Whoever listened is gone.
    #[test]
    fn ends_when_nobody_wants_it() {
        let n = Cell::new(0);
        let once = || {
            n.set(n.get() + 1);
            n.get() < 2
        };
        tells(std::iter::repeat(News::Woke), Place::default(), Place::default, once);
        assert_eq!(n.get(), 2);
    }

    #[test]
    fn the_ways_to_everywhere() {
        let routes = "Iface\tDestination\tGateway \tFlags\nw\t00000000\t0100A8C0\t0003\nw\t0000A8C0\t00000000\t0001\n";
        assert_eq!(gateways(routes), BTreeSet::from([("w".to_owned(), "0100A8C0".to_owned())]));
        assert!(gateways("").is_empty() && gateways("Iface\nw\n").is_empty());
        for (ip, is) in
            [("10.0.0.1", true), ("2001:db8::1", true), ("169.254.1.1", false), ("fe80::1", false), ("::1", false)]
        {
            assert_eq!(far(ip.parse().unwrap()), is, "{ip}");
        }
    }

    #[test]
    fn what_the_routing_socket_says() {
        // The length comes in the computer's own order and is not looked at.
        for (kind, counts) in
            [(0x1, true), (0x2, true), (0xc, true), (0xd, true), (0xe, true), (0x7, false), (0xb, false)]
        {
            assert_eq!(matters(&[92, 0, 5, kind, 0, 0]), counts, "{kind}");
            assert_eq!(matters(&[0, 92, 5, kind, 0, 0]), counts, "{kind}");
        }
        assert!(!matters(&[]) && !matters(&[4, 0, 5]));
    }

    /// The system lets it listen, and says nothing while nothing happens.
    #[test]
    fn this_system_opens() {
        let (tell, news) = mpsc::channel();
        assert_eq!(open(&tell), Vec::<String>::new());
        assert_eq!(Place::now(), Place::now());
        assert_ne!(news.recv_timeout(Duration::from_millis(300)), Ok(News::Woke));
    }
}
