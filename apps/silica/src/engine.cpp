// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "engine.h"

#include "messages.h"
#include "platform/keystore.h"
#include "text.h"
#include "words.h"

#include <cbb_core.h>

#include <QCoreApplication>
#include <QDir>
#include <QMutex>
#include <QMutexLocker>
#include <QStandardPaths>
#include <QThread>

#include <cstring>

namespace {

const QString errorKey = QStringLiteral("error");

// An answer that the app gives itself when the engine gave none.
QVariantMap broken(const QString &details)
{
    return QVariantMap{{errorKey, QVariantMap{{QStringLiteral("code"), QStringLiteral("host/broken")},
                                              {QStringLiteral("kind"), QStringLiteral("BUG")},
                                              {QStringLiteral("message"), QStringLiteral("This build of CBB is broken.")},
                                              {QStringLiteral("details"), details}}}};
}

QVariantMap answered(uint8_t *bytes, size_t len)
{
    if (!bytes)
        return broken(QStringLiteral("engine: no answer"));
    QByteArray read(reinterpret_cast<const char *>(bytes), int(len));
    cbb_free(bytes, len);
    QString problem;
    const QVariantMap m = Api::readBytes<cbb_api_v1_Response>(cbb_api_v1_Response_fields, read, &problem);
    Api::wipe(read);
    return problem.isEmpty() ? m : broken(QStringLiteral("engine: an answer: ") + problem);
}

class CallThread : public QThread
{
public:
    CallThread(const EngineRef &engine, const QVariantMap &request) : m_engine(engine), m_request(request) {}
    QVariantMap answer;

protected:
    void run() override
    {
        answer = m_engine->send(m_request);
        m_request.clear();
    }

private:
    EngineRef m_engine;
    QVariantMap m_request;
};

QMutex toolsLock;
Engine *toolsEngine = nullptr;
QString toolsOs = QStringLiteral("aurora");
QString toolsOsVersion;

} // namespace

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
    QVariantMap c{
        {QStringLiteral("dir"), cfg.dir},
        {QStringLiteral("name"), cfg.name},
        {QStringLiteral("os"), cfg.os},
        {QStringLiteral("osVersion"), cfg.osVersion},
        {QStringLiteral("version"), cfg.version},
        {QStringLiteral("errors"), Errors::showDetails() ? QStringLiteral("DEBUG") : QStringLiteral("RELEASE")},
        {QStringLiteral("folderKey"), QString::fromLatin1(cfg.folderKey.toHex())},
        {QStringLiteral("keysInFile"), cfg.keysInFile},
        {QStringLiteral("host"), cfg.host},
    };
    if (!cfg.fakeScenario.isEmpty())
        c.insert(QStringLiteral("fake"), QVariantMap{{QStringLiteral("scenario"), cfg.fakeScenario}, {QStringLiteral("stepMs"), cfg.fakeStepMs}});
    QString problem;
    QByteArray bytes = Api::writeBytes<cbb_api_v1_EngineConfig>(cbb_api_v1_EngineConfig_fields, c, &problem);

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
    Api::wipe(bytes);
    const QVariantMap r = answered(answer, len);
    if (e->m_engine && !r.contains(errorKey))
        return e;
    *failure = Words::failure(r.value(errorKey, broken(QStringLiteral("no engine and no error")).value(errorKey)).toMap(), QStringLiteral("engine: open"));
    // The host stays: the engine may still call it.
    e->m_host->engine.store(nullptr);
    e->m_host = nullptr;
    delete e;
    return nullptr;
}

EngineRef Engine::share(Engine *engine)
{
    return EngineRef(engine, &QObject::deleteLater);
}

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

QVariantMap Engine::send(const QVariantMap &request)
{
    QVariantMap r = request;
    r.insert(QStringLiteral("api"), 1);
    r.insert(QStringLiteral("id"), ++m_ids);
    QString problem;
    QByteArray bytes = Api::writeBytes<cbb_api_v1_Request>(cbb_api_v1_Request_fields, r, &problem);
    if (!problem.isEmpty())
        return broken(QStringLiteral("engine: a request: ") + problem);
    size_t len = 0;
    uint8_t *answer = cbb_engine_call(m_engine, reinterpret_cast<const uint8_t *>(bytes.constData()), size_t(bytes.size()), &len);
    Api::wipe(bytes);
    return answered(answer, len);
}

QVariantMap Engine::call(const QVariantMap &request, const QString &what, Failure *failure)
{
    const QVariantMap r = send(request);
    if (r.contains(errorKey))
        *failure = Words::failure(r.value(errorKey).toMap(), what);
    return r;
}

void Engine::launch(const EngineRef &engine, const QVariantMap &request, QObject *context, const std::function<void(const QVariantMap &)> &done)
{
    auto *t = new CallThread(engine, request);
    QObject::connect(t, &QThread::finished, context, [t, done]() {
        if (done)
            done(t->answer);
    });
    // Gone with its context, the thread still ends and goes.
    QObject::connect(t, &QThread::finished, t, &QObject::deleteLater, Qt::QueuedConnection);
    t->start();
}

int32_t Engine::owner(void *, int32_t open, const uint8_t *bytes, size_t len, uint8_t *out, size_t *outLen)
{
    Failure failure;
    bool pinNeeded = false;
    QByteArray in(reinterpret_cast<const char *>(bytes), int(len)), done;
    const KeyStore::Owner did = KeyStore::owner(open != 0, in, &done, &failure, &pinNeeded);
    int32_t code = did == KeyStore::Owner::Lost ? 2 : 3;
    if (did == KeyStore::Owner::Done && done.size() <= 512) {
        std::memcpy(out, done.constData(), size_t(done.size()));
        *outLen = size_t(done.size());
        code = 0;
    } else {
        Errors::log(QStringLiteral("key: the owner's key: %1 %2%3")
                        .arg(failure.message, failure.details, pinNeeded ? QStringLiteral(" (no PIN)") : QString()));
    }
    Api::wipe(in);
    Api::wipe(done);
    return code;
}

void Engine::onEvent(void *ctx, const uint8_t *bytes, size_t len)
{
    auto *h = static_cast<Host *>(ctx);
    Engine *e = h->engine.load();
    if (!e || !bytes)
        return;
    QString problem;
    const QVariantMap event = Api::readBytes<cbb_api_v1_Event>(cbb_api_v1_Event_fields, QByteArray(reinterpret_cast<const char *>(bytes), int(len)), &problem);
    if (!problem.isEmpty())
        return Errors::log(QStringLiteral("engine: an event: ") + problem);
    QMetaObject::invokeMethod(e, "arrived", Qt::QueuedConnection, Q_ARG(QVariantMap, event));
}

void Engine::onLog(void *, const uint8_t *bytes, size_t len)
{
    if (!bytes)
        return;
    Errors::log(QStringLiteral("engine: ") + QString::fromUtf8(reinterpret_cast<const char *>(bytes), int(len)));
}

int32_t Engine::transmit(void *, const uint8_t *, size_t, uint8_t *, size_t, size_t *)
{
    // The YubiKey is the system's pcscd's (ProcessAnswer.Card with transport
    // pcsc): the engine never asks the app to carry an APDU.
    return 1;
}
