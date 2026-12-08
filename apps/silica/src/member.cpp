// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "member.h"

#include "errors.h"
#include "imagefit.h"
#include "platform/keystore.h"

#include <QBuffer>
#include <QClipboard>
#include <QCoreApplication>
#include <QCryptographicHash>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QGuiApplication>
#include <QMimeData>
#include <QMimeDatabase>
#include <QStandardPaths>

#include <algorithm>

namespace {

// The most bytes the phone fetches of a copy, or sends of shared files.
const qint64 maxFetchBytes = 200ll << 20;
const qint64 maxSendBytes = 50ll << 20;

// How often the main page's devices are brought up to date.
const int peerPollMs = 3000;

// A copy's lifetime when it names none: five minutes, a minute for a
// secret (D-129).
const qint64 copyTtlMs = 300000;
const qint64 secretTtlMs = 60000;

bool isImage(const QString &type)
{
    return type == QStringLiteral("image/png") || type == QStringLiteral("image/jpeg") || type == QStringLiteral("image/gif");
}

bool isSecret(cbb_api_v1_CopyKind kind)
{
    return kind == cbb_api_v1_CopyKind_SECRET || kind == cbb_api_v1_CopyKind_SECRET_HIDDEN;
}

QString roleName(cbb_api_v1_EngineHelloResult_Role role)
{
    switch (role) {
    case cbb_api_v1_EngineHelloResult_Role_ROOT: return QStringLiteral("root");
    case cbb_api_v1_EngineHelloResult_Role_ADMIN: return QStringLiteral("admin");
    case cbb_api_v1_EngineHelloResult_Role_MEMBER: return QStringLiteral("member");
    default: break;
    }
    return QStringLiteral("none");
}

QString levelName(cbb_api_v1_KeyLevel level)
{
    switch (level) {
    case cbb_api_v1_KeyLevel_KEY_PROVEN: return QStringLiteral("proven");
    default: break;
    }
    return QStringLiteral("hardware");
}

// Unix milliseconds as a time; invalid for 0, until it is lifted.
QDateTime until(uint64_t ms)
{
    return ms ? QDateTime::fromMSecsSinceEpoch(qint64(ms)) : QDateTime();
}

// A tile of the arrangement as the pages name an item: {device: id} or
// {collection: id}.
void tileOf(const QVariantMap &item, cbb_api_v1_Tile *tile, Api::Arena &a)
{
    if (item.contains(QStringLiteral("collection"))) {
        tile->which_tile = cbb_api_v1_Tile_collection_tag;
        tile->tile.collection.id = a.str(item.value(QStringLiteral("collection")).toString());
    } else {
        tile->which_tile = cbb_api_v1_Tile_device_tag;
        tile->tile.device = a.id(item.value(QStringLiteral("device")).toString());
    }
}

} // namespace

Member::Member(QObject *parent) : QObject(parent)
{
    m_peerTimer.setInterval(peerPollMs);
    connect(&m_peerTimer, &QTimer::timeout, this, &Member::pollPeers);
}

Member::~Member()
{
    stop();
}

bool Member::start(const Engine::Config &cfg, Failure *failure)
{
    if (m_engine)
        return true;
    Engine *e = Engine::open(cfg, failure);
    if (!e) {
        m_error = Errors::shown(*failure);
        emit changed();
        return false;
    }
    m_engine = share(e);
    connect(e, &Engine::arrived, this, &Member::onEvent);
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_engine_hello_tag);
    r.op.engine_hello.app = a.str(QStringLiteral("aurora"));
    r.op.engine_hello.app_version = a.str(cfg.version);
    Api::Response hello(cbb_api_v1_Response_fields);
    if (!m_engine->call(r, hello, failure)) {
        m_engine.clear();
        m_error = Errors::shown(*failure);
        emit changed();
        return false;
    }
    m_inGroup = hello->result.engine_hello.in_group;
    m_error.clear();
    Errors::log(QStringLiteral("engine: open, %1").arg(m_inGroup ? QStringLiteral("in a group") : QStringLiteral("in no group")));
    if (m_inGroup)
        joined();
    emit changed();
    return true;
}

void Member::showcase(const QString &device, const QString &group, const QVariantList &devices)
{
    m_showcase = true;
    m_device = device;
    m_group = group;
    m_role = QStringLiteral("root");
    m_devices = devices;
    m_groupState = QVariantMap{{QStringLiteral("stop"), QStringLiteral("none")}, {QStringLiteral("key_level"), QStringLiteral("hardware")}};
    emit groupChanged();
    emit devicesChanged();
    emit changed();
}

void Member::stop()
{
    if (!m_engine)
        return;
    m_engine->disconnect(this);
    m_engine.clear();
    m_peerTimer.stop();
    m_inGroup = false;
    m_listening = false;
    m_fetching = false;
    m_device.clear();
    m_group.clear();
    m_role = QStringLiteral("none");
    m_peers.clear();
    m_devices.clear();
    m_groupState.clear();
    m_notices.clear();
    m_why.clear();
    emit devicesChanged();
    m_paused = m_muted = false;
    m_periodDue = m_periodOverdue = false;
    readAway(nullptr);
    emit awayChanged();
    emit groupChanged();
    Errors::log(QStringLiteral("engine: stopped"));
    emit changed();
}

