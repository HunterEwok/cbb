// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's code that needs no screen, on the computer with desktop Qt 5 and
// the core built for it: errors and their words, the messages of the API, the
// engine, the saved group, the events of the devices, the files that wait to be
// sent and the key in a file. run.sh builds and runs it (docs/testing.md,
// "Coverage").

#include "core.h"
#include "engine.h"
#include "errors.h"
#include "events.h"
#include "filenames.h"
#include "imagefit.h"
#include "membership.h"
#include "messages.h"
#include "outbox.h"
#include "ownerseal.h"
#include "platform/keystore.h"
#include "screennames.h"
#include "screens.h"
#include "text.h"
#include "words.h"

#include <QCryptographicHash>
#include <QDir>
#include <QEventLoop>
#include <QFile>
#include <QGuiApplication>
#include <QImage>
#include <QMessageAuthenticationCode>
#include <QSettings>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QTimer>
#include <QTranslator>
#include <QUrl>
#include <QtTest>

namespace {

QString name(const char *text)
{
    return QString::fromUtf8(text);
}

bool put(const QString &path, const QByteArray &bytes)
{
    QFile f(path);
    return f.open(QIODevice::WriteOnly | QIODevice::Truncate) && f.write(bytes) == bytes.size();
}

QVariantMap device(const QString &id, const QString &name, bool admin = false, bool root = false, bool self = false)
{
    return QVariantMap{{QStringLiteral("id"), id},       {QStringLiteral("name"), name},     {QStringLiteral("admin"), admin},
                       {QStringLiteral("root"), root}, {QStringLiteral("self"), self}};
}

QString dataFile(const QString &name)
{
    return Membership::directory() + QLatin1Char('/') + name;
}

void writeFile(const QString &name, const QByteArray &bytes)
{
    QFile f(dataFile(name));
    QVERIFY(f.open(QIODevice::WriteOnly | QIODevice::Truncate));
    f.write(bytes);
}

// The fake engine on a scenario, in a folder of its own.
Engine *fake(const char *scenario, Failure *failure = nullptr)
{
    Engine::Config c;
    c.dir = Membership::directory() + QStringLiteral("/fake");
    c.name = QStringLiteral("Phone");
    c.os = QStringLiteral("aurora");
    c.fakeScenario = QString::fromLatin1(scenario);
    Failure ignored;
    return Engine::open(c, failure ? failure : &ignored);
}

QVariantMap asks(const char *what, const QVariantMap &with = QVariantMap())
{
    return QVariantMap{{QString::fromLatin1(what), with}};
}

QVariantMap error(const char *code, const char *kind, const char *message = "", const char *details = "")
{
    return QVariantMap{{name("code"), name(code)}, {name("kind"), name(kind)}, {name("message"), name(message)}, {name("details"), name(details)}};
}

} // namespace

class SilicaTest : public QObject
{
    Q_OBJECT

private:
    QTranslator m_english;
    int m_at = 0;

private slots:
    void initTestCase()
    {
        QVERIFY(m_english.load(QStringLiteral("cbb-en"), QCoreApplication::applicationDirPath() + QStringLiteral("/../translations")));
        QVERIFY(QCoreApplication::installTranslator(&m_english));
    }

    // Each test is an app of its own, with its own data and settings.
    void init()
    {
        QCoreApplication::setApplicationName(QStringLiteral("units-%1").arg(++m_at));
        QVERIFY(QDir().mkpath(Membership::directory()));
        qunsetenv("CBB_ERROR_DETAILS");
    }

    // A failure shows its details only when they are on: the setting first,
    // then CBB_ERROR_DETAILS; the log has them either way.
    void errorsShowDetailsWhenOn()
    {
        const Failure f{QStringLiteral("It broke."), QStringLiteral("core: x\nmore")};
        QSettings().setValue(QStringLiteral("errors/details"), false);
        QCOMPARE(Errors::shown(f), QStringLiteral("It broke."));
        QSettings().setValue(QStringLiteral("errors/details"), true);
        QCOMPARE(Errors::shown(f), QStringLiteral("It broke.\n\ncore: x\nmore"));
        QCOMPARE(Errors::shown(Failure{QStringLiteral("Plain."), QString()}), QStringLiteral("Plain."));
        QSettings().remove(QStringLiteral("errors/details"));
        qputenv("CBB_ERROR_DETAILS", "0");
        QVERIFY(!Errors::showDetails());
        qputenv("CBB_ERROR_DETAILS", "1");
        QVERIFY(Errors::showDetails());
        QFile log(dataFile(QStringLiteral("cbb.log")));
        QVERIFY(log.open(QIODevice::ReadOnly));
        QVERIFY(log.readAll().contains("error: It broke.: core: x; more"));
    }

