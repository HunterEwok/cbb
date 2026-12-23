// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "app.h"

#include "core.h"
#include "errors.h"
#include "pinrule.h"
#include "platform/keystore.h"

#include <QClipboard>
#include <QCoreApplication>
#include <QCryptographicHash>
#include <QDir>
#include <QFile>
#include <QGuiApplication>
#include <QHash>
#include <QJsonArray>
#include <QLocale>
#include <QPageSize>
#include <QPainter>
#include <QPdfWriter>
#include <QRegularExpression>
#include <QSettings>
#include <QStandardPaths>
#include <QSysInfo>
#include <QThread>
#include <QUrl>

#include <cstring>

namespace {

// Runs KeyStore::ensure in a thread of its own and hands the key back. The
// keys and files of a group of CBB 0.6 go first, so that the phone starts
// with a key no group knew; what did not go is in erasing, for the log.
class KeyThread : public QThread
{
public:
    KeyStore::Key key;
    QByteArray folderKey;
    Failure folderFailure;
    bool erased = false;
    QString erasing;

protected:
    void run() override
    {
        if (Membership::oldGroup()) {
            Failure failure;
            erased = true;
            if (!KeyStore::forget(&failure))
                erasing = failure.message + QStringLiteral(" | ") + failure.details;
            else
                erasing = Membership::eraseOldGroup().join(QStringLiteral(", "));
        }
        key = KeyStore::ensure(KeyStore::Which::Member);
        if (key.state == KeyStore::State::Ready)
            folderKey = KeyStore::folderKey(&folderFailure);
    }
};

// Asks the key store about the admin PIN, or hands it one, off the GUI
// thread: the TEE takes a few hundred milliseconds.
class PinThread : public QThread
{
public:
    enum Job { Status, Enter, Change };
    Job job = Status;
    QByteArray old, pin;
    KeyStore::PinResult result = KeyStore::PinResult::Failed;
    KeyStore::PinStatus status;
    Failure failure;

    ~PinThread() override
    {
        old.fill('\0');
        pin.fill('\0');
    }

protected:
    void run() override
    {
        switch (job) {
        case Status:
            status = KeyStore::adminPin();
            break;
        case Enter:
            result = KeyStore::enterAdminPin(pin, &status, &failure);
            break;
        case Change:
            result = KeyStore::changeAdminPin(old, pin, &status, &failure);
            break;
        }
    }
};

QString pinStateName(KeyStore::PinState state)
{
    switch (state) {
    case KeyStore::PinState::None: return QStringLiteral("none");
    case KeyStore::PinState::NotSet: return QStringLiteral("not_set");
    case KeyStore::PinState::Set: return QStringLiteral("set");
    case KeyStore::PinState::Locked: return QStringLiteral("locked");
    case KeyStore::PinState::Failed: break;
    }
    return QStringLiteral("unknown");
}

// Runs KeyStore::forget in a thread of its own.
class ForgetThread : public QThread
{
public:
    bool ok = false;
    Failure failure;

protected:
    void run() override { ok = KeyStore::forget(&failure); }
};

// A refusal of a YubiKey step in the user's words (member/src/piv.rs and
// piv/recovery.rs, through the engine's card transport pcsc); the engine's
// own words go to the details (shown in debug, logged always), so that a
// refusal names its step and status word.
Failure cardFailure(const Failure &f)
{
    const QString d = f.message + QLatin1Char(' ') + f.details;
    QString m;
    if (d.contains(QStringLiteral("PIN is blocked")))
        m = QCoreApplication::translate("Errors", "The YubiKey's PIN is blocked. Unblock it with its PUK in Yubico Authenticator, then try again.");
    else if (d.contains(QStringLiteral("wrong PIN")) || d.contains(QStringLiteral("PIN has 6 to 8")))
        m = QCoreApplication::translate("Errors", "Wrong PIN. After three wrong tries the YubiKey blocks its PIN.");
    else if (d.contains(QStringLiteral("firmware 5.3")))
        m = QCoreApplication::translate("Errors", "This YubiKey is older than firmware 5.3, which the recovery key needs. Use the printed sheet instead.");
    else if (d.contains(QStringLiteral("holds no recovery key")))
        m = QCoreApplication::translate("Errors", "This YubiKey holds no recovery key.");
    else if (d.contains(QStringLiteral("already holds this group's recovery key")))
        m = QCoreApplication::translate("Errors", "This YubiKey holds this group's recovery key already.");
    else if (d.contains(QStringLiteral("retired PIV slot")))
        m = QCoreApplication::translate("Errors", "Every place for keys on this YubiKey is in use. Use another YubiKey or the sheet.");
    else if (d.contains(QStringLiteral("two recovery keys for this group")) || d.contains(QStringLiteral("more than one group")))
        m = QCoreApplication::translate("Errors", "This YubiKey holds two recovery keys for this group. Use the sheet instead.");
    else if (d.contains(QStringLiteral("management key")))
        m = QCoreApplication::translate("Errors", "The app cannot use this YubiKey's management key. Use the printed sheet instead.");
    else if (d.contains(QStringLiteral("two YubiKeys")))
        m = QCoreApplication::translate("Errors", "Two YubiKeys are plugged in. Leave only one and try again.");
    else if (d.contains(QStringLiteral("no YubiKey found")))
        m = QCoreApplication::translate("Errors", "No YubiKey is plugged in. Plug it into the USB-C port and try again.");
    else
        m = QCoreApplication::translate("Errors", "The YubiKey did not answer as expected. Plug it in again and try again.");
    return {m, f.details.isEmpty() ? f.message : f.message + QStringLiteral(": ") + f.details};
}

// The error of a failed state of a process.
Failure failureOf(const cbb_api_v1_ProcessState &st)
{
    if (st.state.failed.has_error)
        return Api::failure(st.state.failed.error);
    return {QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("process: failed with no error")};
}

// A card answer of a process: the PIN, through the system's pcscd.
void cardAnswer(cbb_api_v1_Request &r, const QString &pin, Api::Arena &a)
{
    r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_card_tag;
    r.op.process_answer.answer.card.pin = a.str(pin);
    r.op.process_answer.answer.card.transport = a.str(QStringLiteral("pcsc"));
}

} // namespace

