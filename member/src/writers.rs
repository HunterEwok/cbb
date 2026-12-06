// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The records a computer writes for the group as its root or one of its
//! admins, on the records of 0.6 (`cbb_core::records`): removing, freezing
//! and thawing a device, renaming it, the window for incoming copies, the
//! group's hubs and its settings. Each writer takes the set and the key
//! that signs and gives back the records it added, which the member keeps
//! and passes on (`Mesh::changed`).

use cbb_core::identity::ExternalKey;
use cbb_core::records::body::{CAP_HUB, Device, Kind, RIGHT_HUB, ROLE_MEMBER, Removal, Settings};
use cbb_core::records::eval::DeviceState;
use cbb_core::records::{DeviceId, Key, Record, RecordId, RecordSet, State};

use crate::error::{Error, Result};
use crate::own::Own;

/// The shortest prefix of a device ID in hex that names a device.
const MIN_PREFIX: usize = 4;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The key this device signs the group's records with: its root key while
/// it is the group's current root, else its admin key while a device of
/// the group that is not frozen holds it. None when it signs nothing.
pub fn signer<'a>(own: &'a Own, state: &State) -> Option<&'a dyn ExternalKey> {
    if let Some(root) = &own.root
        && state.roots.last() == Some(&Key::es256(root.public()).hash())
    {
        return Some(&**root);
    }
    let admin = own.admin.as_ref()?;
    let h = Key::es256(admin.public()).hash();
    state.devices.iter().any(|d| d.admin == Some(h) && !d.frozen).then_some(&**admin)
}

/// The device a person names: by its name (as written first, then in any
/// case), or by a prefix of its ID in hex of at least four digits; an error
/// when none or several fit.
pub fn find<'a>(state: &'a State, target: &str) -> Result<&'a DeviceState> {
    let t = target.trim();
    let mut by_name: Vec<&DeviceState> = state.devices.iter().filter(|d| d.name == t).collect();
    if by_name.is_empty() {
        by_name = state.devices.iter().filter(|d| d.name.eq_ignore_ascii_case(t)).collect();
    }
    let fits: Vec<&DeviceState> = if by_name.is_empty() && t.len() >= MIN_PREFIX {
        let lower = t.to_ascii_lowercase();
        state.devices.iter().filter(|d| hex(&d.id.0).starts_with(&lower)).collect()
    } else {
        by_name
    };
    match fits.as_slice() {
        [d] => Ok(d),
        [] => Err(Error::msg(cbb_core::en!("no device {} in the group; cbb status lists them", format!("{:?}", t)))),
        _ => Err(Error::msg(cbb_core::en!(
            "several devices fit {}; name one by its ID: {}",
            format!("{:?}", t),
            fits.iter().map(|d| hex(&d.id.0)).collect::<Vec<_>>().join(", ")
        ))),
    }
}

/// The device record that counts now for device id: the newest that the
/// state counts, as written.
fn device_record(set: &RecordSet, state: &State, id: &DeviceId) -> Option<Device> {
    set.ids()
        .filter(|rid| state.counting.contains(rid))
        .filter_map(|rid| set.get(rid))
        .filter_map(|r| match &r.body().kind {
            Kind::Device(d) if d.key.device_id() == *id => Some((r.body().time_ms, r.body().seq, (**d).clone())),
            _ => None,
        })
        .max_by_key(|(t, seq, _)| (*t, *seq))
        .map(|(_, _, d)| d)
}

/// The keys of a device that a removal or a freeze names: its member key,
/// and its admin key when it holds one.
pub fn keys_of(d: &DeviceState) -> Vec<cbb_core::records::KeyHash> {
    let mut keys = vec![d.key.hash()];
    keys.extend(d.admin);
    keys.sort();
    keys
}

/// The powers of the admin key signer as the records give them, or None
/// when it is the group's current root, which has every power.
fn admin_powers(st: &State, signer: &dyn ExternalKey) -> Option<u64> {
    let h = Key::es256(signer.public()).hash();
    if st.roots.last() == Some(&h) {
        return None;
    }
    Some(st.devices.iter().find(|d| d.admin == Some(h)).map_or(0, |d| d.powers))
}