void Member::joined()
{
    if (!m_engine)
        return;
    m_inGroup = true;
    readStatus();
    Errors::log(QStringLiteral("member: in the group %1 as %2").arg(m_group.left(16), m_device));
    m_peerTimer.start();
    pollStanding();
    pollDevices();
    pollAway();
    emit changed();
}

bool Member::leave(bool removingAll, QStringList *others, QStringList *missed, Failure *failure)
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_group_leave_tag);
    r.op.group_leave.remove_all = removingAll;
    Api::Response a(cbb_api_v1_Response_fields);
    if (!ask(r, a, failure)) {
        if (!removingAll && failure->code == QLatin1String("group/root_leaves")) {
            for (const QString &name : failure->engineDetails.split(QLatin1Char('\n'))) {
                if (!name.isEmpty())
                    others->append(name);
            }
        }
        return false;
    }
    if (a->which_result == cbb_api_v1_Response_group_leave_tag) {
        const cbb_api_v1_GroupLeaveResult &left = a->result.group_leave;
        QStringList reached;
        for (pb_size_t i = 0; i < left.reached_count; i++)
            reached.append(Api::text(left.reached[i]));
        for (pb_size_t i = 0; i < left.removed_count; i++) {
            const QString name = Api::text(left.removed[i]);
            if (!reached.contains(name))
                missed->append(name);
        }
    }
    m_inGroup = false;
    m_peerTimer.stop();
    m_listening = false;
    m_device.clear();
    m_group.clear();
    m_role = QStringLiteral("none");
    m_peers.clear();
    m_devices.clear();
    m_groupState.clear();
    m_notices.clear();
    m_why.clear();
    m_rootChanged.clear();
    m_lastId.clear();
    m_lastFrom.clear();
    m_lastText.clear();
    m_paused = m_muted = false;
    readAway(nullptr);
    emit devicesChanged();
    emit awayChanged();
    emit groupChanged();
    emit changed();
    return true;
}

bool Member::ask(cbb_api_v1_Request &request, Api::Response &response, Failure *failure) const
{
    if (!m_engine) {
        *failure = {QCoreApplication::translate("Errors", "The phone is not connected to its group yet. Try again in a moment."),
                    QStringLiteral("member: no engine")};
        return false;
    }
    return m_engine->call(request, response, failure);
}

void Member::showError(const Failure &failure)
{
    m_error = Errors::shown(failure);
    emit changed();
}

void Member::readStatus()
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_engine_status_tag);
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure)) {
        Errors::log(QStringLiteral("member: the status: %1 (%2)").arg(failure.message, failure.details));
        return;
    }
    const cbb_api_v1_EngineStatusResult &s = a->result.engine_status;
    const QString device = s.has_device ? Api::hex(s.device.id) : QString();
    const QString group = Api::text(s.group);
    const QString role = roleName(s.role);
    if (device == m_device && group == m_group && role == m_role)
        return;
    const bool roleChanged = role != m_role;
    m_device = device;
    m_group = group;
    m_role = role;
    if (roleChanged)
        handGroupKey();
    emit groupChanged();
}

void Member::handGroupKey()
{
    if (!m_engine)
        return;
    const bool member = m_role == QLatin1String("member");
    if (!admin() && !member) {
        if (!m_engine->groupKey().isEmpty()) {
            Failure failure;
            m_engine->setGroupKey(QByteArray(), &failure);
        }
        return;
    }
    // The admin key is found without its PIN, in the TEE's time. A member
    // offers the admin key it has to the group's root, so that the root can
    // make it an admin (D-141); the offer's proof is signed once a key,
    // which on Aurora needs the PIN's login then (admin/locked otherwise),
    // and a member that never chose a PIN has no admin key to offer.
    struct Hand : QThread
    {
        EngineRef engine;
        bool offer = false;
        void run() override
        {
            const KeyStore::Key key = KeyStore::ensure(KeyStore::Which::Admin);
            Failure failure;
            if (key.state != KeyStore::State::Ready || (!offer && engine->groupKey() == key.publicKey))
                return;
            if (!engine->setGroupKey(key.publicKey, &failure, offer) && failure.code != QLatin1String("admin/locked"))
                Errors::log(QStringLiteral("member: the admin key: %1 (%2)").arg(failure.message, failure.details));
        }
    };
    auto *t = new Hand;
    t->engine = m_engine;
    t->offer = member;
    connect(t, &QThread::finished, t, &QObject::deleteLater);
    t->start();
}

void Member::seen(const QString &key)
{
    if (!key.isEmpty())
        m_seen = key;
}

