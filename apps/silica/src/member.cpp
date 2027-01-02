// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "member.h"

#include "imagefit.h"
#include "text.h"
#include "words.h"

#include <QBuffer>
#include <QClipboard>
#include <QCryptographicHash>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QGuiApplication>
#include <QImage>
#include <QMimeData>
#include <QStandardPaths>
#include <QTimer>

namespace {

// The most bytes the phone fetches of a copy.
const qint64 maxFetchBytes = 200ll << 20;
// An app that comes to the front waits this long for its connections.
const int connectWaitMs = 5000;
const qint64 dayMs = 24 * 3600 * 1000;

// A copy's lifetime when it names none: five minutes, a minute for a
// secret.
const qint64 copyTtlMs = 300000;
const qint64 secretTtlMs = 60000;

QString string(const QVariantMap &m, const char *key)
{
    return m.value(QString::fromLatin1(key)).toString();
}

bool flag(const QVariantMap &m, const char *key)
{
    return m.value(QString::fromLatin1(key)).toBool();
}

double number(const QVariantMap &m, const char *key)
{
    return m.value(QString::fromLatin1(key)).toDouble();
}

QVariantMap one(const char *key, const QVariant &value)
{
    return QVariantMap{{QString::fromLatin1(key), value}};
}

bool isImage(const QString &type)
{
    return type == QLatin1String("image/png") || type == QLatin1String("image/jpeg") || type == QLatin1String("image/gif");
}

bool isSecret(const QVariantMap &copy)
{
    return string(copy, "kind").startsWith(QLatin1String("SECRET"));
}

bool isText(const QVariantMap &copy)
{
    return string(copy, "kind") == QLatin1String("TEXT") || isSecret(copy);
}

// How long a copy lives: as it says, else as long as its kind does.
qint64 ttlOf(const QVariantMap &copy)
{
    const qint64 own = qint64(number(copy, "ttlMs"));
    return own > 0 ? own : isSecret(copy) ? secretTtlMs : copyTtlMs;
}

// How long the clipboard keeps the text of a copy; 0 for as long as it wants.
qint64 keptMs(const QVariantMap &copy)
{
    return isSecret(copy) ? ttlOf(copy) : 0;
}

QVariantMap refusal(const char *code, const char *message)
{
    return one("error", QVariantMap{{QStringLiteral("code"), QString::fromLatin1(code)},
                                    {QStringLiteral("kind"), QStringLiteral("REFUSED")},
                                    {QStringLiteral("message"), QString::fromLatin1(message)}});
}

bool onScreen()
{
    return qGuiApp->applicationState() == Qt::ApplicationActive;
}

QByteArray pngOf(const QImage &image)
{
    QByteArray png;
    QBuffer buf(&png);
    buf.open(QIODevice::WriteOnly);
    image.save(&buf, "PNG");
    return png;
}

QString place(QStandardPaths::StandardLocation where)
{
    const QString base = QStandardPaths::writableLocation(where);
    return base.isEmpty() ? QDir::homePath() : base;
}

} // namespace

Member::Member(QObject *parent) : QObject(parent)
{
    connect(qGuiApp, &QGuiApplication::applicationStateChanged, this, &Member::tellScreen);
}

Member::~Member()
{
    onGone = nullptr;
    stop();
}

QVariantMap Member::device(const QVariantMap &d)
{
    const QString kind = string(d, "kind"), display = string(d, "displayName"), key = string(d, "key");
    const QVariantMap standing = d.value(QStringLiteral("standing")).toMap();
    QVariantMap m{
        {QStringLiteral("id"), string(d, "id")},
        {QStringLiteral("name"), display.isEmpty() ? string(d, "name") : display},
        {QStringLiteral("role"), kind == QLatin1String("PHONE") ? QStringLiteral("phone") : kind == QLatin1String("WATCH") ? QStringLiteral("watch") : QStringLiteral("member")},
        {QStringLiteral("listed"), !flag(d, "unlisted")},
        {QStringLiteral("muted"), flag(standing, "muted")},
        {QStringLiteral("mutedUntil"), number(standing, "mutedUntilMs")},
        {QStringLiteral("keys"), key == QLatin1String("KEY_FILES") ? QStringLiteral("file") : key == QLatin1String("KEY_HARDWARE") ? QStringLiteral("hardware")
                                     : key == QLatin1String("KEY_PROVEN") ? QStringLiteral("proven") : QString()},
        {QStringLiteral("may"), d.value(QStringLiteral("actions")).toList()},
    };
    for (const char *same : {"os", "osVersion", "version", "online", "root", "admin", "self", "mode", "mac", "groupCopy"}) {
        const QString name = QString::fromLatin1(same);
        if (d.contains(name))
            m.insert(name, d.value(name));
    }
    return m;
}