App::App(QObject *parent)
    : QObject(parent), m_os(OsInfo::current()), m_invite(&m_node), m_startLanguage(language())
{
    // A change asked of a device waits for its answer, whatever it is.
    connect(this, &App::managed, this, [this](const QString &, const QString &device, bool) {
        if (m_waitingFor == device) {
            m_waitingFor.clear();
            emit waitingChanged();
        }
    });
    Failure failure;
    m_core = Core::versionLine(&failure);
    if (!failure.isNull())
        show(Errors::shown(failure));
    Errors::log(QStringLiteral("start: CBB %1, %2, %3").arg(version(), m_core.isEmpty() ? QStringLiteral("no core") : m_core, system()));
    // The made-up group of the screenshots is not the phone's to remember.
    connect(&m_node, &Member::devicesChanged, this, [this]() {
        if (!m_showcase)
            m_events.observe(m_node.devices());
    });
    connect(&m_node, &Member::groupChanged, this, &App::groupChanged);
    // The group removed this phone: it leaves the group by itself (D-141),
    // deleting the group's keys and files, and is ready to join again.
    connect(&m_node, &Member::leaveDue, this, [this]() {
        if (m_busy || m_showcase)
            return;
        Errors::log(QStringLiteral("group: this phone was removed from its group; it leaves the group"));
        leave(false);
        // A leave that went through leaves no error behind.
        if (m_error.isEmpty() && m_leaveRemoves.isEmpty())
            show(QCoreApplication::translate("App", "This phone was removed from the group. It can join a group again."));
    });
    // The admin token stays logged in only while the app is on the screen,
    // and is logged out once unused for five minutes, which adminPinHeld
    // checks.
    auto *pinCheck = new QTimer(this);
    connect(pinCheck, &QTimer::timeout, this, [] { KeyStore::adminPinHeld(); });
    pinCheck->start(30 * 1000);
    connect(qGuiApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
        if (state != Qt::ApplicationActive)
            KeyStore::dropAdminPin();
        else if (m_startFailed)
            setUpKey(); // the key store may answer now, when it did not at the start
    });
    // Reports that waited for the network go now, and one that waits for
    // the person's answer is asked about.
    Engine::setTools(phoneOs(), m_os.version);
    QTimer::singleShot(0, this, [this]() { m_bugs.send(); });
    // Something in the engine broke; it starts its member again by itself.
    // The user sees what broke, the details only in debug mode
    // (Errors::showDetails).
    connect(&m_node, &Member::panicked, this, [this](const QString &details) {
        show(Errors::shown({QCoreApplication::translate("Errors", "Something in CBB broke. It starts again."), details}));
        // In release mode the app asks to send a report (Bugs); in debug
        // mode the error shows whole and nothing is asked.
        if (!Errors::showDetails()) {
            QJsonArray names;
            for (const QVariant &d : m_node.devices())
                names.append(d.toMap().value(QStringLiteral("name")).toString());
            m_bugs.file(QJsonObject{{QStringLiteral("kind"), QStringLiteral("panic")},
                                    {QStringLiteral("name"), QStringLiteral("panic")},
                                    {QStringLiteral("message"), QStringLiteral("Something in CBB broke, and it started again.")},
                                    {QStringLiteral("details"), details},
                                    {QStringLiteral("model"), QSysInfo::prettyProductName()},
                                    {QStringLiteral("arch"), QSysInfo::currentCpuArchitecture()},
                                    {QStringLiteral("names"), names}});
        }
    });
    // A phone that joined, on the local network or from afar: the engine runs the group.
    connect(&m_joiner, &Joiner::joined, &m_node, &Member::joined);
    connect(&m_join, &Join::joined, &m_node, &Member::joined);
    connect(&m_window, &PairWindow::admitted, &m_node, &Member::pollDevices);
    connect(&m_window, &PairWindow::pinNeeded, this, [this]() {
        askPin([this]() { openWindow(); },
               [this]() { m_window.fail({QCoreApplication::translate("Errors", "Adding a device needs the admin PIN."), QStringLiteral("window: no PIN")}); });
    });
    connect(&m_invite, &Invite::pinNeeded, this, [this](bool answering) {
        if (answering)
            askPin([this]() { m_invite.answer(true); }, [this]() { m_invite.answer(false); });
        else
            askPin([this]() { startInvite(m_inviteSeconds); });
    });
    connect(&m_create, &Process::state, this, &App::onCreated);
    connect(&m_create, &Process::refused, this, [this](const Failure &f, bool pinNeeded) {
        m_busy = false;
        emit keyChanged();
        if (m_sealing) {
            m_sealing = false;
            show(Errors::shown(cardFailure(f)));
            emit cardSealed(false);
            return;
        }
        if (pinNeeded && askPin([this]() { makeGroup(); }))
            return;
        show(Errors::shown(f));
    });
    connect(&m_change, &Process::state, this, &App::onChange);
    connect(&m_change, &Process::refused, this, [this](const Failure &f, bool pinNeeded) {
        m_busy = false;
        emit keyChanged();
        if (m_changeConfirming) {
            m_changeConfirming = false;
            const QVariantMap recovery = m_changeRecovery;
            const QStringList leaveOut = m_changeLeaveOut;
            if (pinNeeded && askPin([this, recovery, leaveOut]() { changeRoot(recovery, leaveOut, true); },
                                    [this]() { emit rootChangedHere(false); }))
                return;
            show(Errors::shown(f));
            emit rootChangedHere(false);
            return;
        }
        const bool card = m_changeRecovery.contains(QStringLiteral("card"));
        show(Errors::shown(card ? cardFailure(f) : f));
        if (card)
            emit cardOpened(false);
        emit changePreviewed(false, QVariantList(), false);
        m_change.close();
    });
}

QString App::version() const
{
    return QCoreApplication::applicationVersion();
}

QString App::system() const
{
    if (m_os.id.isEmpty())
        return QStringLiteral("unknown");
    return QStringLiteral("%1 %2").arg(m_os.name.isEmpty() ? m_os.id : m_os.name, m_os.version);
}

void App::setUpKey()
{
    if (m_busy)
        return;
    m_busy = true;
    emit keyChanged();
    auto *thread = new KeyThread;
    connect(thread, &QThread::finished, this, [this, thread]() {
        const KeyStore::Key key = thread->key;
        m_folderKey = thread->folderKey;
        if (thread->erased)
            Errors::log(thread->erasing.isEmpty() ? QStringLiteral("group: the group of CBB 0.6 is erased")
                                                  : QStringLiteral("group: erasing the group of CBB 0.6 left: %1").arg(thread->erasing));
        if (!thread->folderFailure.isNull())
            Errors::log(QStringLiteral("key: the folder's key: %1 | %2").arg(thread->folderFailure.message, thread->folderFailure.details));
        thread->deleteLater();
        m_busy = false;
        if (key.state == KeyStore::State::Ready) {
            m_keyLevel = KeyStore::store();
            m_publicKey = key.publicKey;
            m_keyFingerprint = QString::fromLatin1(QCryptographicHash::hash(key.publicKey, QCryptographicHash::Sha256).left(8).toHex());
            Errors::log(QStringLiteral("key: %1 %2 key %3").arg(key.created ? QStringLiteral("made") : QStringLiteral("found"), m_keyLevel, m_keyFingerprint));
            show(QString());
            startMember();
            refreshAdminPin();
        } else {
            // Aurora 5 without OP-TEE (the emulator) has no key: its file
            // key at level 3 needs the user's consent, which comes later.
            m_keyLevel = QStringLiteral("none");
            m_keyFingerprint.clear();
            m_startFailed = true;
            show(Errors::shown(key.failure));
        }
        emit keyChanged();
    });
    thread->start();
}

void App::stopJoin()
{
    m_join.stop();
}

void App::startInvite(int seconds)
{
    if (!m_node.admin()) {
        m_invite.fail({QCoreApplication::translate("Errors", "Only an admin makes an invitation: an admin phone here, or cbb invite on an admin computer."),
                       QStringLiteral("invite: not an admin")});
        return;
    }
    m_inviteSeconds = seconds;
    if (askPin([this, seconds]() { startInvite(seconds); }))
        return;
    m_invite.open(seconds);
}

void App::startJoinByInvite(const QString &text)
{
    if (!m_node.engine()) {
        show(Errors::shown({QCoreApplication::translate("Errors", "The phone has no key yet."), QStringLiteral("join: no key")}));
        return;
    }
    if (m_node.running()) {
        show(Errors::shown({QCoreApplication::translate("Errors", "This phone is in a group already. Leave it first to join another."),
                            QStringLiteral("join: in a group")}));
        return;
    }
    m_join.startInvite(m_node.engine(), text, phoneName());
}

