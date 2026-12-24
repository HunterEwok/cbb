/* SPDX-License-Identifier: AGPL-3.0-only */
/* Copyright (C) 2026 HunterEwok */

/*
 * The Rust core's one entry point as C functions (docs/core-api.md), from
 * the library ffi/ builds (libcbb_ffi). A request and its answer are
 * JSON bytes; the answer is the caller's until it gives it back with
 * cbb_free. The functions never fail: a refusal is an answer with an error
 * code. They keep no state between calls and may be called from any
 * thread.
 */
#ifndef CBB_CORE_H
#define CBB_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The version of the request and answer shapes the library speaks. */
uint32_t cbb_abi(void);

/*
 * Answers the len bytes at request (NULL with len 0 is an empty request),
 * writing the answer's length to answer_len. Returns NULL only when
 * answer_len is NULL or request is NULL with a length.
 */
uint8_t *cbb_call(const uint8_t *request, size_t len, size_t *answer_len);

/* Gives back an answer of cbb_call with the length it wrote; NULL does nothing. */
void cbb_free(uint8_t *answer, size_t len);

/*
 * A panic in any of these functions is caught and answered, code 5 "panic"
 * with what broke and where in details (docs/core-api.md, "Panics"). A
 * function that can answer only NULL leaves the answer to cbb_last_panic,
 * NULL when nothing panicked. cbb_test_panic panics on purpose and answers
 * it, for the wrappers' tests. Both answers go back with cbb_free.
 */
uint8_t *cbb_last_panic(size_t *answer_len);
uint8_t *cbb_test_panic(size_t *answer_len);

/*
 * The app's way to a YubiKey for host.card (docs/api.md). With the
 * transport "apdu": sends apdu (len bytes) to the card and writes its
 * answer, the status word last, to out (at most out_cap bytes) and the
 * length to out_len. With "ccid_bulk" (a YubiKey's CCID interface on USB):
 * len > 0 writes those bytes to the bulk-out endpoint, out_len 0; len 0
 * reads one bulk-in transfer into out, out_len 0 when nothing came within
 * about a second. Returns 0, or another value when the card left.
 */
typedef int32_t (*cbb_transmit_fn)(void *ctx, const uint8_t *apdu, size_t len, uint8_t *out, size_t out_cap,
                                   size_t *out_len);

/*
 * The texts of the QR codes in a grey camera frame (src/qr.rs):
 * height rows of width bytes, stride bytes apart; the answer is
 * {"texts":[...]}.
 */
uint8_t *cbb_qr_read(const uint8_t *gray, size_t width, size_t height, size_t stride, size_t *answer_len);

/*
 * The QR code of len bytes of UTF-8 text, for an app that cannot draw one (an Apple Watch's): the answer is {"ok":
 * {"modules":[...]}}, a string of '1' (dark) and '0' per row.
 */
uint8_t *cbb_qr_make(const uint8_t *text, size_t len, size_t *answer_len);

/*
 * The app API's engine (src/engine.rs, docs/api.md, "The engine inside the
 * app"): Protobuf bytes, not JSON. config is an encoded EngineConfig; the
 * answers are encoded Responses, given back with cbb_free. Its fake runs
 * the fake engine.
 *
 * cbb_host is what the platform code does for the engine. Every callback
 * may be called from any thread, also briefly after cbb_engine_close, so
 * ctx stays valid for the process; a NULL callback is a host without it.
 * sign signs a 32-byte SHA-256 digest with ECDSA P-256 with the key whose
 * 65-byte public point is at key: the DER signature goes to sig (72 bytes
 * of room), its length to sig_len; it returns 0 when it signed, and asks
 * the person first when the key needs it. event gets each encoded Event,
 * log each UTF-8 log line, transmit carries APDUs to a YubiKey as
 * cbb_transmit_fn does.
 * owner seals (open 0) and opens (open 1) the len bytes at bytes, the keys
 * of the group owner, with a key of the system's hardware that serves only
 * after the person confirms: it writes to out (512 bytes of room) and the
 * length to out_len. To seal it makes a new key in the hardware, in place of
 * the one before: the engine asks for it only once it knows that no group of
 * this device needs that one, and the app makes none by itself. It returns 0
 * when it did, 1 when the person declined, 2 when the hardware has no such
 * key any more, another number for a failure of the moment. A device without
 * such hardware leaves owner NULL and makes no group.
 */
typedef int32_t (*cbb_key_sign_fn)(void *ctx, const uint8_t *key, size_t key_len, const uint8_t *digest, uint8_t *sig,
                                   size_t *sig_len);
typedef void (*cbb_bytes_fn)(void *ctx, const uint8_t *bytes, size_t len);
typedef int32_t (*cbb_owner_key_fn)(void *ctx, int32_t open, const uint8_t *bytes, size_t len, uint8_t *out,
                                    size_t *out_len);
typedef struct cbb_host {
    void *ctx;
    cbb_key_sign_fn sign;
    cbb_bytes_fn event;
    cbb_bytes_fn log;
    cbb_transmit_fn transmit;
    cbb_owner_key_fn owner;
} cbb_host;

/*
 * cbb_engine_open writes a Response (done, or the error) to answer and
 * answer_len and returns the engine, NULL when it did not start.
 * cbb_engine_call answers an encoded Request; an operation that waits for
 * the network or a person blocks, so the app calls it off its main thread.
 * cbb_engine_close stops the engine; the pointer stays valid for the rest
 * of the process, so a call on another thread still gets an answer.
 */
typedef struct cbb_engine cbb_engine;
cbb_engine *cbb_engine_open(const uint8_t *config, size_t len, const cbb_host *host, uint8_t **answer,
                            size_t *answer_len);
uint8_t *cbb_engine_call(const cbb_engine *e, const uint8_t *request, size_t len, size_t *answer_len);
void cbb_engine_close(cbb_engine *e);

#ifdef __cplusplus
}
#endif

#endif
