// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "bugs.h"

#include "errors.h"

#include <QJsonArray>
#include <QJsonDocument>
#include <QNetworkReply>
#include <QNetworkRequest>
#include <QUrl>

Bugs::Bugs(QObject *parent) : QObject(parent) {}

Bugs::~Bugs() = default;

Engine *Bugs::engine()
{
    Failure failure;
    Engine *e = Engine::tools(&failure);
    if (!e)
        Errors::log(QStringLiteral("bug: no engine: %1 %2").arg(failure.message, failure.details));
    return e;
}

QString Bugs::report() const
{
    return m_report;
}

QString Bugs::take(const Api::Response &answer)
{
    if (answer->which_result != cbb_api_v1_Response_engine_bug_tag)
        return QString();
    const cbb_api_v1_EngineBugResult &b = answer->result.engine_bug;
    const QString action = Api::text(b.action);
    if (action == QStringLiteral("ask") && !Api::text(b.report).isEmpty()) {
        m_report = Api::text(b.report);
        m_offerAlways = b.offer_always;
        m_fixedIn = Api::text(b.fixed_in);
        emit changed();
    }
    return Api::text(b.report).isEmpty() ? QString() : action;
}

QString Bugs::file(const QJsonObject &input)
{
    Engine *e = engine();
    if (!e)
        return QString();
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_engine_bug_report_tag);
    cbb_api_v1_EngineBugReport &b = r.op.engine_bug_report;
    const auto text = [&](const char *key) { return a.str(input.value(QLatin1String(key)).toString()); };
    b.kind = text("kind");
    b.has_error = true;
    b.error.code = text("name");
    b.error.message = text("message");
    b.error.details = text("details");
    b.app = a.str(QStringLiteral("aurora"));
    b.model = text("model");
    b.arch = text("arch");
    const auto list = [&](const char *key, pb_size_t *count) {
        const QJsonArray v = input.value(QLatin1String(key)).toArray();
        *count = pb_size_t(v.size());
        auto **out = static_cast<char **>(a.array(size_t(v.size()), sizeof(char *)));
        for (int i = 0; i < v.size(); ++i)
            out[i] = a.str(v.at(i).toString());
        return out;
    };
    b.log = list("log", &b.log_count);
    b.names = list("names", &b.names_count);
    Api::Response answer(cbb_api_v1_Response_fields);
    Failure failure;
    if (!e->call(r, answer, &failure)) {
        Errors::log(QStringLiteral("bug: no report: %1 %2").arg(failure.message, failure.details));
        return QString();
    }
    const QString action = take(answer);
    // Allowed always: the engine queued it.
    if (action == QStringLiteral("send"))
        send();
    return action;
}

void Bugs::answer(bool allow, bool always)
{
    Engine *e = engine();
    if (!e)
        return;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_engine_bug_answer_tag);
    r.op.engine_bug_answer.allow = allow;
    r.op.engine_bug_answer.always = always;
    Api::Response answer(cbb_api_v1_Response_fields);
    Failure failure;
    if (!e->call(r, answer, &failure))
        Errors::log(QStringLiteral("bug: the answer did not keep: %1 %2").arg(failure.message, failure.details));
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
    Engine *e = engine();
    if (!e)
        return;
    cbb_api_v1_Request outbox = Api::request(cbb_api_v1_Request_host_bug_outbox_tag);
    Api::Response answer(cbb_api_v1_Response_fields);
    Failure failure;
    if (!e->call(outbox, answer, &failure)) {
        Errors::log(QStringLiteral("bug: no outbox: %1 %2").arg(failure.message, failure.details));
        return;
    }
    const cbb_api_v1_HostBugOutboxResult &out = answer->result.host_bug_outbox;
    for (pb_size_t i = 0; i < out.posts_count; ++i) {
        const QString fingerprint = Api::text(out.posts[i].fingerprint);
        QNetworkRequest req(QUrl(Api::text(out.posts[i].url)));
        req.setHeader(QNetworkRequest::ContentTypeHeader, QStringLiteral("application/json"));
        QNetworkReply *reply = m_net.post(req, Api::bytes(out.posts[i].body));
        connect(reply, &QNetworkReply::finished, this, [this, reply, fingerprint]() {
            reply->deleteLater();
            const bool ok = reply->error() == QNetworkReply::NoError && reply->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt() == 200;
            const QString fixed = ok ? QJsonDocument::fromJson(reply->read(4096)).object().value(QStringLiteral("fixed_in")).toString() : QString();
            if (!ok)
                Errors::log(QStringLiteral("bug: the report did not go, it waits: %1").arg(reply->errorString()));
            Engine *en = engine();
            if (!en)
                return;
            Api::Arena a;
            cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_host_bug_sent_tag);
            r.op.host_bug_sent.fingerprint = a.str(fingerprint);
            r.op.host_bug_sent.ok = ok;
            r.op.host_bug_sent.fixed_in = a.str(fixed);
            Api::Response sent(cbb_api_v1_Response_fields);
            Failure failure;
            en->call(r, sent, &failure);
        });
    }
    // One that waits for the person's answer since the last time.
    if (m_report.isEmpty() && !Errors::showDetails()) {
        cbb_api_v1_Request bug = Api::request(cbb_api_v1_Request_engine_bug_tag);
        Api::Response waiting(cbb_api_v1_Response_fields);
        if (e->call(bug, waiting, &failure))
            take(waiting);
    }
}
