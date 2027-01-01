// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Unix sockets that carry descriptors beside their bytes, as Wayland and
//! D-Bus have them.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// The most descriptors that one message here carries.
const MOST: usize = 28;

/// Room for a control message with MOST descriptors, aligned as it must be.
type Control = [u64; 32];

/// Writes data with the descriptors beside its first byte.
pub fn send(to: &UnixStream, data: &[u8], fds: &[RawFd]) -> io::Result<()> {
    if fds.is_empty() {
        return (&mut &*to).write_all(data);
    }
    assert!(fds.len() <= MOST);
    let mut control: Control = [0; 32];
    let bytes = size_of_val(fds);
    let mut iov = libc::iovec { iov_base: data.as_ptr().cast_mut().cast(), iov_len: data.len() };
    // SAFETY: a msghdr of zeros is valid; its pointers are then set to iov and
    // control, which outlive the call, with their true sizes, and the one
    // control message, which has room there, is written within it.
    let n = unsafe {
        let mut m: libc::msghdr = std::mem::zeroed();
        m.msg_iov = &raw mut iov;
        m.msg_iovlen = 1;
        m.msg_control = control.as_mut_ptr().cast();
        m.msg_controllen = libc::CMSG_SPACE(bytes as u32) as _;
        let c = libc::CMSG_FIRSTHDR(&raw const m);
        (*c).cmsg_level = libc::SOL_SOCKET;
        (*c).cmsg_type = libc::SCM_RIGHTS;
        (*c).cmsg_len = libc::CMSG_LEN(bytes as u32) as _;
        std::ptr::copy_nonoverlapping(fds.as_ptr().cast::<u8>(), libc::CMSG_DATA(c), bytes);
        libc::sendmsg(to.as_raw_fd(), &raw const m, 0)
    };
    let n = usize::try_from(n).map_err(|_| io::Error::last_os_error())?;
    (&mut &*to).write_all(&data[n..])
}

/// The bytes of a socket, and the descriptors that came beside them.
pub struct Incoming {
    from: UnixStream,
    buf: VecDeque<u8>,
    pub fds: VecDeque<OwnedFd>,
}

impl Incoming {
    pub fn new(from: UnixStream) -> Incoming {
        Incoming { from, buf: VecDeque::new(), fds: VecDeque::new() }
    }

    /// Reads exactly n bytes; None at the end of the stream.
    pub fn take(&mut self, n: usize) -> Option<Vec<u8>> {
        while self.buf.len() < n {
            if !self.more() {
                return None;
            }
        }
        Some(self.buf.drain(..n).collect())
    }

    /// Reads up to and with the byte end.
    pub fn until(&mut self, end: u8) -> Option<Vec<u8>> {
        loop {
            if let Some(at) = self.buf.iter().position(|b| *b == end) {
                return self.take(at + 1);
            }
            if !self.more() {
                return None;
            }
        }
    }

    fn more(&mut self) -> bool {
        let mut data = [0u8; 4096];
        let mut control: Control = [0; 32];
        let mut iov = libc::iovec { iov_base: data.as_mut_ptr().cast(), iov_len: data.len() };
        // SAFETY: as in send; the kernel writes at most the sizes given, and
        // each descriptor that it put in a control message is this process's
        // new one, which nothing else owns.
        unsafe {
            let mut m: libc::msghdr = std::mem::zeroed();
            m.msg_iov = &raw mut iov;
            m.msg_iovlen = 1;
            m.msg_control = control.as_mut_ptr().cast();
            m.msg_controllen = size_of::<Control>() as _;
            let n = libc::recvmsg(self.from.as_raw_fd(), &raw mut m, libc::MSG_CMSG_CLOEXEC);
            if n <= 0 {
                return false;
            }
            self.buf.extend(&data[..n as usize]);
            let mut c = libc::CMSG_FIRSTHDR(&raw const m);
            while !c.is_null() {
                if (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_RIGHTS {
                    let bytes = (*c).cmsg_len as usize - libc::CMSG_LEN(0) as usize;
                    for i in 0..bytes / size_of::<RawFd>() {
                        let fd = libc::CMSG_DATA(c).cast::<RawFd>().add(i).read_unaligned();
                        self.fds.push_back(OwnedFd::from_raw_fd(fd));
                    }
                }
                c = libc::CMSG_NXTHDR(&raw const m, c);
            }
        }
        true
    }
}

/// Everything that is written into the other end of a pipe or a socket,
/// within limit.
pub fn read_all(from: UnixStream, limit: Duration) -> io::Result<Vec<u8>> {
    from.set_read_timeout(Some(limit))?;
    let mut all = Vec::new();
    (&mut &from).read_to_end(&mut all)?;
    Ok(all)
}