    // Why files did not go stands beside them, and each time in the log.
    void whyFilesDidNotGoIsInTheLog()
    {
        const auto lines = []() {
            QFile log(dataFile(QStringLiteral("cbb.log")));
            return log.open(QIODevice::ReadOnly) ? log.readAll().count("clip/disk (FAILED)") : 0;
        };
        Screens s([](const QVariantMap &, const std::function<void(const QVariantMap &)> &done) {
            done(QVariantMap{{name("error"), error("clip/disk", "FAILED", "full", "no room")}});
        });
        s.heard(QVariantMap{{name("stateChanged"), QVariantMap{{name("group"), QVariantMap{{name("role"), name("MEMBER")}}}}}});
        s.open(QVariantMap{{name("screen"), name(Screen::FL::name)}});
        const int before = lines();
        const QVariantMap part{{name("path"), name("a.txt")}, {name("file"), name("/a.txt")}, {name("size"), 1}};
        const QVariantMap files{{name("device"), name("07")}, {name("parts"), QVariantList{part}}};
        s.press(name(Screen::FL::send), name(Screen::FL::name), QVariantMap{{name("files"), files}});
        const QVariantMap going = s.content(name(Screen::FL::name), "files").value(name("going")).toList().value(0).toMap();
        QCOMPARE(going.value(name("problem")).toMap().value(name("code")).toString(), name("clip/disk"));
        QCOMPARE(lines(), before + 1);
        s.press(name(Screen::FL::sendAgain), name(Screen::FL::name), QVariantMap{{name("going"), going.value(name("number"))}});
        QCOMPARE(lines(), before + 2);
    }

    // The log starts again past a mebibyte.
    void errorsLogStartsAgain()
    {
        Errors::log(QStringLiteral("first"));
        QFile log(dataFile(QStringLiteral("cbb.log")));
        QVERIFY(log.open(QIODevice::Append));
        log.write(QByteArray(1024 * 1024 + 1, 'x'));
        log.close();
        Errors::log(QStringLiteral("second"));
        QVERIFY(log.open(QIODevice::ReadOnly));
        const QByteArray text = log.readAll();
        QVERIFY(text.size() < 100);
        QVERIFY(text.contains("second"));
    }

    // The app's own words by the code (docs/api.md, "Errors and logs"): a code
    // that it has no words for gets the general text, and the engine's English
    // goes to the details.
    void errorsInTheWordsOfTheApp()
    {
        const Failure f = Words::failure(error("group/unheard", "REFUSED", "Not in a group.", "why"), name("leave"));
        QCOMPARE(f.message, name("Something went wrong. Try again."));
        QCOMPARE(f.details, name("leave: group/unheard (REFUSED)\nNot in a group.\nwhy"));
        QCOMPARE(f.code, name("group/unheard"));
        QCOMPARE(f.engineDetails, name("why"));
        const QList<QPair<const char *, const char *>> own = {
            {"rights/not_root", "Only the group's main device can do this."},
            {"rights/not_admin", "Only the main device or an admin can do this."},
            {"rights/unheard", "Only the main device or an admin can do this."},
            {"clip/too_long", "This text is too long."},
            {"records/newer", "A newer version of CBB saved this group. Update CBB on this device."},
            {"commands/not_done", "The device is not connected. Try again when it shows as connected."},
            {"records/key_lost", "This device's security chip does not have the key to its group."},
            {"records/damaged", "The saved group of this device is damaged. Leave the group here, then join again."},
            {"records/full", "This device's storage is full. Free up some space, then try again. If that does not help, restart this device."},
            {"rights/admins", "The group has 16 admins, and it can have no more."},
            {"records/key", "This device's security chip did not answer. Try again."},
            {"owner/declined", "You did not confirm it, so nothing changed."},
            {"group/keys", "This device keeps its keys in a file, so it cannot make a group."},
            {"process/unknown", "This was not finished. Start it again."},
            {"group/already", "This device is already in a group."},
            {"group/closed", "The group is closed."},
            {"group/unfinished", "The change is not saved yet. CBB will finish it by itself."},
            {"group/none", "This device is in no group."},
            {"away/consent", "Allow sync over the internet first."},
        };
        for (const auto &o : own)
            QCOMPARE(Words::of(error(o.first, "REFUSED")), name(o.second));
        QCOMPARE(Words::of(error("server/unheard", "FAILED")), Text::of("error_invite_no_server"));
        QCOMPARE(Words::of(error("server_link/unheard", "REFUSED")), Text::of("link_damaged_copy"));
        QCOMPARE(Words::of(error("engine/x", "UNAVAILABLE")), Text::of("error_unavailable_here"));
        QCOMPARE(Words::of(error("host/broken", "BUG")), name("This build of CBB is broken."));
        // A command that a device refused, by its name when there is one.
        QVERIFY(Words::of(error("command/unheard", "REFUSED"), name("Mac")).contains(name("Mac")));
        QCOMPARE(Words::refused(name("unheard"), QString()), Text::of("refused_other", {Text::of("refused_device")}));
        // A YubiKey's own words.
        QCOMPARE(Words::of(error("recovery/card", "FAILED", "The YubiKey refused.", "wrong PIN; 2 tries left")), Text::of("wrong_pin_tries", {name("2")}));
        QCOMPARE(Words::of(error("recovery/card", "FAILED", "The YubiKey refused.", "wrong PIN")), Text::of("wrong_pin_tries", {name("0")}));
        QCOMPARE(Words::of(error("recovery/card", "FAILED", "odd")), Text::of("yubikey_plug_again"));
    }