void Member::opened()
{
    if (!running() || m_paused)
        return;
    const QMimeData *data = QGuiApplication::clipboard()->mimeData();
    QByteArray png;
    QString key;
    bool own = false;
    if (data && data->hasImage() && !data->hasText()) {
        const QImage image = qvariant_cast<QImage>(data->imageData());
        if (!image.isNull()) {
            QBuffer buf(&png);
            buf.open(QIODevice::WriteOnly);
            image.save(&buf, "PNG");
            key = imageKey(png);
            // What the app itself wrote never goes out again
            // (docs/design.md, "The one button"). Aurora OS gives no change
            // count, and an image read back is encoded anew, so the app
            // knows its own by that encoding and hands the core the key of
            // the copy it took.
            if (!m_ownRead.isEmpty() && key == m_ownRead) {
                key = m_ownKey;
                png.clear();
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
        return showError({tr("The clipboard holds something CBB does not send from the clipboard, so it was left as it is. Copy a text or an image, or share files with CBB."),
                          QStringLiteral("member: the clipboard holds ") + data->formats().join(QStringLiteral(", "))});
    const bool moved = !key.isEmpty() && key != m_seen;
    seen(key);
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_opened_tag);
    r.op.clip_opened.board = arena.str(key);
    r.op.clip_opened.changed = moved;
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        return showError(failure);
    const cbb_api_v1_ClipButtonResult &b = a->result.clip_button;
    if (b.sends) {
        // A muted phone's copies stay its own; the main page says so.
        if (m_muted || own)
            return;
        if (!png.isEmpty())
            sendImage(png);
        else
            sendBoardText(key, secret);
        return;
    }
    if (b.has_copy)
        take(b.copy);
}

void Member::copyReceived()
{
    const QString id = m_lastId;
    m_lastId.clear();
    m_lastFrom.clear();
    m_lastText.clear();
    emit changed();
    if (!running() || id.isEmpty())
        return;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_current_tag);
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        return showError(failure);
    if (a->result.clip_current.has_copy && Api::hex(a->result.clip_current.copy.id) == id)
        take(a->result.clip_current.copy);
}

void Member::sendBoardText(const QString &text, bool secret)
{
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_send_tag);
    r.op.clip_send.text = arena.str(text);
    r.op.clip_send.secret = secret;
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        return showError(failure);
    m_error.clear();
    setLast(text, secret);
}

void Member::sendText(const QString &text, bool secret)
{
    if (!running() || m_muted || text.isEmpty())
        return;
    sendBoardText(text, secret);
}

QString Member::imageKey(const QByteArray &png)
{
    return QChar(0) + QStringLiteral("image:") + QString::fromLatin1(QCryptographicHash::hash(png, QCryptographicHash::Sha256).toHex());
}

void Member::sendImage(const QByteArray &png)
{
    if (png.size() > maxSendBytes)
        return;
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_send_media_tag);
    auto *part = static_cast<cbb_api_v1_MediaPart *>(arena.array(1, sizeof(cbb_api_v1_MediaPart)));
    part->type = arena.str(QStringLiteral("image/png"));
    part->data = arena.bytes(png);
    r.op.clip_send_media.parts_count = 1;
    r.op.clip_send_media.parts = part;
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        return showError(failure);
    m_error.clear();
    m_last = tr("An image");
    emit changed();
}

void Member::sendFiles(const QStringList &paths)
{
    if (!running() || m_muted || paths.isEmpty())
        return;
    Failure failure;
    const int count = copyMedia(paths, &failure).isEmpty() ? 0 : paths.size();
    if (!failure.isNull())
        return showError(failure);
    m_error.clear();
    m_last = count == 1 ? QFileInfo(paths.first()).fileName() : tr("%1 files").arg(count);
    emit changed();
}

QString Member::copyFiles(const QStringList &paths, Failure *failure)
{
    if (!running()) {
        *failure = Failure{QCoreApplication::translate("Errors", "The phone is not connected to its group yet. Try again in a moment."),
                           QStringLiteral("paste: no group")};
        return QString();
    }
    if (m_muted) {
        *failure = Failure{tr("An admin muted this phone, so its copies stay on it."), QStringLiteral("paste: muted")};
        return QString();
    }
    return copyMedia(paths, failure);
}

