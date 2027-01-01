/* SPDX-License-Identifier: AGPL-3.0-only */
/* Copyright (C) 2026 HunterEwok */

/*
 * The shared logic of the apps' screens (docs/screens.md) as C functions:
 * Protobuf bytes in, Protobuf bytes out (api/proto/cbb/api/v1/screen.proto).
 * The phones' library (libcbb_ffi) has them; a computer's app links
 * libcbb_screens. They may be called from any thread.
 */
#ifndef CBB_SCREENS_H
#define CBB_SCREENS_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The screens of one app. */
typedef struct cbb_screens cbb_screens;

/* Nothing open yet. cbb_screens_free ends them; NULL does nothing there. */
cbb_screens *cbb_screens_new(void);
void cbb_screens_free(cbb_screens *screens);

/*
 * Takes the len bytes of an encoded ScreenInput, which it overwrites with
 * zeros since they may have a key, and returns an encoded ScreenOutput, its
 * length in output_len. NULL only when an argument is NULL; a defect is in the
 * output (ScreenOutput.bug).
 */
uint8_t *cbb_screens_take(const cbb_screens *screens, uint8_t *input, size_t len, size_t *output_len);

/* Erases and gives back an output with the length it came with; NULL does nothing. */
void cbb_screens_done(uint8_t *output, size_t len);

#ifdef __cplusplus
}
#endif

#endif