bool Member::isRoot() const
{
    return string(part("group"), "role") == QLatin1String("ROOT");
}

bool Member::admin() const
{
    return isRoot() || string(part("group"), "role") == QLatin1String("ADMIN");
}

bool Member::closed() const
{
    for (const QVariant &w : m_state.value(QStringLiteral("why")).toList()) {
        if (string(w.toMap(), "code") == QLatin1String("group_closed"))
            return running();
    }
    return false;
}

QString Member::awayStatus() const
{
    const QVariantMap away = part("internet");
    if (!flag(away, "on"))
        return QStringLiteral("off");
    return flag(away.value(QStringLiteral("server")).toMap(), "connected") ? QStringLiteral("connected") : QStringLiteral("connecting");
}

void Member::setOver(const QString &why)
{
    m_over = why;
    emit stateChanged();
}

bool Member::start(const Engine::Config &cfg, Failure *failure)
{
    if (m_engine)
        return true;
    Engine *e = Engine::open(cfg, failure);
    if (!e)
        return false;
    m_engine = Engine::share(e);
    connect(e, &Engine::arrived, this, &Member::arrived);
    const QVariantMap hello = ask(one("engineHello", QVariantMap{{QStringLiteral("app"), cfg.os}, {QStringLiteral("appVersion"), cfg.version}}),
                                  QStringLiteral("engine: hello"), failure);
    if (!failure->isNull()) {
        m_engine.clear();
        return false;
    }
    const bool inGroup = flag(hello.value(QStringLiteral("engineHello")).toMap(), "inGroup");
    m_error.clear();
    Errors::log(QStringLiteral("engine: open, %1").arg(inGroup ? QStringLiteral("in a group") : QStringLiteral("in no group")));
    if (inGroup)
        joined();
    else
        setOver(readOver());
    emit changed();
    if (m_gone) {
        m_gone = false;
        if (onBack)
            onBack();
    }
    return true;
}

void Member::showcase(const QVariantMap &state)
{
    m_showcase = true;
    takeState(state);
}

void Member::stop()
{
    if (!m_engine)
        return;
    m_gone = true;
    if (onGone)
        onGone();
    m_engine->disconnect(this);
    m_engine.clear();
    clearGroup();
    Errors::log(QStringLiteral("engine: stopped"));
}

void Member::clearGroup()
{
    m_inGroup = false;
    m_fetching = false;
    m_state.clear();
    m_devices.clear();
    m_me.clear();
    dropReceived();
    emit stateChanged();
}

void Member::joined()
{
    if (!m_engine)
        return;
    m_inGroup = true;
    m_over.clear();
    tellScreen();
    refresh();
    Errors::log(QStringLiteral("member: in the group %1 as %2").arg(group().left(16), m_me));
    Failure failure;
    ask(one("hostAbilities", QVariantMap{{QStringLiteral("camera"), true}}), QStringLiteral("engine: abilities"), &failure);
    if (!failure.isNull())
        Errors::log(failure.details);
}

QString Member::readOver()
{
    Failure failure;
    const QVariantMap s = ask(one("engineStatus", QVariantMap()), QStringLiteral("engine: status"), &failure).value(QStringLiteral("engineStatus")).toMap();
    if (!failure.isNull())
        Errors::log(failure.details);
    const QVariantList why = s.value(QStringLiteral("why")).toList();
    return string(s, "group").isEmpty() && !why.isEmpty() ? string(why.first().toMap(), "code") : QString();
}

QVariantMap Member::ask(const QVariantMap &request, const QString &what, Failure *failure)
{
    if (!m_engine) {
        *failure = Failure{Text::of("error_not_running"), what + QStringLiteral(": no engine")};
        return QVariantMap();
    }
    return m_engine->call(request, what, failure);
}

