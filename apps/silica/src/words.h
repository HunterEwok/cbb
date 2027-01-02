// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's own words for an error of the engine or of the shared logic of
// the screens, by its code (docs/reference/errors.md); its message is an
// English fallback, which goes to the details.
#pragma once

#include "errors.h"

#include <QString>
#include <QVariantMap>

namespace Words {

// The words for a command that the device with this name refused, or did not
// answer; why is the code with or without its "command/".
QString refused(const QString &why, const QString &device);
// The words for the error (cbb.api.v1.Error); device is the name of the other
// device that it is about, if it is about one.
QString of(const QVariantMap &error, const QString &device = QString());
// The error as the app shows it; what says where it came from.
Failure failure(const QVariantMap &error, const QString &what, const QString &device = QString());

} // namespace Words
