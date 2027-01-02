// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "outbox.h"

#include "filenames.h"
#include "text.h"

#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QSet>
#include <QUrl>
#include <QUuid>

namespace {

// How long files wait to be sent, and how long the copying of some may take
// before it counts as broken off.
const qint64 keptMs = 24 * 3600 * 1000;
const qint64 copyingMs = 3600 * 1000;
const int chunk = 1024 * 1024;
// What a lot's folder says it holds.
const QString list = QStringLiteral("files");

Failure refusal(const char *text, const QString &details)
{
    return Failure(Text::of(text), details);
}

} // namespace

QList<Lot> Outbox::lots() const
{
    QList<Lot> out;
    for (const QString &name : QDir(m_dir).entryList(QDir::Dirs | QDir::NoDotAndDotDot, QDir::Name)) {
        const Lot lot = read(name);
        if (!lot.id.isEmpty())
            out << lot;
    }
    return out;
}

Lot Outbox::read(const QString &id) const
{
    Lot lot;
    const QDir folder(QDir(m_dir).filePath(id));
    QFile f(folder.filePath(list));
    const QJsonDocument doc = f.open(QIODevice::ReadOnly) ? QJsonDocument::fromJson(f.readAll()) : QJsonDocument();
    if (!doc.isArray()) {
        Errors::log(QStringLiteral("files: %1 does not read: %2").arg(id, f.errorString()));
        return lot;
    }
    lot.id = id;
    lot.folder = folder.path();
    for (const QJsonValue &v : doc.array()) {
        QVariantMap part = v.toObject().toVariantMap();
        part.insert(QStringLiteral("file"), folder.filePath(part.value(QStringLiteral("file")).toString()));
        lot.parts << part;
    }
    return lot;
}

void Outbox::remove(const Lot &lot) const
{
    if (!lot.folder.isEmpty() && !QDir(lot.folder).removeRecursively())
        Errors::log(QStringLiteral("files: %1 stays").arg(lot.folder));
}

void Outbox::clean() const
{
    const qint64 now = QDateTime::currentMSecsSinceEpoch();
    for (const QString &name : QDir(m_dir).entryList(QDir::Dirs | QDir::Hidden | QDir::NoDotAndDotDot)) {
        const bool copying = name.startsWith(QLatin1Char('.'));
        bool ok = false;
        const qint64 began = name.mid(copying ? 1 : 0).section(QLatin1Char('-'), 0, 0).toLongLong(&ok);
        const qint64 age = now - began;
        // A time to come is of a clock that was wrong.
        if (!ok || age > (copying ? copyingMs : keptMs) || age < -keptMs)
            QDir(QDir(m_dir).filePath(name)).removeRecursively();
    }
}

QString Outbox::newId()
{
    return QStringLiteral("%1-%2").arg(QDateTime::currentMSecsSinceEpoch(), 13, 10, QLatin1Char('0')).arg(QUuid::createUuid().toString().mid(1, 36));
}

Lot Outbox::copy(const QString &id, const QStringList &sources, Failure *failure) const
{
    if (sources.isEmpty()) {
        *failure = refusal("there_files_send", QStringLiteral("no files"));
        return Lot();
    }
    if (sources.size() > maxParts) {
        *failure = refusal("these_more_than", QStringLiteral("%1 files").arg(sources.size()));
        return Lot();
    }
    const QString folder = QDir(m_dir).filePath(QLatin1Char('.') + id);
    if (!copyAll(id, folder, sources, failure)) {
        QDir(folder).removeRecursively();
        return Lot();
    }
    const Lot lot = read(id);
    if (lot.id.isEmpty())
        *failure = refusal("files_not_read", QStringLiteral("the files of %1 do not read").arg(id));
    return lot;
}

bool Outbox::copyAll(const QString &id, const QString &folder, const QStringList &sources, Failure *failure) const
{
    if (!QDir().mkpath(folder)) {
        *failure = refusal("files_not_read", QStringLiteral("no folder %1").arg(folder));
        return false;
    }
    QFile::setPermissions(m_dir, QFile::ReadOwner | QFile::WriteOwner | QFile::ExeOwner);
    QSet<QString> taken;
    QJsonArray parts;
    qint64 size = 0;
    int paths = 0;
    for (const QString &given : sources) {
        const QString source = given.startsWith(QLatin1String("file:")) ? QUrl(given).toLocalFile() : given;
        const QString path = FileNames::freeName(QFileInfo(source).fileName(), &taken);
        paths += path.toUtf8().size();
        if (!FileNames::fitsPath(path) || paths > maxPaths) {
            *failure = refusal("names_files_folders", QStringLiteral("a path of %1 characters").arg(path.size()));
            return false;
        }
        const QString name = QString::number(parts.size());
        const qint64 here = copyOne(source, QDir(folder).filePath(name), size, failure);
        if (here < 0)
            return false;
        size += here;
        parts << QJsonObject{{QStringLiteral("path"), path}, {QStringLiteral("size"), double(here)}, {QStringLiteral("file"), name}};
    }
    QFile f(QDir(folder).filePath(list));
    const QByteArray bytes = QJsonDocument(parts).toJson(QJsonDocument::Compact);
    if (!f.open(QIODevice::WriteOnly) || f.write(bytes) != bytes.size() || !f.flush() || !QDir().rename(folder, QDir(m_dir).filePath(id))) {
        *failure = refusal("files_not_read", QStringLiteral("the list of %1: %2").arg(id, f.errorString()));
        return false;
    }
    return true;
}

// Copies in pieces, for large files, and returns how many bytes there were; -1
// with failure set when it cannot.
qint64 Outbox::copyOne(const QString &source, const QString &to, qint64 before, Failure *failure) const
{
    const QFileInfo info(source);
    const QString real = info.canonicalFilePath();
    for (const QString &own : m_own) {
        const QString folder = QFileInfo(own).canonicalFilePath();
        if (!folder.isEmpty() && (real + QLatin1Char('/')).startsWith(folder + QLatin1Char('/'))) {
            *failure = refusal("files_not_read", QStringLiteral("a file of this app itself"));
            return -1;
        }
    }
    QFile in(real), out(to);
    if (!info.isFile() || !in.open(QIODevice::ReadOnly)) {
        *failure = refusal("files_not_read", QStringLiteral("a source: %1").arg(info.isFile() ? in.errorString() : QStringLiteral("no file")));
        return -1;
    }
    if (!out.open(QIODevice::WriteOnly)) {
        *failure = refusal("files_not_read", QStringLiteral("the copy: %1").arg(out.errorString()));
        return -1;
    }
    QByteArray piece(chunk, Qt::Uninitialized);
    qint64 here = 0;
    while (true) {
        const qint64 n = in.read(piece.data(), piece.size());
        if (n == 0)
            break;
        if (n < 0 || out.write(piece.constData(), n) != n) {
            *failure = refusal("files_not_read", n < 0 ? in.errorString() : out.errorString());
            return -1;
        }
        here += n;
        if (before + here > m_most) {
            *failure = refusal("files_larger_than", QStringLiteral("%1 bytes or more").arg(before + here));
            return -1;
        }
    }
    if (!out.flush()) {
        *failure = refusal("files_not_read", out.errorString());
        return -1;
    }
    return here;
}