void Member::later(const QVariantMap &request, const QString &what, const std::function<void(const QVariantMap &, const Failure &)> &done)
{
    if (!m_engine)
        return done(QVariantMap(), Failure{Text::of("error_not_running"), what + QStringLiteral(": no engine")});
    Engine::launch(m_engine, request, this, [what, done](const QVariantMap &answer) {
        const QVariantMap error = answer.value(QStringLiteral("error")).toMap();
        done(answer, error.isEmpty() ? Failure() : Words::failure(error, what));
    });
}

void Member::send(const QVariantMap &request, const std::function<void(const QVariantMap &)> &done)
{
    if (!m_engine)
        // The way to the engine, not the engine.
        return done(one("error", QVariantMap{{QStringLiteral("code"), QStringLiteral("host/unreachable")},
                                             {QStringLiteral("kind"), QStringLiteral("FAILED")},
                                             {QStringLiteral("message"), QStringLiteral("CBB did not answer. Try again.")},
                                             {QStringLiteral("details"), QStringLiteral("no engine")}}));
    if (request.contains(QStringLiteral("clipSendMedia")) && muted())
        return done(refusal("clip/muted", "This device is muted."));
    QVariantMap r = request;
    // A YubiKey in the USB-C port is the system's pcscd's.
    for (const char *kind : {"processAnswer", "recoveryErase"}) {
        QVariantMap answer = r.value(QString::fromLatin1(kind)).toMap();
        QVariantMap card = answer.value(QStringLiteral("card")).toMap();
        if (card.isEmpty())
            continue;
        card.insert(QStringLiteral("transport"), QStringLiteral("pcsc"));
        answer.insert(QStringLiteral("card"), card);
        r.insert(QString::fromLatin1(kind), answer);
    }
    const bool sync = r.contains(QStringLiteral("clipSync"));
    Engine::launch(m_engine, r, this, [this, sync, done](const QVariantMap &answer) {
        if (sync && answer.contains(QStringLiteral("standing")))
            setPart("standing", answer.value(QStringLiteral("standing")));
        done(answer);
    });
}

void Member::showError(const Failure &failure)
{
    m_error = Errors::shown(failure);
    emit changed();
}

// The app's state.

void Member::refresh()
{
    if (!running() || m_showcase)
        return;
    Failure failure;
    const QVariantMap r = ask(one("stateGet", QVariantMap()), QStringLiteral("state"), &failure);
    if (!failure.isNull())
        return Errors::log(failure.details);
    takeState(r.value(QStringLiteral("state")).toMap());
}

// Takes a revision of the app's state, unless the phone has a newer one. The
// shared logic of the screens gets it first.
void Member::takeState(const QVariantMap &state)
{
    if (!m_state.isEmpty() && number(state, "epoch") == number(m_state, "epoch") && number(state, "revision") <= number(m_state, "revision"))
        return;
    if (onEvent)
        onEvent(one("stateChanged", state));
    if (!state.contains(QStringLiteral("group"))) {
        // A state from before this group came may still arrive in it.
        const QString over = m_inGroup ? readOver() : QString();
        if (over.isEmpty())
            return;
        clearGroup();
        setOver(over);
        emit groupOver();
        return;
    }
    m_state = state;
    m_devices.clear();
    for (const QVariant &d : state.value(QStringLiteral("devices")).toList()) {
        m_devices << device(d.toMap());
        if (flag(d.toMap(), "self"))
            m_me = string(d.toMap(), "id");
    }
    emit stateChanged();
}

// What the engine says of one part of the state between two revisions.
void Member::setPart(const char *name, const QVariant &value)
{
    if (!m_inGroup)
        return;
    m_state.insert(QString::fromLatin1(name), value);
    emit stateChanged();
}

QVariantMap Member::deviceOf(const QString &id) const
{
    for (const QVariant &d : m_devices) {
        if (string(d.toMap(), "id") == id)
            return d.toMap();
    }
    return QVariantMap{{QStringLiteral("id"), id}, {QStringLiteral("name"), QString()}};
}

QString Member::deviceName(const QString &id) const
{
    const QString name = string(deviceOf(id), "name");
    return name.isEmpty() ? id : name;
}

