// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "membership.h"

#include <QCoreApplication>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QStandardPaths>
#include <QStringList>

namespace {

QString dataDir()
{
    const QString dir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
    QDir().mkpath(dir);
    return dir;
}

// The member's files of the group, as member/src/leave.rs lists them
// (GROUP_FILES): keep the two lists alike.
const char *const groupFiles[] = {
    "identity.json", "seal.json", "tunnel.json", "entries.json", "attest-status.json", "content", "networks.json",
    "credentials.json", "server-keys.json", "pastes.json", "actions-log.json", "mute.json", "signed.json", "before-0.6",
    "local.json", "offered.json", "keys.json", "epochs.json", "statements.json", "commands.cbor", "marks.cbor",
    "signed-records.json", "push.cbor", "push-previous.cbor", "server-credentials.cbor", "period-key", "server-secret",
    "hub-forwarders.json", "invite-guest", "records.json", "group.cbor",
};

// member.json's group of 0.6, empty when it names none; exists says
// whether there is one at all.
QString savedGroup(bool *exists)
{
    QFile f(dataDir() + QStringLiteral("/member.json"));
    *exists = f.exists();
    if (!*exists || !f.open(QIODevice::ReadOnly))
        return QString();
    return QJsonDocument::fromJson(f.readAll()).object().value(QStringLiteral("group06")).toString();
}

bool removeAll(const QStringList &names, Failure *failure)
{
    for (const QString &name : names) {
        const QString path = dataDir() + QLatin1Char('/') + name;
        const QFileInfo info(path);
        if (!info.exists() && !info.isSymLink())
            continue;
        const bool gone = info.isDir() && !info.isSymLink() ? QDir(path).removeRecursively() : QFile::remove(path);
        if (!gone) {
            *failure = {QCoreApplication::translate("Errors", "The phone could not leave the group."), QStringLiteral("membership: cannot delete %1").arg(name)};
            return false;
        }
    }
    return true;
}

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

bool before06()
{
    bool exists = false;
    return savedGroup(&exists).isEmpty() && exists;
}

bool moveToEngine(Failure *failure)
{
    bool exists = false;
    if (savedGroup(&exists).isEmpty())
        return true;
    const QString to = engineDirectory();
    for (const char *n : groupFiles) {
        const QString name = QString::fromLatin1(n);
        const QString from = dataDir() + QLatin1Char('/') + name;
        const QFileInfo info(from);
        if (!info.exists() && !info.isSymLink())
            continue;
        const QString target = to + QLatin1Char('/') + name;
        if (QFileInfo(target).exists() || !QFile::rename(from, target)) {
            *failure = {QCoreApplication::translate("Errors", "The phone could not read its group."),
                        QStringLiteral("membership: cannot move %1 into %2").arg(name, to)};
            return false;
        }
    }
    if (!QFile::remove(dataDir() + QStringLiteral("/member.json"))) {
        *failure = {QCoreApplication::translate("Errors", "The phone could not read its group."),
                    QStringLiteral("membership: cannot delete member.json")};
        return false;
    }
    return true;
}

bool removeBefore06(Failure *failure)
{
    QStringList names;
    for (const char *name : groupFiles)
        names.append(QString::fromLatin1(name));
    // The key for sealed messages such a group kept, and member.json last.
    names << QStringLiteral("seal.key") << QStringLiteral("member.json");
    return removeAll(names, failure);
}

} // namespace Membership