/// Removes a device from the group: its keys count no more.
pub fn remove(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    target: &str,
    now_ms: u64,
) -> Result<(DeviceState, Vec<Record>)> {
    let st = set.state();
    let d = find(&st, target)?.clone();
    if Some(d.id) == st.root_device {
        return Err(Error::msg(cbb_core::en!(
            "{} holds the group's root, which is not removed: the root changes only with its recovery key (cbb recovery)",
            d.name
        )));
    }
    if d.admin.is_some()
        && admin_powers(&st, signer).is_some_and(|p| p & cbb_core::records::body::POWER_REMOVE_ADMINS == 0)
    {
        return Err(Error::msg(cbb_core::en!(
            "{} is an admin, and this device's admin rights, given before 0.7, do not remove admins: run cbb remove on the root computer",
            d.name
        )));
    }
    let keys = keys_of(&d);
    let out =
        if st.roots.last() == Some(&Key::es256(signer.public()).hash()) && keys.iter().any(|k| st.two_histories(k)) {
            set.write_removal(&st, signer, &keys, now_ms)
        } else {
            set.write_record(&st, signer, Kind::Revoke(Removal { keys, seen: Vec::new() }), now_ms)
        };
    Ok((d, out.map_err(|e| Error::msg(cbb_core::en!("cannot remove the device: {}", e)))?))
}

/// Removes every device but the root's own, as the group's root leaving
/// with others in the group does it (`cbb leave -force`, D-83): one
/// removal for each, as `remove` writes it. Only the group's current root
/// signs it. Gives the devices removed.
pub fn remove_all(set: &mut RecordSet, signer: &dyn ExternalKey, now_ms: u64) -> Result<Vec<DeviceState>> {
    let st = set.state();
    if st.roots.last() != Some(&Key::es256(signer.public()).hash()) {
        return Err(Error::msg("only the group's root removes every other device"));
    }
    let others: Vec<DeviceState> = st.devices.iter().filter(|d| Some(d.id) != st.root_device).cloned().collect();
    for d in &others {
        remove(set, signer, &hex(&d.id.0), now_ms)?;
    }
    Ok(others)
}

/// The names of the devices whose keys signed two histories: none when
/// the group has no fork to resolve.
pub fn two_histories(state: &State) -> Vec<String> {
    state.devices.iter().filter(|d| keys_of(d).iter().any(|k| state.two_histories(k))).map(|d| d.name.clone()).collect()
}

/// Voids both histories of every key that signed two (docs/protocol.md,
/// section 10, "Going on after two histories"): the root's `resolve`
/// naming the records of each key at the seq where it forked, so that the
/// key goes on from the record before them. Gives whose keys they were, by
/// device name (the first bytes of the key in hex when no device has it),
/// and what was written. Only the group's root resolves.
pub fn resolve(set: &mut RecordSet, signer: &dyn ExternalKey, now_ms: u64) -> Result<(Vec<String>, Vec<Record>)> {
    use cbb_core::records::eval::ConflictKind;
    let st = set.state();
    if st.roots.last() != Some(&Key::es256(signer.public()).hash()) {
        return Err(Error::msg(cbb_core::en!(
            "only the group's root resolves two histories: run cbb resolve on the root computer, or resolve them on the root phone"
        )));
    }
    let (mut ids, mut who) = (Vec::new(), Vec::new());
    for c in st.conflicts.iter().filter(|c| c.kind == ConflictKind::TwoHistories) {
        ids.extend(c.records.iter().copied());
        for k in &c.signers {
            let d =
                st.devices.iter().find(|d| d.key.hash() == *k || d.admin == Some(*k)).or_else(|| {
                    (st.roots.last() == Some(k)).then(|| st.root_device.and_then(|r| st.device(&r))).flatten()
                });
            who.push(d.map_or_else(|| hex(&k.0[..4]), |d| d.name.clone()));
        }
    }
    if ids.is_empty() {
        return Err(Error::msg(cbb_core::en!("no key of the group signed two histories")));
    }
    ids.sort();
    ids.dedup();
    let out = set
        .write_record(&st, signer, Kind::Resolve(ids), now_ms)
        .map_err(|e| Error::msg(cbb_core::en!("cannot void the two histories: {}", e)))?;
    Ok((who, out))
}