QString Member::copyMedia(const QStringList &paths, Failure *failure)
{
    QMimeDatabase mimes;
    QList<QFileInfo> files;
    qint64 total = 0;
    for (const QString &p : paths) {
        const QFileInfo fi(p);
        if (!fi.isFile())
            continue;
        total += fi.size();
        files << fi;
    }
    if (files.isEmpty()) {
        *failure = Failure{tr("There is nothing to send: no file could be read."), QStringLiteral("share: no readable file")};
        return QString();
    }
    if (total > maxSendBytes) {
        *failure = Failure{tr("The files are too large: up to 50 MB go together."), QStringLiteral("share: %1 bytes").arg(total)};
        return QString();
    }
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_send_media_tag);
    auto *parts = static_cast<cbb_api_v1_MediaPart *>(arena.array(size_t(files.size()), sizeof(cbb_api_v1_MediaPart)));
    for (int i = 0; i < files.size(); ++i) {
        const QFileInfo &fi = files.at(i);
        const QString type = mimes.mimeTypeForFile(fi).name();
        parts[i].file = arena.str(fi.absoluteFilePath());
        // A lone image goes as clipboard data, so that it lands in the
        // other devices' clipboards; files keep their names.
        if (paths.size() == 1 && isImage(type))
            parts[i].type = arena.str(type);
        else
            parts[i].path = arena.str(fi.fileName());
    }
    r.op.clip_send_media.parts_count = pb_size_t(files.size());
    r.op.clip_send_media.parts = parts;
    Api::Response a(cbb_api_v1_Response_fields);
    if (!ask(r, a, failure))
        return QString();
    return a->result.clip_send_media.has_copy ? Api::hex(a->result.clip_send_media.copy.id) : QString();
}

void Member::took(const QByteArray &id)
{
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_took_tag);
    r.op.clip_took.copy = arena.bytes(id);
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        Errors::log(QStringLiteral("member: took: %1 (%2)").arg(failure.message, failure.details));
}

void Member::take(const cbb_api_v1_Copy &copy)
{
    const QByteArray id = Api::bytes(copy.id);
    if (copy.kind != cbb_api_v1_CopyKind_MEDIA && copy.kind != cbb_api_v1_CopyKind_FILES) {
        // A secret the phone took leaves the clipboard when its lifetime runs
        // out, a minute unless its sender set another (D-129).
        const bool secret = isSecret(copy.kind);
        write(Api::text(copy.text), secret, secret ? (copy.ttl_ms ? qint64(copy.ttl_ms) : secretTtlMs) : 0);
        took(id);
        return;
    }
    if (m_fetching || !m_engine)
        return;
    const QString base = QStandardPaths::writableLocation(QStandardPaths::DownloadLocation);
    const QString folder = QDir(base.isEmpty() ? QDir::homePath() : base)
                               .filePath(QStringLiteral("CBB/") + QDateTime::currentDateTime().toString(QStringLiteral("yyyy-MM-dd hh.mm.ss")));
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_media_tag);
    r.op.clip_media.copy = arena.bytes(id);
    r.op.clip_media.into = arena.str(folder);
    r.op.clip_media.max = uint64_t(maxFetchBytes);
    m_fetching = true;
    emit changed();
    // The engine fetches off the GUI thread: it waits for the network.
    EngineThread::launch(m_engine, r, this, [this, id, folder](EngineThread &t) {
        m_fetching = false;
        if (!t.failure.isNull())
            return showError(t.failure);
        took(id);
        const cbb_api_v1_ClipMediaResult &m = t.response->result.clip_media;
        int files = 0;
        QString image, single, singleType;
        for (pb_size_t i = 0; i < m.parts_count; ++i) {
            const cbb_api_v1_MediaPart &p = m.parts[i];
            if (p.dir)
                continue;
            ++files;
            single = Api::text(p.file);
            singleType = Api::text(p.type);
            if (isImage(singleType))
                image = single;
        }
        // One image or video goes to Pictures/CBB or Videos/CBB, where the
        // gallery shows it as an album, as Telegram does; other files stay
        // in their folder in Downloads/CBB.
        QString where = folder;
        const bool picture = singleType.startsWith(QStringLiteral("image/"));
        if (files == 1 && (picture || singleType.startsWith(QStringLiteral("video/")))) {
            const QString base = QStandardPaths::writableLocation(picture ? QStandardPaths::PicturesLocation : QStandardPaths::MoviesLocation);
            const QDir to(QDir(base.isEmpty() ? QDir::homePath() : base).filePath(QStringLiteral("CBB")));
            const QString name = QFileInfo(folder).fileName() + QLatin1Char('.') + QFileInfo(single).suffix();
            if (to.mkpath(QStringLiteral(".")) && QFile::rename(single, to.filePath(name))) {
                QDir(folder).removeRecursively();
                if (!image.isEmpty())
                    image = to.filePath(name);
                where = to.path();
            } else {
                Errors::log(QStringLiteral("member: the file stays in ") + folder + QStringLiteral(": ") + to.path() + QStringLiteral(" is not writable"));
            }
        }
        // One image goes into the clipboard as well, and stays out of the
        // phone's next sending.
        if (files == 1 && !image.isEmpty() && !ImageFit::fits(image)) {
            Errors::log(QStringLiteral("member: the image stays a file: too many pixels to decode"));
        } else if (files == 1 && !image.isEmpty()) {
            const QImage img(image);
            if (!img.isNull()) {
                QGuiApplication::clipboard()->setImage(img);
                QByteArray png;
                QBuffer buf(&png);
                buf.open(QIODevice::WriteOnly);
                img.save(&buf, "PNG");
                m_ownRead = imageKey(png);
                QFile f(image);
                m_ownKey = f.open(QIODevice::ReadOnly) ? imageKey(f.readAll()) : QString();
                if (m_ownKey.isEmpty())
                    m_ownRead.clear();
                seen(m_ownKey);
            }
        }
        m_error.clear();
        m_last = files == 1 && !image.isEmpty() ? tr("An image") : tr("%1 files in Downloads").arg(files);
        if (files == 1 && where != folder && image.isEmpty())
            m_last = tr("A video");
        Errors::log(QStringLiteral("member: saved %1 files of the group's copy").arg(files));
        emit saved(where, files);
        emit changed();
    });
}

