// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's one model, for the QML pages: the phone's group and its member,
// the screens of the shared logic with what opens them (flows.h), the files
// that come and go, the person's confirmations, the group's settings and the
// app's own.
#pragma once

#include "blekeyboard.h"
#include "bugs.h"
#include "events.h"
#include "filedesk.h"
#include "flows.h"
#include "member.h"
#include "membership.h"
#include "platform/osinfo.h"
#include "screens.h"

#include <QObject>
#include <QString>
#include <QStringList>
#include <QVariantMap>

#include <functional>

class App : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString version READ version CONSTANT)
    Q_PROPERTY(QString core READ core CONSTANT)
    Q_PROPERTY(QString system READ system CONSTANT)
    Q_PROPERTY(QString keyLevel READ keyLevel NOTIFY keyChanged)
    Q_PROPERTY(QString keyFingerprint READ keyFingerprint NOTIFY keyChanged)
    // The app knows whether the phone is in a group; until then it shows
    // neither Start nor Home.
    Q_PROPERTY(bool ready READ ready NOTIFY keyChanged)
    Q_PROPERTY(bool busy READ busy NOTIFY keyChanged)
    // One line about the last action, and whether it failed: then with its
    // details when Errors::showDetails().
    Q_PROPERTY(QString message READ message NOTIFY messageChanged)
    Q_PROPERTY(bool failed READ failed NOTIFY messageChanged)
    Q_PROPERTY(Member *member READ member CONSTANT)
    // The screens of the shared logic, as app.screens.MV (screens.h).
    Q_PROPERTY(QObject *screens READ screens CONSTANT)
    Q_PROPERTY(Flows *flows READ flows CONSTANT)
    Q_PROPERTY(FileDesk *files READ files CONSTANT)
    Q_PROPERTY(Events *events READ events CONSTANT)
    // The bug report the app asks about in release mode (docs/core-api.md, "Bug reports").
    Q_PROPERTY(Bugs *bugs READ bugs CONSTANT)
    Q_PROPERTY(BleKeyboard *keyboard READ keyboard CONSTANT)
    // The phone has a camera that the app may use; the page with the camera
    // says so.
    Q_PROPERTY(bool camera READ camera WRITE setCamera NOTIFY settingsChanged)
    // Settings: the error details under each error message (Errors::
    // showDetails), the switch for the advanced settings, as on the other
    // phones, the language the next start uses ("" for the system's), and
    // whether the main page shows the devices as a list.
    Q_PROPERTY(bool errorDetails READ errorDetails WRITE setErrorDetails NOTIFY settingsChanged)
    Q_PROPERTY(bool advanced READ advanced WRITE setAdvanced NOTIFY settingsChanged)
    Q_PROPERTY(QString language READ language WRITE setLanguage NOTIFY settingsChanged)
    Q_PROPERTY(bool deviceList READ deviceList WRITE setDeviceList NOTIFY settingsChanged)
    // The language chosen differs from the one the app started with.
    Q_PROPERTY(bool languagePending READ languagePending NOTIFY settingsChanged)
    // How large the files may be that this phone sends or takes at once
    // (Settings, {maxCopy, maxCopyAway}); empty until readLimits.
    Q_PROPERTY(QVariantMap limits READ limits NOTIFY limitsChanged)
    // The admin PIN (KeyStore::adminPin): "none" where the store
    // needs none, "unknown" until the TEE answered, "not_set", "set" or
    // "locked".
    Q_PROPERTY(QString adminPin READ adminPin NOTIFY adminPinChanged)

