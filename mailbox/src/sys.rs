// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the server asks of the system beside files and sockets: a clock that
//! runs on while the machine sleeps, a wait for many sockets at once, the
//! number of files that may be open, and the signals that stop it.

use std::io::{self, Read, Write};
use std::time::Duration;

/// The time since boot, the time asleep included, whatever the date does.
#[cfg(unix)]
pub fn since_boot() -> Duration {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let clock = libc::CLOCK_BOOTTIME;
    // macOS counts the sleep in CLOCK_MONOTONIC, FreeBSD does not sleep a server.
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    let clock = libc::CLOCK_MONOTONIC;
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime writes the timespec it is given.
    unsafe { libc::clock_gettime(clock, &mut ts) };
    Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32)
}

#[cfg(windows)]
pub fn since_boot() -> Duration {
    // SAFETY: GetTickCount64 has no preconditions.
    Duration::from_millis(unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() })
}

#[cfg(unix)]
mod os {
    use super::*;
    use std::os::fd::AsRawFd;
    pub use std::os::unix::net::UnixStream as Pair;

    pub type PollFd = libc::pollfd;

    /// Asks poll about a socket: whether it can be read, and written too.
    pub fn watch(s: &impl AsRawFd, read: bool, write: bool) -> PollFd {
        let events = if read { libc::POLLIN } else { 0 } | if write { libc::POLLOUT } else { 0 };
        PollFd { fd: s.as_raw_fd(), events, revents: 0 }
    }

    /// Whether poll found it readable, an error and its end included, and
    /// writable.
    pub fn ready(f: &PollFd) -> (bool, bool) {
        (f.revents & !libc::POLLOUT != 0, f.revents & libc::POLLOUT != 0)
    }

    pub fn poll_ms(fds: &mut [PollFd], ms: i32) -> io::Result<()> {
        // SAFETY: fds is a slice of that many pollfd.
        if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, ms) } >= 0 {
            return Ok(());
        }
        Err(io::Error::last_os_error())
    }

    pub fn pair() -> io::Result<(Pair, Pair)> {
        Pair::pair()
    }
}

#[cfg(windows)]
mod os {
    use super::*;
    use std::net::{TcpListener, TcpStream};
    use std::os::windows::io::AsRawSocket;
    use windows_sys::Win32::Networking::WinSock as ws;

    pub type Pair = TcpStream;
    pub type PollFd = ws::WSAPOLLFD;

    pub fn watch(s: &impl AsRawSocket, read: bool, write: bool) -> PollFd {
        let events = if read { ws::POLLRDNORM } else { 0 } | if write { ws::POLLWRNORM } else { 0 };
        PollFd { fd: s.as_raw_socket() as ws::SOCKET, events, revents: 0 }
    }

    pub fn ready(f: &PollFd) -> (bool, bool) {
        (f.revents & !ws::POLLWRNORM != 0, f.revents & ws::POLLWRNORM != 0)
    }

    pub fn poll_ms(fds: &mut [PollFd], ms: i32) -> io::Result<()> {
        // SAFETY: fds is a slice of that many WSAPOLLFD.
        if unsafe { ws::WSAPoll(fds.as_mut_ptr(), fds.len() as u32, ms) } >= 0 {
            return Ok(());
        }
        // SAFETY: WSAGetLastError has no preconditions.
        Err(io::Error::from_raw_os_error(unsafe { ws::WSAGetLastError() }))
    }

    /// Two connected ends over loopback, since Windows has no socketpair.
    /// Another program could connect in between, so the ends must know each
    /// other.
    pub fn pair() -> io::Result<(Pair, Pair)> {
        let l = TcpListener::bind(("127.0.0.1", 0))?;
        let a = TcpStream::connect(l.local_addr()?)?;
        loop {
            let (b, from) = l.accept()?;
            if from == a.local_addr()? {
                return Ok((a, b));
            }
        }
    }
}

pub use os::{PollFd, ready, watch};

