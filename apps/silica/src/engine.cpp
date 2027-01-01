// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "engine.h"

#include "platform/keystore.h"

#include <cbb_core.h>
#include <pb_decode.h>
#include <pb_encode.h>

#include <QCoreApplication>
#include <QDir>
#include <QMetaObject>
#include <QMutex>
#include <QMutexLocker>
#include <QStandardPaths>

#include <cstdlib>
#include <cstring>

namespace Api {

Arena::~Arena()
{
    for (void *p : m_blocks)
        std::free(p);
}

void *Arena::array(size_t count, size_t size)
{
    void *p = std::calloc(count ? count : 1, size);
    m_blocks.append(p);
    return p;
}

char *Arena::str(const QString &s)
{
    const QByteArray u = s.toUtf8();
    char *p = static_cast<char *>(array(size_t(u.size()) + 1, 1));
    std::memcpy(p, u.constData(), size_t(u.size()));
    return p;
}

pb_bytes_array_t *Arena::bytes(const QByteArray &b)
{
    if (b.isEmpty())
        return nullptr;
    auto *p = static_cast<pb_bytes_array_t *>(array(PB_BYTES_ARRAY_T_ALLOCSIZE(size_t(b.size())), 1));
    p->size = pb_size_t(b.size());
    std::memcpy(p->bytes, b.constData(), size_t(b.size()));
    return p;
}

pb_bytes_array_t *Arena::id(const QString &hex)
{
    return bytes(QByteArray::fromHex(hex.toLatin1()));
}

QByteArray encode(const pb_msgdesc_t *fields, const void *message)
{
    size_t size = 0;
    if (!pb_get_encoded_size(&size, fields, message))
        return QByteArray();
    QByteArray out(int(size), Qt::Uninitialized);
    pb_ostream_t s = pb_ostream_from_buffer(reinterpret_cast<pb_byte_t *>(out.data()), size);
    if (!pb_encode(&s, fields, message))
        return QByteArray();
    return out;
}

bool decode(const QByteArray &bytes, const pb_msgdesc_t *fields, void *message)
{
    pb_istream_t s = pb_istream_from_buffer(reinterpret_cast<const pb_byte_t *>(bytes.constData()), size_t(bytes.size()));
    return pb_decode(&s, fields, message);
}

QString text(const char *s)
{
    return s ? QString::fromUtf8(s) : QString();
}

QByteArray bytes(const pb_bytes_array_t *b)
{
    return b ? QByteArray(reinterpret_cast<const char *>(b->bytes), int(b->size)) : QByteArray();
}

QString hex(const pb_bytes_array_t *b)
{
    return QString::fromLatin1(bytes(b).toHex());
}

// What a device that joins says went wrong (docs/reference/errors.md).
static const struct {
    const char *code;
    const char *text;
} joiningTexts[] = {
    {"join/not_code", QT_TRANSLATE_NOOP("Errors", "This is not a code of CBB.")},
    {"join/newer", QT_TRANSLATE_NOOP("Errors", "This code is of a newer version of CBB. Update CBB on this device.")},
    {"join/digits", QT_TRANSLATE_NOOP("Errors", "These are not the digits of a new device. Type all that it shows.")},
    {"join/own_code", QT_TRANSLATE_NOOP("Errors", "This is the code of a new device. Scan it with a device that is in the group.")},
    {"join/group_code", QT_TRANSLATE_NOOP("Errors", "This is the code of a group. Scan it with the new device.")},
    {"join/digits_wrong", QT_TRANSLATE_NOOP("Errors", "Other digits were typed on the main device. Show new digits here.")},
    {"join/digits_late", QT_TRANSLATE_NOOP("Errors", "These digits are over. Show new digits here.")},
    {"join/digits_tried", QT_TRANSLATE_NOOP("Errors", "Wrong digits were typed too often. Show new digits here.")},
    {"join/wrong_digits", QT_TRANSLATE_NOOP("Errors", "These are not the digits of the new device. Show new digits on it, and type them here.")},
    {"join/refused", QT_TRANSLATE_NOOP("Errors", "The person at the main device did not let this device in.")},
    {"join/lost", QT_TRANSLATE_NOOP("Errors", "The main device is out of reach. Add this device once more.")},
    {"join/no_answer", QT_TRANSLATE_NOOP("Errors", "The main device did not answer. Show a new code on it, then try again.")},
    {"join/late", QT_TRANSLATE_NOOP("Errors", "No device joined in time. Add the device again.")},
    {"join/tried", QT_TRANSLATE_NOOP("Errors", "The code was wrong too often. Add the device again.")},
    {"join/not_saved", QT_TRANSLATE_NOOP("Errors", "This device could not save the request of the new one. Check its disk, then add the device again.")},
    {"join/unfinished", QT_TRANSLATE_NOOP("Errors", "The device is in the group, but it did not get all it needs. Remove it, and add it again.")},
    {"join/no_network", QT_TRANSLATE_NOOP("Errors", "This device is on no local network where others reach it. Connect it to the network of the other device.")},
    {"join/not_invite", QT_TRANSLATE_NOOP("Errors", "This is not a CBB invitation.")},
    {"join/invite_over", QT_TRANSLATE_NOOP("Errors", "This invitation is no longer valid. Ask for a new one.")},
    {"join/invite_late", QT_TRANSLATE_NOOP("Errors", "The time of this invitation is over. Ask for a new one.")},
    {"join/invite_used", QT_TRANSLATE_NOOP("Errors", "Another device used this invitation first. Tell the person who invited you, and ask for a new one.")},
    {"join/invite_refused", QT_TRANSLATE_NOOP("Errors", "The device was not let in, and the invitation is no longer valid. Make a new one.")},
    {"join/invite_ended", QT_TRANSLATE_NOOP("Errors", "The invitation is no longer valid: this device uses another server now, or none. Make a new one.")},
    {"away/off", QT_TRANSLATE_NOOP("Errors", "Sync over the internet is off on this device. Turn it on to invite from another network.")},
    {"away/not_yet", QT_TRANSLATE_NOOP("Errors", "This device has not reached the group's server yet. Try again in a moment.")},
    {"server/another", QT_TRANSLATE_NOOP("Errors", "Another server answered in place of the group's. Try again from another network.")},
    {"server/old_http", QT_TRANSLATE_NOOP("Errors", "The server does not support HTTP/2. If it is your own, turn on HTTP/2 in the web server in front of it.")},
    {"server/full", QT_TRANSLATE_NOOP("Errors", "The group's server has no room now. Try again later.")},
    {"share/full", QT_TRANSLATE_NOOP("Errors", "The group's server has no room now. Try again later.")},
    {"mailbox/full", QT_TRANSLATE_NOOP("Errors", "The group's server has no room now. Try again later.")},
    {"mailbox/busy", QT_TRANSLATE_NOOP("Errors", "The group's server has no room now. Try again later.")},
};

// The app's text for an engine's error, by its code and kind; the core
// tells some failures in words only.
static QString ownText(const QString &code, int kind, const QString &words)
{
    if (words.trimmed().isEmpty())
        return QCoreApplication::translate("Errors", "This build of CBB is broken.");
    if (code == QLatin1String("commands/not_done"))
        return QCoreApplication::translate("Errors", "The device is not connected. Try again when it shows as connected.");
    for (const auto &j : joiningTexts) {
        if (code == QLatin1String(j.code))
            return QCoreApplication::translate("Errors", j.text);
    }
    // The rest of the server's codes: it did not answer, or not as a server.
    if (code.startsWith(QLatin1String("server/")))
        return QCoreApplication::translate("Errors", "The group's server did not answer. Check that this device is online, then try again.");
    if (code == QLatin1String("rights/not_root"))
        return QCoreApplication::translate("Errors", "Only the group's main device can do this.");
    if (code == QLatin1String("rights/admins"))
        return QCoreApplication::translate("Errors", "The group has 16 admins, and it can have no more.");
    if (code.startsWith(QLatin1String("rights/")))
        return QCoreApplication::translate("Errors", "Only the main device or an admin can do this.");
    if (code == QLatin1String("group/refused"))
        return QCoreApplication::translate("Errors", "The group does not allow this now.");
    // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
    if (code == QLatin1String("bus/not_built") || code == QLatin1String("engine/not_written"))
        return QCoreApplication::translate("Errors", "CBB cannot do this yet.");
    if (code == QLatin1String("clip/too_long"))
        return QCoreApplication::translate("Errors", "This text is too long.");
    if (code == QLatin1String("clip/over_limit"))
        return QCoreApplication::translate("Errors", "Not sent: this text is too large for the free server. More goes through a server of your own.");
    if (code == QLatin1String("clip/no_files"))
        return QCoreApplication::translate("Errors", "Not sent: images and files do not go through the free server. They go inside one network or through a server of your own.");
    if (code == QLatin1String("records/newer"))
        return QCoreApplication::translate("Errors", "A newer version of CBB saved this group. Update CBB on this device.");
    if (code == QLatin1String("records/older"))
        return QCoreApplication::translate("Errors", "An earlier version of CBB made this group.");
    if (code == QLatin1String("group/settings_full"))
        return QCoreApplication::translate("Errors", "The group has no room for another device.");
    if (code == QLatin1String("records/key_lost"))
        return QCoreApplication::translate("Errors", "This device's security chip does not have the key to its group.");
    if (code == QLatin1String("records/damaged") || code == QLatin1String("bus/broken_record"))
        return QCoreApplication::translate("Errors", "The saved group of this device is damaged. Leave the group here, then join again.");
    if (code == QLatin1String("records/full"))
        return QCoreApplication::translate("Errors", "This device's storage is full. Free up some space, then try again. If that does not help, restart this device.");
    if (code == QLatin1String("records/key"))
        return QCoreApplication::translate("Errors", "This device's security chip did not answer. Try again.");
    if (code == QLatin1String("owner/declined"))
        return QCoreApplication::translate("Errors", "You did not confirm it, so nothing changed.");
    if (code == QLatin1String("group/keys"))
        return QCoreApplication::translate("Errors", "This device keeps its keys in a file, so it cannot make a group.");
    if (code == QLatin1String("process/unknown") || code == QLatin1String("process/closed"))
        return QCoreApplication::translate("Errors", "This was not finished. Start it again.");
    if (code == QLatin1String("group/already"))
        return QCoreApplication::translate("Errors", "This device is already in a group.");
    if (code == QLatin1String("group/closed"))
        return QCoreApplication::translate("Errors", "The group is closed.");
    if (code == QLatin1String("group/unfinished"))
        return QCoreApplication::translate("Errors", "The change is not saved yet. CBB will finish it by itself.");
    if (code == QLatin1String("group/none"))
        return QCoreApplication::translate("Errors", "This device is in no group.");
    if (code == QLatin1String("away/consent"))
        return QCoreApplication::translate("Errors", "Allow sync over the internet first.");
    if (kind == cbb_api_v1_Error_Kind_UNAVAILABLE)
        return QCoreApplication::translate("Errors", "This device cannot do this yet.");
    if (kind == cbb_api_v1_Error_Kind_BUG)
        return QCoreApplication::translate("Errors", "This build of CBB is broken.");
    return QCoreApplication::translate("Errors", "Something went wrong. Try again.");
}

Failure failure(const cbb_api_v1_Error &e)
{
    static const char *const kinds[] = {"unspecified", "refused", "failed", "unavailable", "bug"};
    const int k = int(e.kind);
    QString details = QStringLiteral("engine: %1 (%2)").arg(text(e.code), QString::fromLatin1(k >= 0 && k <= 4 ? kinds[k] : "unknown"));
    const QString more = text(e.details);
    if (!more.isEmpty())
        details += QLatin1Char('\n') + more;
    // The app's own words by the error's code, as the iPhone's and
    // Android's (docs/api.md, "Errors and logs"): the engine's English goes
    // to the details.
    const QString english = text(e.message);
    if (!english.isEmpty())
        details += QLatin1Char('\n') + english;
    return Failure{ownText(text(e.code), k, english + QLatin1Char(' ') + more), details, text(e.code), more};
}

QString keyPlace(cbb_api_v1_KeyLevel key)
{
    switch (key) {
    case cbb_api_v1_KeyLevel_KEY_FILES: return QStringLiteral("file");
    case cbb_api_v1_KeyLevel_KEY_HARDWARE: return QStringLiteral("hardware");
    case cbb_api_v1_KeyLevel_KEY_PROVEN: return QStringLiteral("proven");
    default: return QString();
    }
}

QString saidKind(cbb_api_v1_DeviceKind kind)
{
    switch (kind) {
    case cbb_api_v1_DeviceKind_COMPUTER: return QStringLiteral("computer");
    case cbb_api_v1_DeviceKind_PHONE: return QStringLiteral("phone");
    case cbb_api_v1_DeviceKind_WATCH: return QStringLiteral("watch");
    case cbb_api_v1_DeviceKind_SMALL: return QStringLiteral("board");
    default: return QString();
    }
}

QVariantMap device(const cbb_api_v1_Device &d)
{
    QString role = QStringLiteral("member");
    switch (d.kind) {
    case cbb_api_v1_DeviceKind_PHONE: role = QStringLiteral("phone"); break;
    case cbb_api_v1_DeviceKind_WATCH: role = QStringLiteral("watch"); break;
    case cbb_api_v1_DeviceKind_SMALL: role = QStringLiteral("leaf"); break;
    default: break;
    }
    const QString store = d.rootless ? QStringLiteral("rootless") : keyPlace(d.key);
    const QString display = text(d.display_name);
    // What this phone may do to it now, as the engine says (Device.actions).
    QStringList may;
    for (pb_size_t i = 0; i < d.actions_count; ++i)
        may << QString::fromUtf8(d.actions[i]);
    return QVariantMap{
        {QStringLiteral("id"), hex(d.id)},
        {QStringLiteral("name"), display.isEmpty() ? text(d.name) : display},
        {QStringLiteral("role"), role},
        {QStringLiteral("os"), text(d.os)},
        {QStringLiteral("os_version"), text(d.os_version)},
        {QStringLiteral("version"), text(d.version)},
        {QStringLiteral("online"), d.online},
        {QStringLiteral("root"), d.root},
        {QStringLiteral("admin"), d.admin},
        {QStringLiteral("self"), d.self},
        {QStringLiteral("listed"), !d.unlisted},
        {QStringLiteral("muted"), d.has_standing && d.standing.muted},
        {QStringLiteral("mode"), d.has_standing && d.standing.sync_off ? QStringLiteral("own") : QStringLiteral("shared")},
        {QStringLiteral("store"), store},
        {QStringLiteral("may"), may},
    };
}

static QString refName(const cbb_api_v1_DeviceRef &r)
{
    const QString name = text(r.name);
    return name.isEmpty() ? hex(r.id) : name;
}

QVariantMap why(const cbb_api_v1_Why &w)
{
    static const char *const levels[] = {"", "stop", "warn", "info"};
    const int l = int(w.level);
    QStringList devices;
    for (pb_size_t i = 0; i < w.devices_count; ++i)
        devices << refName(w.devices[i]);
    QVariantMap m{
        {QStringLiteral("code"), text(w.code)},
        {QStringLiteral("level"), QString::fromLatin1(l >= 0 && l <= 3 ? levels[l] : "")},
        {QStringLiteral("value"), text(w.value)},
        {QStringLiteral("detail"), text(w.detail)},
        {QStringLiteral("devices"), devices},
    };
    if (w.until_ms)
        m.insert(QStringLiteral("until_ms"), double(w.until_ms));
    if (w.has_device)
        m.insert(QStringLiteral("device"), refName(w.device));
    return m;
}

QVariantMap notice(const cbb_api_v1_Notice &n)
{
    QVariantMap args;
    for (pb_size_t i = 0; i < n.args_count; ++i)
        args.insert(text(n.args[i].key), text(n.args[i].value));
    return QVariantMap{
        {QStringLiteral("id"), text(n.id)},
        {QStringLiteral("kind"), text(n.kind)},
        {QStringLiteral("args"), args},
        {QStringLiteral("dismissable"), n.dismissable},
    };
}

} // namespace Api

