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

#include "boardorder.h"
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
    // The group is closed and this phone still in it, so that the devices
    // that were off learn it.
    Q_PROPERTY(bool closed READ closed NOTIFY devicesChanged)
    // The group as its records stand (group.snapshot): root_device,
    // key_level ("proven" or "hardware"), ttl_ms, secret_ttl_ms,
    // halted and update_needed.
    Q_PROPERTY(QVariantMap groupState READ groupState NOTIFY devicesChanged)
    // Why the last group is over for this phone, once the engine erased it
    // (docs/bus-group.md, "When the group is over"): the reason's code, removed
    // or group_closed; empty in a group, and when the phone left by itself.
    Q_PROPERTY(QString over READ over NOTIFY groupChanged)
    // The notices about the group (group.notices, docs/apps.md, "Notices"):
    // maps with id, kind, args and dismissable.
    Q_PROPERTY(QVariantList notices READ notices NOTIFY devicesChanged)
    // The group's main device changed (docs/apps.md, "Changing the main
    // device"), until the person saw it: from and to, the devices' names,
    // and seq, the root's generation; empty when none.
    Q_PROPERTY(QVariantMap rootChanged READ rootChanged NOTIFY devicesChanged)
    Q_PROPERTY(QString last READ last NOTIFY changed)
    // The last copy that came from another device: from which device, and
    // its text, empty for a secret; lastFrom is empty when there is none to
    // show.
    Q_PROPERTY(QString lastFrom READ lastFrom NOTIFY changed)
    Q_PROPERTY(QString lastText READ lastText NOTIFY changed)
    Q_PROPERTY(QString error READ error NOTIFY changed)
    // Sync turned off (design.md, "Sync on and off"): the clipboard is the
    // phone's own, until pausedUntil or, when it is invalid, until the user
    // turns sync on again.
    Q_PROPERTY(bool paused READ paused NOTIFY changed)
    Q_PROPERTY(QDateTime pausedUntil READ pausedUntil NOTIFY changed)
    // The phone is muted: its copies stay its own, until mutedUntil
    // or, when it is invalid, until it is unmuted.
    Q_PROPERTY(bool muted READ muted NOTIFY changed)
    Q_PROPERTY(QDateTime mutedUntil READ mutedUntil NOTIFY changed)
    // Images or files of the group's copy are coming to the phone.
    Q_PROPERTY(bool fetching READ fetching NOTIFY changed)
    // Sync over the internet (docs/protocol.md, section 11): on or off; how the
    // phone stands with the group's server: "off", "connecting" or
    // "connected"; and what went wrong last, shown as Errors::shown shows it.
    Q_PROPERTY(bool awayOn READ awayOn NOTIFY awayChanged)
    Q_PROPERTY(QString awayStatus READ awayStatus NOTIFY awayChanged)
    Q_PROPERTY(QString awayError READ awayError NOTIFY awayChanged)
    Q_PROPERTY(bool ownServer READ ownServer NOTIFY awayChanged)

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
    // The key that a change of the group by this phone takes: only the main
    // device has one.
    EngineThread::Key changeKey() const { return isRoot() ? EngineThread::Key::Owner : EngineThread::Key::None; }
    // The names of the devices connected now.
    QStringList peers() const { return m_peers; }
    QVariantList devices() const { return m_devices; }
    QVariantList why() const { return m_why; }
    bool closed() const;
    QVariantMap groupState() const { return m_groupState; }
    QString over() const { return m_over; }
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
    QString awayError() const { return m_awayError; }
    // The link of the group's server has a secret path, which an invitation
    // holds.
    bool ownServer() const { return m_ownServer; }

    // Opens the engine on cfg; false with failure set when it refuses. The
    // group, if the engine runs one, starts with it.
    bool start(const Engine::Config &cfg, Failure *failure);
    // Stops the engine.
    void stop();
    // The engine runs a group now, made or joined: the phone reads it.
    void joined();
    // Leaves the group (group.leave), which deletes the engine's files of
    // it; the engine runs on without a group. The main device of a group with
    // other devices does not leave it: Close ends the group for all of them,
    // and the phone stays in it (closed) so that those that were off learn it.
    // Leave the engine refuses, and others names them. A main device whose key
    // for closing is gone for good leaves the group to them (WithoutClosing).
    enum class Leaving { Leave, Close, WithoutClosing };
    bool leave(Leaving how, QStringList *others, bool *closed, Failure *failure);
    // The made-up group of the store's screenshots (App::showcase): this
    // phone as device of group, the root, and these devices, nothing else;
    // the engine does not start, and every action does nothing, as without
    // an engine.
    void showcase(const QString &device, const QString &group, const QVariantList &devices);

    // Tells the engine whether the app is on the screen, the only time the
    // others find the phone on the local network. Minimized, the engine keeps
    // its connections and still finds the others.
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
    // Images or files that were shared with the app, without a device to go
    // to: it says that they go to one device, from its page.
    Q_INVOKABLE void shareFiles(int count) { refuseMedia(QStringLiteral("%1 files shared").arg(count)); }
    // Makes a copy of images or files (absolute paths) for a remote paste, up
    // to maxSendBytes together, which stays on this phone until the command
    // names it. Returns its ID in hex, or none with failure set.
    QString copyFiles(const QStringList &paths, Failure *failure);

    // Keeps the group's copies out of the clipboard for minutes (0 for
    // until resume), or takes them again; the phone's own still go out.
    Q_INVOKABLE void pause(int minutes);
    Q_INVOKABLE void resume();

    // Turns sync over the internet on or off.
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
    // The engine erased a group that is over: the app forgets the rest of it.
    void groupOver();

public:
    // Brings the devices up to date now, as after an admin's change.
    void pollDevices();
    // Brings where sync over the internet stands up to date.
    void pollAway();
    // A device's name as the group's devices list it, else its ID.
    QString deviceName(const QString &id) const;

private:
    void onEvent(const QByteArray &bytes);
    // Reads the group, this phone's ID and role from the engine again.
    void readStatus();
    // Why the last group is over, as the engine says it in no group; empty
    // otherwise.
    QString readOver() const;
    // Shows no group any more.
    void clearGroup();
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
    // Images and files are not for the whole group.
    void refuseMedia(const QString &what);
    // Sends a text the clipboard held, as the opening decided.
    // before is m_order.writes() before the text was read from the clipboard, or
    // now for a text from elsewhere.
    void sendBoardText(const QString &text, bool secret, quint64 before);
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
    QString m_over;
    QString m_lastId, m_lastFrom, m_lastText;
    // The image this phone put into the clipboard from the group: its key
    // as the clipboard gives it back, encoded anew, and the key the core
    // compares the copy by, its file's hash.
    QString m_ownRead;
    // Which copy of the group the clipboard has.
    BoardOrder m_order;
    QString m_ownKey;
    // The clipboard as the app last saw it: Aurora has no change count, so
    // opening compares the clipboard with it to tell a copy made since. It
    // stays in memory only, since anything kept of a text on disk would
    // give a short secret back; after a start, the first opening sends
    // what the clipboard holds.
    QString m_seen;
    void seen(const QString &key);
    bool m_fetching = false;
    bool m_paused = false;
    QDateTime m_pausedUntil;
    bool m_muted = false;
    QDateTime m_mutedUntil;
    bool m_awayOn = false;
    bool m_ownServer = false;
    QString m_awayStatus = QStringLiteral("off");
    QString m_awayError;
    // The engine's last error message, so that each is shown and logged once.
    QString m_awayFailure;
};