/// Waits until something happens to one of the sockets, or for that long.
pub fn poll(fds: &mut [PollFd], wait: Duration) -> io::Result<()> {
    // A part of a millisecond is one, or a wait of nothing would spin.
    let ms = i32::try_from(wait.as_nanos().div_ceil(1_000_000)).unwrap_or(i32::MAX);
    match os::poll_ms(fds, ms) {
        Err(e) if e.kind() == io::ErrorKind::Interrupted => {
            fds.iter_mut().for_each(|f| f.revents = 0);
            Ok(())
        }
        r => r,
    }
}

/// Wakes a thread that waits in poll.
pub struct Waker {
    here: os::Pair,
    there: os::Pair,
}

impl Waker {
    pub fn new() -> io::Result<Waker> {
        let (here, there) = os::pair()?;
        here.set_nonblocking(true)?;
        there.set_nonblocking(true)?;
        Ok(Waker { here, there })
    }

    pub fn wake(&self) {
        // When it is full, the thread is awake already.
        let _ = (&self.there).write(&[1]);
    }

    /// What to watch for reading.
    pub fn socket(&self) -> &os::Pair {
        &self.here
    }

    /// Takes the wakes there are; what they were for is looked at after it.
    pub fn clear(&self) {
        let mut b = [0u8; 256];
        while matches!((&self.here).read(&mut b), Ok(n) if n == b.len()) {}
    }
}

/// Lets the process open as many files as it may, and returns how many.
#[cfg(unix)]
pub fn open_files() -> u64 {
    let mut r = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: both calls take a valid rlimit.
    unsafe {
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut r) != 0 {
            return 1024;
        }
        // macOS refuses more than this, whatever the hard limit says.
        let most = if cfg!(target_os = "macos") { r.rlim_max.min(10_240) } else { r.rlim_max };
        let more = libc::rlimit { rlim_cur: most, rlim_max: r.rlim_max };
        if libc::setrlimit(libc::RLIMIT_NOFILE, &more) == 0 {
            r.rlim_cur = most;
        }
    }
    number(r.rlim_cur)
}

/// A count of the system, whose type is not the same everywhere.
#[cfg(unix)]
fn number(n: impl TryInto<u64>) -> u64 {
    n.try_into().unwrap_or(u64::MAX)
}

/// Windows has no such limit for sockets.
#[cfg(windows)]
pub fn open_files() -> u64 {
    u64::MAX
}

/// Waits until the system asks the program to stop.
#[cfg(unix)]
pub fn wait_for_stop() {
    use std::sync::atomic::{AtomicI32, Ordering};
    static PIPE: AtomicI32 = AtomicI32::new(-1);
    extern "C" fn on_signal(_: libc::c_int) {
        // SAFETY: write is safe in a signal handler; the pipe stays open.
        unsafe { libc::write(PIPE.load(Ordering::SeqCst), [1u8].as_ptr().cast(), 1) };
    }
    let mut ends = [0; 2];
    // SAFETY: pipe fills the two ends; the handler only writes to one.
    unsafe {
        if libc::pipe(ends.as_mut_ptr()) != 0 {
            return;
        }
        PIPE.store(ends[1], Ordering::SeqCst);
        for s in [libc::SIGTERM, libc::SIGINT] {
            libc::signal(s, on_signal as *const () as libc::sighandler_t);
        }
        let mut b = [0u8; 1];
        while libc::read(ends[0], b.as_mut_ptr().cast(), 1) < 0
            && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted
        {}
    }
}

/// Windows ends the program without asking; what is on the disk is whole at
/// every moment.
#[cfg(windows)]
pub fn wait_for_stop() {
    loop {
        std::thread::park();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_waker_wakes() {
        let w = Waker::new().unwrap();
        let mut fds = [watch(w.socket(), true, false)];
        poll(&mut fds, Duration::ZERO).unwrap();
        assert_eq!(ready(&fds[0]), (false, false));
        (0..600).for_each(|_| w.wake());
        poll(&mut fds, Duration::from_secs(60)).unwrap();
        assert_eq!(ready(&fds[0]), (true, false));
        w.clear();
        let mut fds = [watch(w.socket(), true, true)];
        poll(&mut fds, Duration::from_secs(60)).unwrap();
        assert_eq!(ready(&fds[0]), (false, true));
    }

    #[test]
    fn the_system_says_how_many_files() {
        assert!(open_files() >= 256);
    }
}