// What the engine's callbacks reach: the engine to tell, cleared when it
// goes. It stays for the process, since
// the engine may call a moment after cbb_engine_close.
struct Engine::Host
{
    std::atomic<Engine *> engine{nullptr};
};

Engine::Engine(QObject *parent) : QObject(parent) {}

Engine *Engine::open(const Config &cfg, Failure *failure, QObject *parent)
{
    Api::Arena a;
    cbb_api_v1_EngineConfig c = cbb_api_v1_EngineConfig_init_zero;
    c.dir = a.str(cfg.dir);
    c.name = a.str(cfg.name);
    c.os = a.str(cfg.os);
    c.os_version = a.str(cfg.osVersion);
    c.version = a.str(cfg.version);
    c.errors = Errors::showDetails() ? cbb_api_v1_ErrorMode_DEBUG : cbb_api_v1_ErrorMode_RELEASE;
    c.folder_key = a.bytes(cfg.folderKey);
    c.keys_in_file = cfg.keysInFile;
    c.host_count = pb_size_t(cfg.host.size());
    c.host = static_cast<char **>(a.array(size_t(cfg.host.size()), sizeof(char *)));
    for (int i = 0; i < cfg.host.size(); ++i)
        c.host[i] = a.str(cfg.host.at(i));
    if (!cfg.fakeScenario.isEmpty()) {
        c.has_fake = true;
        c.fake.scenario = a.str(cfg.fakeScenario);
        c.fake.step_ms = cfg.fakeStepMs;
    }
    const QByteArray bytes = Api::encode(cbb_api_v1_EngineConfig_fields, &c);

    auto *e = new Engine(parent);
    e->m_host = new Host;
    e->m_host->engine.store(e);
    cbb_host host;
    std::memset(&host, 0, sizeof host);
    host.ctx = e->m_host;
    // Keys in a file own no group.
    if (!cfg.keysInFile)
        host.owner = &Engine::owner;
    host.event = &Engine::onEvent;
    host.log = &Engine::onLog;
    host.transmit = &Engine::transmit;
    uint8_t *answer = nullptr;
    size_t len = 0;
    e->m_engine = cbb_engine_open(reinterpret_cast<const uint8_t *>(bytes.constData()), size_t(bytes.size()), &host, &answer, &len);
    Api::Response r(cbb_api_v1_Response_fields);
    const bool read = answer && Api::decode(QByteArray(reinterpret_cast<const char *>(answer), int(len)), cbb_api_v1_Response_fields, &r.m);
    if (answer)
        cbb_free(answer, len);
    if (!e->m_engine || !read || r->which_result == cbb_api_v1_Response_error_tag) {
        *failure = read && r->which_result == cbb_api_v1_Response_error_tag
            ? Api::failure(r->result.error)
            : Failure{QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("engine: it did not start")};
        // The host stays: the engine may still call it.
        e->m_host->engine.store(nullptr);
        e->m_host = nullptr;
        delete e;
        return nullptr;
    }
    return e;
}

