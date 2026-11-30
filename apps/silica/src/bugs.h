// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Bug reports (docs/api.md, "Bug reports"): the app files a break with the
// engine (on an engine of no group of its own), which builds, filters and
// seals the report and keeps what was sent and what the person allowed in
// its folder; one report waits for the person's answer. The engine posts
// nothing itself: this class posts to bug.cbb.tools what it hands out, and
// holds the report the app asks about in release mode.
#pragma once

#include "engine.h"

#include <QJsonObject>
#include <QNetworkAccessManager>
#include <QObject>
#include <QString>
#include <QStringList>

class Bugs : public QObject
{
    Q_OBJECT
    // The app asks "Oops, something broke" while asking is true.
    Q_PROPERTY(bool asking READ asking NOTIFY changed)
    // Whether the question offers "Always allow": after the user allowed twice.
    Q_PROPERTY(bool offerAlways READ offerAlways NOTIFY changed)
    // The version the server said fixes this break, empty when none.
    Q_PROPERTY(QString fixedIn READ fixedIn NOTIFY changed)
    // The report as it would go, for "Technical details".
    Q_PROPERTY(QString report READ report NOTIFY changed)

public:
    explicit Bugs(QObject *parent = nullptr);
    ~Bugs() override;

    bool asking() const { return !m_report.isEmpty(); }
    bool offerAlways() const { return m_offerAlways; }
    QString fixedIn() const { return m_fixedIn; }
    QString report() const;

    // Files the report of a break: input has kind ("panic" or "error"),
    // name, message, details, model, arch, log (lines) and names. Returns
    // the engine's action, ask (asking turns true), send (it goes without
    // asking) or skip; empty when none waits, or the engine refused the
    // input, which goes to the log.
    QString file(const QJsonObject &input);

    // The user allowed the report asked about, and maybe always.
    Q_INVOKABLE void allow(bool always);
    // The user cancelled it: nothing goes.
    Q_INVOKABLE void cancel();
    // Posts the reports the engine hands out (the allowed ones and those
    // that wait to go again), and asks about one that waits, as at start.
    void send();

signals:
    void changed();

private:
    // The process's engine of no group the reports go through.
    Engine *engine();
    // Takes the report of an engine.bug answer: asking when it says ask.
    QString take(const Api::Response &answer);
    void answer(bool allow, bool always);

    // The report asked about, whether "Always allow" shows, the fixing version.
    QString m_report;
    bool m_offerAlways = false;
    QString m_fixedIn;
    QNetworkAccessManager m_net;
};
