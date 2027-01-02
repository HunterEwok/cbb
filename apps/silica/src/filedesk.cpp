// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "filedesk.h"

#include "filenames.h"
#include "screennames.h"
#include "text.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QSharedPointer>
#include <QStandardPaths>
#include <QThread>
#include <QUuid>

namespace {

const QString FL = QString::fromLatin1(Screen::FL::name);
const QString SF = QString::fromLatin1(Screen::SF::name);

// Work on files off the GUI thread.
class FileThread : public QThread
{
public:
    explicit FileThread(const std::function<void()> &work) : m_work(work) {}

protected:
    void run() override { m_work(); }

private:
    std::function<void()> m_work;
};

void away(const std::function<void()> &work, QObject *context, const std::function<void()> &done)
{
    auto *t = new FileThread(work);
    QObject::connect(t, &QThread::finished, context, done);
    QObject::connect(t, &QThread::finished, t, &QObject::deleteLater, Qt::QueuedConnection);
    t->start();
}

// The app's folder in the person's one, for its files.
QString folderOf(QStandardPaths::StandardLocation where)
{
    const QString base = QStandardPaths::writableLocation(where);
    return QDir(base.isEmpty() ? QDir::homePath() : base).filePath(QStringLiteral("CBB"));
}

struct Saving
{
    QString folder, problem;
    QStringList files;
};

// Copies the files with their folders into the app's folder in Downloads, or
// images and videos into those of the gallery.
void saveAll(const QVariantList &parts, bool gallery, Saving *out)
{
    for (const QVariant &p : parts) {
        const QString path = p.toMap().value(QStringLiteral("path")).toString(), file = p.toMap().value(QStringLiteral("file")).toString();
        const QString name = path.section(QLatin1Char('/'), -1);
        const QString root = folderOf(!gallery ? QStandardPaths::DownloadLocation
                                               : FileNames::media(name) == QLatin1String("video") ? QStandardPaths::MoviesLocation : QStandardPaths::PicturesLocation);
        const QString inside = gallery ? QString() : path.section(QLatin1Char('/'), 0, -2);
        const QString folder = inside.isEmpty() ? root : QDir(root).filePath(inside);
        const QString to = QDir(folder).filePath(FileNames::freeIn(folder, name));
        QFile from(file);
        if (!QDir().mkpath(folder) || !from.copy(to)) {
            out->problem = QStringLiteral("to %1: %2").arg(root, from.errorString());
            return;
        }
        out->folder = root;
        out->files << to;
    }
}

} // namespace

FileDesk::FileDesk(Screens *screens, const Outbox &outbox, const QString &root, QObject *parent)
    : QObject(parent), m_screens(screens), m_outbox(outbox), m_root(root)
{
}

FileDesk::~FileDesk()
{
    shut();
}

void FileDesk::start(bool inGroup)
{
    m_inGroup = inGroup;
    if (!m_cleaned) {
        m_cleaned = true;
        // What the app left open or unsent when it ended before.
        QDir(m_root).removeRecursively();
        m_outbox.clean();
    }
    const QVariantMap files = m_screens->screen(FL);
    // One that got no list asks again. What is on its way stays.
    const bool failed = files.contains(QStringLiteral("problem")) && m_opened.isEmpty()
                        && m_screens->content(FL, "files").value(QStringLiteral("going")).toList().isEmpty();
    if ((files.isEmpty() || failed) && !m_screens->opens(FL))
        return m_screens->open(QVariantMap{{QStringLiteral("screen"), FL}}, [this]() { offer(); });
    offer();
}

// Asks for the device of the next files that another app shared (SF1).
void FileDesk::offer()
{
    if (!m_inGroup || m_screens->isOpen(SF) || m_screens->opens(SF))
        return;
    for (const Lot &lot : m_outbox.lots()) {
        if (m_handed.contains(lot.id) || m_own.contains(lot.id))
            continue;
        m_handed.insert(lot.id, lot);
        return m_screens->open(QVariantMap{{QStringLiteral("screen"), SF},
                                           {QStringLiteral("files"), QVariantMap{{QStringLiteral("lot"), lot.id}, {QStringLiteral("parts"), lot.parts}}}});
    }
}

void FileDesk::leave()
{
    m_screens->closed(SF, [this]() {
        sweep();
        offer();
    });
}

void FileDesk::copy(const QStringList &files, const Copied &done)
{
    const QString id = Outbox::newId();
    m_own.insert(id);
    ++m_copying;
    emit changed();
    const QSharedPointer<Lot> lot(new Lot);
    const QSharedPointer<Failure> failure(new Failure);
    const Outbox outbox = m_outbox;
    away([outbox, id, files, lot, failure]() { *lot = outbox.copy(id, files, failure.data()); }, this, [this, id, lot, failure, done]() {
        --m_copying;
        if (lot->id.isEmpty())
            m_own.remove(id);
        emit changed();
        done(*lot, *failure);
    });
}

void FileDesk::remove(const Lot &lot)
{
    m_own.remove(lot.id);
    m_outbox.remove(lot);
}

void FileDesk::shared(const QStringList &files, bool inGroup)
{
    m_inGroup = inGroup;
    copy(files, [this](const Lot &lot, const Failure &failure) {
        if (!failure.isNull())
            return failed(failure);
        m_own.remove(lot.id);
        offer();
    });
}

