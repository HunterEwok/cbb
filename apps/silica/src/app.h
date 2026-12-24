// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// What the QML pages show: the app, the core, the system and the phone's key.
#pragma once

#include "blekeyboard.h"
#include "bugs.h"
#include "events.h"
#include "invite.h"
#include "join.h"
#include "member.h"
#include "membership.h"
#include "pairing06.h"
#include "platform/osinfo.h"

#include <QJsonObject>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QTimer>
#include <QVariantList>

#include <functional>

class App : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString version READ version CONSTANT)
    Q_PROPERTY(QString core READ core CONSTANT)
    Q_PROPERTY(QString system READ system CONSTANT)
    Q_PROPERTY(QString keyLevel READ keyLevel NOTIFY keyChanged)
    Q_PROPERTY(QString keyFingerprint READ keyFingerprint NOTIFY keyChanged)
    Q_PROPERTY(bool busy READ busy NOTIFY keyChanged)
    // The device (hex ID) asked to change (hub, admin, freeze, name) that has
    // not answered yet: its card says whom it waits for (docs/apps.md,
    // "Waiting for a device").
    Q_PROPERTY(QString waitingFor READ waitingFor NOTIFY waitingChanged)
    // What runs while the phone leaves or closes the group, as "Leaving the
    // group…": the pages show it over everything instead of the old screen.
    Q_PROPERTY(QString covering READ covering NOTIFY coveringChanged)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)
    Q_PROPERTY(QString group READ group NOTIFY groupChanged)
    Q_PROPERTY(QString device READ device NOTIFY groupChanged)
    Q_PROPERTY(bool admin READ admin NOTIFY groupChanged)
    Q_PROPERTY(bool root READ root NOTIFY groupChanged)
    Q_PROPERTY(Join *join READ join CONSTANT)
    // Pairing in a group of 0.6: the admin's window and the new phone's
    // joiner.
    Q_PROPERTY(PairWindow *window READ window CONSTANT)
    Q_PROPERTY(Joiner *joiner READ joiner CONSTANT)
    Q_PROPERTY(Member *member READ member CONSTANT)
    Q_PROPERTY(Invite *invite READ invite CONSTANT)
    Q_PROPERTY(Events *events READ events CONSTANT)
    // The bug report the app asks about in release mode (docs/core-api.md, "Bug reports").
    Q_PROPERTY(Bugs *bugs READ bugs CONSTANT)
    Q_PROPERTY(BleKeyboard *keyboard READ keyboard CONSTANT)
    // Settings: the error details under each error message (Errors::
    // showDetails), the language the next start uses ("" for the
    // system's), and whether the main page shows the devices as a list.
    Q_PROPERTY(bool errorDetails READ errorDetails WRITE setErrorDetails NOTIFY settingsChanged)
    // The switch for the advanced settings, as on the other phones.
    Q_PROPERTY(bool advanced READ advanced WRITE setAdvanced NOTIFY settingsChanged)
    Q_PROPERTY(QString language READ language WRITE setLanguage NOTIFY settingsChanged)
    Q_PROPERTY(bool deviceList READ deviceList WRITE setDeviceList NOTIFY settingsChanged)
    // The language chosen differs from the one the app started with.
    // Bumped when the user's arrangement of the tiles changes; arranged
    // takes it so that QML asks again.
    Q_PROPERTY(int arrangement READ arrangement NOTIFY arrangementChanged)
    // Whether the user has an arrangement of their own, for "Back to the
    // group's order".
    Q_PROPERTY(bool hasArrangement READ hasArrangement NOTIFY arrangementChanged)
    Q_PROPERTY(bool languagePending READ languagePending NOTIFY settingsChanged)
    // The admin key's PIN (KeyStore::adminPin): "none" where the store
    // needs none, "unknown" until the TEE answered, "not_set", "set" or
    // "locked".
    Q_PROPERTY(QString adminPin READ adminPin NOTIFY adminPinChanged)
    // The recovery sheet of the group just made, shown once (makeGroup):
    // the key as groups of four and the QR code's modules, a string of '1'
    // (dark) and '0' a row; empty when there is none to show.
    Q_PROPERTY(QString recoveryText READ recoveryText NOTIFY recoveryChanged)
    Q_PROPERTY(QStringList recoveryModules READ recoveryModules NOTIFY recoveryChanged)
    // The admins and hubs whose keys the key level set last does not let
    // in, by device ID: they stay until the user removes them.
    // The other devices for which the group ends when this phone closes it,
    // as the engine named them when it refused to leave.
    Q_PROPERTY(QStringList closesFor READ closesFor NOTIFY closesForChanged)
    // The key that closes the group is gone from this phone for good: the page
    // asks whether to leave the group to the others.
    Q_PROPERTY(bool keysGone READ keysGone NOTIFY keysGoneChanged)

