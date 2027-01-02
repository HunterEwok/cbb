// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone as a Bluetooth keyboard (docs/apps.md, "Bluetooth keyboard") on a
// bus of the test's own, where a made-up BlueZ answers.

#include "blekeyboard.h"
#include "text.h"

#include <QClipboard>
#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusMessage>
#include <QDBusMetaType>
#include <QDBusPendingCall>
#include <QDBusVariant>
#include <QGuiApplication>
#include <QMutex>
#include <QProcess>
#include <QSettings>
#include <QTemporaryDir>
#include <QThread>
#include <QtTest>

typedef QMap<QString, QVariantMap> Interfaces;
typedef QMap<QDBusObjectPath, Interfaces> Objects;
Q_DECLARE_METATYPE(Interfaces)
Q_DECLARE_METATYPE(Objects)

namespace {

const QString bluez = QStringLiteral("org.bluez");
const QString root = QStringLiteral("/tools/cbb/keyboard");
const QString charIface = QStringLiteral("org.bluez.GattCharacteristic1");
const QString descIface = QStringLiteral("org.bluez.GattDescriptor1");
const QString advIface = QStringLiteral("org.bluez.LEAdvertisement1");
const QString propsIface = QStringLiteral("org.freedesktop.DBus.Properties");
const QString device = QStringLiteral("/org/bluez/hci0/dev_00_00_5E_00_53_01");

QString name(const char *s)
{
    return QString::fromLatin1(s);
}

} // namespace

// BlueZ as the keyboard sees it: one adapter, and a television that pairs with
// the phone. It answers on a thread of its own, as the keyboard waits for some
// of its calls.
class BlueZ : public QDBusVirtualObject
{
public:
    bool adapter = true, powered = true;
    // The method that BlueZ refuses.
    QString refuses;

    QStringList calls()
    {
        QMutexLocker lock(&m_guard);
        return m_calls;
    }
    void clear()
    {
        QMutexLocker lock(&m_guard);
        m_calls.clear();
    }

    QString introspect(const QString &) const override { return QString(); }
    bool handleMessage(const QDBusMessage &m, const QDBusConnection &bus) override
    {
        {
            QMutexLocker lock(&m_guard);
            m_calls << m.member();
        }
        if (m.member() == refuses)
            return bus.send(m.createErrorReply(name("org.bluez.Error.Failed"), name("planted")));
        if (m.member() == QLatin1String("GetManagedObjects")) {
            Objects out;
            out[QDBusObjectPath(name("/org/bluez"))][name("org.bluez.AgentManager1")] = QVariantMap();
            if (adapter) {
                Interfaces &i = out[QDBusObjectPath(name("/org/bluez/hci0"))];
                i[name("org.bluez.Adapter1")] = QVariantMap{{name("Powered"), powered}};
                i[name("org.bluez.GattManager1")] = QVariantMap();
                i[name("org.bluez.LEAdvertisingManager1")] = QVariantMap();
            }
            return bus.send(m.createReply(QVariant::fromValue(out)));
        }
        if (m.member() == QLatin1String("Get"))
            return bus.send(m.createReply(QVariant::fromValue(QDBusVariant(name("Living room TV")))));
        return bus.send(m.createReply());
    }

private:
    QMutex m_guard;
    QStringList m_calls;
};

class SilicaTest : public QObject
{
    Q_OBJECT

private:
    QTemporaryDir m_dir;
    QProcess m_daemon;
    QThread m_thread;
    BlueZ m_bluez;
    // What the television got of the keyboard, by the characteristic.
    QStringList m_typed;

    QDBusConnection bus() const { return QDBusConnection(name("bluez")); }

