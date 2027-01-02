// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app API's engine inside the app (docs/api.md, "The engine inside the
// app"): encoded Requests in, encoded Responses out, through ffi's
// cbb_engine_open, cbb_engine_call and cbb_engine_close. The app has the
// messages as maps (messages.h). A call blocks while the engine waits for the
// network or a person, so the slow ones run off the GUI thread.
#pragma once

#include "errors.h"

#include <QByteArray>
#include <QObject>
#include <QSharedPointer>
#include <QString>
#include <QStringList>
#include <QVariantMap>

#include <atomic>
#include <functional>

struct cbb_engine;
class Engine;

// An engine shared with the threads that call it: the last one to let it
// go deletes it on its own thread.
typedef QSharedPointer<Engine> EngineRef;

class Engine : public QObject
{
    Q_OBJECT

public:
    struct Config
    {
        QString dir, name, os, osVersion, version;
        // The key that wraps the folder's local key (EngineConfig.folder_key),
        // 32 bytes, or none.
        QByteArray folderKey;
        // The keys are in files, not in the TEE (EngineConfig.keys_in_file).
        bool keysInFile = false;
        // What the app does itself (EngineConfig.host), as "recovery.card".
        QStringList host;
        // A scenario of the fake engine (EngineConfig.fake), which runs
        // instead, for the tests; it steps itself every fakeStepMs, or on
        // process_next when 0.
        QString fakeScenario;
        quint32 fakeStepMs = 0;
    };

    // Starts the engine on cfg's folder; null with failure set when it
    // refuses. Without a group it runs none, and answers what needs none.
    static Engine *open(const Config &cfg, Failure *failure, QObject *parent = nullptr);
    static EngineRef share(Engine *engine);
    ~Engine() override;

    // The process's one engine of no group, opened the first time on the
    // folder engine-tools in the app's data: the bug reports and the keys in
    // files go through it (docs/api.md, "The engine without a key"). The
    // system its bug reports name (os, osVersion) is the one setTools gave
    // before it opened. Null with failure set when it does not start; the
    // next call tries again. Any thread.
    static Engine *tools(Failure *failure);
    static void setTools(const QString &os, const QString &osVersion);

    // Sends a request, a map with its operation, {"clipSend": {…}}, and gives
    // the Response as the engine answered it, an error too. Any thread.
    QVariantMap send(const QVariantMap &request);
    // The same for what; an answer that is an error is in failure.
    QVariantMap call(const QVariantMap &request, const QString &what, Failure *failure);

    // The same as send off the GUI thread: done gets the answer on context's
    // thread, and does not run once context is gone.
    static void launch(const EngineRef &engine, const QVariantMap &request, QObject *context,
                       const std::function<void(const QVariantMap &)> &done);

signals:
    // Each event of the engine, on the GUI thread.
    void arrived(const QVariantMap &event);

private:
    explicit Engine(QObject *parent);
    QVariantMap answer(const QByteArray &request);
    static int32_t owner(void *ctx, int32_t open, const uint8_t *bytes, size_t len, uint8_t *out, size_t *outLen);
    static void onEvent(void *ctx, const uint8_t *bytes, size_t len);
    static void onLog(void *ctx, const uint8_t *bytes, size_t len);
    static int32_t transmit(void *ctx, const uint8_t *apdu, size_t len, uint8_t *out, size_t cap, size_t *outLen);

    cbb_engine *m_engine = nullptr;
    std::atomic<quint64> m_ids{0};
    // The host's context the engine calls back with: it outlives the engine,
    // which may call a moment after cbb_engine_close.
    struct Host;
    Host *m_host = nullptr;
};