    // The messages of the schema as maps, both ways: text, bytes as hex,
    // numbers, names of an enum, a list, a message in a message, and the map of
    // a oneof, which stands under the name that is set.
    void apiMessages()
    {
        QString problem;
        const QVariantMap move{{name("processOpen"), QVariantMap{{name("join"), QVariantMap{{name("digits"), name("1234 caf\u00e9")}, {name("name"), name("Phone")}}}}}};
        QByteArray bytes = Api::writeBytes<cbb_api_v1_Request>(cbb_api_v1_Request_fields, move, &problem);
        QVERIFY2(!bytes.isEmpty(), qPrintable(problem));
        const QVariantMap join = Api::readBytes<cbb_api_v1_Request>(cbb_api_v1_Request_fields, bytes, &problem)
                                     .value(name("processOpen")).toMap().value(name("join")).toMap();
        QCOMPARE(join.value(name("digits")).toString(), name("1234 caf\u00e9"));
        QCOMPARE(join.value(name("name")).toString(), name("Phone"));
        QVERIFY(!join.contains(name("qr")));

        const QVariantMap device{{name("id"), name("0a0b")}, {name("name"), name("Mac")}, {name("kind"), name("PHONE")}, {name("key"), name("KEY_HARDWARE")},
                                 {name("admin"), true}, {name("actions"), QStringList{name("mute"), name("paste")}},
                                 {name("standing"), QVariantMap{{name("muted"), true}, {name("mutedUntilMs"), 1.8e12}}}};
        bytes = Api::writeBytes<cbb_api_v1_Device>(cbb_api_v1_Device_fields, device, &problem);
        QVERIFY2(!bytes.isEmpty(), qPrintable(problem));
        const QVariantMap back = Api::readBytes<cbb_api_v1_Device>(cbb_api_v1_Device_fields, bytes, &problem);
        for (const char *key : {"id", "name", "kind", "key", "admin"})
            QCOMPARE(back.value(name(key)).toString(), device.value(name(key)).toString());
        QCOMPARE(back.value(name("actions")).toStringList(), device.value(name("actions")).toStringList());
        QCOMPARE(back.value(name("standing")).toMap().value(name("mutedUntilMs")).toDouble(), 1.8e12);

        // What the schema does not know is said by name, and never dropped.
        for (const QVariantMap &bad : {asks("noSuchRequest", {{name("x"), 1}}), asks("groupLeave", {{name("closes"), true}}), asks("processOpen", {{name("join"), 3}})}) {
            problem.clear();
            Api::writeBytes<cbb_api_v1_Request>(cbb_api_v1_Request_fields, bad, &problem);
            QVERIFY2(!problem.isEmpty(), qPrintable(bad.firstKey() + bad.first().toMap().firstKey()));
        }
        problem.clear();
        QVERIFY(Api::readBytes<cbb_api_v1_Response>(cbb_api_v1_Response_fields, QByteArray("\xff\xff\xff", 3), &problem).isEmpty());
        QVERIFY(!problem.isEmpty());
        QByteArray secret("secret");
        Api::wipe(secret);
        QVERIFY(!secret.contains("secret"));
    }

    // The engine inside the app: the group's engine without a group, the fake
    // one, one that refuses to start, and a call that it refuses.
    void engineAnswers()
    {
        Failure failure;
        Engine::Config c;
        c.dir = Membership::engineDirectory();
        c.name = QStringLiteral("Phone");
        c.os = QStringLiteral("aurora");
        c.host = QStringList{QStringLiteral("recovery.card")};
        c.keysInFile = true;
        QScopedPointer<Engine> group(Engine::open(c, &failure));
        QVERIFY2(group, qPrintable(failure.details));
        const QVariantMap none = group->call(asks("engineHello"), name("hello"), &failure).value(name("engineHello")).toMap();
        QVERIFY2(failure.isNull(), qPrintable(failure.details));
        QVERIFY(!none.value(name("inGroup")).toBool());
        QCOMPARE(none.value(name("core")).toString(), name("cpb"));

        QScopedPointer<Engine> member(fake("member"));
        QVERIFY(member);
        const QVariantMap hello = member->call(asks("engineHello"), name("hello"), &failure).value(name("engineHello")).toMap();
        QVERIFY(hello.value(name("inGroup")).toBool());
        QCOMPARE(hello.value(name("place")).toString(), name("fake"));

        member->call(asks("processAnswer"), name("yes"), &failure);
        QVERIFY2(failure.details.startsWith(name("yes: ")), qPrintable(failure.details));
        QVERIFY(!failure.code.isEmpty());
        // A request that is none is a fault of the app, said as one.
        const QVariantMap no = member->send(asks("noSuchRequest")).value(name("error")).toMap();
        QCOMPARE(no.value(name("kind")).toString(), name("BUG"));
        QVERIFY(no.value(name("details")).toString().contains(name("noSuchRequest")));

        failure = Failure();
        QVERIFY(!fake("nope", &failure));
        QVERIFY2(failure.details.startsWith(name("engine: open: engine/scenario (REFUSED)")), qPrintable(failure.details));
    }