/// Freezes a device (its keys sign nothing and it gets no copies until it
/// is thawed), or thaws it.
pub fn freeze(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    target: &str,
    on: bool,
    now_ms: u64,
) -> Result<(DeviceState, Vec<Record>)> {
    let st = set.state();
    let d = find(&st, target)?.clone();
    if Some(d.id) == st.root_device {
        return Err(Error::msg(cbb_core::en!("{} holds the group's root, which nobody freezes", d.name)));
    }
    if on && d.frozen {
        return Err(Error::msg(cbb_core::en!("{} is frozen already", d.name)));
    }
    if !on && !d.frozen {
        return Err(Error::msg(cbb_core::en!("{} is not frozen", d.name)));
    }
    // An admin freezes admin keys alone, and only the root (or an admin
    // with the power to remove admins) thaws (docs/protocol.md, section 10).
    let by_admin = admin_powers(&st, signer);
    let keys = match (by_admin, d.admin) {
        (Some(_), Some(a)) if on => vec![a],
        (Some(_), None) if on => {
            return Err(Error::msg(cbb_core::en!(
                "{} is no admin, and an admin freezes only admins: remove it, or freeze it on the root computer",
                d.name
            )));
        }
        (Some(p), _)
            if !on
                && p & (cbb_core::records::body::POWER_THAW | cbb_core::records::body::POWER_REMOVE_ADMINS)
                    != (cbb_core::records::body::POWER_THAW | cbb_core::records::body::POWER_REMOVE_ADMINS) =>
        {
            return Err(Error::msg(cbb_core::en!(
                "this device's admin rights, given before 0.7, do not unfreeze {}: run cbb unfreeze on the root computer",
                d.name
            )));
        }
        _ => keys_of(&d),
    };
    let kind = if on {
        Kind::Freeze(Removal { keys, seen: Vec::new() })
    } else {
        // The freezes that hold it, as the state counts them.
        let ids: Vec<RecordId> = set
            .ids()
            .filter(|rid| st.counting.contains(rid))
            .filter(|rid| {
                set.get(rid).is_some_and(
                    |r| matches!(&r.body().kind, Kind::Freeze(rm) if rm.keys.iter().any(|k| keys.contains(k))),
                )
            })
            .copied()
            .collect();
        if ids.is_empty() {
            return Err(Error::msg(cbb_core::en!("no freeze of this device counts: it is held by its group's stop")));
        }
        let mut ids = ids;
        ids.sort();
        Kind::Thaw { ids, seen: Vec::new() }
    };
    let out = set.write_record(&st, signer, kind, now_ms);
    Ok((d, out.map_err(|e| Error::msg(cbb_core::en!("cannot change the freeze: {}", e)))?))
}

/// Whether a person may give a device this name: 1 to 64 bytes and no
/// control characters.
pub fn valid_name(s: &str) -> bool {
    cbb_core::format::name_ok(s)
}

/// Gives a device another name.
pub fn rename(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    target: &str,
    name: &str,
    now_ms: u64,
) -> Result<(DeviceState, Vec<Record>)> {
    let name = name.trim();
    if !valid_name(name) {
        return Err(Error::msg(cbb_core::en!("a device name has 1 to 64 characters and no control characters")));
    }
    let st = set.state();
    let d = find(&st, target)?.clone();
    // The same name signs nothing and still answers.
    if d.name == name {
        return Ok((d, Vec::new()));
    }
    if st.devices.iter().any(|o| o.id != d.id && o.name == name) {
        return Err(Error::msg(cbb_core::en!("another device is called {}", name)));
    }
    // A device record that names an admin key counts only from the root's
    // key, and so does the root's own device's.
    let by_root = st.roots.last() == Some(&Key::es256(signer.public()).hash());
    if !by_root && (d.admin.is_some() || Some(d.id) == st.root_device) {
        return Err(Error::msg(cbb_core::en!(
            "only the group's root renames {}: it is an admin, or the root's own device",
            d.name
        )));
    }
    let mut rec =
        device_record(set, &st, &d.id).ok_or_else(|| Error::msg(cbb_core::en!("the device's record is not here")))?;
    rec.name = name.to_string();
    rec.seen = Vec::new();
    let out = set.write_record(&st, signer, Kind::device(rec), now_ms);
    Ok((d, out.map_err(|e| Error::msg(cbb_core::en!("cannot rename the device: {}", e)))?))
}

