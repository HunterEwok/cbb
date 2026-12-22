// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The operations of the app API that keep no state (docs/api.md, "The
//! host's operations"): a key and a signature, a QR code, a release's
//! signatures. The core answers them by its JSON requests.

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
        Op::HostPushKey(_) | Op::HostPushLimits(_) | Op::HostPushRegistration(_) | Op::HostPushOpen(_) => {
            return Err(error::not_written("pushes"));
        }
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