void Member::onEvent(const QByteArray &bytes)
{
    Api::Event e(cbb_api_v1_Event_fields);
    if (!Api::decode(bytes, cbb_api_v1_Event_fields, &e.m)) {
        Errors::log(QStringLiteral("member: an event that does not read"));
        return;
    }
    switch (e->which_event) {
    case cbb_api_v1_Event_clip_arrived_tag: {
        const cbb_api_v1_Copy &copy = e->event.clip_arrived;
        const QString origin = copy.has_origin ? Api::hex(copy.origin.id) : QString();
        if (copy.unread || origin == m_device)
            return;
        const bool secret = isSecret(copy.kind);
        const bool text = copy.kind == cbb_api_v1_CopyKind_TEXT || secret;
        const bool active = qGuiApp->applicationState() == Qt::ApplicationActive;
        // The main page's last received line.
        m_lastId = Api::hex(copy.id);
        const QString name = copy.has_origin ? Api::text(copy.origin.name) : QString();
        m_lastFrom = name.isEmpty() ? deviceName(origin) : name;
        m_lastText = copy.kind == cbb_api_v1_CopyKind_TEXT ? Api::text(copy.text) : QString();
        emit changed();
        // The line goes when the copy's lifetime runs out (D-129): its own
        // ttl, else the group's default.
        const qint64 ttl = copy.ttl_ms ? qint64(copy.ttl_ms) : (secret ? secretTtlMs : copyTtlMs);
        const QString shown = m_lastId;
        QTimer::singleShot(int(qMin<qint64>(ttl, 24 * 3600 * 1000)), this, [this, shown]() {
            if (m_lastId != shown)
                return;
            m_lastId.clear();
            m_lastFrom.clear();
            m_lastText.clear();
            emit changed();
        });
        // While on the screen and in sync the phone takes copies like a
        // computer, images and files too; in the background it writes
        // nothing (D-128).
        if (!active || m_paused)
            return;
        if (text && !Api::text(copy.text).isEmpty())
            take(copy);
        else if (!text)
            take(copy);
        return;
    }
    case cbb_api_v1_Event_clip_standing_tag:
        readStanding(e->event.clip_standing);
        return;
    case cbb_api_v1_Event_group_changed_tag:
        readStatus();
        pollDevices();
        return;
    case cbb_api_v1_Event_group_notice_tag:
    case cbb_api_v1_Event_group_halted_tag:
        pollDevices();
        return;
    case cbb_api_v1_Event_group_root_changed_tag: {
        // Every device shows it until the person saw it, and nobody turns it off.
        const cbb_api_v1_Event_RootChanged &rc = e->event.group_root_changed;
        const QString from = rc.has_from ? Api::hex(rc.from.id) : QString();
        const QString to = rc.has_to ? Api::hex(rc.to.id) : QString();
        Errors::log(QStringLiteral("member: the group's root changed from %1 to %2").arg(from, to));
        m_rootChanged = QVariantMap{
            {QStringLiteral("from"), deviceName(from)},
            {QStringLiteral("to"), deviceName(to)},
            {QStringLiteral("seq"), double(rc.root_generation)},
        };
        readStatus();
        emit devicesChanged();
        pollDevices();
        return;
    }
    case cbb_api_v1_Event_engine_bug_tag: {
        const Failure f = Api::failure(e->event.engine_bug);
        Errors::log(QStringLiteral("member: %1").arg(f.details));
        emit panicked(f.details);
        return;
    }
    default:
        // Logs come through Engine::onLog, processes to their Process.
        return;
    }
}

bool Member::listen(Failure *failure)
{
    if (!running()) {
        *failure = {QCoreApplication::translate("Errors", "The phone is not connected to its group yet. Try again in a moment."),
                    QStringLiteral("member: not running")};
        return false;
    }
    if (m_listening)
        return true;
    // The member port, else any free one (docs/protocol.md, "Discovery").
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_host_listen_tag);
    r.op.host_listen.port = 7700;
    Api::Response a(cbb_api_v1_Response_fields);
    if (!ask(r, a, failure)) {
        Failure again;
        r = Api::request(cbb_api_v1_Request_host_listen_tag);
        if (!ask(r, a, &again))
            return false;
        *failure = Failure();
    }
    m_listening = true;
    Errors::log(QStringLiteral("member: listening on port %1").arg(a->result.host_listen.port));
    return true;
}