    // A call of BlueZ, or of another program, to the keyboard.
    QDBusMessage call(const QString &path, const QString &iface, const char *method, const QVariantList &args = QVariantList(), const char *from = "bluez")
    {
        QDBusMessage m = QDBusMessage::createMethodCall(QDBusConnection::systemBus().baseService(), path, iface, name(method));
        m.setArguments(args);
        const QDBusPendingCall waits = QDBusConnection(name(from)).asyncCall(m, 5000);
        QElapsedTimer t;
        t.start();
        while (!waits.isFinished() && t.elapsed() < 5000)
            QCoreApplication::processEvents(QEventLoop::AllEvents, 20);
        return waits.reply();
    }
    QDBusMessage chars(const char *what, const char *method, const QVariantList &args = QVariantList())
    {
        return call(root + name(what), charIface, method, args);
    }

private slots:
    void initTestCase()
    {
        QCoreApplication::setOrganizationName(name("cbb-test"));
        QSettings::setPath(QSettings::NativeFormat, QSettings::UserScope, m_dir.path());
        QFile conf(m_dir.filePath(name("bus.conf")));
        QVERIFY(conf.open(QIODevice::WriteOnly));
        conf.write("<busconfig><listen>unix:dir=" + m_dir.path().toUtf8() +
                   "</listen><auth>EXTERNAL</auth><policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/>"
                   "<allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>");
        conf.close();
        m_daemon.start(name("dbus-daemon"), {name("--nofork"), name("--print-address"), name("--config-file=") + conf.fileName()});
        QVERIFY2(m_daemon.waitForStarted() && m_daemon.waitForReadyRead(), m_daemon.readAllStandardError().constData());
        const QString address = QString::fromLatin1(m_daemon.readLine().trimmed());
        qputenv("DBUS_SYSTEM_BUS_ADDRESS", address.toLatin1());
        QVERIFY(QDBusConnection::connectToBus(address, name("bluez")).isConnected());
        QVERIFY(QDBusConnection::connectToBus(address, name("other")).isConnected());
        qDBusRegisterMetaType<Interfaces>();
        qDBusRegisterMetaType<Objects>();
        QVERIFY(bus().registerVirtualObject(name("/"), &m_bluez, QDBusConnection::SubPath));
        m_bluez.moveToThread(&m_thread);
        m_thread.start();
        QVERIFY(bus().connect(QString(), QString(), propsIface, name("PropertiesChanged"), this, SLOT(typed(QDBusMessage))));
    }

    void cleanupTestCase()
    {
        bus().unregisterObject(name("/"), QDBusConnection::UnregisterTree);
        m_thread.quit();
        QVERIFY(m_thread.wait(5000));
        QDBusConnection::disconnectFromBus(name("bluez"));
        QDBusConnection::disconnectFromBus(name("other"));
        m_daemon.terminate();
        QVERIFY(m_daemon.waitForFinished(5000));
    }

    void init()
    {
        QSettings().clear();
        m_bluez.adapter = m_bluez.powered = true;
        m_bluez.refuses.clear();
        m_bluez.clear();
        m_typed.clear();
        QVERIFY(bus().registerService(bluez));
    }

    void cleanup() { bus().unregisterService(bluez); }

    // It says why there is no keyboard, and comes once the reason is gone.
    void saysWhyItCannot_data()
    {
        QTest::addColumn<QString>("what");
        QTest::addColumn<QString>("says");
        QTest::newRow("no BlueZ") << name("gone") << name("keyboard_no_answer");
        QTest::newRow("no adapter") << name("adapter") << name("keyboard_unsupported");
        QTest::newRow("Bluetooth is off") << name("powered") << name("keyboard_bluetooth_off");
        QTest::newRow("no service") << name("RegisterApplication") << name("keyboard_not_taken");
        QTest::newRow("not advertised") << name("RegisterAdvertisement") << name("keyboard_not_advertised");
    }

    void saysWhyItCannot()
    {
        QFETCH(QString, what);
        QFETCH(QString, says);
        if (what == QLatin1String("gone"))
            QVERIFY(bus().unregisterService(bluez));
        m_bluez.adapter = what != QLatin1String("adapter");
        m_bluez.powered = what != QLatin1String("powered");
        m_bluez.refuses = what;
        BleKeyboard k;
        k.setOn(true);
        QTRY_COMPARE(k.state(), name("failed"));
        QVERIFY2(k.error().contains(Text::of(says.toLatin1().constData())), qPrintable(k.error()));
        QVERIFY(bus().registerService(bluez) || what != QLatin1String("gone"));
        m_bluez.adapter = m_bluez.powered = true;
        m_bluez.refuses.clear();
        k.setOn(false);
        k.setOn(true);
        QTRY_COMPARE(k.state(), name("ready"));
        QCOMPARE(k.error(), QString());
    }

