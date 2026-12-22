// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the service's engine on the core 0.6 (`member/src/service/api.rs`)
//! needs of the API: turning the core's answers and events into the API's
//! messages ([`convert`]). It goes away with the core 0.6.

use cbb_api::v1 as api;

use crate::error::{self, Details};
pub use crate::json::{At, Kind, core_error, json_answer, put};

pub mod convert;

/// process.read_invite on the core 0.6: the core's `read_invite`.
pub fn read_invite(r: &api::ProcessReadInvite) -> Result<api::ProcessReadInviteResult, api::Error> {
    let req = serde_json::json!({ "abi": 1, "op": "read_invite", "args": { "text": r.invite } });
    let v = json_answer(&cbb_core::api::call(req.to_string().as_bytes()), Kind::Refused)?;
    if v.get("invitation").is_some() {
        return Ok(api::ProcessReadInviteResult {});
    }
    let refused = v.at("refused");
    Err(error::refused(
        "join/not_invite",
        refused.at("message").as_str().unwrap_or("This is not an invitation of CBB."),
    )
    .details(refused.at("reason").as_str().unwrap_or_default()))
}
