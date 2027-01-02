// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone and its group through the app API's engine inside the app
// (docs/api.md, "The engine inside the app"). The engine dials the members it
// finds; the phone puts what they send into the clipboard while it is on the
// screen, and sends what the person copied when the app opens. How the group
// stands comes in the app's state, a revision at a time (docs/api.md, "The
// app's state"); the screens of the shared logic get the same states and the
// engine's other events, and send their requests through here.
#pragma once

#include "boardorder.h"
#include "engine.h"
#include "errors.h"

#include <QObject>
#include <QString>
#include <QStringList>
#include <QVariantList>
#include <QVariantMap>

#include <functional>

class Member : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool running READ running NOTIFY stateChanged)
    // The app's state as the engine gave it last (AppState): group, devices,
    // view, standing, internet and the rest; empty in no group.
    Q_PROPERTY(QVariantMap state READ state NOTIFY stateChanged)
    // Every device of the group, as the tiles and cards read it (device()).
    Q_PROPERTY(QVariantList devices READ devices NOTIFY stateChanged)
    // The same in the person's order and collections, as the engine keeps them
    // (docs/apps.md, "What the member shows"): each {kind: "device", device} or
    // {kind: "collection", id, name, devices}; and whether the order is theirs.
    Q_PROPERTY(QVariantList tiles READ tiles NOTIFY stateChanged)
    Q_PROPERTY(bool arranged READ arranged NOTIFY stateChanged)
    // The group is closed and this phone still in it, so that the devices
    // that were off learn it.
    Q_PROPERTY(bool closed READ closed NOTIFY stateChanged)
    // This phone: its ID, whether it is the main device or an admin, and
    // whether another device muted it, until mutedUntil (0 for no end).
    Q_PROPERTY(QString me READ me NOTIFY stateChanged)
    Q_PROPERTY(bool root READ isRoot NOTIFY stateChanged)
    Q_PROPERTY(bool admin READ admin NOTIFY stateChanged)
    Q_PROPERTY(bool muted READ muted NOTIFY stateChanged)
    Q_PROPERTY(double mutedUntil READ mutedUntil NOTIFY stateChanged)
    // Sync over the internet: "off", "connecting" or "connected".
    Q_PROPERTY(QString awayStatus READ awayStatus NOTIFY stateChanged)
    // Why the last group is over for this phone, once the engine erased it
    // (docs/bus-group.md, "When the group is over"): the reason's code, removed
    // or group_closed; empty in a group, and when the phone left by itself.
    Q_PROPERTY(QString over READ over NOTIFY stateChanged)
    // What the clipboard got or sent last, shortened, for the main page.
    Q_PROPERTY(QString last READ last NOTIFY changed)
    // The last copy that came from another device: from which device, and
    // its text, empty for a secret; lastFrom is empty when there is none to
    // show.
    Q_PROPERTY(QString lastFrom READ lastFrom NOTIFY changed)
    Q_PROPERTY(QString lastText READ lastText NOTIFY changed)
    Q_PROPERTY(QString error READ error NOTIFY changed)
    // Images or files of the group's copy are coming to the phone.
    Q_PROPERTY(bool fetching READ fetching NOTIFY changed)

