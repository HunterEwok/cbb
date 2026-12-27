// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The operations of the sockets' JSON table (docs/core-api.md) that are
//! about the group and its clipboard: each is an operation of the app API
//! for the engine, and its answer the engine's, in the table's words.

use cbb_api::v1::{self as api, command_send, process_open, request::Op, response::Result as R, tile::Tile};
use cbb_core::bytes::hex;
use cbb_core::why::{Level, Reason};
use cbb_engine::Engine;
use cbb_engine::cpb::Command;
use cbb_engine::error::not_written;
use serde_json::{Value, json};

use super::*;
use crate::control::{EngineError, Standing, op};

/// A device is named by the start of its ID from this many digits on.
const MIN_PREFIX: usize = 4;

/// An error of the engine as a request's: its message, and its code with
/// the details under it.
pub(super) fn error(e: api::Error) -> Error {
    let message = match e.code.as_str() {
        "group/none" => {
            cbb_core::en!("this device is in no group; run cbb new here to start one, or cbb pair to join one").into()
        }
        "bus/not_built" | "engine/not_written" => cbb_core::en!("CBB cannot do this yet").into(),
        "rights/not_root" => cbb_core::en!("only the group's main device does this").into(),
        "hub/last" => cbb_core::en!(
            "the group has no other hub, so its devices that connect over the internet stop syncing until a device is a hub again; move the hub to another computer instead (cbb global move DEVICE), or stop it anyway with -yes"
        )
        .into(),
        "hub/system" => {
            cbb_core::en!("a Windows computer cannot be a hub: a hub runs on Linux, macOS and FreeBSD").into()
        }
        // As when the person cancels the system's prompt.
        "owner/declined" => crate::confirm::CANCELLED.into(),
        "group/already" => cbb_core::en!("this device is in a group already: leave it first (cbb leave)").into(),
        "group/root_leaves" => cbb_core::en!(
            "this device is the group's main device: when it leaves, the group ends for every device; close the group with cbb leave -close"
        )
        .into(),
        "join/wrong_digits" => {
            cbb_core::en!("these are not the digits of the new device; show new ones there, and type them here").into()
        }
        "join/digits_wrong" => cbb_core::en!("other digits were typed on the main device").into(),
        "join/digits_late" => cbb_core::en!("the digits are over").into(),
        "join/digits_tried" => cbb_core::en!("wrong digits were typed too often").into(),
        "join/digits" => cbb_core::en!("these are not the digits of a new device; type all that it shows").into(),
        "join/not_code" => cbb_core::en!("this is not a code of CBB").into(),
        "join/newer" => {
            cbb_core::en!("this code is of a newer version of CBB: update CBB on this device (cbb update)").into()
        }
        "join/own_code" => {
            cbb_core::en!("this is the code of a new device: it goes to a device that is in the group").into()
        }
        "join/group_code" => cbb_core::en!("this is the code of a group: it goes to the new device").into(),
        "join/no_network" => cbb_core::en!(
            "this device is on no local network where others reach it; connect it to the network of the other device"
        )
        .into(),
        "join/strange_network" => cbb_core::en!(
            "this computer is on a network that is none of the group's, so new devices cannot find it; if you trust this network, run sudo cbb network, then try again"
        )
        .into(),
        "join/no_answer" => {
            cbb_core::en!("the main device did not answer; show a new code on it, then try again").into()
        }
        "join/late" => cbb_core::en!("no device joined in time").into(),
        "join/not_saved" => cbb_core::en!(
            "this device could not save the request of the new one; check its disk, then add the device again"
        )
        .into(),
        "join/tried" => cbb_core::en!("the code was wrong too often").into(),
        "join/unfinished" => cbb_core::en!(
            "the device is in the group, but it did not get all it needs: remove it (cbb remove), and add it again"
        )
        .into(),
        "join/carrying" => cbb_core::en!("the main device still has the code you sent before").into(),
        "join/main_busy" => cbb_core::en!(
            "another device is being added on the main device; finish that there, then try again"
        )
        .into(),
        "join/main_refused" => {
            cbb_core::en!("the person at the main device did not let the new device in").into()
        }
        "join/main_late" => cbb_core::en!(
            "the new device was not added in time; check that it is on the same network as the main device, then add it again"
        )
        .into(),
        "join/main_away" => {
            cbb_core::en!("the main device was out of reach; open CBB on it, then add the device again").into()
        }
        "join/main_not_saved" => cbb_core::en!(
            "the main device could not save the request; check its disk, then add the device again"
        )
        .into(),
        "join/main_ended" => {
            cbb_core::en!("the request was closed on the main device; add the device again").into()
        }
        "join/main_old" => {
            cbb_core::en!("update CBB on the main device to add devices from this one").into()
        }
        "join/main_failed" => cbb_core::en!("the main device did not take the code; add the device again").into(),
        "join/main_restarted" => cbb_core::en!(
            "CBB on the main device started again; look there whether the device was added"
        )
        .into(),
        "join/request_over" => cbb_core::en!("this request is over; add the device again").into(),
        "join/gone" => cbb_core::en!("the device no longer asks to join").into(),
        "join/refused" => cbb_core::en!("the person at the main device did not let this device in").into(),
        "join/lost" => cbb_core::en!("the main device is out of reach; add this device once more").into(),
        "group/closed" => cbb_core::en!("the group is closed").into(),
        "move/host" => cbb_core::en!("this is the group's main device already").into(),
        "move/key" => cbb_core::en!("this recovery key does not open this group").into(),
        "move/removed" => cbb_core::en!(
            "this device was removed from the group: leave the group here, then use the recovery key again"
        )
        .into(),
        "move/other" => cbb_core::en!("the copy of the group is too old, or of another group").into(),
        "move/damaged" => cbb_core::en!("the copy of the group is damaged").into(),
        "move/changed" => cbb_core::en!("the group has changed; look at its devices again").into(),
        "move/no_copy" => cbb_core::en!(
            "no copy of the group was found for this recovery key; turn on a phone or a computer of the group in this local network, then try again"
        )
        .into(),
        "move/used" => {
            cbb_core::en!("this recovery key was used already, and opens nothing now; use the newer one").into()
        }
        "records/full" => crate::files::FULL.into(),
        "records/damaged" | "bus/broken_record" => cbb_core::en!(
            "the saved group of this device is damaged: leave the group here (cbb leave), then join it again; on the main device take the group back with its recovery key (cbb recovery)"
        )
        .into(),
        "group/unfinished" => cbb_core::en!("the change is not saved yet; cbb will finish it by itself").into(),
        _ => e.message.clone(),
    };
    Error::with(message, EngineError(e))
}