QVariantList Member::tiles() const
{
    const QString kind = QStringLiteral("kind"), deviceKey = QStringLiteral("device"), collectionKey = QStringLiteral("collection");
    QVariantList out;
    for (const QVariant &t : part("view").value(QStringLiteral("tiles")).toList()) {
        const QVariantMap tile = t.toMap();
        if (tile.contains(deviceKey)) {
            out << QVariantMap{{kind, deviceKey}, {deviceKey, deviceOf(string(tile, "device"))}};
            continue;
        }
        QVariantMap c = tile.value(collectionKey).toMap();
        QVariantList inside;
        for (const QVariant &id : c.value(QStringLiteral("devices")).toList())
            inside << deviceOf(id.toString());
        c.insert(kind, collectionKey);
        c.insert(QStringLiteral("devices"), inside);
        out << c;
    }
    // With no view the group's order, so the devices still show.
    if (out.isEmpty()) {
        for (const QVariant &d : m_devices)
            out << QVariantMap{{kind, deviceKey}, {deviceKey, d}};
    }
    return out;
}

bool Member::arrange(const QVariantMap &op)
{
    Failure failure;
    if (!m_showcase)
        ask(one("devicesArrange", op), QStringLiteral("arrange"), &failure);
    if (!failure.isNull()) {
        showError(failure);
        return false;
    }
    refresh();
    return true;
}

void Member::tellScreen()
{
    if (!running() || m_showcase)
        return;
    const bool active = onScreen();
    Failure failure;
    ask(one(active ? "hostResume" : "hostPause", QVariantMap()), active ? QStringLiteral("engine: resume") : QStringLiteral("engine: pause"), &failure);
    if (!failure.isNull())
        Errors::log(failure.details);
}

void Member::arrived(const QVariantMap &e)
{
    const auto of = [&e](const char *kind) { return e.value(QString::fromLatin1(kind)).toMap(); };
    if (e.contains(QStringLiteral("stateChanged"))) {
        takeState(of("stateChanged"));
    } else if (e.contains(QStringLiteral("process")) || e.contains(QStringLiteral("clipFilesMoving")) || e.contains(QStringLiteral("clipFilesArrived"))) {
        if (onEvent)
            onEvent(e);
        // In front the app shows them itself.
        const QVariantMap files = of("clipFilesArrived");
        if (!files.isEmpty() && !onScreen())
            emit filesArrived(string(files, "id"), string(files.value(QStringLiteral("origin")).toMap(), "name"));
    } else if (e.contains(QStringLiteral("clipArrived"))) {
        copyCame(of("clipArrived"));
    } else if (e.contains(QStringLiteral("clipStanding"))) {
        setPart("standing", of("clipStanding"));
    } else if (e.contains(QStringLiteral("engineBug"))) {
        // The engine starts its member again by itself.
        const Failure f = Words::failure(of("engineBug"), QStringLiteral("engine"));
        Errors::log(f.details);
        emit panicked(f.details);
    }
}

// The clipboard.

void Member::seen(const QString &key)
{
    if (!key.isEmpty())
        m_seen = key;
}

QString Member::imageKey(const QByteArray &png)
{
    return QChar(0) + QStringLiteral("image:") + QString::fromLatin1(QCryptographicHash::hash(png, QCryptographicHash::Sha256).toHex());
}

void Member::opened()
{
    if (!running() || paused())
        return;
    const quint64 before = m_order.writes();
    const QMimeData *data = QGuiApplication::clipboard()->mimeData();
    QString key;
    bool image = false, own = false;
    if (data && data->hasImage() && !data->hasText()) {
        const QImage held = qvariant_cast<QImage>(data->imageData());
        if (!held.isNull()) {
            image = true;
            key = imageKey(pngOf(held));
            // What the app itself wrote never goes out again
            // (docs/design.md, "The one button"). Aurora OS gives no change
            // count, and an image read back is encoded anew, so the app
            // knows its own by that encoding and hands the core the key of
            // the copy it took.
            if (!m_ownRead.isEmpty() && key == m_ownRead) {
                key = m_ownKey;
                own = true;
            }
        }
    } else {
        key = QGuiApplication::clipboard()->text();
    }
    // A text a password manager marked (KDE's hint, any value) goes to the
    // group as a secret.
    const bool secret = data && data->hasFormat(QStringLiteral("x-kde-passwordManagerHint"));
    // Something the app does not send (files, or another type) stays as
    // it is, rather than the group's copy going over it.
    if (key.isEmpty() && data && !data->formats().isEmpty())
        return showError({Text::of("error_clipboard_unreadable"), QStringLiteral("clip: the clipboard holds ") + data->formats().join(QStringLiteral(", "))});
    const bool moved = !key.isEmpty() && key != m_seen;
    seen(key);
    Failure failure;
    const QVariantMap b = ask(one("clipOpened", QVariantMap{{QStringLiteral("board"), key}, {QStringLiteral("changed"), moved}}), QStringLiteral("clip: opened"), &failure)
                              .value(QStringLiteral("clipButton")).toMap();
    if (!failure.isNull())
        return showError(failure);
    if (!flag(b, "sends")) {
        if (b.contains(QStringLiteral("copy")))
            take(b.value(QStringLiteral("copy")).toMap());
        return;
    }
    // A muted phone's copies stay its own; the main page says so.
    if (muted() || own)
        return;
    if (image)
        showError({Text::of("error_media_one_device"), QStringLiteral("clip: the clipboard holds an image")});
    else
        sendBoardText(key, secret, before);
}

