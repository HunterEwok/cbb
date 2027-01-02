// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "messages.h"

#include "names.h"

#include <pb_common.h>

#include <QHash>
#include <QStringList>
#include <QVariantList>

#include <cstdlib>
#include <cstring>

namespace Api {

Arena::~Arena()
{
    for (const Block &b : m_blocks) {
        // Through a volatile pointer, so that the compiler keeps the zeros.
        volatile unsigned char *p = static_cast<volatile unsigned char *>(b.at);
        for (size_t i = 0; i < b.size; ++i)
            p[i] = 0;
        std::free(b.at);
    }
}

void *Arena::array(size_t count, size_t size)
{
    const size_t all = (count ? count : 1) * size;
    void *p = std::calloc(1, all);
    m_blocks.append({p, all});
    return p;
}

void wipe(QByteArray &bytes)
{
    bytes.fill('\0');
    bytes.clear();
}

QByteArray encode(const pb_msgdesc_t *fields, const void *message)
{
    size_t size = 0;
    if (!pb_get_encoded_size(&size, fields, message))
        return QByteArray();
    QByteArray out(int(size), Qt::Uninitialized);
    pb_ostream_t s = pb_ostream_from_buffer(reinterpret_cast<pb_byte_t *>(out.data()), size);
    if (!pb_encode(&s, fields, message))
        return QByteArray();
    return out;
}

bool decode(const QByteArray &bytes, const pb_msgdesc_t *fields, void *message)
{
    pb_istream_t s = pb_istream_from_buffer(reinterpret_cast<const pb_byte_t *>(bytes.constData()), size_t(bytes.size()));
    return pb_decode(&s, fields, message);
}

namespace {

const api_field *namesOf(const pb_msgdesc_t *message)
{
    static const QHash<const pb_msgdesc_t *, const api_field *> all = []() {
        QHash<const pb_msgdesc_t *, const api_field *> h;
        for (const api_message *m = api_messages; m->message; ++m)
            h.insert(m->message, m->fields);
        return h;
    }();
    return all.value(message);
}

const api_field *fieldOf(const pb_msgdesc_t *message, pb_size_t tag)
{
    const api_field *f = namesOf(message);
    while (f && f->name && f->tag != tag)
        ++f;
    return f && f->name ? f : nullptr;
}

quint64 number(const void *at, pb_size_t size)
{
    switch (size) {
    case 1: return *static_cast<const quint8 *>(at);
    case 2: return *static_cast<const quint16 *>(at);
    case 4: return *static_cast<const quint32 *>(at);
    default: return *static_cast<const quint64 *>(at);
    }
}

// One value at a place, of the field that it stands on.
QVariant value(const pb_field_iter_t &it, const void *at, const api_value *values)
{
    switch (PB_LTYPE(it.type)) {
    case PB_LTYPE_BOOL:
        return *static_cast<const bool *>(at);
    case PB_LTYPE_STRING:
        return QString::fromUtf8(static_cast<const char *>(at));
    case PB_LTYPE_BYTES: {
        const pb_bytes_array_t *b = static_cast<const pb_bytes_array_t *>(at);
        return QString::fromLatin1(QByteArray(reinterpret_cast<const char *>(b->bytes), int(b->size)).toHex());
    }
    case PB_LTYPE_SUBMESSAGE:
        return read(it.submsg_desc, at);
    default:
        break;
    }
    const quint64 n = number(at, it.data_size);
    if (!values)
        return double(n); // JavaScript has no other numbers
    for (const api_value *v = values; v->name; ++v) {
        if (quint64(v->value) == n)
            return QString::fromLatin1(v->name);
    }
    return double(n);
}

// Whether the message is an entry of a Protobuf map, which JSON writes as an
// object.
bool isEntry(const pb_msgdesc_t *message)
{
    const api_field *f = message ? namesOf(message) : nullptr;
    return f && f[0].name && f[1].name && !f[2].name && !std::strcmp(f[0].name, "key") && !std::strcmp(f[1].name, "value");
}

const QString entryKey = QStringLiteral("key");
const QString entryValue = QStringLiteral("value");

// Strings and bytes of a list stand there as pointers.
bool pointed(const pb_field_iter_t &it)
{
    return PB_LTYPE(it.type) == PB_LTYPE_STRING || PB_LTYPE(it.type) == PB_LTYPE_BYTES;
}

bool put(const pb_field_iter_t &it, void *at, const QVariant &v, const api_value *values, Arena &arena, QString *problem)
{
    switch (PB_LTYPE(it.type)) {
    case PB_LTYPE_BOOL:
        *static_cast<bool *>(at) = v.toBool();
        return true;
    case PB_LTYPE_SUBMESSAGE:
        // QML gives a map as one or as a hash.
        if (!v.canConvert(QVariant::Map)) {
            *problem = QStringLiteral("no message");
            return false;
        }
        return write(it.submsg_desc, at, v.toMap(), arena, problem);
    default:
        break;
    }
    quint64 n = 0;
    bool ok = false;
    if (values) {
        const QByteArray name = v.toString().toLatin1();
        for (const api_value *e = values; e->name && !ok; ++e) {
            if (name == e->name) {
                n = quint64(e->value);
                ok = true;
            }
        }
    } else if (v.type() == QVariant::Double) {
        const double d = v.toDouble();
        ok = d >= 0 && d < 18446744073709551616.0;
        n = ok ? quint64(d) : 0;
    } else {
        n = v.toULongLong(&ok);
    }
    if (!ok) {
        *problem = QStringLiteral("no value %1").arg(v.toString());
        return false;
    }
    switch (it.data_size) {
    case 1: *static_cast<quint8 *>(at) = quint8(n); break;
    case 2: *static_cast<quint16 *>(at) = quint16(n); break;
    case 4: *static_cast<quint32 *>(at) = quint32(n); break;
    default: *static_cast<quint64 *>(at) = n; break;
    }
    return true;
}

// The memory of a string or of bytes, with the value in it.
void *heap(const pb_field_iter_t &it, const QVariant &v, Arena &arena)
{
    if (PB_LTYPE(it.type) == PB_LTYPE_STRING) {
        QByteArray u = v.toString().toUtf8();
        void *p = arena.array(size_t(u.size()) + 1, 1);
        std::memcpy(p, u.constData(), size_t(u.size()));
        wipe(u);
        return p;
    }
    const QByteArray b = QByteArray::fromHex(v.toString().toLatin1());
    pb_bytes_array_t *p = static_cast<pb_bytes_array_t *>(arena.array(PB_BYTES_ARRAY_T_ALLOCSIZE(size_t(b.size())), 1));
    p->size = pb_size_t(b.size());
    std::memcpy(p->bytes, b.constData(), size_t(b.size()));
    return p;
}

// The values of a list, or the entries of a map.
bool listed(const pb_field_iter_t &it, const QVariant &v, QVariantList *list)
{
    if (PB_LTYPE(it.type) == PB_LTYPE_SUBMESSAGE && isEntry(it.submsg_desc)) {
        const QVariantMap map = v.toMap();
        for (QVariantMap::const_iterator i = map.begin(); i != map.end(); ++i)
            list->append(QVariantMap{{entryKey, i.key()}, {entryValue, i.value()}});
        return v.type() == QVariant::Map;
    }
    *list = v.toList();
    return v.canConvert(QVariant::List);
}

bool putList(const pb_field_iter_t &it, const QVariant &v, const api_value *values, Arena &arena, QString *problem)
{
    QVariantList list;
    if (!listed(it, v, &list)) {
        *problem = QStringLiteral("no list");
        return false;
    }
    const size_t size = pointed(it) ? sizeof(void *) : it.data_size;
    char *at = static_cast<char *>(arena.array(size_t(list.size()), size));
    *static_cast<void **>(it.pField) = at;
    *static_cast<pb_size_t *>(it.pSize) = pb_size_t(list.size());
    for (const QVariant &one : list) {
        if (pointed(it))
            *reinterpret_cast<void **>(at) = heap(it, one, arena);
        else if (!put(it, at, one, values, arena, problem))
            return false;
        at += size;
    }
    return true;
}

} // namespace

QVariantMap read(const pb_msgdesc_t *fields, const void *message)
{
    QVariantMap out;
    pb_field_iter_t it;
    if (!pb_field_iter_begin_const(&it, fields, message))
        return out;
    do {
        const api_field *f = fieldOf(fields, it.tag);
        if (!f)
            continue;
        const QString name = QString::fromLatin1(f->name);
        switch (PB_HTYPE(it.type)) {
        case PB_HTYPE_REPEATED: {
            QVariantList list;
            const pb_size_t count = it.pData ? *static_cast<const pb_size_t *>(it.pSize) : 0;
            const char *at = static_cast<const char *>(it.pData);
            for (pb_size_t i = 0; i < count; ++i) {
                list.append(pointed(it) ? value(it, *reinterpret_cast<const void *const *>(at), f->values) : value(it, at, f->values));
                at += pointed(it) ? sizeof(void *) : size_t(it.data_size);
            }
            if (PB_LTYPE(it.type) == PB_LTYPE_SUBMESSAGE && isEntry(it.submsg_desc)) {
                QVariantMap map;
                for (const QVariant &entry : list)
                    map.insert(entry.toMap().value(entryKey).toString(), entry.toMap().value(entryValue));
                out.insert(name, map);
            } else {
                out.insert(name, list);
            }
            continue;
        }
        case PB_HTYPE_ONEOF:
            if (*static_cast<const pb_size_t *>(it.pSize) != it.tag)
                continue;
            break;
        case PB_HTYPE_OPTIONAL:
            // A message, or a value that may be missing; the other values are
            // there always.
            if (it.pSize && PB_ATYPE(it.type) == PB_ATYPE_STATIC && !*static_cast<const bool *>(it.pSize))
                continue;
            break;
        default:
            break;
        }
        if (it.pData)
            out.insert(name, value(it, it.pData, f->values));
        else
            out.insert(name, QString()); // an empty string, or no bytes
    } while (pb_field_iter_next(&it));
    return out;
}

bool write(const pb_msgdesc_t *fields, void *message, const QVariantMap &map, Arena &arena, QString *problem)
{
    int taken = 0;
    pb_field_iter_t it;
    if (pb_field_iter_begin(&it, fields, message)) {
        do {
            const api_field *f = fieldOf(fields, it.tag);
            const QVariantMap::const_iterator given = f ? map.constFind(QString::fromLatin1(f->name)) : map.constEnd();
            if (given == map.constEnd())
                continue;
            ++taken;
            if (!given->isValid())
                continue;
            bool ok = true;
            const pb_type_t rule = PB_HTYPE(it.type);
            if (rule == PB_HTYPE_ONEOF)
                *static_cast<pb_size_t *>(it.pSize) = it.tag;
            else if (rule == PB_HTYPE_OPTIONAL && it.pSize && PB_ATYPE(it.type) == PB_ATYPE_STATIC)
                *static_cast<bool *>(it.pSize) = true;
            if (rule == PB_HTYPE_REPEATED)
                ok = putList(it, *given, f->values, arena, problem);
            else if (PB_ATYPE(it.type) == PB_ATYPE_POINTER)
                *static_cast<void **>(it.pField) = heap(it, *given, arena);
            else
                ok = put(it, it.pField, *given, f->values, arena, problem);
            if (!ok) {
                *problem = given.key() + QLatin1Char('.') + *problem;
                return false;
            }
        } while (pb_field_iter_next(&it));
    }
    if (taken == map.size())
        return true;
    QStringList unknown = map.keys();
    for (const api_field *f = namesOf(fields); f && f->name; ++f)
        unknown.removeAll(QString::fromLatin1(f->name));
    *problem = QStringLiteral("no field ") + unknown.join(QStringLiteral(", "));
    return false;
}

} // namespace Api