/// Makes a device an admin with the admin key it offered when it paired
/// (`admin`, a P-256 point): its record again, naming the key with the
/// powers and commands of its kind (a phone's or a computer's).
pub fn make_admin(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    target: &str,
    admin: &[u8],
    now_ms: u64,
) -> Result<(DeviceState, Vec<Record>)> {
    let st = set.state();
    let d = find(&st, target)?.clone();
    let key = Key::es256(admin.to_vec());
    let hash = key.hash();
    let taken = st.devices.iter().any(|o| o.key.hash() == hash || o.admin == Some(hash)) || st.roots.contains(&hash);
    if taken {
        return Err(Error::msg(cbb_core::en!(
            "the admin key that {} offered belongs to another key of the group",
            d.name
        )));
    }
    let mut rec =
        device_record(set, &st, &d.id).ok_or_else(|| Error::msg(cbb_core::en!("the device's record is not here")))?;
    // One set for every admin key (D-148).
    let (powers, commands) = cbb_core::records::body::admin_grants();
    rec.admin = Some(key);
    rec.powers = powers;
    rec.commands = commands;
    rec.seen = Vec::new();
    let out = set.write_record(&st, signer, Kind::device(rec), now_ms);
    Ok((d, out.map_err(|e| Error::msg(cbb_core::en!("cannot make the device an admin: {}", e)))?))
}

/// On the group's root, takes a device's admin key back with the core's
/// take-back (`RecordSet::take_back`, docs/protocol.md, section 10): the
/// device stays a member without the key, what the key signed that the
/// root holds still counts, and the key is never an admin's again; the
/// device offers a new one at its next pairing.
pub fn take_admin(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    target: &str,
    now_ms: u64,
) -> Result<(DeviceState, Vec<Record>)> {
    let st = set.state();
    let d = find(&st, target)?.clone();
    if Some(d.id) == st.root_device {
        return Err(Error::msg(format!("{} holds the group's root, which has no admin rights to take", d.name)));
    }
    if st.roots.last() != Some(&Key::es256(signer.public()).hash()) {
        return Err(Error::msg("only the group's main device takes admin rights back"));
    }
    let Some(admin) = d.admin else {
        return Err(Error::msg(format!("{} is no admin", d.name)));
    };
    // The core's take-back: the root's checkpoint, then the device without
    // the key, which is never an admin again.
    let out = set.take_back(&st, signer, &admin, now_ms).map(|r| vec![r]);
    Ok((d, out.map_err(|e| Error::msg(format!("cannot take the admin rights back: {e}")))?))
}

/// On the group's root (signer holds the current root key), writes the
/// device record of a watch (docs/protocol.md, section 10, "Watches"):
/// it reads through its phone and joins as no admin; `admin`, the key the
/// watch made and keeps in its Secure Enclave, is only checked here: the
/// caller keeps it as the watch's offer, and make_admin names it when the
/// root makes the watch an admin (D-140). Its device ID comes from its
/// member key: `member`, the one the watch made for its own network and
/// keeps in its Secure Enclave (D-146), or else one nobody keeps, made
/// here, read for its public half, and dropped at once, never stored,
/// logged or sent, so nothing can sign a statement or a copy as the watch.
/// Gives the watch's device ID and the records added.
pub fn add_watch(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    name: &str,
    os: &str,
    admin: &[u8],
    member: Option<&[u8]>,
    now_ms: u64,
) -> Result<(DeviceId, Vec<Record>)> {
    if let Some(m) = member {
        let hash = Key::es256(m.to_vec()).hash();
        if m == admin {
            return Err(Error::msg(cbb_core::en!("the watch's member key is its admin key")));
        }
        let st = set.state();
        if st.devices.iter().any(|o| o.key.hash() == hash || o.admin == Some(hash)) || st.roots.contains(&hash) {
            return Err(Error::msg(cbb_core::en!("the watch's member key belongs to another key of the group")));
        }
        return add_watch_with(set, signer, m, name, os, admin, now_ms);
    }
    let member = {
        let pkcs8 = cbb_core::secret::Zeroizing::new(cbb_core::identity::new_key()?);
        let k = cbb_core::identity::signing_key(&pkcs8)?;
        k.verifying_key().to_sec1_point(false).as_bytes().to_vec()
    };
    add_watch_with(set, signer, &member, name, os, admin, now_ms)
}