void Member::pause(int minutes)
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_sync_tag);
    r.op.clip_sync.on = false;
    r.op.clip_sync.for_ms = uint64_t(qMax(0, minutes)) * 60 * 1000;
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        return showError(failure);
    Errors::log(minutes > 0 ? QStringLiteral("member: sync is off for %1 min").arg(minutes) : QStringLiteral("member: sync is off until turned on"));
    readStanding(a->result.standing);
}

void Member::resume()
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_sync_tag);
    r.op.clip_sync.on = true;
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        return showError(failure);
    Errors::log(QStringLiteral("member: sync is on"));
    readStanding(a->result.standing);
}

void Member::pollStanding()
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_clip_standing_tag);
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (ask(r, a, &failure))
        readStanding(a->result.standing);
}

void Member::readStanding(const cbb_api_v1_Standing &s)
{
    const QDateTime pausedUntil = s.sync_off ? until(s.sync_off_until_ms) : QDateTime();
    const QDateTime mutedUntil = s.muted ? until(s.muted_until_ms) : QDateTime();
    if (s.sync_off == m_paused && s.muted == m_muted && pausedUntil == m_pausedUntil && mutedUntil == m_mutedUntil)
        return;
    if (s.muted != m_muted)
        Errors::log(QStringLiteral("member: %1 this phone").arg(s.muted ? QStringLiteral("muted") : QStringLiteral("unmuted")));
    m_paused = s.sync_off;
    m_muted = s.muted;
    m_pausedUntil = pausedUntil;
    m_mutedUntil = mutedUntil;
    emit changed();
}

void Member::write(const QString &text, bool secret, qint64 ttlMs)
{
    QClipboard *board = QGuiApplication::clipboard();
    board->setText(text);
    seen(text);
    setLast(text, secret);
    // A secret leaves the clipboard when its time is up, unless something
    // else replaced it meanwhile.
    if (secret && ttlMs > 0) {
        QTimer::singleShot(int(qMin<qint64>(ttlMs, 24 * 3600 * 1000)), this, [text]() {
            QClipboard *b = QGuiApplication::clipboard();
            if (b->text() == text)
                b->clear();
        });
    }
}

void Member::pollPeers()
{
    if (!running())
        return;
    // A pause or a mute that ran out ends on its own.
    pollStanding();
    pollDevices();
    pollAway();
}

void Member::setAway(bool on)
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_away_set_tag);
    r.op.away_set.on = on;
    // Turning it on is the person's consent to the servers it uses.
    r.op.away_set.consent = on;
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure)) {
        showError(failure);
        pollAway();
        return;
    }
    Errors::log(on ? QStringLiteral("member: sync over the internet is on") : QStringLiteral("member: sync over the internet is off"));
    pollAway();
}

void Member::pollAway()
{
    if (!running())
        return;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_away_status_tag);
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure)) {
        Errors::log(QStringLiteral("member: sync over the internet: %1 (%2)").arg(failure.message, failure.details));
        return;
    }
    const cbb_api_v1_Away &away = a->result.away;
    if (away.period_due != m_periodDue || away.period_overdue != m_periodOverdue) {
        m_periodDue = away.period_due;
        m_periodOverdue = away.period_overdue;
        emit awayChanged();
    }
    readAway(&away);
}

void Member::readAway(const cbb_api_v1_Away *away)
{
    const bool on = away && away->on;
    const QString hub = away && away->has_hub ? Api::hex(away->hub.id) : QString();
    QString status = QStringLiteral("off");
    QString hubName;
    if (on) {
        bool online = false;
        for (const QVariant &d : m_devices) {
            const QVariantMap m = d.toMap();
            if (m.value(QStringLiteral("id")).toString() == hub) {
                hubName = m.value(QStringLiteral("name")).toString();
                // On the local network: connected here, not through another computer.
                online = m.value(QStringLiteral("online")).toBool() && !m.value(QStringLiteral("through_hub")).toBool();
            }
        }
        if (hub.isEmpty())
            status = QStringLiteral("waiting");
        else if (away->has_through)
            status = QStringLiteral("connected");
        else if (online)
            status = QStringLiteral("home");
        else
            status = QStringLiteral("connecting");
    }
    // The error of a state that could not be read shows even while off.
    const Failure failure = away ? Failure{Api::text(away->error), Api::text(away->detail)} : Failure();
    bool changed = on != m_awayOn || status != m_awayStatus || hubName != m_awayHub;
    if (failure.message != m_awayFailure) {
        m_awayFailure = failure.message;
        m_awayError = failure.isNull() ? QString() : Errors::shown(failure);
        changed = true;
    }
    m_awayOn = on;
    m_awayStatus = status;
    m_awayHub = hubName;
    // The relay the phone meets the group at; none while it meets none.
    const bool relay = away && away->has_relay;
    const QString relayAt = relay ? Api::text(away->relay.endpoint) : QString();
    const bool relayConnected = relay && away->relay.connected;
    const int relayOnline = relay ? int(away->relay.online) : 0;
    const Failure relayFailure = relay ? Failure{Api::text(away->relay.error), Api::text(away->relay.detail)} : Failure();
    const bool relayProject = relay && away->relay.project;
    if (relayAt != m_relayAt || relayConnected != m_relayConnected || relayOnline != m_relayOnline || relayProject != m_relayProject)
        changed = true;
    m_relayAt = relayAt;
    m_relayProject = relayProject;
    m_relayConnected = relayConnected;
    m_relayOnline = relayOnline;
    if (relayFailure.message != m_relayFailure) {
        m_relayFailure = relayFailure.message;
        m_relayError = relayFailure.isNull() ? QString() : Errors::shown(relayFailure);
        changed = true;
    }
    if (changed)
        emit awayChanged();
}

