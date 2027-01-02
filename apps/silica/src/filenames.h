// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The names of a copy's files (docs/protocol.md, section 1): the app makes
// the names of the files that the person chose ones every system takes,
// before they go to the engine, which refuses any other.
#pragma once

#include <QSet>
#include <QString>

namespace FileNames {

// The most bytes of a path and of one name in it.
const int maxPath = 16 * 1024;
const int maxName = 765;

// A name that every system takes, made of one that a system gave: what it may
// not hold becomes "_", a device name of Windows gets "_" after its base and
// one that ends in a dot or a space gets "_" after it. It loses characters at
// its end until it has at most maxName bytes.
QString clean(const QString &given);

// clean beside the names of the same folder in taken, which gets it: one that
// is taken, in any case, gets " (2)" and so on before its extension.
QString freeName(const QString &given, QSet<QString> *taken);

// A name beside which nothing lies in the folder yet: "a (2).txt".
QString freeIn(const QString &folder, const QString &name);

// Whether a receiver can write a path of clean names.
bool fitsPath(const QString &path);

// What the gallery takes it as, by its name: "image", "video" or "".
QString media(const QString &name);

} // namespace FileNames