/// add_watch with the watch's member key given.
fn add_watch_with(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    member: &[u8],
    name: &str,
    os: &str,
    admin: &[u8],
    now_ms: u64,
) -> Result<(DeviceId, Vec<Record>)> {
    use cbb_core::records::body::{RIGHT_READ, RIGHT_SECRETS, RIGHT_SEND, ROLE_WATCH, STORE_HARDWARE};
    let st = set.state();
    let by = Key::es256(signer.public()).hash();
    let by_root = st.roots.last() == Some(&by);
    // A watch is a device like any other (D-148): the root or an admin adds
    // it with the rights it gives any device it admits, secrets only when
    // an admin's own device has them.
    let secrets = by_root || st.devices.iter().any(|d| d.admin == Some(by) && d.rights & RIGHT_SECRETS != 0);
    if !["watchos", "wearos", "harmonyos"].contains(&os) {
        return Err(Error::msg(cbb_core::en!(
            "a watch runs watchos, wearos or harmonyos, not {}",
            format!("{:?}", os)
        )));
    }
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::msg(cbb_core::en!("the watch needs a name")));
    }
    if st.devices.iter().any(|d| d.name == name) {
        return Err(Error::msg(cbb_core::en!("another device of the group is named {}", name)));
    }
    let hash = Key::es256(admin.to_vec()).hash();
    if st.devices.iter().any(|o| o.key.hash() == hash || o.admin == Some(hash)) || st.roots.contains(&hash) {
        return Err(Error::msg(cbb_core::en!("the watch's admin key belongs to another key of the group")));
    }
    let mut d = Device::new(Key::es256(member.to_vec()), name, ROLE_WATCH);
    let id = d.key.device_id();
    d.rights = RIGHT_READ | RIGHT_SEND | if secrets { RIGHT_SECRETS } else { 0 };
    d.os = cbb_core::format::print::os_number(os);
    // The watch's key is in its Secure Enclave.
    d.store = STORE_HARDWARE;
    let out = set
        .write_record(&st, signer, Kind::device(d), now_ms)
        .map_err(|e| Error::msg(cbb_core::en!("cannot add the watch: {}", e)))?;
    Ok((id, out))
}

/// On the group's root, records where a member's keys live as its hello
/// says (docs/protocol.md, section 17): a record that says `file` while the
/// hello says hardware gets `hardware`, and a hello that says rootless
/// gets `rootless`, without an admin key, powers or commands (D-79).
/// Anything else, a phone's record, a record that already says it, or a
/// signer that is not the root, signs nothing and gives None.
pub fn store_from_hello(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    device: &DeviceId,
    hello_store: u64,
    now_ms: u64,
) -> Result<Option<DeviceState>> {
    use cbb_core::records::body::{STORE_FILE, STORE_HARDWARE, STORE_ROOTLESS};
    let st = set.state();
    if st.roots.last() != Some(&Key::es256(signer.public()).hash()) {
        return Ok(None);
    }
    let Some(d) = st.devices.iter().find(|d| d.id == *device).cloned() else { return Ok(None) };
    if d.role != ROLE_MEMBER || st.root_device == Some(d.id) {
        return Ok(None);
    }
    let rootless = hello_store == STORE_ROOTLESS && d.store != STORE_ROOTLESS;
    let hardware = hello_store == STORE_HARDWARE && d.store == STORE_FILE;
    if !rootless && !hardware {
        return Ok(None);
    }
    let mut rec =
        device_record(set, &st, &d.id).ok_or_else(|| Error::msg(cbb_core::en!("the device's record is not here")))?;
    rec.store = hello_store;
    if rootless {
        (rec.admin, rec.powers, rec.commands, rec.proof) = (None, 0, 0, 0);
    }
    rec.seen = Vec::new();
    set.write_record(&st, signer, Kind::device(rec), now_ms)
        .map_err(|e| Error::msg(cbb_core::en!("cannot record where {}'s keys live: {}", d.name, e)))?;
    Ok(Some(d))
}

/// What an attestation showed of a device's keys, for its record
/// (docs/protocol.md, section 17): the store, and the kind of hardware
/// when proven (`proof` 1 android-tee, 2 android-strongbox, 3 tpm).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// The store and proof the attestation proves.
    Store { store: u64, proof: u64 },
    /// Proven no more (a revoked certificate): only a record that says
    /// proven changes, to hardware.
    NotProven,
}

