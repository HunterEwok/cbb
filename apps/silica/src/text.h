// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's words, by their names in apps/l10n: each app has the same names,
// so a text is fixed for all of them at once (tools/strings).
#pragma once

#include <QString>
#include <QStringList>

namespace Text {

// The text of this name in the person's language, with these in its places
// %1, %2 and so on.
QString of(const char *name, const QStringList &with = QStringList());

} // namespace Text
