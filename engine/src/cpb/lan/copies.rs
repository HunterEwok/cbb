// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The copy of the group for a device outside it (docs/bus-owner.md, "The copy
//! of the group"): whoever has the recovery key asks every device with CBB on
//! the local network for it, at the port of the group.
//!
//! On a TLS connection of its own the one who asks sends the name of the
//! recovery key, and gets what only that key opens, or nothing at all
//! ([`group_copy`](cbb_core::bus::group_copy)).

use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use cbb_core::bus::clip::Times;
use cbb_core::bus::group_copy::{Answered, EXPORTER, Held, MAX_COPY, NAME, Opens};
use cbb_core::bus::settings::Settings;
use cbb_core::error::{Context, Error, Result};
use cbb_core::tls::{self, Session};

use super::{HANDSHAKE, Lan, plain, shake, throw_away, tls_clock};
use crate::cpb::lock;

/// What the two ends of such a connection speak, as ALPN names it.
pub(super) const COPIES: &[u8] = b"cbb-copy/1";
/// How long the one who asks waits for a connection, for its TLS, for the
/// next bytes, and for all of the answer.
const CONNECT: Duration = Duration::from_secs(3);
const TLS: Duration = Duration::from_secs(5);
const SILENCE: Duration = Duration::from_secs(5);
const WHOLE: Duration = Duration::from_secs(20);
/// What is around the copy in an answer at most: the settings, and the seal.
const AROUND: usize = 4 << 20;
/// What the limit of the answers is counted in.
const MINUTE: Duration = Duration::from_secs(60);
/// What is encrypted at once.
const PIECE: usize = 64 << 10;

/// What a device of the group answers with.
#[derive(Clone)]
pub struct Gives {
    pub copy: Arc<Held>,
    /// The name of this device in the group.
    pub name: String,
    /// The state of the group that it knows.
    pub state: (u16, u32),
    /// The settings that this device has.
    pub settings: Settings,
}

/// When this device answered lately, and whether it does now.
#[derive(Default)]
pub(super) struct Given {
    busy: bool,
    at: Vec<Instant>,
}

impl Given {
    /// Whether one more may have an answer at `now`: one at a time, and `most`
    /// in a minute. The caller says when it is done.
    fn begins(&mut self, now: Instant, most: usize) -> bool {
        self.at.retain(|at| now.saturating_duration_since(*at) < MINUTE);
        let may = !self.busy && self.at.len() < most;
        if may {
            self.busy = true;
            self.at.push(now);
        }
        may
    }
}

/// A connection as one stream of bytes.
struct Talk<'a> {
    session: Session,
    sock: &'a TcpStream,
    until: Instant,
}

impl Talk<'_> {
    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        let what = "the answer does not go out";
        for piece in bytes.chunks(PIECE) {
            self.session.write(piece)?;
            self.sock.write_all(&self.session.take_outgoing()).context(what)?;
            if Instant::now() >= self.until {
                return Err(Error::with(what, io::Error::from(io::ErrorKind::TimedOut)));
            }
        }
        Ok(())
    }

    fn read(&mut self, length: usize) -> Result<Vec<u8>> {
        let what = "the answer does not come";
        let (mut bytes, mut sealed) = (Vec::new(), vec![0; PIECE]);
        loop {
            let mut part = [0; 4 << 10];
            while bytes.len() < length {
                let room = part.len().min(length - bytes.len());
                match self.session.read(part.get_mut(..room).unwrap_or_default()) {
                    0 => break,
                    n => bytes.extend_from_slice(part.get(..n).unwrap_or_default()),
                }
            }
            if bytes.len() == length {
                return Ok(bytes);
            }
            let left = self.until.saturating_duration_since(Instant::now()).min(SILENCE);
            self.sock.set_read_timeout(Some(left.max(Duration::from_millis(1)))).context(what)?;
            let n = match self.sock.read(&mut sealed) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                _ if Instant::now() >= self.until => Err(io::ErrorKind::TimedOut.into()),
                Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
                read => read,
            };
            self.session.feed(sealed.get(..n.context(what)?).unwrap_or_default())?;
        }
    }

    /// Says the end of what this side sends.
    fn close(mut self) -> Result<()> {
        self.session.close()?;
        self.sock.write_all(&self.session.take_outgoing()).context("the answer does not go out")
    }
}

