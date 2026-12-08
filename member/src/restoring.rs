// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device in no group restores a group with its recovery key and becomes
//! its root (`cbb recovery` in no group, the apps' "Restore a group";
//! docs/protocol.md, section 6, "Restoring with the recovery key"). It
//! makes its member key, finds a member of the group on the local network by mDNS (by the
//! sheet's Group ID when its QR code names one, else any member), dials it
//! and proves the group's recovery key (`cbb_core::join::restore`). The
//! member sends the whole set; this device checks it against both halves of
//! the recovery key, makes its root key, writes the change of root with its
//! own device record signed by the new root, and sends it. Once the member
//! kept it, the set is saved here; the service then starts in the group as
//! its root. The recovery key is never kept.

use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use cbb_core::identity::ExternalKey;
use cbb_core::join::restore;
use cbb_core::join::welcome::{Assembly, Refusal};
use cbb_core::records::body::{CAP_HUB, Device, RIGHT_HUB, RIGHT_READ, RIGHT_SECRETS, RIGHT_SEND};
use cbb_core::records::{GroupId, Key, Recovery};
use cbb_core::tls::bykey;

use crate::error::{Error, Result};
use crate::own::Own;
use crate::tls;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// How long this device waits for each of the member's answers.
const STEP_TIMEOUT: Duration = Duration::from_secs(60);

/// What a restoring device says of itself in its own record.
pub struct Me<'a> {
    pub name: &'a str,
    pub os: u64,
    pub caps: u64,
    pub role: u64,
}

/// The recovery key as the person gave it: the sheet's secret, and the
/// Group ID when its QR code named one.
pub struct Sheet {
    pub secret: cbb_core::secret::Zeroizing<[u8; 32]>,
    pub group: Option<GroupId>,
}

impl Sheet {
    /// The sheet's QR code or typed text.
    pub fn read(text: &str) -> Result<Sheet> {
        let r = cbb_core::sheet::read(text).map_err(|r| Error::msg(r.message()))?;
        Ok(Sheet { secret: r.secret, group: r.group })
    }
}

/// What the restore gave: the group's ID and how many devices it holds.
#[derive(Debug)]
pub struct Restored {
    pub group: GroupId,
    pub devices: usize,
}

/// The keys a restoring device brings: its member key for TLS and its
/// record, where it keeps them (the record's store word), and how its new
/// root key is made once the set checks.
pub struct Keys<'a> {
    pub tls: bykey::OwnKey,
    pub member: Key,
    pub store: u64,
    pub root: &'a dyn Fn() -> Result<Arc<dyn ExternalKey>>,
}

/// Restores the group of `sheet` into dir, which holds no group: from the
/// member at `at`, or from the first member of the group mDNS finds. A
/// computer's keys, made in dir.
pub fn restore(dir: &Path, sheet: &Sheet, me: &Me<'_>, at: Option<SocketAddr>) -> Result<Restored> {
    std::fs::create_dir_all(dir).map_err(|e| Error::with(cbb_core::en!("cannot make {}", dir.display()), e))?;
    let own = std::cell::RefCell::new(Own::load(dir)?);
    let make = || own.borrow_mut().make(dir, crate::own::Which::Root);
    let keys = {
        let o = own.borrow();
        Keys { tls: o.tls_key()?, member: o.member_key(), store: crate::own::store_word(&o), root: &make }
    };
    let members = match at {
        Some(a) => vec![vec![a]],
        None => members_of(sheet)?,
    };
    restore_from(dir, sheet, me, &members, &keys)
}

/// The members of the sheet's group that mDNS finds on the local network, by its tag
/// when the sheet names the group.
pub fn members_of(sheet: &Sheet) -> Result<Vec<Vec<SocketAddr>>> {
    let tag = sheet.group.as_ref().map(|g| cbb_core::bytes::hex(&g.0[..8]));
    let found = crate::discovery::find_members(crate::discovery::PAIRING_BROWSE, tag.as_deref())?;
    if found.is_empty() {
        return Err(Error::msg(cbb_core::en!(
            "no device of the group found on this network: turn one on on the local network, on the same network as this device"
        )));
    }
    Ok(found)
}