void FileDesk::send(const QString &to, const QStringList &files)
{
    if (!Screens::can(m_screens->screen(FL), QString::fromLatin1(Screen::FL::send)))
        return failed({Text::of("cbb_does_not_answer"), QStringLiteral("FL.send cannot be pressed")});
    copy(files, [this, to](const Lot &lot, const Failure &failure) {
        if (!failure.isNull())
            return failed(failure);
        // At once, before another change of FL finds that no screen has it.
        m_handed.insert(lot.id, lot);
        m_own.remove(lot.id);
        m_screens->pressed(QString::fromLatin1(Screen::FL::send), FL,
                           QVariantMap{{QStringLiteral("files"), QVariantMap{{QStringLiteral("lot"), lot.id}, {QStringLiteral("parts"), lot.parts}, {QStringLiteral("device"), to}}}},
                           [this]() { sweep(); });
    });
}

void FileDesk::press(const QString &id)
{
    m_pressed = id;
    openPressed();
}

void FileDesk::openPressed()
{
    if (m_pressed.isEmpty() || !Screens::can(m_screens->screen(FL), QString::fromLatin1(Screen::FL::open)))
        return;
    for (const QVariant &f : m_screens->content(FL, "files").value(QStringLiteral("came")).toList()) {
        if (f.toMap().value(QStringLiteral("id")).toString() != m_pressed)
            continue;
        const QString id = m_pressed;
        m_pressed.clear();
        return open(id);
    }
}

void FileDesk::open(const QString &id)
{
    if (!m_folder.isEmpty())
        return;
    const QString folder = QDir(m_root).filePath(QUuid::createUuid().toString().mid(1, 36));
    if (!QDir().mkpath(folder))
        return failed({Text::of("files_not_opened"), QStringLiteral("no folder in %1").arg(m_root)});
    QFile::setPermissions(folder, QFile::ReadOwner | QFile::WriteOwner | QFile::ExeOwner);
    m_folder = folder;
    // A folder that is not there yet.
    const QString into = QDir(folder).filePath(QStringLiteral("files"));
    m_screens->pressed(QString::fromLatin1(Screen::FL::open), FL, QVariantMap{{QStringLiteral("media"), QVariantMap{{QStringLiteral("copy"), id}, {QStringLiteral("into"), into}}}},
                       [this, id, into]() {
                           const QVariantMap now = m_screens->content(FL, "files").value(QStringLiteral("opened")).toMap();
                           if (now.value(QStringLiteral("id")).toString() != id)
                               return shut();
                           // The files that lie in the folder, and only these.
                           for (const QVariant &p : now.value(QStringLiteral("parts")).toList()) {
                               const QString file = p.toMap().value(QStringLiteral("file")).toString();
                               if (!p.toMap().value(QStringLiteral("dir")).toBool() && file.startsWith(into + QLatin1Char('/'))
                                   && !file.split(QLatin1Char('/')).contains(QStringLiteral("..")))
                                   m_opened << p;
                           }
                           emit changed();
                       });
}

void FileDesk::done(const QString &button)
{
    const bool keeps = button == QLatin1String(Screen::FL::photos) || button == QLatin1String(Screen::FL::saved);
    const bool shares = button == QLatin1String(Screen::FL::share);
    if (!keeps && !shares)
        return m_screens->press(button, FL, QVariantMap());
    if (m_saving)
        return;
    m_saving = true;
    const QSharedPointer<Saving> saving(new Saving);
    const QVariantList parts = m_opened;
    const bool gallery = button == QLatin1String(Screen::FL::photos);
    away([parts, gallery, saving]() { saveAll(parts, gallery, saving.data()); }, this, [this, button, gallery, saving, shares]() {
        m_saving = false;
        if (!saving->problem.isEmpty())
            return failed({Text::of("files_not_saved"), saving->problem});
        m_screens->press(button, FL, QVariantMap());
        if (shares)
            emit toShare(saving->files);
        else
            emit saved(gallery);
    });
}

void FileDesk::screenChanged(const QVariantMap &screen)
{
    const QString name = screen.value(QStringLiteral("name")).toString();
    if (name == SF && screen.value(QStringLiteral("send")).toMap().value(QStringLiteral("step")).toString() == QLatin1String("GOES"))
        return leave(); // FL shows them from now on
    if (name != FL)
        return;
    const QVariantMap files = screen.value(QStringLiteral("files")).toMap();
    if (!files.contains(QStringLiteral("opened")) && !m_opened.isEmpty())
        shut();
    sweep();
    QStringList now;
    for (const QVariant &f : files.value(QStringLiteral("came")).toList())
        now << f.toMap().value(QStringLiteral("id")).toString();
    if (screen.value(QStringLiteral("version")).toDouble() > 1 && now != m_waiting) {
        m_waiting = now;
        if (waits)
            waits(now);
    }
    openPressed();
}

void FileDesk::broke()
{
    shut();
    m_handed.clear();
}

void FileDesk::shut()
{
    if (m_folder.isEmpty())
        return;
    QDir(m_folder).removeRecursively();
    m_folder.clear();
    m_opened.clear();
    emit changed();
}

// Erases the lots that no screen has any more.
void FileDesk::sweep()
{
    QStringList kept{m_screens->content(SF, "send").value(QStringLiteral("lot")).toString()};
    for (const QVariant &g : m_screens->content(FL, "files").value(QStringLiteral("going")).toList())
        kept << g.toMap().value(QStringLiteral("lot")).toString();
    for (const QString &id : m_handed.keys()) {
        if (!kept.contains(id))
            m_outbox.remove(m_handed.take(id));
    }
}
