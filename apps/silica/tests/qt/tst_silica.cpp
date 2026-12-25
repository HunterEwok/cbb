// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The Aurora app's code that needs no screen, on the computer with desktop
// Qt 5 and the core built for it: errors, the saved membership, the device
// events, the calls into the core and the key in a file. run.sh builds and
// runs it, with coverage when asked (docs/testing.md, "Coverage").

#include "../../src/core.h"
#include "../../src/engine.h"
#include "../../src/errors.h"
#include "../../src/events.h"
#include "../../src/imagefit.h"
#include "../../src/joining.h"
#include "../../src/membership.h"
#include "../../src/ownerseal.h"
#include "../../src/platform/keystore.h"

#include <cbb_core.h>

#include <QCoreApplication>
#include <QCryptographicHash>
#include <QDir>
#include <QEventLoop>
#include <QFile>
#include <QImage>
#include <QMessageAuthenticationCode>
#include <QSettings>
#include <QSignalSpy>
#include <QStandardPaths>
#include <QTemporaryDir>
#include <QTimer>
#include <QtTest>

namespace {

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
Engine *fake(const QString &scenario, quint32 stepMs = 0, Failure *failure = nullptr)
{
    Engine::Config c;
    c.dir = Membership::directory() + QStringLiteral("/fake");
    c.name = QStringLiteral("Phone");
    c.os = QStringLiteral("aurora");
    c.fakeScenario = scenario;
    c.fakeStepMs = stepMs;
    Failure ignored;
    return Engine::open(c, failure ? failure : &ignored);
}

// Waits for spy's next signal, or two seconds.
bool next(QSignalSpy &spy)
{
    return !spy.isEmpty() || spy.wait(2000);
}

} // namespace

