// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! AF_UNIX sockets on Windows, which Winsock has had since Windows 10 1803:
//! the control socket the Go clients, the tray app and the agent dial as
//! on the other systems. A connected socket is driven as std's TcpStream,
//! whose reads, writes, timeouts and duplication are Winsock's own calls
//! for any stream socket, except that a read first waits for the socket
//! to be readable, a second at a time (UnixStream::read).

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::os::windows::io::{AsRawSocket, FromRawSocket, RawSocket};
use std::path::Path;
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};

use windows_sys::Win32::Networking::WinSock as ws;

fn startup() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: data is valid for WSAStartup to write; the count it keeps
        // is never released, as std's own start is not either.
        let mut data: ws::WSADATA = unsafe { std::mem::zeroed() };
        unsafe { ws::WSAStartup(0x202, &mut data) };
    });
}

fn last_error() -> io::Error {
    // SAFETY: WSAGetLastError has no preconditions.
    io::Error::from_raw_os_error(unsafe { ws::WSAGetLastError() })
}

/// The address of path: its UTF-8 bytes, ended by a NUL, in sun_path.
fn address(path: &Path) -> io::Result<(ws::SOCKADDR_UN, i32)> {
    let bytes = path
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the socket's path is not UTF-8"))?
        .as_bytes();
    let mut a = ws::SOCKADDR_UN { sun_family: ws::AF_UNIX, sun_path: [0; 108] };
    if bytes.len() >= a.sun_path.len() || bytes.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the socket's path is too long"));
    }
    for (d, s) in a.sun_path.iter_mut().zip(bytes) {
        *d = *s as i8;
    }
    let len = std::mem::size_of::<ws::ADDRESS_FAMILY>() + bytes.len() + 1;
    Ok((a, len as i32))
}

/// A new AF_UNIX stream socket that child processes do not inherit.
fn socket() -> io::Result<ws::SOCKET> {
    startup();
    // SAFETY: no pointers are passed.
    let s = unsafe {
        ws::WSASocketW(
            ws::AF_UNIX as i32,
            ws::SOCK_STREAM,
            0,
            std::ptr::null(),
            0,
            ws::WSA_FLAG_OVERLAPPED | ws::WSA_FLAG_NO_HANDLE_INHERIT,
        )
    };
    if s == ws::INVALID_SOCKET { Err(last_error()) } else { Ok(s) }
}

fn close(s: ws::SOCKET) {
    // SAFETY: s is a socket this module opened and owns.
    unsafe { ws::closesocket(s) };
}

/// The process at the other end of an accepted connection, opened when it
/// was accepted. Its handle, kept while the connection lives, keeps Windows
/// from giving its ID to another process, so a lookup by that ID later
/// finds this process and no other.
#[derive(Debug)]
struct Peer {
    pid: u32,
    handle: windows_sys::Win32::Foundation::HANDLE,
}

// SAFETY: the handle is a process handle, which any thread may use; only
// Drop closes it.
unsafe impl Send for Peer {}
// SAFETY: as above; the handle is only read.
unsafe impl Sync for Peer {}

impl Peer {
    /// The process pid, opened, unless it has gone.
    fn open(pid: u32) -> Option<Peer> {
        use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        // SAFETY: no pointers are passed; the handle is checked and owned.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return None;
        }
        let p = Peer { pid, handle };
        p.running().then_some(p)
    }

    /// Whether the process still runs: one that ended no longer speaks on
    /// the connection, whoever it handed it to.
    fn running(&self) -> bool {
        use windows_sys::Win32::Foundation::STILL_ACTIVE;
        use windows_sys::Win32::System::Threading::GetExitCodeProcess;
        let mut code = 0u32;
        // SAFETY: the handle stays open while self lives; code is valid for
        // the call to write.
        (unsafe { GetExitCodeProcess(self.handle, &mut code) } != 0) && code == STILL_ACTIVE as u32
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        // SAFETY: the handle is this value's own, closed only here.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.handle) };
    }
}

/// The process ID at the other end of the socket s, from
/// SIO_AF_UNIX_GETPEERPID: the process that connected.
fn peer_pid_of(s: ws::SOCKET) -> Option<u32> {
    const SIO_AF_UNIX_GETPEERPID: u32 = 0x5800_0100;
    let (mut pid, mut n) = (0u32, 0u32);
    // SAFETY: pid is valid for 4 bytes, n for the count, and the caller
    // keeps the socket open.
    let r = unsafe {
        ws::WSAIoctl(
            s,
            SIO_AF_UNIX_GETPEERPID,
            std::ptr::null(),
            0,
            (&raw mut pid).cast(),
            4,
            &mut n,
            std::ptr::null_mut(),
            None,
        )
    };
    (r == 0 && pid != 0).then_some(pid)
}