void App::manage(const QString &action, const QString &device, const QString &name, int forMinutes)
{
    const uint64_t forMs = uint64_t(qMax(0, forMinutes)) * 60 * 1000;
    std::function<void(cbb_api_v1_Request &, Api::Arena &)> build;
    if (action == QStringLiteral("remove")) {
        build = [device](cbb_api_v1_Request &r, Api::Arena &a) {
            r.which_op = cbb_api_v1_Request_members_remove_tag;
            r.op.members_remove.device = a.id(device);
        };
    } else if (action == QStringLiteral("rename")) {
        build = [device, name](cbb_api_v1_Request &r, Api::Arena &a) {
            r.which_op = cbb_api_v1_Request_devices_display_name_tag;
            r.op.devices_display_name.device = a.id(device);
            r.op.devices_display_name.name = a.str(name);
        };
    } else if (action == QStringLiteral("freeze") || action == QStringLiteral("thaw")) {
        const bool freeze = action == QStringLiteral("freeze");
        build = [device, freeze](cbb_api_v1_Request &r, Api::Arena &a) {
            if (freeze) {
                r.which_op = cbb_api_v1_Request_admins_freeze_tag;
                r.op.admins_freeze.device = a.id(device);
            } else {
                r.which_op = cbb_api_v1_Request_admins_thaw_tag;
                r.op.admins_thaw.device = a.id(device);
            }
        };
    } else if (action == QStringLiteral("make_admin")) {
        build = [device](cbb_api_v1_Request &r, Api::Arena &a) {
            r.which_op = cbb_api_v1_Request_admins_make_tag;
            r.op.admins_make.device = a.id(device);
        };
    } else if (action == QStringLiteral("hub")) {
        build = [device](cbb_api_v1_Request &r, Api::Arena &a) {
            r.which_op = cbb_api_v1_Request_away_serve_tag;
            r.op.away_serve.device = a.id(device);
            r.op.away_serve.on = true;
        };
    } else if (action == QStringLiteral("hub_off")) {
        // The person saw whether the group keeps another hub.
        build = [device](cbb_api_v1_Request &r, Api::Arena &a) {
            r.which_op = cbb_api_v1_Request_away_serve_tag;
            r.op.away_serve.device = a.id(device);
            r.op.away_serve.on = false;
            r.op.away_serve.force = true;
        };
    } else if (action == QStringLiteral("mute") || action == QStringLiteral("unmute") || action == QStringLiteral("sync_off")
               || action == QStringLiteral("sync_on")) {
        build = [device, action, forMs](cbb_api_v1_Request &r, Api::Arena &a) {
            r.which_op = cbb_api_v1_Request_command_send_tag;
            cbb_api_v1_CommandSend &c = r.op.command_send;
            c.device = a.id(device);
            if (action == QStringLiteral("mute")) {
                c.which_command = cbb_api_v1_CommandSend_mute_tag;
                c.command.mute.for_ms = forMs;
            } else if (action == QStringLiteral("unmute")) {
                c.which_command = cbb_api_v1_CommandSend_unmute_tag;
            } else if (action == QStringLiteral("sync_off")) {
                c.which_command = cbb_api_v1_CommandSend_sync_off_tag;
                c.command.sync_off.for_ms = forMs;
            } else {
                c.which_command = cbb_api_v1_CommandSend_sync_on_tag;
            }
        };
    } else {
        show(Errors::shown({QCoreApplication::translate("Errors", "This build of CBB is broken."), QStringLiteral("manage: no action %1").arg(action)}));
        emit managed(action, device, false);
        return;
    }
    static const QStringList waits = {QStringLiteral("rename"), QStringLiteral("freeze"), QStringLiteral("thaw"),
                                      QStringLiteral("make_admin"), QStringLiteral("hub"), QStringLiteral("hub_off")};
    if (waits.contains(action)) {
        // Nothing goes twice while the device has not answered.
        if (m_waitingFor == device)
            return;
        m_waitingFor = device;
        emit waitingChanged();
    }
    runAdmin(action, device, build, nullptr);
}

// What to do about a command a device refused, by the catalogue's word
// (docs/reference/errors.md, "Refused commands"), with the device by name.
static QString refusal(const QString &why, const QString &name)
{
    const QString d = name.isEmpty() ? QCoreApplication::translate("Errors", "The device") : name;
    const auto tr = [](const char *text) { return QCoreApplication::translate("Errors", text); };
    if (why == QLatin1String("paste_off"))
        return tr("Remote paste is off on %1. Turn it on there: Settings, Advanced, Paste from other devices.").arg(d);
    if (why == QLatin1String("enter_off"))
        return tr("%1 does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices.").arg(d);
    if (why == QLatin1String("console_off"))
        return tr("Only a text console is open on %1, and pasting into consoles is off there.").arg(d);
    if (why == QLatin1String("app_closed"))
        return tr("Open the CBB app on %1. On a Mac, also allow it in System Settings, Privacy & Security, Accessibility.").arg(d);
    if (why == QLatin1String("no_target"))
        return tr("Nothing on %1 can paste now: no one is signed in, or CBB does not run there.").arg(d);
    if (why == QLatin1String("locked"))
        return tr("%1 is locked, or no one is at it. Unlock it and try again.").arg(d);
    if (why == QLatin1String("busy"))
        return tr("%1 did not answer in time. Try again.").arg(d);
    if (why == QLatin1String("too_many"))
        return tr("Too many at once for %1. Wait a moment and try again.").arg(d);
    if (why == QLatin1String("secrets_stopped"))
        return tr("Secrets are paused in the group until the main device decides.");
    if (why == QLatin1String("copy_missing"))
        return tr("The images or files did not reach %1. Try again.").arg(d);
    if (why == QLatin1String("action_off"))
        return tr("This quick action is off on %1. Its user turns it on there with sudo cbb action enable.").arg(d);
    if (why == QLatin1String("action_missing"))
        return tr("%1 has no such quick action.").arg(d);
    if (why == QLatin1String("action_not_for_you"))
        return tr("%1 runs this quick action only for other devices.").arg(d);
    if (why == QLatin1String("action_key_in_file"))
        return tr("%1 runs this quick action only for devices whose keys are in hardware.").arg(d);
    if (why == QLatin1String("hub_off"))
        return tr("%1 becomes a hub once Internet is turned on there.").arg(d);
    if (why == QLatin1String("not_a_hub"))
        return tr("%1 cannot be a hub.").arg(d);
    if (why == QLatin1String("no_command"))
        return tr("%1 does not have this command.").arg(d);
    if (why == QLatin1String("no_answer"))
        return tr("No answer from %1. It may have done it: look before you try again.").arg(d);
    return tr("%1 refused it.").arg(d);
}

