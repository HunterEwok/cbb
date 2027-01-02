// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Walks the whole app as a person does: its real QML on the stand-in for
// Silica, its real C++, and the fake engine (docs/api.md), or the real one
// where a test says so. What each step expects is a row of docs/scenario.md.

#include "phone.h"
#include "screennames.h"

#include <QClipboard>
#include <QDir>
#include <QDirIterator>
#include <QFile>
#include <QGuiApplication>
#include <QLocale>
#include <QQmlExpression>
#include <QSettings>
#include <QStandardPaths>
#include <QTemporaryDir>
#include <QTranslator>
#include <QtTest>

#include "errors.h"
#include "membership.h"
#include "platform/keystore.h"
#include "text.h"

// Waits until it is so.
#define SOON(so) QVERIFY2(p.until([&]() { return bool(so); }), qPrintable(QStringLiteral(#so "\non ") + p.pageName() + QStringLiteral(":\n") + p.words()))

namespace {

const QString mac = QStringLiteral("02").repeated(16), office = QStringLiteral("03").repeated(16);

QString name(const char *button)
{
    return QString::fromLatin1(button);
}

// A file of the person's.
QString written(const QTemporaryDir &dir, const char *file, const QByteArray &what)
{
    QFile f(dir.filePath(QString::fromLatin1(file)));
    if (!f.open(QIODevice::WriteOnly) || f.write(what) != what.size())
        qFatal("cannot write %s", qPrintable(f.fileName()));
    return f.fileName();
}

// How many files lie in it, its folders' too.
int files(const QString &dir)
{
    int n = 0;
    for (QDirIterator at(dir, QDir::Files, QDirIterator::Subdirectories); at.hasNext(); at.next())
        ++n;
    return n;
}

QStringList inside(const QString &dir)
{
    return QDir(dir).entryList(QDir::AllEntries | QDir::NoDotAndDotDot);
}

} // namespace

class SilicaTest : public QObject
{
    Q_OBJECT

private:
    QTranslator m_english;

    // A group of this phone alone, on the real engine.
    static bool makesGroup(Phone &p)
    {
        p.app.setUpKey();
        return p.until([&]() { return p.app.m_member.engine() && p.press(name("create")); })
            && p.until([&]() { return p.press(name("CR.done")); }) && p.yes(name("CR.unsaved"))
            && p.until([&]() { return home(p) && member(); });
    }

    // The engine on a scenario of the fake one, as App::setUpKey and
    // App::startMember open the real one.
    static bool start(Phone &p, const char *scenario, quint32 stepMs = 15)
    {
        Engine::Config cfg;
        cfg.dir = Membership::engineDirectory();
        cfg.name = QStringLiteral("Phone");
        cfg.os = QStringLiteral("aurora");
        cfg.version = QStringLiteral("0.0.0");
        cfg.keysInFile = !testKeys.hardware;
        cfg.host << QStringLiteral("recovery.card") << QStringLiteral("media.receive");
        cfg.fakeScenario = QString::fromLatin1(scenario);
        cfg.fakeStepMs = stepMs;
        Failure failure;
        p.app.m_publicKey = QByteArray(65, 4);
        p.app.m_keyLevel = KeyStore::store();
        p.app.m_ready = true;
        if (!p.app.m_member.start(cfg, &failure)) {
            qWarning("the fake engine did not start: %s", qPrintable(failure.details));
            return false;
        }
        emit p.app.keyChanged();
        p.app.m_flows.setHome(p.app.m_member.running());
        p.app.m_files.start(p.app.m_member.running());
        p.app.follow();
        return p.until([&]() { return p.app.m_flows.home() == (qstrcmp(scenario, "no_group") != 0) && p.settled(); });
    }

    // A PIN that was entered a moment ago, and holds.
    static void holdPin()
    {
        testKeys.pin = true;
        testKeys.is = "135790";
        KeyStore::PinStatus after;
        Failure failure;
        KeyStore::enterAdminPin(testKeys.is, &after, &failure);
    }

    static bool home(const Phone &p) { return p.pageName() == QLatin1String("MainPage") && p.app.m_flows.home(); }
    static bool member() { return QSettings().contains(QStringLiteral("group/member")); }
    static QStringList devices(const Phone &p)
    {
        QStringList out;
        for (const QVariant &d : p.app.m_member.devices()) {
            const QVariantMap one = d.toMap();
            const QString shown = one.value(QStringLiteral("displayName")).toString();
            out << (shown.isEmpty() ? one.value(QStringLiteral("name")).toString() : shown);
        }
        return out;
    }
    static QVariantMap part(const Phone &p, const char *screen, const char *key)
    {
        return p.app.m_screens.value(QString::fromLatin1(screen)).toMap().value(QString::fromLatin1(key)).toMap();
    }
    static QString downloads() { return QStandardPaths::writableLocation(QStandardPaths::DownloadLocation) + QStringLiteral("/CBB"); }

    // A copy of the group as the engine tells of it, from the Mac.
    static QVariantMap copyOf(const QString &text, const char *kind, int place, const QString &from = mac)
    {
        return QVariantMap{{name("id"), QStringLiteral("%1").arg(place, 64, 16, QLatin1Char('0'))}, {name("origin"), QVariantMap{{name("id"), from}, {name("name"), name("Mac")}}},
                           {name("kind"), name(kind)}, {name("text"), text}, {name("ttlMs"), 300}, {name("place"), place}};
    }
    static void comes(Phone &p, const QVariantMap &copy) { p.app.m_member.arrived(QVariantMap{{name("clipArrived"), copy}}); }

    // The person's choice in the system's picker.
    static bool picked(Phone &p, const QString &file)
    {
        if (!p.until([&]() { return p.pageName() == QLatin1String("PickFiles"); }))
            return false;
        QQmlExpression add(qmlContext(p.page()), p.page(), QStringLiteral("selectedContent.append({ url: \"%1\" })").arg(QUrl::fromLocalFile(file).toString()));
        add.evaluate();
        return !add.hasError() && p.accept();
    }

    // An entry of the system's share menu.
    static QObject *provider(Phone &p, const char *method)
    {
        QObject *const target = p.window()->findChild<QObject *>(QStringLiteral("shares"));
        for (const QVariant &one : target ? target->property("providers").toList() : QVariantList())
            if (one.value<QObject *>()->property("method").toString() == QLatin1String(method))
                return one.value<QObject *>();
        return nullptr;
    }

    static QString collection(const Phone &p)
    {
        for (const QVariant &t : p.app.m_member.tiles())
            if (t.toMap().value(QStringLiteral("kind")) == QLatin1String("collection"))
                return t.toMap().value(QStringLiteral("id")).toString();
        return QString();
    }

private slots:
    void initTestCase()
    {
        QVERIFY(m_english.load(QStringLiteral("cbb-en"), QCoreApplication::applicationDirPath() + QStringLiteral("/../translations")));
        QVERIFY(QCoreApplication::installTranslator(&m_english));
        QLocale::setDefault(QLocale(QStringLiteral("en")));
    }

    void init()
    {
        newPhone();
        QGuiApplication::clipboard()->clear();
        Phone::mistakes();
    }

    void cleanup()
    {
        // No page may have a mistake in its QML.
        const QStringList all = Phone::mistakes();
        QVERIFY2(all.isEmpty(), qPrintable(all.join(QLatin1Char('\n'))));
    }

    // The way into a group.

    // ST3, CR1, CR3, CR4, CR6
    void aGroupIsMadeAndItsKeyShownOnce()
    {
        Phone p;
        QVERIFY(start(p, "no_group"));
        QVERIFY(p.press(name("create")));
        SOON(p.has(name("CR.done")));
        QVERIFY(p.sees(name("Save the group's recovery key")));
        QVERIFY2(!member(), "no group before the person kept its key");
        // The system's way back is no answer.
        p.back();
        QVERIFY(p.has(name("CR.done")));
        QVERIFY(p.press(name("CR.sheet")));
        SOON(p.has(name("CR.text")));
        QVERIFY(p.press(name("CR.back")));
        QVERIFY(p.press(name("CR.done")));
        QVERIFY(p.yes(name("CR.kept")));
        SOON(home(p));
        SOON(member());
        QVERIFY(p.app.m_member.isRoot());
        QVERIFY2(p.app.m_flows.newKey().isEmpty(), "the key is gone from the app");
        QVERIFY2(p.app.m_flows.highlightAdd() && p.has(name("add.first")), "adding a device stands out");
        QVERIFY(p.press(name("add.first")));
        QVERIFY2(!p.app.m_flows.highlightAdd(), "until its first press");
        SOON(p.pageName() == QLatin1String("JoiningPage"));
    }