/// Records, on the group's root (signer holds the current root key), what
/// device's attestation of its member key `key` shows, when its record
/// says otherwise; None when nothing changes: the key is not the record's
/// (it sends the evidence again when it next connects), the record says
/// it already, or the device's keys are rootless, which nothing proves.
pub fn record_proven(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    device: &DeviceId,
    key: &cbb_core::records::KeyHash,
    shown: Shown,
    now_ms: u64,
) -> Result<Option<(DeviceState, u64, u64)>> {
    use cbb_core::records::body::{STORE_HARDWARE, STORE_PROVEN, STORE_ROOTLESS};
    let st = set.state();
    if st.roots.last() != Some(&Key::es256(signer.public()).hash()) {
        return Ok(None);
    }
    let Some(d) = st.devices.iter().find(|d| d.id == *device).cloned() else { return Ok(None) };
    if d.key.hash() != *key || d.store == STORE_ROOTLESS || st.root_device == Some(d.id) {
        return Ok(None);
    }
    let (store, proof) = match shown {
        Shown::NotProven if d.store == STORE_PROVEN => (STORE_HARDWARE, 0),
        Shown::NotProven => return Ok(None),
        Shown::Store { store, proof } => (store, if store == STORE_PROVEN { proof } else { 0 }),
    };
    if (d.store, d.proof) == (store, proof) {
        return Ok(None);
    }
    let mut rec =
        device_record(set, &st, &d.id).ok_or_else(|| Error::msg(cbb_core::en!("the device's record is not here")))?;
    (rec.store, rec.proof) = (store, proof);
    rec.seen = Vec::new();
    set.write_record(&st, signer, Kind::device(rec), now_ms)
        .map_err(|e| Error::msg(cbb_core::en!("cannot record what {}'s attestation proves: {}", d.name, e)))?;
    Ok(Some((d, store, proof)))
}

/// Makes this device (me) the group's root with the group's recovery key
/// (rule 33): the change of root, signed by both halves of the recovery
/// key, naming new_root, with this device's record again as the root's
/// own (its admin key, if it had one, goes: a change of root takes every
/// admin key back). Every other device stays; leave_out names the keys
/// that do not. Gives what was written, for the set's owner to save.
pub fn recover(
    set: &mut RecordSet,
    recovery: &dyn ExternalKey,
    recovery2: &cbb_core::records::pq::PqKey,
    new_root: &dyn ExternalKey,
    me: &DeviceId,
    leave_out: &[cbb_core::records::KeyHash],
    now_ms: u64,
) -> Result<cbb_core::records::set::Written> {
    recover_with(set, recovery, recovery2, new_root, me, leave_out, Change::default(), now_ms)
}

/// Both halves of the group's recovery key from its secret (the sheet's,
/// or what a YubiKey opened), the first as a key that signs: for the call
/// that changes the root, and dropped after it.
pub fn recovery_keys(secret: &[u8; 32]) -> Result<(cbb_core::identity::FileKey, cbb_core::records::pq::PqKey)> {
    use p256::pkcs8::EncodePrivateKey as _;
    let (k1, k2) = cbb_core::records::pq::recovery_keys(secret)
        .map_err(|e| e.context(cbb_core::en!("cannot make the recovery key from the sheet")))?;
    let pkcs8 = cbb_core::secret::Zeroizing::new(
        p256::ecdsa::SigningKey::from(k1)
            .to_pkcs8_der()
            .map_err(|_| Error::msg(cbb_core::en!("cannot encode the recovery key")))?
            .as_bytes()
            .to_vec(),
    );
    Ok((cbb_core::identity::FileKey::new(&pkcs8)?, k2))
}

/// How a change of root goes besides who stays: drop_hubs leaves the
/// group's hubs record behind; over_waiting writes over a change the set
/// holds whose records never came (`RecordSet::write_change_over_waiting`),
/// which a person chooses only after a sync failed.
#[derive(Clone, Copy, Default)]
pub struct Change {
    pub drop_hubs: bool,
    pub over_waiting: bool,
}