/// An answer that is not the operation's.
pub(super) fn other_answer(op: &str) -> Error {
    error(cbb_engine::error::bug("engine/answer", op))
}

/// Why no paste goes to this device itself.
pub(super) const PASTE_HERE: &str = cbb_core::en!("remote paste is for another device; this one is where you type");

fn done() -> Result<Message> {
    Ok(control::reply(Header::default(), Vec::new()))
}

fn named(name: String) -> Result<Message> {
    Ok(control::reply(Header { name, ..Default::default() }, Vec::new()))
}

/// Where a device's keys are, in the table's word; empty when it did not say.
pub(super) fn store(key: i32) -> &'static str {
    match api::KeyLevel::try_from(key) {
        Ok(api::KeyLevel::KeyFiles) => "file",
        Ok(api::KeyLevel::KeyHardware) => "hardware",
        Ok(api::KeyLevel::KeyProven) => "proven",
        _ => "",
    }
}

/// A device of the engine's list as `cbb devices` shows it.
fn device(d: &api::Device) -> Device {
    let form = match api::DeviceKind::try_from(d.kind) {
        Ok(api::DeviceKind::Phone) => "phone",
        Ok(api::DeviceKind::Watch) => "watch",
        Ok(api::DeviceKind::Small) => "board",
        _ => "",
    };
    let standing = d.standing.clone().unwrap_or_default();
    Device {
        id: hex(&d.id),
        name: if d.display_name.is_empty() { d.name.clone() } else { d.display_name.clone() },
        role: "member".into(),
        os: d.os.clone(),
        os_version: d.os_version.clone(),
        version: d.version.clone(),
        store: store(d.key).into(),
        form: form.into(),
        mode: if standing.sync_off { "own" } else { "shared" }.into(),
        root: d.root,
        admin: d.admin,
        actions: d.actions.clone(),
        muted: standing.muted,
        muted_until_ms: i64::try_from(standing.muted_until_ms).unwrap_or(i64::MAX),
        online: d.online,
        last_seen_ms: i64::try_from(d.last_seen_ms).unwrap_or(0),
        this: d.self_,
        listed: !d.unlisted,
        group_copy: d.group_copy,
        adds_alone: d.adds_alone,
        ..Default::default()
    }
}

/// A reason of the engine as status gives it.
fn reason(w: api::Why) -> Reason {
    let level = match api::why::Level::try_from(w.level) {
        Ok(api::why::Level::Stop) => Level::Stop,
        Ok(api::why::Level::Warn) => Level::Warn,
        _ => Level::Info,
    };
    let name = |d: api::DeviceRef| if d.name.is_empty() { hex(&d.id) } else { d.name };
    Reason {
        code: w.code,
        level,
        until_ms: i64::try_from(w.until_ms).unwrap_or(i64::MAX),
        device: w.device.map(name).unwrap_or_default(),
        devices: w.devices.into_iter().map(name).collect(),
        value: w.value,
        detail: w.detail,
    }
}

/// The tiles as the table gives them: each a device of `devices`, or a
/// collection of them.
fn view(v: api::DevicesViewResult, devices: &[Device]) -> Value {
    let one = |id: &[u8]| {
        let id = hex(id);
        devices.iter().find(|d| d.id == id)
    };
    let tiles: Vec<Value> = v
        .tiles
        .into_iter()
        .filter_map(|t| {
            Some(match t.tile? {
                Tile::Device(d) => json!({ "device": one(&d)? }),
                Tile::Collection(c) => {
                    let devices: Vec<&Device> = c.devices.iter().filter_map(|d| one(d)).collect();
                    json!({ "collection": { "id": c.id, "name": c.name, "devices": devices } })
                }
            })
        })
        .collect();
    let warnings: Vec<Reason> = v.warnings.into_iter().map(reason).collect();
    json!({ "tiles": tiles, "online": v.online, "others": v.others, "custom": v.custom, "warnings": warnings })
}

