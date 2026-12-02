// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "invite.h"

#include <QCoreApplication>
#include <QDateTime>
#include <QImage>

namespace {

// The longest side of a camera frame the QR reader gets.
const int maxFrameSide = 1024;

} // namespace

Invite::Invite(Member *member, QObject *parent) : QObject(parent), m_member(member)
{
    connect(&m_process, &Process::state, this, &Invite::onState);
    connect(&m_process, &Process::refused, this, [this](const Failure &f, bool pinNeeded) {
        if (pinNeeded) {
            // The page stays as it is while the PIN is asked.
            if (!m_answering)
                setState(QStringLiteral("idle"));
            emit this->pinNeeded(m_answering);
            return;
        }
        fail(f);
    });
}

Invite::~Invite()
{
    close();
}

void Invite::open(int seconds)
{
    close();
    m_error.clear();
    m_joined.clear();
    m_answering = false;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
    r.op.process_open.which_kind = cbb_api_v1_ProcessOpen_invite_tag;
    r.op.process_open.kind.invite.expires_s = uint32_t(qMax(0, seconds));
    // The invitation's kind of device stays the default, a computer.
    setState(QStringLiteral("opening"));
    m_process.open(m_member->engine(), r, true);
}

void Invite::onState(const cbb_api_v1_ProcessState &st)
{
    switch (st.which_state) {
    case cbb_api_v1_ProcessState_show_code_tag: {
        const cbb_api_v1_ProcessState_ShowCode &c = st.state.show_code;
        m_text = Api::text(c.invite);
        m_modules.clear();
        for (pb_size_t i = 0; i < c.modules_count; ++i)
            m_modules.append(Api::text(c.modules[i]));
        m_expiresMs = double(c.expires_ms);
        Errors::log(QStringLiteral("invite: open until %1").arg(QDateTime::fromMSecsSinceEpoch(qint64(c.expires_ms)).toString(Qt::ISODate)));
        return setState(QStringLiteral("open"));
    }
    case cbb_api_v1_ProcessState_confirm_tag: {
        const cbb_api_v1_ProcessState_Confirm &c = st.state.confirm;
        m_joiningName = Api::text(c.name);
        m_joiningOs = Api::text(c.os);
        m_fingerprint = Api::text(c.fingerprint);
        m_askedVersion = st.version;
        return setState(QStringLiteral("joining"));
    }
    case cbb_api_v1_ProcessState_done_tag: {
        const cbb_api_v1_ProcessState_Done &d = st.state.done;
        m_joined = d.has_device ? Api::text(d.device.name) : QString();
        Errors::log(QStringLiteral("invite: %1 joined").arg(d.has_device ? Api::hex(d.device.id) : QString()));
        close();
        return setState(QStringLiteral("done"));
    }
    case cbb_api_v1_ProcessState_failed_tag:
        if (st.state.failed.retry)
            return setState(m_text.isEmpty() ? QStringLiteral("opening") : QStringLiteral("open"));
        return fail(st.state.failed.has_error
                        ? Api::failure(st.state.failed.error)
                        : Failure{QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("invite: failed with no error")});
    case cbb_api_v1_ProcessState_closed_tag:
        close();
        return setState(QStringLiteral("idle"));
    default:
        return;
    }
}

void Invite::answer(bool yes)
{
    if (!m_process.active())
        return;
    m_answering = yes;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
    r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_confirm_tag;
    r.op.process_answer.answer.confirm = yes;
    // The version of the question asked, so that a late answer never
    // answers the next device's.
    r.op.process_answer.version = m_askedVersion;
    // Yes signs the device's record with the admin key.
    m_process.answer(r, yes);
}

void Invite::cancel()
{
    close();
    m_error.clear();
    m_joined.clear();
    setState(QStringLiteral("idle"));
}

void Invite::fail(const Failure &f)
{
    close();
    m_error = Errors::shown(f);
    setState(QStringLiteral("failed"));
}

void Invite::close()
{
    m_process.close();
    m_text.clear();
    m_modules.clear();
    m_joiningName.clear();
    m_joiningOs.clear();
    m_fingerprint.clear();
}

void Invite::setState(const QString &state)
{
    m_state = state;
    emit changed();
}

QVariantMap Invite::read(const QString &text) const
{
    const EngineRef engine = m_member->engine();
    Failure failure;
    if (!engine) {
        failure = {QCoreApplication::translate("Errors", "The phone has no key yet."), QStringLiteral("invite: no engine")};
        return {{QStringLiteral("error"), Errors::shown(failure)}};
    }
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_read_invite_tag);
    r.op.process_read_invite.invite = a.str(text.trimmed());
    Api::Response answer(cbb_api_v1_Response_fields);
    if (!engine->call(r, answer, &failure)) {
        // The engine's words are English; this one the app says in the
        // user's language.
        if (failure.details.startsWith(QStringLiteral("engine: join/not_invite ")))
            failure.message = QCoreApplication::translate("Errors", "This is not a CBB invitation.");
        return {{QStringLiteral("error"), Errors::shown(failure)}};
    }
    // An invitation carries no expiry: the hub refuses one whose time is over.
    if (!answer->result.process_read_invite.phone)
        return {{QStringLiteral("error"), Errors::shown({QCoreApplication::translate("Errors", "This invitation is for another kind of device. Ask for one for this phone."),
                                                          QStringLiteral("invite: the invitation is not a phone's")})}};
    return {{QStringLiteral("phone"), true}};
}

QString Invite::scan(const QVariant &frame) const
{
    const EngineRef engine = m_member->engine();
    QImage img = frame.value<QImage>();
    if (img.isNull() || !engine)
        return QString();
    if (img.width() > maxFrameSide || img.height() > maxFrameSide)
        img = img.scaled(maxFrameSide, maxFrameSide, Qt::KeepAspectRatio, Qt::FastTransformation);
    img = img.convertToFormat(QImage::Format_Grayscale8);
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_host_qr_read_tag);
    r.op.host_qr_read.gray = a.bytes(QByteArray(reinterpret_cast<const char *>(img.constBits()), img.bytesPerLine() * img.height()));
    r.op.host_qr_read.width = uint32_t(img.width());
    r.op.host_qr_read.height = uint32_t(img.height());
    r.op.host_qr_read.stride = uint32_t(img.bytesPerLine());
    Api::Response answer(cbb_api_v1_Response_fields);
    Failure failure;
    if (!engine->call(r, answer, &failure))
        return QString();
    const cbb_api_v1_HostQrReadResult &read = answer->result.host_qr_read;
    for (pb_size_t i = 0; i < read.texts_count; ++i) {
        const QString t = Api::text(read.texts[i]).trimmed();
        if (t.startsWith(QStringLiteral("cbb://join#")))
            return t;
    }
    return QString();
}
