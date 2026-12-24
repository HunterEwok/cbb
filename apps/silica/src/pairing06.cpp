// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "pairing06.h"

#include <QCoreApplication>
#include <QHostAddress>
#include <QNetworkInterface>
#include <QStringList>

namespace {

// The phone's home addresses for the window's QR code, without a port (the
// engine adds the member port's): private IPv4, at most four.
QStringList homeAddresses()
{
    QStringList out;
    for (const QHostAddress &a : QNetworkInterface::allAddresses()) {
        bool v4 = false;
        const quint32 ip = a.toIPv4Address(&v4);
        if (!v4 || a.isLoopback())
            continue;
        if ((ip >> 24) == 10 || (ip >> 20) == (172u << 4 | 1) || (ip >> 16) == (192u << 8 | 168))
            out.append(a.toString());
        if (out.size() == 4)
            break;
    }
    return out;
}

// The error of a failed state.
Failure failureOf(const cbb_api_v1_ProcessState &st)
{
    if (st.state.failed.has_error)
        return Api::failure(st.state.failed.error);
    return {QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("process: failed with no error")};
}

} // namespace

PairWindow::PairWindow(QObject *parent) : QObject(parent)
{
    connect(&m_process, &Process::state, this, &PairWindow::onState);
    connect(&m_process, &Process::refused, this, [this](const Failure &f, bool pinNeeded) {
        if (pinNeeded) {
            free();
            setState(QStringLiteral("idle"));
            emit this->pinNeeded();
            return;
        }
        fail(f);
    });
}

PairWindow::~PairWindow()
{
    free();
}

void PairWindow::open(const EngineRef &engine, EngineThread::Key key)
{
    free();
    m_error.clear();
    m_joined.clear();
    const QStringList addrs = homeAddresses();
    if (addrs.isEmpty())
        return fail({QCoreApplication::translate("Errors", "Connect the phone to the same local network as your computers to add a device."),
                     QStringLiteral("window: no private IPv4 address")});
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
    r.op.process_open.which_kind = cbb_api_v1_ProcessOpen_add_device_tag;
    cbb_api_v1_ProcessOpen_AddDevice &d = r.op.process_open.kind.add_device;
    d.addrs_count = pb_size_t(addrs.size());
    d.addrs = static_cast<char **>(a.array(size_t(addrs.size()), sizeof(char *)));
    for (int i = 0; i < addrs.size(); ++i)
        d.addrs[i] = a.str(addrs.at(i));
    setState(QStringLiteral("preparing"));
    m_process.open(engine, r, key);
}

void PairWindow::onState(const cbb_api_v1_ProcessState &st)
{
    switch (st.which_state) {
    case cbb_api_v1_ProcessState_show_code_tag: {
        const cbb_api_v1_ProcessState_ShowCode &c = st.state.show_code;
        m_qr = Api::text(c.qr);
        m_digits = Api::text(c.digits);
        m_modules.clear();
        for (pb_size_t i = 0; i < c.modules_count; ++i)
            m_modules.append(Api::text(c.modules[i]));
        if (m_state == QStringLiteral("preparing"))
            Errors::log(QStringLiteral("window: open"));
        return setState(QStringLiteral("open"));
    }
    case cbb_api_v1_ProcessState_connecting_tag:
        m_error.clear();
        return setState(QStringLiteral("joining"));
    case cbb_api_v1_ProcessState_done_tag: {
        // One device per window: the engine closed it.
        const cbb_api_v1_ProcessState_Done &d = st.state.done;
        m_joined = d.has_device ? Api::text(d.device.name) : QString();
        m_qr.clear();
        m_modules.clear();
        m_digits.clear();
        m_error.clear();
        Errors::log(QStringLiteral("window: %1 joined").arg(d.has_device ? Api::hex(d.device.id) : QString()));
        setState(QStringLiteral("done"));
        emit admitted();
        return;
    }
    case cbb_api_v1_ProcessState_failed_tag:
        if (st.state.failed.retry) {
            // That attempt failed; the window stays open for another.
            m_error = Errors::shown(failureOf(st));
            return setState(QStringLiteral("open"));
        }
        return fail(failureOf(st));
    case cbb_api_v1_ProcessState_closed_tag:
        // Its time is up, or three wrong codes.
        m_qr.clear();
        m_modules.clear();
        m_digits.clear();
        Errors::log(QStringLiteral("window: closed: %1").arg(Api::text(st.state.closed.reason)));
        return setState(QStringLiteral("closed"));
    default:
        return;
    }
}

void PairWindow::close()
{
    free();
    m_error.clear();
    m_joined.clear();
    setState(QStringLiteral("idle"));
}

void PairWindow::fail(const Failure &f)
{
    free();
    m_error = Errors::shown(f);
    setState(QStringLiteral("failed"));
}

void PairWindow::free()
{
    m_process.close();
    m_qr.clear();
    m_modules.clear();
    m_digits.clear();
}

void PairWindow::setState(const QString &state)
{
    m_state = state;
    emit changed();
}

Joiner::Joiner(QObject *parent) : QObject(parent)
{
    connect(&m_process, &Process::state, this, &Joiner::onState);
    connect(&m_process, &Process::refused, this, [this](const Failure &f, bool) { fail(f); });
}

Joiner::~Joiner()
{
    m_process.close();
}

void Joiner::start(const EngineRef &engine, const QString &qr, const QString &digits, const QString &name)
{
    m_error.clear();
    m_memberName.clear();
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
    r.op.process_open.which_kind = cbb_api_v1_ProcessOpen_join_tag;
    cbb_api_v1_ProcessOpen_Join &j = r.op.process_open.kind.join;
    if (qr.trimmed().isEmpty()) {
        j.which_code = cbb_api_v1_ProcessOpen_Join_digits_tag;
        j.code.digits = a.str(QString(digits).remove(QLatin1Char(' ')));
    } else {
        j.which_code = cbb_api_v1_ProcessOpen_Join_qr_tag;
        j.code.qr = a.str(qr.trimmed());
    }
    j.name = a.str(name);
    Errors::log(qr.isEmpty() ? QStringLiteral("joiner: looking for a window on the local network") : QStringLiteral("joiner: dialing the window of the code"));
    setState(QStringLiteral("dialing"));
    m_process.open(engine, r);
}

void Joiner::onState(const cbb_api_v1_ProcessState &st)
{
    switch (st.which_state) {
    case cbb_api_v1_ProcessState_done_tag: {
        const cbb_api_v1_ProcessState_Done &d = st.state.done;
        m_memberName = d.has_admitted_by ? Api::text(d.admitted_by.name) : QString();
        Errors::log(QStringLiteral("joiner: joined %1 as %2").arg(Api::text(d.group).left(16), d.has_device ? Api::hex(d.device.id) : QString()));
        setState(QStringLiteral("done"));
        emit joined();
        return;
    }
    case cbb_api_v1_ProcessState_failed_tag:
        if (!st.state.failed.retry)
            fail(failureOf(st));
        return;
    case cbb_api_v1_ProcessState_closed_tag:
        return fail({QCoreApplication::translate("WindowPage", "The time to add a device is up."),
                     QStringLiteral("joiner: closed: %1").arg(Api::text(st.state.closed.reason))});
    default:
        return;
    }
}

void Joiner::stop()
{
    m_process.close();
    m_error.clear();
    setState(QStringLiteral("idle"));
}

void Joiner::fail(const Failure &f)
{
    m_process.close();
    m_error = Errors::shown(f);
    setState(QStringLiteral("failed"));
}

void Joiner::setState(const QString &state)
{
    m_state = state;
    emit changed();
}
