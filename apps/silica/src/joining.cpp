// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "joining.h"

#include <QMetaEnum>

namespace {

Failure broken(const char *code, const char *english)
{
    Api::Arena a;
    cbb_api_v1_Error e = cbb_api_v1_Error_init_zero;
    e.kind = cbb_api_v1_Error_Kind_FAILED;
    e.code = a.str(QString::fromLatin1(code));
    e.message = a.str(QString::fromLatin1(english));
    return Api::failure(e);
}

QString kindOf(cbb_api_v1_DeviceKind kind)
{
    switch (kind) {
    case cbb_api_v1_DeviceKind_COMPUTER: return QStringLiteral("computer");
    case cbb_api_v1_DeviceKind_PHONE: return QStringLiteral("phone");
    case cbb_api_v1_DeviceKind_WATCH: return QStringLiteral("watch");
    case cbb_api_v1_DeviceKind_SMALL: return QStringLiteral("board");
    default: return QString();
    }
}

} // namespace

Joining::Joining(QObject *parent) : QObject(parent)
{
    connect(&m_process, &Process::state, this, &Joining::onState);
    connect(&m_process, &Process::refused, this, [this](const Failure &f, bool pinNeeded) {
        if (m_step != Adds)
            return end(f);
        // The yes did not reach the engine.
        refused(f);
        if (pinNeeded)
            emit this->pinNeeded();
    });
}

QString Joining::stepName() const
{
    return QString::fromLatin1(QMetaEnum::fromType<Step>().valueToKey(m_step)).toLower();
}

void Joining::begin(const EngineRef &engine, bool adds, const QString &text)
{
    const QString code = text.trimmed();
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
    cbb_api_v1_ProcessOpen &o = r.op.process_open;
    if (adds) {
        o.which_kind = cbb_api_v1_ProcessOpen_add_device_tag;
        if (code.contains(QLatin1String("://")))
            o.kind.add_device.joiner = a.str(code);
        else if (!code.isEmpty())
            o.kind.add_device.digits = a.str(code);
    } else {
        o.which_kind = cbb_api_v1_ProcessOpen_join_tag;
        if (code.isEmpty()) {
            o.kind.join.which_code = cbb_api_v1_ProcessOpen_Join_own_code_tag;
        } else {
            o.kind.join.which_code = cbb_api_v1_ProcessOpen_Join_qr_tag;
            o.kind.join.code.qr = a.str(code);
        }
    }
    m_adds = adds;
    set(Begins);
    m_process.replace(engine, r);
}

void Joining::newDigits()
{
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
    r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_digits_tag;
    r.op.process_answer.answer.digits = true;
    m_process.answer(r);
}

void Joining::confirm()
{
    if (m_step != Asks)
        return;
    set(Adds);
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
    r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_confirm_tag;
    r.op.process_answer.answer.confirm = true;
    m_process.answer(r, EngineThread::Key::Owner);
}

void Joining::refused(const Failure &f)
{
    set(Asks, Errors::shown(f));
}

void Joining::stop()
{
    if (m_step == Asks) {
        cbb_api_v1_Request no = Api::request(cbb_api_v1_Request_process_answer_tag);
        no.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_confirm_tag;
        no.op.process_answer.answer.confirm = false;
        m_process.close(no);
    } else {
        m_process.close();
    }
    m_name.clear();
    set(Idle);
}

void Joining::onState(const cbb_api_v1_ProcessState &st)
{
    switch (st.which_state) {
    case cbb_api_v1_ProcessState_show_code_tag: {
        const cbb_api_v1_ProcessState_ShowCode &c = st.state.show_code;
        QStringList modules;
        for (pb_size_t i = 0; i < c.modules_count; ++i)
            modules.append(Api::text(c.modules[i]));
        m_step = Shows;
        m_error = c.has_digits_error ? Errors::shown(Api::failure(c.digits_error)) : QString();
        m_qr = Api::text(c.qr);
        m_digits = Api::text(c.digits);
        m_modules = modules;
        emit changed();
        return;
    }
    case cbb_api_v1_ProcessState_starting_tag:
        return set(Looks);
    case cbb_api_v1_ProcessState_connecting_tag:
        m_name = Api::text(st.state.connecting.name);
        return set(m_name.isEmpty() ? Looks : Adds);
    case cbb_api_v1_ProcessState_confirm_tag:
        m_name = Api::text(st.state.confirm.name);
        m_kind = kindOf(st.state.confirm.kind);
        m_store = Api::keyPlace(st.state.confirm.key);
        return set(Asks);
    case cbb_api_v1_ProcessState_sent_to_root_tag:
        return set(Waits);
    case cbb_api_v1_ProcessState_done_tag: {
        const cbb_api_v1_ProcessState_Done &d = st.state.done;
        m_name = d.has_device ? Api::text(d.device.name) : QString();
        Errors::log(QStringLiteral("joining: %1 is in the group").arg(d.has_device ? Api::hex(d.device.id) : QString()));
        set(Done);
        if (m_adds)
            emit added();
        else
            emit joined();
        return;
    }
    case cbb_api_v1_ProcessState_failed_tag: {
        const cbb_api_v1_ProcessState_Failed &f = st.state.failed;
        const Failure why = f.has_error ? Api::failure(f.error) : broken("engine/bug", "the engine gave no reason");
        if (f.retry)
            return set(Failed, Errors::shown(why));
        return end(why);
    }
    case cbb_api_v1_ProcessState_closed_tag:
        return end(broken("process/closed", "another program took its place"));
    default:
        return;
    }
}

void Joining::end(const Failure &f)
{
    m_process.close();
    set(Over, Errors::shown(f));
}

// The code and the digits belong to the step that shows them.
void Joining::set(Step step, const QString &error)
{
    m_step = step;
    m_error = error;
    m_qr.clear();
    m_modules.clear();
    m_digits.clear();
    emit changed();
}
