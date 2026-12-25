// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// A device that joins the group (docs/scenario.md, AD and JN), as the page of
// the main device and of the new one shows it: the engine's processes
// add_device and join (docs/api.md, "Processes").
#pragma once

#include "engine.h"

class Joining : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString step READ stepName NOTIFY changed)
    Q_PROPERTY(bool adds READ adds NOTIFY changed)
    Q_PROPERTY(QStringList modules READ modules NOTIFY changed)
    Q_PROPERTY(QString digits READ digits NOTIFY changed)
    Q_PROPERTY(QString name READ name NOTIFY changed)
    Q_PROPERTY(QString kind READ kind NOTIFY changed)
    Q_PROPERTY(QString store READ store NOTIFY changed)
    Q_PROPERTY(QString error READ error NOTIFY changed)

public:
    enum Step {
        // Nothing runs: nobody finds this phone.
        Idle,
        // The process opens.
        Begins,
        // This phone shows its code, and a new one its digits too.
        Shows,
        // It looks for the other device.
        Looks,
        // The person decides about the device name.
        Asks,
        // The device name gets all it needs.
        Adds,
        // The person at the main device decides.
        Waits,
        // The code was no good: the person gives another one.
        Failed,
        // It ended without a device; the person may try again.
        Over,
        // The device name is in the group.
        Done
    };
    Q_ENUM(Step)

    explicit Joining(QObject *parent = nullptr);

    Step step() const { return m_step; }
    // The step for the page: "idle", "begins" and so on.
    QString stepName() const;
    // On the main device, which adds a device to its group.
    bool adds() const { return m_adds; }
    QString qr() const { return m_qr; }
    // The QR code's rows, '1' for a dark module.
    QStringList modules() const { return m_modules; }
    // A new device's eight digits.
    QString digits() const { return m_digits; }
    // The other device.
    QString name() const { return m_name; }
    // What a new device says it is and where its key is, while the person
    // decides about it, as a device's kind and store: empty when it does not
    // say. Nothing checks it.
    QString kind() const { return m_kind; }
    QString store() const { return m_store; }
    // Why the digits are of no use, or what failed.
    QString error() const { return m_error; }

    // Begins on engine, on the main device (adds) or a new one: with the code
    // or the digits of the other device, or with a code of this phone when
    // text is empty. What runs already gives way to it.
    void begin(const EngineRef &engine, bool adds, const QString &text);
    // The person wants other digits.
    Q_INVOKABLE void newDigits();
    // The person lets the device in. When they do not confirm it, the
    // question stays.
    void confirm();
    // The person did not confirm it: why the device is not in yet.
    void refused(const Failure &f);
    // Leaves it: a device that waits for the person's yes hears no.
    Q_INVOKABLE void stop();

signals:
    void changed();
    // The other device is in the group.
    void added();
    // This phone joined the group; the engine runs it.
    void joined();
    // The owner's key waits for its PIN; the app asks, and confirms again.
    void pinNeeded();

private:
    void onState(const cbb_api_v1_ProcessState &st);
    void set(Step step, const QString &error = QString());
    void end(const Failure &f);

    Process m_process;
    Step m_step = Idle;
    bool m_adds = false;
    QString m_qr;
    QStringList m_modules;
    QString m_digits;
    QString m_name;
    QString m_kind;
    QString m_store;
    QString m_error;
};
