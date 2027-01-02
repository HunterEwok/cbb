// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The shared logic of the screens (docs/screens.md) for the app: it gets what
// the person presses and what the engine says, sends the engine what follows,
// and has the screens as they stand. The pages read a screen by its name, as
// app.screens.MV: the map of its message, with "said", why its last step did
// not work, in the app's words; undefined while it is not open.
#pragma once

#include "errors.h"

#include <QHash>
#include <QPointer>
#include <QQmlPropertyMap>
#include <QSet>
#include <QString>
#include <QVariantMap>

#include <functional>

struct cbb_screens;

class Screens : public QQmlPropertyMap
{
    Q_OBJECT

public:
    typedef std::function<void()> Done;
    // The way to the engine: done gets its Response, on this thread.
    typedef std::function<void(const QVariantMap &request, const std::function<void(const QVariantMap &)> &done)> Send;

    explicit Screens(const Send &send, QObject *parent = nullptr);
    ~Screens() override;

    // The screen as it stands; empty while it is not open.
    QVariantMap screen(const QString &name) const;
    bool isOpen(const QString &name) const { return !screen(name).isEmpty(); }
    // It opens now: nothing stands yet.
    bool opens(const QString &name) const { return m_opening.contains(name); }
    // The person did not confirm the last press on it.
    bool unconfirmed(const QString &name) const { return m_refusals.contains(name); }
    // The message of the screen's own kind, as "move" of MV.
    QVariantMap content(const QString &name, const char *kind) const;
    static QVariantMap button(const QVariantMap &screen, const QString &name);
    static bool can(const QVariantMap &screen, const QString &name);
    // How many times a defect of the logic closed the screens.
    int defects() const { return m_defects; }

    // Opens the screen that open (ScreenOpen) names. done runs once the engine
    // answered all that followed from it.
    void open(const QVariantMap &open, const Done &done = Done());
    // The press of a button, with what the person gave (ScreenPress); nothing
    // where the button is not there or cannot be pressed.
    void pressed(const QString &button, const QString &on, const QVariantMap &given, const Done &done);
    void closed(const QString &name, const Done &done);

    // An event of the engine, in the order they came; the engine stopped, and
    // it runs again.
    void heard(const QVariantMap &event);
    void engineGone();
    void engineBack();

    // The same for the pages, which do not wait. No default for given: on a
    // QQmlPropertyMap QML sees the last overload alone, which would drop it.
    Q_INVOKABLE void press(const QString &button, const QString &on, const QVariantMap &given) { pressed(button, on, given, Done()); }
    Q_INVOKABLE void close(const QString &name) { closed(name, Done()); }
    // A page that shows the screen came; the page goes, and the screen with it
    // unless another page opened it since.
    Q_INVOKABLE void came(const QVariantMap &open, QObject *page);
    Q_INVOKABLE void went(const QString &name, QObject *page);

    // Runs the work of the press of a button that the person confirms first,
    // and done of that work; refused when they did not.
    std::function<void(const QString &button, const std::function<void(const Done &)> &work, const std::function<void(const Failure &)> &refused)> confirming;
    // Why the last step of the screen did not work, empty when it did.
    std::function<QString(const QVariantMap &screen)> said;
    // Runs after a screen changed.
    std::function<void(const QVariantMap &screen)> changed;
    // Runs after a defect of the logic closed the screens (docs/screens.md, "A
    // defect of the logic"); the log has it.
    std::function<void(const Failure &why)> broke;
    // Runs after the person did not confirm a button of a screen.
    std::function<void(const QString &screen, const Failure &why)> refused;

private:
    void logicPress(const QString &button, const QString &on, const QVariantMap &given, const Done &done);
    void gives(const QVariantMap &input, const Done &done);
    void sends(const QVariantList &requests, int from, const Done &done);
    QVariantList given(const QVariantMap &input);
    QVariantMap take(const QVariantMap &input);
    void show(const QString &name);

    Send m_send;
    cbb_screens *m_logic;
    QHash<QString, QVariantMap> m_open;
    QHash<QString, Failure> m_refusals;
    QSet<QString> m_opening;
    QHash<QString, QPointer<QObject>> m_pages;
    int m_defects = 0;
};