/// The user's change of the tiles, which the table takes as `cbb_core::arrange`
/// reads it.
fn arrangement(v: &Value) -> Result<api::DevicesArrange> {
    use api::devices_arrange as wish;
    use cbb_core::arrange::{Op as Change, Ref};
    let id = |d: &str| crate::releases::unhex(d).unwrap_or_default();
    let tile = |r: Ref| api::Tile {
        tile: Some(match r {
            Ref::Device(d) => Tile::Device(id(&d)),
            Ref::Collection(c) => Tile::Collection(api::Collection { id: c, ..Default::default() }),
        }),
    };
    let change: Change = serde_json::from_value(v.clone())
        .map_err(|e| Error::msg(cbb_core::en!("arrange: the change does not read: {}", e)))?;
    let op = match change {
        Change::Move { item, before } => {
            wish::Op::Move(wish::Move { item: Some(tile(item)), before: before.map(tile) })
        }
        Change::Into { device, collection } => wish::Op::Into(wish::Into { device: id(&device), collection }),
        Change::Out { device } => wish::Op::Out(wish::Out { device: id(&device) }),
        Change::New { name, devices } => {
            wish::Op::New(wish::New { name, devices: devices.iter().map(|d| id(d)).collect() })
        }
        Change::Rename { collection, name } => wish::Op::Rename(wish::Rename { collection, name }),
        Change::Ungroup { collection } => wish::Op::Ungroup(wish::Ungroup { collection }),
        Change::Reset => wish::Op::Reset(wish::Reset {}),
    };
    Ok(api::DevicesArrange { op: Some(op) })
}

/// The two lifetimes cbb ttl sets: "COPY [HIDDEN]", each a duration within
/// its bounds or "-" to keep the group's.
pub(crate) fn ttl_values(value: &str) -> Result<(Option<u64>, Option<u64>)> {
    use cbb_core::clip::{MAX_COPY_TTL_MS, MAX_HIDDEN_TTL_MS, MIN_COPY_TTL_MS, MIN_HIDDEN_TTL_MS};
    const COPY: &str = cbb_core::en!("a copy lives from 1m to 1h, as 5m");
    const HIDDEN: &str = cbb_core::en!("a hidden text lives from 5s to 2m, as 30s");
    let one = |v: &str, lo: u64, hi: u64, why: &str| -> Result<Option<u64>> {
        if v == "-" {
            return Ok(None);
        }
        crate::go_duration_ms(v)
            .and_then(|ms| u64::try_from(ms).ok())
            .filter(|ms| (lo..=hi).contains(ms))
            .map(Some)
            .ok_or_else(|| Error::msg(why))
    };
    match value.split_whitespace().collect::<Vec<_>>()[..] {
        [c] => Ok((one(c, MIN_COPY_TTL_MS, MAX_COPY_TTL_MS, COPY)?, None)),
        [c, h] => {
            Ok((one(c, MIN_COPY_TTL_MS, MAX_COPY_TTL_MS, COPY)?, one(h, MIN_HIDDEN_TTL_MS, MAX_HIDDEN_TTL_MS, HIDDEN)?))
        }
        _ => Err(Error::msg(cbb_core::en!("cbb ttl takes the lifetime of a copy and, after it, of a hidden text"))),
    }
}

/// `text` as a time in milliseconds of the API, which counts none back.
fn for_ms(ms: i64) -> Result<u64> {
    u64::try_from(ms).map_err(|_| Error::msg(cbb_core::en!("a time is not negative")))
}

/// The one of `all` that `target` names, by its name or the start of its ID.
fn fitting<'a, T>(all: &'a [T], target: &str, of: impl Fn(&T) -> (&str, &str)) -> Result<Option<&'a T>> {
    let mut fits: Vec<&T> = all.iter().filter(|d| of(d).0 == target).collect();
    if fits.is_empty() {
        fits = all.iter().filter(|d| of(d).0.eq_ignore_ascii_case(target)).collect();
    }
    if fits.is_empty() && target.len() >= MIN_PREFIX {
        let t = target.to_ascii_lowercase();
        fits = all.iter().filter(|d| of(d).1.starts_with(&t)).collect();
    }
    if let [_, _, ..] = fits.as_slice() {
        return Err(Error::msg(cbb_core::en!(
            "several devices fit {}; name one by its ID: {}",
            format!("{:?}", target),
            fits.iter().map(|d| of(d).1).collect::<Vec<_>>().join(", ")
        )));
    }
    Ok(fits.pop())
}

/// The slot of a YubiKey that the person named, as its tools write it; 0
/// without one.
fn slot(name: &str) -> Result<u32> {
    if name.is_empty() {
        return Ok(0);
    }
    let slot = u8::from_str_radix(name, 16).ok().filter(|s| cbb_core::sheet::yubikey::SLOTS.contains(s));
    slot.map(Into::into).ok_or_else(|| Error::msg(cbb_core::en!("a recovery key is in a slot from 82 to 95")))
}

/// The list of devices with which this computer can take the group.
fn moving(version: u64, p: api::process_state::Preview) -> control::Moving {
    let device = |r: api::process_state::preview::Row| {
        let d = r.device.unwrap_or_default();
        control::MovingDevice { id: hex(&d.id), name: d.name, out: r.outcome == "out", main: r.main }
    };
    let devices = p.rows.into_iter().map(device).collect();
    control::Moving { version, devices, made_ms: p.made_ms, from: p.from, older: p.older, again: p.again }
}

impl Service {
    pub(super) fn ask(&self, op: Op) -> Result<R> {
        self.engine().call(op).map_err(error)
    }

    /// The other device that `target` names, or `here` as the error for this
    /// one.
    pub(super) fn other(&self, target: &str, here: &str) -> Result<Device> {
        let d = self.find(target)?;
        if d.this { Err(Error::msg(here)) } else { Ok(d) }
    }

    /// The group's devices this one knows, itself first; none in no group.
    pub(super) fn devices(&self) -> Result<Vec<Device>> {
        match self.ask(Op::DevicesList(api::DevicesList { offline: true }))? {
            R::DevicesList(l) => Ok(l.devices.iter().map(device).collect()),
            _ => Err(other_answer("devices.list")),
        }
    }