impl Lan {
    /// What this device answers who asks for the copy of its group; None: it
    /// has none, or gives it no more.
    pub fn gives(&self, gives: Option<Gives>) {
        *lock(&self.0.gives) = gives;
    }

    /// Answers the one at `at`, whose TLS is up. One who does not know the
    /// name of the recovery key hears nothing.
    pub(super) fn give(&self, mut session: Session, sock: &TcpStream, at: SocketAddr) -> Result<()> {
        let exported = session.exported(EXPORTER).ok_or_else(|| Error::msg("the TLS connection gave no exporter"))?;
        let mut talk = Talk { session, sock, until: Instant::now() + HANDSHAKE };
        let name = <[u8; NAME]>::try_from(talk.read(NAME)?).unwrap_or_default();
        let gives = lock(&self.0.gives).clone();
        let at = plain(at.ip());
        let Some(gives) = gives.filter(|g| g.copy.knows(&name)) else {
            self.log_once(&cbb_core::said!("{} asked for the copy of another group", at));
            return Ok(());
        };
        if !lock(&self.0.given).begins(Instant::now(), Times::default().copies) {
            self.log_once(&cbb_core::said!("{} asks for the copy of the group, as others did just now: no answer", at));
            return Ok(());
        }
        let done = self.answer(talk, &gives, &name, &exported, at);
        lock(&self.0.given).busy = false;
        done
    }

    fn answer(
        &self,
        mut talk: Talk<'_>,
        gives: &Gives,
        name: &[u8; NAME],
        exported: &[u8; 32],
        at: IpAddr,
    ) -> Result<()> {
        let answer = gives.copy.answer(name, exported, &gives.name, gives.state, &gives.settings)?.unwrap_or_default();
        self.log(&cbb_core::said!(
            "{} asked for the copy of the group: {} bytes, which the recovery key opens",
            at,
            answer.len()
        ));
        talk.until = Instant::now() + WHOLE;
        talk.write(&u32::try_from(answer.len()).unwrap_or_default().to_be_bytes())?;
        talk.write(&answer)?;
        talk.close()
    }
}

/// Asks the device at `at` for the copy that `opens` opens. None: it is of
/// another group, or keeps none.
pub fn ask(at: SocketAddr, opens: &Opens) -> Result<Option<Answered>> {
    let sock = TcpStream::connect_timeout(&at, CONNECT).context("no connection")?;
    let (cert, key) = throw_away()?;
    let config = tls::client(&cert, &key, COPIES, &tls_clock())?;
    let mut session = Session::exporting_client(config, tls::server_name())?;
    shake(&mut session, &sock, TLS)?;
    let exported = session.exported(EXPORTER).ok_or_else(|| Error::msg("the TLS connection gave no exporter"))?;
    let mut talk = Talk { session, sock: &sock, until: Instant::now() + WHOLE };
    talk.write(&opens.name())?;
    // One of another group closes the connection.
    let Ok(length) = talk.read(4) else { return Ok(None) };
    let length = length.iter().fold(0usize, |n, b| n << 8 | usize::from(*b));
    if length > MAX_COPY + AROUND {
        return Err(Error::msg("the answer is too long"));
    }
    let answer = talk.read(length)?;
    let answered = opens.answered(&exported, &answer);
    answered.map(Some).ok_or_else(|| Error::msg("this recovery key does not open the answer"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_answers_one_at_a_time_and_so_many_in_a_minute() {
        let (mut given, start) = (Given::default(), Instant::now());
        assert!(given.begins(start, 3) && !given.begins(start, 3), "one at a time");
        for n in 1..3 {
            given.busy = false;
            assert!(given.begins(start + Duration::from_secs(n), 3));
        }
        given.busy = false;
        assert!(!given.begins(start + MINUTE - Duration::from_millis(1), 3));
        assert!(given.begins(start + MINUTE, 3) && !given.busy.then(|| given.begins(start + MINUTE, 9)).unwrap());
    }
}