/// How long a read waits for the socket to be readable before it asks
/// again. A receive on an AF_UNIX socket that started before the other end
/// closed may miss the close and wait for ever; a look asked again sees it.
const READ_POLL: Duration = Duration::from_secs(1);

/// A connection on an AF_UNIX socket, and on the accepting side the process
/// at its other end. The read timeout is kept here too, shared by every
/// copy of the connection as the socket's own is, since a read waits a
/// READ_POLL at a time and counts it itself.
#[derive(Debug)]
pub struct UnixStream(TcpStream, Option<Arc<Peer>>, Arc<Mutex<Option<Duration>>>);

/// Whether s became readable within wait: data, the end of the connection
/// or an error, so that a receive returns at once.
fn readable(s: &TcpStream, wait: Duration) -> io::Result<bool> {
    let mut fd = ws::WSAPOLLFD { fd: s.as_raw_socket() as ws::SOCKET, events: ws::POLLRDNORM, revents: 0 };
    let ms = wait.as_millis().clamp(1, i32::MAX as u128) as i32;
    // SAFETY: fd is one valid WSAPOLLFD.
    match unsafe { ws::WSAPoll(&mut fd, 1, ms) } {
        n if n > 0 => Ok(true),
        0 => Ok(false),
        _ => Err(last_error()),
    }
}

/// A read from s that waits for it to be readable a READ_POLL at a time,
/// and gives up as a receive would when the read timeout passes first.
fn read_waking(s: &TcpStream, timeout: &Mutex<Option<Duration>>, buf: &mut [u8]) -> io::Result<usize> {
    if buf.is_empty() {
        return Ok(0);
    }
    let start = Instant::now();
    loop {
        let limit = *timeout.lock().unwrap_or_else(|e| e.into_inner());
        let step = match limit {
            Some(d) => match d.checked_sub(start.elapsed()) {
                Some(left) if !left.is_zero() => left.min(READ_POLL),
                _ => return Err(io::Error::from_raw_os_error(ws::WSAETIMEDOUT)),
            },
            None => READ_POLL,
        };
        if readable(s, step)? {
            return (&*s).read(buf);
        }
    }
}

impl UnixStream {
    pub fn connect(path: impl AsRef<Path>) -> io::Result<UnixStream> {
        let (a, len) = address(path.as_ref())?;
        let s = socket()?;
        // SAFETY: a is a SOCKADDR_UN of len bytes.
        if unsafe { ws::connect(s, (&raw const a).cast(), len) } != 0 {
            let e = last_error();
            close(s);
            return Err(e);
        }
        // SAFETY: s is a connected socket nothing else owns.
        Ok(UnixStream::new(unsafe { TcpStream::from_raw_socket(s as RawSocket) }, None))
    }

    /// Two connected ends, as Unix's socketpair, which Windows lacks: a
    /// listener on a path of its own in the temporary folder takes the
    /// connection, and the path goes at once.
    pub fn pair() -> io::Result<(UnixStream, UnixStream)> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("cbb-pair-{}-{n}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let ln = UnixListener::bind(&path)?;
        let ends = UnixStream::connect(&path).and_then(|a| ln.accept().map(|(b, ())| (a, b)));
        let _ = std::fs::remove_file(&path);
        ends
    }

    fn new(s: TcpStream, peer: Option<Arc<Peer>>) -> UnixStream {
        UnixStream(s, peer, Arc::new(Mutex::new(None)))
    }

    pub fn try_clone(&self) -> io::Result<UnixStream> {
        self.0.try_clone().map(|s| UnixStream(s, self.1.clone(), self.2.clone()))
    }

    pub fn set_read_timeout(&self, d: Option<Duration>) -> io::Result<()> {
        self.0.set_read_timeout(d)?;
        *self.2.lock().unwrap_or_else(|e| e.into_inner()) = d;
        Ok(())
    }

    pub fn set_write_timeout(&self, d: Option<Duration>) -> io::Result<()> {
        self.0.set_write_timeout(d)
    }

    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        self.0.shutdown(how)
    }

    /// The process at the other end of an accepted connection: the one
    /// opened when it was accepted, while it still runs and the socket
    /// still names it. Its ID stays its own while the connection lives
    /// (Peer), so every lookup by it is of the process that connected.
    pub fn peer_pid(&self) -> Option<u32> {
        let p = self.1.as_ref()?;
        (peer_pid_of(self.0.as_raw_socket() as ws::SOCKET) == Some(p.pid) && p.running()).then_some(p.pid)
    }
}

