// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "app.h"

#include "core.h"
#include "errors.h"
#include "pinrule.h"
#include "platform/keystore.h"
#include "screennames.h"
#include "text.h"
#include "words.h"

#include <QCoreApplication>
#include <QCryptographicHash>
#include <QDir>
#include <QFile>
#include <QGuiApplication>
#include <QImage>
#include <QLocale>
#include <QPageSize>
#include <QPainter>
#include <QPdfWriter>
#include <QSettings>
#include <QStandardPaths>
#include <QSysInfo>
#include <QThread>
#include <QTimer>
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
        key = KeyStore::ensure();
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

// Set while the keys of the key store are a group's.
const QString memberKey = QStringLiteral("group/member");

// Runs KeyStore::forget in a thread of its own.
class ForgetThread : public QThread
{
public:
    bool ok = false;
    Failure failure;

protected:
    void run() override { ok = KeyStore::forget(&failure); }
};

// What the person said once, which the screens of the shared logic open with,
// since the logic has no disk.
const QString agreedKey = QStringLiteral("ui/internet_agreed");
const QString closedKey = QStringLiteral("ui/closed_notices");
// After so many defects of the logic the screens that are always open stay
// closed.
const int maxDefects = 10;
// A frame of the camera is made smaller than this to read its codes.
const int maxFrameSide = 1280;

// What the PIN confirms, by the button that asks for it: the name of the line
// that its dialog shows.
struct Reason
{
    const char *button, *text;
};
const Reason reasons[] = {
    {Screen::AD::add, QT_TRID_NOOP("reason_add_device")},
    {Screen::IN::accept, QT_TRID_NOOP("reason_add_device")},
    {Screen::AD::send, QT_TRID_NOOP("send_new_devices")},
    {Screen::CR::create, QT_TRID_NOOP("start_new_group")},
    {Screen::LV::close, QT_TRID_NOOP("close_group")},
    {Screen::LV::leaveOpen, QT_TRID_NOOP("leave_behind")},
    {Screen::DC::rename, QT_TRID_NOOP("reason_rename")},
    {Screen::DC::makeAdmin, QT_TRID_NOOP("reason_make_admin")},
    {Screen::DC::takeAdmin, QT_TRID_NOOP("reason_take_admin")},
    {Screen::DC::askAgain, QT_TRID_NOOP("change_whether_admins")},
    {Screen::DC::remove, QT_TRID_NOOP("reason_remove")},
    {Screen::GC::keep, QT_TRID_NOOP("change_which_devices")},
    {Screen::GC::drop, QT_TRID_NOOP("change_which_devices")},
    {Screen::SV::change, QT_TRID_NOOP("change_groups_server")},
    {Screen::DC::mute, QT_TRID_NOOP("mute_unmute_device")},
    {Screen::DC::unmute, QT_TRID_NOOP("mute_unmute_device")},
    {Screen::HM::mute, QT_TRID_NOOP("mute_unmute_device")},
    {Screen::DC::action, QT_TRID_NOOP("reason_action")},
    {Screen::DC::actionsOff, QT_TRID_NOOP("reason_action")},
    {Screen::PS::paste, QT_TRID_NOOP("reason_paste")},
    {Screen::PS::files, QT_TRID_NOOP("reason_paste")},
};

QString reasonOf(const QString &button)
{
    for (const Reason &r : reasons) {
        if (button == QLatin1String(r.button))
            return Text::of(r.text);
    }
    return Text::of("reason_change_root");
}

// The name of the device that a screen is about; empty for a screen about none.
QString about(const QVariantMap &screen)
{
    const QVariantMap d = screen.value(QStringLiteral("device")).toMap().value(QStringLiteral("device")).toMap();
    const QString shown = d.value(QStringLiteral("displayName")).toString();
    if (!d.isEmpty())
        return shown.isEmpty() ? d.value(QStringLiteral("name")).toString() : shown;
    return screen.value(QStringLiteral("paste")).toMap().value(QStringLiteral("device")).toMap().value(QStringLiteral("name")).toString();
}

