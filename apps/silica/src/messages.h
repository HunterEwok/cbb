// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The messages of the app API (docs/api.md) as the pages read them: a map
// whose keys are the fields' names of Protobuf's JSON. Values of an enum are
// their names, bytes are hex, and a field of a oneof, a message or an optional
// value is there only when it is set. nanopb (src/api, written by api/gen.sh)
// reads and writes the bytes.
#pragma once

#include <pb.h>
#include <pb_decode.h>
#include <pb_encode.h>

// Two of the schema's fields are named as C++ keywords, DevicesArrange.new
// and HostAttestEvidence.public: C++ reads them as new_ and public_. The
// system headers come first, outside the names.
#define new new_
#define public public_
#include "cbb/api/v1/envelope.pb.h"
#include "cbb/api/v1/screen.pb.h"
#undef new
#undef public

#include <QByteArray>
#include <QList>
#include <QString>
#include <QVariantMap>

namespace Api {

// The memory of a message that fill writes, kept until it is encoded: nanopb's
// pointer fields point into it, so pb_release is not for such a message. It is
// overwritten with zeros, since it may have a key.
class Arena
{
public:
    Arena() = default;
    ~Arena();
    Arena(const Arena &) = delete;
    Arena &operator=(const Arena &) = delete;

    // count values of size bytes each, zeroed.
    void *array(size_t count, size_t size);

private:
    struct Block
    {
        void *at;
        size_t size;
    };
    QList<Block> m_blocks;
};

// A decoded message, released when it goes.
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

QByteArray encode(const pb_msgdesc_t *fields, const void *message);
bool decode(const QByteArray &bytes, const pb_msgdesc_t *fields, void *message);

// The message as a map.
QVariantMap read(const pb_msgdesc_t *fields, const void *message);
// Writes the map into a zeroed message, whose memory is the arena's. problem
// names a key that the message does not have, or a value that does not fit.
bool write(const pb_msgdesc_t *fields, void *message, const QVariantMap &map, Arena &arena, QString *problem);

// The same from and to the bytes of a message of the type T, whose fields are
// these. problem is set when they do not fit.
template <typename T> QVariantMap readBytes(const pb_msgdesc_t *fields, const QByteArray &bytes, QString *problem)
{
    Owned<T> m(fields);
    if (!decode(bytes, fields, &m.m)) {
        *problem = QStringLiteral("the bytes do not read");
        return QVariantMap();
    }
    return read(fields, &m.m);
}

template <typename T> QByteArray writeBytes(const pb_msgdesc_t *fields, const QVariantMap &map, QString *problem)
{
    Arena arena;
    T *m = static_cast<T *>(arena.array(1, sizeof(T)));
    if (!write(fields, m, map, arena, problem))
        return QByteArray();
    const QByteArray out = encode(fields, m);
    if (out.isEmpty() && !map.isEmpty())
        *problem = QStringLiteral("the message does not encode");
    return out;
}

// Overwrites bytes that may have a key.
void wipe(QByteArray &bytes);

} // namespace Api
