// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the screens FL and SF need of the phone (docs/apps.md, "Files on phones
// and tablets"): the files that are open, in a folder that closes with them,
// and the copies in the outbox, which go once no screen has them. What may be
// done and when is the shared logic's (docs/screens.md).
#pragma once

#include "outbox.h"
#include "screens.h"

#include <QHash>
#include <QObject>
#include <QSet>
#include <QStringList>
#include <QVariantList>

#include <functional>

class FileDesk : public QObject
{
    Q_OBJECT
    // The files that the person looks at, each {path, size, type, file}, and
    // whether all of them are images and videos; empty while none are open.
    Q_PROPERTY(QVariantList opened READ opened NOTIFY changed)
    // Whether chosen files are being copied now.
    Q_PROPERTY(bool copying READ copying NOTIFY changed)

public:
    typedef std::function<void(const Lot &, const Failure &)> Copied;

    // root is the folder where files lie open.
    FileDesk(Screens *screens, const Outbox &outbox, const QString &root, QObject *parent = nullptr);
    ~FileDesk() override;

    QVariantList opened() const { return m_opened; }
    bool copying() const { return m_copying > 0; }

    // The app is in front: FL is open from now on, and the files that another
    // app shared meanwhile ask for their device.
    void start(bool inGroup);
    // Files that another app shared: they wait for their device (SF1).
    void shared(const QStringList &files, bool inGroup);
    // The chosen files, whole, for a press that the app makes itself; the
    // caller removes the lot.
    void copy(const QStringList &files, const Copied &done);
    void remove(const Lot &lot);
    // Sends these files to the device with this ID (FL10).
    void send(const QString &to, const QStringList &files);

    // The person leaves SF, and the files that go nowhere go (SF3).
    Q_INVOKABLE void leave();
    // A press on the notification about files, which may come before FL knows
    // them.
    Q_INVOKABLE void press(const QString &id);
    // Opens files that wait (FL1).
    Q_INVOKABLE void open(const QString &id);
    // The person wants the open files in Downloads, or in the gallery
    // (FL.saved, FL.photos), or in another app: then they go to Downloads too,
    // which the other app can read, and toShare names them. What did not work
    // stays open.
    Q_INVOKABLE void done(const QString &button);

    void screenChanged(const QVariantMap &screen);
    // A defect of the logic closed the screens. The files stay in the outbox,
    // and the app asks about them again.
    void broke();

    // Tells the person why something did not work.
    std::function<void(const Failure &)> failed;
    // Runs when the files that wait here are others, with their IDs.
    std::function<void(const QStringList &)> waits;

signals:
    void changed();
    // The open files are in the gallery, or in CBB's folder of Downloads, now.
    void saved(bool gallery);
    void toShare(const QStringList &files);

private:
    void offer();
    void openPressed();
    void shut();
    void sweep();

    Screens *m_screens;
    Outbox m_outbox;
    QString m_root, m_folder;
    QVariantList m_opened;
    int m_copying = 0;
    // The files whose notification was pressed before the list of what waits
    // was there.
    QString m_pressed;
    // The lots that a screen has or had, by their names, and those that the app
    // makes itself, until a screen has them.
    QHash<QString, Lot> m_handed;
    QSet<QString> m_own;
    QStringList m_waiting;
    bool m_cleaned = false, m_inGroup = false, m_saving = false;
};
