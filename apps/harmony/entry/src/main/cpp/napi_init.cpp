// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// libcbb_napi.so: the Rust core's C functions (ffi/include/cbb_core.h,
// docs/core-api.md) for the app's ArkTS, one function each, and the keys in
// HUKS (keys.h): the engine of the app API (docs/api.md, "The engine inside
// the app"), whose requests, answers and events are encoded messages in
// ArrayBuffers, and the core's quick JSON calls as strings. Every function
// that may block, or that hands the engine a key that signs, runs on a
// worker thread and answers a Promise: the admin key waits there for the
// user's face or fingerprint, which the app asks for on its main thread
// (setAuth), so nothing that signs may run on that thread. The engine is an
// opaque handle.

#include "keys.h"

#include <cbb_core.h>

#include <napi/native_api.h>

#include <algorithm>
#include <atomic>
#include <chrono>
#include <cstring>
#include <functional>
#include <future>
#include <memory>
#include <mutex>
#include <string>
#include <vector>

namespace {

// ---- values between ArkTS and C++ ----

std::string stringOf(napi_env env, napi_value v)
{
    size_t len = 0;
    if (napi_get_value_string_utf8(env, v, nullptr, 0, &len) != napi_ok)
        return std::string();
    std::string s(len, '\0');
    napi_get_value_string_utf8(env, v, s.data(), len + 1, &len);
    return s;
}

std::vector<uint8_t> bytesOf(napi_env env, napi_value v)
{
    void *data = nullptr;
    size_t len = 0;
    if (napi_get_arraybuffer_info(env, v, &data, &len) != napi_ok || !data)
        return {};
    const auto *p = static_cast<const uint8_t *>(data);
    return std::vector<uint8_t>(p, p + len);
}

int64_t intOf(napi_env env, napi_value v)
{
    int64_t n = 0;
    napi_get_value_int64(env, v, &n);
    return n;
}

napi_value str(napi_env env, const std::string &s)
{
    napi_value v = nullptr;
    napi_create_string_utf8(env, s.data(), s.size(), &v);
    return v;
}

napi_value num(napi_env env, double n)
{
    napi_value v = nullptr;
    napi_create_double(env, n, &v);
    return v;
}

napi_value buffer(napi_env env, const std::vector<uint8_t> &b)
{
    void *data = nullptr;
    napi_value v = nullptr;
    napi_create_arraybuffer(env, b.size(), &data, &v);
    if (!b.empty())
        std::memcpy(data, b.data(), b.size());
    return v;
}

napi_value undefined(napi_env env)
{
    napi_value v = nullptr;
    napi_get_undefined(env, &v);
    return v;
}

// The arguments of a call, at most eight.
struct Args {
    napi_value v[8] = {};
    size_t n = 8;
    Args(napi_env env, napi_callback_info info) { napi_get_cb_info(env, info, &n, v, nullptr, nullptr); }
};

// An answer of the core as a string, given back to it.
std::string take(uint8_t *answer, size_t len)
{
    if (!answer)
        return std::string();
    std::string s(reinterpret_cast<const char *>(answer), len);
    cbb_free(answer, len);
    return s;
}

// The core's error answer for a failure here, in its shape, so that the
// app reads every failure the same way.
std::string errorAnswer(const keys::Failure &f)
{
    auto quote = [](const std::string &s) {
        std::string out = "\"";
        for (const char c : s) {
            if (c == '"' || c == '\\') {
                out += '\\';
                out += c;
            } else if (c == '\n') {
                out += "\\n";
            } else if (static_cast<unsigned char>(c) < 0x20) {
                out += ' ';
            } else {
                out += c;
            }
        }
        return out + "\"";
    };
    return "{\"error\":{\"code\":0,\"name\":\"app\",\"message\":" + quote(f.message) + ",\"details\":" + quote(f.details) + "}}";
}

keys::Which whichOf(napi_env env, napi_value v)
{
    return stringOf(env, v) == "admin" ? keys::Which::Admin : keys::Which::Member;
}

// ---- work off the main thread ----

// A Promise settled by work on a worker thread: exec runs there, done on
// the main thread with its result.
struct Work {
    napi_async_work work = nullptr;
    napi_deferred deferred = nullptr;
    std::function<void()> exec;
    std::function<napi_value(napi_env)> done;
};

napi_value later(napi_env env, std::function<void()> exec, std::function<napi_value(napi_env)> done)
{
    auto *w = new Work{nullptr, nullptr, std::move(exec), std::move(done)};
    napi_value promise = nullptr;
    napi_create_promise(env, &w->deferred, &promise);
    napi_value name = str(env, "cbb");
    napi_create_async_work(
        env, nullptr, name, [](napi_env, void *data) { static_cast<Work *>(data)->exec(); },
        [](napi_env env, napi_status, void *data) {
            auto *w = static_cast<Work *>(data);
            napi_resolve_deferred(env, w->deferred, w->done(env));
            napi_delete_async_work(env, w->work);
            delete w;
        },
        w, &w->work);
    napi_queue_async_work(env, w->work);
    return promise;
}

// A string answer computed off the main thread.
napi_value laterString(napi_env env, std::function<std::string()> exec)
{
    auto out = std::make_shared<std::string>();
    return later(env, [out, exec = std::move(exec)]() { *out = exec(); }, [out](napi_env env) { return str(env, *out); });
}

// ---- handles ----

napi_value handle(napi_env env, void *p)
{
    napi_value v = nullptr;
    napi_create_external(env, p, nullptr, nullptr, &v);
    return v;
}

template <typename T> T *handleOf(napi_env env, napi_value v)
{
    void *p = nullptr;
    if (napi_get_value_external(env, v, &p) != napi_ok)
        return nullptr;
    return static_cast<T *>(p);
}

// ---- events from the core's threads ----

// A line from the engine's threads to the app's function on its main
// thread (a threadsafe function's call).
void callEvent(napi_env env, napi_value js, void *, void *data)
{
    auto *line = static_cast<std::string *>(data);
    if (env && js) {
        napi_value arg = str(env, *line);
        napi_call_function(env, undefined(env), js, 1, &arg, nullptr);
    }
    delete line;
}

// ---- the user's face or fingerprint for the admin key ----

// The app's function that takes HUKS's challenge and answers a Promise of
// the auth token (an ArrayBuffer), set by setAuth.
napi_threadsafe_function authFn = nullptr;

// A question to one of the app's functions that take bytes and answer a
// Promise of bytes: HUKS's challenge to the auth token, or an APDU to the
// YubiKey's answer (setCard).
struct AuthAsk {
    std::vector<uint8_t> challenge;
    std::promise<std::vector<uint8_t>> token;
    std::string why;
    std::string what = "auth";
};

napi_value authSettled(napi_env env, napi_callback_info info, bool ok)
{
    size_t n = 1;
    napi_value v = nullptr;
    void *data = nullptr;
    napi_get_cb_info(env, info, &n, &v, nullptr, &data);
    auto *ask = static_cast<AuthAsk *>(data);
    if (ok && n == 1) {
        ask->token.set_value(bytesOf(env, v));
    } else {
        if (n == 1) {
            napi_value s = nullptr;
            if (napi_coerce_to_string(env, v, &s) == napi_ok)
                ask->why = stringOf(env, s);
        }
        ask->token.set_value({});
    }
    return undefined(env);
}

void callAuth(napi_env env, napi_value js, void *, void *data)
{
    auto *ask = static_cast<AuthAsk *>(data);
    if (!env || !js) {
        ask->why = ask->what + ": the app is gone";
        ask->token.set_value({});
        return;
    }
    napi_value arg = buffer(env, ask->challenge);
    napi_value promise = nullptr;
    if (napi_call_function(env, undefined(env), js, 1, &arg, &promise) != napi_ok) {
        ask->why = ask->what + ": the app's function threw";
        ask->token.set_value({});
        return;
    }
    napi_value then = nullptr;
    napi_value resolved = nullptr;
    napi_value rejected = nullptr;
    napi_get_named_property(env, promise, "then", &then);
    napi_create_function(
        env, "resolved", NAPI_AUTO_LENGTH, [](napi_env env, napi_callback_info info) { return authSettled(env, info, true); }, ask,
        &resolved);
    napi_create_function(
        env, "rejected", NAPI_AUTO_LENGTH, [](napi_env env, napi_callback_info info) { return authSettled(env, info, false); }, ask,
        &rejected);
    napi_value args[2] = {resolved, rejected};
    if (napi_call_function(env, promise, then, 2, args, nullptr) != napi_ok) {
        ask->why = ask->what + ": the app's function did not answer a Promise";
        ask->token.set_value({});
    }
}

// How long the user has to answer the face or fingerprint prompt.
constexpr std::chrono::seconds authTimeout = std::chrono::minutes(3);

// Asks the app's function fn on its main thread and waits for its answer,
// at most timeout.
std::vector<uint8_t> askApp(napi_threadsafe_function fn, const std::vector<uint8_t> &challenge, const std::string &what,
                            std::chrono::seconds timeout, std::string *why)
{
    // The app's main thread answers through the Promise; ask stays alive
    // until it did or the wait ended, and a late answer is then dropped by
    // keeping ask for the rest of the process.
    auto *ask = new AuthAsk;
    ask->challenge = challenge;
    ask->what = what;
    std::future<std::vector<uint8_t>> token = ask->token.get_future();
    if (napi_call_threadsafe_function(fn, ask, napi_tsfn_blocking) != napi_ok) {
        delete ask;
        *why = what + ": could not reach the app's main thread";
        return {};
    }
    if (token.wait_for(timeout) != std::future_status::ready) {
        *why = what + ": no answer in time";
        return {};
    }
    std::vector<uint8_t> out = token.get();
    *why = ask->why;
    delete ask;
    return out;
}

std::vector<uint8_t> askAuth(const std::vector<uint8_t> &challenge, std::string *why)
{
    if (!authFn) {
        *why = "auth: the app set no function for the user's consent";
        return {};
    }
    return askApp(authFn, challenge, "auth", authTimeout, why);
}

// ---- the YubiKey over NFC or USB ----

// The app's function that sends an APDU to the YubiKey on its IsoDep tag
// and answers a Promise of the card's answer, its status word last (setCard).
// On USB (cardBulk) it moves the bytes of the YubiKey's CCID interface for
// the core's transport ccid_bulk instead: bytes to write answer [0], an
// empty buffer reads one bulk-in transfer and answers [0] and what came,
// which may be nothing.
napi_threadsafe_function cardFn = nullptr;
bool cardBulk = false;

// How long one APDU may take, a signature with the user's touch included.
constexpr auto cardTimeout = std::chrono::seconds(30);

// The core's cbb_transmit_fn over the app's function; ctx is ignored.
int32_t transmitCard(void *, const uint8_t *apdu, size_t len, uint8_t *out, size_t cap, size_t *outLen)
{
    if (!cardFn)
        return 2;
    std::string why;
    const std::vector<uint8_t> a = askApp(cardFn, std::vector<uint8_t>(apdu, apdu + len), "card", cardTimeout, &why);
    if (cardBulk) {
        // The leading 0 tells an answer of nothing from a failure.
        if (a.empty() || a[0] != 0 || a.size() - 1 > cap)
            return 1;
        if (a.size() > 1)
            std::memcpy(out, a.data() + 1, a.size() - 1);
        *outLen = a.size() - 1;
        return 0;
    }
    if (a.size() < 2 || a.size() > cap)
        return 1;
    std::memcpy(out, a.data(), a.size());
    *outLen = a.size();
    return 0;
}

// ---- the core ----

napi_value abi(napi_env env, napi_callback_info)
{
    return num(env, cbb_abi());
}

// call(request: string): string, cbb_call: no keys, no network, quick.
napi_value call(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    const std::string req = stringOf(env, a.v[0]);
    size_t len = 0;
    return str(env, take(cbb_call(reinterpret_cast<const uint8_t *>(req.data()), req.size(), &len), len));
}

// setAuth(fn: (challenge: ArrayBuffer) => Promise<ArrayBuffer>): void
napi_value setAuth(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    if (authFn)
        napi_release_threadsafe_function(authFn, napi_tsfn_release);
    napi_value name = str(env, "cbb-auth");
    napi_create_threadsafe_function(env, a.v[0], nullptr, name, 0, 1, nullptr, nullptr, nullptr, callAuth, &authFn);
    napi_unref_threadsafe_function(env, authFn);
    keys::setAuth(askAuth);
    return undefined(env);
}

// Standard base64 of bytes.
std::string base64(const std::vector<uint8_t> &p)
{
    static const char abc[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    std::string b64;
    for (size_t i = 0; i < p.size(); i += 3) {
        const uint32_t n = uint32_t(p[i]) << 16 | (i + 1 < p.size() ? uint32_t(p[i + 1]) << 8 : 0) | (i + 2 < p.size() ? p[i + 2] : 0);
        b64 += abc[n >> 18 & 63];
        b64 += abc[n >> 12 & 63];
        b64 += i + 1 < p.size() ? abc[n >> 6 & 63] : '=';
        b64 += i + 2 < p.size() ? abc[n & 63] : '=';
    }
    return b64;
}

// keyEnsure(which: 'member' | 'admin'): Promise<string>, {"ok":{"public","created"}}
// with the point base64, or the core's error shape.
napi_value keyEnsure(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    const keys::Which which = whichOf(env, a.v[0]);
    return laterString(env, [which]() {
        keys::Key key;
        keys::Failure f;
        if (!keys::ensure(which, &key, &f))
            return errorAnswer(f);
        return std::string("{\"ok\":{\"public\":\"") + base64(key.point) + "\",\"created\":" + (key.created ? "true" : "false") + "}}";
    });
}

// folderKey(path: string): Promise<string>, {"ok":{"key"}} with the folder's
// key base64 (keys::folderKey), or the core's error shape.
napi_value folderKey(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    const std::string path = stringOf(env, a.v[0]);
    return laterString(env, [path]() {
        std::vector<uint8_t> key;
        keys::Failure f;
        if (!keys::folderKey(path, &key, &f))
            return errorAnswer(f);
        std::string answer = std::string("{\"ok\":{\"key\":\"") + base64(key) + "\"}}";
        std::fill(key.begin(), key.end(), 0);
        return answer;
    });
}

// keyForget(): Promise<string>, {"ok":{}} or an error.
napi_value keyForget(napi_env env, napi_callback_info)
{
    return laterString(env, []() {
        keys::Failure f;
        return keys::forget(&f) ? std::string("{\"ok\":{}}") : errorAnswer(f);
    });
}

// keyDrop(which: "member" | "admin"): Promise<string>, {"ok":{}} or an
// error: the one key gone (keys::drop).
napi_value keyDrop(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    const keys::Which which = whichOf(env, a.v[0]);
    return laterString(env, [which]() {
        keys::Failure f;
        return keys::drop(which, &f) ? std::string("{\"ok\":{}}") : errorAnswer(f);
    });
}

// ownerKeyMake(): Promise<string>, {"ok":{}} or an error: a new key that the
// keys of the group owner are sealed to (keys::makeOwner).
napi_value ownerKeyMake(napi_env env, napi_callback_info)
{
    return laterString(env, []() {
        keys::Failure f;
        return keys::makeOwner(&f) ? std::string("{\"ok\":{}}") : errorAnswer(f);
    });
}

// setCard(fn: (apdu: ArrayBuffer) => Promise<ArrayBuffer>, bulk?: boolean):
// void, the YubiKey that the engine speaks to; bulk when fn moves the bytes
// of its CCID interface on USB.
napi_value setCard(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    bool bulk = false;
    if (a.n > 1)
        napi_get_value_bool(env, a.v[1], &bulk);
    cardBulk = bulk;
    if (cardFn)
        napi_release_threadsafe_function(cardFn, napi_tsfn_release);
    napi_value name = str(env, "cbb-card");
    napi_create_threadsafe_function(env, a.v[0], nullptr, name, 0, 1, nullptr, nullptr, nullptr, callAuth, &cardFn);
    napi_unref_threadsafe_function(env, cardFn);
    return undefined(env);
}

// qrRead(gray: ArrayBuffer, width, height, stride): string
napi_value qrRead(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    const std::vector<uint8_t> gray = bytesOf(env, a.v[0]);
    const int64_t w = intOf(env, a.v[1]);
    const int64_t h = intOf(env, a.v[2]);
    const int64_t s = intOf(env, a.v[3]);
    // Each side positive, no longer than the core reads (qr::MAX_SIDE),
    // and a row's stride at most four times that, before any product, so
    // that stride * height cannot wrap.
    constexpr int64_t maxSide = 4096;
    if (w <= 0 || h <= 0 || s <= 0 || w > maxSide || h > maxSide || s > 4 * maxSide || w > s)
        return str(env, errorAnswer({"", "qr: the frame's size is out of range"}));
    if (gray.size() < uint64_t(s) * uint64_t(h))
        return str(env, errorAnswer({"", "qr: the frame is smaller than its size"}));
    const auto width = size_t(w);
    const auto height = size_t(h);
    const auto stride = size_t(s);
    size_t len = 0;
    return str(env, take(cbb_qr_read(gray.data(), width, height, stride, &len), len));
}

// ---- the engine: the app API (docs/api.md) ----

// What the engine's callbacks reach: the keys it signs with and the app's
// functions for its events and log lines. It stays for the process, since
// the engine may call it a moment after cbb_engine_close; a closed one
// drops what comes.
struct EngineHost {
    std::mutex mutex; // over the keys
    std::vector<uint8_t> device, group;
    napi_threadsafe_function events = nullptr; // (event: ArrayBuffer) => void
    napi_threadsafe_function log = nullptr;    // (line: string) => void
    std::atomic<bool> open{true};
};

struct Engine {
    cbb_engine *e = nullptr;
    EngineHost *host = nullptr;
};

void callBytes(napi_env env, napi_value js, void *, void *data)
{
    auto *b = static_cast<std::vector<uint8_t> *>(data);
    if (env && js) {
        napi_value arg = buffer(env, *b);
        napi_call_function(env, undefined(env), js, 1, &arg, nullptr);
    }
    delete b;
}

// The engine's sign: the key whose point it names, the member key without
// asking, the admin key after the user's face, fingerprint or PIN.
int32_t engineSign(void *ctx, const uint8_t *key, size_t keyLen, const uint8_t *digest, uint8_t *sig, size_t *sigLen)
{
    auto *h = static_cast<EngineHost *>(ctx);
    const std::vector<uint8_t> point(key, key + keyLen);
    keys::Which which;
    {
        std::lock_guard<std::mutex> lock(h->mutex);
        if (!h->device.empty() && point == h->device)
            which = keys::Which::Member;
        else if (!h->group.empty() && point == h->group)
            which = keys::Which::Admin;
        else
            return 2;
    }
    return which == keys::Which::Admin ? keys::signAdmin(nullptr, digest, sig, sigLen) : keys::signMember(nullptr, digest, sig, sigLen);
}

void engineEvent(void *ctx, const uint8_t *bytes, size_t len)
{
    auto *h = static_cast<EngineHost *>(ctx);
    if (!h->open.load() || !h->events)
        return;
    auto *b = new std::vector<uint8_t>(bytes, bytes + len);
    if (napi_call_threadsafe_function(h->events, b, napi_tsfn_nonblocking) != napi_ok)
        delete b;
}

void engineLog(void *ctx, const uint8_t *bytes, size_t len)
{
    auto *h = static_cast<EngineHost *>(ctx);
    if (!h->open.load() || !h->log)
        return;
    auto *line = new std::string(reinterpret_cast<const char *>(bytes), len);
    if (napi_call_threadsafe_function(h->log, line, napi_tsfn_nonblocking) != napi_ok)
        delete line;
}

// The engine's owner: seals and opens the keys of the group owner with the
// key in HUKS that asks the user (keys::owner). Why it failed goes to the log.
int32_t engineOwner(void *ctx, int32_t open, const uint8_t *bytes, size_t len, uint8_t *out, size_t *outLen)
{
    std::string details;
    *outLen = 512; // the room that cbb_owner_key_fn has
    const keys::Owner said = keys::owner(open != 0, bytes, len, out, outLen, &details);
    if (said != keys::Owner::Done) {
        const std::string line = "keys: " + details;
        engineLog(ctx, reinterpret_cast<const uint8_t *>(line.data()), line.size());
    }
    return static_cast<int32_t>(said);
}

// engineOpen(config: ArrayBuffer, deviceKey: ArrayBuffer, groupKey:
// ArrayBuffer, onEvent: (event: ArrayBuffer) => void, onLog: (line: string)
// => void): Promise<{handle, answer: ArrayBuffer}>, the engine over an
// encoded EngineConfig; handle is null when it did not start, and answer,
// an encoded Response, says why.
napi_value engineOpen(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    const std::vector<uint8_t> config = bytesOf(env, a.v[0]);
    auto *host = new EngineHost;
    host->device = bytesOf(env, a.v[1]);
    host->group = bytesOf(env, a.v[2]);
    napi_create_threadsafe_function(env, a.v[3], nullptr, str(env, "cbb-engine-events"), 0, 1, nullptr, nullptr, nullptr, callBytes,
                                    &host->events);
    napi_unref_threadsafe_function(env, host->events);
    napi_create_threadsafe_function(env, a.v[4], nullptr, str(env, "cbb-engine-log"), 0, 1, nullptr, nullptr, nullptr, callEvent,
                                    &host->log);
    napi_unref_threadsafe_function(env, host->log);
    auto engine = std::make_shared<Engine *>(nullptr);
    auto answer = std::make_shared<std::vector<uint8_t>>();
    return later(
        env,
        [config, host, engine, answer]() {
            cbb_host h;
            std::memset(&h, 0, sizeof h);
            h.ctx = host;
            h.sign = engineSign;
            h.event = engineEvent;
            h.log = engineLog;
            h.transmit = transmitCard;
            h.owner = engineOwner;
            uint8_t *out = nullptr;
            size_t len = 0;
            cbb_engine *e = cbb_engine_open(config.data(), config.size(), &h, &out, &len);
            if (out) {
                answer->assign(out, out + len);
                cbb_free(out, len);
            }
            if (e)
                *engine = new Engine{e, host};
            else
                host->open.store(false); // the host stays, as the engine may still call it
        },
        [engine, answer](napi_env env) {
            napi_value o = nullptr;
            napi_create_object(env, &o);
            napi_value h = nullptr;
            if (*engine)
                h = handle(env, *engine);
            else
                napi_get_null(env, &h);
            napi_set_named_property(env, o, "handle", h);
            napi_set_named_property(env, o, "answer", buffer(env, *answer));
            return o;
        });
}

// engineCall(handle, request: ArrayBuffer): Promise<ArrayBuffer>, an
// encoded Request's encoded Response; an operation that waits for the
// network or a person blocks a worker thread, never the main one.
napi_value engineCall(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    Engine *engine = handleOf<Engine>(env, a.v[0]);
    const std::vector<uint8_t> req = bytesOf(env, a.v[1]);
    auto out = std::make_shared<std::vector<uint8_t>>();
    return later(
        env,
        [engine, req, out]() {
            if (!engine)
                return;
            size_t len = 0;
            uint8_t *answer = cbb_engine_call(engine->e, req.data(), req.size(), &len);
            if (answer) {
                out->assign(answer, answer + len);
                cbb_free(answer, len);
            }
        },
        [out](napi_env env) { return buffer(env, *out); });
}

// engineKeys(handle, deviceKey: ArrayBuffer, groupKey: ArrayBuffer): void,
// the keys' points the engine's sign takes from now on: the group key
// changes when the phone becomes an admin or the root.
napi_value engineKeys(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    Engine *engine = handleOf<Engine>(env, a.v[0]);
    if (engine) {
        std::lock_guard<std::mutex> lock(engine->host->mutex);
        engine->host->device = bytesOf(env, a.v[1]);
        engine->host->group = bytesOf(env, a.v[2]);
    }
    return undefined(env);
}

// engineClose(handle): Promise<void>. The engine stays valid for the rest
// of the process (cbb_engine_close), so the handle is not freed, and its
// events and log lines stop.
napi_value engineClose(napi_env env, napi_callback_info info)
{
    Args a(env, info);
    Engine *engine = handleOf<Engine>(env, a.v[0]);
    if (engine)
        engine->host->open.store(false);
    return later(
        env,
        [engine]() {
            if (engine)
                cbb_engine_close(engine->e);
        },
        [](napi_env env) { return undefined(env); });
}

// ---- the module ----

napi_value init(napi_env env, napi_value exports)
{
    const napi_property_descriptor fns[] = {
        {"abi", nullptr, abi, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"call", nullptr, call, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"setAuth", nullptr, setAuth, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"keyEnsure", nullptr, keyEnsure, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"keyForget", nullptr, keyForget, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"keyDrop", nullptr, keyDrop, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"ownerKeyMake", nullptr, ownerKeyMake, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"folderKey", nullptr, folderKey, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"setCard", nullptr, setCard, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"qrRead", nullptr, qrRead, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"engineOpen", nullptr, engineOpen, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"engineCall", nullptr, engineCall, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"engineKeys", nullptr, engineKeys, nullptr, nullptr, nullptr, napi_default, nullptr},
        {"engineClose", nullptr, engineClose, nullptr, nullptr, nullptr, napi_default, nullptr},
    };
    napi_define_properties(env, exports, sizeof(fns) / sizeof(fns[0]), fns);
    return exports;
}

napi_module cbbModule = {
    .nm_version = 1,
    .nm_flags = 0,
    .nm_filename = nullptr,
    .nm_register_func = init,
    .nm_modname = "cbb_napi",
    .nm_priv = nullptr,
    .reserved = {0},
};

} // namespace

extern "C" __attribute__((constructor)) void RegisterCbbNapiModule()
{
    napi_module_register(&cbbModule);
}