    /// Why this device does not sync, the reason that stops the most first.
    fn why(&self) -> Result<Vec<Reason>> {
        if !self.in_group() {
            // The status says why the last group was over for this device.
            let R::EngineStatus(s) = self.ask(Op::EngineStatus(api::EngineStatus {}))? else {
                return Err(other_answer("engine.status"));
            };
            let none =
                || api::Why { code: "not_in_group".into(), level: api::why::Level::Stop as i32, ..Default::default() };
            let why = s.why.into_iter().next().unwrap_or_else(none);
            return Ok(vec![reason(why)]);
        }
        match self.ask(Op::DevicesWhy(api::DevicesWhy {}))? {
            R::DevicesWhy(w) => Ok(w.why.into_iter().map(reason).collect()),
            _ => Err(other_answer("devices.why")),
        }
    }

    /// The device a person names: by its name (as written first, then in
    /// any case), or by the start of its ID; an error when none or several
    /// fit.
    pub(super) fn find(&self, target: &str) -> Result<Device> {
        let t = target.trim();
        let all = self.devices()?;
        let fits = fitting(&all, t, |d| (&d.name, &d.id))?;
        if fits.is_none() && self.why()?.iter().any(|r| r.code == "group_closed") {
            // It has no other devices any more, so no name fits.
            return Err(error(cbb_engine::error::group_closed()));
        }
        fits.cloned().ok_or_else(|| {
            Error::msg(cbb_core::en!(
                "this computer knows no device {}; cbb status lists those it knows",
                format!("{:?}", t)
            ))
        })
    }

    fn id_of(&self, target: &str) -> Result<Vec<u8>> {
        self.find(target).map(|d| crate::releases::unhex(&d.id).unwrap_or_default())
    }

    /// Tells the device `d` to do `command`: its name once it did.
    fn tell(&self, d: &Device, command: Command) -> Result<String> {
        let device = crate::releases::unhex(&d.id).unwrap_or_default();
        match self.ask(Op::CommandSend(api::CommandSend { device, command: Some(command) })) {
            Ok(R::Done(_)) => Ok(d.name.clone()),
            Ok(_) => Err(other_answer("command.send")),
            Err(e) => {
                let said = format!("{}: {}", d.name, e.message());
                Err(e.context(said))
            }
        }
    }

    /// Tells the other device that h names to do `command`, or refuses with
    /// `here` when h names this one.
    fn tell_other(&self, h: &Header, here: &str, command: Command) -> Result<Message> {
        let d = self.other(&h.device, here)?;
        named(self.tell(&d, command)?)
    }

    /// Turns something off, by `command` on the device h names or, with all,
    /// on every other device, and by `here` on this one where h means it
    /// too.
    fn turn_off(&self, h: &Header, what: &str, command: &Command, here: impl FnOnce() -> Result<()>) -> Result<()> {
        let devices = if h.all {
            self.devices()?
        } else if h.device.is_empty() {
            return here();
        } else {
            vec![self.find(&h.device)?]
        };
        if devices.iter().any(|d| d.this) {
            here()?;
        }
        let failed: Vec<Error> =
            devices.iter().filter(|d| !d.this).filter_map(|d| self.tell(d, command.clone()).err()).collect();
        let said = failed.iter().map(|e| e.message().to_owned()).collect::<Vec<_>>().join("; ");
        match failed.into_iter().next() {
            None => Ok(()),
            Some(first) => Err(first.context(cbb_core::en!("{} may still be on: {}", what, said))),
        }
    }

    /// Turns remote paste off here or on other devices.
    pub(super) fn paste_off(&self, h: &Header) -> Result<()> {
        self.turn_off(h, "remote paste", &Command::PasteOff(command_send::Empty {}), || {
            self.save_paste(remotepaste::Settings::default())
                .map_err(|e| e.context(cbb_core::en!("saving the remote paste settings")))?;
            (self.log)("cbb: remote paste is off here");
            Ok(())
        })
    }

    /// cbb new: the group is made, and stays once `recovery_key` says that its
    /// recovery key is kept. The answer has the recovery key. The person agreed to
    /// keys in a file (`consent`), and wants no owner key in the chip (`sealed`).
    fn new_group(&self, h: &Header) -> Result<Message> {
        let (keys_in_file, owner_key_sealed) = (h.consent, h.sealed);
        self.keys(process_open::Kind::CreateGroup(process_open::CreateGroup {
            keys_in_file,
            owner_key_sealed,
            ..Default::default()
        }))
    }

    /// cbb recovery: this computer takes the group over once the person gave
    /// the recovery key, looked at the devices and kept the new recovery key.
    /// They say each of it with `recovery_key`. `h` is as in [`Service::new_group`].
    fn recover(&self, h: &Header) -> Result<Message> {
        let (keys_in_file, owner_key_sealed) = (h.consent, h.sealed);
        self.keys(process_open::Kind::ChangeRoot(process_open::ChangeRoot { keys_in_file, owner_key_sealed }))
    }