public:
    explicit App(QObject *parent = nullptr);

    QString version() const;
    QString core() const { return m_core; }
    QString system() const;
    // "hardware" when the key is in OP-TEE, "none" while the phone has no key.
    QString keyLevel() const { return m_keyLevel; }
    // The first bytes of the public key's SHA-256, for the about screen.
    QString keyFingerprint() const { return m_keyFingerprint; }
    bool busy() const { return m_busy; }
    QString waitingFor() const { return m_waitingFor; }
    QString covering() const { return m_covering; }
    // The last error as shown (with its details when Errors::showDetails()).
    QString error() const { return m_error; }

    // The group's tag, its ID's first 8 bytes in hex, and this phone's
    // device ID once it joined, else empty.
    QString group() const { return m_node.group().left(16); }
    QString device() const { return m_node.device(); }
    // Whether the group's records make this phone an admin, or its root.
    bool admin() const { return m_node.admin(); }
    bool root() const { return m_node.isRoot(); }
    Join *join() { return &m_join; }
    PairWindow *window() { return &m_window; }
    Joiner *joiner() { return &m_joiner; }
    Member *member() { return &m_node; }
    Invite *invite() { return &m_invite; }
    Events *events() { return &m_events; }
    Bugs *bugs() { return &m_bugs; }
    BleKeyboard *keyboard() { return &m_keyboard; }

    bool errorDetails() const;
    void setErrorDetails(bool on);
    bool advanced() const;
    void setAdvanced(bool on);
    QString language() const;
    void setLanguage(const QString &code);
    bool languagePending() const { return language() != m_startLanguage; }
    bool deviceList() const;
    // The language's name in itself (Russian's in Russian), for Settings.
    Q_INVOKABLE QString languageName(const QString &code) const;
    // Whether the user closed a tip or a card that is shown until closed
    // once (docs/apps.md, Settings: tips instead of long texts), and closing it.
    Q_INVOKABLE bool tipClosed(const QString &name) const;
    Q_INVOKABLE void closeTip(const QString &name);
    void setDeviceList(bool on);

    // The made-up group of the store's screenshots, as on the iPhone and
    // Android (docs/maintainers/store-pictures.md, "Store pictures"): main.cpp
    // calls it, instead of setUpKey, when the app is started with
    // cbb-showcase:. Nothing is saved and nothing leaves the phone: the key
    // store is not asked, the member does not start, and the group is only
    // in memory.
    void showcase();
    // Finds or makes the phone's key, off the GUI thread.
    Q_INVOKABLE void setUpKey();
    // Stops a join by an invitation.
    Q_INVOKABLE void stopJoin();
    // Makes a remote invitation for a device far away, valid for seconds,
    // as an admin (docs/protocol.md, section 12).
    Q_INVOKABLE void startInvite(int seconds = 3600);
    // Joins by a remote invitation's text, which the user accepted.
    Q_INVOKABLE void startJoinByInvite(const QString &text);
    // Begins to make a group of the phone's own (docs/bus-owner.md, "On a
    // phone") with a new key in the TEE, behind the PIN: recoveryReady once
    // its recovery sheet is here (recoveryText, recoveryModules), after
    // which finishGroup or sealCard makes it.
    Q_INVOKABLE void makeGroup();
    // As an admin of a group of 0.6: opens the member's pairing window with
    // the admin key, found off the GUI thread behind the admin PIN.
    Q_INVOKABLE void openWindow();
    // Without a group: joins a group of 0.6 by text, the six digits a
    // window of the group shows (the window announced on the local network), or a
    // window's QR code text.
    Q_INVOKABLE void joinByWindow(const QString &text);
    // An admin's change to a device of the group (remove, rename, freeze,
    // thaw, make_admin as the root, for a computer) or command for it (mute,
    // unmute, hub for an admin computer), signed with the admin key, or the
    // root's, off the GUI thread; managed() tells when it is done.
    // forMinutes: how long a mute lasts, 0 for until an unmute.
    Q_INVOKABLE void manage(const QString &action, const QString &device, const QString &name = QString(),
                            int forMinutes = 0);
    // Remote paste (docs/design.md, "Remote paste"): text, or the
    // clipboard's when it is empty, put where device's focus is, pasted or
    // typed, with Enter after it if asked; a paste command signed as
    // manage's, and managed("paste", device, ok) tells when the device
    // took it or why not.
    Q_INVOKABLE void paste(const QString &device, const QString &text, bool enter, bool secret);
    // Images or files (paths or file URLs) go to the group as a copy, then
    // a paste command of kind media names it; the device pastes them with
    // its paste keys.
    Q_INVOKABLE void pasteFiles(const QString &device, const QStringList &files, bool enter);
    // The member's devices (Member::devices) in the user's order and
    // collections as the member keeps them (docs/apps.md, "What the member
    // shows"): each item is {kind: "device", device} or {kind: "collection",
    // id, name, devices}; this phone is first until the user moves it.
    // stamp is the arrangement property.
    Q_INVOKABLE QVariantList arranged(const QVariantList &devices, int stamp);
    // Sends a change of the arrangement to the member, which keeps it
    // ({op: "move", item: {device: id}, before: …}, "into", "out", "new",
    // "rename", "ungroup", "reset"), and tells arrangementChanged.
    Q_INVOKABLE bool arrange(const QVariantMap &op);
    // On 0.6, moving the group's main device to this phone with the
    // recovery key, the sheet's {qr} or {text} (docs/apps.md, "Changing the
    // main device"), as the engine's change_root process: changePreview
    // asks who stays with leaveOut unticked, signing nothing
    // (changePreviewed); changeRoot, after the admin PIN, signs the change,
    // and a new key in the TEE keeps the owner's keys (rootChangedHere);
    // cancelChangeRoot ends a change the person left. The recovery is the
    // sheet, or a YubiKey on USB-C (openCard).
    Q_INVOKABLE void changePreview(const QVariantMap &recovery, const QStringList &leaveOut);
    Q_INVOKABLE void changeRoot(const QVariantMap &recovery, const QStringList &leaveOut, bool overWaiting);
    Q_INVOKABLE void cancelChangeRoot();
    // The recovery key on a YubiKey plugged into the USB-C port, through the
    // system's pcscd (the engine's card transport pcsc; docs/apps.md):
    // openCard opens it after the PIN and a touch for a change of the main
    // device, with leaveOut unticked (cardOpened, then changePreviewed);
    // sealCard seals the recovery key of the group being made onto it, in its first empty
    // retired slot, with its management key as the card keeps it
    // (cardSealed), with which the group is made.
    Q_INVOKABLE void openCard(const QString &pin, const QStringList &leaveOut);
    Q_INVOKABLE void sealCard(const QString &pin);
    // Saves the sheet just made as a PDF in Documents and returns its path,
    // empty when it could not (the error is shown).
    Q_INVOKABLE QString saveSheet();
    // The root's own record, built and signed in the core with the root
    // key, off the GUI thread: which keys may be admins (proven, hardware or
    // files).
    Q_INVOKABLE void setGroupKeyLevel(const QString &level);
    // How long a copy (ttlMs) or a secret (secretTtlMs) lives for the whole
    // group (D-129), in milliseconds; 0 leaves it as it is.
    Q_INVOKABLE void setGroupTtl(double ttlMs, double secretTtlMs);
    // The person kept the recovery key of the group being made, or with kept
    // false goes on without a copy, which the group then reminds of: the
    // group is made, and recoveryDone lets the page go. After an error the
    // sheet stays, since there is no group yet, and the answer can be given
    // again.
    Q_INVOKABLE void finishGroup(bool kept);
    // Forgets the sheet. A group still being made is none.
    Q_INVOKABLE void dropRecovery();
    QString recoveryText() const { return m_recoveryText; }
    QStringList recoveryModules() const { return m_recoveryModules; }
    // Leaves the group on this phone: the engine deletes its files of the
    // group (group.leave), and the keys go. The group still lists the phone
    // until an admin removes it. The main device of a group with other
    // devices closes the group instead (closing), after the admin PIN, and
    // the phone stays in the closed group: a leave without closing fills
    // closesFor with the devices the engine named, which the page asks about.
    // Where the key for that is gone, it sets keysGone, and the page asks
    // before leaveWithoutClosing.
    Q_INVOKABLE void leave(bool closing = false);
    Q_INVOKABLE void leaveWithoutClosing();
    bool keysGone() const { return m_keysGone; }
    QStringList closesFor() const { return m_closesFor; }
    // The admin key's PIN, which the TEE checks (docs/protocol.md, section
    // 3): pinNeeded asks for it before the admin key signs; enterPin hands
    // it over, sets it when fresh, and then does what waited for it;
    // cancelPin drops that.
    Q_INVOKABLE void enterPin(const QString &pin);
    Q_INVOKABLE void cancelPin();
    // Changes the PIN; pinChanged tells how it went.
    Q_INVOKABLE void changePin(const QString &old, const QString &pin);
    // Whether a PIN the user chooses passes the rule (pinrule.h): true when
    // it does, so the dialogs take it.
    Q_INVOKABLE bool pinAllowed(const QString &pin) const;
    QString adminPin() const { return m_adminPin; }

