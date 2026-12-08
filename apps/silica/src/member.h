// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone as a member of its group, through the app API's engine inside
// the app (engine.h, docs/api.md), with the key in the key store. The
// engine runs once the phone has its key, with or without a group: it
// dials the members it finds, and the phone puts what they send into the
// clipboard and sends what the user copied when the app comes to the
// front or the user asks (Aurora lets no app read the clipboard in the
// background).
#pragma once

#include "engine.h"

#include <QByteArray>
#include <QDateTime>
#include <QImage>
#include <QList>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QTimer>
#include <QVariantList>
#include <QVariantMap>

class Member : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool running READ running NOTIFY changed)
    Q_PROPERTY(QStringList peers READ peers NOTIFY changed)
    // Every device of the group (devices.list): maps as Api::device gives
    // them.
    Q_PROPERTY(QVariantList devices READ devices NOTIFY devicesChanged)
    // Why the phone does not sync (devices.why, docs/apps.md "Why it does
    // not sync"): maps as Api::why gives them, the reason that stops the
    // most first.
    Q_PROPERTY(QVariantList why READ why NOTIFY devicesChanged)
    // The group as its records stand (group.snapshot): root_device,
    // key_level ("proven" or "hardware"), ttl_ms, secret_ttl_ms,
    // halted, update_needed, and offers_admin, the devices that offered this
    // phone an admin key when it paired and are no admins yet.
    Q_PROPERTY(QVariantMap groupState READ groupState NOTIFY devicesChanged)
    // The group removed this phone: its records, once it has some, no
    // longer list it. The app then leaves the group by itself (D-141); Home
    // offers Leave only when that failed.
    Q_PROPERTY(bool removed READ removed NOTIFY devicesChanged)
    // The notices about the group (group.notices, docs/apps.md, "Notices"):
    // maps with id, kind, args and dismissable.
    Q_PROPERTY(QVariantList notices READ notices NOTIFY devicesChanged)
    // The group's main device changed (docs/apps.md, "Changing the main
    // device"), until the person saw it: from and to, the devices' names,
    // and seq, the root's generation; empty when none.
    Q_PROPERTY(QVariantMap rootChanged READ rootChanged NOTIFY devicesChanged)
    Q_PROPERTY(QString last READ last NOTIFY changed)
    // The last copy that came from another device (D-128): from which
    // device, and its text, empty for a secret; lastFrom is empty when there
    // is none to show.
    Q_PROPERTY(QString lastFrom READ lastFrom NOTIFY changed)
    Q_PROPERTY(QString lastText READ lastText NOTIFY changed)
    Q_PROPERTY(QString error READ error NOTIFY changed)
    // Sync turned off (design.md, "Sync on and off"): the clipboard is the
    // phone's own, until pausedUntil or, when it is invalid, until the user
    // turns sync on again.
    Q_PROPERTY(bool paused READ paused NOTIFY changed)
    Q_PROPERTY(QDateTime pausedUntil READ pausedUntil NOTIFY changed)
    // An admin muted the phone: its copies stay its own, until mutedUntil
    // or, when it is invalid, until an admin unmutes it.
    Q_PROPERTY(bool muted READ muted NOTIFY changed)
    Q_PROPERTY(QDateTime mutedUntil READ mutedUntil NOTIFY changed)
    // Images or files of the group's copy are coming to the phone.
    Q_PROPERTY(bool fetching READ fetching NOTIFY changed)
    // Sync over the internet (docs/protocol.md, section 11): on or off; where it
    // stands: "off", "waiting" (no hub's offer yet), "home", "connecting" or
    // "connected"; the hub's name, and what went wrong last, shown as
    // Errors::shown shows it.
    Q_PROPERTY(bool awayOn READ awayOn NOTIFY awayChanged)
    Q_PROPERTY(QString awayStatus READ awayStatus NOTIFY awayChanged)
    Q_PROPERTY(QString awayHub READ awayHub NOTIFY awayChanged)
    Q_PROPERTY(QString awayError READ awayError NOTIFY awayChanged)
    // The group's blind relay (docs/design.md, "Blind relay"): its address,
    // "" for none; whether the phone is there, how many other devices of
    // the group are, and what went wrong last. periodDue: the root's next
    // period of the group's server keys waits for its key; periodOverdue:
    // they expired, and the relay and the hubs take nobody until it signs.
    Q_PROPERTY(QString relayAt READ relayAt NOTIFY awayChanged)
    // The relay is the project's (cbb.tools), named rather than shown by
    // its address.
    Q_PROPERTY(bool relayProject READ relayProject NOTIFY awayChanged)
    Q_PROPERTY(bool relayConnected READ relayConnected NOTIFY awayChanged)
    Q_PROPERTY(int relayOnline READ relayOnline NOTIFY awayChanged)
    Q_PROPERTY(QString relayError READ relayError NOTIFY awayChanged)
    Q_PROPERTY(bool periodDue READ periodDue NOTIFY awayChanged)
    Q_PROPERTY(bool periodOverdue READ periodOverdue NOTIFY awayChanged)