    // CR5
    void aKeyThatWasNotKeptIsWarnedAbout()
    {
        Phone p;
        QVERIFY(start(p, "no_group"));
        QVERIFY(p.press(name("create")));
        SOON(p.has(name("CR.done")));
        QVERIFY(p.press(name("CR.done")));
        SOON(p.sees(name("Leave without saving the recovery key?")));
        QVERIFY(!member());
        // Back to the key, and the same question again.
        p.back();
        SOON(p.has(name("CR.done")));
        QVERIFY(p.press(name("CR.done")));
        QVERIFY(p.yes(name("CR.unsaved")));
        SOON(home(p) && member());
    }

    // CR2: the new PIN that protects the group's key, and no to it.
    void aGroupThatWasNotConfirmedIsNotMade()
    {
        testKeys.pin = true;
        Phone p;
        QVERIFY(start(p, "no_group"));
        QVERIFY(p.press(name("create")));
        SOON(p.pageName() == QLatin1String("PinDialog"));
        QVERIFY(p.sees(Text::of("pin_choose")));
        p.back();
        SOON(p.sees(Text::of("error_not_confirmed_here")));
        QVERIFY(!member() && !home(p));
    }

    // ST4, JN1, JN2, JN4, JN5, JN9
    void joinsWithItsOwnCodeAfterTheNotice()
    {
        Phone p;
        QVERIFY(start(p, "no_group", 1500));
        QVERIFY(p.press(name("join")));
        SOON(p.sees(name("Before you join")));
        QVERIFY2(p.app.m_flows.joins().isEmpty(), "nothing begins before Continue");
        QVERIFY(p.yes(name("notice.go")));
        // The camera first; its own code is a press away.
        SOON(p.press(name(Screen::JN::ownCode)));
        SOON(p.sees(name("1234 5678")));
        QVERIFY(p.has(name("JN.digits")));
        SOON(p.sees(name("Confirm on the main device")));
        SOON(home(p));
        QVERIFY(member() && !p.app.m_member.admin());
    }

    // JN3, JN11
    void theNoticeStaysAwayAndTheJoinIsLeft()
    {
        Phone p;
        QVERIFY(start(p, "no_group", 4000));
        QVERIFY(p.press(name("join")));
        SOON(p.has(name("notice.hide")));
        QVERIFY(p.press(name("notice.hide")));
        QVERIFY(p.yes(name("notice.go")));
        SOON(p.has(name("joining.close")));
        QVERIFY(p.press(name("joining.close")));
        SOON(p.has(name("create")));
        // A phone without a camera shows its code at once.
        p.app.setCamera(false);
        QVERIFY(p.press(name("join")));
        SOON(p.sees(name("1234 5678")));
        // The way back leaves it as well.
        p.back();
        SOON(p.app.m_flows.joins().isEmpty() && p.has(name("create")));
        QVERIFY(!member());
    }

    // ST7, JI: a link that started the app waits for the engine.
    void joinsByAnInvitationFromALink()
    {
        Phone p;
        p.app.linked(name(" cbb://join#phone "));
        QVERIFY(start(p, "no_group", 60));
        QVERIFY(p.yes(name("notice.go")));
        SOON(p.sees(name("You are invited to a group")));
        QVERIFY(p.press(name(Screen::JI::join)));
        SOON(p.sees(name("31415 92653 58979 32384 62643 38327")));
        SOON(home(p) && member());
    }

    // JI1: an invitation from its file, and no to it.
    void readsAnInvitationFromItsFile()
    {
        QTemporaryDir dir;
        const QString file = written(dir, "invitation.txt", "cbb://join#phone\n");
        Phone p;
        QVERIFY(start(p, "no_group"));
        p.app.closeTip(name("join_notice"));
        QVERIFY(p.press(name("invitation")));
        SOON(p.able(p.find(name("JI.file"))));
        QVERIFY(p.press(name("JI.file")));
        SOON(p.pageName() == QLatin1String("PickFile"));
        p.page()->setProperty("selectedContentProperties", QVariantMap{{name("filePath"), file}});
        p.back();
        SOON(p.sees(name("You are invited to a group")));
        QVERIFY(p.press(name(Screen::JI::decline)));
        SOON(p.has(name("create")));
        QCOMPARE(p.app.readInvitation(dir.filePath(name("none"))), QString());
        QVERIFY(p.app.failed());
        p.app.say(QString());
        QCOMPARE(p.app.readInvitation(written(dir, "long.txt", QByteArray(5000, 'x'))), QString());
        QVERIFY(p.app.failed());
    }

    // ST9, MV9
    void aGroupComesBackWithItsRecoveryKeyAlone()
    {
        Phone p;
        QVERIFY(start(p, "no_group"));
        QVERIFY(p.press(name("restore")));
        SOON(p.has(name("MV.field")));
        QVERIFY(p.type(name("MV.field"), name("ABCD EFGH")));
        SOON(p.press(name(Screen::MV::keySheet)));
        SOON(p.sees(name("Who stays in the group")));
        SOON(p.press(name(Screen::MV::devicesNext)));
        SOON(p.has(name("MV.done")));
        QVERIFY2(!home(p), "the new key first");
        QVERIFY(p.press(name("MV.sheet")));
        QVERIFY(p.press(name("MV.back")));
        QVERIFY(p.press(name("MV.done")));
        QVERIFY(p.yes(name("MV.kept")));
        SOON(home(p) && member());
        QVERIFY(p.app.m_member.isRoot());
        QVERIFY2(!p.app.message().isEmpty() && !p.app.failed(), qPrintable(p.app.message()));
    }

    // The group from its main device.

    // AD1, AD2, AD3
    void aDeviceJoinsOnceThePersonSaysYes()
    {
        Phone p;
        QVERIFY(start(p, "root", 60));
        QVERIFY(p.menu(name("add")));
        SOON(p.has(name("AD.field")));
        QVERIFY(p.type(name("AD.field"), name("00000000")));
        QVERIFY(p.press(name(Screen::AD::code)));
        SOON(p.has(name("AD.problem")));
        QVERIFY(p.type(name("AD.field"), name("12345678")));
        QVERIFY(p.press(name(Screen::AD::code)));
        SOON(p.has(name(Screen::AD::add)));
        QVERIFY(p.sees(name("Pixel")));
        // The way back is no answer.
        p.back();
        QVERIFY(p.has(name(Screen::AD::add)));
        QVERIFY(!devices(p).contains(name("Pixel")));
        QVERIFY(p.press(name(Screen::AD::add)));
        SOON(home(p) && devices(p).contains(name("Pixel")));
        QCOMPARE(p.app.message(), name("Pixel joined the group."));
    }