QVariantMap request(const char *op, const QVariantMap &args)
{
    return QVariantMap{{QString::fromLatin1(op), args}};
}

// The folders whose files are the app's own, which it sends to nobody.
QStringList ownFolders()
{
    return {Membership::directory(), QStandardPaths::writableLocation(QStandardPaths::CacheLocation),
            QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) + QStringLiteral("/tools.cbb")};
}

} // namespace

App::App(QObject *parent)
    : QObject(parent), m_os(OsInfo::current()),
      m_screens([this](const QVariantMap &r, const std::function<void(const QVariantMap &)> &done) { m_member.send(r, done); }),
      m_flows(&m_screens, Flows::Host{[this]() { return m_member.running(); }, [this]() { return m_member.admin(); }, [this]() { return m_camera; },
                                      [this]() { m_member.joined(); }, [this]() { m_member.refresh(); },
                                      [this](const Screens::Done &done) {
                                          Errors::log(QStringLiteral("group: left"));
                                          forgetGroup(done);
                                      },
                                      [this](const QString &text) { say(text); }, [this](const Failure &why) { fail(why); }}),
      m_files(&m_screens, Outbox(Membership::directory() + QStringLiteral("/outbox"), ownFolders()),
              QStandardPaths::writableLocation(QStandardPaths::CacheLocation) + QStringLiteral("/opened")),
      m_startLanguage(language())
{
    Failure failure;
    m_core = Core::versionLine(&failure);
    if (!failure.isNull())
        fail(failure);
    Errors::log(QStringLiteral("start: CBB %1, %2, %3").arg(version(), m_core.isEmpty() ? QStringLiteral("no core") : m_core, system()));
    hear();
    // The PIN's login lasts only while the app is on the screen, and ends once
    // unused for half a minute, which adminPinHeld checks.
    auto *pinCheck = new QTimer(this);
    connect(pinCheck, &QTimer::timeout, this, [] { KeyStore::adminPinHeld(); });
    pinCheck->start(30 * 1000);
    connect(qGuiApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
        if (state != Qt::ApplicationActive)
            return KeyStore::dropAdminPin();
        if (m_startFailed)
            return setUpKey(); // the key store may answer now, when it did not at the start
        if (m_member.engine())
            m_files.start(m_member.running());
    });
    // Reports that waited for the network go now, and one that waits for
    // the person's answer is asked about.
    Engine::setTools(phoneOs(), m_os.version);
    QTimer::singleShot(0, this, [this]() { m_bugs.send(); });
}

App::~App()
{
    m_member.stop();
}

