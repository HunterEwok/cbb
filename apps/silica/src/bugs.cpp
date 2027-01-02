// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "bugs.h"

#include "errors.h"

#include <QJsonDocument>
#include <QJsonObject>
#include <QNetworkReply>
#include <QNetworkRequest>
#include <QUrl>

Bugs::Bugs(QObject *parent) : QObject(parent) {}

Bugs::~Bugs() = default;

QVariantMap Bugs::ask(const char *op, const QVariantMap &args, const char *what)
{
    // The process's engine of no group.
    Failure failure;
    Engine *e = Engine::tools(&failure);
    const QVariantMap r = e ? e->call(QVariantMap{{QString::fromLatin1(op), args}}, QStringLiteral("bug: ") + QString::fromLatin1(what), &failure) : QVariantMap();
    if (failure.isNull())
        return r;
    Errors::log(QStringLiteral("bug: %1: %2 %3").arg(QString::fromLatin1(what), failure.message, failure.details));
    return QVariantMap();
}

QString Bugs::report() const
{
    return m_report;
}

QString Bugs::take(const QVariantMap &answer)
{
    const QVariantMap b = answer.value(QStringLiteral("engineBug")).toMap();
    const QString action = b.value(QStringLiteral("action")).toString(), report = b.value(QStringLiteral("report")).toString();
    if (action == QStringLiteral("ask") && !report.isEmpty()) {
        m_report = report;
        m_offerAlways = b.value(QStringLiteral("offerAlways")).toBool();
        m_fixedIn = b.value(QStringLiteral("fixedIn")).toString();
        emit changed();
    }
    return report.isEmpty() ? QString() : action;
}

QString Bugs::file(const QVariantMap &report)
{
    QVariantMap r = report;
    r.insert(QStringLiteral("app"), QStringLiteral("aurora"));
    const QString action = take(ask("engineBugReport", r, "no report"));
    // Allowed always: the engine queued it.
    if (action == QStringLiteral("send"))
        send();
    return action;
}

void Bugs::answer(bool allow, bool always)
{
    ask("engineBugAnswer", QVariantMap{{QStringLiteral("allow"), allow}, {QStringLiteral("always"), always}}, "the answer did not keep");
}

void Bugs::allow(bool always)
{
    if (m_report.isEmpty())
        return;
    m_report.clear();
    emit changed();
    answer(true, always);
    send();
}

void Bugs::cancel()
{
    if (m_report.isEmpty())
        return;
    m_report.clear();
    emit changed();
    answer(false, false);
}

void Bugs::send()
{
    const QVariantMap outbox = ask("hostBugOutbox", QVariantMap(), "no outbox").value(QStringLiteral("hostBugOutbox")).toMap();
    for (const QVariant &p : outbox.value(QStringLiteral("posts")).toList()) {
        const QVariantMap post = p.toMap();
        const QString fingerprint = post.value(QStringLiteral("fingerprint")).toString();
        QNetworkRequest req(QUrl(post.value(QStringLiteral("url")).toString()));
        req.setHeader(QNetworkRequest::ContentTypeHeader, QStringLiteral("application/json"));
        QNetworkReply *reply = m_net.post(req, QByteArray::fromHex(post.value(QStringLiteral("body")).toString().toLatin1()));
        connect(reply, &QNetworkReply::finished, this, [this, reply, fingerprint]() {
            reply->deleteLater();
            const bool ok = reply->error() == QNetworkReply::NoError && reply->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt() == 200;
            const QString fixed = ok ? QJsonDocument::fromJson(reply->read(4096)).object().value(QStringLiteral("fixed_in")).toString() : QString();
            if (!ok)
                Errors::log(QStringLiteral("bug: the report did not go, it waits: %1").arg(reply->errorString()));
            ask("hostBugSent", QVariantMap{{QStringLiteral("fingerprint"), fingerprint}, {QStringLiteral("ok"), ok}, {QStringLiteral("fixedIn"), fixed}}, "not marked as sent");
        });
    }
    // One that waits for the person's answer since the last time.
    if (m_report.isEmpty() && !Errors::showDetails())
        take(ask("engineBug", QVariantMap(), "no report that waits"));
}
