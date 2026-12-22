// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The operations of the app API that keep no state (docs/api.md, "The
//! host's operations"): a key and a signature, a QR code, a release's
//! signatures, and a push's registration and opening. The core answers them
//! by its JSON requests.

use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::bytes::b64;
use cbb_engine::Answer;
use cbb_engine::error::{self, Details};
use cbb_engine::json::{At, Kind, b64_field, json_answer, put, text};
use serde_json::{Value, json};

/// Answers `op`, or says that a device in an app has no such operation.
pub(super) fn call(op: Op) -> Answer {
    let core = |req: Value| json_answer(&cbb_core::api::call(req.to_string().as_bytes()), Kind::Refused);
    Ok(match op {
        Op::HostNewDeviceKey(_) => {
            let a = core(json!({ "abi": 1, "op": "new_device_key" }))?;
            R::HostNewDeviceKey(api::HostNewDeviceKeyResult {
                pkcs8: b64_field(a.at("pkcs8")),
                public: b64_field(a.at("public")),
            })
        }
        Op::HostSignDigest(d) => {
            let a = core(json!({ "abi": 1, "op": "sign_digest", "args": {
                "pkcs8": b64::encode(&d.pkcs8), "digest": b64::encode(&d.digest) } }))?;
            R::HostSignDigest(api::HostSignDigestResult { sig: b64_field(a.at("sig")) })
        }
        Op::HostQrRead(q) => {
            let a = json_answer(
                &crate::qr::read(&q.gray, q.width as usize, q.height as usize, q.stride as usize),
                Kind::Refused,
            )?;
            let texts = a.at("texts").as_array().map(|t| t.iter().map(text).collect());
            R::HostQrRead(api::HostQrReadResult { texts: texts.unwrap_or_default() })
        }
        Op::HostReleaseNamed(n) => {
            let a = core(json!({ "abi": 1, "op": "release_named", "args": { "channel": b64::encode(&n.channel) } }))?;
            R::HostReleaseNamed(api::HostReleaseNamedResult { release: text(a.at("release")) })
        }
        Op::HostPushKey(_) => {
            let a = core(json!({ "abi": 1, "op": "push_key" }))?;
            R::HostPushKey(api::HostPushKeyResult {
                key: b64_field(a.at("key")),
                send_key: b64_field(a.at("send_key")),
                slot: b64_field(a.at("slot")),
            })
        }
        Op::HostPushLimits(l) => {
            let a = core(json!({ "abi": 1, "op": "push_limits", "args": { "env": l.env } }))?;
            let n = |k: &str| a.at(k).as_u64().unwrap_or_default() as u32;
            R::HostPushLimits(api::HostPushLimitsResult {
                known: a.at("known").as_bool().unwrap_or(false),
                body: n("body"),
                token: n("token"),
                kinds: n("kinds"),
            })
        }
        Op::HostPushRegistration(r) => R::HostPushRegistration(push_registration(&core, r)?),
        Op::HostPushOpen(o) => R::HostPushOpen(push_open(&core, o)?),
        Op::HostReleaseCheck(c) => R::HostReleaseCheck(release_check(&core, c)?),
        _ => return Err(error::unavailable("this operation in the app")),
    })
}

/// The core's JSON for bytes that hold JSON, null when empty.
fn json_bytes(b: &[u8], what: &str) -> Result<Value, api::Error> {
    if b.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(b)
        .map_err(|e| error::refused("api/args", &format!("The {what} does not decode.")).details(e.to_string()))
}

fn push_registration(
    core: &impl Fn(Value) -> Result<Value, api::Error>,
    r: api::HostPushRegistration,
) -> Result<api::HostPushRegistrationResult, api::Error> {
    use api::host_push_registration::Target;
    let opt = |b: &[u8]| (!b.is_empty()).then(|| b64::encode(b));
    let mut args = json!({
        "now_ms": r.now_ms, "restart": r.restart, "kinds": r.kinds,
        "key": opt(&r.key), "send_key": opt(&r.send_key), "slot": opt(&r.slot),
        "face": opt(&r.face), "challenge": opt(&r.challenge),
    });
    if r.highest_seq != 0 {
        put(&mut args, "highest_seq", json!(r.highest_seq));
    }
    if r.env != 0 {
        put(&mut args, "env", json!(r.env));
    }
    match r.target {
        Some(Target::Token(t)) => put(&mut args, "token", json!(b64::encode(&t))),
        Some(Target::Unifiedpush(u)) => put(
            &mut args,
            "unifiedpush",
            json!({ "url": u.url, "p256dh": b64::encode(&u.p256dh), "auth": b64::encode(&u.auth) }),
        ),
        None => {}
    }
    let a = core(json!({ "abi": 1, "op": "push_registration", "args": args }))?;
    Ok(api::HostPushRegistrationResult {
        frame: b64_field(a.at("frame")),
        seq: a.at("seq").as_u64().unwrap_or_default(),
        highest: a.at("highest").as_u64().unwrap_or_default(),
        key_hint: b64_field(a.at("key_hint")),
    })
}