void App::runAdmin(const QString &action, const QString &device, std::function<void(cbb_api_v1_Request &, Api::Arena &)> build,
                   std::function<void(const Api::Response &)> done)
{
    if (!m_node.admin() || !m_node.running()) {
        show(Errors::shown({QCoreApplication::translate("Errors", "Only an admin of the group changes its devices."),
                            QStringLiteral("manage: not an admin or no group")}));
        emit managed(action, device, false);
        return;
    }
    if (m_busy)
        return;
    const auto again = [this, action, device, build, done]() { runAdmin(action, device, build, done); };
    const auto cancel = [this, action, device]() { emit managed(action, device, false); };
    if (askPin(again, cancel))
        return;
    m_busy = true;
    emit keyChanged();
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(0);
    build(r, a);
    EngineThread::launch(m_node.engine(), r, this, [this, action, device, again, cancel, done](EngineThread &t) {
        m_busy = false;
        emit keyChanged();
        Failure failure = t.failure;
        if (!failure.isNull() && t.pinNeeded && askPin(again, cancel))
            return;
        // A command the device refused answers with its reason.
        if (failure.isNull() && t.response->which_result == cbb_api_v1_Response_command_send_tag) {
            const cbb_api_v1_CommandSendResult &c = t.response->result.command_send;
            if (c.status == cbb_api_v1_CommandStatus_REFUSED_BY_TARGET) {
                // What to do about it, by the catalogue's word; the device's
                // own text goes to the log and the details.
                const QString why = Api::text(c.why);
                failure = Failure{refusal(why, m_node.deviceName(device)),
                                  QStringLiteral("manage: refused: %1: %2").arg(why, Api::text(c.reason))};
            } else if (c.status != cbb_api_v1_CommandStatus_DONE) {
                failure = Failure{QCoreApplication::translate("Errors", "The device did not take the command."),
                                  QStringLiteral("manage: status %1: %2").arg(int(c.status)).arg(Api::text(c.reason))};
            }
        }
        // A command the device did not do, as the engine says it (code
        // commands/not_done, with the reason), such as an offline device.
        if (!failure.isNull() && failure.code == QStringLiteral("commands/not_done"))
            failure.message = QCoreApplication::translate("Errors", "The device did not take the command.");
        // A hub command the computer refused: the engine's code command/<word>.
        if (!failure.isNull() && failure.code.startsWith(QStringLiteral("command/"))) {
            const QString word = failure.code.mid(int(sizeof("command/")) - 1);
            failure.message = refusal(word == QStringLiteral("refused") ? QString() : word, m_node.deviceName(device));
        }
        if (!failure.isNull()) {
            show(Errors::shown(failure));
            emit managed(action, device, false);
            return;
        }
        Errors::log(QStringLiteral("manage: %1 %2").arg(action, device));
        show(QString());
        if (done)
            done(t.response);
        m_node.pollDevices();
        emit managed(action, device, true);
    }, true);
}

void App::changePreview(const QVariantMap &recovery, const QStringList &leaveOut)
{
    if (m_node.isRoot() || !m_node.running())
        return;
    m_changeLeaveOut = leaveOut;
    m_changeLeaveSent = false;
    if (m_change.active()) {
        // Who stays, again: the engine writes the list anew.
        Api::Arena a;
        cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
        r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_leave_out_tag;
        cbb_api_v1_ProcessAnswer_LeaveOut &l = r.op.process_answer.answer.leave_out;
        l.devices_count = pb_size_t(leaveOut.size());
        l.devices = static_cast<pb_bytes_array_t **>(a.array(size_t(leaveOut.size()), sizeof(pb_bytes_array_t *)));
        for (int i = 0; i < leaveOut.size(); ++i)
            l.devices[i] = a.id(leaveOut.at(i));
        m_changeLeaveSent = true;
        m_busy = true;
        emit keyChanged();
        m_change.answer(r);
        return;
    }
    m_changeRecovery = recovery;
    m_busy = true;
    emit keyChanged();
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
    r.op.process_open.which_kind = cbb_api_v1_ProcessOpen_change_root_tag;
    m_change.open(m_node.engine(), r);
}

void App::openCard(const QString &pin, const QStringList &leaveOut)
{
    if (m_busy)
        return;
    m_change.close();
    changePreview(QVariantMap{{QStringLiteral("card"), pin}}, leaveOut);
}

void App::answerRecovery()
{
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
    if (m_changeRecovery.contains(QStringLiteral("card"))) {
        cardAnswer(r, m_changeRecovery.value(QStringLiteral("card")).toString(), a);
        // The PIN goes to the card once.
        m_changeRecovery.insert(QStringLiteral("card"), QString());
    } else {
        r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_sheet_tag;
        cbb_api_v1_ProcessAnswer_Sheet &sh = r.op.process_answer.answer.sheet;
        if (m_changeRecovery.contains(QStringLiteral("qr"))) {
            sh.which_sheet = cbb_api_v1_ProcessAnswer_Sheet_qr_tag;
            sh.sheet.qr = a.str(m_changeRecovery.value(QStringLiteral("qr")).toString());
        } else {
            sh.which_sheet = cbb_api_v1_ProcessAnswer_Sheet_text_tag;
            sh.sheet.text = a.str(m_changeRecovery.value(QStringLiteral("text")).toString());
        }
    }
    m_change.answer(r);
}

void App::onChange(const cbb_api_v1_ProcessState &st)
{
    switch (st.which_state) {
    case cbb_api_v1_ProcessState_need_key_tag:
        answerRecovery();
        return;
    case cbb_api_v1_ProcessState_preview_tag: {
        if (!m_changeLeaveSent && !m_changeLeaveOut.isEmpty()) {
            // The devices the page leaves out from the start.
            const QStringList leaveOut = m_changeLeaveOut;
            changePreview(m_changeRecovery, leaveOut);
            return;
        }
        m_busy = false;
        emit keyChanged();
        if (m_changeRecovery.contains(QStringLiteral("card")) && !m_changeLeaveSent)
            emit cardOpened(true);
        const cbb_api_v1_ProcessState_Preview &p = st.state.preview;
        QVariantList rows;
        for (pb_size_t i = 0; i < p.rows_count; ++i) {
            const cbb_api_v1_ProcessState_Preview_Row &row = p.rows[i];
            rows << QVariantMap{
                {QStringLiteral("device"), row.has_device ? Api::hex(row.device.id) : QString()},
                {QStringLiteral("name"), row.has_device ? Api::text(row.device.name) : QString()},
                {QStringLiteral("os"), Api::text(row.os)},
                {QStringLiteral("outcome"), Api::text(row.outcome)},
            };
        }
        show(QString());
        emit changePreviewed(true, rows, p.waiting);
        return;
    }
    case cbb_api_v1_ProcessState_done_tag:
        m_busy = false;
        m_changeConfirming = false;
        m_changeRecovery.clear();
        emit keyChanged();
        Errors::log(QStringLiteral("change root: this phone is the group's root now, by the recovery key"));
        show(QString());
        m_node.joined();
        emit groupChanged();
        emit rootChangedHere(true);
        return;
    case cbb_api_v1_ProcessState_failed_tag: {
        if (st.state.failed.retry)
            return;
        m_busy = false;
        emit keyChanged();
        const bool confirming = m_changeConfirming;
        const bool card = m_changeRecovery.contains(QStringLiteral("card"));
        m_changeConfirming = false;
        show(Errors::shown(card && !confirming ? cardFailure(failureOf(st)) : failureOf(st)));
        if (confirming) {
            emit rootChangedHere(false);
        } else {
            if (card)
                emit cardOpened(false);
            emit changePreviewed(false, QVariantList(), false);
        }
        return;
    }
    case cbb_api_v1_ProcessState_closed_tag:
        m_busy = false;
        emit keyChanged();
        return;
    default:
        return;
    }
}