    // The television finds the phone for two minutes, pairs, and gets each
    // character as a key down and up.
    void typesOnATelevision()
    {
        QSettings().setValue(name("keyboard/on"), true);
        BleKeyboard k;
        k.setRate(1000);
        QCOMPARE(k.rate(), 60);
        QTRY_COMPARE(k.state(), name("ready"));
        QTRY_VERIFY(m_bluez.calls().contains(name("RegisterAdvertisement")));
        QVERIFY(!k.visibleUntil().isValid());
        k.type(name("Hi"));
        QCOMPARE(k.typed(), Text::of("keyboard_no_device"));

        k.makeVisible();
        QVERIFY(k.visibleUntil() > QDateTime::currentDateTime().addSecs(100));
        QTRY_VERIFY(m_bluez.calls().count(name("RegisterAdvertisement")) == 2);
        QVERIFY2(m_bluez.calls().contains(name("UnregisterAdvertisement")), "the old one went");
        const QString adv = root + name("/advertisement");
        const QVariantMap says = qdbus_cast<QVariantMap>(call(adv, propsIface, "GetAll", {advIface}).arguments().value(0));
        QCOMPARE(says.value(name("LocalName")).toString(), name("CBB keyboard"));
        QCOMPARE(says.value(name("Discoverable")).toBool(), true);
        QCOMPARE(call(adv, propsIface, "Get", {advIface, name("Type")}).arguments().value(0).value<QDBusVariant>().variant().toString(), name("peripheral"));
        QCOMPARE(call(adv, propsIface, "Get", {advIface, name("None")}).type(), QDBusMessage::ErrorMessage);

        // What BlueZ publishes, and the television reads.
        const QDBusMessage all = call(root, name("org.freedesktop.DBus.ObjectManager"), "GetManagedObjects");
        Objects objects;
        all.arguments().value(0).value<QDBusArgument>() >> objects;
        QVERIFY(objects.size() > 12);
        for (const char *input : {"/hid/report", "/hid/boot_input"}) {
            const QStringList flags = objects.value(QDBusObjectPath(root + name(input))).value(charIface).value(name("Flags")).toStringList();
            QVERIFY2(flags.contains(name("encrypt-notify")) && !flags.contains(name("notify")), "what is typed goes to a paired host alone");
        }
        const QVariantMap from{{name("device"), QVariant::fromValue(QDBusObjectPath(device))}};
        const QByteArray map = chars("/hid/map", "ReadValue", {from}).arguments().value(0).toByteArray();
        QVERIFY(map.size() > 20);
        QCOMPARE(chars("/hid/map", "ReadValue", {QVariantMap{{name("offset"), 20}}}).arguments().value(0).toByteArray(), map.mid(20));
        QTRY_COMPARE(k.host(), name("Living room TV"));
        QCOMPARE(call(root + name("/hid/report/ref"), descIface, "ReadValue", {QVariantMap()}).arguments().value(0).toByteArray(), QByteArray("\0\1", 2));
        QCOMPARE(chars("/hid/map", "WriteValue", {QByteArray("x"), QVariantMap()}).type(), QDBusMessage::ErrorMessage);
        QCOMPARE(chars("/hid/map", "StartNotify").type(), QDBusMessage::ErrorMessage);
        QCOMPARE(chars("/hid/map", "None").type(), QDBusMessage::ErrorMessage);
        QCOMPARE(call(root + name("/none"), charIface, "ReadValue", {QVariantMap()}).type(), QDBusMessage::ErrorMessage);

        QCOMPARE(chars("/hid/report", "StartNotify").type(), QDBusMessage::ReplyMessage);
        QCOMPARE(k.state(), name("connected"));
        k.type(QString());
        QCOMPARE(k.typed(), Text::of("keyboard_no_text"));
        k.type(QString(BleKeyboard::maxChars + 1, QLatin1Char('a')));
        QCOMPARE(k.typed(), Text::of("keyboard_too_long", {QString::number(4096)}));
        k.type(QStringLiteral("a\u4e2d"));
        QCOMPARE(k.typed(), Text::of("keyboard_no_key", {QStringLiteral("\u4e2d")}));
        k.type(name("Hi"));
        QVERIFY(k.typing());
        k.type(name("not twice"));
        QTRY_COMPARE(k.typed(), name("typed"));
        QTRY_COMPARE(m_typed.size(), 4);
        const QString report = root + name("/hid/report ");
        // H with Shift, its end, i, its end: the usages of USB's keyboard page.
        QCOMPARE(m_typed, (QStringList{report + name("02000b0000000000"), report + name("0000000000000000"), report + name("00000c0000000000"), report + name("0000000000000000")}));

        // The boot protocol, which some hosts choose, and the clipboard's text.
        m_typed.clear();
        QCOMPARE(chars("/hid/protocol", "WriteValue", {QByteArray(1, 0), QVariantMap()}).type(), QDBusMessage::ReplyMessage);
        QGuiApplication::clipboard()->setText(name("a"));
        k.typeClipboard();
        QTRY_COMPARE(k.typed(), name("typed"));
        QTRY_COMPARE(m_typed.size(), 2);
        QVERIFY(m_typed.first().startsWith(root + name("/hid/boot_input ")));

        // It goes away in the middle of a text, and the rest is not typed.
        k.type(QString(200, QLatin1Char('a')));
        QDBusMessage gone = QDBusMessage::createSignal(device, propsIface, name("PropertiesChanged"));
        gone << name("org.bluez.Device1") << QVariantMap{{name("Connected"), false}} << QStringList();
        QVERIFY(bus().send(gone));
        QTRY_COMPARE(k.typed(), Text::of("keyboard_cut"));
        QCOMPARE(k.state(), name("ready"));
        QCOMPARE(k.host(), QString());

        // The two minutes are over, and the switch goes off.
        m_bluez.clear();
        k.m_hide.start(1);
        QTRY_VERIFY(!k.visibleUntil().isValid() && m_bluez.calls().contains(name("RegisterAdvertisement")));
        QCOMPARE(call(adv, advIface, "Release").type(), QDBusMessage::ReplyMessage);
        k.setOn(false);
        QCOMPARE(k.state(), name("off"));
        QVERIFY(m_bluez.calls().contains(name("UnregisterApplication")));
        QCOMPARE(chars("/hid/map", "ReadValue", {QVariantMap()}).type(), QDBusMessage::ErrorMessage);
    }