void Member::dropReceived()
{
    m_lastId.clear();
    m_lastFrom.clear();
    m_lastText.clear();
    emit changed();
}

void Member::copyReceived()
{
    const QString id = m_lastId;
    dropReceived();
    if (!running() || id.isEmpty())
        return;
    Failure failure;
    const QVariantMap copy = ask(one("clipCurrent", QVariantMap()), QStringLiteral("clip: current"), &failure)
                                 .value(QStringLiteral("clipCurrent")).toMap().value(QStringLiteral("copy")).toMap();
    if (!failure.isNull())
        return showError(failure);
    if (string(copy, "id") == id)
        take(copy);
}

void Member::sendBoardText(const QString &text, bool secret, quint64 before)
{
    // A text goes out once, and an app that comes to the front has no
    // connection yet. Off the GUI thread: both answers wait for the network.
    later(one("hostWait", QVariantMap{{QStringLiteral("timeoutMs"), connectWaitMs}}), QStringLiteral("clip: wait"), [this, text, secret, before](const QVariantMap &, const Failure &) {
        later(one("clipSend", QVariantMap{{QStringLiteral("text"), text}, {QStringLiteral("secret"), secret}}), QStringLiteral("clip: send"),
              [this, text, secret, before](const QVariantMap &answer, const Failure &failure) {
                  if (!failure.isNull())
                      return showError(failure);
                  m_error.clear();
                  setLast(text, secret);
                  // A copy of another device that is older went over it meanwhile.
                  const QVariantMap copy = answer.value(QStringLiteral("clipSend")).toMap().value(QStringLiteral("copy")).toMap();
                  if (m_order.sent(quint64(number(copy, "place")), before))
                      write(text, isSecret(copy), keptMs(copy));
              });
    });
}

void Member::sendText(const QString &text, bool secret)
{
    if (!running() || muted() || text.isEmpty())
        return;
    sendBoardText(text, secret, m_order.writes());
}

void Member::took(const QString &id)
{
    later(one("clipTook", one("copy", id)), QStringLiteral("clip: took"), [](const QVariantMap &, const Failure &failure) {
        if (!failure.isNull())
            Errors::log(failure.details);
    });
}

void Member::take(const QVariantMap &copy)
{
    if (isText(copy)) {
        const QString text = string(copy, "text");
        if (text.isEmpty())
            return;
        if (m_order.put(quint64(number(copy, "place"))))
            write(text, isSecret(copy), keptMs(copy));
        return took(string(copy, "id"));
    }
    if (m_fetching || !m_engine)
        return;
    const QString folder = QDir(place(QStandardPaths::DownloadLocation))
                               .filePath(QStringLiteral("CBB/") + QDateTime::currentDateTime().toString(QStringLiteral("yyyy-MM-dd hh.mm.ss")));
    m_fetching = true;
    emit changed();
    // The engine fetches off the GUI thread: it waits for the network.
    later(one("clipMedia", QVariantMap{{QStringLiteral("copy"), string(copy, "id")}, {QStringLiteral("into"), folder}, {QStringLiteral("max"), maxFetchBytes}}),
          QStringLiteral("clip: fetch"), [this, copy, folder](const QVariantMap &answer, const Failure &failure) {
              m_fetching = false;
              if (!failure.isNull())
                  return showError(failure);
              took(string(copy, "id"));
              fetched(copy, folder, answer.value(QStringLiteral("clipMedia")).toMap().value(QStringLiteral("parts")).toList());
          });
}

