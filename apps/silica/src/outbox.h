// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Files that wait on this phone to go to another device (docs/apps.md, "Files
// on phones and tablets"): Share and the pickers copy them here, each choice
// of the person in a folder of its own, and the app sends it from here. What
// was sent goes at once, and what nobody sent, after a day.
#pragma once

#include "errors.h"

#include <QList>
#include <QString>
#include <QStringList>
#include <QVariantList>

// One choice of files, whole.
struct Lot
{
    // Names the lot for as long as it is there; empty for none.
    QString id, folder;
    // Each {path, size, file} (MediaPart).
    QVariantList parts;
};

class Outbox
{
public:
    // The largest copy, all its files together, as in the core; the most files
    // of a copy, and the most bytes of all their paths.
    static const qint64 maxSize = 1ll << 30;
    static const int maxParts = 10000;
    static const int maxPaths = 2 * 1024 * 1024;

    // dir is the outbox; own are the folders of the app itself, whose files
    // nobody may send: a name that another app hands over could mean the
    // group's.
    Outbox(const QString &dir, const QStringList &own, qint64 most = maxSize) : m_dir(dir), m_own(own), m_most(most) {}

    // The lots that wait, the oldest first.
    QList<Lot> lots() const;
    // Erases a lot: it was sent, or the person does not want to send it.
    void remove(const Lot &lot) const;
    // Erases what waited too long, and what was never copied whole.
    void clean() const;
    // The name of a lot that is not there yet: by time, for their order and
    // their age.
    static QString newId();
    // Copies the chosen files (paths or file URLs) into the lot with this name,
    // which waits here only once it is whole: when one cannot be read, there is
    // none, so that nobody sends a part of what the person chose. Blocks; any
    // thread.
    Lot copy(const QString &id, const QStringList &sources, Failure *failure) const;

private:
    Lot read(const QString &id) const;
    bool copyAll(const QString &id, const QString &folder, const QStringList &sources, Failure *failure) const;
    qint64 copyOne(const QString &source, const QString &to, qint64 before, Failure *failure) const;

    QString m_dir;
    QStringList m_own;
    qint64 m_most;
};