    /// Opens a process about the recovery key. Nobody has to follow it: the
    /// person writes the key down, or types it.
    fn keys(&self, kind: process_open::Kind) -> Result<Message> {
        match self.ask(Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), ..Default::default() }))? {
            R::ProcessOpen(p) => self.asks(p.process, p.state),
            _ => Err(other_answer("process.open")),
        }
    }

    /// What `process` asks the person for: `name` in the answer says it.
    fn asks(&self, process: String, state: Option<api::ProcessState>) -> Result<Message> {
        use api::process_state::State;
        let state = state.unwrap_or_default();
        let h = Header { code: process.clone(), ..Default::default() };
        match state.state {
            Some(State::NeedKey(_)) => Ok(control::reply(Header { name: "key".into(), ..h }, Vec::new())),
            Some(State::Preview(p)) => {
                let list = moving(state.version, p);
                let list = serde_json::to_vec(&list).context(cbb_core::en!("the state does not encode"))?;
                Ok(control::reply(Header { name: "list".into(), ..h }, list))
            }
            Some(State::Done(_)) => {
                self.ask(Op::ProcessClose(api::ProcessClose { process }))?;
                Ok(control::reply(Header { status: Some(self.status()?), ..Default::default() }, Vec::new()))
            }
            state => self.sheet(process, state),
        }
    }

    /// The recovery key of the group that `process` makes or takes over.
    fn sheet(&self, process: String, state: Option<api::process_state::State>) -> Result<Message> {
        let Some(api::process_state::State::ShowRecovery(r)) = state else {
            return Err(Error::msg(cbb_core::en!("the group is made already, and its recovery key shows no more")));
        };
        let sheet = json!({ "sheet": r.text.join("\n"), "qr": r.qr });
        let sheet = serde_json::to_vec(&sheet).context(cbb_core::en!("the recovery key does not encode"))?;
        Ok(control::reply(Header { code: process, name: "sheet".into(), ..Default::default() }, sheet))
    }

    /// What the person did about the recovery key of the group that the
    /// process `code` makes or takes over: `name` says it. The answer is what it
    /// asks for next, or this computer's status once the group is here. `show`
    /// answers the same again.
    fn recovery_key(&self, h: &Header, payload: &[u8]) -> Result<Message> {
        use api::process_answer::{Answer, Card, LeaveOut, Sheet, sheet};
        let process = h.code.clone();
        let now =
            || match self.ask(Op::ProcessNext(api::ProcessNext { process: process.clone(), ..Default::default() })) {
                Ok(R::ProcessState(s)) => Ok(s),
                Ok(_) => Err(other_answer("process.next")),
                Err(e) => Err(e),
            };
        let typed = || String::from_utf8_lossy(payload).into_owned();
        let answer = match h.name.as_str() {
            "show" => {
                let s = now()?;
                return self.asks(process, Some(s));
            }
            "close" => {
                self.ask(Op::ProcessClose(api::ProcessClose { process }))?;
                return done();
            }
            "saved" => Answer::Saved(true),
            "skip" => Answer::Skip(true),
            "yubikey" => Answer::Card(Card { pin: typed(), slot: slot(&h.value)?, ..Default::default() }),
            "key" => Answer::Sheet(Sheet { sheet: Some(sheet::Sheet::Text(typed())) }),
            "leave" => {
                let list = match now()?.state {
                    Some(api::process_state::State::Preview(p)) => moving(0, p).devices,
                    _ => Vec::new(),
                };
                let id = |t: &String| match fitting(&list, t.trim(), |d| (&d.name, &d.id))? {
                    Some(d) => Ok(crate::releases::unhex(&d.id).unwrap_or_default()),
                    None => {
                        Err(Error::msg(cbb_core::en!("no device {} in this copy of the group", format!("{:?}", t))))
                    }
                };
                Answer::LeaveOut(LeaveOut { devices: h.leave.iter().map(id).collect::<Result<_>>()? })
            }
            // To the list that the person saw, which `seq` says.
            "yes" => Answer::Confirm(true),
            n => return Err(Error::msg(cbb_core::en!("no such answer about a recovery key: {}", format!("{n:?}")))),
        };
        self.ask(Op::ProcessAnswer(api::ProcessAnswer {
            process: process.clone(),
            answer: Some(answer),
            version: h.seq,
        }))?;
        let s = now()?;
        self.asks(process, Some(s))
    }

    /// cbb paste -on.
    fn paste_on(&self, h: &Header, payload: &[u8]) -> Result<Message> {
        let (secret, media) = match h.kind.as_str() {
            "" | "text" => (false, false),
            "secret" => (true, false),
            "media" => (false, true),
            k => {
                return Err(Error::msg(cbb_core::en!(
                    "a paste is a text or a hidden text, not {}",
                    format!("{:?}", k)
                )));
            }
        };
        let typed = match h.method.as_str() {
            "" | "paste" => false,
            "type" => true,
            m => return Err(Error::msg(cbb_core::en!("a paste is pasted or typed, not {}", format!("{:?}", m)))),
        };
        if h.device.is_empty() {
            return Err(Error::msg(PASTE_HERE));
        }
        let what = if !media {
            command_send::paste::What::Text(remotepaste::to_paste(&String::from_utf8_lossy(payload))?)
        } else if h.value.is_empty() {
            command_send::paste::What::Copy(self.media_held()?)
        } else {
            command_send::paste::What::Copy(crate::releases::unhex(&h.value).unwrap_or_default())
        };
        let paste = command_send::Paste { what: Some(what), secret, r#type: typed, enter: h.enter };
        self.tell_other(h, PASTE_HERE, Command::Paste(paste))
    }

    /// Where this device's sync stands.
    fn standing(&self, op: Op) -> Result<Message> {
        let R::Standing(s) = self.ask(op)? else { return Err(other_answer("clip.standing")) };
        let left = |on: bool, until: u64| match (on, until) {
            (false, _) | (_, 0) => 0,
            (true, ms) => i64::try_from(ms).unwrap_or(i64::MAX).saturating_sub(uptime::wall_ms()).max(1),
        };
        let standing = Standing {
            sync_off: s.sync_off,
            sync_off_ms: left(s.sync_off, s.sync_off_until_ms),
            muted: s.muted,
            muted_ms: left(s.muted, s.muted_until_ms),
        };
        Ok(control::reply(Header { standing: Some(standing), ..Default::default() }, Vec::new()))
    }

    /// The text of this computer's clipboard.
    fn paste(&self) -> Result<Message> {
        let Some((text, kind)) = self.clipboard.text() else {
            return Err(Error::msg(if self.clipboard.is_media() {
                cbb_core::en!("the clipboard holds images or files without a text; cbb paste -o DIR saves them")
            } else {
                cbb_core::en!("the clipboard is empty")
            }));
        };
        Ok(control::reply(Header { kind: kind_name(kind).into(), ..Default::default() }, text.as_bytes().to_vec()))
    }

    /// The tiles, after the user's change of them.
    fn tiles(&self, h: &Header) -> Result<Message> {
        let op = match (h.op.as_str(), &h.arrange) {
            ("arrange", Some(v)) => Op::DevicesArrange(arrangement(v)?),
            ("arrange", None) => return Err(Error::msg(cbb_core::en!("arrange: which change?"))),
            _ => Op::DevicesView(api::DevicesView {}),
        };
        let R::DevicesView(v) = self.ask(op)? else { return Err(other_answer("devices.view")) };
        let v = view(v, &self.devices()?);
        Ok(control::reply(Header { view: Some(v), ..Default::default() }, Vec::new()))
    }

    /// cbb global: sync over the internet.
    fn away(&self, h: &Header) -> Result<Message> {
        self.ask(match h.name.as_str() {
            "" => return self.away_said(),
            "off" if !h.device.is_empty() => {
                const HERE: &str = cbb_core::en!("-on names this device; cbb global off turns it off here");
                return self.tell_other(h, HERE, Command::AwayOff(command_send::Empty {}));
            }
            "on" | "off" => Op::AwaySet(api::AwaySet { on: h.name == "on", consent: h.consent }),
            "relay" => Op::AwayRelays(api::AwayRelays { relays: h.relays.clone(), consent: h.consent }),
            "hub" | "hub-off" => {
                let on = h.name == "hub";
                if !h.device.is_empty() && h.addrs.is_empty() && !h.forward_only {
                    let d = self.find(&h.device)?;
                    if !d.this {
                        if !on && !h.force {
                            self.engine().not_the_last_hub(&self.id_of(&h.device)?).map_err(error)?;
                        }
                        return named(self.tell(&d, Command::Relay(command_send::Relay { on }))?);
                    }
                }
                let device = if h.device.is_empty() { Vec::new() } else { self.id_of(&h.device)? };
                let (addrs, forward_only, force) = (h.addrs.clone(), h.forward_only, h.force);
                Op::AwayServe(api::AwayServe { device, on, addrs, forward_only, force, ..Default::default() })
            }
            "move" => {
                const HERE: &str = cbb_core::en!("this device is the hub: name the one that takes its place");
                let taken = self.tell_other(h, HERE, Command::Relay(command_send::Relay { on: true }))?;
                self.ask(Op::AwayServe(api::AwayServe { on: false, force: true, ..Default::default() }))?;
                let mut now = self.away_said()?;
                now.header.name = taken.header.name;
                return Ok(now);
            }
            n => return Err(Error::msg(cbb_core::en!("unknown operation {}", format!("{:?}", n)))),
        })?;
        self.away_said()
    }

    fn away_said(&self) -> Result<Message> {
        let status = Status { away: Some(self.away_status()?), ..Default::default() };
        Ok(control::reply(Header { status: Some(status), ..Default::default() }, Vec::new()))
    }

    /// How the way over the internet stands here.
    pub(super) fn away_status(&self) -> Result<control::Away> {
        let R::Away(a) = self.ask(Op::AwayStatus(api::AwayStatus {}))? else {
            return Err(other_answer("away.status"));
        };
        let problem = |message, details| control::Problem { message, details };
        let at = a.relay.unwrap_or_default();
        Ok(control::Away {
            on: a.on,
            serving: a.serving,
            hub: a.hub.map(|d| if d.name.is_empty() { hex(&d.id) } else { d.name }).unwrap_or_default(),
            address: at.endpoint,
            connected: at.connected,
            most_text: at.most_text,
            servers: self.engine().hub_hosts().map_err(error)?,
            port: if a.on { self.hub.port().unwrap_or_default() } else { 0 },
            shares_user: a.serving && !self.hub.apart(),
            closed: a.serving && !self.hub.apart() && self.hub.closed(),
            problem: problem(at.error, at.detail),
            hub_problem: problem(a.error, a.detail),
        })
    }

    /// Answers an operation about the group or its clipboard; None for any
    /// other.
    pub(super) fn group_request(&self, m: &Message) -> Option<Result<Message>> {
        let h = &m.header;
        Some(match h.op.as_str() {
            "copy" => String::from_utf8(m.payload.clone())
                .context(cbb_core::en!("the text is not UTF-8"))
                .and_then(|text| self.send(text, kind_of(&h.kind)?, via_of(&h.via)?).map_err(error))
                // Whether it left this device.
                .and_then(|_| self.standing(Op::ClipStanding(api::ClipStanding {}))),
            "paste" => self.needs_group().and_then(|()| self.paste()),
            "devices" => {
                self.devices().map(|devices| control::reply(Header { devices, ..Default::default() }, Vec::new()))
            }
            "view" | "arrange" => self.tiles(h),
            "files" => self.files_next(),
            "files_took" => self.files_took(h),
            "muted" => self.standing(Op::ClipStanding(api::ClipStanding {})),
            "sync" => self.sync(h),
            "mute" | "unmute" => self.mute(h),
            "paste_on" => self.paste_on(h, &m.payload),
            "action_on" => self.action_on(h),
            "actions_off" => self
                .needs_group()
                .and_then(|()| {
                    self.turn_off(h, "the quick actions", &Command::ActionsOff(command_send::Empty {}), || {
                        self.actions_off()?;
                        (self.log)("cbb: the quick actions are off here");
                        Ok(())
                    })
                })
                .and_then(|()| Ok(self.action_reply(&actions::load(&self.state_dir)?))),
            "away" => self.away(h),
            "hubs" => h
                .hubs
                .iter()
                .map(|d| self.id_of(d))
                .collect::<Result<Vec<_>>>()
                .and_then(|hubs| self.ask(Op::AwayHubs(api::AwayHubs { hubs })))
                .and_then(|_| done()),
            "network" => self.network_is_home(),
            "entries" | "entries_get" => {
                self.needs_group().and_then(|()| Err(error(not_written("the way over the internet"))))
            }
            "remove"
            | "rename"
            | "dismiss"
            | "ttl"
            | op::KEY_LEVEL
            | op::MAKE_ADMIN
            | op::TAKE_ADMIN
            | op::GROUP_COPY
            | op::ADMINS_ALONE
            | op::ASK_AGAIN
            | op::LEAVE => self.change(h),
            op::RECOVERY_ERASE => self.erase_key(h, &m.payload),
            op::NEW => {
                // A device that may hold no key of a group's hears why first.
                let may = if self.in_group() { Ok(()) } else { crate::admin::keys_allowed() };
                may.and_then(|()| self.new_group(h))
            }
            op::RECOVERY_KEY => self.recovery_key(h, &m.payload),
            op::RECOVER => self.recover(h),
            "pair" => self.pair(&m.header, &m.payload),
            "join" => self.join(h, &m.payload),
            op::PROCESS => self.process(h, &m.payload),
            "invite" => self.begin(process_open::Kind::Invite(process_open::Invite::default())),
            _ => return None,
        })
    }

    /// cbb sync on or off, here or on another device.
    fn sync(&self, h: &Header) -> Result<Message> {
        let on = h.on.ok_or_else(|| Error::msg(cbb_core::en!("sync needs on, true or false")))?;
        if h.device.is_empty() {
            if on && h.for_ms != 0 {
                return Err(Error::msg(cbb_core::en!("a time goes only with cbb sync off")));
            }
            return self.standing(Op::ClipSync(api::ClipSync { on, for_ms: for_ms(h.for_ms)? }));
        }
        if h.for_ms != 0 {
            return Err(Error::msg(cbb_core::en!("-on turns another device's sync on or off with no time")));
        }
        let command =
            if on { Command::SyncOn(command_send::Empty {}) } else { Command::SyncOff(command_send::Mute::default()) };
        const HERE: &str = cbb_core::en!("-on names this device; cbb sync without it turns its own sync on or off");
        self.tell_other(h, HERE, command)
    }

    /// cbb mute and cbb unmute, which name a device: another one, or this
    /// one, whose user may end what another device began.
    fn mute(&self, h: &Header) -> Result<Message> {
        if h.device.is_empty() {
            return Err(Error::msg(cbb_core::en!("cbb mute and cbb unmute name a device with -on")));
        }
        let command = if h.op == "mute" {
            Command::Mute(command_send::Mute { for_ms: for_ms(h.for_ms)? })
        } else {
            Command::Unmute(command_send::Empty {})
        };
        named(self.tell(&self.find(&h.device)?, command)?)
    }

    fn action_on(&self, h: &Header) -> Result<Message> {
        if !crate::actions::valid_name(&h.name) {
            return Err(Error::msg(cbb_core::en!("{} is not an action's name", format!("{:?}", h.name))));
        }
        const HERE: &str = cbb_core::en!("an action runs on another device; here, do it yourself");
        self.tell_other(h, HERE, Command::Action(command_send::Action { id: h.name.clone() }))
    }

    /// The recovery key that moved the group here goes from its YubiKey.
    fn erase_key(&self, h: &Header, pin: &[u8]) -> Result<Message> {
        let pin = String::from_utf8_lossy(pin).into_owned();
        let card = Some(api::process_answer::Card { pin, ..Default::default() });
        self.ask(Op::RecoveryErase(api::RecoveryErase { id: h.value.clone(), card }))?;
        done()
    }

    /// The changes of the group and of its settings.
    fn change(&self, h: &Header) -> Result<Message> {
        let device = || self.id_of(&h.device);
        let answer = self.ask(match h.op.as_str() {
            "remove" => {
                let others = h.leave.iter().map(|d| self.id_of(d)).collect::<Result<Vec<_>>>()?;
                Op::MembersRemove(api::MembersRemove { device: device()?, others })
            }
            "rename" => Op::DevicesDisplayName(api::DevicesDisplayName { device: device()?, name: h.name.clone() }),
            "dismiss" => Op::GroupDismiss(api::GroupDismiss { id: h.value.clone() }),
            "ttl" => {
                let (copy_ms, secret_ms) = ttl_values(&h.value)?;
                Op::GroupLifetimes(api::GroupLifetimes { copy_ms, secret_ms })
            }
            op::KEY_LEVEL => {
                let level = match h.value.as_str() {
                    "proven" => api::KeyLevel::KeyProven,
                    "hardware" => api::KeyLevel::KeyHardware,
                    _ => return Err(Error::msg(cbb_core::en!("the key level is proven or hardware"))),
                };
                Op::GroupKeyLevel(api::GroupKeyLevel { level: level as i32 })
            }
            op::MAKE_ADMIN => Op::AdminsMake(api::AdminsMake { device: device()? }),
            op::TAKE_ADMIN => Op::AdminsTake(api::AdminsTake { device: device()? }),
            op::GROUP_COPY => Op::MembersKeepCopy(api::MembersKeepCopy { device: device()?, on: h.on.unwrap_or(true) }),
            op::ADMINS_ALONE => {
                let on = h.on.ok_or_else(|| Error::msg(cbb_core::en!("admins_alone needs on, true or false")))?;
                Op::AdminsAlone(api::AdminsAlone { on })
            }
            op::ASK_AGAIN => Op::AdminsAskAgain(api::AdminsAskAgain { device: device()? }),
            op::LEAVE => Op::GroupLeave(api::GroupLeave { close: h.close, without_closing: h.without_closing }),
            n => return Err(Error::msg(cbb_core::en!("unknown operation {}", format!("{:?}", n)))),
        })?;
        let name = |d: Option<api::DeviceRef>| d.map(|d| d.name).unwrap_or_default();
        named(match answer {
            R::GroupLeave(r) => {
                return Ok(control::reply(Header { close: r.closed, ..Default::default() }, Vec::new()));
            }
            R::MembersRemove(r) => r.device.into_iter().chain(r.others).map(|d| d.name).collect::<Vec<_>>().join(", "),
            R::AdminsMake(r) => name(r.device),
            R::AdminsTake(r) => name(r.device),
            R::MembersKeepCopy(r) => name(r.device),
            R::AdminsAskAgain(r) => name(r.device),
            _ => String::new(),
        })
    }

    /// The status op's answer: what the engine says of the group, and what
    /// this computer has besides. A group that ends or begins between its
    /// questions has it asked anew.
    pub(super) fn status(&self) -> Result<Status> {
        loop {
            let inside = self.in_group();
            let status = self.status_once(inside);
            if self.in_group() == inside {
                return status;
            }
        }
    }

    fn status_once(&self, inside: bool) -> Result<Status> {
        let peripherals = self.peripherals.status();
        let here = Status {
            role: "member".into(),
            os: crate::admin::os_name().into(),
            version: VERSION.into(),
            keyboard: peripherals.as_ref().and_then(|p| p.keyboard.clone()),
            tvs: peripherals.map(|p| p.tvs).unwrap_or_default(),
            bug: self.bugs.waiting(),
            why: self.why()?,
            notices: self.notices(),
            ..Default::default()
        };
        if !inside {
            return Ok(Status { role: String::new(), left_old_group: self.left_old, ..here });
        }
        let R::EngineStatus(e) = self.ask(Op::EngineStatus(api::EngineStatus {}))? else {
            return Err(other_answer("engine.status"));
        };
        // Why a group stopped by an error says the error (`here`).
        let broken = here
            .why
            .iter()
            .any(|w| ["broken", "damaged", "disk_full", "key_lost", "group_older"].contains(&w.code.as_str()));
        let g = match self.ask(Op::GroupSnapshot(api::GroupSnapshot {})) {
            Ok(R::GroupSnapshot(g)) => g,
            Ok(_) => return Err(other_answer("group.snapshot")),
            Err(_) if broken => api::GroupSnapshotResult::default(),
            Err(e) => return Err(e),
        };
        let release = self.releases.version(uptime::wall_ms()).unwrap_or_default();
        let update = if crate::releases::offered(&release) { release.clone() } else { String::new() };
        let ms = |v: u64| i64::try_from(v).unwrap_or(i64::MAX);
        let standing = match self.ask(Op::ClipStanding(api::ClipStanding {})) {
            Ok(R::Standing(s)) => s,
            Ok(_) => return Err(other_answer("clip.standing")),
            Err(_) if broken => api::Standing::default(),
            Err(e) => return Err(e),
        };
        let away = match self.away_status() {
            Err(e) if !broken => return Err(e),
            a => a.ok(),
        };
        // A group that stopped by an error answers its error and no devices.
        let peers = self.devices().unwrap_or_default().into_iter().filter(|d| d.online && !d.this).collect();
        Ok(Status {
            device: e.device.map(|d| hex(&d.id)).unwrap_or_default(),
            group: e.group,
            peers,
            mode: if standing.sync_off { "own" } else { "shared" }.into(),
            sync_until_ms: ms(standing.sync_off_until_ms),
            muted: standing.muted,
            muted_until_ms: ms(standing.muted_until_ms),
            paste: self.paste_status(),
            hub_allow: self.hub.allowed(),
            away,
            key_level: "hardware".into(),
            keys_in: self.keys_in.lock().unwrap().clone(),
            owner_key: g.owner_key,
            ttl_ms: ms(g.copy_ttl_ms),
            secret_ttl_ms: ms(g.secret_ttl_ms),
            admins_alone: g.admins_alone,
            update_command: if update.is_empty() { String::new() } else { crate::update::install_command() },
            release,
            update,
            actions: action_status(&actions::load(&self.state_dir).unwrap_or_default()),
            media: Some(self.media_status()),
            port: self.port.load(Ordering::SeqCst).into(),
            quiet: self.quiet(),
            ..here
        })
    }

    /// The notices of the group and of this computer, as the tray reads them;
    /// none in no group.
    fn notices(&self) -> Vec<Value> {
        let Ok(R::GroupNotices(n)) = self.ask(Op::GroupNotices(api::GroupNotices {})) else { return Vec::new() };
        let notice =
            |n: api::Notice| json!({ "id": n.id, "kind": n.kind, "args": n.args, "dismissable": n.dismissable });
        n.notices.into_iter().map(notice).collect()
    }

    /// The names of the group's devices, which a bug report replaces.
    pub(super) fn device_names(&self) -> Vec<String> {
        let devices = self.devices().unwrap_or_default();
        devices.into_iter().map(|d| d.name).filter(|n| !n.is_empty()).collect()
    }
}

#[cfg(all(test, unix))]
mod tests;
