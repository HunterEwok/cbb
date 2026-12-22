// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The core's entry point for JSON requests (docs/core-api.md) as an engine
//! uses it: reading an answer and its error.

use cbb_api::v1 as api;
use cbb_core::bytes::b64;
use serde_json::Value;

use crate::error;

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

/// Whether a failure of the core is a rule's refusal or something that may
/// work when tried again: its JSON answers say it in words only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Refused,
    Failed,
}

/// The `ok` of an answer `{"ok"}` or `{"error"}` of the core.
pub fn json_answer(b: &[u8], kind: Kind) -> Result<Value, api::Error> {
    let v: Value = serde_json::from_slice(b).map_err(|e| error::bug("engine/answer", e.to_string()))?;
    if let Some(ok) = v.get("ok") {
        return Ok(ok.clone());
    }
    Err(core_error(v.at("error"), kind))
}

/// An error of the core, `{message, details}` or a text.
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

pub fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// The bytes of a base64 text; nothing when it is none.
pub fn b64_field(v: &Value) -> Vec<u8> {
    v.as_str().and_then(b64::decode_str).unwrap_or_default()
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
