// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Where the phone keeps its group: the engine's folder, group/ in the app's
// data folder, which the engine keeps itself and empties when the phone
// leaves (group.leave), while the keys stay in the key store and cbb.log
// beside it. The phones of 0.6 before the engine kept the group's files in
// the data folder itself, with member.json naming the group: the app moves
// them into group/ once. A group made before 0.6, which this version no
// longer runs (D-126), stays where it was until the phone leaves it.
#pragma once

#include "errors.h"

#include <QString>

namespace Membership {

// The app's data folder.
QString directory();
// The engine's folder in it.
QString engineDirectory();

// Whether the saved group was made before 0.6: a member.json that names no
// group of 0.6.
bool before06();

// Moves the files of a group of 0.6 kept before the engine into the
// engine's folder, and member.json last; nothing when there are none.
// False with failure set when a file does not move: the next start tries
// again.
bool moveToEngine(Failure *failure);

// Leaves a group made before 0.6: deletes every file its member kept, then
// member.json, so that a leave cut short still shows the group and can be
// done again.
bool removeBefore06(Failure *failure);

} // namespace Membership
