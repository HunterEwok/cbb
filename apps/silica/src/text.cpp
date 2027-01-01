// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "text.h"

#include <QtGlobal>

namespace Text {

QString of(const char *name, const QStringList &with)
{
    const QString text = qtTrId(name);
    // In one pass, as a device's name may hold a "%1" too.
    QString out;
    for (int i = 0; i < text.size(); ++i) {
        const int n = text.at(i) == QLatin1Char('%') && i + 1 < text.size() ? text.at(i + 1).digitValue() : 0;
        if (n < 1 || n > with.size()) {
            out += text.at(i);
            continue;
        }
        out += with.at(n - 1);
        ++i;
    }
    return out;
}

} // namespace Text