/// recover, with how the change goes.
#[allow(clippy::too_many_arguments, reason = "the parts of one act")]
pub fn recover_with(
    set: &mut RecordSet,
    recovery: &dyn ExternalKey,
    recovery2: &cbb_core::records::pq::PqKey,
    new_root: &dyn ExternalKey,
    me: &DeviceId,
    leave_out: &[cbb_core::records::KeyHash],
    how: Change,
    now_ms: u64,
) -> Result<cbb_core::records::set::Written> {
    use cbb_core::records::body::{RIGHT_READ, RIGHT_SECRETS, RIGHT_SEND};
    let st = set.state();
    let mut rec =
        device_record(set, &st, me).ok_or_else(|| Error::msg(cbb_core::en!("this device's record is not here")))?;
    rec.holds_root = true;
    rec.admin = None;
    rec.powers = 0;
    rec.commands = 0;
    rec.rights |= RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS;
    rec.seen = Vec::new();
    let written = if how.over_waiting {
        set.write_change_over_waiting(&st, recovery, recovery2, new_root, rec, leave_out, how.drop_hubs, now_ms)
    } else {
        set.write_change(&st, recovery, recovery2, new_root, rec, leave_out, how.drop_hubs, now_ms)
    };
    written.map_err(|e| Error::msg(cbb_core::en!("cannot make this device the group's root: {}", e)))
}

/// Sets the group's lifetimes, which every member's copies carry: of an
/// ordinary copy and of a secret, in milliseconds; None keeps the one the
/// group has (D-129).
pub fn set_ttl(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    ttl_ms: Option<u64>,
    secret_ttl_ms: Option<u64>,
    now_ms: u64,
) -> Result<Vec<Record>> {
    let st = set.state();
    let ttl_ms = ttl_ms.or(st.ttl_ms).unwrap_or(cbb_core::records::body::DEFAULT_COPY_TTL_MS);
    let secret_ttl_ms = secret_ttl_ms.or(st.secret_ttl_ms).unwrap_or(0);
    set.write_record(&st, signer, Kind::Copies { secret_ttl_ms, ttl_ms, seen: Vec::new() }, now_ms)
        .map_err(|e| Error::msg(cbb_core::en!("cannot set the lifetimes of copies: {}", e)))
}

/// Names the group's hubs, by the devices a person names, each with the
/// right to be a hub; none clears it.
pub fn set_hubs(set: &mut RecordSet, signer: &dyn ExternalKey, targets: &[String], now_ms: u64) -> Result<Vec<Record>> {
    use cbb_core::records::body::MAX_HUBS;
    if targets.is_empty() || targets.len() > MAX_HUBS {
        return Err(Error::msg(cbb_core::en!("name 1 to {} hubs", MAX_HUBS)));
    }
    let st = set.state();
    let by_root = st.roots.last() == Some(&Key::es256(signer.public()).hash());
    let mut hubs = Vec::with_capacity(targets.len());
    let mut grant = Vec::new();
    for t in targets {
        let d = find(&st, t)?;
        if hubs.contains(&d.id) {
            return Err(Error::msg(cbb_core::en!("{} is named twice", d.name)));
        }
        // Only a device whose record gives it the right counts as a hub.
        // The root gives it to a member with the cap hub that an admin
        // admitted, which could not (it grants base rights only).
        if d.rights & RIGHT_HUB == 0 {
            if !(by_root && d.caps & CAP_HUB != 0) {
                return Err(Error::msg(cbb_core::en!(
                    "{} may not be a hub: its record does not give it the right",
                    d.name
                )));
            }
            grant.push(d.id);
        }
        hubs.push(d.id);
    }
    let mut out = Vec::new();
    for id in grant {
        let st = set.state();
        let mut rec =
            device_record(set, &st, &id).ok_or_else(|| Error::msg(cbb_core::en!("the device's record is not here")))?;
        rec.rights |= RIGHT_HUB;
        rec.seen = Vec::new();
        out.extend(
            set.write_record(&st, signer, Kind::device(rec), now_ms)
                .map_err(|e| Error::msg(cbb_core::en!("cannot let the device be a hub: {}", e)))?,
        );
    }
    // In the user's order, which is the order the hubs serve in (format
    // 4.8): not sorted.
    let st = set.state();
    out.extend(
        set.write_record(&st, signer, Kind::Hubs { hubs, seen: Vec::new() }, now_ms)
            .map_err(|e| Error::msg(cbb_core::en!("cannot name the hubs: {}", e)))?,
    );
    Ok(out)
}