namespace {

QMutex toolsLock;
Engine *toolsEngine = nullptr;
QString toolsOs = QStringLiteral("aurora");
QString toolsOsVersion;

} // namespace

void Engine::setTools(const QString &os, const QString &osVersion)
{
    QMutexLocker l(&toolsLock);
    if (!os.isEmpty())
        toolsOs = os;
    toolsOsVersion = osVersion;
}

Engine *Engine::tools(Failure *failure)
{
    QMutexLocker l(&toolsLock);
    if (toolsEngine)
        return toolsEngine;
    const QString dir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation) + QStringLiteral("/engine-tools");
    QDir().mkpath(dir);
    Config cfg;
    cfg.dir = dir;
    cfg.name = QStringLiteral("tools");
    cfg.os = toolsOs;
    cfg.osVersion = toolsOsVersion;
    cfg.version = QCoreApplication::applicationVersion();
    toolsEngine = open(cfg, failure);
    return toolsEngine;
}

Engine::~Engine()
{
    if (m_host)
        m_host->engine.store(nullptr);
    if (m_engine)
        cbb_engine_close(m_engine);
}

bool Engine::call(cbb_api_v1_Request &request, Api::Response &response, Failure *failure)
{
    return send(encode(request), response, failure);
}

QByteArray Engine::encode(cbb_api_v1_Request &request)
{
    request.api = 1;
    request.id = ++m_ids;
    return Api::encode(cbb_api_v1_Request_fields, &request);
}