void App::hear()
{
    m_screens.confirming = [this](const QString &button, const std::function<void(const Screens::Done &)> &work,
                                  const std::function<void(const Failure &)> &refused) { confirming(button, work, refused); };
    m_screens.said = [this](const QVariantMap &screen) { return problem(screen); };
    m_screens.changed = [this](const QVariantMap &screen) { screenChanged(screen); };
    m_screens.broke = [this](const Failure &why) { broke(why); };
    m_screens.refused = [this](const QString &screen, const Failure &why) { m_flows.refused(screen, why); };
    m_files.failed = [this](const Failure &why) { fail(why); };
    m_files.waits = [this](const QStringList &ids) { m_events.filesWait(ids); };
    connect(&m_files, &FileDesk::saved, this, [this](bool gallery) { say(Text::of(gallery ? "saved_to_gallery" : "files_saved")); });
    m_member.onEvent = [this](const QVariantMap &e) { m_screens.heard(e); };
    m_member.onGone = [this]() { m_screens.engineGone(); };
    m_member.onBack = [this]() { m_screens.engineBack(); };
    connect(&m_member, &Member::stateChanged, this, &App::stateCame);
    connect(&m_member, &Member::filesArrived, &m_events, &Events::filesCame);
    connect(&m_member, &Member::groupOver, this, &App::groupOver);
    connect(&m_member, &Member::panicked, this, &App::panicked);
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

void App::setBusy(bool on)
{
    m_busy = on;
    emit keyChanged();
}

// The line about the last action.

void App::say(const QString &text)
{
    m_failed = false;
    m_message = text;
    m_messageIn.clear();
    emit messageChanged();
}

void App::fail(const Failure &why)
{
    say(Errors::shown(why));
    m_failed = true;
    emit messageChanged();
}

// Something in the engine broke; it starts its member again by itself. The
// user sees what broke, the details only in debug mode (Errors::showDetails).
// In release mode the app asks to send a report (Bugs); in debug mode the
// error shows whole and nothing is asked.
void App::panicked(const QString &details)
{
    fail({Text::of("bug_broke_restarted"), details});
    if (Errors::showDetails())
        return;
    QStringList names;
    for (const QVariant &d : m_member.devices())
        names << d.toMap().value(QStringLiteral("name")).toString();
    m_bugs.file(QVariantMap{{QStringLiteral("kind"), QStringLiteral("panic")},
                            {QStringLiteral("error"), QVariantMap{{QStringLiteral("code"), QStringLiteral("panic")},
                                                                  {QStringLiteral("message"), QStringLiteral("Something in CBB broke, and it started again.")},
                                                                  {QStringLiteral("details"), details}}},
                            {QStringLiteral("model"), QSysInfo::prettyProductName()},
                            {QStringLiteral("arch"), QSysInfo::currentCpuArchitecture()},
                            {QStringLiteral("names"), names}});
}

// The group.

void App::stateCame()
{
    // The made-up group of the screenshots is not the phone's to remember.
    if (m_showcase)
        return;
    if (m_member.running()) {
        // The keys the phone has now are a group's, so a group the engine
        // erased takes them with it at the next start too.
        QSettings().setValue(memberKey, true);
        m_events.observe(m_member.devices());
    }
    const QString now = m_member.awayStatus();
    if (!m_message.isEmpty()) {
        if (m_messageIn.isEmpty())
            m_messageIn = now;
        else if (m_messageIn != now)
            say(QString());
    }
    stay();
}

void App::stay()
{
    for (const char *screen : {Screen::HM::name, Screen::NT::name}) {
        const QString name = QString::fromLatin1(screen);
        if (!m_member.running()) {
            if (m_screens.isOpen(name))
                m_screens.close(name);
        } else if (!m_screens.isOpen(name) && !m_screens.opens(name) && m_screens.defects() < maxDefects) {
            m_screens.open(QVariantMap{{QStringLiteral("screen"), name},
                                       {QStringLiteral("agreed"), QSettings().value(agreedKey).toBool()},
                                       {QStringLiteral("closed"), QSettings().value(closedKey).toStringList()}});
        }
    }
}

void App::groupOver()
{
    // The key store is at work: its thread ends first.
    if (m_busy) {
        QTimer::singleShot(200, this, &App::groupOver);
        return;
    }
    const QString over = m_member.over();
    Errors::log(QStringLiteral("group: over for this phone (%1)").arg(over));
    say(QString());
    forgetGroup([this, over]() {
        // Start says why.
        if (!m_member.running())
            m_member.setOver(over);
    });
    m_flows.setHome(false);
}

void App::forgetGroup(const Screens::Done &done)
{
    m_events.forget();
    QSettings().remove(closedKey);
    // The keys go too: a phone that joined again with its old member
    // key would share it with its old device record, and removing that
    // record revokes the key, so the new one would go with it. The next key
    // is made right after, for the next join, and the engine starts again
    // with it.
    m_member.stop();
    stay();
    m_publicKey.clear();
    m_keyFingerprint.clear();
    m_forgotten = done;
    setBusy(true);
    auto *thread = new ForgetThread;
    connect(thread, &QThread::finished, this, [this, thread]() {
        const Failure failure = thread->failure;
        const bool ok = thread->ok;
        thread->deleteLater();
        setBusy(false);
        if (ok) {
            Errors::log(QStringLiteral("key: deleted the phone's keys"));
            QSettings().remove(memberKey);
            return setUpKey();
        }
        fail(failure);
        m_startFailed = true;
        const Screens::Done then = m_forgotten;
        m_forgotten = nullptr;
        if (then)
            then();
    });
    thread->start();
}

void App::setUpKey()
{
    if (m_busy)
        return;
    setBusy(true);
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
            startMember();
            refreshAdminPin();
        } else {
            // Aurora 5 without OP-TEE (the emulator) has no key: its file
            // key at level 3 needs the user's consent, which comes later.
            m_keyLevel = QStringLiteral("none");
            m_keyFingerprint.clear();
            m_startFailed = true;
            fail(key.failure);
        }
        m_ready = true;
        emit keyChanged();
        const Screens::Done then = m_forgotten;
        m_forgotten = nullptr;
        if (then)
            then();
        follow();
    });
    thread->start();
}