/// Before the root makes the device target a hub with the hub command:
/// names it after the group's hubs when the records do not let it be one
/// yet (a member computer with the cap hub and no admin key, such as one
/// whose admin key the root took back), so that "Make it a hub" works the
/// same for every computer that can serve. Writes nothing for a device
/// that may be a hub already, or when the signer is not the root.
pub fn name_hub(set: &mut RecordSet, signer: &dyn ExternalKey, target: &str, now_ms: u64) -> Result<Vec<Record>> {
    let st = set.state();
    let d = find(&st, target)?;
    let by_root = st.roots.last() == Some(&Key::es256(signer.public()).hash());
    if st.may_be_hub(&d.id) || !by_root || d.frozen || d.caps & CAP_HUB == 0 {
        return Ok(Vec::new());
    }
    let mut targets: Vec<String> = st.hubs.iter().map(crate::roster::id_text).collect();
    targets.push(crate::roster::id_text(&d.id));
    drop(st);
    set_hubs(set, signer, &targets, now_ms)
}

/// Whether a device's rights make it a hub that only passes copies on: the
/// right to be a hub, and neither to read nor to send.
pub fn is_forward_only(rights: u64) -> bool {
    use cbb_core::records::body::{RIGHT_READ, RIGHT_SEND};
    rights & RIGHT_HUB != 0 && rights & (RIGHT_READ | RIGHT_SEND) == 0
}

/// Makes the device target one of the group's hubs that only passes the
/// copies on, as the root alone may: its record keeps the right to be a hub
/// and loses those to read, send and paste secrets, and the hubs record
/// names it after the hubs it names already. A device that is no member
/// computer with the cap hub, that is an admin or the root, or that is
/// installed without root (D-79) is refused.
pub fn set_forward_only(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    target: &str,
    now_ms: u64,
) -> Result<Vec<Record>> {
    use cbb_core::records::body::{MAX_HUBS, RIGHT_READ, RIGHT_SECRETS, RIGHT_SEND, STORE_ROOTLESS};
    let st = set.state();
    let d = find(&st, target)?.clone();
    if d.store == STORE_ROOTLESS {
        return Err(Error::msg(cbb_core::en!(
            "{} is installed without root, so every program of its user can read its keys; such a device is never a hub (D-79)",
            d.name
        )));
    }
    if d.caps & CAP_HUB == 0 || d.admin.is_some() || st.root_device == Some(d.id) {
        return Err(Error::msg(cbb_core::en!(
            "{} may not be a hub that only passes copies on: that takes a computer that is neither an admin nor the root",
            d.name
        )));
    }
    let mut out = Vec::new();
    if !is_forward_only(d.rights) {
        let mut rec = device_record(set, &st, &d.id)
            .ok_or_else(|| Error::msg(cbb_core::en!("the device's record is not here")))?;
        rec.rights = (rec.rights | RIGHT_HUB) & !(RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS);
        rec.seen = Vec::new();
        out.extend(set.write_record(&st, signer, Kind::device(rec), now_ms).map_err(|e| {
            Error::msg(cbb_core::en!("cannot make {} a hub that only passes copies on: {}", d.name, e))
        })?);
    }
    let st = set.state();
    if !st.hubs.contains(&d.id) {
        let mut hubs = st.hubs.clone();
        if hubs.len() >= MAX_HUBS {
            return Err(Error::msg(cbb_core::en!("the group names {} hubs already", MAX_HUBS)));
        }
        hubs.push(d.id);
        out.extend(
            set.write_record(&st, signer, Kind::Hubs { hubs, seen: Vec::new() }, now_ms)
                .map_err(|e| Error::msg(cbb_core::en!("cannot name the hubs: {}", e)))?,
        );
    }
    Ok(out)
}

/// Changes the group's settings from what they are now.
pub fn set_settings(
    set: &mut RecordSet,
    signer: &dyn ExternalKey,
    change: impl FnOnce(&mut Settings),
    now_ms: u64,
) -> Result<Vec<Record>> {
    let st = set.state();
    let mut s = st.settings.clone();
    change(&mut s);
    if s == st.settings {
        return Ok(Vec::new());
    }
    set.write_record(&st, signer, Kind::settings(s), now_ms)
        .map_err(|e| Error::msg(cbb_core::en!("cannot change the group's settings: {}", e)))
}

#[cfg(test)]
mod tests;
