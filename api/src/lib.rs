// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The app API of cbb (docs/api.md): the messages an app and the engine on
//! the same device exchange, over the service's socket or through ffi.
//! The types are generated from the Protobuf schema in `api/proto`; the
//! engines and the contract tests (`testdata/api`) use them.
#![no_std]

extern crate alloc;

/// Version 1 of the API: package `cbb.api.v1`.
#[allow(clippy::all, clippy::pedantic, missing_docs)]
pub mod v1 {
    include!("v1.rs");
}

/// The API version this crate speaks (`Request.api`, `EngineHelloResult.api`).
pub const API: u32 = 1;