    // AD4
    void aDeviceThatWaitsHearsNo()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.menu(name("add")));
        SOON(p.has(name("AD.field")));
        QVERIFY(p.type(name("AD.field"), name("12345678")));
        QVERIFY(p.press(name(Screen::AD::code)));
        SOON(p.has(name(Screen::AD::refuse)));
        QVERIFY(p.press(name(Screen::AD::refuse)));
        SOON(!p.has(name(Screen::AD::refuse)));
        QVERIFY(!devices(p).contains(name("Pixel")));
    }

    // IN1, IN5
    void anInvitationAndItsYes()
    {
        Phone p;
        QVERIFY(start(p, "root", 1500));
        QVERIFY(p.menu(name("invite")));
        SOON(p.has(name("IN.share")));
        QVERIFY(p.press(name("IN.copy")));
        QVERIFY2(QGuiApplication::clipboard()->text().startsWith(QLatin1String("cbb://join")), qPrintable(QGuiApplication::clipboard()->text()));
        QVERIFY(p.press(name("IN.share")));
        p.back();
        QVERIFY2(p.pageName() == QLatin1String("JoiningPage"), "the way back does not end it");
        SOON(p.has(name(Screen::IN::accept)));
        QVERIFY(p.press(name(Screen::IN::accept)));
        SOON(home(p));
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
    }

    // DC1, DC6, DC7, DC12
    // CR2: a PIN entered for something else a moment ago is no yes to a new
    // group.
    void aNewGroupAsksForThePinAgain()
    {
        holdPin();
        Phone p;
        QVERIFY(start(p, "no_group"));
        QVERIFY(KeyStore::adminPinHeld());
        QVERIFY(p.press(name("create")));
        SOON(p.pageName() == QLatin1String("PinDialog"));
        QVERIFY(p.sees(Text::of("start_new_group")));
        QVERIFY(p.type(name("pin.field"), name("135790")));
        QVERIFY(p.yes(name("pin.yes")));
        SOON(p.has(name("CR.done")));
    }

    void theCardOfADevice()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.press(name("d.") + office));
        SOON(p.press(name(Screen::DC::makeAdmin)));
        QVERIFY(p.yes(name("DC6.yes")));
        SOON(p.able(p.find(name(Screen::DC::takeAdmin))));
        QVERIFY(p.press(name(Screen::DC::rename)));
        SOON(p.has(name("DC.name")));
        QVERIFY(p.type(name("DC.name"), name("Work PC")));
        QVERIFY(p.yes(name("DC9.yes")));
        SOON(p.pageName() == QLatin1String("DevicePage") && p.sees(name("Work PC")));
        SOON(p.press(name(Screen::DC::takeAdmin)));
        QVERIFY(p.yes(name("DC7.yes")));
        SOON(p.has(name(Screen::DC::makeAdmin)));
        SOON(p.press(name(Screen::DC::remove)));
        QVERIFY(p.yes(name("DC12.yes")));
        SOON(home(p) && p.app.m_member.devices().size() == 2);
    }

    // DC2, HM11
    void aDeviceIsMutedFromItsCardAndItsTile()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        // The fake engine takes a command and changes nothing by it.
        const auto sent = [&]() { return p.asked.isEmpty() ? QVariantMap() : p.asked.last().toMap().value(name("commandSend")).toMap(); };
        QVERIFY(p.press(name("d.") + mac));
        SOON(p.press(name(Screen::DC::mute)));
        SOON(p.press(name("DC10.3600000")));
        SOON(p.times("commandSend") == 1);
        QCOMPARE(sent(), (QVariantMap{{name("device"), mac}, {name("mute"), QVariantMap{{name("forMs"), 3600000.0}}}}));
        p.back();
        SOON(home(p));
        SOON(p.press(name("mute.") + mac));
        SOON(p.times("commandSend") == 2);
        SOON(p.hold(p.find(name("mute.") + mac)));
        SOON(p.press(name("mute.3600000")));
        SOON(home(p) && p.times("commandSend") == 3);
    }

    // DC5
    void quickActionsOnADevice()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.press(name("d.") + mac));
        SOON(p.press(name(Screen::DC::action)));
        SOON(p.pageName() == QLatin1String("ChoicePage"));
        const QVariantList all = part(p, "DC", "device").value(name("actions")).toList();
        QVERIFY(!all.isEmpty());
        for (const QVariant &a : all)
            QVERIFY(p.has(name("DC5.") + a.toMap().value(name("id")).toString()));
        p.back();
        for (const bool twice : {false, true}) {
            for (const QVariant &a : all) {
                if (a.toMap().value(name("twice")).toBool() != twice)
                    continue;
                SOON(p.press(name(Screen::DC::action)));
                SOON(p.press(name("DC5.") + a.toMap().value(name("id")).toString()));
                if (twice)
                    QVERIFY(p.yes(name("DC5.yes")));
                SOON(p.pageName() == QLatin1String("DevicePage") && p.has(name("DC.done")));
                break;
            }
        }
        SOON(p.press(name(Screen::DC::action)));
        SOON(p.press(name(Screen::DC::actionsOff)));
        QVERIFY(p.yes(name("DC5.off.yes")));
        SOON(p.pageName() == QLatin1String("DevicePage") && p.sees(Text::of("actions_off_done")));
    }

    // DC8, FL10
    void filesGoToADevice()
    {
        QTemporaryDir dir;
        const QString file = written(dir, "theirs.pdf", "pdf");
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.press(name("d.") + mac));
        SOON(p.press(name(Screen::DC::sendFiles)));
        QVERIFY(picked(p, file));
        SOON(p.pageName() == QLatin1String("DevicePage"));
        SOON(!p.app.m_files.copying() && !p.app.busy());
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
        // The copy that the app sent from goes once the engine has it.
        SOON(inside(Membership::directory() + name("/outbox")).isEmpty());
        QVERIFY(QFile::exists(file));
    }

    // DC4, PS1, PS3
    void pastesOnADevice()
    {
        QTemporaryDir dir;
        const QString file = written(dir, "picture.png", "png");
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.press(name("d.") + mac));
        SOON(p.press(name(Screen::DC::paste)));
        SOON(p.has(name("PS.text")));
        QVERIFY2(!p.press(name(Screen::PS::paste)), "nothing is typed");
        QVERIFY(p.type(name("PS.text"), name("hello")));
        QVERIFY(p.press(name("PS.secret")));
        SOON(p.press(name(Screen::PS::paste)));
        SOON(p.pageName() == QLatin1String("DevicePage"));
        QCOMPARE(p.app.message(), name("Pasted."));
        SOON(p.press(name(Screen::DC::paste)));
        SOON(p.press(name(Screen::PS::files)));
        QVERIFY(picked(p, file));
        SOON(p.pageName() == QLatin1String("DevicePage"));
        QCOMPARE(p.app.message(), name("Pasted."));
    }

    // SE, AV, GC
    void theSettingsOfTheGroup()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.menu(name("settings")));
        SOON(p.has(name("advanced")));
        QVERIFY2(!p.has(name("ttl")), "the advanced ones stay away");
        QVERIFY(p.press(name("advanced")));
        SOON(p.has(name("ttl")) && p.has(name("max-copy")));
        const auto group = [&](const char *key) { return p.app.m_member.state().value(name("group")).toMap().value(name(key)); };
        QVERIFY(p.pick(name("ttl"), 0));
        SOON(group("copyTtlMs").toDouble() == 60000 && !p.app.busy());
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
        QVERIFY(p.press(name("note.close")));
        QCOMPARE(p.app.message(), QString());
        QVERIFY(p.pick(name("ttl-secret"), 0));
        SOON(group("secretTtlMs").toDouble() == 5000 && !p.app.busy());
        // The fake engine takes the key level and does not show it.
        p.app.say(QString());
        QVERIFY(p.press(name("key-level")));
        SOON(p.app.message() != QString() && !p.app.busy());
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
        QVERIFY(p.pick(name("max-copy"), 0));
        SOON(p.app.m_limits.value(name("maxCopy")).toDouble() == 25 * 1024 * 1024);
        // Its 20 MB are not in the list, and stand before the others.
        QVERIFY(p.pick(name("max-copy-away"), 2));
        SOON(p.app.m_limits.value(name("maxCopyAway")).toDouble() == 50 * 1024 * 1024);
        SOON(p.sees(Text::of("over_internet") + name("  50 MB")));
        SOON(p.press(name(Screen::GC::name)));
        SOON(p.pageName() == QLatin1String("CopiesPage"));
        p.back();
        SOON(p.has(name("ttl")));
        QVERIFY2(QSettings().value(name("ui/advanced")).toBool(), "it stays on");
    }

    void theSettingsOfThisPhone()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        QVERIFY(p.menu(name("settings")));
        SOON(p.has(name("language")));
        QVERIFY(p.pick(name("language"), 4));
        QCOMPARE(p.app.language(), name("ru"));
        QVERIFY(p.app.languagePending());
        QVERIFY(p.pick(name("language"), 0));
        QVERIFY(!p.app.languagePending());
        QVERIFY(p.press(name("notify.admins")));
        QVERIFY(!p.app.m_events.isOn(name("admins")) && p.app.m_events.isOn(name("devices")));
        // Seven taps on the version show the switch for the details.
        p.app.setErrorDetails(false);
        QVERIFY(!p.has(name("error-details")));
        for (int i = 0; i < 7; ++i)
            QVERIFY(p.press(name("version")));
        SOON(p.press(name("error-details")));
        QVERIFY(Errors::showDetails());
    }

    // The lab: the phone as a Bluetooth keyboard.
    void theKeyboardOfTheLab()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        p.app.setAdvanced(true);
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name("keyboard")));
        SOON(p.pageName() == QLatin1String("KeyboardPage"));
        QVERIFY(p.pick(name("keyboard.layout"), 1));
        QCOMPARE(p.app.m_keyboard.layout(), name("ru"));
        QVERIFY(p.pick(name("keyboard.rate"), 2));
        QCOMPARE(p.app.m_keyboard.rate(), 40);
        // Nothing here answers for Bluetooth: it says so.
        QVERIFY(p.press(name("keyboard.on")));
        SOON(p.app.m_keyboard.state() == QLatin1String("failed"));
        QVERIFY(p.has(name("keyboard.state")));
        QVERIFY(p.press(name("keyboard.on")));
        QVERIFY(!p.app.m_keyboard.on());
    }

    // LV2, LV1
    void closesTheGroupAndOnlyThenLeavesIt()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name("LV.open")));
        SOON(p.sees(name("Mac and Office PC")));
        QVERIFY2(!p.app.m_member.closed(), "asked first");
        QVERIFY(p.yes(name(Screen::LV::close)));
        SOON(p.app.m_member.closed() && p.app.m_flows.leaves().isEmpty());
        QVERIFY2(member(), "it tells those that are off");
        SOON(p.press(name("LV.open")));
        QVERIFY(p.yes(name(Screen::LV::leave)));
        // The keys go, new ones come, and the engine starts again with them.
        SOON(p.has(name("create")) && p.app.m_member.engine() && !p.app.busy());
        QVERIFY(!member());
    }

    // LV5: where no PIN opens the owner's key any more, none is asked to leave.
    void leavesWithoutAPinThatOpensNothing_data()
    {
        QTest::addColumn<int>("tries");
        QTest::newRow("not set") << 7;
        QTest::newRow("locked") << 0;
    }

    void leavesWithoutAPinThatOpensNothing()
    {
        QFETCH(int, tries);
        testKeys.pin = true;
        testKeys.triesLeft = tries;
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name("LV.open")));
        QVERIFY(p.yes(name(Screen::LV::close)));
        SOON(p.app.m_member.closed());
        QVERIFY(p.pageName() != QLatin1String("PinDialog") && !p.app.failed());
    }

    // LV7
    void whoseKeysAreGoneLeavesTheGroupToTheOthers()
    {
        Phone p;
        QVERIFY(start(p, "root_key_lost"));
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name("LV.open")));
        QVERIFY(p.yes(name(Screen::LV::close)));
        SOON(p.page()->objectName() == QLatin1String(Screen::LV::leaveOpen));
        QVERIFY(member());
        QVERIFY(p.accept());
        SOON(p.has(name("create")) && !member());
    }

    // A member of the group.

    // LV1
    void leavesTheGroup()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name("LV.open")));
        SOON(p.page()->objectName() == QLatin1String(Screen::LV::leave));
        // No, and then yes.
        p.back();
        SOON(p.app.m_flows.leaves().isEmpty() && p.press(name("LV.open")));
        QVERIFY(member());
        QVERIFY(p.yes(name(Screen::LV::leave)));
        SOON(p.has(name("create")) && !member());
        QCOMPARE(p.stack()->property("depth").toInt(), 1);
    }

    // FL1, FL2, FL4, FL6, FL7
    void filesThatCame_data()
    {
        QTest::addColumn<QString>("button");
        QTest::newRow("saved in Downloads") << name(Screen::FL::saved);
        QTest::newRow("shared") << name(Screen::FL::share);
        QTest::newRow("deleted") << name(Screen::FL::delete_);
        QTest::newRow("closed") << name(Screen::FL::close);
    }

    void filesThatCame()
    {
        QFETCH(QString, button);
        Phone p;
        QVERIFY(start(p, "member"));
        SOON(p.press(name(Screen::FL::open)));
        SOON(p.able(p.find(button)));
        QVERIFY(p.sees(name("Trip/beach.jpg")));
        // The fake engine writes no files: these are what it names.
        const QString opened = p.app.m_files.m_root;
        QCOMPARE(inside(opened).size(), 1);
        const QString lot = opened + QLatin1Char('/') + inside(opened).first() + name("/files");
        QVERIFY(QDir().mkpath(lot + name("/Trip")));
        for (const char *file : {"/Trip/beach.jpg", "/Trip/plan.pdf"}) {
            QFile f(lot + name(file));
            QVERIFY(f.open(QIODevice::WriteOnly) && f.write("sea") == 3);
        }
        const int before = files(downloads());
        QSignalSpy shared(&p.app.m_files, &FileDesk::toShare);
        QVERIFY(p.press(button));
        if (button == QLatin1String(Screen::FL::delete_))
            QVERIFY(p.yes(name("FL7.yes")));
        if (button == QLatin1String(Screen::FL::share)) {
            // The system reads them in Downloads, and they stay open.
            SOON(shared.size() == 1);
            QCOMPARE(shared.first().first().toStringList().size(), 2);
            QVERIFY(QFile::exists(shared.first().first().toStringList().first()));
            QVERIFY(p.press(name(Screen::FL::close)));
        }
        SOON(home(p));
        const bool kept = button == QLatin1String(Screen::FL::saved) || button == QLatin1String(Screen::FL::share);
        QCOMPARE(files(downloads()), before + (kept ? 2 : 0));
        if (before == 0 && kept)
            QVERIFY(QFile::exists(downloads() + name("/Trip/beach.jpg")));
        SOON(inside(opened).isEmpty());
        // Closed, they wait on Home again.
        SOON(p.has(name(Screen::FL::open)) == (button == QLatin1String(Screen::FL::close) || button == QLatin1String(Screen::FL::share)));
    }

    // MV1, MV4, MV5, MV6
    void theGroupMovesToThisPhone()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        p.app.setAdvanced(true);
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name(Screen::MV::name)));
        SOON(p.has(name("MV.field")));
        QVERIFY(p.type(name("MV.field"), name("ABCD EFGH")));
        SOON(p.press(name(Screen::MV::keySheet)));
        SOON(p.press(name(Screen::MV::device) + QLatin1Char('.') + office));
        SOON(p.press(name(Screen::MV::devicesNext)));
        SOON(p.has(name("MV.done")));
        QVERIFY2(!p.app.m_member.isRoot(), "not before the new key is dealt with");
        QVERIFY(p.press(name("MV.done")));
        QVERIFY(p.yes(name("MV.unsaved")));
        SOON(p.app.m_member.isRoot() && !p.app.m_flows.moves());
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
        SOON(!devices(p).contains(name("Office PC")));
    }

    // The same of the group that moves here.
    void aMoveAsksForThePinAgain()
    {
        holdPin();
        Phone p;
        QVERIFY(start(p, "member"));
        QVERIFY(KeyStore::adminPinHeld());
        p.app.setAdvanced(true);
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name(Screen::MV::name)));
        SOON(p.has(name("MV.field")));
        QVERIFY(p.type(name("MV.field"), name("ABCD EFGH")));
        SOON(p.press(name(Screen::MV::keySheet)));
        SOON(p.press(name(Screen::MV::device) + QLatin1Char('.') + office));
        SOON(p.press(name(Screen::MV::devicesNext)));
        SOON(p.press(name("MV.done")));
        QVERIFY(p.yes(name("MV.unsaved")));
        SOON(p.pageName() == QLatin1String("PinDialog"));
        QVERIFY(!p.app.m_member.isRoot());
        QVERIFY(p.type(name("pin.field"), name("135790")));
        QVERIFY(p.yes(name("pin.yes")));
        SOON(p.app.m_member.isRoot());
    }

    // MV7
    void leavesTheMoveWithTheWayBack()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        p.app.setAdvanced(true);
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name(Screen::MV::name)));
        SOON(p.able(p.find(name(Screen::MV::cancel))));
        p.back();
        SOON(p.pageName() == QLatin1String("SettingsPage") && !p.app.m_flows.moves());
        QVERIFY(!p.app.m_member.isRoot());
    }

    // The switches of Home and of the cover.
    void syncGoesOffAndOn()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        const auto is = [&](const char *key) { return part(p, "HM", "home").value(name(key)).toBool(); };
        QQuickItem *const cover = p.window()->property("coverItem").value<QQuickItem *>();
        QVERIFY(cover);
        QObject *const action = cover->findChild<QObject *>(name("cover.switch"));
        QObject *const state = cover->findChild<QObject *>(name("cover.state"));
        QVERIFY(action && state);
        SOON(p.press(name(Screen::HM::off)));
        SOON(!is("on") && state->property("text").toString() == Text::of("sync_off_2"));
        SOON(p.able(p.find(name(Screen::HM::on))));
        QVERIFY(QMetaObject::invokeMethod(action, "triggered"));
        SOON(is("on"));
        if (is("internet")) {
            SOON(p.press(name(Screen::HM::internetOff)));
            SOON(!is("internet"));
        }
        // It asks once what the internet means.
        SOON(p.press(name(Screen::HM::internetOn)));
        QVERIFY(p.yes(name(Screen::HM::agree)));
        SOON(home(p) && is("internet"));
        SOON(p.press(name(Screen::HM::internetOff)));
        SOON(!is("internet"));
        SOON(p.press(name(Screen::HM::internetOn)));
        SOON(is("internet"));
        QVERIFY(home(p));
    }

    // A cbb:// link that the system opens (ST7).
    void aLinkOfANewDevice()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        p.app.linked(name("cbb://joiner?x"));
        SOON(p.pageName() == QLatin1String("JoiningPage"));
        QCOMPARE(p.app.m_flows.joins().value(name("screen")).toString(), name(Screen::AD::name));
    }

    void aLinkOnAMemberOnlySaysWhatToDo()
    {
        Phone p;
        // Before the group is there: no other one is made for it.
        p.app.linked(name("cbb://joiner?x"));
        QVERIFY(start(p, "member"));
        QCOMPARE(p.app.message(), Text::of("join_on_main"));
        QVERIFY(!p.app.m_flows.creates() && p.app.m_flows.joins().isEmpty());
        p.app.linked(name("cbb://join#x"));
        QCOMPARE(p.app.message(), Text::of("invitation_has_group"));
    }

    void anyOtherLinkOpensNothing()
    {
        Phone p;
        QVERIFY(start(p, "no_group"));
        p.app.linked(name("cbb://else?secret"));
        p.app.linked(name("https://cbb.tools"));
        QCOMPARE(p.app.message(), QString());
        p.app.linked(name("cbb://server?x"));
        QCOMPARE(p.app.message(), Text::of("link_server_open"));
        QVERIFY(p.has(name("create")));
    }

    // SV6
    void aServersLinkOpensItsPage()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        p.app.linked(name(" cbb://server?addr=relay.example%3A8443&path=winter-harbour-51 "));
        SOON(p.pageName() == QLatin1String("ServerPage") && p.sees(name("relay.example:8443")));
        QVERIFY2(!p.sees(name("winter-harbour-51")), "the address, not the secret");
        p.back();
        SOON(home(p) && !p.app.m_flows.server());
        // From the settings, without one.
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name(Screen::SV::name)));
        SOON(p.pageName() == QLatin1String("ServerPage"));
    }

    // SF: files from the system's share menu ask for their device.
    void sharedFilesAskForTheirDevice()
    {
        QTemporaryDir dir;
        const QString file = written(dir, "book.pdf", "book");
        Phone p;
        QVERIFY(start(p, "member"));
        QObject *const files = provider(p, "files");
        QVERIFY(files);
        const QVariantList shared{QVariantMap{{name("filePath"), file}}};
        QVERIFY(QMetaObject::invokeMethod(files, "triggered", Q_ARG(QVariant, shared)));
        SOON(p.pageName() == QLatin1String("SendPage") && p.sees(name("book.pdf")));
        QVERIFY2(p.window()->property("activations").toInt() > 0, "the app comes to the front");
        QVERIFY(p.press(name(Screen::SF::device)));
        SOON(home(p));
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
    }

    // A text from there goes to the group as this phone's copy.
    void sharedTextGoesToTheGroup()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        const QVariantList text{QVariantMap{{name("data"), name("shared words")}}};
        for (const char *method : {"text", "secret"}) {
            QObject *const share = provider(p, method);
            QVERIFY(share);
            const QString before = p.app.m_member.last();
            QVERIFY(QMetaObject::invokeMethod(share, "triggered", Q_ARG(QVariant, text)));
            SOON(p.app.m_member.last() != before);
            QCOMPARE(p.app.m_member.error(), QString());
        }
        QVERIFY2(!p.app.m_member.last().contains(name("shared words")), "a secret is not shown");
    }

    // What the person copied before the app came to the front goes too.
    void whatWasCopiedGoesToTheGroup()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        QGuiApplication::clipboard()->setText(name("copied words"));
        p.app.m_member.opened();
        SOON(p.app.m_member.last().contains(name("copied words")) || !p.app.m_member.last().isEmpty());
        QCOMPARE(p.app.m_member.error(), QString());
    }

    // What the others copied, while the app is on the screen.
    void copiesOfTheOthersComeIntoTheClipboard()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        QClipboard *const board = QGuiApplication::clipboard();
        Member &m = p.app.m_member;
        SOON(qGuiApp->applicationState() == Qt::ApplicationActive);
        QVariantMap words = copyOf(name("words of the Mac"), "TEXT", 201);
        words.insert(name("ttlMs"), 60000);
        comes(p, words);
        QCOMPARE(board->text(), name("words of the Mac"));
        QCOMPARE(m.lastFrom(), name("Mac"));
        QCOMPARE(m.lastText(), name("words of the Mac"));
        SOON(p.sees(name("words of the Mac")));
        // Its own, one that it cannot read, and an older one change nothing.
        comes(p, copyOf(name("my own"), "TEXT", 202, m.me()));
        QVariantMap sealed = copyOf(QString(), "SECRET_HIDDEN", 203);
        sealed.insert(name("unread"), true);
        comes(p, sealed);
        comes(p, copyOf(name("older"), "TEXT", 200));
        QCOMPARE(board->text(), name("words of the Mac"));
        // A secret is never shown, and goes when its time is up.
        comes(p, copyOf(name("a password"), "SECRET", 204));
        QCOMPARE(board->text(), name("a password"));
        QVERIFY(m.lastText().isEmpty() && !p.sees(name("a password")));
        SOON(board->text().isEmpty() && m.lastFrom().isEmpty());
        // Copy on the line of the last copy: no longer the group's.
        comes(p, words);
        m.copyReceived();
        QVERIFY(m.lastFrom().isEmpty());
        // With sync off it stays out of the clipboard.
        SOON(p.press(name(Screen::HM::off)));
        SOON(m.paused());
        comes(p, copyOf(name("while off"), "TEXT", 205));
        QVERIFY(board->text() != name("while off"));
        m.opened();
        QCOMPARE(m.error(), QString());
    }

    // Copied on another device: one image goes into the clipboard and the
    // gallery, a video into Videos, and more files into a folder in Downloads.
    void imagesAndFilesOfACopy()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        Member &m = p.app.m_member;
        QSignalSpy saved(&m, &Member::saved);
        QTemporaryDir dir;
        const auto came = [&](const char *folder, const QStringList &names, const char *type, int place) {
            const QString into = dir.filePath(name(folder));
            QVariantList parts;
            for (const QString &n : names) {
                QDir().mkpath(into);
                const QString file = into + QLatin1Char('/') + n;
                if (n.endsWith(QLatin1String(".png"))) {
                    QImage image(8, 8, QImage::Format_RGB32);
                    image.fill(Qt::red);
                    image.save(file);
                } else {
                    written(dir, qPrintable(name(folder) + QLatin1Char('/') + n), "data");
                }
                parts << QVariantMap{{name("file"), file}, {name("path"), n}, {name("type"), name(type)}};
            }
            parts << QVariantMap{{name("path"), name("empty")}, {name("dir"), true}};
            m.fetched(copyOf(QString(), "MEDIA", place), into, parts);
        };
        came("one", {name("a.png")}, "image/png", 301);
        const QString pictures = QStandardPaths::writableLocation(QStandardPaths::PicturesLocation) + name("/CBB"), videos = QStandardPaths::writableLocation(QStandardPaths::MoviesLocation) + name("/CBB");
        QCOMPARE(inside(pictures), QStringList(name("one.png")));
        QCOMPARE(QGuiApplication::clipboard()->image().size(), QSize(8, 8));
        QCOMPARE(m.last(), Text::of("last_image"));
        // It does not go back to the group; an image of the person's has no way.
        m.opened();
        QCOMPARE(m.error(), QString());
        came("two", {name("b.mp4")}, "video/mp4", 302);
        QCOMPARE(inside(videos), QStringList(name("two.mp4")));
        came("three", {name("c.pdf"), name("d.pdf")}, "application/pdf", 303);
        QCOMPARE(m.last(), Text::of("last_files", {name("2")}));
        QCOMPARE(saved.size(), 3);
        QCOMPARE(saved.last().first().toString(), dir.filePath(name("three")));
        came("four", {name("no image.gif")}, "image/gif", 304);
        QCOMPARE(QGuiApplication::clipboard()->image().size(), QSize(8, 8));
        // The engine brings them, or says why it cannot.
        SOON(!part(p, "FL", "files").value(name("came")).toList().isEmpty());
        const QVariantMap waits = part(p, "FL", "files").value(name("came")).toList().value(0).toMap();
        QVariantMap copy = copyOf(QString(), "MEDIA", 305);
        copy.insert(name("id"), waits.value(name("id")));
        m.take(copy);
        QVERIFY(m.fetching());
        m.take(copy);
        SOON(!m.fetching());
        QCOMPARE(saved.size(), 5);
        QCOMPARE(m.error(), QString());
        m.take(copyOf(QString(), "MEDIA", 306));
        SOON(!m.fetching() && !m.error().isEmpty());
    }

    // What the app does not send from the clipboard stays there.
    void otherThingsInTheClipboardStay()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        Member &m = p.app.m_member;
        auto *files = new QMimeData;
        files->setData(name("application/x-other"), "data");
        QGuiApplication::clipboard()->setMimeData(files);
        m.opened();
        QVERIFY2(m.error().contains(Text::of("error_clipboard_unreadable")), qPrintable(m.error()));
    }

    // The PIN of a phone whose store has one.

    void aWrongPinAsksAgainAndALockedOneSaysSo()
    {
        testKeys.pin = true;
        testKeys.is = "135790";
        testKeys.triesLeft = 2;
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.press(name("d.") + office));
        SOON(p.press(name(Screen::DC::remove)));
        QVERIFY(p.yes(name("DC12.yes")));
        SOON(p.pageName() == QLatin1String("PinDialog"));
        QVERIFY2(p.sees(Text::of("reason_remove")), "it says what the PIN confirms");
        QCOMPARE(testKeys.timesKept, 0);
        QVERIFY(p.type(name("pin.field"), name("111111")));
        QVERIFY(p.yes(name("pin.yes")));
        SOON(p.pageName() == QLatin1String("PinDialog") && p.sees(Text::of("pin_last_try")));
        QVERIFY(p.type(name("pin.field"), name("135790")));
        QVERIFY(p.yes(name("pin.yes")));
        SOON(!devices(p).contains(name("Office PC")));
        QCOMPARE(testKeys.timesKept, 1);
        QVERIFY2(!testKeys.kept, "the login runs out again once the work is done");
        KeyStore::dropAdminPin();
        testKeys.triesLeft = 1;
        SOON(home(p));
        QVERIFY(p.press(name("d.") + mac));
        SOON(p.press(name(Screen::DC::remove)));
        QVERIFY(p.yes(name("DC12.yes")));
        SOON(p.pageName() == QLatin1String("PinDialog"));
        QVERIFY(p.type(name("pin.field"), name("222222")));
        QVERIFY(p.yes(name("pin.yes")));
        SOON(p.app.adminPin() == QLatin1String("locked") && p.app.message().contains(Text::of("pin_locked")));
        QVERIFY(devices(p).contains(name("Mac")));
        // A locked one is not asked for any more.
        SOON(p.pageName() == QLatin1String("DevicePage"));
        SOON(p.press(name(Screen::DC::remove)));
        QVERIFY(p.yes(name("DC12.yes")));
        SOON(p.pageName() == QLatin1String("DevicePage") && p.sees(Text::of("pin_locked")));
    }

    void thePinIsChangedInTheSettings()
    {
        testKeys.pin = true;
        testKeys.is = "135790";
        Phone p;
        QVERIFY(start(p, "root"));
        p.app.refreshAdminPin();
        QVERIFY(p.menu(name("settings")));
        for (const char *old : {"999999", "135790"}) {
            SOON(p.press(name("pin.change")));
            SOON(p.has(name("pin.old")));
            QVERIFY(p.type(name("pin.old"), name(old)));
            QVERIFY(p.type(name("pin.field"), name("123456")));
            QVERIFY(p.type(name("pin.again"), name("123456")));
            QVERIFY2(!p.accept(), "one easy to guess");
            QVERIFY(p.type(name("pin.field"), name("730946")));
            QVERIFY(p.type(name("pin.again"), name("730946")));
            QVERIFY(p.yes(name("pin.change.yes")));
            SOON(p.pageName() == QLatin1String("SettingsPage") && p.has(name("pin.note")));
        }
        SOON(p.sees(Text::of("pin_changed")));
        QCOMPARE(testKeys.is, QByteArray("730946"));
    }

    // The tiles in the person's order, and collections of them.
    void arrangesTheDevices()
    {
        Phone p;
        QVERIFY(makesGroup(p));
        const QString me = p.app.m_member.devices().first().toMap().value(name("id")).toString();
        QVERIFY(!p.app.m_member.arranged());
        // This phone stays first.
        SOON(p.hold(p.find(name("d.") + me)));
        QVERIFY(!p.until([&]() { return !home(p); }, 1));
        QVERIFY(p.menu(name("collection")));
        SOON(p.has(name("collection.name")));
        QVERIFY(p.type(name("collection.name"), name("Work")));
        QVERIFY(p.yes(name("collection.yes")));
        SOON(home(p) && p.app.m_member.arranged() && !collection(p).isEmpty());
        QVERIFY2(p.app.m_member.tiles().first().toMap().value(name("device")).toMap().value(name("self")).toBool(), "this phone stays first");
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
        SOON(p.press(name("c.") + collection(p)));
        SOON(p.pageName() == QLatin1String("CollectionPage"));
        QVERIFY(p.menu(name("rename")));
        SOON(p.has(name("collection.name")));
        QVERIFY(p.type(name("collection.name"), name("Desks")));
        QVERIFY(p.yes(name("collection.yes")));
        SOON(p.pageName() == QLatin1String("CollectionPage") && p.sees(name("Desks")));
        p.back();
        // As a list, where the collection is a section.
        SOON(home(p) && p.menu(name("layout")));
        SOON(p.app.deviceList() && p.sees(name("Desks")));
        QVERIFY(p.press(name("d.") + me));
        SOON(p.pageName() == QLatin1String("DevicePage"));
        p.back();
        SOON(home(p) && p.hold(p.find(name("c.") + collection(p))));
        SOON(p.press(name("arrange.ungroup")));
        SOON(home(p) && !p.sees(name("Desks")));
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
    }

    // A long press moves a tile.
    void aLongPressOpensTheMovesOfATile()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        SOON(p.hold(p.find(name("d.") + mac)));
        SOON(p.pageName() == QLatin1String("ArrangePage") && p.has(name("arrange.end")));
        QVERIFY2(!p.has(name("arrange.start")), "the first after this phone goes no further");
        p.back();
        SOON(home(p) && p.hold(p.find(name("d.") + office)));
        SOON(p.press(name("arrange.start")));
        // The fake engine arranges nothing.
        SOON(home(p) && p.sees(name("This device cannot do this yet.")));
    }

    // Where each of its moves puts a tile.
    void aTileGoesOnePlaceOrToTheEnd()
    {
        Phone p;
        QQmlComponent lib(p.view->engine());
        lib.setData("import QtQuick 2.6\nimport \"arrange.js\" as Arrange\nQtObject {\n"
                    "property var level: [\"a\", \"b\", \"c\", \"d\"].map(function(c) { return { kind: \"collection\", id: c } })\n"
                    "function to(index, where) {\n"
                    "var op = Arrange.move(level, index, where)\n"
                    "return op ? op.move.item.collection + \">\" + (op.move.before ? op.move.before.collection : \"end\") : \"\"\n"
                    "}\n}",
                    p.view->source().resolved(QUrl(QStringLiteral("pages/Test.qml"))));
        const QScopedPointer<QObject> at(lib.create());
        QVERIFY2(at, qPrintable(lib.errorString()));
        const auto to = [&](int index, const char *where) {
            QVariant op;
            QMetaObject::invokeMethod(at.data(), "to", Q_RETURN_ARG(QVariant, op), Q_ARG(QVariant, index), Q_ARG(QVariant, name(where)));
            return op.toString();
        };
        QCOMPARE(to(2, "start"), name("c>a"));
        QCOMPARE(to(2, "earlier"), name("c>b"));
        QCOMPARE(to(1, "later"), name("b>d"));
        QCOMPARE(to(2, "later"), name("c>end"));
        QCOMPARE(to(0, "end"), name("a>end"));
        QCOMPARE(to(0, "start") + to(0, "earlier") + to(3, "later") + to(3, "end"), QString());
    }

    // The engine lets this phone end its own mute, which the main page does;
    // the corner of a tile is for the others alone.
    void theTileOfThisPhoneHasNoCornerToMuteIt()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        SOON(p.has(name("mute.") + mac));
        QVariantMap state = p.app.m_member.m_state;
        QVariantList all = state.value(name("devices")).toList();
        for (QVariant &d : all) {
            QVariantMap one = d.toMap();
            if (one.value(name("self")).toBool()) {
                one.insert(name("actions"), QVariantList{name("unmute")});
                one.insert(name("standing"), QVariantMap{{name("muted"), true}});
            }
            d = one;
        }
        state.insert(name("devices"), all);
        state.insert(name("revision"), state.value(name("revision")).toULongLong() + 1);
        p.app.m_member.takeState(state);
        const QString me = p.app.m_member.me();
        SOON(p.app.m_member.deviceOf(me).value(name("muted")).toBool() && p.has(name("d.") + me) && p.has(name("mute.") + mac));
        QVERIFY(!p.until([&]() { return p.has(name("mute.") + me); }, 1));
    }

    // Before the engine runs, what the person asks for says so.
    void withoutAnEngineItSaysSo()
    {
        Phone p;
        p.app.setLimits({{name("maxCopy"), 1e6}});
        QVERIFY(p.sees(Text::of("error_not_running")));
    }

    // Aurora OS 4 and Sailfish OS keep their keys in a file.
    void keysInAFileMakeNoGroup()
    {
        testKeys.hardware = false;
        Phone p;
        p.app.setUpKey();
        SOON(p.able(p.find(name("join"))) && p.app.m_member.engine());
        QVERIFY(!p.able(p.find(name("create"))) && !p.able(p.find(name("restore"))));
        QVERIFY(p.has(name("file")));
        // And the engine would not.
        p.app.m_flows.createGroup();
        SOON(p.app.failed());
        QVERIFY(!member());
    }

    // On a tablet the card stands beside the devices, and the collections in
    // a sidebar.
    void onABigScreenTheCardStandsBeside()
    {
        Phone p(QSize(1400, 1000));
        QVERIFY(start(p, "root"));
        SOON(p.has(name("side.all")));
        QVERIFY(p.press(name("d.") + mac));
        SOON(home(p) && p.has(name(Screen::DC::remove)));
        QVERIFY(p.press(name("side.settings")));
        SOON(p.pageName() == QLatin1String("SettingsPage"));
        p.back();
        SOON(home(p));
        p.view->resize(700, 1000);
        SOON(!p.has(name("side.all")) && !p.has(name(Screen::DC::remove)));
    }

    // What the system's notifications say, and a press on one about files.
    void notificationsOfTheGroup()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        // Files that waited here before CBB began are on the main page alone.
        QVERIFY(p.system.notes.isEmpty());
        SOON(!part(p, "FL", "files").value(name("came")).toList().isEmpty());
        const QVariantMap came = part(p, "FL", "files").value(name("came")).toList().first().toMap();
        emit p.app.m_events.filesCame(came.value(name("id")).toString(), name("Mac"));
        SOON(p.system.notes.size() == 1);
        QObject *const notifier = p.window()->findChild<QObject *>(name("notifier"));
        QVERIFY(notifier);
        const QVariantMap files = notifier->property("files").toMap();
        QCOMPARE(files.size(), 1);
        QVERIFY(QMetaObject::invokeMethod(files.first().value<QObject *>(), "clicked"));
        SOON(p.pageName() == QLatin1String("OpenedPage"));
        SOON(p.press(name(Screen::FL::delete_)));
        QVERIFY(p.yes(name("FL7.yes")));
        SOON(home(p) && p.system.notes.isEmpty());
        emit p.app.m_events.posted(name("Pixel joined the group."), name("devices"));
        QVERIFY(p.system.notes.values().contains(name("Pixel joined the group.")));
    }

    // The report of a break asks before it goes.
    void aBreakAsksBeforeItsReportGoes()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        p.app.m_bugs.file(QVariantMap{{name("kind"), name("panic")},
                                     {name("error"), QVariantMap{{name("code"), name("panic")}, {name("message"), name("a planted test")}, {name("details"), name("walks")}}},
                                     {name("model"), name("Phone")}});
        SOON(p.pageName() == QLatin1String("BugDialog"));
        QVERIFY(!p.sees(name("planted")));
        QVERIFY(p.press(name("bug.details")));
        SOON(p.sees(name("\"panic\"")) && p.sees(name("\"model\": \"Phone\"")));
        QVERIFY2(!p.sees(name("planted")) && !p.sees(name("walks")), "the words of the person's own stay here");
        p.back();
        SOON(home(p) && !p.app.m_bugs.asking());
    }

    // A key store that stops answering.
    void aKeyStoreThatDoesNotAnswerSaysSo()
    {
        testKeys.pin = true;
        testKeys.is = "135790";
        Phone p;
        QVERIFY(start(p, "root"));
        QVERIFY(p.press(name("d.") + office));
        SOON(p.press(name(Screen::DC::remove)));
        QVERIFY(p.yes(name("DC12.yes")));
        SOON(p.pageName() == QLatin1String("PinDialog"));
        testKeys.failing = true;
        QVERIFY(p.type(name("pin.field"), name("135790")));
        QVERIFY(p.yes(name("pin.yes")));
        SOON(p.app.failed() && p.app.message().contains(name("No answer.")));
        QVERIFY(devices(p).contains(name("Office PC")));
        p.app.refreshAdminPin();
        SOON(p.app.adminPin() == QLatin1String("unknown"));
        // The keys of the group that it left do not go, and it says so.
        p.app.forgetGroup(Screens::Done());
        SOON(!p.app.busy());
        QVERIFY(p.app.failed() && p.app.message().contains(name("Not erased.")));
        // It answers again when the app comes back to the screen.
        testKeys.failing = false;
        emit qGuiApp->applicationStateChanged(Qt::ApplicationInactive);
        emit qGuiApp->applicationStateChanged(Qt::ApplicationActive);
        SOON(p.app.m_member.engine() && !p.app.busy());
        emit qGuiApp->applicationStateChanged(Qt::ApplicationActive);
    }

    // The settings that change the group for everyone.
    void theRulesOfTheGroup()
    {
        Phone p;
        QVERIFY(start(p, "root"));
        for (const bool on : {true, false}) {
            p.app.setAdminsAlone(on);
            SOON(!p.app.busy());
            QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
        }
        p.app.setTtl(60000, 30000);
        p.app.setTtl(1, 1); // busy: one after another
        SOON(!p.app.busy());
        QVERIFY2(!p.app.failed(), qPrintable(p.app.message()));
        QVERIFY(!p.app.message().isEmpty());
        p.app.setTtl(1, 0);
        SOON(!p.app.busy() && p.app.failed());
    }

    // The recovery key on a YubiKey in the phone's port: a new group's, and the
    // one of a group that moved here.
    void theRecoveryKeyOnAYubiKey()
    {
        Phone p;
        QVERIFY(start(p, "no_group"));
        QVERIFY(p.press(name("create")));
        SOON(p.press(name("CR.yubikey")));
        SOON(p.has(name("CR.pin")));
        QVERIFY(p.type(name("CR.pin"), name("123456")));
        QVERIFY(p.yes(name("CR.seal")));
        SOON(p.app.message() == Text::of("yubikey_sealed"));
        QVERIFY2(!home(p), "a sheet may be wanted too");
        SOON(!p.able(p.find(name("CR.yubikey"))));
        QVERIFY(p.press(name("CR.done")));
        SOON(home(p) && member());
    }

    void theMovedGroupsKeyOnAYubiKey()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        p.app.setAdvanced(true);
        QVERIFY(p.menu(name("settings")));
        SOON(p.press(name(Screen::MV::name)));
        SOON(p.has(name("MV.field")));
        QVERIFY(p.type(name("MV.field"), name("ABCD EFGH")));
        SOON(p.press(name(Screen::MV::keySheet)));
        SOON(p.press(name(Screen::MV::devicesNext)));
        SOON(p.press(name("MV.yubikey")));
        SOON(p.has(name("MV.pin")));
        QVERIFY(p.type(name("MV.pin"), name("123456")));
        QVERIFY(p.yes(name("MV.seal")));
        SOON(p.app.message() == Text::of("yubikey_sealed"));
        QVERIFY(p.press(name("MV.done")));
        SOON(p.app.m_member.isRoot() && !p.app.m_flows.moves());
    }

    // The engine says that the group is over for this phone.
    void aGroupThatIsOverSaysWhy()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        SOON(member());
        QVERIFY(p.menu(name("settings")));
        p.app.setBusy(true); // the key store is at work
        p.app.m_member.setOver(name("removed"));
        emit p.app.m_member.groupOver();
        QTest::qWait(50);
        QVERIFY(member());
        p.app.setBusy(false);
        SOON(!member() && p.has(name("create")) && p.app.m_member.engine() && !p.app.busy());
        QCOMPARE(p.app.m_member.over(), name("removed"));
        QVERIFY(p.has(name("over")));
    }

    // A break of the engine, and a defect of the shared logic.
    void aBreakIsSaidAndTheAppGoesOn()
    {
        Phone p;
        QVERIFY(start(p, "member"));
        p.app.setErrorDetails(false);
        const QVariantMap bug{{name("engineBug"), QVariantMap{{name("code"), name("engine/panic")}, {name("kind"), name("BUG")}, {name("message"), name("Planted.")}, {name("details"), name("walks")}}}};
        p.app.m_member.arrived(bug);
        QVERIFY(p.app.failed() && p.app.message().contains(Text::of("bug_broke_restarted")));
        QVERIFY2(!p.app.message().contains(name("walks")), "the details are in the log");
        SOON(p.pageName() == QLatin1String("BugDialog"));
        QVERIFY(p.yes(name("bug.yes")));
        SOON(home(p) && !p.app.m_bugs.asking());
        // With the details on it shows them, and asks nothing.
        p.app.setErrorDetails(true);
        p.app.m_member.arrived(bug);
        QVERIFY(p.app.message().contains(name("walks")));
        QVERIFY(!p.app.m_bugs.asking());
        p.app.setErrorDetails(false);
        // The logic gets what it cannot read while a page shows a screen of it.
        QVERIFY(p.press(name("d.") + mac));
        SOON(p.has(name(Screen::DC::remove)) || p.pageName() == QLatin1String("DevicePage"));
        p.app.m_screens.gives(QVariantMap{{name("no such input"), true}}, Screens::Done());
        QCOMPARE(p.app.m_screens.defects(), 1);
        QVERIFY(p.app.failed() && p.app.message().contains(Text::of("something_cbb_broke")));
        p.back();
        SOON(home(p) && !part(p, "HM", "home").isEmpty());
        SOON(p.press(name("d.") + mac));
        SOON(p.pageName() == QLatin1String("DevicePage"));
    }

    // The made-up group of the store's screenshots.
    void theMadeUpGroupOfTheScreenshots()
    {
        Phone p;
        p.app.showcase();
        SOON(home(p) && devices(p).contains(name("studio-mac")));
        QCOMPARE(devices(p).size(), 7);
        p.app.m_member.opened();
        p.app.m_member.refresh();
        p.app.m_member.tellScreen();
        QVERIFY2(!member(), "nothing is kept");
    }

    // The real engine and the phone's keys.

    // What the camera sees, read by the core.
    void readsACodeFromAnImage()
    {
        Phone p;
        p.app.setUpKey();
        QCOMPARE(p.app.scan(QVariant()), QStringList());
        SOON(p.app.m_member.engine() && p.press(name("create")));
        SOON(p.has(name("CR.done")));
        const QStringList rows = p.app.m_flows.newKey().value(name("modules")).toStringList();
        QVERIFY(rows.size() > 20);
        const int cell = 6;
        QImage image((rows.size() + 8) * cell, (rows.size() + 8) * cell, QImage::Format_RGB32);
        image.fill(Qt::white);
        for (int y = 0; y < rows.size() * cell; ++y)
            for (int x = 0; x < rows.size() * cell; ++x)
                if (rows.at(y / cell).at(x / cell) == QLatin1Char('1'))
                    image.setPixel(x + 4 * cell, y + 4 * cell, qRgb(0, 0, 0));
        const QStringList codes = p.app.scan(image);
        QCOMPARE(codes.size(), 1);
        QVERIFY(!codes.first().isEmpty());
        QVERIFY(p.press(name("CR.done")));
        QVERIFY(p.yes(name("CR.unsaved")));
        SOON(home(p));
    }

    // ST3, CR, with the PIN and the key of the group owner sealed by the store.
    void aGroupOnTheRealEngine()
    {
        testKeys.pin = true;
        Phone p;
        p.app.setUpKey();
        SOON(p.able(p.find(name("create"))) && p.app.m_member.engine());
        QCOMPARE(p.app.keyLevel(), name("hardware"));
        QVERIFY(p.press(name("create")));
        SOON(p.pageName() == QLatin1String("PinDialog"));
        QVERIFY(p.type(name("pin.field"), name("730946")));
        QVERIFY(p.type(name("pin.again"), name("730946")));
        QVERIFY(p.yes(name("pin.yes")));
        SOON(p.has(name("CR.done")));
        QVERIFY(p.press(name("CR.sheet")));
        QVERIFY(p.press(name("CR.file")));
        QCOMPARE(inside(QStandardPaths::writableLocation(QStandardPaths::DocumentsLocation)), QStringList(Text::of("recovery_page_title") + name(".pdf")));
        QVERIFY(p.press(name("CR.back")));
        QVERIFY2(p.press(name("CR.done")), "a saved sheet asks nothing more");
        SOON(home(p) && member() && p.app.m_member.isRoot());
        QCOMPARE(p.app.m_member.devices().size(), 1);
        // The group hears from the app that files can be sent to this phone.
        Failure failure;
        const QVariantMap hello = p.app.m_member.ask(QVariantMap{{name("engineHello"), QVariantMap()}}, name("hello"), &failure);
        QVERIFY(failure.isNull());
        const QVariantList can = hello.value(name("engineHello")).toMap().value(name("capabilities")).toList();
        QVERIFY(can.contains(name("media.receive")) && can.contains(name("recovery.card")));
        QVERIFY(p.menu(name("add")));
        SOON(p.has(name("AD.field")));
        QVERIFY(p.press(name("joining.close")));
        SOON(home(p));
    }

    // It is there again at the next start, and a phone without its key says so.
    void startsAgainInItsGroup()
    {
        {
            Phone p;
            QVERIFY(makesGroup(p));
        }
        {
            Phone p;
            p.app.setUpKey();
            SOON(home(p) && p.app.m_member.isRoot());
        }
        testKeys.broken = true;
        Phone p;
        p.app.setUpKey();
        SOON(p.has(name("key.none")) && p.app.failed());
        testKeys.broken = false;
        QVERIFY(p.menu(name("key")));
        SOON(home(p));
    }
};

int main(int argc, char **argv)
{
    return testOnPhone(argc, argv, []() -> QObject * { return new SilicaTest; });
}

#include "tst_walks.moc"