impl Read for UnixStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        read_waking(&self.0, &self.2, buf)
    }
}

impl Read for &UnixStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        read_waking(&self.0, &self.2, buf)
    }
}

impl Write for UnixStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for &UnixStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&self.0).write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A listening AF_UNIX socket.
#[derive(Debug)]
pub struct UnixListener(ws::SOCKET);

impl UnixListener {
    pub fn bind(path: impl AsRef<Path>) -> io::Result<UnixListener> {
        let (a, len) = address(path.as_ref())?;
        let s = socket()?;
        // SAFETY: a is a SOCKADDR_UN of len bytes.
        if unsafe { ws::bind(s, (&raw const a).cast(), len) } != 0
            || unsafe { ws::listen(s, ws::SOMAXCONN as i32) } != 0
        {
            let e = last_error();
            close(s);
            return Err(e);
        }
        Ok(UnixListener(s))
    }

    pub fn accept(&self) -> io::Result<(UnixStream, ())> {
        // SAFETY: no address is asked for.
        let c = unsafe { ws::accept(self.0, std::ptr::null_mut(), std::ptr::null_mut()) };
        if c == ws::INVALID_SOCKET {
            return Err(last_error());
        }
        // SAFETY: c is a connected socket nothing else owns.
        let s = unsafe { TcpStream::from_raw_socket(c as RawSocket) };
        // The process that connected, opened now; one that is gone already
        // leaves the connection with no process, which nothing trusts.
        let peer = peer_pid_of(c).and_then(Peer::open).map(Arc::new);
        Ok((UnixStream::new(s, peer), ()))
    }

    pub fn incoming(&self) -> impl Iterator<Item = io::Result<UnixStream>> + '_ {
        std::iter::repeat_with(|| self.accept().map(|(s, _)| s))
    }
}

impl Drop for UnixListener {
    fn drop(&mut self) {
        close(self.0);
    }
}

/// Whether this process runs elevated: as an administrator past UAC, or as
/// the system or a service account in the administrators' group.
pub fn elevated() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let mut tok: HANDLE = std::ptr::null_mut();
    // SAFETY: tok is valid for OpenProcessToken to write, e and n for
    // GetTokenInformation, and the token is closed once read.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok) == 0 {
            return false;
        }
        let mut e = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut n = 0u32;
        let ok = GetTokenInformation(
            tok,
            TokenElevation,
            (&raw mut e).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut n,
        ) != 0;
        CloseHandle(tok);
        ok && e.TokenIsElevated != 0
    }
}

#[cfg(test)]
mod tests {
    use super::{UnixListener, UnixStream};
    use std::io::{ErrorKind, Read, Write};
    use std::time::Duration;

    /// A read sees what the other end wrote, and then its close.
    #[test]
    fn a_read_sees_the_data_and_then_the_close() {
        let (mut a, b) = UnixStream::pair().unwrap();
        let writer = std::thread::spawn(move || {
            let mut b = b;
            b.write_all(b"late").unwrap();
            drop(b);
        });
        let mut got = Vec::new();
        a.read_to_end(&mut got).unwrap();
        writer.join().unwrap();
        assert_eq!(got, b"late");
    }

    /// The read timeout still ends a read, on this copy or another one, and
    /// a timeout taken off lets the next read wait for data.
    #[test]
    fn the_read_timeout_ends_a_read_on_every_copy() {
        let (a, mut b) = UnixStream::pair().unwrap();
        let mut copy = a.try_clone().unwrap();
        a.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
        let mut buf = [0u8; 1];
        let e = copy.read(&mut buf).unwrap_err();
        assert!(matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock), "{e:?}");
        a.set_read_timeout(None).unwrap();
        b.write_all(b"x").unwrap();
        assert_eq!(copy.read(&mut buf).unwrap(), 1);
        assert_eq!(&buf, b"x");
    }

    /// The accepting side holds the process that connected, here this one;
    /// the connecting side holds none, and a copy of a connection holds the
    /// same process.
    #[test]
    fn an_accepted_connection_holds_its_process() {
        let path = std::env::temp_dir().join(format!("cbb-peer-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let ln = UnixListener::bind(&path).unwrap();
        let client = UnixStream::connect(&path).unwrap();
        let (served, ()) = ln.accept().unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(served.peer_pid(), Some(std::process::id()));
        assert_eq!(served.try_clone().unwrap().peer_pid(), Some(std::process::id()));
        assert_eq!(client.peer_pid(), None, "the connecting side trusts no process");
    }
}