    // The engine without a group, which needs none of a group's: one for the
    // whole process, and one more try after it did not start.
    void engineOfTheTools()
    {
        Failure failure;
        Engine::setTools(name("aurora"), name("5.1"));
        Engine *const one = Engine::tools(&failure);
        QVERIFY2(one, qPrintable(failure.details));
        QCOMPARE(Engine::tools(&failure), one);
    }

    // The main device's leave: refused while the group has other devices; with
    // close it closes the group, stays in it, and leaves then as any device.
    void rootCloses()
    {
        QScopedPointer<Engine> root(fake("root"));
        QVERIFY(root);
        Failure failure;
        root->call(asks("groupLeave"), name("leave"), &failure);
        QCOMPARE(failure.code, name("group/root_leaves"));
        QVERIFY2(!failure.engineDetails.isEmpty(), qPrintable(failure.details));
        failure = Failure();
        const QVariantMap left = root->call(asks("groupLeave", {{name("close"), true}}), name("leave"), &failure);
        QVERIFY2(failure.isNull(), qPrintable(failure.details));
        QVERIFY(left.value(name("groupLeave")).toMap().value(name("closed")).toBool());
        const QVariantMap gone = root->call(asks("groupLeave"), name("leave"), &failure);
        QVERIFY2(failure.isNull(), qPrintable(failure.details));
        QVERIFY(gone.contains(name("groupLeave")) && !gone.value(name("groupLeave")).toMap().value(name("closed")).toBool());
    }

    // The main device whose key for closing is gone: closing says so, and only
    // then the leave without closing works; where the key opens, it is refused.
    void rootWithoutItsKey()
    {
        const auto code = [](Engine *e, const char *how) {
            return e->send(asks("groupLeave", *how ? QVariantMap{{name(how), true}} : QVariantMap())).value(name("error")).toMap().value(name("code")).toString();
        };
        QScopedPointer<Engine> root(fake("root_key_lost"));
        QVERIFY(root);
        QCOMPARE(code(root.data(), "close"), name("records/key_lost"));
        QCOMPARE(code(root.data(), ""), name("group/root_leaves"));
        QCOMPARE(code(root.data(), "withoutClosing"), QString());
        QScopedPointer<Engine> keyed(fake("root"));
        QVERIFY(keyed);
        QCOMPARE(code(keyed.data(), "withoutClosing"), name("group/root_leaves"));
    }

    // A call off the GUI thread: its answer comes on the thread of the one who
    // asked, and not once that one is gone.
    void engineThreadCalls()
    {
        const EngineRef e = Engine::share(fake("member"));
        QVERIFY(e);
        QObject context;
        QVariantMap answer;
        Engine::launch(e, asks("engineHello"), &context, [&](const QVariantMap &a) {
            QCOMPARE(QThread::currentThread(), context.thread());
            answer = a;
        });
        QTRY_VERIFY_WITH_TIMEOUT(answer.contains(name("engineHello")), 2000);
        bool late = false;
        QScopedPointer<QObject> gone(new QObject);
        Engine::launch(e, asks("engineHello"), gone.data(), [&](const QVariantMap &) { late = true; });
        gone.reset();
        QTest::qWait(100);
        QVERIFY(!late);
    }

    // The host's callbacks as the engine calls them: the owner's keys, which a
    // key in a file does not keep, a log line, an event, and a YubiKey's APDU,
    // which the app never carries.
    void engineHost()
    {
        QScopedPointer<Engine> e(fake("member"));
        QVERIFY(e);
        uint8_t room[512];
        size_t len = 0;
        for (const int32_t open : {0, 1})
            QCOMPARE(Engine::owner(e->m_host, open, reinterpret_cast<const uint8_t *>("key"), 3, room, &len), 2);
        QCOMPARE(len, size_t(0));

        Engine::onLog(e->m_host, reinterpret_cast<const uint8_t *>("hello"), 5);
        Engine::onLog(e->m_host, nullptr, 0);

        // The engine sends events of its own too: the one given arrives once,
        // and what does not read never.
        QSignalSpy arrived(e.data(), &Engine::arrived);
        QString problem;
        const QByteArray event = Api::writeBytes<cbb_api_v1_Event>(cbb_api_v1_Event_fields, asks("clipFilesArrived", {{name("id"), name("0102")}}), &problem);
        QVERIFY2(!event.isEmpty(), qPrintable(problem));
        Engine::onEvent(e->m_host, reinterpret_cast<const uint8_t *>(event.constData()), size_t(event.size()));
        Engine::onEvent(e->m_host, reinterpret_cast<const uint8_t *>("\xff\xff"), 2);
        Engine::onEvent(e->m_host, nullptr, 0);
        const auto count = [&](const char *kind) {
            int n = 0;
            for (const QList<QVariant> &a : arrived)
                n += a.at(0).toMap().contains(name(kind)) ? 1 : 0;
            return n;
        };
        QTRY_COMPARE_WITH_TIMEOUT(count("clipFilesArrived"), 1, 2000);

        uint8_t out[4];
        size_t outLen = 0;
        QCOMPARE(Engine::transmit(e->m_host, out, 1, out, sizeof out, &outLen), 1);
    }