public:
    explicit App(QObject *parent = nullptr);
    ~App() override;

    QString version() const;
    QString core() const { return m_core; }
    QString system() const;
    // "hardware" when the key is in OP-TEE, "none" while the phone has no key.
    QString keyLevel() const { return m_keyLevel; }
    // The first bytes of the public key's SHA-256, for the about screen.
    QString keyFingerprint() const { return m_keyFingerprint; }
    bool ready() const { return m_ready; }
    bool busy() const { return m_busy; }
    QString message() const { return m_message; }
    bool failed() const { return m_failed; }
    Member *member() { return &m_member; }
    QObject *screens() { return &m_screens; }
    Flows *flows() { return &m_flows; }
    FileDesk *files() { return &m_files; }
    Events *events() { return &m_events; }
    Bugs *bugs() { return &m_bugs; }
    BleKeyboard *keyboard() { return &m_keyboard; }
    bool camera() const { return m_camera; }
    void setCamera(bool on);

    bool errorDetails() const;
    void setErrorDetails(bool on);
    bool advanced() const;
    void setAdvanced(bool on);
    QString language() const;
    void setLanguage(const QString &code);
    bool languagePending() const { return language() != m_startLanguage; }
    bool deviceList() const;
    void setDeviceList(bool on);
    // The language's name in itself (Russian's in Russian), for Settings.
    Q_INVOKABLE QString languageName(const QString &code) const;
    // The names as a list in the words of the person's language.
    Q_INVOKABLE QString listed(const QStringList &names) const { return QLocale().createSeparatedList(names); }
    // Whether the user closed a tip or a card that is shown until closed
    // once (docs/apps.md, Settings: tips instead of long texts), and closing it.
    Q_INVOKABLE bool tipClosed(const QString &name) const;
    Q_INVOKABLE void closeTip(const QString &name);

    // The made-up group of the store's screenshots, as on the iPhone and
    // Android: main.cpp calls it, instead of setUpKey, when the app is
    // started with cbb-showcase:. Nothing is saved and nothing leaves
    // the phone: the key store is not asked, the member does not start,
    // and the group is only in memory.
    void showcase();
    // Finds or makes the phone's key, off the GUI thread, and opens the engine
    // with it.
    Q_INVOKABLE void setUpKey();
    // The system opened the app with a cbb:// link: what it opens depends on
    // the group of this phone, so it waits until the engine runs it.
    void linked(const QString &link);

    Q_INVOKABLE void say(const QString &text);
    void fail(const Failure &why);

    // The QR codes in a frame of the camera, a picture of the page's own.
    Q_INVOKABLE QStringList scan(const QVariant &frame) const;

    // Mutes the device from its tile for forMs milliseconds, 0 for until it is
    // unmuted, or unmutes it (HM11).
    Q_INVOKABLE void mute(const QString &device, bool on, double forMs = 0);
    // Pastes the chosen files (paths or file URLs) on the device of PS, and
    // sends them to another device (FL10).
    Q_INVOKABLE void pasteFiles(const QStringList &files, bool enter);
    Q_INVOKABLE void sendFiles(const QString &to, const QStringList &files);
    // Files that another app shared here: they ask for their device (SF).
    Q_INVOKABLE void shareFiles(const QStringList &files);
    // The text of an invitation's file, empty when it cannot be read or is no
    // invitation by its size (the error is shown).
    Q_INVOKABLE QString readInvitation(const QString &path);
    // The app's words for an error of the engine about the device with this
    // name, and for a command that the device refused (words.h).
    Q_INVOKABLE QString errorWords(const QVariantMap &error, const QString &device) const;
    Q_INVOKABLE QString refusedWords(const QString &why, const QString &device) const;

    // The settings of the group that no screen has, each behind the person's
    // confirmation: the keys that an admin may have ("proven" or "hardware"),
    // how long a copy and a secret live (0 leaves it as it is), and whether the
    // devices that admins bring come in without a question here.
    Q_INVOKABLE void setKeyLevel(const QString &level);
    Q_INVOKABLE void setTtl(double copyMs, double secretMs);
    Q_INVOKABLE void setAdminsAlone(bool on);
    QVariantMap limits() const { return m_limits; }
    Q_INVOKABLE void readLimits();
    // {maxCopy} or {maxCopyAway}, in bytes.
    Q_INVOKABLE void setLimits(const QVariantMap &limits);

    // Saves the sheet of a recovery key (ScreenKey) as a PDF in Documents and
    // returns its path, empty when it could not (the error is shown).
    Q_INVOKABLE QString saveSheet(const QVariantMap &key);

    // The PIN of this phone (docs/apps.md, "The admin PIN on Aurora"), which
    // confirms what the person pressed and opens the key of the group owner:
    // pinNeeded asks for it; enterPin hands it over, sets it when fresh, and
    // then does what waited for it; cancelPin drops that.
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
    void messageChanged();
    void settingsChanged();
    void limitsChanged();
    void adminPinChanged();
    // fresh: no PIN yet, so the user chooses one and types it twice;
    // reason: what it confirms.
    void pinNeeded(bool fresh, const QString &reason);
    // A wrong PIN, with the tries left, or locked for good.
    void pinRefused(bool locked, int triesLeft);
    void pinAccepted();
    void pinChanged(bool ok, bool locked, int triesLeft);

private:
    void setBusy(bool on);
    // What the member, the screens and the phone tell the app.
    void hear();
    void stateCame();
    void screenChanged(const QVariantMap &screen);
    void broke(const Failure &why);
    void panicked(const QString &details);
    // HM and NT are open for as long as this phone is in a group.
    void stay();
    // Why the last step of a screen did not work, in the app's words.
    QString problem(const QVariantMap &screen) const;
    void follow();

    // Runs the work of the press of a button that the person confirms: with
    // the PIN where the key store has one (docs/apps.md, "Confirming an
    // action"). What may be done at all is the engine's and the other device's
    // to say.
    void confirming(const QString &button, const std::function<void(const Screens::Done &)> &work, const std::function<void(const Failure &)> &refused);
    void confirmed(const QString &reason, const std::function<void(const Screens::Done &)> &work, const std::function<void(const Failure &)> &refused);
    // A change of the group's settings.
    void manage(const QString &reason, const QVariantMap &request, bool says);
    void refreshAdminPin();
    // The state of the admin PIN, asked of the key store before its first
    // answer came: a short call to the TEE.
    QString knownAdminPin();
    void setAdminPin(const QString &state);

    // Starts the engine once the phone has its key.
    void startMember();
    // The engine erased a group that is over for this phone.
    void groupOver();
    // Forgets the keys of a group the engine has erased; the engine opens
    // again with a new one, and then done runs.
    void forgetGroup(const Screens::Done &done);
    QString phoneName() const;
    QString phoneOs() const;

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
    bool m_ready = false, m_busy = false, m_showcase = false, m_camera = true;
    Member m_member;
    Screens m_screens;
    Flows m_flows;
    FileDesk m_files;
    Events m_events;
    Bugs m_bugs;
    BleKeyboard m_keyboard;
    QString m_message, m_startLanguage, m_link;
    bool m_failed = false;
    // How sync over the internet stood at the first state after the message
    // came, which already shows what its action changed: once it stands
    // otherwise, the message goes off the screen.
    QString m_messageIn;
    QVariantMap m_limits;
    QString m_adminPin = QStringLiteral("unknown");
    std::function<void()> m_pinRun, m_pinCancel, m_forgotten;
};
