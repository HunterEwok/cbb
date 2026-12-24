// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Pairing in a group of 0.6 (docs/apps.md, "Screens"; docs/protocol.md,
// section 6), as processes of the engine (docs/api.md,
// "Processes"). PairWindow: an admin phone opens its home window
// (add_device), shows its QR code and six digits, and the engine announces
// it by mDNS; a dialing device proves the digits, and nobody is asked.
// Joiner: a phone without a group joins (join), the engine finding the
// window announced on the local network and proving the six digits the person typed from
// its screen, or dialing the QR code's text the person pasted; the group
// then runs in the engine.
#pragma once

#include "engine.h"

class PairWindow : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString state READ state NOTIFY changed)
    Q_PROPERTY(QString qr READ qr NOTIFY changed)
    Q_PROPERTY(QStringList modules READ modules NOTIFY changed)
    Q_PROPERTY(QString digits READ digits NOTIFY changed)
    Q_PROPERTY(QString joined READ joined NOTIFY changed)
    Q_PROPERTY(QString error READ error NOTIFY changed)

public:
    explicit PairWindow(QObject *parent = nullptr);
    ~PairWindow() override;

    // idle, preparing (finding the admin key), open, joining (a device
    // pairs), done (a device joined; the window is closed), closed (its
    // time is up, or three wrong codes: error) or failed.
    QString state() const { return m_state; }
    QString qr() const { return m_qr; }
    // The QR code's rows, '1' for a dark module.
    QStringList modules() const { return m_modules; }
    // The six digits to show beside the QR code.
    QString digits() const { return m_digits; }
    // The name of the last device that joined.
    QString joined() const { return m_joined; }
    QString error() const { return m_error; }

    // Opens the window on engine, whose member port listens; key is
    // what signs the device that joins.
    void open(const EngineRef &engine, EngineThread::Key key);
    // Closes it, or forgets how the last one ended.
    Q_INVOKABLE void close();
    void fail(const Failure &f);

signals:
    void changed();
    // A device joined; the app looks at its devices again.
    void admitted();
    // The admin key waits for its PIN; the app asks and opens again.
    void pinNeeded();

private:
    void onState(const cbb_api_v1_ProcessState &st);
    void free();
    void setState(const QString &state);

    Process m_process;
    QString m_state = QStringLiteral("idle");
    QString m_qr;
    QStringList m_modules;
    QString m_digits;
    QString m_joined;
    QString m_error;
};

class Joiner : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString state READ state NOTIFY changed)
    Q_PROPERTY(QString memberName READ memberName NOTIFY changed)
    Q_PROPERTY(QString error READ error NOTIFY changed)

public:
    explicit Joiner(QObject *parent = nullptr);
    ~Joiner() override;

    // idle, dialing, done or failed.
    QString state() const { return m_state; }
    // The member that let the phone in, once done.
    QString memberName() const { return m_memberName; }
    QString error() const { return m_error; }

    // Joins on engine as the phone named name: qr is a window's QR code
    // text, or empty to find the one window announced on the local network and prove
    // digits, the six the person typed from its screen.
    void start(const EngineRef &engine, const QString &qr, const QString &digits, const QString &name);
    Q_INVOKABLE void stop();
    void fail(const Failure &f);

signals:
    void changed();
    // The phone joined the group; the engine runs it.
    void joined();

private:
    void onState(const cbb_api_v1_ProcessState &st);
    void setState(const QString &state);

    Process m_process;
    QString m_state = QStringLiteral("idle");
    QString m_memberName;
    QString m_error;
};