    // Names that every system takes (docs/protocol.md, section 1).
    void namesOfFiles()
    {
        const QList<QPair<const char *, const char *>> made = {
            {"trip notes.txt", "trip notes.txt"}, {"../../files/group.cbor", ".._.._files_group.cbor"}, {"..", "_"}, {"", "_"},
            {"x\\..\\y", "x_.._y"}, {"bad\nname", "bad_name"}, {"a:b*c?.txt", "a_b_c_.txt"}, {"con.txt", "con_.txt"}, {"LPT1", "LPT1_"},
            {"console.txt", "console.txt"}, {"end.", "end._"}, {"end ", "end _"}};
        for (const auto &m : made)
            QCOMPARE(FileNames::clean(name(m.first)), name(m.second));
        // At most 765 bytes, and no half of a character.
        QCOMPARE(FileNames::clean(QString(400, QChar(0x44f))).size(), 382);
        QVERIFY(FileNames::fitsPath(name("a/").repeated(8000) + QLatin1Char('b')));
        QVERIFY(!FileNames::fitsPath(name("a/").repeated(9000) + QLatin1Char('b')));

        QSet<QString> taken;
        for (const auto &m : QList<QPair<const char *, const char *>>{{"x.txt", "x.txt"}, {"X.TXT", "X (2).TXT"}, {"x.txt", "x (3).txt"}, {".env", ".env"}, {".env", ".env (2)"}})
            QCOMPARE(FileNames::freeName(name(m.first), &taken), name(m.second));
        QTemporaryDir dir;
        QCOMPARE(FileNames::freeIn(dir.path(), name("a.txt")), name("a.txt"));
        QVERIFY(put(dir.filePath(name("a.txt")), "1"));
        QCOMPARE(FileNames::freeIn(dir.path(), name("a.txt")), name("a (2).txt"));
        QCOMPARE(FileNames::media(name("a.JPG")), name("image"));
        QCOMPARE(FileNames::media(name("a.mp4")), name("video"));
        QCOMPARE(FileNames::media(name("a.pdf")), QString());
    }

    // The files that wait to be sent: whole or not at all, in their order, none
    // of the app's own, and not for ever.
    void filesWaitToBeSent()
    {
        QTemporaryDir from, own;
        const QString at = Membership::directory() + name("/outbox");
        const Outbox box(at, {own.path()}, 100);
        QVERIFY(box.lots().isEmpty());
        QVERIFY(put(from.filePath(name("a.txt")), "first") && put(from.filePath(name("big")), QByteArray(101, 'x')) && put(own.filePath(name("group.cbor")), "g"));
        QVERIFY(QDir(from.path()).mkdir(name("sub")) && put(from.filePath(name("sub/a.txt")), "second"));

        Failure failure;
        const Lot lot = box.copy(name("2"), {from.filePath(name("a.txt")), QUrl::fromLocalFile(from.filePath(name("sub/a.txt"))).toString()}, &failure);
        QVERIFY2(failure.isNull(), qPrintable(failure.details));
        QCOMPARE(lot.parts.size(), 2);
        QCOMPARE(lot.parts.at(1).toMap().value(name("path")).toString(), name("a (2).txt"));
        QCOMPARE(lot.parts.at(1).toMap().value(name("size")).toInt(), 6);
        QFile second(lot.parts.at(1).toMap().value(name("file")).toString());
        QVERIFY(second.open(QIODevice::ReadOnly) && second.readAll() == "second");

        const QList<QPair<QStringList, const char *>> refused = {
            {{}, "there_files_send"}, {{from.filePath(name("none"))}, "files_not_read"}, {{from.path()}, "files_not_read"},
            {{from.filePath(name("a.txt")), from.filePath(name("big"))}, "files_larger_than"}, {{own.filePath(name("group.cbor"))}, "files_not_read"}};
        for (const auto &r : refused) {
            failure = Failure();
            QVERIFY(box.copy(name("3"), r.first, &failure).id.isEmpty());
            QCOMPARE(failure.message, Text::of(r.second));
        }
        QStringList many;
        for (int i = 0; i <= Outbox::maxParts; ++i)
            many << name("a");
        failure = Failure();
        QVERIFY(box.copy(name("3"), many, &failure).id.isEmpty());
        QCOMPARE(failure.message, Text::of("these_more_than"));

        const QString now = Outbox::newId();
        QVERIFY(!box.copy(now, {from.filePath(name("a.txt"))}, &failure).id.isEmpty());
        QCOMPARE(box.lots().size(), 2);
        QCOMPARE(box.lots().first().id, now);
        // One named for no time is none of this box, and a broken one shows not.
        QVERIFY(QDir(at).mkdir(Outbox::newId()));
        box.clean();
        QCOMPARE(box.lots().size(), 1);
        box.remove(box.lots().first());
        QVERIFY(box.lots().isEmpty());
    }