void Member::pollDevices()
{
    if (!running())
        return;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_devices_list_tag);
    r.op.devices_list.offline = true;
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure)) {
        Errors::log(QStringLiteral("member: the devices: %1 (%2)").arg(failure.message, failure.details));
        return;
    }
    QVariantList devices;
    QStringList peers;
    QStringList offers;
    const cbb_api_v1_DevicesListResult &list = a->result.devices_list;
    for (pb_size_t i = 0; i < list.devices_count; ++i) {
        const cbb_api_v1_Device &d = list.devices[i];
        const QVariantMap m = Api::device(d);
        devices << m;
        if (d.online && !d.self)
            peers << m.value(QStringLiteral("name")).toString();
        // The devices that offered this phone an admin key at pairing and
        // are no admins yet.
        if (d.offers_admin && !d.admin)
            offers << m.value(QStringLiteral("id")).toString();
    }
    QVariantList why = m_why;
    cbb_api_v1_Request w = Api::request(cbb_api_v1_Request_devices_why_tag);
    Api::Response wa(cbb_api_v1_Response_fields);
    if (ask(w, wa, &failure)) {
        why.clear();
        for (pb_size_t i = 0; i < wa->result.devices_why.why_count; ++i)
            why << Api::why(wa->result.devices_why.why[i]);
    }
    QVariantMap groupState = m_groupState;
    cbb_api_v1_Request g = Api::request(cbb_api_v1_Request_group_snapshot_tag);
    Api::Response ga(cbb_api_v1_Response_fields);
    Failure groupFailure;
    if (ask(g, ga, &groupFailure)) {
        const cbb_api_v1_GroupSnapshotResult &s = ga->result.group_snapshot;
        groupState = QVariantMap{
            {QStringLiteral("root_device"), s.has_root ? Api::hex(s.root.id) : QString()},
            {QStringLiteral("key_level"), levelName(s.key_level)},
            {QStringLiteral("ttl_ms"), double(s.copy_ttl_ms)},
            {QStringLiteral("secret_ttl_ms"), double(s.secret_ttl_ms)},
            {QStringLiteral("halted"), s.halted},
            {QStringLiteral("update_needed"), s.update_needed},
            {QStringLiteral("offers_admin"), offers},
        };
    }
    QVariantList notices = m_notices;
    cbb_api_v1_Request n = Api::request(cbb_api_v1_Request_group_notices_tag);
    Api::Response na(cbb_api_v1_Response_fields);
    Failure noticesFailure;
    if (ask(n, na, &noticesFailure)) {
        notices.clear();
        for (pb_size_t i = 0; i < na->result.group_notices.notices_count; ++i)
            notices << Api::notice(na->result.group_notices.notices[i]);
    }
    if (peers != m_peers) {
        m_peers = peers;
        emit changed();
    }
    const bool removed = !devices.isEmpty()
        && std::none_of(devices.cbegin(), devices.cend(), [](const QVariant &d) { return d.toMap().value(QStringLiteral("self")).toBool(); });
    m_removedReads = removed ? m_removedReads + 1 : 0;
    if (devices != m_devices || why != m_why || groupState != m_groupState || notices != m_notices || removed != m_removed) {
        m_removed = removed;
        m_devices = devices;
        m_why = why;
        m_groupState = groupState;
        m_notices = notices;
        emit devicesChanged();
    }
    if (m_removedReads == 2)
        emit leaveDue();
}

void Member::dismissNotice(const QString &id)
{
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_group_dismiss_tag);
    r.op.group_dismiss.id = arena.str(id);
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (!ask(r, a, &failure))
        showError(failure);
    pollDevices();
}

void Member::rootChangeSeen()
{
    if (m_rootChanged.isEmpty())
        return;
    m_rootChanged.clear();
    emit devicesChanged();
    // The engine remembers it too, so the card does not come back when
    // the app starts again.
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_group_root_change_seen_tag);
    Api::Response a(cbb_api_v1_Response_fields);
    Failure failure;
    if (running() && !ask(r, a, &failure))
        showError(failure);
}