bool Engine::send(const QByteArray &bytes, Api::Response &response, Failure *failure)
{
    if (bytes.isEmpty()) {
        *failure = {QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("engine: a request that does not encode")};
        return false;
    }
    size_t len = 0;
    uint8_t *answer = cbb_engine_call(m_engine, reinterpret_cast<const uint8_t *>(bytes.constData()), size_t(bytes.size()), &len);
    if (!answer) {
        *failure = {QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("engine: no answer")};
        return false;
    }
    const bool read = Api::decode(QByteArray(reinterpret_cast<const char *>(answer), int(len)), cbb_api_v1_Response_fields, &response.m);
    cbb_free(answer, len);
    if (!read) {
        *failure = {QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("engine: an answer that does not read")};
        return false;
    }
    if (response->which_result == cbb_api_v1_Response_error_tag) {
        *failure = Api::failure(response->result.error);
        return false;
    }
    return true;
}

int32_t Engine::owner(void *ctx, int32_t open, const uint8_t *bytes, size_t len, uint8_t *out, size_t *outLen)
{
    auto *h = static_cast<Host *>(ctx);
    Failure failure;
    bool pinNeeded = false;
    QByteArray in(reinterpret_cast<const char *>(bytes), int(len)), done;
    const KeyStore::Owner did = KeyStore::owner(open != 0, in, &done, &failure, &pinNeeded);
    if (pinNeeded) {
        if (Engine *e = h->engine.load())
            e->m_pinNeeded.store(true);
    }
    int32_t code = did == KeyStore::Owner::Lost ? 2 : 3;
    if (did == KeyStore::Owner::Done && done.size() <= 512) {
        std::memcpy(out, done.constData(), size_t(done.size()));
        *outLen = size_t(done.size());
        code = 0;
    } else {
        Errors::log(QStringLiteral("key: the owner's key: %1 %2").arg(failure.message, failure.details));
    }
    in.fill('\0');
    done.fill('\0');
    return code;
}