public:
    explicit Member(QObject *parent = nullptr);
    ~Member() override;

    // The phone runs a group: the engine runs, and it is in a group; or it
    // shows the made-up group of the store's screenshots.
    bool running() const { return (m_engine && m_inGroup) || m_showcase; }
    // The engine, once the phone has its key; null before.
    EngineRef engine() const { return m_engine; }
    // This phone's device ID and the group's, in hex, and its role in the
    // group's records; empty and "none" outside a group.
    QString device() const { return m_device; }
    QString group() const { return m_group; }
    bool admin() const { return m_role == QLatin1String("admin") || isRoot(); }
    bool isRoot() const { return m_role == QLatin1String("root"); }
    // The names of the devices connected now.
    QStringList peers() const { return m_peers; }
    QVariantList devices() const { return m_devices; }
    QVariantList why() const { return m_why; }
    QVariantMap groupState() const { return m_groupState; }
    bool removed() const { return m_removed; }
    QVariantList notices() const { return m_notices; }
    QVariantMap rootChanged() const { return m_rootChanged; }
    // What the clipboard got or sent last, shortened, for the main page.
    QString last() const { return m_last; }
    QString lastFrom() const { return m_lastFrom; }
    QString lastText() const { return m_lastText; }
    QString error() const { return m_error; }
    bool paused() const { return m_paused; }
    QDateTime pausedUntil() const { return m_pausedUntil; }
    bool muted() const { return m_muted; }
    QDateTime mutedUntil() const { return m_mutedUntil; }
    bool fetching() const { return m_fetching; }
    bool awayOn() const { return m_awayOn; }
    QString awayStatus() const { return m_awayStatus; }
    QString awayHub() const { return m_awayHub; }
    QString awayError() const { return m_awayError; }
    QString relayAt() const { return m_relayAt; }
    bool relayProject() const { return m_relayProject; }
    bool relayConnected() const { return m_relayConnected; }
    int relayOnline() const { return m_relayOnline; }
    QString relayError() const { return m_relayError; }
    bool periodDue() const { return m_periodDue; }
    bool periodOverdue() const { return m_periodOverdue; }

    // Opens the engine on cfg; false with failure set when it refuses. The
    // group, if the engine runs one, starts with it.
    bool start(const Engine::Config &cfg, Failure *failure);
    // Stops the engine.
    void stop();
    // The engine runs a group now, made or joined: the phone reads it.
    void joined();
    // Leaves the group (group.leave), which deletes the engine's files of
    // it; the engine runs on without a group.
    // Leaves the group (group.leave). The main device leaves alone, or
    // with removingAll by removing every other device first; refused for
    // them, others names them. missed: the devices it removed that were not
    // connected, which keep the group until each one leaves it.
    bool leave(bool removingAll, QStringList *others, QStringList *missed, Failure *failure);
    // The made-up group of the store's screenshots (App::showcase): this
    // phone as device of group, the root, and these devices, nothing else;
    // the engine does not start, and every action does nothing, as without
    // an engine.
    void showcase(const QString &device, const QString &group, const QVariantList &devices);

    // Opens the member port on the local network, which a pairing window needs
    // (host.listen); a second call keeps it open.
    bool listen(Failure *failure);

    // The app's opening (docs/design.md, "The one button", D-128), which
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
    // Sends images or files shared to the app (absolute paths), up to
    // maxSendBytes together.
    Q_INVOKABLE void sendFiles(const QStringList &paths);
    // Makes a copy of images or files for a remote paste, as sendFiles
    // would send them, and returns its ID in hex, or none with failure set.
    QString copyFiles(const QStringList &paths, Failure *failure);

    // Keeps the group's copies out of the clipboard for minutes (0 for
    // until resume), or takes them again; the phone's own still go out.
    Q_INVOKABLE void pause(int minutes);
    Q_INVOKABLE void resume();

    // Turns sync over the internet on, with new tunnel keys that the hellos
    // offer the group's hubs, or off, forgetting them.
    Q_INVOKABLE void setAway(bool on);
    // Hides a notice that may be hidden, until something about it changes.
    Q_INVOKABLE void dismissNotice(const QString &id);
    // The person saw that the group's main device changed.
    Q_INVOKABLE void rootChangeSeen();

    // The device tiles as the engine keeps them (devices.view, docs/apps.md,
    // "What the member shows"): {tiles, custom}, each tile {device: id} or
    // {collection: {id, name, devices}}; empty with failure set when it
    // cannot.
    QVariantMap view(Failure *failure) const;
    // Changes the arrangement (devices.arrange) by op as the pages give it
    // ({op: "move", item, before}, "into", "out", "new", "rename",
    // "ungroup", "reset"); false with failure set when it does not fit.
    bool arrange(const QVariantMap &op, Failure *failure);