    // A group of CBB 0.6 goes at the start, from the data folder and marked
    // in the engine's own; what is not the group's stays.
    void membershipErasesAnOldGroup()
    {
        QVERIFY(!Membership::oldGroup());
        QVERIFY(Membership::eraseOldGroup().isEmpty()); // nothing to erase

        writeFile(QStringLiteral("member.json"), R"({"v":1,"device":"d"})");
        writeFile(QStringLiteral("group.cbor"), "g");
        writeFile(QStringLiteral("seal.key"), "k");
        QDir(Membership::directory()).mkpath(QStringLiteral("content/sub"));
        writeFile(QStringLiteral("content/sub/a"), "a");
        writeFile(QStringLiteral("cbb.log"), "");
        QVERIFY(Membership::oldGroup());
        QCOMPARE(Membership::eraseOldGroup(), QStringList());
        for (const char *gone : {"group.cbor", "seal.key", "content", "member.json"})
            QVERIFY2(!QFileInfo::exists(dataFile(QString::fromLatin1(gone))), gone);
        QVERIFY(QFileInfo::exists(dataFile(QStringLiteral("cbb.log"))));
        QVERIFY(!Membership::oldGroup());

        // The engine erases its own folder; the app looks there for the keys.
        const QString mark = Membership::engineDirectory() + QStringLiteral("/group.cbor");
        writeFile(QStringLiteral("group/group.cbor"), "g");
        QVERIFY(Membership::oldGroup());
        QVERIFY(Membership::eraseOldGroup().isEmpty());
        QVERIFY(QFileInfo::exists(mark));
        QVERIFY(QFile::remove(mark));
        QVERIFY(!Membership::oldGroup());
    }

    // What changed between two looks, by name, removals last.
    void eventsBetween()
    {
        const QVariantList first{device(QStringLiteral("me"), QStringLiteral("Phone"), false, false, true),
                                 device(QStringLiteral("a"), QStringLiteral("Anna")), device(QStringLiteral("b"), QStringLiteral("Bob"), true),
                                 device(QStringLiteral("c"), QStringLiteral("Cat")), device(QStringLiteral("a"), QStringLiteral("Twice")),
                                 device(QString(), QStringLiteral("No ID"))};
        const auto old = Events::seen(first);
        QCOMPARE(old.size(), 3);
        QCOMPARE(old.value(QStringLiteral("a")).name, QStringLiteral("Anna"));

        const QVariantList second{device(QStringLiteral("a"), QStringLiteral("Anna"), true), device(QStringLiteral("b"), QStringLiteral("Bob"), true, true),
                                  device(QStringLiteral("d"), QStringLiteral("Dan"))};
        const auto events = Events::between(old, Events::seen(second));
        QStringList got;
        for (const auto &e : events)
            got << e.kind + QLatin1Char(':') + e.text;
        QCOMPARE(got, QStringList({QStringLiteral("admins:Anna is an admin now."),
                                   QStringLiteral("takeover:Bob moved the group to itself: it is the group's main device now."),
                                   QStringLiteral("devices:Dan joined the group."), QStringLiteral("devices:Cat was removed from the group.")}));
    }

    // The first look only remembers; later ones post each event whose kind
    // is on, and the cover keeps the five newest.
    void eventsObserve()
    {
        Events e;
        QSignalSpy posted(&e, &Events::posted);
        QSignalSpy recent(&e, &Events::recentChanged);
        e.observe(QVariantList());
        e.observe({device(QStringLiteral("a"), QStringLiteral("Anna"))});
        QCOMPARE(posted.count(), 0);
        e.observe({device(QStringLiteral("a"), QStringLiteral("Anna"))});
        QCOMPARE(recent.count(), 0);

        QVERIFY(e.isOn(QStringLiteral("devices")));
        e.setOn(QStringLiteral("admins"), false);
        QVERIFY(!e.isOn(QStringLiteral("admins")));
        e.observe({device(QStringLiteral("a"), QStringLiteral("Anna"), true), device(QStringLiteral("b"), QStringLiteral("Bob"))});
        QCOMPARE(posted.count(), 1);
        QCOMPARE(posted.first().at(1).toString(), QStringLiteral("devices"));
        QCOMPARE(e.recent().size(), 2);

        QVariantList many;
        for (int i = 0; i < 7; ++i)
            many << device(QStringLiteral("n%1").arg(i), QStringLiteral("New %1").arg(i));
        e.observe(many);
        QCOMPARE(e.recent().size(), 5);

        e.forget();
        QVERIFY(e.recent().isEmpty());
        posted.clear();
        e.observe({device(QStringLiteral("z"), QStringLiteral("Zed"))});
        QCOMPARE(posted.count(), 0);
    }