/// Restores the group of `sheet` into dir from the first of `members` (each
/// one's addresses) that is of the group, with `keys`.
pub fn restore_from(
    dir: &Path,
    sheet: &Sheet,
    me: &Me<'_>,
    members: &[Vec<SocketAddr>],
    keys: &Keys<'_>,
) -> Result<Restored> {
    let local = crate::set::local_key(dir)?;
    if crate::set::load(dir, &local)?.is_some() {
        return Err(Error::msg(cbb_core::en!(
            "this device is in a group already: move that group here in its settings (cbb recovery there)"
        )));
    }
    let (k1, k2) = crate::writers::recovery_keys(&sheet.secret)?;
    let recovery = Recovery { k1: Key::es256(k1.public()), k2: k2.key() };
    let mut last = None;
    for addrs in members {
        for a in addrs {
            match TcpStream::connect_timeout(a, CONNECT_TIMEOUT) {
                Ok(sock) => match over(dir, sock, sheet, &recovery, (&k1, &k2), me, keys) {
                    Ok(r) => return Ok(r),
                    // Another group's member: the next one.
                    Err(e) => last = Some(e),
                },
                Err(e) => last = Some(Error::with(cbb_core::en!("cannot reach {}", a), e)),
            }
        }
    }
    Err(last.unwrap_or_else(|| Error::msg(cbb_core::en!("no device of the group answered"))))
}

/// The restore over a connection made to a member.
fn over(
    dir: &Path,
    sock: TcpStream,
    sheet: &Sheet,
    recovery: &Recovery,
    (k1, k2): (&cbb_core::identity::FileKey, &cbb_core::records::pq::PqKey),
    me: &Me<'_>,
    keys: &Keys<'_>,
) -> Result<Restored> {
    let cfg = bykey::client(&keys.tls, None, bykey::any_key(), cbb_core::alpn::MEMBER, &tls::clock())?;
    sock.set_read_timeout(Some(STEP_TIMEOUT)).map_err(|e| Error::with(cbb_core::en!("cannot set the timeout"), e))?;
    let mut s = tls::Session::client(Arc::new(cfg), bykey::unsent_name())?;
    tls::handshake(&mut s, &sock, "the handshake with the member failed")?;
    let member =
        bykey::peer_key(s.peer_certificates()).ok_or_else(|| Error::msg(cbb_core::en!("the member showed no key")))?;
    let member_hash = Key::es256(member.to_vec()).hash();
    let mut stream = tls::Stream::new(s, sock);
    crate::join::send(&mut stream, &restore::ask(k1, &keys.member.hash(), &member_hash)?)?;
    let now = || crate::uptime::wall_ms().max(0) as u64;
    let f = crate::join::read(&mut stream, cbb_core::format::frame::LIMIT_MEMBER)
        .map_err(|e| e.context(cbb_core::en!("the member did not give the group's records: it is another group's")))?;
    let w = restore::read_set(&f[4..]).map_err(|r| Error::msg(cbb_core::en!("the member's answer breaks {}", r)))?;
    let mut a = Assembly::new(w, now()).map_err(|r| Error::msg(cbb_core::en!("the member's answer breaks {}", r)))?;
    while a.due() > 0 {
        let f = crate::join::read(&mut stream, cbb_core::format::frame::LIMIT_MEMBER)?;
        a.take(&f, now()).map_err(|r| Error::msg(cbb_core::en!("the member's records break {}", r)))?;
    }
    let w = a.finish().map_err(|r| Error::msg(cbb_core::en!("the member's records break {}", r)))?;
    let (mut set, st) = w.check_restore(recovery, sheet.group.as_ref()).map_err(|r| {
        Error::msg(match r {
            Refusal::OtherGroup => cbb_core::en!("the member is of another group"),
            Refusal::Stopped => cbb_core::en!("the group is stopped: its main device decides first"),
            _ => cbb_core::en!("the group's records from the member do not check"),
        })
    })?;
    // This device's own record, signed by its new root key in the change.
    let mut d = Device::new(keys.member.clone(), me.name, me.role);
    d.os = me.os;
    d.caps = me.caps;
    d.store = keys.store;
    d.rights = RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS | if me.caps & CAP_HUB != 0 { RIGHT_HUB } else { 0 };
    d.holds_root = true;
    let root = (keys.root)()?;
    let written = set
        .write_change(&st, k1, k2, &*root, d, &[], false, now())
        .map_err(|e| Error::msg(cbb_core::en!("cannot make this device the group's root: {}", e)))?;
    let mut records = vec![&written.record];
    records.extend(written.first.iter());
    let list = written.list.encode();
    let part = cbb_core::records::sync::Part { records, lists: vec![list.as_slice()] };
    crate::join::send(&mut stream, &cbb_core::join::welcome::part_message(&part))?;
    let f = crate::join::read(&mut stream, cbb_core::format::frame::LIMIT_PAIRING)
        .map_err(|e| e.context(cbb_core::en!("the member did not keep the change of root")))?;
    if !restore::is_done(&f[4..]) {
        return Err(Error::msg(cbb_core::en!("the member did not keep the change of root")));
    }
    let local = crate::set::local_key(dir)?;
    crate::set::save(dir, &set, &local)?;
    // Everything is on from the start, as on a device that joined (D-152).
    crate::joined::allow_all_logged(dir, &|s| eprintln!("{s}"));
    let st = set.state();
    Ok(Restored { group: st.group, devices: st.devices.len() })
}

#[cfg(test)]
mod tests;