void App::changeRoot(const QVariantMap &recovery, const QStringList &leaveOut, bool overWaiting)
{
    Q_UNUSED(recovery);
    Q_UNUSED(leaveOut);
    // The engine writes over a change that waits as the preview said; the
    // page asked the person first (overWaiting).
    Q_UNUSED(overWaiting);
    if (m_node.isRoot() || !m_change.active() || m_busy)
        return;
    // The admin key in the TEE, behind its PIN, becomes the root key.
    if (askPin([this, recovery, leaveOut, overWaiting]() { changeRoot(recovery, leaveOut, overWaiting); },
               [this]() { emit rootChangedHere(false); }))
        return;
    m_busy = true;
    m_changeConfirming = true;
    emit keyChanged();
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
    r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_confirm_tag;
    r.op.process_answer.answer.confirm = true;
    m_change.answer(r, true);
}

void App::cancelChangeRoot()
{
    m_change.close();
    m_changeRecovery.clear();
    m_changeLeaveOut.clear();
    m_changeConfirming = false;
    if (m_busy) {
        m_busy = false;
        emit keyChanged();
    }
}

void App::paste(const QString &device, const QString &text, bool enter, bool secret)
{
    // An empty field sends what the phone's clipboard holds.
    const QString out = text.isEmpty() ? QGuiApplication::clipboard()->text() : text;
    if (out.isEmpty()) {
        show(Errors::shown({tr("The clipboard holds no text."), QStringLiteral("paste: the clipboard is empty")}));
        emit managed(QStringLiteral("paste"), device, false);
        return;
    }
    runAdmin(QStringLiteral("paste"), device,
             [device, out, enter, secret](cbb_api_v1_Request &r, Api::Arena &a) {
                 r.which_op = cbb_api_v1_Request_command_send_tag;
                 cbb_api_v1_CommandSend &c = r.op.command_send;
                 c.device = a.id(device);
                 c.which_command = cbb_api_v1_CommandSend_paste_tag;
                 c.command.paste.which_what = cbb_api_v1_CommandSend_Paste_text_tag;
                 c.command.paste.what.text = a.str(out);
                 c.command.paste.secret = secret;
                 c.command.paste.enter = enter;
             },
             nullptr);
}

void App::pasteFiles(const QString &device, const QStringList &files, bool enter)
{
    if (m_busy || files.isEmpty())
        return;
    QStringList paths;
    for (const QString &f : files) {
        const QUrl url(f);
        paths.append(url.isLocalFile() ? url.toLocalFile() : f);
    }
    Failure failure;
    const QString copy = m_node.copyFiles(paths, &failure);
    if (copy.isEmpty()) {
        if (failure.isNull())
            failure = Failure{tr("There is nothing to send: no file could be read."), QStringLiteral("paste: no copy")};
        show(Errors::shown(failure));
        emit managed(QStringLiteral("paste"), device, false);
        return;
    }
    // The device waits for the copy, then pastes it with its paste keys.
    runAdmin(QStringLiteral("paste"), device,
             [device, copy, enter](cbb_api_v1_Request &r, Api::Arena &a) {
                 r.which_op = cbb_api_v1_Request_command_send_tag;
                 cbb_api_v1_CommandSend &c = r.op.command_send;
                 c.device = a.id(device);
                 c.which_command = cbb_api_v1_CommandSend_paste_tag;
                 c.command.paste.which_what = cbb_api_v1_CommandSend_Paste_copy_tag;
                 c.command.paste.what.copy = a.id(copy);
                 c.command.paste.enter = enter;
             },
             nullptr);
}

void App::setGroupKeyLevel(const QString &level)
{
    if (!m_node.isRoot())
        return;
    cbb_api_v1_KeyLevel l = cbb_api_v1_KeyLevel_KEY_HARDWARE;
    if (level == QStringLiteral("proven"))
        l = cbb_api_v1_KeyLevel_KEY_PROVEN;
    runAdmin(QStringLiteral("key_level"), QString(),
             [l](cbb_api_v1_Request &r, Api::Arena &) {
                 r.which_op = cbb_api_v1_Request_group_key_level_tag;
                 r.op.group_key_level.level = l;
             },
             nullptr);
}

void App::setGroupTtl(double ttlMs, double secretTtlMs)
{
    runAdmin(QStringLiteral("ttl"), QString(),
             [ttlMs, secretTtlMs](cbb_api_v1_Request &r, Api::Arena &) {
                 r.which_op = cbb_api_v1_Request_group_lifetimes_tag;
                 cbb_api_v1_GroupLifetimes &l = r.op.group_lifetimes;
                 l.has_copy_ms = ttlMs > 0;
                 l.copy_ms = ttlMs > 0 ? uint64_t(ttlMs) : 0;
                 l.has_secret_ms = secretTtlMs > 0;
                 l.secret_ms = secretTtlMs > 0 ? uint64_t(secretTtlMs) : 0;
             },
             nullptr);
}

void App::setRelay(const QString &address, const QString &key)
{
    if (!m_node.isRoot()) {
        show(Errors::shown({QCoreApplication::translate("RelayPage", "The group's main device sets the relay for every device; this phone meets the others there while sync over the internet is on."),
                            QStringLiteral("relay: only the root sets the group's relay")}));
        emit relaySet(false);
        return;
    }
    if (m_busy)
        return;
    const QString a = address.trimmed(), k = key.trimmed();
    // runAdmin tells managed() either way; relaySet follows it.
    auto conn = QSharedPointer<QMetaObject::Connection>::create();
    *conn = connect(this, &App::managed, this, [this, conn, a](const QString &action, const QString &, bool ok) {
        if (action != QLatin1String("relay"))
            return;
        disconnect(*conn);
        if (ok)
            Errors::log(a.isEmpty() ? QStringLiteral("relay: the group meets at no relay") : QStringLiteral("relay: the group meets at %1").arg(a));
        m_node.pollAway();
        emit relaySet(ok);
    });
    runAdmin(QStringLiteral("relay"), QString(),
             [a, k](cbb_api_v1_Request &r, Api::Arena &arena) {
                 r.which_op = cbb_api_v1_Request_away_relays_tag;
                 cbb_api_v1_AwayRelays &relays = r.op.away_relays;
                 // The root setting it is the person's consent to the relay.
                 relays.consent = true;
                 if (a.isEmpty())
                     return;
                 relays.relays_count = 1;
                 relays.relays = static_cast<char **>(arena.array(1, sizeof(char *)));
                 relays.relays[0] = arena.str(a + QLatin1Char(' ') + k);
             },
             nullptr);
}

void App::renewPeriod()
{
    if (!m_node.isRoot())
        return;
    runAdmin(QStringLiteral("period"), QString(),
             [](cbb_api_v1_Request &r, Api::Arena &) { r.which_op = cbb_api_v1_Request_host_period_tag; },
             [this](const Api::Response &) {
                 Errors::log(QStringLiteral("servers: signed the next period of the server keys"));
                 m_node.pollAway();
             });
}

void App::sealCard(const QString &pin)
{
    if (!m_create.active() || m_recoveryText.isEmpty() || m_busy)
        return;
    m_busy = true;
    m_sealing = true;
    emit keyChanged();
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
    cardAnswer(r, pin, a);
    m_create.answer(r);
}

