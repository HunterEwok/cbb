// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// How the key of the group owner's keys is sealed (docs/bus-owner.md, "On a
// phone") by a chip that only computes HMAC-SHA256 with a key of its own:
//
//   nonce | key xor HMAC("cbb owner seal" | nonce) | HMAC("cbb owner check" | nonce | sealed key)
//
// with a nonce of 32 random bytes for each sealing. Each part has 32 bytes.
#pragma once

#include <QByteArray>

#include <cstring>

namespace OwnerSeal {

const int part = 32;

inline void wipe(QByteArray *b)
{
    if (!b->isEmpty())
        std::memset(b->data(), 0, size_t(b->size()));
    b->clear();
}

// a xor b, both of one part.
inline QByteArray mixed(const QByteArray &a, const QByteArray &b)
{
    QByteArray out(part, '\0');
    for (int i = 0; i < part; ++i)
        out[i] = char(a.at(i) ^ b.at(i));
    return out;
}

// Seals key with mac, the chip's HMAC, which answers empty when it fails;
// empty then, and for a key or a nonce of another length.
template <typename Mac> QByteArray seal(Mac mac, const QByteArray &nonce, const QByteArray &key)
{
    if (nonce.size() != part || key.size() != part)
        return QByteArray();
    QByteArray stream = mac(QByteArrayLiteral("cbb owner seal") + nonce);
    if (stream.size() != part)
        return QByteArray();
    const QByteArray body = nonce + mixed(key, stream);
    wipe(&stream);
    const QByteArray check = mac(QByteArrayLiteral("cbb owner check") + body);
    return check.size() == part ? body + check : QByteArray();
}

enum class Opened {
    Yes,
    No,     // sealed by another key, or changed since
    Failed, // the chip did not answer
};

// Opens what seal made with the same mac.
template <typename Mac> Opened open(Mac mac, const QByteArray &sealed, QByteArray *key)
{
    key->clear();
    if (sealed.size() != 3 * part)
        return Opened::No;
    const QByteArray body = sealed.left(2 * part);
    const QByteArray check = mac(QByteArrayLiteral("cbb owner check") + body);
    if (check.size() != part)
        return Opened::Failed;
    int other = 0;
    for (int i = 0; i < part; ++i)
        other |= check.at(i) ^ sealed.at(2 * part + i);
    if (other != 0)
        return Opened::No;
    QByteArray stream = mac(QByteArrayLiteral("cbb owner seal") + body.left(part));
    if (stream.size() != part)
        return Opened::Failed;
    *key = mixed(body.mid(part), stream);
    wipe(&stream);
    return Opened::Yes;
}

} // namespace OwnerSeal
