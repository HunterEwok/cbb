// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "join.h"

#include <QCoreApplication>

Join::Join(QObject *parent) : QObject(parent)
{
    connect(&m_process, &Process::state, this, &Join::onState);
    connect(&m_process, &Process::refused, this, [this](const Failure &f, bool) { fail(f); });
}

Join::~Join()
{
    m_process.close();
}

void Join::startInvite(const EngineRef &engine, const QString &invite, const QString &name)
{
    m_error.clear();
    m_fingerprint.clear();
    m_answered = false;
    m_invite = invite.trimmed();
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
    r.op.process_open.which_kind = cbb_api_v1_ProcessOpen_join_tag;
    cbb_api_v1_ProcessOpen_Join &j = r.op.process_open.kind.join;
    j.which_code = cbb_api_v1_ProcessOpen_Join_invite_tag;
    j.code.invite = a.str(m_invite);
    j.name = a.str(name);
    // The person accepted the invitation, and with it the group's server.
    j.consent = true;
    Errors::log(QStringLiteral("join: dialing the server of the invitation"));
    setState(QStringLiteral("dialing"));
    m_process.open(engine, r);
}

void Join::onState(const cbb_api_v1_ProcessState &st)
{
    switch (st.which_state) {
    case cbb_api_v1_ProcessState_show_fingerprint_tag:
        m_fingerprint = Api::text(st.state.show_fingerprint.fingerprint);
        return setState(m_answered ? QStringLiteral("joining") : QStringLiteral("dialing"));
    case cbb_api_v1_ProcessState_connecting_tag:
    case cbb_api_v1_ProcessState_confirm_tag:
    case cbb_api_v1_ProcessState_sent_to_root_tag:
        // The server answered.
        m_answered = true;
        return setState(QStringLiteral("joining"));
    case cbb_api_v1_ProcessState_done_tag: {
        const cbb_api_v1_ProcessState_Done &d = st.state.done;
        Errors::log(QStringLiteral("join: joined %1 as %2 by an invitation")
                        .arg(Api::text(d.group).left(16), d.has_device ? Api::hex(d.device.id) : QString()));
        setState(QStringLiteral("joined"));
        emit joined();
        return;
    }
    case cbb_api_v1_ProcessState_failed_tag: {
        if (st.state.failed.retry)
            return;
        const Failure f = st.state.failed.has_error
            ? Api::failure(st.state.failed.error)
            : Failure{QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("join: failed with no error")};
        if (!m_answered)
            return fail({QCoreApplication::translate("Errors", "The group's server did not answer. Check that the invitation is still valid and that this device is online, then try again."),
                         f.details});
        return fail(f);
    }
    case cbb_api_v1_ProcessState_closed_tag:
        return fail({QCoreApplication::translate("Errors", "The group's server did not answer. Check that the invitation is still valid and that this device is online, then try again."),
                     QStringLiteral("join: closed: %1").arg(Api::text(st.state.closed.reason))});
    default:
        return;
    }
}

void Join::stop()
{
    m_process.close();
    m_error.clear();
    setState(QStringLiteral("idle"));
}

void Join::fail(const Failure &f)
{
    m_process.close();
    m_error = Errors::shown(f);
    setState(QStringLiteral("failed"));
}

void Join::setState(const QString &state)
{
    m_state = state;
    emit changed();
}