void Member::fetched(const QVariantMap &copy, const QString &folder, const QVariantList &parts)
{
    int files = 0;
    QString single, type;
    for (const QVariant &p : parts) {
        if (flag(p.toMap(), "dir"))
            continue;
        ++files;
        single = string(p.toMap(), "file");
        type = string(p.toMap(), "type");
    }
    // One image or video goes to Pictures/CBB or Videos/CBB, where the
    // gallery shows it as an album; other files stay in their folder in
    // Downloads/CBB.
    QString where = folder;
    const bool picture = type.startsWith(QLatin1String("image/"));
    if (files == 1 && (picture || type.startsWith(QLatin1String("video/")))) {
        const QDir to(QDir(place(picture ? QStandardPaths::PicturesLocation : QStandardPaths::MoviesLocation)).filePath(QStringLiteral("CBB")));
        const QString name = QFileInfo(folder).fileName() + QLatin1Char('.') + QFileInfo(single).suffix();
        if (to.mkpath(QStringLiteral(".")) && QFile::rename(single, to.filePath(name))) {
            QDir(folder).removeRecursively();
            single = to.filePath(name);
            where = to.path();
        } else {
            Errors::log(QStringLiteral("clip: the file stays in ") + folder + QStringLiteral(": ") + to.path() + QStringLiteral(" is not writable"));
        }
    }
    // One image goes into the clipboard as well, and stays out of the phone's
    // next sending.
    const bool image = files == 1 && isImage(type);
    if (image && !ImageFit::fits(single)) {
        Errors::log(QStringLiteral("clip: the image stays a file: too many pixels to decode"));
    } else if (image) {
        const QImage img(single);
        QFile f(single);
        if (!img.isNull() && f.open(QIODevice::ReadOnly) && m_order.put(quint64(number(copy, "place")))) {
            QGuiApplication::clipboard()->setImage(img);
            m_ownRead = imageKey(pngOf(img));
            m_ownKey = imageKey(f.readAll());
            seen(m_ownKey);
        }
    }
    m_error.clear();
    m_last = image ? Text::of("last_image") : files == 1 && where != folder ? Text::of("last_video") : Text::of("last_files", {QString::number(files)});
    Errors::log(QStringLiteral("clip: saved %1 files of the group's copy").arg(files));
    emit saved(where, files);
    emit changed();
}

// A copy that came: the main page's last received line, and while the app is
// on the screen and sync is on, into the clipboard, images and files too; in
// the background it writes nothing.
void Member::copyCame(const QVariantMap &copy)
{
    const QVariantMap origin = copy.value(QStringLiteral("origin")).toMap();
    if (flag(copy, "unread") || string(origin, "id") == m_me)
        return;
    const QString id = string(copy, "id"), name = string(origin, "name");
    m_lastId = id;
    m_lastFrom = name.isEmpty() ? deviceName(string(origin, "id")) : name;
    m_lastText = string(copy, "kind") == QLatin1String("TEXT") ? string(copy, "text") : QString();
    emit changed();
    // The line goes when the copy's lifetime runs out.
    QTimer::singleShot(int(qMin(ttlOf(copy), dayMs)), this, [this, id]() {
        if (m_lastId == id)
            dropReceived();
    });
    if (onScreen() && !paused())
        take(copy);
}

void Member::write(const QString &text, bool secret, qint64 ttlMs)
{
    QGuiApplication::clipboard()->setText(text);
    seen(text);
    setLast(text, secret);
    // A secret leaves the clipboard when its time is up, unless something
    // else replaced it meanwhile.
    if (ttlMs > 0) {
        QTimer::singleShot(int(qMin(ttlMs, dayMs)), this, [text]() {
            if (QGuiApplication::clipboard()->text() == text)
                QGuiApplication::clipboard()->clear();
        });
    }
}

void Member::setLast(const QString &text, bool secret)
{
    const QString line = text.simplified();
    m_last = secret ? Text::of("last_secret") : line.size() > 60 ? line.left(59) + QChar(0x2026) : line;
    emit changed();
}