signals:
    void keyChanged();
    void errorChanged();
    void groupChanged();
    void settingsChanged();
    // ok: the change is in the group's records or the device took the command.
    void managed(const QString &action, const QString &device, bool ok);
    void waitingChanged();
    void coveringChanged();
    void changePreviewed(bool ok, const QVariantList &rows, bool waiting);
    void rootChangedHere(bool ok);
    void cardOpened(bool ok);
    void cardSealed(bool ok);
    void arrangementChanged();
    void adminPinChanged();
    // fresh: no PIN yet, so the user chooses one and types it twice;
    // reason: why it is asked, when the dialog should say.
    void pinNeeded(bool fresh, const QString &reason);
    // A wrong PIN, with the tries left, or locked for good.
    void pinRefused(bool locked, int triesLeft);
    void pinAccepted();
    void pinChanged(bool ok, bool locked, int triesLeft);
    void recoveryChanged();
    // makeGroup has the sheet of the group being made, and the page that
    // shows it (RecoveryPage) can go.
    void recoveryReady();
    void recoveryDone();
    void closesForChanged();
    void keysGoneChanged();

private:
    // Before the admin key signs: true when the PIN is asked first, run
    // then running once it is right and cancel when the user cancels;
    // reason, when given, is shown in the dialog.
    bool askPin(std::function<void()> run, std::function<void()> cancel = std::function<void()>(),
                const QString &reason = QString());
    void refreshAdminPin();
    // The state of the admin PIN, asked of the key store before its first
    // answer came: a short call to the TEE.
    QString knownAdminPin();
    void setAdminPin(const QString &state);
    void show(const QString &error);
    // The PIN when the key needs it, then the leave itself, under the cover leave() put up.
    void leaveAs(Member::Leaving how);
    void leaveHere(Member::Leaving how);
    // The engine erased a group that is over for this phone.
    void groupOver();
    // Forgets the keys of a group the engine has erased; the engine opens
    // again with a new one.
    void forgetGroup();
    // Sends an admin's request (request's op set), signed with the admin
    // key off the GUI thread, after the PIN; done gets the answer when it
    // worked, and managed(action, device, ok) tells either way.
    void runAdmin(const QString &action, const QString &device, std::function<void(cbb_api_v1_Request &, Api::Arena &)> build,
                  std::function<void(const Api::Response &)> done);
    // Starts the engine once the phone has its key.
    void startMember();
    QString phoneName() const;
    QString phoneOs() const;
    int arrangement() const { return m_arrangement; }
    bool hasArrangement() const;
    // The making of the group and the change of its main device, as the
    // engine's processes go.
    void onCreated(const cbb_api_v1_ProcessState &st);
    void onChange(const cbb_api_v1_ProcessState &st);
    // Answers the change of root's step that waits for the recovery key.
    void answerRecovery();

    OsInfo m_os;
    QString m_core;
    QString m_keyLevel = QStringLiteral("none");
    QString m_keyFingerprint;
    QByteArray m_publicKey;
    // The key that wraps the engine folder's local key (KeyStore::folderKey).
    QByteArray m_folderKey;
    // The key or the engine did not open the last time: tried again when the
    // app comes to the screen.
    bool m_startFailed = false;
    Member m_node;
    Join m_join;
    PairWindow m_window;
    Joiner m_joiner;
    Invite m_invite;
    Events m_events;
    Bugs m_bugs;
    BleKeyboard m_keyboard;
    bool m_busy = false;
    QString m_waitingFor;
    QString m_covering;
    bool m_showcase = false;
    QString m_error;
    QString m_startLanguage;
    int m_arrangement = 0;
    QString m_adminPin = QStringLiteral("unknown");
    std::function<void()> m_pinRun, m_pinCancel;
    QString m_recoveryText;
    QStringList m_recoveryModules;
    QStringList m_closesFor;
    bool m_keysGone = false;
    int m_inviteSeconds = 3600;
    // The making of the group: its process, and whether the answer under
    // way seals the sheet on a YubiKey.
    Process m_create;
    bool m_sealing = false;
    // Whether the answer under way makes the group.
    bool m_finishing = false;
    // The change of the main device: its process, the recovery key it reads
    // ({qr}, {text} or {card: pin}), the devices to leave out, whether they
    // were sent, and the last preview.
    Process m_change;
    QVariantMap m_changeRecovery;
    QStringList m_changeLeaveOut;
    bool m_changeLeaveSent = false;
    bool m_changeConfirming = false;
};