QString App::saveSheet()
{
    if (m_recoveryText.isEmpty() || m_recoveryModules.isEmpty())
        return QString();
    const QString dir = QStandardPaths::writableLocation(QStandardPaths::DocumentsLocation);
    const QString name = QCoreApplication::translate("RecoveryPage", "CBB recovery key");
    QString path = dir + QLatin1Char('/') + name + QStringLiteral(".pdf");
    for (int n = 2; QFile::exists(path); ++n)
        path = dir + QLatin1Char('/') + name + QStringLiteral(" (%1).pdf").arg(n);
    QPdfWriter pdf(path);
    pdf.setPageSize(QPageSize(QPageSize::A4));
    pdf.setResolution(300);
    pdf.setTitle(name);
    QPainter p;
    if (!QDir().mkpath(dir) || !p.begin(&pdf)) {
        show(Errors::shown(Failure{QCoreApplication::translate("Errors", "The phone could not save the sheet."), QStringLiteral("recovery: cannot write %1").arg(path)}));
        return QString();
    }
    const int width = pdf.width();
    const int margin = 150;
    int y = margin;
    auto text = [&](const QString &s, int pt, bool bold, bool mono) {
        QFont f(mono ? QStringLiteral("monospace") : QString(), pt);
        f.setBold(bold);
        if (mono)
            f.setStyleHint(QFont::Monospace);
        p.setFont(f);
        const QRect r = p.boundingRect(QRect(margin, y, width - 2 * margin, 100000), Qt::TextWordWrap, s);
        p.drawText(r, Qt::TextWordWrap, s);
        y = r.bottom() + 60;
    };
    p.setPen(Qt::black);
    text(name, 20, true, false);
    // The QR code, from the core's modules, on white with its quiet zone.
    const int count = m_recoveryModules.size();
    const int side = qMin(width - 2 * margin, 1100);
    const int cell = side / (count + 8);
    const int left = (width - cell * (count + 8)) / 2;
    for (int row = 0; row < count; ++row)
        for (int col = 0; col < m_recoveryModules.at(row).size(); ++col)
            if (m_recoveryModules.at(row).at(col) == QLatin1Char('1'))
                p.fillRect(left + (col + 4) * cell, y + (row + 4) * cell, cell, cell, Qt::black);
    y += cell * (count + 8) + 60;
    text(m_recoveryText, 14, true, true);
    text(QCoreApplication::translate("RecoveryPage", "Keep this sheet somewhere safe, away from your phones. Anyone who has it and a device of the group can move your group to that device."), 11, false, false);
    p.end();
    Errors::log(QStringLiteral("recovery: the sheet saved as a PDF in Documents"));
    return path;
}

void App::forgetRecovery()
{
    // The sheet is shown once; nothing of the key stays in the app.
    m_recoveryText.fill(QLatin1Char('0'));
    m_recoveryText.clear();
    for (QString &row : m_recoveryModules)
        row.fill(QLatin1Char('0'));
    m_recoveryModules.clear();
    emit recoveryChanged();
    // The person kept the sheet, or chose to have no copy: the making ends.
    if (m_create.active() && !m_sealing) {
        cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_answer_tag);
        r.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_saved_tag;
        r.op.process_answer.answer.saved = true;
        m_create.answer(r);
    }
}

void App::makeGroup()
{
    if (m_busy || m_node.running())
        return;
    if (!m_node.engine()) {
        show(Errors::shown({QCoreApplication::translate("Errors", "The phone has no key yet."), QStringLiteral("group: no key")}));
        return;
    }
    if (askPin([this]() { makeGroup(); }))
        return;
    m_busy = true;
    emit keyChanged();
    // The admin key in the TEE stands as the group's root key, which the
    // engine signs the first records with.
    Api::Arena a;
    cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
    r.op.process_open.which_kind = cbb_api_v1_ProcessOpen_create_group_tag;
    r.op.process_open.kind.create_group.name = a.str(phoneName());
    m_create.open(m_node.engine(), r, true);
}

void App::onCreated(const cbb_api_v1_ProcessState &st)
{
    switch (st.which_state) {
    case cbb_api_v1_ProcessState_show_recovery_tag: {
        m_busy = false;
        emit keyChanged();
        // The recovery sheet, shown once and then forgotten (RecoveryPage).
        const cbb_api_v1_ProcessState_ShowRecovery &sheet = st.state.show_recovery;
        QStringList lines;
        for (pb_size_t i = 0; i < sheet.text_count; ++i)
            lines << Api::text(sheet.text[i]);
        m_recoveryText = lines.join(QLatin1Char('\n'));
        m_recoveryModules.clear();
        for (pb_size_t i = 0; i < sheet.modules_count; ++i)
            m_recoveryModules << Api::text(sheet.modules[i]);
        // The group runs from now on.
        m_node.joined();
        Errors::log(QStringLiteral("group: made %1 as its root").arg(m_node.group().left(16)));
        show(QString());
        emit groupChanged();
        emit recoveryChanged();
        emit groupMade();
        return;
    }
    case cbb_api_v1_ProcessState_done_tag:
        if (m_sealing) {
            m_sealing = false;
            m_busy = false;
            emit keyChanged();
            Errors::log(QStringLiteral("yubikey: sealed the recovery key"));
            show(QString());
            emit cardSealed(true);
        }
        return;
    case cbb_api_v1_ProcessState_failed_tag:
        if (st.state.failed.retry)
            return;
        m_busy = false;
        emit keyChanged();
        if (m_sealing) {
            m_sealing = false;
            show(Errors::shown(cardFailure(failureOf(st))));
            emit cardSealed(false);
            return;
        }
        show(Errors::shown(failureOf(st)));
        return;
    default:
        return;
    }
}

void App::openWindow()
{
    if (!m_node.admin()) {
        m_window.fail({QCoreApplication::translate("Errors", "Only an admin of the group adds devices."), QStringLiteral("window: not an admin")});
        return;
    }
    if (askPin([this]() { openWindow(); },
               [this]() { m_window.fail({QCoreApplication::translate("Errors", "Adding a device needs the admin PIN."), QStringLiteral("window: no PIN")}); }))
        return;
    if (!m_node.running()) {
        m_window.fail({QCoreApplication::translate("Errors", "The phone is not connected to its group yet. Try again in a moment."),
                       QStringLiteral("member: not running")});
        return;
    }
    m_window.open(m_node.engine());
}

void App::joinByWindow(const QString &text)
{
    if (m_node.running())
        return;
    if (!m_node.engine()) {
        m_joiner.fail({QCoreApplication::translate("Errors", "The phone has no key yet."), QStringLiteral("joiner: no key")});
        return;
    }
    const QString t = text.trimmed();
    QString digits = t;
    digits.remove(QLatin1Char(' '));
    static const QRegularExpression six(QStringLiteral("^[0-9]{6}$"));
    if (six.match(digits).hasMatch())
        m_joiner.start(m_node.engine(), QString(), digits, phoneName());
    else
        m_joiner.start(m_node.engine(), t, QString(), phoneName());
}

void App::leave(bool removingAll)
{
    if (m_busy)
        return;
    if (removingAll && askPin([this]() { leave(true); }))
        return;
    if (m_leavingNow)
        return;
    // The cover goes up first and paints before the engine's call, which
    // holds this thread while the phone tells its group.
    m_leavingNow = true;
    emit leavingChanged();
    QTimer::singleShot(50, this, [this, removingAll]() {
        leaveHere(removingAll);
        m_leavingNow = false;
        emit leavingChanged();
    });
}