public:
    explicit Member(QObject *parent = nullptr);
    ~Member() override;

    // The phone runs a group: the engine runs, and it is in a group; or it
    // shows the made-up group of the store's screenshots.
    bool running() const { return (m_engine && m_inGroup) || m_showcase; }
    // The engine, once the phone has its key; null before.
    EngineRef engine() const { return m_engine; }
    QVariantMap state() const { return m_state; }
    QVariantMap part(const char *name) const { return m_state.value(QString::fromLatin1(name)).toMap(); }
    QVariantList devices() const { return m_devices; }
    QVariantList tiles() const;
    bool arranged() const { return part("view").value(QStringLiteral("custom")).toBool(); }
    bool closed() const;
    QString awayStatus() const;
    QString over() const { return m_over; }
    void setOver(const QString &why);
    QString last() const { return m_last; }
    QString lastFrom() const { return m_lastFrom; }
    QString lastText() const { return m_lastText; }
    QString error() const { return m_error; }
    bool fetching() const { return m_fetching; }

    // This phone's device ID and the group's, in hex, and its role in the
    // group's records.
    QString me() const { return m_me; }
    QString group() const { return part("group").value(QStringLiteral("group")).toString(); }
    bool isRoot() const;
    bool admin() const;
    bool paused() const { return part("standing").value(QStringLiteral("syncOff")).toBool(); }
    bool muted() const { return part("standing").value(QStringLiteral("muted")).toBool(); }
    double mutedUntil() const { return part("standing").value(QStringLiteral("mutedUntilMs")).toDouble(); }

    // A device of the engine as the pages read it: id, name, role (phone,
    // watch, or member for a computer or a small device), os, osVersion,
    // version, online, root, admin, self, listed, muted, mutedUntil, mode, mac,
    // keys ("file", "hardware", "proven" or ""), may (Device.actions) and
    // groupCopy, where the device keeps one.
    static QVariantMap device(const QVariantMap &d);

    // Opens the engine on cfg; false with failure set when it refuses. The
    // group, if the engine runs one, starts with it.
    bool start(const Engine::Config &cfg, Failure *failure);
    // Stops the engine: its group stays in the app's files for the next start.
    void stop();
    // The engine runs a group now, made, joined, moved here or kept from
    // before: the phone reads it, and tells the engine how it stands itself.
    void joined();
    // The made-up group of the store's screenshots (App::showcase): the engine
    // does not start, and every action does nothing, as without an engine.
    void showcase(const QVariantMap &state);

    // Sends a request for what: on this thread and with its answer, or off it,
    // done then getting the answer, and the failure of one that is an error.
    QVariantMap ask(const QVariantMap &request, const QString &what, Failure *failure);
    void later(const QVariantMap &request, const QString &what, const std::function<void(const QVariantMap &, const Failure &)> &done);
    // The way of the shared logic's requests to the engine, whose answers go
    // back to it as they are.
    void send(const QVariantMap &request, const std::function<void(const QVariantMap &)> &done);

    // Reads the app's state now, for a moment that cannot wait for the next
    // revision, which comes as an event.
    void refresh();
    // Tells the engine whether the app is on the screen, the only time the
    // others find the phone on the local network.
    void tellScreen();

    // The app's opening (docs/design.md, "The one button"), which
    // swaps nothing: a clipboard changed since the app last saw it goes to
    // the group, unless it is the group's copy or what this phone sent or
    // took last; otherwise the phone takes the group's copy.
    Q_INVOKABLE void opened();
    // Copy on the main page's last received line: the group's copy into
    // the clipboard, if it is still the group's latest.
    Q_INVOKABLE void copyReceived();
    // Sends a text shared to the app, as a copy of this phone; as a secret
    // when the user chose Send as a secret in the share menu.
    Q_INVOKABLE void sendText(const QString &text, bool secret = false);
    // Changes the arrangement of the tiles (DevicesArrange, as {"move": {…}},
    // docs/apps.md, "What the member shows"), which the engine keeps; an
    // operation that does not fit sets the error.
    Q_INVOKABLE bool arrange(const QVariantMap &op);
    // The device as devices lists it, or by its ID alone; and its name.
    Q_INVOKABLE QVariantMap deviceOf(const QString &id) const;
    Q_INVOKABLE QString deviceName(const QString &id) const;

    // An event that the shared logic of the screens wants, in the order they
    // came; the engine stopped, and it runs again.
    std::function<void(const QVariantMap &)> onEvent;
    std::function<void()> onGone, onBack;

signals:
    void changed();
    void stateChanged();
    // The images or files of a copy are in folder, for a notification.
    void saved(const QString &folder, int count);
    // Files came for this phone while the app was not on the screen.
    void filesArrived(const QString &id, const QString &from);
    // Something in the engine broke (Event.engine_bug): details say what and
    // where. The engine starts its member again by itself.
    void panicked(const QString &details);
    // The engine erased a group that is over: the app forgets the rest of it.
    void groupOver();

private:
    void arrived(const QVariantMap &event);
    void copyCame(const QVariantMap &copy);
    void takeState(const QVariantMap &state);
    void setPart(const char *name, const QVariant &value);
    void clearGroup();
    // Why the last group is over, as the engine says it in no group; empty
    // otherwise.
    QString readOver();
    void write(const QString &text, bool secret, qint64 ttlMs);
    void setLast(const QString &text, bool secret);
    void dropReceived();
    void showError(const Failure &failure);
    // Takes the group's copy: a text into the clipboard, images or files
    // fetched into Downloads, one image into the clipboard too; then tells
    // the engine it took it.
    void take(const QVariantMap &copy);
    void fetched(const QVariantMap &copy, const QString &folder, const QVariantList &parts);
    void took(const QString &id);
    // Sends a text the clipboard held, as the opening decided. before is
    // m_order.writes() before the text was read from the clipboard, or now for
    // a text from elsewhere.
    void sendBoardText(const QString &text, bool secret, quint64 before);
    // The key the engine's rule compares an image by: its PNG's SHA-256.
    static QString imageKey(const QByteArray &png);
    void seen(const QString &key);

    EngineRef m_engine;
    bool m_inGroup = false;
    bool m_showcase = false;
    // The logic knows that the engine stopped, and not yet that it runs again.
    bool m_gone = false;
    QVariantMap m_state;
    QVariantList m_devices;
    QString m_me, m_over, m_last, m_error;
    QString m_lastId, m_lastFrom, m_lastText;
    // The image this phone put into the clipboard from the group: its key
    // as the clipboard gives it back, encoded anew, and the key the core
    // compares the copy by, its file's hash.
    QString m_ownRead, m_ownKey;
    // Which copy of the group the clipboard has.
    BoardOrder m_order;
    // The clipboard as the app last saw it: Aurora has no change count, so
    // opening compares the clipboard with it to tell a copy made since. It
    // stays in memory only, since anything kept of a text on disk would
    // give a short secret back; after a start, the first opening sends
    // what the clipboard holds.
    QString m_seen;
    bool m_fetching = false;
};
