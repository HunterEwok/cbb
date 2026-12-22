// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Where the phone keeps its group: the engine's folder, group/ in the app's
// data folder, which the engine keeps itself and empties when the phone
// leaves (group.leave), while the keys stay in the key store and cbb.log
// beside it. A group of CBB 0.6, or of a version before it, is erased at
// the start and never read: the engine erases its own folder, the app the
// keys and what lies in the data folder itself.
#pragma once

#include <QString>
#include <QStringList>

namespace Membership {

// The app's data folder.
QString directory();
// The engine's folder in it.
QString engineDirectory();

// Whether the phone keeps a group of CBB 0.6 or before.
bool oldGroup();

// Deletes that group's files in the data folder, member.json last, so that
// an erasing cut short goes on at the next start. Gives the names that did
// not go.
QStringList eraseOldGroup();

} // namespace Membership
