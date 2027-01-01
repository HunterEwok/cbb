// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Descriptors shared with other programs: those that come and go beside the
//! bytes of a socket, as Wayland, D-Bus and ei send them, and the pipes that
//! a clipboard's data goes through, which the program at the other end may
//! never close.

use std::collections::VecDeque;
use std::io::{Error, ErrorKind, IoSlice, IoSliceMut, Result};
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::Errno;
use rustix::net::{
    RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SendAncillaryBuffer, SendAncillaryMessage, SendFlags,
    recvmsg, sendmsg,
};

/// The most descriptors that go or come at a time.
const MOST: usize = 253; // the kernel's own limit

/// Sends all the bytes, the descriptors beside the first of them.
pub fn send(c: &UnixStream, mut bytes: &[u8], fds: &[BorrowedFd]) -> Result<()> {
    if fds.len() > MOST {
        return Err(Error::new(ErrorKind::InvalidInput, "too many descriptors for one message"));
    }
    let mut space = vec![MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(fds.len()))];
    let mut beside = SendAncillaryBuffer::new(&mut space);
    if !fds.is_empty() {
        beside.push(SendAncillaryMessage::ScmRights(fds));
    }
    while !bytes.is_empty() {
        match sendmsg(c, &[IoSlice::new(bytes)], &mut beside, SendFlags::NOSIGNAL) {
            Ok(n) => {
                bytes = &bytes[n..];
                beside.clear();
            }
            Err(Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

/// Reads what came, at most buf, and puts the descriptors beside it into fds;
/// 0 when the other end closed.
pub fn receive(c: &UnixStream, buf: &mut [u8], fds: &mut VecDeque<OwnedFd>) -> Result<usize> {
    let mut space = vec![MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(MOST))];
    loop {
        let mut beside = RecvAncillaryBuffer::new(&mut space);
        match recvmsg(c, &mut [IoSliceMut::new(buf)], &mut beside, RecvFlags::CMSG_CLOEXEC) {
            Ok(r) => {
                for m in beside.drain() {
                    if let RecvAncillaryMessage::ScmRights(came) = m {
                        fds.extend(came);
                    }
                }
                return Ok(r.bytes);
            }
            Err(Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
}

/// Waits until fd is ready for what, or has ended, at most until.
fn ready(fd: BorrowedFd, what: PollFlags, until: Instant) -> Result<()> {
    loop {
        let left = until.saturating_duration_since(Instant::now());
        let wait = Timespec::try_from(left).map_err(|_| Error::from(ErrorKind::InvalidInput))?;
        match poll(&mut [PollFd::from_borrowed_fd(fd, what)], Some(&wait)) {
            Ok(0) => return Err(Error::new(ErrorKind::TimedOut, "the other program took too long")),
            Ok(_) => return Ok(()),
            Err(Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
}

/// Reads fd to its end within time, or limit and one byte more.
pub fn read_all(fd: &OwnedFd, limit: usize, time: Duration) -> Result<Vec<u8>> {
    let until = Instant::now() + time;
    let mut data = Vec::new();
    let mut buf = vec![0; 64 << 10];
    while data.len() <= limit {
        ready(fd.as_fd(), PollFlags::IN, until)?;
        match rustix::io::read(fd, &mut buf[..]) {
            Ok(0) => break,
            Ok(n) => data.extend_from_slice(&buf[..n.min(limit + 1 - data.len())]),
            Err(Errno::INTR | Errno::AGAIN) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(data)
}

/// Writes data to fd within time.
pub fn write_all(fd: &OwnedFd, mut data: &[u8], time: Duration) -> Result<()> {
    let until = Instant::now() + time;
    fcntl_setfl(fd, fcntl_getfl(fd)? | OFlags::NONBLOCK)?; // a write may not wait beyond the time
    while !data.is_empty() {
        ready(fd.as_fd(), PollFlags::OUT, until)?;
        match rustix::io::write(fd, data) {
            Ok(n) => data = &data[n..],
            Err(Errno::INTR | Errno::AGAIN) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
