// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "bugs.h"

#include "errors.h"

#include <QCoreApplication>
#include <QDateTime>
#include <QDir>
#include <QJsonArray>
#include <QJsonDocument>
#include <QNetworkReply>
#include <QNetworkRequest>
#include <QSettings>
#include <QStandardPaths>
#include <QUrl>

namespace {

const char stateKey[] = "bug/state";
const char url[] = "https://bug.cbb.tools/";

uint64_t nowMs()
{
    return uint64_t(QDateTime::currentMSecsSinceEpoch());
}

} // namespace

Bugs::Bugs(QObject *parent) : QObject(parent) {}

Bugs::~Bugs()
{
    delete m_engine;
}

Engine *Bugs::engine()
{
    if (m_engine)
        return m_engine;
    const QString dir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation) + QStringLiteral("/engine-tools");
    QDir().mkpath(dir);
    Engine::Config cfg;
    cfg.dir = dir;
    cfg.name = QStringLiteral("tools");
    cfg.os = QStringLiteral("aurora");
    cfg.version = QCoreApplication::applicationVersion();
    Failure failure;
    m_engine = Engine::open(cfg, &failure);
    if (!m_engine)
        Errors::log(QStringLiteral("bug: no engine: %1 %2").arg(failure.message, failure.details));
    return m_engine;
}

QByteArray Bugs::state() const
{
    return QSettings().value(QLatin1String(stateKey)).toByteArray();
}

void Bugs::keep(const Api::Response &answer)
{
    if (answer->which_result != cbb_api_v1_Response_host_bug_tag)
        return;
    const QByteArray s = Api::bytes(answer->result.host_bug.state);
    if (!s.isEmpty())
        QSettings().setValue(QLatin1String(stateKey), s);
}

bool Bugs::offerAlways() const
{
    return m_offer.value(QStringLiteral("offer_always")).toBool();
}

QString Bugs::fixedIn() const
{
    return m_offer.value(QStringLiteral("fixed_in")).toString();
}

QString Bugs::report() const
{
    return QString::fromUtf8(QJsonDocument::fromJson(m_offer.value(QStringLiteral("report")).toString().toUtf8()).toJson(QJsonDocument::Indented));
}

QString Bugs::offer(const QJsonObject &input)
{
    Engine *e = engine();
    if (!e)
        return QString();
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_host_bug_report_tag);
    cbb_api_v1_HostBugReport &b = r.op.host_bug_report;
    const auto text = [&](const char *key) { return a.str(input.value(QLatin1String(key)).toString()); };
    b.kind = text("kind");
    b.has_error = true;
    b.error.code = text("name");
    b.error.message = text("message");
    b.error.details = text("details");
    b.app = text("app");
    b.version = text("version");
    b.os = text("os");
    b.os_version = text("os_version");
    b.model = text("model");
    b.arch = text("arch");
    QStringList log;
    for (const QJsonValue &l : input.value(QStringLiteral("log")).toArray())
        log << l.toString();
    b.log = a.str(log.join(QLatin1Char('\n')));
    const QJsonArray names = input.value(QStringLiteral("names")).toArray();
    b.names_count = pb_size_t(names.size());
    b.names = static_cast<char **>(a.array(size_t(names.size()), sizeof(char *)));
    for (int i = 0; i < names.size(); ++i)
        b.names[i] = a.str(names.at(i).toString());
    b.now_ms = nowMs();
    b.state = a.bytes(state());
    Api::Response answer(cbb_api_v1_Response_fields);
    Failure failure;
    if (!e->call(r, answer, &failure)) {
        Errors::log(QStringLiteral("bug: no report: %1 %2").arg(failure.message, failure.details));
        return QString();
    }
    const cbb_api_v1_HostBugReportResult &res = answer->result.host_bug_report;
    const QString action = Api::text(res.action);
    const QString report = Api::text(res.report);
    const QString version = QJsonDocument::fromJson(report.toUtf8()).object().value(QStringLiteral("version")).toString();
    if (action == QStringLiteral("ask")) {
        m_offer = QJsonObject{
            {QStringLiteral("report"), report},
            {QStringLiteral("fingerprint"), Api::text(res.fingerprint)},
            {QStringLiteral("version"), version},
            {QStringLiteral("url"), Api::text(res.url)},
            {QStringLiteral("offer_always"), res.offer_always},
            {QStringLiteral("fixed_in"), Api::text(res.fixed_in)},
        };
        m_offerPost = Api::bytes(res.post);
        emit changed();
    } else if (action == QStringLiteral("send")) {
        send(Api::text(res.fingerprint), version, Api::bytes(res.post), Api::text(res.url));
    }
    return action;
}