    // The core answers its version; an unknown call and a panic come back
    // as failures with the core's details.
    void coreCalls()
    {
        Failure failure;
        const QString line = Core::versionLine(&failure);
        QVERIFY2(failure.isNull(), qPrintable(failure.details));
        QVERIFY(line.startsWith(QStringLiteral("core ")));
        QVERIFY(line.contains(QStringLiteral("abi 1")));

        QVERIFY(Core::call(QStringLiteral("no_such_call"), QJsonValue(), &failure).isNull());
        QVERIFY(!failure.isNull());
        QVERIFY(failure.details.startsWith(QStringLiteral("core: no_such_call (")));
        QVERIFY(Core::versionLine(&failure).isEmpty()); // an earlier failure stays

        failure = Failure();
        const QJsonValue code = Core::testPanic(&failure);
        QVERIFY(code.isDouble());
        QVERIFY(failure.details.startsWith(QStringLiteral("core: test_panic (")));

    }

    // The key in a file: made once, read back, and forgotten.
    void fileKeyStays()
    {
        QCOMPARE(KeyStore::store(), QStringLiteral("file"));
        Failure failure;
        const KeyStore::Key made = KeyStore::ensure();
        QVERIFY2(made.state == KeyStore::State::Ready, qPrintable(made.failure.details));
        QVERIFY(made.created);
        QCOMPARE(made.publicKey.size(), 65);
        const KeyStore::Key again = KeyStore::ensure();
        QVERIFY(!again.created && again.publicKey == made.publicKey);
        // The key of an admin that an earlier version made goes.
        QFile old(dataFile(QStringLiteral("admin.key")));
        QVERIFY(old.open(QIODevice::WriteOnly));
        old.close();
        QVERIFY(KeyStore::ensure().publicKey == made.publicKey && !old.exists());

        KeyStore::PinStatus after;
        QVERIFY(KeyStore::adminPin().state == KeyStore::PinState::None);
        QVERIFY(KeyStore::enterAdminPin("1", &after, &failure) == KeyStore::PinResult::Right);
        QVERIFY(KeyStore::changeAdminPin("1", "2", &after, &failure) == KeyStore::PinResult::Right);
        QVERIFY(KeyStore::adminPinHeld());
        KeyStore::dropAdminPin();

        QFile damaged(dataFile(QStringLiteral("device.key")));
        QVERIFY(damaged.open(QIODevice::WriteOnly | QIODevice::Truncate));
        damaged.write("{}");
        damaged.close();
        QCOMPARE(KeyStore::ensure().failure.message, QStringLiteral("The phone's key file is damaged."));

        failure = Failure();
        QVERIFY(KeyStore::forget(&failure));
        QVERIFY(!QFileInfo::exists(dataFile(QStringLiteral("device.key"))));
        QVERIFY(KeyStore::ensure().created);
        QVERIFY(KeyStore::forget(&failure));
    }