void App::leaveHere(bool removingAll)
{
    m_leaveRemoves.clear();
    emit leaveRemovesChanged();
    Failure failure;
    QStringList others;
    QStringList missed;
    if (!m_node.leave(removingAll, &others, &missed, &failure)) {
        if (!others.isEmpty()) {
            m_leaveRemoves = others;
            emit leaveRemovesChanged();
            return;
        }
        show(Errors::shown(failure));
        return;
    }
    Errors::log(QStringLiteral("group: left"));
    m_events.forget();
    show(missed.isEmpty() ? QString()
                          : QCoreApplication::translate("App", "Left the group. These devices were not connected and keep the group until each one leaves it: %1.")
                                .arg(missed.join(QStringLiteral(", "))));
    emit groupChanged();

    // The keys go too (D-83): a phone that joined again with its old member
    // key would share it with its old device record, and removing that
    // record revokes the key, so the new one would go with it. The next key
    // is made right after, for the next join, and the engine starts again
    // with it.
    m_node.stop();
    m_publicKey.clear();
    m_keyFingerprint.clear();
    m_busy = true;
    emit keyChanged();
    auto *thread = new ForgetThread;
    connect(thread, &QThread::finished, this, [this, thread]() {
        const Failure failure = thread->failure;
        const bool ok = thread->ok;
        thread->deleteLater();
        m_busy = false;
        if (!ok) {
            emit keyChanged();
            show(Errors::shown(failure));
            return;
        }
        Errors::log(QStringLiteral("key: deleted the member and admin keys"));
        setUpKey();
    });
    thread->start();
}

bool App::askPin(std::function<void()> run, std::function<void()> cancel, const QString &reason)
{
    if (m_adminPin == QStringLiteral("unknown")) {
        // Before the first answer came: asked here, a short call to the TEE.
        const KeyStore::PinStatus status = KeyStore::adminPin();
        if (status.state != KeyStore::PinState::Failed)
            setAdminPin(pinStateName(status.state));
    }
    if (m_adminPin == QStringLiteral("none") || KeyStore::adminPinHeld())
        return false;
    if (m_adminPin == QStringLiteral("locked")) {
        show(Errors::shown({QCoreApplication::translate("Errors", "Seven wrong PINs locked the admin key for good; the phone stays in the group as a member."),
                            QStringLiteral("pin: locked")}));
        if (cancel)
            cancel();
        return true;
    }
    if (m_pinCancel)
        m_pinCancel();
    m_pinRun = std::move(run);
    m_pinCancel = std::move(cancel);
    emit pinNeeded(m_adminPin == QStringLiteral("not_set"), reason);
    return true;
}

void App::setAdminPin(const QString &state)
{
    if (state == m_adminPin)
        return;
    m_adminPin = state;
    Errors::log(QStringLiteral("pin: %1").arg(state));
    emit adminPinChanged();
}

void App::refreshAdminPin()
{
    auto *thread = new PinThread;
    connect(thread, &QThread::finished, this, [this, thread]() {
        const KeyStore::PinStatus status = thread->status;
        thread->deleteLater();
        if (status.state == KeyStore::PinState::Failed)
            Errors::log(QStringLiteral("pin: %1 (%2)").arg(status.failure.message, status.failure.details));
        setAdminPin(pinStateName(status.state));
    });
    thread->start();
}

void App::enterPin(const QString &pin)
{
    auto *thread = new PinThread;
    thread->job = PinThread::Enter;
    thread->pin = pin.toUtf8();
    connect(thread, &QThread::finished, this, [this, thread]() {
        const KeyStore::PinResult result = thread->result;
        const KeyStore::PinStatus status = thread->status;
        const Failure failure = thread->failure;
        thread->deleteLater();
        if (status.state != KeyStore::PinState::Failed)
            setAdminPin(pinStateName(status.state));
        switch (result) {
        case KeyStore::PinResult::Right: {
            emit pinAccepted();
            std::function<void()> run = std::move(m_pinRun);
            m_pinRun = nullptr;
            m_pinCancel = nullptr;
            if (run)
                run();
            return;
        }
        case KeyStore::PinResult::Wrong:
            Errors::log(QStringLiteral("pin: wrong, %1 tries left").arg(status.triesLeft));
            emit pinRefused(false, status.triesLeft);
            return;
        case KeyStore::PinResult::Locked:
            emit pinRefused(true, 0);
            cancelPin();
            show(Errors::shown({QCoreApplication::translate("Errors", "Seven wrong PINs locked the admin key for good; the phone stays in the group as a member."),
                                QStringLiteral("pin: locked")}));
            return;
        case KeyStore::PinResult::Failed:
            break;
        }
        emit pinRefused(false, -1);
        cancelPin();
        show(Errors::shown(failure));
    });
    thread->start();
}

void App::cancelPin()
{
    std::function<void()> cancel = std::move(m_pinCancel);
    m_pinRun = nullptr;
    m_pinCancel = nullptr;
    if (cancel)
        cancel();
}

bool App::pinAllowed(const QString &pin) const
{
    // The rule reads the UTF-8 bytes, which are wiped after it.
    QByteArray bytes = pin.toUtf8();
    const bool ok = PinRule::allows(bytes.constData(), size_t(bytes.size()));
    if (!bytes.isEmpty())
        std::memset(bytes.data(), 0, size_t(bytes.size()));
    return ok;
}

void App::changePin(const QString &old, const QString &pin)
{
    auto *thread = new PinThread;
    thread->job = PinThread::Change;
    thread->old = old.toUtf8();
    thread->pin = pin.toUtf8();
    connect(thread, &QThread::finished, this, [this, thread]() {
        const KeyStore::PinResult result = thread->result;
        const KeyStore::PinStatus status = thread->status;
        const Failure failure = thread->failure;
        thread->deleteLater();
        if (status.state != KeyStore::PinState::Failed)
            setAdminPin(pinStateName(status.state));
        if (result == KeyStore::PinResult::Failed)
            show(Errors::shown(failure));
        if (result == KeyStore::PinResult::Right)
            Errors::log(QStringLiteral("pin: changed"));
        emit pinChanged(result == KeyStore::PinResult::Right, result == KeyStore::PinResult::Locked,
                        result == KeyStore::PinResult::Wrong ? status.triesLeft : -1);
    });
    thread->start();
}

