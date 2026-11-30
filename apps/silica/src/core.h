// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The Rust core's one entry point for what needs no group (docs/core-api.md):
// the keyboard's layouts for the phone as a Bluetooth keyboard, the core's
// version and the check of its panic guard, through cbb_call of ffi/
// (cbb_core.h). Everything about the group goes through the engine
// (engine.h).
#pragma once

#include "errors.h"

#include <QJsonObject>
#include <QJsonValue>

namespace Core {

// The version of the request and answer shapes the app speaks; call refuses
// a core of another.
const int abi = 1;

// Sends the operation op with args (left out when null) and returns the
// answer's ok. A refusal of the core, a core of another ABI or an answer that
// does not read comes back in failure, and ok is then null.
QJsonValue call(const QString &op, const QJsonValue &args, Failure *failure);

// The linked core as `cbb version` names it: "core X, abi N, source S".
QString versionLine(Failure *failure);

// Panics inside the core's guard (cbb_test_panic), as the wrappers' tests
// do: the answer is code 5 `panic`, in failure, and the app goes on.
QJsonValue testPanic(Failure *failure);

} // namespace Core
