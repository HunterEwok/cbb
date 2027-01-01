// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Why a remote paste or a quick action was not carried out here, as the
//! sender hears it.

use crate::error::Error;

/// Why it was not done: a refusal, whose reason goes to the sender
/// as it is with the word of the catalogue it is (`cbb_core::refusal`,
/// empty when none fits), or a failure, whose cause goes to the log and the
/// detail.
#[derive(Debug)]
pub enum Fail {
    Refused { why: &'static str, reason: String },
    Failed(Error),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Fail {
        Fail::Failed(e)
    }
}

/// A refusal that no word of the catalogue names.
pub(crate) fn refuse<T>(reason: impl Into<String>) -> std::result::Result<T, Fail> {
    refuse_as("", reason)
}

/// A refusal the catalogue's word why names, so that the sender says in
/// its language what to do.
pub(crate) fn refuse_as<T>(why: &'static str, reason: impl Into<String>) -> std::result::Result<T, Fail> {
    Err(Fail::Refused { why, reason: reason.into() })
}