void App::showcase()
{
    m_showcase = true;
    const QString self = QStringLiteral("5e1f0c2a9d4b7e31");
    m_keyLevel = QStringLiteral("hardware");
    m_keyFingerprint = QStringLiteral("69b17d43c0a85e12");
    Errors::log(QStringLiteral("showcase: the made-up group"));
    emit keyChanged();
    // The App Store's group (apps/ios/CBB/App/Showcase.swift), this phone first.
    const auto device = [](const QString &id, const QString &name, const QString &role, const QString &os, bool online,
                           const QVariantMap &more) {
        QVariantMap d{{QStringLiteral("id"), id},           {QStringLiteral("name"), name},
                      {QStringLiteral("role"), role},       {QStringLiteral("os"), os},
                      {QStringLiteral("online"), online},   {QStringLiteral("listed"), true},
                      {QStringLiteral("mode"), QStringLiteral("shared")}};
        for (auto i = more.begin(); i != more.end(); ++i)
            d.insert(i.key(), i.value());
        return QVariant(d);
    };
    const QString member = QStringLiteral("member");
    m_node.showcase(self, QStringLiteral("b7fe60c5a3d2f9e8"), {
        device(self, QStringLiteral("ewok-aurora"), QStringLiteral("phone"), QStringLiteral("aurora"), true,
               {{QStringLiteral("self"), true}, {QStringLiteral("admin"), true}, {QStringLiteral("root"), true},
                {QStringLiteral("os_version"), QStringLiteral("5.1.5")}, {QStringLiteral("version"), version()}}),
        device(QStringLiteral("a41c9e07d25b6f83"), QStringLiteral("studio-mac"), member, QStringLiteral("macos"), true,
               {{QStringLiteral("admin"), true}, {QStringLiteral("caps"), QStringList{QStringLiteral("admin"), QStringLiteral("dials"), QStringLiteral("hub")}},
                {QStringLiteral("os_version"), QStringLiteral("26.1")}, {QStringLiteral("version"), version()}}),
        device(QStringLiteral("0d93b2f6e81c4a57"), QStringLiteral("thinkpad"), member, QStringLiteral("linux"), true,
               {{QStringLiteral("os_version"), QStringLiteral("Ubuntu 26.04")}, {QStringLiteral("version"), version()}}),
        device(QStringLiteral("c7e2058a1f9d3b64"), QStringLiteral("win-desk"), member, QStringLiteral("windows"), false,
               {{QStringLiteral("os_version"), QStringLiteral("11")}}),
        device(QStringLiteral("39fa6d1e0b72c845"), QStringLiteral("iphone"), QStringLiteral("phone"), QStringLiteral("ios"), true,
               {{QStringLiteral("admin"), true}}),
        device(QStringLiteral("e58b14c3a6f0d927"), QStringLiteral("steamdeck"), member, QStringLiteral("linux"), false,
               {{QStringLiteral("admin"), true}, {QStringLiteral("frozen"), true}, {QStringLiteral("os_version"), QStringLiteral("SteamOS 3.8")}}),
        device(QStringLiteral("72d0c94be3a15f68"), QStringLiteral("pi4"), member, QStringLiteral("linux"), true,
               {{QStringLiteral("os_version"), QStringLiteral("Raspberry Pi OS 13")}, {QStringLiteral("version"), version()}}),
    });
}

void App::startMember()
{
    if (m_publicKey.isEmpty() || m_node.engine())
        return;
    Engine::Config cfg;
    cfg.dir = Membership::engineDirectory();
    cfg.name = phoneName();
    cfg.os = phoneOs();
    cfg.osVersion = system();
    cfg.version = version();
    cfg.deviceKey = m_publicKey;
    cfg.folderKey = m_folderKey;
    cfg.keysInFile = KeyStore::store() == QStringLiteral("file");
    // The recovery key on a YubiKey, through the system's pcscd.
    cfg.host << QStringLiteral("recovery.card");
    Failure failure;
    m_startFailed = !m_node.start(cfg, &failure);
    if (m_startFailed)
        show(Errors::shown(failure));
}

QString App::phoneOs() const
{
    return m_os.isAurora() ? QStringLiteral("aurora") : QStringLiteral("sailfish");
}

QString App::phoneName() const
{
    QString name = QSysInfo::machineHostName();
    if (name.isEmpty() || name.toUtf8().size() > 64)
        name = m_os.isAurora() ? QStringLiteral("Aurora OS phone") : QStringLiteral("Sailfish OS phone");
    return name;
}

void App::show(const QString &error)
{
    if (m_error == error)
        return;
    m_error = error;
    emit errorChanged();
}

bool App::errorDetails() const
{
    return Errors::showDetails();
}

void App::setErrorDetails(bool on)
{
    if (on == errorDetails())
        return;
    QSettings().setValue(QStringLiteral("errors/details"), on);
    Errors::log(QStringLiteral("settings: error details %1").arg(on ? QStringLiteral("on") : QStringLiteral("off")));
    emit settingsChanged();
}

bool App::advanced() const
{
    return QSettings().value(QStringLiteral("ui/advanced")).toBool();
}

void App::setAdvanced(bool on)
{
    if (on == advanced())
        return;
    QSettings().setValue(QStringLiteral("ui/advanced"), on);
    emit settingsChanged();
}

QString App::language() const
{
    return QSettings().value(QStringLiteral("ui/language")).toString();
}

void App::setLanguage(const QString &code)
{
    if (code == language())
        return;
    QSettings settings;
    if (code.isEmpty())
        settings.remove(QStringLiteral("ui/language"));
    else
        settings.setValue(QStringLiteral("ui/language"), code);
    emit settingsChanged();
}

bool App::deviceList() const
{
    return QSettings().value(QStringLiteral("ui/devices")).toString() == QStringLiteral("list");
}

void App::setDeviceList(bool on)
{
    if (on == deviceList())
        return;
    QSettings().setValue(QStringLiteral("ui/devices"), on ? QStringLiteral("list") : QStringLiteral("tiles"));
    emit settingsChanged();
}

bool App::tipClosed(const QString &name) const
{
    return QSettings().value(QStringLiteral("tips/") + name).toBool();
}

void App::closeTip(const QString &name)
{
    QSettings().setValue(QStringLiteral("tips/") + name, true);
}

QString App::languageName(const QString &code) const
{
    const QString name = QLocale(code).nativeLanguageName();
    return name.isEmpty() ? code : name.left(1).toUpper() + name.mid(1);
}

bool App::hasArrangement() const
{
    Failure failure;
    return m_node.view(&failure).value(QStringLiteral("custom")).toBool();
}

QVariantList App::arranged(const QVariantList &devices, int)
{
    QHash<QString, QVariant> byId;
    for (const QVariant &d : devices)
        byId.insert(d.toMap().value(QStringLiteral("id")).toString(), d);
    Failure failure;
    const QVariantMap view = m_node.view(&failure);
    if (!failure.isNull()) {
        // The group's order, so the devices still show.
        QVariantList flat;
        for (const QVariant &d : devices)
            flat << QVariantMap{{QStringLiteral("kind"), QStringLiteral("device")}, {QStringLiteral("device"), d}};
        return flat;
    }
    // Each device as Member::devices lists it, else by its ID alone.
    const auto device = [&byId](const QString &id) {
        return byId.value(id, QVariantMap{{QStringLiteral("id"), id}, {QStringLiteral("name"), id}});
    };
    QVariantList out;
    for (const QVariant &tile : view.value(QStringLiteral("tiles")).toList()) {
        const QVariantMap o = tile.toMap();
        if (o.contains(QStringLiteral("device"))) {
            out << QVariantMap{{QStringLiteral("kind"), QStringLiteral("device")},
                               {QStringLiteral("device"), device(o.value(QStringLiteral("device")).toString())}};
            continue;
        }
        const QVariantMap c = o.value(QStringLiteral("collection")).toMap();
        QVariantList inside;
        for (const QString &id : c.value(QStringLiteral("devices")).toStringList())
            inside << device(id);
        out << QVariantMap{{QStringLiteral("kind"), QStringLiteral("collection")},
                           {QStringLiteral("id"), c.value(QStringLiteral("id")).toString()},
                           {QStringLiteral("name"), c.value(QStringLiteral("name")).toString()},
                           {QStringLiteral("devices"), inside}};
    }
    return out;
}

bool App::arrange(const QVariantMap &op)
{
    Failure failure;
    m_node.arrange(op, &failure);
    if (!failure.isNull())
        show(Errors::shown(failure));
    ++m_arrangement;
    emit arrangementChanged();
    return failure.isNull();
}
