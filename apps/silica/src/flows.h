// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What opens the screens of the shared logic that lie over Start and Home, and
// what follows once each of them is over (docs/scenario.md): a device joins
// (AD, IN, JN, JI), a group is made (CR), it moves here (MV), this phone
// leaves it (LV), and its server (SV). What may be done on them and when is
// the shared logic's (docs/screens.md). The pages come and go by these
// properties.
#pragma once

#include "screens.h"

#include <QObject>
#include <QString>
#include <QVariantMap>

#include <functional>

class Flows : public QObject
{
    Q_OBJECT
    // Home shows, and not Start.
    Q_PROPERTY(bool home READ home NOTIFY changed)
    Q_PROPERTY(bool busy READ busy NOTIFY changed)
    // The screen of a device that joins that is open, {screen, code, request},
    // and the one that a link opens once Start showed its notice; empty for
    // none.
    Q_PROPERTY(QVariantMap joins READ joins NOTIFY changed)
    Q_PROPERTY(QVariantMap linked READ linked NOTIFY changed)
    // SV is open, with the link that opened it or none.
    Q_PROPERTY(bool server READ server NOTIFY changed)
    Q_PROPERTY(QString serverLink READ serverLink NOTIFY changed)
    // The group was just made here: "+" is highlighted until its first press
    // or until the app closes, and never again (CR6).
    Q_PROPERTY(bool highlightAdd READ highlightAdd NOTIFY changed)
    // CR is open, and the recovery key of the group being made, shown once
    // until the person is done with it. The same of MV.
    Q_PROPERTY(bool creates READ creates NOTIFY changed)
    Q_PROPERTY(QVariantMap newKey READ newKey NOTIFY changed)
    Q_PROPERTY(bool moves READ moves NOTIFY changed)
    Q_PROPERTY(QVariantMap movedKey READ movedKey NOTIFY changed)
    // What runs while the phone leaves or closes the group, as "Leaving the
    // group…": it covers every other screen. Empty for nothing.
    Q_PROPERTY(QString covering READ covering NOTIFY changed)
    // What the question of LV shows: "", "asks" or "failed", why the last yes
    // did nothing.
    Q_PROPERTY(QString leaves READ leaves NOTIFY changed)

public:
    // What the flows need of the app.
    struct Host
    {
        // This phone is in a group, and may change it; it has a camera.
        std::function<bool()> inGroup, admin, camera;
        // The engine runs a group that this phone made or joined, or that came
        // back on it; reads how the group stands.
        std::function<void()> joined, refresh;
        // The engine erased the group that this phone left: the rest of it
        // goes, and then done runs.
        std::function<void(const Screens::Done &done)> left;
        // One line about the last action, empty for none; and why one failed.
        std::function<void(const QString &)> say;
        std::function<void(const Failure &)> fail;
    };

    Flows(Screens *screens, const Host &host, QObject *parent = nullptr);

    bool home() const { return m_home; }
    bool busy() const { return m_busy; }
    QVariantMap joins() const { return m_joins; }
    QVariantMap linked() const { return m_linked; }
    bool server() const { return m_server; }
    QString serverLink() const { return m_serverLink; }
    bool highlightAdd() const { return m_highlightAdd; }
    bool creates() const { return m_creates; }
    QVariantMap newKey() const { return m_newKey; }
    bool moves() const { return m_moves; }
    QVariantMap movedKey() const { return m_movedKey; }
    QString covering() const { return m_covering; }
    QString leaves() const { return m_leaves; }
    // How many devices this phone let in since the app started.
    int added() const { return m_added; }

    void setHome(bool on);

    // Opens the screen of a device that joins: with the code of a link, or
    // about the new device that a notice names. A phone without a group that
    // adds a device makes the group first.
    Q_INVOKABLE void join(const QString &screen, const QString &code = QString(), const QString &request = QString());
    // The person left it. A phone that made its group for a new device goes
    // Home now.
    Q_INVOKABLE void leaveJoining();
    // The person read the notice of a link, or does not want what it opens.
    Q_INVOKABLE void joinLinked();
    Q_INVOKABLE void dropLinked();
    // A cbb:// link that the system opened in the app (docs/scenario.md, ST7
    // and SV6).
    void open(const QString &link);

    Q_INVOKABLE void openServer();
    Q_INVOKABLE void leaveServer();

    // Start's Create a group: makes the group and shows its recovery key; the
    // phone goes Home once the person is done with it, and Add a device is a
    // button there.
    Q_INVOKABLE void createGroup();
    // The person kept the recovery key of the group being made, or with kept
    // false goes on without it, and the group is made. The sheet stays after
    // an error, since no group was made and the answer can be given again.
    Q_INVOKABLE void newKeyDone(bool kept);
    // Writes that key to a YubiKey, and the group is made with it: the sheet
    // stays to be kept too.
    Q_INVOKABLE void sealNewKey(const QString &pin);
    // The person leaves CR: nothing is made.
    Q_INVOKABLE void leaveCreate();

    Q_INVOKABLE void openMove();
    // The person is done with the new key: the group moves, unless a YubiKey
    // that took the key moved it already.
    Q_INVOKABLE void movedKeyDone(bool kept);
    Q_INVOKABLE void sealMovedKey(const QString &pin);
    Q_INVOKABLE void leaveMove();

    // Opens LV, whose questions are asked over every page.
    Q_INVOKABLE void askToLeave();
    // The person said yes to a question of LV. The phone is on Start when it
    // left; the main device that closed the group stays in it.
    Q_INVOKABLE void leave(const QString &button);
    // Leaves with no more questions, as the person said yes to one already:
    // the change of the main device was not theirs (NT2).
    Q_INVOKABLE void leaveAtOnce();
    Q_INVOKABLE void leaveAsked();
    // The button of LV's question as it stands.
    Q_INVOKABLE QString leaveButton() const;

    // A screen of the shared logic changed; the person did not confirm a
    // button of this one; a defect of the logic closed them all.
    void screenChanged(const QVariantMap &screen);
    void refused(const QString &screen, const Failure &why);
    void broke(const Failure &why);

signals:
    void changed();
    // The recovery key went to a YubiKey, or not: the page's PIN is spent.
    void sealed(bool ok);

private:
    void openJoining();
    void giveCode();
    void joiningDone(const QVariantMap &screen);
    void makeGroup(const std::function<void(bool made)> &then);
    void changedCreate(const QVariantMap &screen);
    void createEnded(bool made, const Failure &why);
    void changedMove(const QVariantMap &screen);
    void moveEnded();
    void changedLeave(const QVariantMap &screen);
    void pressing(const QString &button, const QString &on, const QVariantMap &given, const Screens::Done &then);
    void setBusy(bool on);
    bool stepIs(const char *screen, const char *kind, const char *step) const;

    Screens *m_screens;
    Host m_host;
    bool m_home = false, m_busy = false, m_server = false, m_highlightAdd = false, m_creates = false, m_moves = false;
    QVariantMap m_joins, m_linked, m_newKey, m_movedKey;
    QString m_serverLink, m_covering, m_leaves;
    // What waits until CR is over, with the group made or not.
    std::function<void(bool)> m_made;
    // The key goes to a YubiKey: its sheet stays to be printed too.
    bool m_seals = false;
    bool m_joiningEnds = false;
    // The group is here, and it came back on this phone.
    bool m_moved = false, m_restored = false;
    // The phone left or closed the group: what follows runs once.
    bool m_leaving = false;
    int m_added = 0;
};