    // The owner's key: what one key sealed, only it opens, whole and
    // unchanged; twice the same is not the same bytes. A file has none.
    void ownerKeySeals()
    {
        const auto mac = [](const QByteArray &secret) {
            return [secret](const QByteArray &data) {
                return QMessageAuthenticationCode::hash(data, secret, QCryptographicHash::Sha256);
            };
        };
        const auto chip = mac(QByteArray(32, 5)), other = mac(QByteArray(32, 6));
        const auto dead = [](const QByteArray &) { return QByteArray(); };
        const QByteArray key = QByteArray::fromHex("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1eff");
        const QByteArray sealed = OwnerSeal::seal(chip, QByteArray(32, 1), key);
        QCOMPARE(sealed.size(), 96);
        // The bytes as Python's hmac makes them of the same formula.
        QCOMPARE(sealed.toHex(), QByteArray("0101010101010101010101010101010101010101010101010101010101010101"
                                            "fc351067b15cfaff3e4194d5125c9052fae6ba512e7b8cf388a7d069dfc8eea3"
                                            "0b4b2ecf573684f28e340ae59194fa60d6009463006cbaf386dd7bc6ab5cbcac"));
        QVERIFY(!sealed.contains(key.left(8)));
        QVERIFY(sealed.mid(32) != OwnerSeal::seal(chip, QByteArray(32, 2), key).mid(32));
        QByteArray out;
        QVERIFY(OwnerSeal::open(chip, sealed, &out) == OwnerSeal::Opened::Yes);
        QCOMPARE(out, key);

        QVERIFY(OwnerSeal::open(other, sealed, &out) == OwnerSeal::Opened::No);
        QVERIFY(out.isEmpty());
        for (int i = 0; i < sealed.size(); ++i) {
            QByteArray changed = sealed;
            changed[i] = char(changed.at(i) ^ 1);
            QVERIFY(OwnerSeal::open(chip, changed, &out) == OwnerSeal::Opened::No);
        }
        QVERIFY(OwnerSeal::open(chip, sealed.left(95), &out) == OwnerSeal::Opened::No);
        QVERIFY(OwnerSeal::open(chip, QByteArray(), &out) == OwnerSeal::Opened::No);
        QVERIFY(OwnerSeal::open(dead, sealed, &out) == OwnerSeal::Opened::Failed);
        // The chip stops between the two calls.
        int calls = 0;
        const auto dying = [&](const QByteArray &data) { return calls++ == 0 ? chip(data) : QByteArray(); };
        QVERIFY(OwnerSeal::open(dying, sealed, &out) == OwnerSeal::Opened::Failed);
        QVERIFY(out.isEmpty());
        calls = 0;
        QVERIFY(OwnerSeal::seal(dying, QByteArray(32, 1), key).isEmpty());
        QVERIFY(OwnerSeal::seal(dead, QByteArray(32, 1), key).isEmpty());
        QVERIFY(OwnerSeal::seal(chip, QByteArray(), key).isEmpty()); // no random bytes
        QVERIFY(OwnerSeal::seal(chip, QByteArray(32, 1), key.left(31)).isEmpty());

        Failure failure;
        bool pinNeeded = false;
        QVERIFY(KeyStore::owner(false, key, &out, &failure, &pinNeeded) == KeyStore::Owner::Lost);
        QCOMPARE(failure.message, QStringLiteral("This device keeps its keys in a file, so it cannot make a group."));
        QVERIFY(out.isEmpty() && !pinNeeded);
    }

    // A received image goes into the clipboard only when its header shows
    // no more pixels than the app decodes.
    void imageFitsByHeader()
    {
        const auto be = [](quint32 v) {
            QByteArray b(4, 0);
            for (int i = 0; i < 4; ++i)
                b[i] = char(v >> (24 - 8 * i));
            return b;
        };
        const auto crc = [](const QByteArray &bytes) {
            quint32 c = 0xffffffffu;
            for (const char ch : bytes) {
                c ^= quint8(ch);
                for (int k = 0; k < 8; ++k)
                    c = (c & 1) ? (c >> 1) ^ 0xedb88320u : c >> 1;
            }
            return ~c;
        };
        const auto chunk = [&](const QByteArray &type, const QByteArray &data) {
            const QByteArray body = type + data;
            return be(quint32(data.size())) + body + be(crc(body));
        };
        QTemporaryDir dir;
        QVERIFY(dir.isValid());
        const auto put = [&](const QString &name, const QByteArray &bytes) {
            QFile f(dir.filePath(name));
            return f.open(QIODevice::WriteOnly) && f.write(bytes) == bytes.size();
        };
        // A PNG of 16384 by 16384 pixels, refused by its header alone.
        const QByteArray ihdr = be(16384) + be(16384) + QByteArray("\x08\x06\x00\x00\x00", 5);
        const QByteArray huge = QByteArray("\x89PNG\r\n\x1a\n", 8) + chunk("IHDR", ihdr)
            + chunk("IDAT", QByteArray("\x78\x9c\x03\x00\x00\x00\x00\x01", 8)) + chunk("IEND", QByteArray());
        QVERIFY(put(QStringLiteral("huge.png"), huge));
        QVERIFY(!ImageFit::fits(dir.filePath(QStringLiteral("huge.png"))));
        QImage small(4, 4, QImage::Format_ARGB32);
        small.fill(Qt::red);
        QVERIFY(small.save(dir.filePath(QStringLiteral("small.png")), "PNG"));
        QVERIFY(ImageFit::fits(dir.filePath(QStringLiteral("small.png"))));
        QVERIFY(put(QStringLiteral("none.png"), QByteArray("not an image")));
        QVERIFY(!ImageFit::fits(dir.filePath(QStringLiteral("none.png"))));
    }
};

int main(int argc, char **argv)
{
    // Everything the app writes goes into a folder of its own.
    QTemporaryDir home;
    qputenv("HOME", home.path().toLocal8Bit());
    for (const char *other : {"XDG_DATA_HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME"})
        qunsetenv(other);
    qputenv("QT_QPA_PLATFORM", "offscreen");
    QGuiApplication app(argc, argv);
    QCoreApplication::setOrganizationName(QStringLiteral("cbb-test"));
    SilicaTest t;
    return QTest::qExec(&t, argc, argv);
}

#include "tst_silica.moc"
