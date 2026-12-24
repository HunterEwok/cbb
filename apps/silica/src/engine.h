// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app API's engine inside the app (docs/api.md, "The engine inside the
// app"): encoded Requests in, encoded Responses out, through ffi's
// cbb_engine_open, cbb_engine_call and cbb_engine_close. The messages are
// the schema's (api/proto), as nanopb's C types (src/api, written by
// api/gen.sh). Every screen talks to the group through it; call blocks
// while the engine waits for the network or a person, so the slow steps
// run off the GUI thread.
#pragma once

#include "errors.h"

#include <pb.h>
#include <pb_decode.h>
#include <pb_encode.h>

// Two of the schema's fields are named as C++ keywords, DevicesArrange.new
// and HostAttestEvidence.public: C++ reads them as new_ and public_. The
// system headers come first, outside the names.
#define new new_
#define public public_
#include "cbb/api/v1/envelope.pb.h"
#undef new
#undef public

#include <QByteArray>
#include <QList>
#include <QMetaObject>
#include <QObject>
#include <QSharedPointer>
#include <QString>
#include <QStringList>
#include <QThread>
#include <QVariantList>
#include <QVariantMap>

#include <atomic>
#include <cstring>
#include <functional>

struct cbb_engine;

namespace Api {

// Strings and bytes for a request, kept until it is encoded: nanopb's
// pointer fields point into it. A request built with it is never released
// with pb_release.
class Arena
{
public:
    Arena() = default;
    ~Arena();
    Arena(const Arena &) = delete;
    Arena &operator=(const Arena &) = delete;

    char *str(const QString &s);
    pb_bytes_array_t *bytes(const QByteArray &b);
    // A device's ID in hex as bytes; null for an empty one.
    pb_bytes_array_t *id(const QString &hex);
    // An array of count values of size bytes each, zeroed.
    void *array(size_t count, size_t size);

private:
    QList<void *> m_blocks;
};

// A decoded message, released with pb_release when it goes.
template <typename T> class Owned
{
public:
    Owned(const pb_msgdesc_t *fields) : m_fields(fields), m(T()) {}
    ~Owned() { pb_release(m_fields, &m); }
    Owned(const Owned &) = delete;
    Owned &operator=(const Owned &) = delete;
    T *operator->() { return &m; }
    const T *operator->() const { return &m; }

private:
    const pb_msgdesc_t *m_fields;

public:
    T m;
};

typedef Owned<cbb_api_v1_Response> Response;
typedef Owned<cbb_api_v1_Event> Event;

// A request of the operation tag (cbb_api_v1_Request_*_tag), zeroed.
inline cbb_api_v1_Request request(pb_size_t tag)
{
    cbb_api_v1_Request r;
    std::memset(&r, 0, sizeof r);
    r.which_op = tag;
    return r;
}

QByteArray encode(const pb_msgdesc_t *fields, const void *message);
bool decode(const QByteArray &bytes, const pb_msgdesc_t *fields, void *message);

// A string or bytes field of a decoded message.
QString text(const char *s);
QByteArray bytes(const pb_bytes_array_t *b);
// A device's ID as the screens name it: hex.
QString hex(const pb_bytes_array_t *b);

// The engine's error as the app shows it (Errors::shown): its message, and
// the code, kind and details under it.
Failure failure(const cbb_api_v1_Error &e);

// The device as the screens read it (Member::devices): id, name, role,
// os, os_version, version, online, root, admin, frozen, hub, self, listed,
// muted, mode, store and offers_admin.
QVariantMap device(const cbb_api_v1_Device &d);
// A reason why the phone does not sync: code, level, until_ms, device,
// devices (their names), value and detail.
QVariantMap why(const cbb_api_v1_Why &w);
// A notice: id, kind, args and dismissable.
QVariantMap notice(const cbb_api_v1_Notice &n);

} // namespace Api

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
    ~Engine() override;

    // The process's one engine of no group, opened the first time on the
    // folder engine-tools in the app's data: the bug reports and the keys in
    // files go through it (docs/api.md, "The engine without a key"). The
    // system its bug reports name (os, osVersion) is the one setTools gave
    // before it opened. Null with failure set when it does not start; the
    // next call tries again. Any thread.
    static Engine *tools(Failure *failure);
    static void setTools(const QString &os, const QString &osVersion);

    // Sends request, its op set, and fills response; false with failure set
    // on an error answer. Any thread.
    bool call(cbb_api_v1_Request &request, Api::Response &response, Failure *failure);
    // The same in two steps, for a request encoded on one thread and sent
    // from another: encode sets its api and id (empty when it does not
    // encode), send sends it.
    QByteArray encode(cbb_api_v1_Request &request);
    bool send(const QByteArray &request, Api::Response &response, Failure *failure);

    // The admin key's point, empty for none (host.group.key). Any thread.
    // With offer, the engine offers point to the group's root as this
    // phone's admin key (D-141).
    bool setGroupKey(const QByteArray &point, Failure *failure, bool offer = false);
    QByteArray groupKey() const;

    // Whether a key waited for its PIN since the last reset: the step that
    // the key serves asks for the PIN and tries again.
    void resetPinNeeded() { m_pinNeeded.store(false); }
    bool pinNeeded() const { return m_pinNeeded.load(); }