    // Any program is on the system's bus: none but BlueZ gets an answer.
    void answersBlueZAlone()
    {
        BleKeyboard k;
        k.setOn(true);
        QTRY_COMPARE(k.state(), name("ready"));
        const QDBusMessage r = call(root + name("/hid/report"), charIface, "StartNotify", QVariantList(), "other");
        QCOMPARE(r.errorName(), name("org.freedesktop.DBus.Error.AccessDenied"));
        QCOMPARE(k.state(), name("ready"));
    }

    void keepsItsLayout()
    {
        BleKeyboard k;
        QCOMPARE(k.layout(), name("us"));
        k.setLayout(name("ru"));
        QCOMPARE(k.layout(), name("ru"));
        k.setLayout(name("none"));
        QCOMPARE(k.layout(), name("us"));
        k.setRate(1);
        QCOMPARE(k.rate(), 5);
    }

public slots:
    void typed(const QDBusMessage &m)
    {
        if (m.path().startsWith(root))
            m_typed << m.path() + QLatin1Char(' ') + QString::fromLatin1(qdbus_cast<QVariantMap>(m.arguments().value(1)).value(name("Value")).toByteArray().toHex());
    }
};

int main(int argc, char **argv)
{
    qputenv("QT_QPA_PLATFORM", "offscreen");
    QGuiApplication app(argc, argv);
    SilicaTest test;
    return QTest::qExec(&test, argc, argv);
}

#include "tst_bluetooth.moc"
