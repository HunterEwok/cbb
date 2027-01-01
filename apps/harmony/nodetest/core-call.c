// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The core's cbb_call for the tests under Node (run.sh): reads one request
// on standard input and writes the core's answer on standard output, as
// libcbb_napi.so's call answers the app. With the argument engine, it runs
// the app API's engine for shim.cjs's engineOpen, engineCall and
// engineClose instead, as libcbb_napi.so does on the phone: frames on
// standard input, each a sequence number and a length (both 32 bits, little
// endian) and then the bytes; the first is the encoded EngineConfig, then a
// request each, every one on a thread of its own as the app calls the
// engine off its main thread, and an empty one closes the engine. Out go
// frames of a type byte, the sequence number, the length and the bytes: O
// the opening's answer (a byte 1 when the engine started, then its
// Response), A a request's Response, E an event, L a log line. With the
// argument screens and two pipes' paths, it runs the shared logic of the
// screens: from the first pipe a length and an encoded ScreenInput each, to
// the second a length and the encoded ScreenOutput. An empty input begins
// with no screen open.

#include <cbb_core.h>
#include <cbb_screens.h>

#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static pthread_mutex_t out_lock = PTHREAD_MUTEX_INITIALIZER;

static void put(char type, uint32_t seq, const uint8_t *a, size_t alen, const uint8_t *b, size_t blen)
{
    uint8_t head[9] = { (uint8_t)type };
    uint32_t len = (uint32_t)(alen + blen);
    for (int i = 0; i < 4; i++) {
        head[1 + i] = (uint8_t)(seq >> (8 * i));
        head[5 + i] = (uint8_t)(len >> (8 * i));
    }
    pthread_mutex_lock(&out_lock);
    fwrite(head, 1, sizeof head, stdout);
    if (alen > 0)
        fwrite(a, 1, alen, stdout);
    if (blen > 0)
        fwrite(b, 1, blen, stdout);
    fflush(stdout);
    pthread_mutex_unlock(&out_lock);
}

static void on_event(void *ctx, const uint8_t *bytes, size_t len)
{
    (void)ctx;
    put('E', 0, bytes, len, NULL, 0);
}

static void on_log(void *ctx, const uint8_t *bytes, size_t len)
{
    (void)ctx;
    put('L', 0, bytes, len, NULL, 0);
}

// One frame from standard input; false at its end.
static int frame(uint32_t *seq, uint8_t **bytes, uint32_t *len)
{
    uint8_t head[8];
    if (fread(head, 1, sizeof head, stdin) != sizeof head)
        return 0;
    *seq = *len = 0;
    for (int i = 0; i < 4; i++) {
        *seq |= (uint32_t)head[i] << (8 * i);
        *len |= (uint32_t)head[4 + i] << (8 * i);
    }
    *bytes = malloc(*len ? *len : 1);
    return *bytes && fread(*bytes, 1, *len, stdin) == *len;
}

struct call {
    cbb_engine *engine;
    uint32_t seq;
    uint8_t *request;
    uint32_t len;
};

static void *run_call(void *arg)
{
    struct call *c = arg;
    size_t out_len = 0;
    uint8_t *out = cbb_engine_call(c->engine, c->request, c->len, &out_len);
    put('A', c->seq, out, out ? out_len : 0, NULL, 0);
    if (out)
        cbb_free(out, out_len);
    free(c->request);
    free(c);
    return NULL;
}

static int engine(void)
{
    uint32_t seq, len;
    uint8_t *config;
    if (!frame(&seq, &config, &len))
        return 1;
    cbb_host host = { .event = on_event, .log = on_log };
    uint8_t *answer = NULL;
    size_t answer_len = 0;
    cbb_engine *e = cbb_engine_open(config, len, &host, &answer, &answer_len);
    free(config);
    uint8_t started = e != NULL;
    put('O', seq, &started, 1, answer, answer ? answer_len : 0);
    if (answer)
        cbb_free(answer, answer_len);
    if (!e)
        return 0;
    uint8_t *request;
    while (frame(&seq, &request, &len) && len > 0) {
        struct call *c = malloc(sizeof *c);
        pthread_t t;
        if (!c)
            return 1;
        *c = (struct call){ e, seq, request, len };
        if (pthread_create(&t, NULL, run_call, c) != 0)
            return 1;
        pthread_detach(t);
    }
    cbb_engine_close(e);
    return 0;
}

static int screens(const char *from, const char *to)
{
    FILE *in = fopen(from, "rb");
    FILE *out = fopen(to, "wb");
    if (!in || !out)
        return 1;
    cbb_screens *s = cbb_screens_new();
    uint8_t head[4];
    while (fread(head, 1, sizeof head, in) == sizeof head) {
        uint32_t len = 0;
        for (int i = 0; i < 4; i++)
            len |= (uint32_t)head[i] << (8 * i);
        uint8_t *input = malloc(len ? len : 1);
        if (!input || fread(input, 1, len, in) != len)
            return 1;
        size_t n = 0;
        uint8_t *output = NULL;
        if (len > 0) {
            output = cbb_screens_take(s, input, len, &n);
        } else {
            cbb_screens_free(s);
            s = cbb_screens_new();
        }
        for (int i = 0; i < 4; i++)
            head[i] = (uint8_t)(n >> (8 * i));
        fwrite(head, 1, sizeof head, out);
        if (n > 0)
            fwrite(output, 1, n, out);
        fflush(out);
        cbb_screens_done(output, n);
        free(input);
    }
    cbb_screens_free(s);
    return 0;
}

int main(int argc, char **argv)
{
    if (argc == 4 && strcmp(argv[1], "screens") == 0)
        return screens(argv[2], argv[3]);
    if (argc == 2 && strcmp(argv[1], "engine") == 0)
        return engine();
    if (argc == 2) { // abi
        printf("%u", (unsigned)cbb_abi());
        return 0;
    }
    size_t cap = 1 << 16, len = 0;
    unsigned char *in = malloc(cap);
    size_t n;
    while (in && (n = fread(in + len, 1, cap - len, stdin)) > 0) {
        len += n;
        if (len == cap)
            in = realloc(in, cap *= 2);
    }
    if (!in)
        return 1;
    size_t out_len = 0;
    unsigned char *out = cbb_call(in, len, &out_len);
    if (!out)
        return 1;
    fwrite(out, 1, out_len, stdout);
    cbb_free(out, out_len);
    free(in);
    return 0;
}
