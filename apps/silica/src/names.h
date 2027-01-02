/* SPDX-License-Identifier: AGPL-3.0-only */
/* Copyright (C) 2026 HunterEwok */

/* The names of the API's fields and values (src/api/names.c, which
 * api/names.py writes): nanopb's own tables have the numbers only. */
#pragma once

#include <pb.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* A value of an enum; a name of NULL ends the list. */
typedef struct {
    int32_t value;
    const char *name;
} api_value;

/* A field by its number: its name as in Protobuf's JSON, the oneof that it
 * is of, and the values of an enum. A name of NULL ends the list. */
typedef struct {
    uint32_t tag;
    const char *name;
    const char *oneof;
    const api_value *values;
} api_field;

typedef struct {
    const pb_msgdesc_t *message;
    const api_field *fields;
} api_message;

/* All of them; a message of NULL ends the list. */
extern const api_message api_messages[];

#ifdef __cplusplus
}
#endif
