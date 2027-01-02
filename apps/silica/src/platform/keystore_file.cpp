// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The member key in a file, for Sailfish OS and Aurora 4, which give an app
// no key in a TEE: device.key in the app's data folder, readable only by the
// app, holding the P-256 key the core made (level 3, "file"). The core signs
// with it, so no crypto library is linked.

#include "keystore.h"

#include "../engine.h"
#include "../text.h"

#include <QDir>
#include <QFile>
#include <QJsonDocument>
#include <QJsonObject>
#include <QSaveFile>
#include <QStandardPaths>

namespace KeyStore {

namespace {

QString path(const QString &name)
{
    const QString dir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
    QDir().mkpath(dir);
    return dir + QLatin1Char('/') + name;
}

QByteArray b64(const QJsonValue &v)
{
    return QByteArray::fromBase64(v.toString().toLatin1());
}

const QString deviceKey = QStringLiteral("device.key");
// The key of an admin that an earlier version made.
const QString adminKey = QStringLiteral("admin.key");

bool removeKey(const QString &name, Failure *failure)
{
    QFile f(path(name));
    if (!f.exists() || f.remove())
        return true;
    *failure = {Text::of("key_not_deleted"), QStringLiteral("key: %1: %2").arg(f.fileName(), f.errorString())};
    return false;
}

} // namespace

QString store()
{
    return QStringLiteral("file");
}

Key ensure()
{
    Key key;
    Failure left;
    if (!removeKey(adminKey, &left))
        Errors::log(left.details);
    QFile f(path(deviceKey));
    if (f.exists()) {
        if (!f.open(QIODevice::ReadOnly)) {
            key.failure = {Text::of("key_not_read"), QStringLiteral("key: %1: %2").arg(f.fileName(), f.errorString())};
            return key;
        }
        const QJsonObject o = QJsonDocument::fromJson(f.readAll()).object();
        const QByteArray secret = b64(o.value(QStringLiteral("pkcs8")));
        key.publicKey = b64(o.value(QStringLiteral("public")));
        if (secret.isEmpty() || key.publicKey.size() != 65) {
            key.publicKey.clear();
            key.failure = {Text::of("key_file_damaged"), QStringLiteral("key: %1 does not read").arg(f.fileName())};
            return key;
        }
        key.state = State::Ready;
        return key;
    }
    Failure failure;
    Engine *tools = Engine::tools(&failure);
    const QVariantMap answer = tools ? tools->call(QVariantMap{{QStringLiteral("hostNewDeviceKey"), QVariantMap()}}, QStringLiteral("key: new"), &failure)
                                           .value(QStringLiteral("hostNewDeviceKey")).toMap()
                                     : QVariantMap();
    if (!failure.isNull()) {
        key.failure = failure;
        return key;
    }
    const QByteArray pkcs8 = QByteArray::fromHex(answer.value(QStringLiteral("pkcs8")).toString().toLatin1());
    const QByteArray point = QByteArray::fromHex(answer.value(QStringLiteral("public")).toString().toLatin1());
    const QJsonObject made{{QStringLiteral("pkcs8"), QString::fromLatin1(pkcs8.toBase64())},
                           {QStringLiteral("public"), QString::fromLatin1(point.toBase64())}};
    QSaveFile out(path(deviceKey));
    const QByteArray data = QJsonDocument(made).toJson(QJsonDocument::Compact);
    if (!out.open(QIODevice::WriteOnly) || out.write(data) != data.size() ||
        !out.setPermissions(QFile::ReadOwner | QFile::WriteOwner) || !out.commit()) {
        key.failure = {Text::of("key_not_saved"), QStringLiteral("key: %1: %2").arg(out.fileName(), out.errorString())};
        return key;
    }
    key.publicKey = point;
    key.created = true;
    key.state = State::Ready;
    return key;
}

// A key in a file is no key of a group's owner: whoever copies the file would
// own the group.
Owner owner(bool, const QByteArray &, QByteArray *, Failure *failure, bool *)
{
    *failure = {Text::of("key_file_no_group"),
                QStringLiteral("key: no owner's key in a file")};
    return Owner::Lost;
}

// A key in a file has no PIN of its own: the file is as safe as the app's
// data folder (level 3, "file").
PinStatus adminPin()
{
    PinStatus s;
    s.state = PinState::None;
    return s;
}

PinResult enterAdminPin(const QByteArray &, PinStatus *after, Failure *)
{
    after->state = PinState::None;
    return PinResult::Right;
}

PinResult changeAdminPin(const QByteArray &, const QByteArray &, PinStatus *after, Failure *)
{
    after->state = PinState::None;
    return PinResult::Right;
}

bool adminPinHeld()
{
    return true;
}

void dropAdminPin() {}

void keepAdminPin(bool) {}

QByteArray folderKey(Failure *)
{
    // A key in a file beside the folder guards it no better than the
    // folder's own permissions do.
    return QByteArray();
}

bool forget(Failure *failure)
{
    return removeKey(deviceKey, failure) && removeKey(adminKey, failure);
}

} // namespace KeyStore