signals:
    // Each event of the engine, on the GUI thread, encoded.
    void arrived(const QByteArray &bytes);

private:
    // The tests call the host's callbacks as the engine would.
    friend class SilicaTest;
    explicit Engine(QObject *parent);
    static int32_t owner(void *ctx, int32_t open, const uint8_t *bytes, size_t len, uint8_t *out, size_t *outLen);
    static void onEvent(void *ctx, const uint8_t *bytes, size_t len);
    static void onLog(void *ctx, const uint8_t *bytes, size_t len);
    static int32_t transmit(void *ctx, const uint8_t *apdu, size_t len, uint8_t *out, size_t cap, size_t *outLen);

    cbb_engine *m_engine = nullptr;
    std::atomic<bool> m_pinNeeded{false};
    std::atomic<quint64> m_ids{0};
    // The host's context the engine calls back with: it outlives the engine,
    // which may call a moment after cbb_engine_close.
    struct Host;
    Host *m_host = nullptr;
};

// An engine shared with the threads that call it: the last one to let it
// go deletes it on its own thread.
typedef QSharedPointer<Engine> EngineRef;
EngineRef share(Engine *engine);

// One call off the GUI thread, where the engine waits for the network, the
// TEE or a YubiKey's touch: the request is encoded on the caller's thread,
// and when the thread finishes, response and failure are filled. A request
// that a key behind the PIN serves names it; pinNeeded then says whether the
// key waited for its PIN.
class EngineThread : public QThread
{
public:
    enum class Key {
        None,
        Admin, // found first (KeyStore::ensure) and handed to the engine as the group's key
        Owner, // of the group's owner, which the engine asks for (KeyStore::owner)
    };

    EngineThread(const EngineRef &engine, cbb_api_v1_Request &request, Key key = Key::None);

    Api::Response response;
    Failure failure;
    bool pinNeeded = false;

    // Starts one, which runs done with itself on context's thread when it
    // ends, and then goes; done does not run once context is gone.
    static void launch(const EngineRef &engine, cbb_api_v1_Request &request, QObject *context,
                      std::function<void(EngineThread &)> done, Key key = Key::None);

protected:
    void run() override;

private:
    EngineRef m_engine;
    QByteArray m_request;
    Key m_key;
};

// A process of the engine (docs/api.md, "Processes": pairing, joining,
// making the group, changing its main device), followed by its events:
// state tells each new state once, in order. One process at a time.
class Process : public QObject
{
    Q_OBJECT

public:
    explicit Process(QObject *parent = nullptr);
    ~Process() override;

    // Opening or open, until it ended or was closed.
    bool active() const { return m_opening || !m_id.isEmpty(); }

    // Opens it with request (process_open), off the GUI thread; key as
    // EngineThread's. A process still open is closed first.
    void open(const EngineRef &engine, cbb_api_v1_Request &request, EngineThread::Key key = EngineThread::Key::None);
    // The same, but request takes the place of a process still open on the
    // engine (ProcessOpen.replaces).
    void replace(const EngineRef &engine, cbb_api_v1_Request &request);
    // Answers it (process_answer, its process and the version of its state
    // filled in here), off the GUI thread.
    void answer(cbb_api_v1_Request &request, EngineThread::Key key = EngineThread::Key::None);
    // Ends it on the engine; no state comes after.
    void close();
    // Ends it once the engine took request, the last answer.
    void close(cbb_api_v1_Request &request);

signals:
    // A new state; st lives for the call only. done, closed and a failure
    // without retry end the process.
    void state(const cbb_api_v1_ProcessState &st);
    // The engine refused to open or to take an answer; pinNeeded: the key
    // waited for its PIN.
    void refused(const Failure &failure, bool pinNeeded);

private:
    void begin(const EngineRef &engine, cbb_api_v1_Request &request, EngineThread::Key key, const QString &before);
    // Lets go of the process here: its name, for the engine.
    QString forget();
    static void end(const EngineRef &engine, const QString &id);
    void onEvent(const QByteArray &bytes);
    void take(const cbb_api_v1_ProcessState &st);

    EngineRef m_engine;
    QMetaObject::Connection m_events;
    QString m_id;
    quint64 m_version = 0;
    bool m_opening = false;
    // Counts the opens and closes, so that an answer of one before is
    // dropped.
    int m_generation = 0;
};

