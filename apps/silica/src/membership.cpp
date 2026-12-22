// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "membership.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QStandardPaths>
#include <QStringList>

namespace {

QString dataDir()
{
    const QString dir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
    QDir().mkpath(dir);
    return dir;
}

// What the app kept of its group in the data folder itself; member.json
// named the group and goes last.
const char *const oldFiles[] = {
    "identity.json", "seal.json", "tunnel.json", "entries.json", "attest-status.json", "content", "networks.json",
    "credentials.json", "server-keys.json", "pastes.json", "actions-log.json", "mute.json", "signed.json", "before-0.6",
    "local.json", "offered.json", "keys.json", "epochs.json", "statements.json", "commands.cbor", "marks.cbor",
    "signed-records.json", "push.cbor", "push-previous.cbor", "server-credentials.cbor", "period-key", "server-secret",
    "hub-forwarders.json", "invite-guest", "records.json", "group.cbor", "seal.key", "member.json",
};

} // namespace

namespace Membership {

QString directory()
{
    return dataDir();
}

QString engineDirectory()
{
    const QString dir = dataDir() + QStringLiteral("/group");
    QDir().mkpath(dir);
    return dir;
}

bool oldGroup()
{
    return QFileInfo::exists(dataDir() + QStringLiteral("/member.json"))
        || QFileInfo::exists(dataDir() + QStringLiteral("/group/group.cbor"));
}

QStringList eraseOldGroup()
{
    QStringList left;
    for (const char *n : oldFiles) {
        const QString name = QString::fromLatin1(n);
        const QString path = dataDir() + QLatin1Char('/') + name;
        const QFileInfo info(path);
        if (!info.exists() && !info.isSymLink())
            continue;
        const bool gone = info.isDir() && !info.isSymLink() ? QDir(path).removeRecursively() : QFile::remove(path);
        if (!gone)
            left << name;
    }
    return left;
}

} // namespace Membership