signals:
    void changed();
    void devicesChanged();
    void awayChanged();
    // The phone's group, device or role changed.
    void groupChanged();
    // The images or files of a copy are in folder, for a notification.
    void saved(const QString &folder, int count);
    // Something in the engine broke (engine.bug): details say what and
    // where. The engine starts its member again by itself.
    void panicked(const QString &details);
    // Two reads in a row saw this phone removed (one is not enough to
    // delete its keys, as a list read in the middle of a change could lack
    // it for a moment): the app leaves the group.
    void leaveDue();

public:
    // Brings the devices up to date now, as after an admin's change.
    void pollDevices();
    // Brings where sync over the internet and the relay stand up to date.
    void pollAway();
    // A device's name as the group's devices list it, else its ID.
    QString deviceName(const QString &id) const;

private:
    void onEvent(const QByteArray &bytes);
    // Reads the group, this phone's ID and role from the engine again.
    void readStatus();
    // Hands the engine the admin key, found off the GUI thread, while the
    // phone is an admin; none otherwise.
    void handGroupKey();
    bool ask(cbb_api_v1_Request &request, Api::Response &response, Failure *failure) const;
    void write(const QString &text, bool secret, qint64 ttlMs);
    void pollPeers();
    void setLast(const QString &text, bool secret);
    void showError(const Failure &failure);
    // Takes the group's copy: a text into the clipboard, images or files
    // fetched into Downloads, one image into the clipboard too; then tells
    // the engine it took it.
    void take(const cbb_api_v1_Copy &copy);
    void took(const QByteArray &id);
    void sendImage(const QByteArray &png);
    // Sends a text the clipboard held, as the opening decided.
    void sendBoardText(const QString &text, bool secret = false);
    // Sends images or files as one copy, up to maxSendBytes together, and
    // returns its ID in hex, or none with failure set.
    QString copyMedia(const QStringList &paths, Failure *failure);
    // The key the engine's rule compares an image by: its PNG's SHA-256.
    static QString imageKey(const QByteArray &png);
    void readStanding(const cbb_api_v1_Standing &s);
    void pollStanding();
    void readAway(const cbb_api_v1_Away *away);

    EngineRef m_engine;
    bool m_inGroup = false;
    QString m_device, m_group;
    QString m_role = QStringLiteral("none");
    bool m_listening = false; // the member port is open (host.listen)
    QTimer m_peerTimer;
    QStringList m_peers;
    QVariantList m_devices;
    QVariantList m_why;
    QVariantMap m_groupState;
    QVariantList m_notices;
    QVariantMap m_rootChanged;
    QString m_last;
    QString m_error;
    bool m_showcase = false;
    bool m_removed = false;
    int m_removedReads = 0;
    QString m_lastId, m_lastFrom, m_lastText;
    // The image this phone put into the clipboard from the group: its key
    // as the clipboard gives it back, encoded anew, and the key the core
    // compares the copy by, its file's hash.
    QString m_ownRead;
    QString m_ownKey;
    // The clipboard as the app last saw it: Aurora has no change count, so
    // opening compares the clipboard with it to tell a copy made since
    // (D-128). It stays in memory only, since anything kept of a text on
    // disk would give a short secret back; after a start, the first opening
    // sends what the clipboard holds.
    QString m_seen;
    void seen(const QString &key);
    bool m_fetching = false;
    bool m_paused = false;
    QDateTime m_pausedUntil;
    bool m_muted = false;
    QDateTime m_mutedUntil;
    bool m_awayOn = false;
    QString m_awayStatus = QStringLiteral("off");
    QString m_awayHub;
    QString m_awayError;
    // The engine's last error message, so that each is shown and logged once.
    QString m_awayFailure;
    QString m_relayAt;
    bool m_relayProject = false;
    bool m_relayConnected = false;
    int m_relayOnline = 0;
    QString m_relayError;
    QString m_relayFailure;
    bool m_periodDue = false;
    bool m_periodOverdue = false;
};
