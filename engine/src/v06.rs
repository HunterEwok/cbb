// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the engines on the core 0.6 share, in the app (`ffi/src/engine/v06.rs`)
//! and in the service (`member/src/service/api.rs`): reading the core's
//! JSON answers, its errors, and turning its answers and events into the
//! API's messages ([`convert`]). It goes away with the core 0.6.

use cbb_api::v1 as api;
use serde_json::Value;

use crate::error::{self, Details};

pub mod convert;

/// A field of a JSON object, or null: the core's answers are read without
/// indexing.
pub trait At {
    fn at(&self, key: &str) -> &Value;
}

impl At for Value {
    fn at(&self, key: &str) -> &Value {
        self.get(key).unwrap_or(&Value::Null)
    }
}

/// Sets a field of a JSON object; a value that is no object stays as it is.
pub fn put(v: &mut Value, key: &str, val: Value) {
    if let Some(o) = v.as_object_mut() {
        o.insert(key.to_string(), val);
    }
}

/// Whether a failure of the core 0.6 is a rule's refusal or something that
/// may work when tried again: the core 0.6 says it in words only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Refused,
    Failed,
}

/// The `ok` of an answer `{"ok"}` or `{"error"}` of the core 0.6.
pub fn json_answer(b: &[u8], kind: Kind) -> Result<Value, api::Error> {
    let v: Value = serde_json::from_slice(b).map_err(|e| error::bug("engine/answer", e.to_string()))?;
    if let Some(ok) = v.get("ok") {
        return Ok(ok.clone());
    }
    Err(core_error(v.at("error"), kind))
}

/// An error of the core 0.6, `{message, details}` or a text.
pub fn core_error(e: &Value, kind: Kind) -> api::Error {
    let (message, details) = match e {
        Value::String(s) => (s.clone(), String::new()),
        e => (
            e.at("message").as_str().unwrap_or("The core gave no reason.").to_string(),
            e.at("details").as_str().unwrap_or_default().to_string(),
        ),
    };
    if details.contains("not in this version") || message.contains("not in this version") {
        // The details keep the core's own words and its cause.
        let said = if details.is_empty() { message } else { format!("{message}: {details}") };
        return error::unavailable(&said);
    }
    let (code, kind) = match kind {
        Kind::Refused => ("core/refused", api::error::Kind::Refused),
        Kind::Failed => ("core/failed", api::error::Kind::Failed),
    };
    api::Error { code: code.into(), kind: kind as i32, message, details }
}

/// process.read_invite on the core 0.6: the core's `read_invite`, the same
/// in every engine.
pub fn read_invite(r: &api::ProcessReadInvite) -> Result<api::ProcessReadInviteResult, api::Error> {
    let req = serde_json::json!({ "abi": 1, "op": "read_invite", "args": { "text": r.invite } });
    let v = json_answer(&cbb_core::api::call(req.to_string().as_bytes()), Kind::Refused)?;
    if let Some(i) = v.get("invitation") {
        return Ok(api::ProcessReadInviteResult { phone: i.at("phone").as_bool().unwrap_or(false) });
    }
    let refused = v.at("refused");
    Err(error::refused(
        "join/not_invite",
        refused.at("message").as_str().unwrap_or("This is not an invitation of CBB."),
    )
    .details(refused.at("reason").as_str().unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_this_version_lacks_keeps_the_cores_words_and_cause() {
        let e = core_error(
            &serde_json::json!({
                "message": "the admin's action \"x\" does not work in this build yet",
                "details": "the admin's action \"x\" is not in this version",
            }),
            Kind::Failed,
        );
        assert_eq!(e.code, "engine/unavailable");
        assert!(e.details.contains("does not work in this build yet"), "{}", e.details);
        assert!(e.details.contains("is not in this version"), "{}", e.details);
        let e = core_error(&serde_json::json!("x is not in this version"), Kind::Refused);
        assert_eq!((e.code.as_str(), e.details.as_str()), ("engine/unavailable", "x is not in this version"));
    }
}