void Engine::onEvent(void *ctx, const uint8_t *bytes, size_t len)
{
    auto *h = static_cast<Host *>(ctx);
    Engine *e = h->engine.load();
    if (!e || !bytes)
        return;
    const QByteArray b(reinterpret_cast<const char *>(bytes), int(len));
    QMetaObject::invokeMethod(e, "arrived", Qt::QueuedConnection, Q_ARG(QByteArray, b));
}

void Engine::onLog(void *, const uint8_t *bytes, size_t len)
{
    if (!bytes)
        return;
    Errors::log(QStringLiteral("engine: ") + QString::fromUtf8(reinterpret_cast<const char *>(bytes), int(len)));
}

int32_t Engine::transmit(void *, const uint8_t *, size_t, uint8_t *, size_t, size_t *)
{
    // The YubiKey is the system's pcscd's (host.card with transport pcsc):
    // the engine never asks the app to carry an APDU.
    return 1;
}

static void deleteLater(Engine *e)
{
    e->deleteLater();
}

EngineRef share(Engine *engine)
{
    return EngineRef(engine, &deleteLater);
}

EngineThread::EngineThread(const EngineRef &engine, cbb_api_v1_Request &request, Key key)
    : response(cbb_api_v1_Response_fields), m_engine(engine), m_key(key)
{
    if (m_engine)
        m_request = m_engine->encode(request);
}