void App::startMember()
{
    if (m_publicKey.isEmpty() || m_member.engine())
        return;
    Engine::Config cfg;
    cfg.dir = Membership::engineDirectory();
    cfg.name = phoneName();
    cfg.os = phoneOs();
    cfg.osVersion = system();
    cfg.version = version();
    cfg.folderKey = m_folderKey;
    cfg.keysInFile = KeyStore::store() == QStringLiteral("file");
    // The recovery key on a YubiKey, through the system's pcscd; and files for
    // this phone wait here, and the person opens them.
    cfg.host << QStringLiteral("recovery.card") << QStringLiteral("media.receive");
    Failure failure;
    m_startFailed = !m_member.start(cfg, &failure);
    if (m_startFailed)
        return fail(failure);
    if (!m_member.over().isEmpty() && QSettings().contains(memberKey))
        return groupOver();
    m_flows.setHome(m_member.running());
    m_files.start(m_member.running());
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

void App::linked(const QString &link)
{
    m_link = link;
    follow();
}

void App::follow()
{
    if (m_link.isEmpty() || m_busy || !m_member.engine())
        return;
    const QString link = m_link;
    m_link.clear();
    m_flows.open(link);
}

// The screens of the shared logic.

void App::screenChanged(const QVariantMap &screen)
{
    m_flows.screenChanged(screen);
    if (screen.value(QStringLiteral("home")).toMap().value(QStringLiteral("agreed")).toBool())
        QSettings().setValue(agreedKey, true);
    if (screen.contains(QStringLiteral("notices")))
        QSettings().setValue(closedKey, screen.value(QStringLiteral("notices")).toMap().value(QStringLiteral("closed")).toStringList());
    m_files.screenChanged(screen);
}

// A defect of the shared logic closed its screens: what shows them goes, and
// the person reads why. They open again after it, off this call of the logic.
void App::broke(const Failure &why)
{
    m_flows.broke(why);
    m_files.broke();
    say(Errors::said({Text::of("something_cbb_broke"), why.details}));
    m_failed = true;
    emit messageChanged();
    QTimer::singleShot(0, this, [this]() {
        if (m_screens.defects() < maxDefects)
            m_files.start(m_member.running());
        stay();
    });
}

QString App::problem(const QVariantMap &screen) const
{
    const QVariantMap e = screen.value(QStringLiteral("problem")).toMap();
    if (e.isEmpty())
        return QString();
    const QString name = screen.value(QStringLiteral("name")).toString(), code = e.value(QStringLiteral("code")).toString();
    Failure f = Words::failure(e, name, about(screen));
    if (name == QLatin1String(Screen::DC::name) && code == QLatin1String("api/args"))
        f.message = Text::of("rename_invalid");
    else if (code.startsWith(QLatin1String("command/")) && screen.value(QStringLiteral("device")).toMap().value(QStringLiteral("stays")).toBool())
        f.message = Words::refused(QStringLiteral("stays"), about(screen));
    else if (name == QLatin1String(Screen::FL::name) && code == QLatin1String("clip/files"))
        f.message = Text::of("files_not_saved");
    return Errors::said(f);
}

QStringList App::scan(const QVariant &frame) const
{
    QImage img = frame.value<QImage>();
    if (img.isNull() || !m_member.engine())
        return QStringList();
    if (img.width() > maxFrameSide || img.height() > maxFrameSide)
        img = img.scaled(maxFrameSide, maxFrameSide, Qt::KeepAspectRatio, Qt::FastTransformation);
    img = img.convertToFormat(QImage::Format_Grayscale8);
    const QByteArray gray = QByteArray::fromRawData(reinterpret_cast<const char *>(img.constBits()), img.bytesPerLine() * img.height());
    const QVariantMap r = m_member.engine()->send(request("hostQrRead", QVariantMap{{QStringLiteral("gray"), QString::fromLatin1(gray.toHex())},
                                                                                     {QStringLiteral("width"), img.width()},
                                                                                     {QStringLiteral("height"), img.height()},
                                                                                     {QStringLiteral("stride"), img.bytesPerLine()}}));
    QStringList codes;
    for (const QVariant &t : r.value(QStringLiteral("hostQrRead")).toMap().value(QStringLiteral("texts")).toList())
        codes << t.toString().trimmed();
    return codes;
}

void App::mute(const QString &device, bool on, double forMs)
{
    say(QString());
    m_screens.press(QString::fromLatin1(Screen::HM::mute), QString::fromLatin1(Screen::HM::name),
                    request("mute", QVariantMap{{QStringLiteral("device"), device}, {QStringLiteral("on"), on}, {QStringLiteral("forMs"), forMs}}));
}

// Files.

void App::pasteFiles(const QStringList &files, bool enter)
{
    say(QString());
    setBusy(true);
    m_files.copy(files, [this, enter](const Lot &lot, const Failure &failure) {
        if (!failure.isNull()) {
            setBusy(false);
            return fail(failure);
        }
        m_screens.pressed(QString::fromLatin1(Screen::PS::files), QString::fromLatin1(Screen::PS::name),
                          request("paste", QVariantMap{{QStringLiteral("parts"), lot.parts}, {QStringLiteral("enter"), enter}}), [this, lot]() {
                              m_files.remove(lot);
                              setBusy(false);
                          });
    });
}

void App::sendFiles(const QString &to, const QStringList &files)
{
    say(QString());
    m_files.send(to, files);
}

void App::shareFiles(const QStringList &files)
{
    say(QString());
    m_files.shared(files, m_member.running());
}

QString App::readInvitation(const QString &path)
{
    // An invitation is one short line: a larger file is none.
    const qint64 most = 4096;
    const QUrl url(path);
    QFile file(url.isLocalFile() ? url.toLocalFile() : path);
    if (!file.open(QIODevice::ReadOnly)) {
        fail(Failure(Text::of("cbb_could_not_read"), file.errorString()));
        return QString();
    }
    const QByteArray text = file.read(most + 1);
    if (text.trimmed().isEmpty() || text.size() > most) {
        fail(Failure(Text::of("cbb_could_not_read"), QStringLiteral("%1 bytes").arg(file.size())));
        return QString();
    }
    return QString::fromUtf8(text).trimmed();
}

QString App::errorWords(const QVariantMap &error, const QString &device) const
{
    return Errors::said(Words::failure(error, QStringLiteral("files"), device));
}

QString App::refusedWords(const QString &why, const QString &device) const
{
    return Words::refused(why, device);
}

// The settings of the group and of this phone that no screen has.

void App::manage(const QString &reason, const QVariantMap &request, bool says)
{
    if (m_busy)
        return;
    say(QString());
    confirmed(
        reason,
        [this, request, says](const Screens::Done &worked) {
            setBusy(true);
            m_member.later(request, QStringLiteral("settings"), [this, worked, says](const QVariantMap &, const Failure &failure) {
                setBusy(false);
                worked();
                if (!failure.isNull())
                    fail(failure);
                else if (says)
                    say(Text::of("key_level_saved"));
                m_member.refresh();
            });
        },
        [this](const Failure &why) {
            fail(why);
            m_member.refresh();
        });
}

void App::setKeyLevel(const QString &level)
{
    manage(Text::of("reason_key_level"),
           request("groupKeyLevel", QVariantMap{{QStringLiteral("level"), level == QLatin1String("proven") ? QStringLiteral("KEY_PROVEN") : QStringLiteral("KEY_HARDWARE")}}), true);
}

void App::setTtl(double copyMs, double secretMs)
{
    QVariantMap l;
    if (copyMs > 0)
        l.insert(QStringLiteral("copyMs"), copyMs);
    if (secretMs > 0)
        l.insert(QStringLiteral("secretMs"), secretMs);
    manage(Text::of("reason_ttl"), request("groupLifetimes", l), true);
}

void App::setAdminsAlone(bool on)
{
    manage(Text::of("change_whether_admins"), request("adminsAlone", QVariantMap{{QStringLiteral("on"), on}}), false);
}

void App::readLimits()
{
    setLimits(QVariantMap());
}

void App::setLimits(const QVariantMap &limits)
{
    m_member.later(request(limits.isEmpty() ? "settingsGet" : "settingsSet", limits), QStringLiteral("settings"), [this](const QVariantMap &answer, const Failure &failure) {
        if (!failure.isNull())
            return fail(failure);
        m_limits = answer.value(QStringLiteral("settings")).toMap();
        emit limitsChanged();
    });
}

QString App::saveSheet(const QVariantMap &key)
{
    const QString words = key.value(QStringLiteral("text")).toStringList().join(QLatin1Char('\n'));
    const QStringList modules = key.value(QStringLiteral("modules")).toStringList();
    if (words.isEmpty() || modules.isEmpty())
        return QString();
    const QString dir = QStandardPaths::writableLocation(QStandardPaths::DocumentsLocation);
    const QString name = Text::of("recovery_page_title");
    QString path = dir + QLatin1Char('/') + name + QStringLiteral(".pdf");
    for (int n = 2; QFile::exists(path); ++n)
        path = dir + QLatin1Char('/') + name + QStringLiteral(" (%1).pdf").arg(n);
    QPdfWriter pdf(path);
    pdf.setPageSize(QPageSize(QPageSize::A4));
    pdf.setResolution(300);
    pdf.setTitle(name);
    QPainter p;
    if (!QDir().mkpath(dir) || !p.begin(&pdf)) {
        fail({Text::of("sheet_not_saved"), QStringLiteral("recovery: cannot write %1").arg(path)});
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
    const int count = modules.size();
    const int side = qMin(width - 2 * margin, 1100);
    const int cell = side / (count + 8);
    const int left = (width - cell * (count + 8)) / 2;
    for (int row = 0; row < count; ++row)
        for (int col = 0; col < modules.at(row).size(); ++col)
            if (modules.at(row).at(col) == QLatin1Char('1'))
                p.fillRect(left + (col + 4) * cell, y + (row + 4) * cell, cell, cell, Qt::black);
    y += cell * (count + 8) + 60;
    text(words, 14, true, true);
    text(Text::of("recovery_page_keep"), 11, false, false);
    p.end();
    Errors::log(QStringLiteral("recovery: the sheet saved as a PDF in Documents"));
    return path;
}

// The person's confirmation.

void App::confirming(const QString &button, const std::function<void(const Screens::Done &)> &work, const std::function<void(const Failure &)> &refused)
{
    // The keys of a group that is made or moves here need a confirmation of
    // their own.
    if (button.startsWith(QLatin1String(Screen::CR::name)) || button.startsWith(QLatin1String(Screen::MV::name)))
        KeyStore::dropAdminPin();
    // Where no PIN opens the owner's key any more, none is asked to leave: the
    // engine finds that out itself and says so (records/key_lost).
    const QString pin = knownAdminPin();
    if (button.startsWith(QLatin1String(Screen::LV::name)) && (pin == QLatin1String("locked") || pin == QLatin1String("not_set")))
        return work([]() {});
    confirmed(reasonOf(button), work, refused);
}

void App::confirmed(const QString &reason, const std::function<void(const Screens::Done &)> &work, const std::function<void(const Failure &)> &refused)
{
    // The engine has all it signs once the work is done: until then the login
    // does not run out.
    const std::function<void()> run = [work]() {
        KeyStore::keepAdminPin(true);
        work([]() { KeyStore::keepAdminPin(false); });
    };
    if (knownAdminPin() == QLatin1String("none") || KeyStore::adminPinHeld())
        return run();
    if (m_adminPin == QLatin1String("locked"))
        return refused({Text::of("pin_locked"), QStringLiteral("pin: locked")});
    cancelPin();
    m_pinRun = run;
    m_pinCancel = [refused]() { refused({Text::of("error_not_confirmed_here"), QStringLiteral("pin: not entered")}); };
    emit pinNeeded(m_adminPin == QLatin1String("not_set"), reason);
}

QString App::knownAdminPin()
{
    if (m_adminPin == QStringLiteral("unknown")) {
        const KeyStore::PinStatus status = KeyStore::adminPin();
        if (status.state != KeyStore::PinState::Failed)
            setAdminPin(pinStateName(status.state));
    }
    return m_adminPin;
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
            fail({Text::of("pin_locked"), QStringLiteral("pin: locked")});
            return;
        case KeyStore::PinResult::Failed:
            break;
        }
        emit pinRefused(false, -1);
        cancelPin();
        fail(failure);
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
            fail(failure);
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
    m_ready = true;
    m_keyLevel = QStringLiteral("hardware");
    m_keyFingerprint = QStringLiteral("69b17d43c0a85e12");
    Errors::log(QStringLiteral("showcase: the made-up group"));
    emit keyChanged();
    // The App Store's group (apps/ios/CBB/App/Showcase.swift), this phone first.
    const auto device = [this](const char *id, const char *name, const char *kind, const char *os, const char *osVersion, bool online, bool admin) {
        return QVariantMap{{QStringLiteral("id"), QString::fromLatin1(id)},
                           {QStringLiteral("name"), QString::fromLatin1(name)},
                           {QStringLiteral("kind"), QString::fromLatin1(kind)},
                           {QStringLiteral("os"), QString::fromLatin1(os)},
                           {QStringLiteral("osVersion"), QString::fromLatin1(osVersion)},
                           {QStringLiteral("version"), version()},
                           {QStringLiteral("online"), online},
                           {QStringLiteral("admin"), admin},
                           {QStringLiteral("mode"), QStringLiteral("shared")}};
    };
    QVariantMap self = device("5e1f0c2a9d4b7e31", "ewok-aurora", "PHONE", "aurora", "5.1.5", true, true);
    self.insert(QStringLiteral("self"), true);
    self.insert(QStringLiteral("root"), true);
    m_member.showcase(QVariantMap{
        {QStringLiteral("revision"), 1},
        {QStringLiteral("group"), QVariantMap{{QStringLiteral("group"), QStringLiteral("b7fe60c5a3d2f9e8")}, {QStringLiteral("role"), QStringLiteral("ROOT")}}},
        {QStringLiteral("devices"), QVariantList{
                                        self,
                                        device("a41c9e07d25b6f83", "studio-mac", "COMPUTER", "macos", "26.1", true, true),
                                        device("0d93b2f6e81c4a57", "thinkpad", "COMPUTER", "linux", "Ubuntu 26.04", true, false),
                                        device("c7e2058a1f9d3b64", "win-desk", "COMPUTER", "windows", "11", false, false),
                                        device("39fa6d1e0b72c845", "iphone", "PHONE", "ios", "", true, true),
                                        device("e58b14c3a6f0d927", "steamdeck", "COMPUTER", "linux", "SteamOS 3.8", false, true),
                                        device("72d0c94be3a15f68", "pi4", "COMPUTER", "linux", "Raspberry Pi OS 13", true, false),
                                    }},
    });
    m_flows.setHome(true);
}

void App::setCamera(bool on)
{
    if (on == m_camera)
        return;
    m_camera = on;
    emit settingsChanged();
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