QString Member::deviceName(const QString &id) const
{
    for (const QVariant &v : m_devices) {
        const QVariantMap d = v.toMap();
        if (d.value(QStringLiteral("id")).toString() == id) {
            const QString name = d.value(QStringLiteral("name")).toString();
            return name.isEmpty() ? id : name;
        }
    }
    return id;
}

QVariantMap Member::view(Failure *failure) const
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_devices_view_tag);
    Api::Response a(cbb_api_v1_Response_fields);
    if (!running() || !ask(r, a, failure)) {
        if (failure->isNull())
            *failure = {QCoreApplication::translate("Errors", "The phone is not connected to its group yet. Try again in a moment."),
                        QStringLiteral("view: no group")};
        return QVariantMap();
    }
    const cbb_api_v1_DevicesViewResult &v = a->result.devices_view;
    QVariantList tiles;
    for (pb_size_t i = 0; i < v.tiles_count; ++i) {
        const cbb_api_v1_Tile &t = v.tiles[i];
        if (t.which_tile == cbb_api_v1_Tile_device_tag) {
            tiles << QVariantMap{{QStringLiteral("device"), Api::hex(t.tile.device)}};
            continue;
        }
        QStringList inside;
        for (pb_size_t j = 0; j < t.tile.collection.devices_count; ++j)
            inside << Api::hex(t.tile.collection.devices[j]);
        tiles << QVariantMap{{QStringLiteral("collection"),
                              QVariantMap{{QStringLiteral("id"), Api::text(t.tile.collection.id)},
                                          {QStringLiteral("name"), Api::text(t.tile.collection.name)},
                                          {QStringLiteral("devices"), inside}}}};
    }
    return QVariantMap{{QStringLiteral("tiles"), tiles}, {QStringLiteral("custom"), v.custom}};
}

bool Member::arrange(const QVariantMap &op, Failure *failure)
{
    Api::Arena arena;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_devices_arrange_tag);
    cbb_api_v1_DevicesArrange &d = r.op.devices_arrange;
    const QString kind = op.value(QStringLiteral("op")).toString();
    if (kind == QStringLiteral("move")) {
        d.which_op = cbb_api_v1_DevicesArrange_move_tag;
        d.op.move.has_item = true;
        tileOf(op.value(QStringLiteral("item")).toMap(), &d.op.move.item, arena);
        if (op.value(QStringLiteral("before")).isValid() && !op.value(QStringLiteral("before")).isNull()) {
            d.op.move.has_before = true;
            tileOf(op.value(QStringLiteral("before")).toMap(), &d.op.move.before, arena);
        }
    } else if (kind == QStringLiteral("into")) {
        d.which_op = cbb_api_v1_DevicesArrange_into_tag;
        d.op.into.device = arena.id(op.value(QStringLiteral("device")).toString());
        d.op.into.collection = arena.str(op.value(QStringLiteral("collection")).toString());
    } else if (kind == QStringLiteral("out")) {
        d.which_op = cbb_api_v1_DevicesArrange_out_tag;
        d.op.out.device = arena.id(op.value(QStringLiteral("device")).toString());
    } else if (kind == QStringLiteral("new")) {
        d.which_op = cbb_api_v1_DevicesArrange_new_tag;
        d.op.new_.name = arena.str(op.value(QStringLiteral("name")).toString());
        const QStringList ids = op.value(QStringLiteral("devices")).toStringList();
        d.op.new_.devices_count = pb_size_t(ids.size());
        d.op.new_.devices = static_cast<pb_bytes_array_t **>(arena.array(size_t(ids.size()), sizeof(pb_bytes_array_t *)));
        for (int i = 0; i < ids.size(); ++i)
            d.op.new_.devices[i] = arena.id(ids.at(i));
    } else if (kind == QStringLiteral("rename")) {
        d.which_op = cbb_api_v1_DevicesArrange_rename_tag;
        d.op.rename.collection = arena.str(op.value(QStringLiteral("collection")).toString());
        d.op.rename.name = arena.str(op.value(QStringLiteral("name")).toString());
    } else if (kind == QStringLiteral("ungroup")) {
        d.which_op = cbb_api_v1_DevicesArrange_ungroup_tag;
        d.op.ungroup.collection = arena.str(op.value(QStringLiteral("collection")).toString());
    } else if (kind == QStringLiteral("reset")) {
        d.which_op = cbb_api_v1_DevicesArrange_reset_tag;
    } else {
        *failure = {QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("arrange: no operation %1").arg(kind)};
        return false;
    }
    Api::Response a(cbb_api_v1_Response_fields);
    return ask(r, a, failure);
}

void Member::setLast(const QString &text, bool secret)
{
    if (secret) {
        m_last = tr("A secret");
    } else {
        QString t = text.simplified();
        if (t.size() > 60)
            t = t.left(59) + QChar(0x2026);
        m_last = t;
    }
    emit changed();
}