void EngineThread::launch(const EngineRef &engine, cbb_api_v1_Request &request, QObject *context,
                         std::function<void(EngineThread &)> done, Key key)
{
    auto *t = new EngineThread(engine, request, key);
    QObject::connect(t, &QThread::finished, context, [t, done]() {
        if (done)
            done(*t);
        t->deleteLater();
    });
    // Gone with its context, the thread still ends and goes.
    QObject::connect(t, &QThread::finished, t, &QObject::deleteLater, Qt::QueuedConnection);
    t->start();
}

void EngineThread::run()
{
    if (!m_engine) {
        failure = {QCoreApplication::translate("Errors", "The phone is not connected to its group yet. Try again in a moment."),
                   QStringLiteral("engine: not running")};
        return;
    }
    if (m_key != Key::None)
        m_engine->resetPinNeeded();
    m_engine->send(m_request, response, &failure);
    if (m_key != Key::None)
        pinNeeded = !failure.isNull() && m_engine->pinNeeded();
}

Process::Process(QObject *parent) : QObject(parent) {}

Process::~Process()
{
    close();
}

void Process::open(const EngineRef &engine, cbb_api_v1_Request &request, EngineThread::Key key)
{
    close();
    begin(engine, request, key, QString());
}

void Process::replace(const EngineRef &engine, cbb_api_v1_Request &request)
{
    const QString before = forget();
    Api::Arena a;
    if (!before.isEmpty())
        request.op.process_open.replaces = a.str(before);
    begin(engine, request, EngineThread::Key::None, before);
}

