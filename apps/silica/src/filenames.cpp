// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "filenames.h"

#include <QDir>
#include <QFileInfo>
#include <QStringList>
#include <QVector>

namespace {

QString baseOf(const QString &name)
{
    return name.section(QLatin1Char('.'), 0, 0);
}

// Whether name is a device name of Windows: before its first dot, and without
// the spaces that end that part, one of these, or COM or LPT followed by one
// digit, in any case of ASCII letters.
bool isDevice(const QString &name)
{
    QString base = baseOf(name);
    while (base.endsWith(QLatin1Char(' ')))
        base.chop(1);
    for (QChar &c : base) {
        if (c >= QLatin1Char('a') && c <= QLatin1Char('z'))
            c = QChar(c.unicode() - 32);
    }
    static const QStringList devices = {QStringLiteral("CON"), QStringLiteral("PRN"), QStringLiteral("AUX"),
                                        QStringLiteral("NUL"), QStringLiteral("CONIN$"), QStringLiteral("CONOUT$")};
    if (devices.contains(base))
        return true;
    if (base.size() != 4 || !(base.startsWith(QLatin1String("COM")) || base.startsWith(QLatin1String("LPT"))))
        return false;
    const ushort digit = base.at(3).unicode();
    return (digit >= '0' && digit <= '9') || digit == 0xb9 || digit == 0xb2 || digit == 0xb3;
}

// The name under which a receiver writes a name of a copy: a device name of
// Windows gets "_" after its base, any other stays as it is.
QString saved(const QString &name)
{
    const int base = baseOf(name).size();
    return isDevice(name) ? name.left(base) + QLatin1Char('_') + name.mid(base) : name;
}

bool allowed(uint point)
{
    return !(point < 0x20 || (point >= 0x7f && point <= 0x9f) || (point >= 0xd800 && point <= 0xdfff)
             || (point < 0x80 && QStringLiteral("/\\:*?\"<>|").contains(QChar(ushort(point)))));
}

int dotOf(const QString &name)
{
    const int last = name.lastIndexOf(QLatin1Char('.'));
    return last > 0 ? last : name.size();
}

QString numbered(const QString &name, int n)
{
    const int dot = dotOf(name);
    return name.left(dot) + QStringLiteral(" (") + QString::number(n) + QLatin1Char(')') + name.mid(dot);
}

} // namespace

namespace FileNames {

QString clean(const QString &given)
{
    QVector<uint> points = given.toUcs4();
    for (uint &p : points)
        p = allowed(p) ? p : uint('_');
    while (true) {
        const QString name = QString::fromUcs4(points.constData(), points.size());
        if (name.isEmpty() || name == QLatin1String(".") || name == QLatin1String(".."))
            return QStringLiteral("_");
        QString fixed = saved(name);
        if (fixed.endsWith(QLatin1Char('.')) || fixed.endsWith(QLatin1Char(' ')))
            fixed += QLatin1Char('_');
        if (fixed.toUtf8().size() <= maxName)
            return fixed;
        points.removeLast();
    }
}

QString freeName(const QString &given, QSet<QString> *taken)
{
    const QString own = clean(given);
    QString name = own;
    for (int n = 2; taken->contains(name.toLower()); ++n)
        name = clean(numbered(own, n));
    taken->insert(name.toLower());
    return name;
}

QString freeIn(const QString &folder, const QString &name)
{
    QString free = name;
    for (int n = 2; QFileInfo(QDir(folder).filePath(free)).exists(); ++n)
        free = numbered(name, n);
    return free;
}

bool fitsPath(const QString &path)
{
    QStringList names = path.split(QLatin1Char('/'));
    for (QString &name : names)
        name = saved(name);
    return names.join(QLatin1Char('/')).toUtf8().size() <= maxPath;
}

QString media(const QString &name)
{
    static const QStringList images = {QStringLiteral("png"), QStringLiteral("jpg"), QStringLiteral("jpeg"), QStringLiteral("gif"), QStringLiteral("webp"),
                                       QStringLiteral("bmp"), QStringLiteral("heic"), QStringLiteral("heif"), QStringLiteral("dng")};
    static const QStringList videos = {QStringLiteral("mp4"), QStringLiteral("mov"), QStringLiteral("mkv"), QStringLiteral("webm"),
                                       QStringLiteral("3gp"), QStringLiteral("m4v"), QStringLiteral("avi"), QStringLiteral("ts")};
    const QString ext = name.mid(name.lastIndexOf(QLatin1Char('.')) + 1).toLower();
    return images.contains(ext) ? QStringLiteral("image") : videos.contains(ext) ? QStringLiteral("video") : QString();
}

} // namespace FileNames