class SilicaTest : public QObject
{
    Q_OBJECT

private slots:
    void init()
    {
        QSettings().clear();
        QDir(Membership::directory()).removeRecursively();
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

    // The schema's messages as the app builds and reads them: strings and
    // bytes from the arena, a round trip, and the engine's error.
    void apiMessages()
    {
        Api::Arena a;
        QCOMPARE(QString::fromUtf8(a.str(QStringLiteral("caf\u00e9 \u2713"))), QStringLiteral("caf\u00e9 \u2713"));
        QVERIFY(a.bytes(QByteArray()) == nullptr);
        QVERIFY(a.id(QString()) == nullptr);
        QCOMPARE(Api::hex(a.id(QStringLiteral("00ff10"))), QStringLiteral("00ff10"));
        QCOMPARE(Api::bytes(nullptr), QByteArray());
        QCOMPARE(Api::text(nullptr), QString());

        cbb_api_v1_Request r = Api::request(cbb_api_v1_Request_process_open_tag);
        r.op.process_open.which_kind = cbb_api_v1_ProcessOpen_join_tag;
        r.op.process_open.kind.join.which_code = cbb_api_v1_ProcessOpen_Join_digits_tag;
        r.op.process_open.kind.join.code.digits = a.str(QStringLiteral("123456"));
        r.op.process_open.kind.join.name = a.str(QStringLiteral("Phone"));
        const QByteArray bytes = Api::encode(cbb_api_v1_Request_fields, &r);
        QVERIFY(!bytes.isEmpty());
        Api::Owned<cbb_api_v1_Request> back(cbb_api_v1_Request_fields);
        QVERIFY(Api::decode(bytes, cbb_api_v1_Request_fields, &back.m));
        QCOMPARE(int(back->which_op), int(cbb_api_v1_Request_process_open_tag));
        QCOMPARE(Api::text(back->op.process_open.kind.join.code.digits), QStringLiteral("123456"));
        Api::Response bad(cbb_api_v1_Response_fields);
        QVERIFY(!Api::decode(QByteArray("\xff\xff\xff", 3), cbb_api_v1_Response_fields, &bad.m));

        cbb_api_v1_Error e = cbb_api_v1_Error_init_zero;
        e.code = a.str(QStringLiteral("group/unheard"));
        e.kind = cbb_api_v1_Error_Kind_REFUSED;
        e.message = a.str(QStringLiteral("Not in a group."));
        e.details = a.str(QStringLiteral("why"));
        // The app's own words by the code (docs/api.md, "Errors and logs"):
        // a code it has no words for gets the general text, and the
        // engine's English goes to the details.
        Failure f = Api::failure(e);
        QCOMPARE(f.message, QStringLiteral("Something went wrong. Try again."));
        QCOMPARE(f.details, QStringLiteral("engine: group/unheard (refused)\nwhy\nNot in a group."));
        e.code = a.str(QStringLiteral("rights/not_root"));
        QCOMPARE(Api::failure(e).message, QStringLiteral("Only the group's main device can do this."));
        e.code = a.str(QStringLiteral("rights/not_admin"));
        QCOMPARE(Api::failure(e).message, QStringLiteral("Only the main device or an admin can do this."));
        for (const char *code : {"bus/not_built", "engine/not_written"}) {
            e.code = a.str(QLatin1String(code));
            QCOMPARE(Api::failure(e).message, QStringLiteral("CBB cannot do this yet."));
        }
        const QList<QPair<QString, QString>> own = {
            {QStringLiteral("clip/too_long"), QStringLiteral("This text is too long.")},
            {QStringLiteral("clip/over_limit"),
             QStringLiteral("Not sent: this text is too large for the free server. More goes through your own hub.")},
            {QStringLiteral("clip/unsent"), QStringLiteral("Not sent: no other device got this copy.")},
            {QStringLiteral("clip/no_files"),
             QStringLiteral("Not sent: images and files do not go through the free server. They go inside one network or through your own hub.")},
            {QStringLiteral("records/newer"), QStringLiteral("A newer version of CBB saved this group. Update CBB on this device.")},
            {QStringLiteral("commands/not_done"), QStringLiteral("The device is not connected. Try again when it shows as connected.")},
            {QStringLiteral("records/key_lost"), QStringLiteral("This device's security chip does not have the key to its group.")},
            {QStringLiteral("records/damaged"), QStringLiteral("The saved group of this device is damaged. Leave the group here, then join again.")},
            {QStringLiteral("bus/broken_record"), QStringLiteral("The saved group of this device is damaged. Leave the group here, then join again.")},
            {QStringLiteral("records/full"), QStringLiteral("This device's storage is full. Free up some space, then try again. If that does not help, restart this device.")},
            {QStringLiteral("records/older"), QStringLiteral("An earlier version of CBB made this group.")},
            {QStringLiteral("group/settings_full"), QStringLiteral("The group has no room for another device.")},
            {QStringLiteral("rights/admins"), QStringLiteral("The group has 16 admins, and it can have no more.")},
            {QStringLiteral("records/key"), QStringLiteral("This phone's security chip did not answer. Try again.")},
            {QStringLiteral("owner/declined"), QStringLiteral("You did not confirm it, so nothing changed.")},
            {QStringLiteral("group/keys"), QStringLiteral("This device keeps its keys in a file, so it cannot make a group.")},
            {QStringLiteral("process/unknown"), QStringLiteral("This was not finished. Start it again.")},
            {QStringLiteral("group/already"), QStringLiteral("This device is already in a group.")},
            {QStringLiteral("group/closed"), QStringLiteral("The group is closed.")},
            {QStringLiteral("group/unfinished"), QStringLiteral("The change is not saved yet. CBB will finish it by itself.")},
            {QStringLiteral("group/none"), QStringLiteral("This device is in no group.")},
            {QStringLiteral("away/consent"), QStringLiteral("Allow sync over the internet first.")},
        };
        for (const auto &o : own) {
            e.code = a.str(o.first);
            QCOMPARE(Api::failure(e).message, o.second);
        }
        e.code = a.str(QStringLiteral("group/none"));
        e.message = nullptr;
        e.details = nullptr;
        e.kind = _cbb_api_v1_Error_Kind(9);
        f = Api::failure(e);
        QCOMPARE(f.message, QStringLiteral("This build of CBB is broken."));
        QCOMPARE(f.details, QStringLiteral("engine: group/none (unknown)"));
    }

    // A device, a reason and a notice as the screens read them.
    void apiReadings()
    {
        Api::Arena a;
        cbb_api_v1_Device d = cbb_api_v1_Device_init_zero;
        d.id = a.id(QStringLiteral("0a0b"));
        d.name = a.str(QStringLiteral("Mac"));
        d.kind = cbb_api_v1_DeviceKind_PHONE;
        d.key = cbb_api_v1_KeyLevel_KEY_HARDWARE;
        d.admin = true;
        d.has_standing = true;
        d.standing.muted = true;
        d.standing.sync_off = true;
        QVariantMap m = Api::device(d);
        QCOMPARE(m.value(QStringLiteral("id")).toString(), QStringLiteral("0a0b"));
        QCOMPARE(m.value(QStringLiteral("name")).toString(), QStringLiteral("Mac"));
        QCOMPARE(m.value(QStringLiteral("role")).toString(), QStringLiteral("phone"));
        QCOMPARE(m.value(QStringLiteral("store")).toString(), QStringLiteral("hardware"));
        QCOMPARE(m.value(QStringLiteral("mode")).toString(), QStringLiteral("own"));
        QVERIFY(m.value(QStringLiteral("muted")).toBool() && m.value(QStringLiteral("admin")).toBool());
        QVERIFY(m.value(QStringLiteral("listed")).toBool());
        d.display_name = a.str(QStringLiteral("Work Mac"));
        d.kind = cbb_api_v1_DeviceKind_WATCH;
        d.key = cbb_api_v1_KeyLevel_KEY_PROVEN;
        d.has_standing = false;
        m = Api::device(d);
        QCOMPARE(m.value(QStringLiteral("name")).toString(), QStringLiteral("Work Mac"));
        QCOMPARE(m.value(QStringLiteral("role")).toString(), QStringLiteral("watch"));
        QCOMPARE(m.value(QStringLiteral("store")).toString(), QStringLiteral("proven"));
        QCOMPARE(m.value(QStringLiteral("mode")).toString(), QStringLiteral("shared"));
        d.kind = cbb_api_v1_DeviceKind_SMALL;
        d.rootless = true;
        m = Api::device(d);
        QCOMPARE(m.value(QStringLiteral("role")).toString(), QStringLiteral("leaf"));
        QCOMPARE(m.value(QStringLiteral("store")).toString(), QStringLiteral("rootless"));
        d.kind = cbb_api_v1_DeviceKind_COMPUTER;
        d.rootless = false;
        d.key = cbb_api_v1_KeyLevel_KEY_FILES;
        m = Api::device(d);
        QCOMPARE(m.value(QStringLiteral("role")).toString(), QStringLiteral("member"));
        QCOMPARE(m.value(QStringLiteral("store")).toString(), QStringLiteral("file"));
        d.key = cbb_api_v1_KeyLevel_KEY_LEVEL_UNSPECIFIED;
        QCOMPARE(Api::device(d).value(QStringLiteral("store")).toString(), QString()); // it did not say: nothing is claimed

        cbb_api_v1_Why w = cbb_api_v1_Why_init_zero;
        w.code = a.str(QStringLiteral("muted"));
        w.level = cbb_api_v1_Why_Level_WARN;
        cbb_api_v1_DeviceRef refs[2] = {cbb_api_v1_DeviceRef_init_zero, cbb_api_v1_DeviceRef_init_zero};
        refs[0].name = a.str(QStringLiteral("Mac"));
        refs[1].id = a.id(QStringLiteral("0c"));
        w.devices_count = 2;
        w.devices = refs;
        QVariantMap y = Api::why(w);
        QCOMPARE(y.value(QStringLiteral("level")).toString(), QStringLiteral("warn"));
        QCOMPARE(y.value(QStringLiteral("devices")).toStringList(), (QStringList{QStringLiteral("Mac"), QStringLiteral("0c")}));
        QVERIFY(!y.contains(QStringLiteral("until_ms")) && !y.contains(QStringLiteral("device")));
        w.until_ms = 5;
        w.has_device = true;
        w.device = refs[0];
        w.level = _cbb_api_v1_Why_Level(9);
        w.devices_count = 0;
        w.devices = nullptr;
        y = Api::why(w);
        QCOMPARE(y.value(QStringLiteral("until_ms")).toDouble(), 5.0);
        QCOMPARE(y.value(QStringLiteral("device")).toString(), QStringLiteral("Mac"));
        QCOMPARE(y.value(QStringLiteral("level")).toString(), QString());

        cbb_api_v1_Notice n = cbb_api_v1_Notice_init_zero;
        cbb_api_v1_Notice_ArgsEntry args[1] = {cbb_api_v1_Notice_ArgsEntry_init_zero};
        args[0].key = a.str(QStringLiteral("name"));
        args[0].value = a.str(QStringLiteral("Mac"));
        n.id = a.str(QStringLiteral("n1"));
        n.kind = a.str(QStringLiteral("admin_silent"));
        n.args_count = 1;
        n.args = args;
        n.dismissable = true;
        const QVariantMap no = Api::notice(n);
        QCOMPARE(no.value(QStringLiteral("kind")).toString(), QStringLiteral("admin_silent"));
        QCOMPARE(no.value(QStringLiteral("args")).toMap().value(QStringLiteral("name")).toString(), QStringLiteral("Mac"));
        QVERIFY(no.value(QStringLiteral("dismissable")).toBool());
    }

    // The engine inside the app: the group's engine without a group, the
    // fake one, one that refuses to start, a call it refuses, and one that
    // does not encode.
    void engineAnswers()
    {
        Failure failure;
        Engine::Config c;
        c.dir = Membership::directory() + QStringLiteral("/tools");
        c.name = QStringLiteral("Phone");
        c.os = QStringLiteral("aurora");
        c.host = QStringList{QStringLiteral("recovery.card")};
        c.keysInFile = true;
        QScopedPointer<Engine> group(Engine::open(c, &failure));
        QVERIFY2(group, qPrintable(failure.details));
        cbb_api_v1_Request asked = Api::request(cbb_api_v1_Request_engine_hello_tag);
        Api::Response r(cbb_api_v1_Response_fields);
        QVERIFY2(group->call(asked, r, &failure), qPrintable(failure.details));
        QVERIFY(!r->result.engine_hello.in_group);
        QCOMPARE(Api::text(r->result.engine_hello.core), QStringLiteral("cpb"));

        failure = Failure();
        QScopedPointer<Engine> member(fake(QStringLiteral("member")));
        QVERIFY(member);
        cbb_api_v1_Request hello = Api::request(cbb_api_v1_Request_engine_hello_tag);
        Api::Response hi(cbb_api_v1_Response_fields);
        QVERIFY2(member->call(hello, hi, &failure), qPrintable(failure.details));
        QCOMPARE(int(hi->which_result), int(cbb_api_v1_Response_engine_hello_tag));
        QVERIFY(hi->result.engine_hello.in_group);
        QCOMPARE(Api::text(hi->result.engine_hello.place), QStringLiteral("fake"));

        // A call it refuses, one that does not encode, and an answer to
        // bytes that are no request.
        cbb_api_v1_Request leave = Api::request(cbb_api_v1_Request_process_answer_tag);
        Api::Response refused(cbb_api_v1_Response_fields);
        QVERIFY(!member->call(leave, refused, &failure));
        QVERIFY2(failure.details.startsWith(QStringLiteral("engine: ")), qPrintable(failure.details));
        failure = Failure();
        Api::Response none(cbb_api_v1_Response_fields);
        QVERIFY(!member->send(QByteArray(), none, &failure));
        QCOMPARE(failure.details, QStringLiteral("engine: a request that does not encode"));
        failure = Failure();
        QVERIFY(!member->send(QByteArray("\xff\xff\xff", 3), none, &failure));
        QVERIFY(!failure.isNull());

        failure = Failure();
        member->resetPinNeeded();
        QVERIFY(!member->pinNeeded());

        failure = Failure();
        QVERIFY(!fake(QStringLiteral("nope"), 0, &failure));
        QVERIFY2(failure.details.startsWith(QStringLiteral("engine: engine/scenario (refused)")), qPrintable(failure.details));
    }

    // The main device's leave: refused while the group has other devices,
    // which the engine names in the failure's code and details; with close it
    // closes the group, stays in it, and leaves then as any device.
    void rootCloses()
    {
        QScopedPointer<Engine> root(fake(QStringLiteral("root")));
        QVERIFY(root);
        Failure failure;
        cbb_api_v1_Request leave = Api::request(cbb_api_v1_Request_group_leave_tag);
        Api::Response refused(cbb_api_v1_Response_fields);
        QVERIFY(!root->call(leave, refused, &failure));
        QCOMPARE(failure.code, QStringLiteral("group/root_leaves"));
        QVERIFY2(!failure.engineDetails.isEmpty(), qPrintable(failure.details));

        failure = Failure();
        leave.op.group_leave.close = true;
        Api::Response left(cbb_api_v1_Response_fields);
        QVERIFY2(root->call(leave, left, &failure), qPrintable(failure.details));
        QCOMPARE(int(left->which_result), int(cbb_api_v1_Response_group_leave_tag));
        QVERIFY(left->result.group_leave.closed);
        leave.op.group_leave.close = false;
        Api::Response gone(cbb_api_v1_Response_fields);
        QVERIFY2(root->call(leave, gone, &failure), qPrintable(failure.details));
        QVERIFY(!gone->result.group_leave.closed);
    }

    // The main device whose key for closing is gone: closing says so, and only
    // then the leave without closing works; where the key opens, it is refused.
    void rootWithoutItsKey()
    {
        const auto code = [](Engine *e, bool close, bool withoutClosing) {
            cbb_api_v1_Request leave = Api::request(cbb_api_v1_Request_group_leave_tag);
            leave.op.group_leave.close = close;
            leave.op.group_leave.without_closing = withoutClosing;
            Api::Response a(cbb_api_v1_Response_fields);
            Failure failure;
            return e->call(leave, a, &failure) ? QString() : failure.code;
        };
        QScopedPointer<Engine> root(fake(QStringLiteral("root_key_lost")));
        QVERIFY(root);
        QCOMPARE(code(root.data(), true, false), QStringLiteral("records/key_lost"));
        QCOMPARE(code(root.data(), false, false), QStringLiteral("group/root_leaves"));
        QCOMPARE(code(root.data(), false, true), QString());
        QScopedPointer<Engine> keyed(fake(QStringLiteral("root")));
        QVERIFY(keyed);
        QCOMPARE(code(keyed.data(), false, true), QStringLiteral("group/root_leaves"));
    }

    // One call off the GUI thread, also without an engine; done runs on the context's
    // thread.
    void engineThreadCalls()
    {
        const EngineRef e = share(fake(QStringLiteral("member")));
        QVERIFY(e);
        QObject context;
        QEventLoop loop;
        bool ran = false;
        cbb_api_v1_Request hello = Api::request(cbb_api_v1_Request_engine_hello_tag);
        EngineThread::launch(e, hello, &context, [&](EngineThread &t) {
            ran = t.failure.isNull() && t.response->which_result == cbb_api_v1_Response_engine_hello_tag;
            QCOMPARE(QThread::currentThread(), context.thread());
            loop.quit();
        });
        QTimer::singleShot(2000, &loop, &QEventLoop::quit);
        loop.exec();
        QVERIFY(ran);

        ran = false;
        EngineThread::launch(e, hello, &context, [&](EngineThread &t) {
            ran = t.failure.isNull() && !t.pinNeeded;
            loop.quit();
        }, EngineThread::Key::Owner);
        loop.exec();
        QVERIFY(ran);

        ran = false;
        EngineThread::launch(EngineRef(), hello, &context, [&](EngineThread &t) {
            ran = t.failure.details == QStringLiteral("engine: not running");
            loop.quit();
        });
        loop.exec();
        QVERIFY(ran);
    }

    // A process: its states in order, through process_next and through
    // the engine's events, an answer, its end, a refusal, and a close.
    void processFollows()
    {
        qRegisterMetaType<Failure>("Failure");
        const EngineRef e = share(fake(QStringLiteral("no_group")));
        QVERIFY(e);
        QList<int> states;
        Process p;
        connect(&p, &Process::state, this, [&](const cbb_api_v1_ProcessState &st) { states.append(int(st.which_state)); });
        QSignalSpy refused(&p, &Process::refused);

        // Making a group: the recovery sheet comes first, and the group
        // stays once it is kept (process.proto, CreateGroup).
        Api::Arena a;
        cbb_api_v1_Request open = Api::request(cbb_api_v1_Request_process_open_tag);
        open.op.process_open.which_kind = cbb_api_v1_ProcessOpen_create_group_tag;
        p.open(e, open);
        QVERIFY(p.active());
        QTRY_COMPARE_WITH_TIMEOUT(states.size(), 1, 2000);
        QCOMPARE(states.at(0), int(cbb_api_v1_ProcessState_show_recovery_tag));

        // A wrong answer is refused; the right one ends it.
        cbb_api_v1_Request wrong = Api::request(cbb_api_v1_Request_process_answer_tag);
        wrong.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_confirm_tag;
        wrong.op.process_answer.answer.confirm = true;
        p.answer(wrong);
        QVERIFY(next(refused));
        cbb_api_v1_Request saved = Api::request(cbb_api_v1_Request_process_answer_tag);
        saved.op.process_answer.which_answer = cbb_api_v1_ProcessAnswer_saved_tag;
        saved.op.process_answer.answer.saved = true;
        p.answer(saved);
        QTRY_COMPARE_WITH_TIMEOUT(states.size(), 2, 2000);
        QCOMPARE(states.at(1), int(cbb_api_v1_ProcessState_done_tag));
        QVERIFY(!p.active());
        p.answer(saved); // ended: nothing goes

        // Now in the group, joining is refused.
        cbb_api_v1_Request join = Api::request(cbb_api_v1_Request_process_open_tag);
        join.op.process_open.which_kind = cbb_api_v1_ProcessOpen_join_tag;
        join.op.process_open.kind.join.which_code = cbb_api_v1_ProcessOpen_Join_own_code_tag;
        refused.clear();
        p.open(e, join);
        QVERIFY(next(refused));
        QVERIFY(!p.active());
        QVERIFY(!refused.first().at(1).toBool());

        // Without an engine.
        refused.clear();
        p.open(EngineRef(), join);
        QCOMPARE(refused.size(), 1);
    }

    // An engine whose keys are in files has no key for a group's owner, so it
    // begins no group.
    void keysInAFileMakeNoGroup()
    {
        QTemporaryDir dir;
        Engine::Config c;
        c.dir = dir.path();
        c.name = QStringLiteral("Phone");
        c.os = QStringLiteral("sailfish");
        c.keysInFile = true;
        Failure failure;
        const EngineRef e = share(Engine::open(c, &failure));
        QVERIFY2(e, qPrintable(failure.details));
        Process p;
        QSignalSpy refused(&p, &Process::refused);
        connect(&p, &Process::refused, this, [&](const Failure &f) { failure = f; });
        cbb_api_v1_Request open = Api::request(cbb_api_v1_Request_process_open_tag);
        open.op.process_open.which_kind = cbb_api_v1_ProcessOpen_create_group_tag;
        p.open(e, open);
        QVERIFY(next(refused));
        QCOMPARE(failure.message,
                 QStringLiteral("This device keeps its keys in a file, so it cannot make a group."));
        QVERIFY(!p.active());
    }

    // A new phone shows its code and digits, and is in the group once the
    // main device let it in; another code takes the place of what runs.
    void joinsAGroup()
    {
        const EngineRef e = share(fake(QStringLiteral("no_group"), 300));
        QVERIFY(e);
        Joining j;
        QSignalSpy joined(&j, &Joining::joined);
        // The steps in order, each with what it shows.
        QStringList steps;
        connect(&j, &Joining::changed, this, [&]() {
            const QString now = (j.stepName() + QLatin1Char(' ') + j.qr() + QLatin1Char(' ') + j.digits()).trimmed();
            if (steps.isEmpty() || steps.last() != now)
                steps.append(now);
        });
        QCOMPARE(j.stepName(), QStringLiteral("idle"));
        j.begin(e, false, QString());
        QTRY_COMPARE_WITH_TIMEOUT(j.step(), Joining::Waits, 2000);
        QCOMPARE(steps, (QStringList{QStringLiteral("begins"),
                                     QStringLiteral("shows cbb://joiner?fake 12345678"), QStringLiteral("waits")}));
        steps.clear();
        j.begin(e, false, QStringLiteral(" cbb://pair?fake "));
        QTRY_COMPARE_WITH_TIMEOUT(j.step(), Joining::Done, 2000);
        QCOMPARE(steps, (QStringList{QStringLiteral("begins"), QStringLiteral("looks"), QStringLiteral("waits"), QStringLiteral("done")}));
        QCOMPARE(joined.size(), 1);
        QVERIFY(!j.adds());

        // Without an engine it ends at once, and says so.
        Joining none;
        none.begin(EngineRef(), false, QString());
        QCOMPARE(none.step(), Joining::Over);
        QVERIFY(!none.error().isEmpty());
        none.stop();
        QCOMPARE(none.step(), Joining::Idle);
        QCOMPARE(none.error(), QString());
    }

    // The main device adds a device after the person's yes.
    void addsADevice()
    {
        const EngineRef e = share(fake(QStringLiteral("root"), 50));
        QVERIFY(e);
        Joining j;
        QSignalSpy added(&j, &Joining::added);
        j.begin(e, true, QStringLiteral("0000 0000"));
        QTRY_COMPARE_WITH_TIMEOUT(j.step(), Joining::Failed, 2000);
        QVERIFY(j.error().startsWith(QStringLiteral("These are not the digits of the new device.")));
        j.begin(e, true, QStringLiteral("12345678"));
        QCOMPARE(j.error(), QString());
        QTRY_COMPARE_WITH_TIMEOUT(j.step(), Joining::Asks, 2000);
        QCOMPARE(j.kind(), QStringLiteral("phone"));
        QCOMPARE(j.store(), QStringLiteral("hardware"));
        QCOMPARE(j.name(), QStringLiteral("Pixel"));
        // No PIN: the question stays, with the reason.
        j.refused({QStringLiteral("no PIN"), QStringLiteral("test")});
        QCOMPARE(j.step(), Joining::Asks);
        QVERIFY(j.error().startsWith(QStringLiteral("no PIN")));
        j.confirm();
        QCOMPARE(j.step(), Joining::Adds);
        QCOMPARE(j.error(), QString());
        j.confirm(); // once
        QTRY_COMPARE_WITH_TIMEOUT(j.step(), Joining::Done, 2000);
        QCOMPARE(added.size(), 1);
        QCOMPARE(j.name(), QStringLiteral("Pixel"));

        // One who leaves the question said no, and the process is gone.
        j.begin(e, true, QStringLiteral("cbb://joiner?fake"));
        QTRY_COMPARE_WITH_TIMEOUT(j.step(), Joining::Asks, 2000);
        QList<QString> closed;
        connect(e.data(), &Engine::arrived, this, [&](const QByteArray &bytes) {
            Api::Event ev(cbb_api_v1_Event_fields);
            if (Api::decode(bytes, cbb_api_v1_Event_fields, &ev.m) && ev->which_event == cbb_api_v1_Event_process_tag
                && ev->event.process.which_state == cbb_api_v1_ProcessState_closed_tag)
                closed.append(Api::text(ev->event.process.state.closed.reason));
        });
        j.stop();
        QCOMPARE(j.step(), Joining::Idle);
        QTRY_COMPARE_WITH_TIMEOUT(closed, QList<QString>{QStringLiteral("declined")}, 2000);
        QCOMPARE(added.size(), 1);
    }

    // A joiner's process steps itself; its states come as the engine's
    // events. Closing one still opening closes it on the engine too.
    void processEvents()
    {
        const EngineRef e = share(fake(QStringLiteral("no_group"), 5));
        QVERIFY(e);
        QList<int> states;
        Process p;
        connect(&p, &Process::state, this, [&](const cbb_api_v1_ProcessState &st) { states.append(int(st.which_state)); });
        Api::Arena a;
        cbb_api_v1_Request join = Api::request(cbb_api_v1_Request_process_open_tag);
        join.op.process_open.which_kind = cbb_api_v1_ProcessOpen_join_tag;
        join.op.process_open.kind.join.which_code = cbb_api_v1_ProcessOpen_Join_qr_tag;
        join.op.process_open.kind.join.code.qr = a.str(QStringLiteral("cbb://pair?fake"));
        p.open(e, join);
        QTRY_VERIFY_WITH_TIMEOUT(!states.isEmpty() && states.last() == int(cbb_api_v1_ProcessState_done_tag), 3000);
        QVERIFY(states.size() >= 2);
        QVERIFY(!p.active());

        const EngineRef other = share(fake(QStringLiteral("no_group")));
        states.clear();
        p.open(other, join);
        p.close();
        QVERIFY(!p.active());
        QTest::qWait(100);
        QVERIFY(states.isEmpty());
        // The engine closed it: joining can start again.
        p.open(other, join);
        QTRY_VERIFY_WITH_TIMEOUT(!states.isEmpty(), 2000);
    }

    // The host's callbacks as the engine calls them: the owner's keys, which a
    // key in a file does not keep, a log line, an event, and a YubiKey's APDU,
    // which the app never carries.
    void engineHost()
    {
        Engine::Config c;
        c.dir = Membership::directory() + QStringLiteral("/fake");
        c.name = QStringLiteral("Phone");
        c.os = QStringLiteral("aurora");
        c.fakeScenario = QStringLiteral("member");
        Failure failure;
        QScopedPointer<Engine> e(Engine::open(c, &failure));
        QVERIFY(e);
        uint8_t room[512];
        size_t len = 0;
        for (const int32_t open : {0, 1})
            QCOMPARE(Engine::owner(e->m_host, open, reinterpret_cast<const uint8_t *>("key"), 3, room, &len), 2);
        QCOMPARE(len, size_t(0));
        QVERIFY(!e->pinNeeded());

        Engine::onLog(e->m_host, reinterpret_cast<const uint8_t *>("hello"), 5);
        Engine::onLog(e->m_host, nullptr, 0);

        // The engine sends events of its own too (its state, as it changes):
        // the one given arrives once, and the empty one never.
        QSignalSpy arrived(e.data(), &Engine::arrived);
        Engine::onEvent(e->m_host, reinterpret_cast<const uint8_t *>("ev"), 2);
        Engine::onEvent(e->m_host, nullptr, 0);
        const auto count = [&](const QByteArray &ev) {
            int n = 0;
            for (const QList<QVariant> &a : std::as_const(arrived))
                n += a.at(0).toByteArray() == ev ? 1 : 0;
            return n;
        };
        QTRY_COMPARE_WITH_TIMEOUT(count(QByteArray("ev")), 1, 2000);
        QCOMPARE(count(QByteArray()), 0);

        uint8_t out[4];
        size_t outLen = 0;
        QCOMPARE(Engine::transmit(e->m_host, out, 1, out, sizeof out, &outLen), 1);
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
    qputenv("XDG_DATA_HOME", (home.path() + QStringLiteral("/data")).toLocal8Bit());
    qputenv("XDG_CONFIG_HOME", (home.path() + QStringLiteral("/config")).toLocal8Bit());
    QCoreApplication app(argc, argv);
    QCoreApplication::setOrganizationName(QStringLiteral("cbb"));
    QCoreApplication::setApplicationName(QStringLiteral("test"));
    SilicaTest t;
    return QTest::qExec(&t, argc, argv);
}

#include "tst_silica.moc"