void Process::begin(const EngineRef &engine, cbb_api_v1_Request &request, EngineThread::Key key, const QString &before)
{
    m_engine = engine;
    if (!m_engine) {
        emit refused({QCoreApplication::translate("Errors", "The phone is not connected to its group yet. Try again in a moment."),
                      QStringLiteral("process: no engine")},
                     false);
        return;
    }
    m_events = connect(m_engine.data(), &Engine::arrived, this, &Process::onEvent);
    m_opening = true;
    const int generation = ++m_generation;
    const EngineRef opener = m_engine;
    EngineThread::launch(m_engine, request, this, [this, generation, opener, before](EngineThread &t) {
        // The one before runs on, and nobody follows it.
        if (!t.failure.isNull())
            end(opener, before);
        if (generation != m_generation) {
            // Closed while it opened: the engine's process goes too.
            if (t.failure.isNull() && t.response->which_result == cbb_api_v1_Response_process_open_tag)
                end(opener, Api::text(t.response->result.process_open.process));
            return;
        }
        m_opening = false;
        if (!t.failure.isNull() || t.response->which_result != cbb_api_v1_Response_process_open_tag) {
            emit refused(t.failure.isNull() ? Failure{QCoreApplication::translate("Errors", "This build of CBB is broken."),
                                                      QStringLiteral("process: open answered no process")}
                                            : t.failure,
                         t.pinNeeded);
            return;
        }
        const cbb_api_v1_ProcessOpenResult &o = t.response->result.process_open;
        m_id = Api::text(o.process);
        m_version = 0;
        take(o.state);
        if (generation != m_generation || m_id.isEmpty())
            return;
        // A state that came before the answer was dropped: ask once.
        Api::Arena a;
        cbb_api_v1_Request next = Api::request(cbb_api_v1_Request_process_next_tag);
        next.op.process_next.process = a.str(m_id);
        next.op.process_next.version = m_version;
        Api::Response r(cbb_api_v1_Response_fields);
        Failure f;
        if (m_engine->call(next, r, &f) && r->which_result == cbb_api_v1_Response_process_state_tag)
            take(r->result.process_state);
    }, key);
}

void Process::answer(cbb_api_v1_Request &request, EngineThread::Key key)
{
    if (m_id.isEmpty() || !m_engine)
        return;
    Api::Arena a;
    request.op.process_answer.process = a.str(m_id);
    request.op.process_answer.version = m_version;
    const int generation = m_generation;
    EngineThread::launch(m_engine, request, this, [this, generation](EngineThread &t) {
        if (generation == m_generation && !t.failure.isNull())
            emit refused(t.failure, t.pinNeeded);
    }, key);
}

void Process::close()
{
    end(m_engine, forget());
}

void Process::close(cbb_api_v1_Request &request)
{
    const quint64 version = m_version;
    const QString id = forget();
    if (id.isEmpty() || !m_engine)
        return;
    Api::Arena a;
    request.op.process_answer.process = a.str(id);
    request.op.process_answer.version = version;
    const EngineRef engine = m_engine;
    EngineThread::launch(engine, request, engine.data(), [engine, id](EngineThread &) { end(engine, id); });
}

QString Process::forget()
{
    ++m_generation;
    m_opening = false;
    if (m_events)
        disconnect(m_events);
    const QString id = m_id;
    m_id.clear();
    m_version = 0;
    return id;
}

void Process::end(const EngineRef &engine, const QString &id)
{
    if (id.isEmpty() || !engine)
        return;
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_close_tag);
    r.op.process_close.process = a.str(id);
    EngineThread::launch(engine, r, engine.data(), nullptr);
}

void Process::onEvent(const QByteArray &bytes)
{
    if (m_id.isEmpty())
        return;
    Api::Event e(cbb_api_v1_Event_fields);
    if (Api::decode(bytes, cbb_api_v1_Event_fields, &e.m) && e->which_event == cbb_api_v1_Event_process_tag
        && Api::text(e->event.process.process) == m_id)
        take(e->event.process);
}

void Process::take(const cbb_api_v1_ProcessState &st)
{
    if (st.version <= m_version)
        return;
    m_version = st.version;
    const bool ended = st.which_state == cbb_api_v1_ProcessState_done_tag || st.which_state == cbb_api_v1_ProcessState_closed_tag
        || (st.which_state == cbb_api_v1_ProcessState_failed_tag && !st.state.failed.retry);
    const int generation = m_generation;
    emit state(st);
    if (ended && generation == m_generation)
        close();
}