void Bugs::allow(bool always)
{
    if (m_offer.isEmpty())
        return;
    const QJsonObject o = m_offer;
    const QByteArray post = m_offerPost;
    m_offer = QJsonObject();
    m_offerPost.clear();
    emit changed();
    if (Engine *e = engine()) {
        Api::Arena a;
        cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_host_bug_allow_tag);
        r.op.host_bug_allow.state = a.bytes(state());
        r.op.host_bug_allow.always = always;
        Api::Response answer(cbb_api_v1_Response_fields);
        Failure failure;
        if (e->call(r, answer, &failure))
            keep(answer);
    }
    send(o.value(QStringLiteral("fingerprint")).toString(), o.value(QStringLiteral("version")).toString(), post,
         o.value(QStringLiteral("url")).toString());
}

void Bugs::cancel()
{
    m_offer = QJsonObject();
    m_offerPost.clear();
    emit changed();
}

void Bugs::send(const QString &fingerprint, const QString &version, const QByteArray &post, const QString &to)
{
    if (post.isEmpty())
        return;
    QNetworkRequest req(QUrl(to.isEmpty() ? QString::fromLatin1(url) : to));
    req.setHeader(QNetworkRequest::ContentTypeHeader, QStringLiteral("application/json"));
    QNetworkReply *reply = m_net.post(req, post);
    connect(reply, &QNetworkReply::finished, this, [this, reply, fingerprint, version, post]() {
        reply->deleteLater();
        const bool ok = reply->error() == QNetworkReply::NoError && reply->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt() == 200;
        const QString fixed = ok ? QJsonDocument::fromJson(reply->read(4096)).object().value(QStringLiteral("fixed_in")).toString() : QString();
        if (!ok)
            Errors::log(QStringLiteral("bug: the report did not go, it waits: %1").arg(reply->errorString()));
        Engine *e = engine();
        if (!e)
            return;
        Api::Arena a;
        cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_host_bug_sent_tag);
        cbb_api_v1_HostBugSent &s = r.op.host_bug_sent;
        s.state = a.bytes(state());
        s.fingerprint = a.str(fingerprint);
        s.version = a.str(version);
        s.post = a.bytes(post);
        s.ok = ok;
        s.fixed_in = a.str(fixed);
        s.now_ms = nowMs();
        Api::Response answer(cbb_api_v1_Response_fields);
        Failure failure;
        if (e->call(r, answer, &failure))
            keep(answer);
    });
}

void Bugs::resend()
{
    Engine *e = engine();
    if (!e)
        return;
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_host_bug_pending_tag);
    r.op.host_bug_pending.state = a.bytes(state());
    r.op.host_bug_pending.now_ms = nowMs();
    Api::Response answer(cbb_api_v1_Response_fields);
    Failure failure;
    if (!e->call(r, answer, &failure))
        return;
    keep(answer);
    const cbb_api_v1_HostBugResult &res = answer->result.host_bug;
    for (pb_size_t i = 0; i < res.queue_count; ++i)
        send(Api::text(res.queue[i].fingerprint), Api::text(res.queue[i].version), Api::bytes(res.queue[i].post), QString());
}