pub(super) fn push_open(
    core: &impl Fn(Value) -> Result<Value, api::Error>,
    o: api::HostPushOpen,
) -> Result<api::HostPushOpenResult, api::Error> {
    use api::host_push_open_result::{Kind, PushCopy, PushEvent, PushWaits};
    let keys: Vec<Value> = o.keys.iter().map(|k| json!({ "key": b64::encode(&k.key), "seq": k.seq })).collect();
    let origins: Vec<Value> = o
        .origins
        .iter()
        .map(|x| json!({ "key": b64::encode(&x.key), "rights": x.rights, "frozen": x.frozen }))
        .collect();
    let sealing: Vec<Value> =
        o.sealing.iter().map(|x| json!({ "epoch": x.epoch, "secret": b64::encode(&x.secret) })).collect();
    let a = core(json!({ "abi": 1, "op": "push_open", "args": {
        "keys": keys, "body": b64::encode(&o.body), "me": b64::encode(&o.me), "origins": origins, "sealing": sealing,
        "too_old": o.too_old, "halted": o.halted, "hints_only": o.hints_only, "now_ms": o.now_ms, "window_ms": o.window_ms } }))?;
    let id = || b64_field(a.at("id"));
    let origin = || b64_field(a.at("origin"));
    let kind = match a.at("kind").as_str().unwrap_or("hint") {
        "copy" => Kind::Copy(PushCopy {
            id: id(),
            origin: origin(),
            r#type: text(a.at("type")),
            secret: a.at("secret").as_bool().unwrap_or(false),
            ttl_ms: a.at("ttl_ms").as_u64().unwrap_or_default(),
            text: text(a.at("text")),
        }),
        "waits" => Kind::Waits(PushWaits { id: id(), origin: origin() }),
        "event" => Kind::Event(PushEvent {
            id: id(),
            event: a.at("event").as_u64().unwrap_or_default(),
            device: b64_field(a.at("device")),
            time_ms: a.at("time_ms").as_u64().unwrap_or_default(),
        }),
        _ => Kind::Hint(true),
    };
    Ok(api::HostPushOpenResult { key_index: a.at("key_index").as_u64().unwrap_or_default() as u32, kind: Some(kind) })
}

pub(super) fn release_check(
    core: &impl Fn(Value) -> Result<Value, api::Error>,
    c: api::HostReleaseCheck,
) -> Result<api::HostReleaseCheckResult, api::Error> {
    use api::host_release_check::What;
    let mut args = json!({ "now_ms": c.now_ms, "name": c.name });
    let seen = json_bytes(&c.seen, "seen state")?;
    if !seen.is_null() {
        put(&mut args, "seen", seen);
    }
    if !c.keys.is_empty() {
        put(&mut args, "keys", json!(b64::encode(&c.keys)));
    }
    if !c.channel.is_empty() {
        put(&mut args, "channel", json!(b64::encode(&c.channel)));
    }
    if !c.roots.is_empty() {
        let roots: Vec<Value> = c
            .roots
            .iter()
            .map(|r| json!({ "alg": r.alg, "key": b64::encode(&r.key), "name": r.name, "use": r.r#use }))
            .collect();
        put(&mut args, "roots", json!(roots));
    }
    let op = match c.what {
        Some(What::Release(r)) => {
            put(&mut args, "release", json!(b64::encode(&r)));
            "release_check"
        }
        Some(What::Status(st)) => {
            put(&mut args, "status", json!(b64::encode(&st)));
            "release_check_status"
        }
        // Without keys.json, the signed entry points as members pass them.
        Some(What::Entries(e)) => {
            put(&mut args, if c.keys.is_empty() { "set" } else { "entries" }, json!(b64::encode(&e)));
            "release_check_entries"
        }
        None => return Err(error::refused("api/args", "The check names no file.")),
    };
    let a = core(json!({ "abi": 1, "op": op, "args": args }))?;
    Ok(api::HostReleaseCheckResult {
        value: a.at("value").to_string().into_bytes(),
        seen: a.at("seen").to_string().into_bytes(),
    })
}
