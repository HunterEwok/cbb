// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "phone.h"

#include "messages.h"

#include <cbb_screens.h>

#include <QDir>
#include <QFile>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQmlContext>
#include <QQmlEngine>
#include <QQuickImageProvider>
#include <QQuickItemGrabResult>
#include <QRegularExpression>
#include <QSignalSpy>
#include <QStyleHints>
#include <QTemporaryDir>
#include <QtQml>
#include <QtTest>

namespace {

// EnterKey.enabled and EnterKey.onClicked of a field.
class EnterKey : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool enabled MEMBER enabled NOTIFY changed)
    Q_PROPERTY(QString iconSource MEMBER iconSource NOTIFY changed)

public:
    explicit EnterKey(QObject *parent = nullptr) : QObject(parent) {}
    static EnterKey *qmlAttachedProperties(QObject *on) { return new EnterKey(on); }
    bool enabled = true;
    QString iconSource;

signals:
    void changed();
    void clicked();
};

// The theme's pictures, of which the tests only need that there are some.
class Icons : public QQuickImageProvider
{
public:
    Icons() : QQuickImageProvider(QQuickImageProvider::Image) {}
    QImage requestImage(const QString &, QSize *size, const QSize &) override
    {
        QImage one(8, 8, QImage::Format_ARGB32);
        one.fill(Qt::white);
        *size = one.size();
        return one;
    }
};

QStringList said;

void hear(QtMsgType type, const QMessageLogContext &, const QString &text)
{
    static const QRegularExpression mistake(QStringLiteral("\\.(qml|js):\\d+|PageStack:|QML |Error:"));
    // Qt 5.6 of the phones knows no other way to write this.
    static const QString old = QStringLiteral("Implicitly defined onFoo properties in Connections are deprecated");
    if (text.contains(old))
        return;
    if (type != QtDebugMsg && type != QtInfoMsg && mistake.match(text).hasMatch())
        said << text;
    fprintf(stderr, "%s\n", qPrintable(text));
}

void collect(QQuickItem *at, const std::function<void(QQuickItem *)> &each)
{
    if (!at || !at->isVisible())
        return;
    each(at);
    // As they lie: by their place from the top where a layout has them so.
    for (QQuickItem *child : at->childItems())
        collect(child, each);
}

} // namespace

int testOnPhone(int argc, char **argv, const std::function<QObject *()> &make)
{
    QTemporaryDir home;
    if (!home.isValid())
        qFatal("no home folder for the test: %s", qPrintable(home.errorString()));
    for (const char *name : {"XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"})
        qunsetenv(name);
    qputenv("HOME", home.path().toLocal8Bit());
    qputenv("QT_QPA_PLATFORM", "offscreen");
    qputenv("QT_QUICK_BACKEND", "software");
    QGuiApplication app(argc, argv);
    QCoreApplication::setOrganizationName(QStringLiteral("cbb-test"));
    newPhone();
    const QScopedPointer<QObject> test(make());
    return QTest::qExec(test.data(), argc, argv);
}

void newPhone()
{
    static int number = 0;
    QCoreApplication::setApplicationName(QStringLiteral("phone-%1").arg(++number));
    testKeys.clear();
}

QML_DECLARE_TYPEINFO(EnterKey, QML_HAS_ATTACHED_PROPERTIES)

Phone::Phone(const QSize &size, bool qml) : view(new QQuickView)
{
    static const bool once = []() {
        qInstallMessageHandler(hear);
        qmlRegisterUncreatableType<EnterKey>("Sailfish.Silica", 1, 0, "EnterKey", QStringLiteral("attached"));
        const QString made = QStringLiteral("the app makes it");
        qmlRegisterUncreatableType<Member>("tools.cbb", 1, 0, "Member", made);
        qmlRegisterUncreatableType<Flows>("tools.cbb", 1, 0, "Flows", made);
        qmlRegisterUncreatableType<FileDesk>("tools.cbb", 1, 0, "FileDesk", made);
        qmlRegisterUncreatableType<BleKeyboard>("tools.cbb", 1, 0, "BleKeyboard", made);
        qmlRegisterUncreatableType<Events>("tools.cbb", 1, 0, "Events", made);
        qmlRegisterUncreatableType<Bugs>("tools.cbb", 1, 0, "Bugs", made);
        return true;
    }();
    Q_UNUSED(once)
    const Screens::Send send = app.m_screens.m_send;
    app.m_screens.m_send = [this, send](const QVariantMap &request, const std::function<void(const QVariantMap &)> &done) {
        asked << request;
        send(request, done);
    };
    const QString here = QStringLiteral(CBB_ROOT "/apps/silica");
    view->engine()->addImportPath(here + QStringLiteral("/tests/qt/modules"));
    view->engine()->addImageProvider(QStringLiteral("theme"), new Icons);
    view->rootContext()->setContextProperty(QStringLiteral("app"), &app);
    view->rootContext()->setContextProperty(QStringLiteral("phone"), &system);
    view->setResizeMode(QQuickView::SizeRootObjectToView);
    view->resize(size);
    view->setSource(QUrl::fromLocalFile(here + (qml ? QStringLiteral("/qml/tools.cbb.aurora.qml") : QStringLiteral("/tests/qt/pages/Empty.qml"))));
    view->show();
    view->requestActivate();
    if (!QTest::qWaitForWindowActive(view.data()))
        qFatal("the window is not active");
    settled();
}

Phone::~Phone()
{
    // The pages go before what they show.
    view.reset();
}

int Phone::times(const char *request) const
{
    int n = 0;
    for (const QVariant &r : asked)
        n += r.toMap().contains(QString::fromLatin1(request)) ? 1 : 0;
    return n;
}

QObject *Phone::stack() const
{
    return window()->property("pageStack").value<QObject *>();
}

QQuickItem *Phone::page() const
{
    return stack()->property("currentPage").value<QQuickItem *>();
}

QString Phone::pageName() const
{
    QQuickItem *const p = page();
    if (!p)
        return QString();
    // PinDialog_QMLTYPE_12, or a component of a page by its name.
    return QString::fromLatin1(p->metaObject()->className()).section(QLatin1Char('_'), 0, 0);
}

bool Phone::settled()
{
    return until([this]() { return !stack()->property("busy").toBool(); });
}

QList<QQuickItem *> Phone::all(const QString &name, QQuickItem *top) const
{
    QList<QQuickItem *> out;
    collect(top ? top : page(), [&out, &name](QQuickItem *i) {
        if (i->objectName() == name)
            out << i;
    });
    return out;
}

QQuickItem *Phone::find(const QString &name, QQuickItem *top) const
{
    return all(name, top).value(0);
}

QString Phone::words(QQuickItem *top) const
{
    QStringList out;
    collect(top ? top : page(), [&out](QQuickItem *i) {
        if (i->inherits("QQuickText") && !i->property("text").toString().isEmpty())
            out << i->property("text").toString();
    });
    return out.join(QLatin1Char('\n'));
}

void Phone::picture(const QString &path) const
{
    const QSharedPointer<QQuickItemGrabResult> taken = window()->grabToImage();
    if (!taken || !QSignalSpy(taken.data(), &QQuickItemGrabResult::ready).wait() || !taken->image().save(path))
        qWarning("no picture at %s", qPrintable(path));
}

bool Phone::able(const QQuickItem *item)
{
    // A MouseArea has an "enabled" of its own beside the one of every item.
    return item && item->isEnabled() && item->property("enabled").toBool();
}

// The middle of the item in the window, once the layout moves it no more.
static QPoint standsAt(const QQuickItem *item)
{
    QPoint was, at;
    do {
        was = at;
        QTest::qWait(20);
        at = item->mapToScene(QPointF(item->width() / 2, item->height() / 2)).toPoint();
    } while (at != was);
    return at;
}

bool Phone::press(QQuickItem *item)
{
    settled();
    if (!able(item))
        return false;
    // The layouts of what has just changed.
    QTest::qWait(0);
    for (QQuickItem *at = item->parentItem(); at; at = at->parentItem()) {
        if (!at->inherits("QQuickFlickable"))
            continue;
        QQuickItem *const content = at->property("contentItem").value<QQuickItem *>();
        const qreal y = item->mapToItem(content, QPointF(0, item->height() / 2)).y();
        at->setProperty("contentY", qBound(0.0, y - at->height() / 2, qMax(0.0, at->property("contentHeight").toReal() - at->height())));
    }
    const QPoint at = standsAt(item);
    QTest::mouseClick(view.data(), Qt::LeftButton, Qt::NoModifier, at);
    return true;
}

bool Phone::hold(QQuickItem *item)
{
    settled();
    if (!able(item))
        return false;
    const QPoint at = standsAt(item);
    QTest::mousePress(view.data(), Qt::LeftButton, Qt::NoModifier, at);
    QTest::qWait(QGuiApplication::styleHints()->mousePressAndHoldInterval() + 100);
    QTest::mouseRelease(view.data(), Qt::LeftButton, Qt::NoModifier, at);
    return true;
}

bool Phone::menu(const QString &name)
{
    settled();
    QQuickItem *const item = find(name);
    return able(item) && QMetaObject::invokeMethod(item, "clicked");
}

bool Phone::type(const QString &name, const QString &text)
{
    QQuickItem *const field = find(name);
    return able(field) && field->setProperty("text", text);
}

bool Phone::pick(const QString &name, int item)
{
    QQuickItem *const box = find(name);
    return able(box) && QMetaObject::invokeMethod(box, "pick", Q_ARG(QVariant, item));
}

bool Phone::yes(const QString &name)
{
    return until([&]() { return page()->objectName() == name && page()->property("canAccept").toBool(); }) && accept();
}

bool Phone::accept()
{
    settled();
    QQuickItem *const dialog = page();
    return dialog && dialog->property("canAccept").toBool() && QMetaObject::invokeMethod(dialog, "accept");
}

void Phone::back()
{
    settled();
    if (page()->property("backNavigation").toBool())
        QMetaObject::invokeMethod(stack(), "pop", Q_ARG(QVariant, QVariant()), Q_ARG(QVariant, QVariant()));
}

bool Phone::until(const std::function<bool()> &so, int seconds)
{
    return QTest::qWaitFor(so, seconds * 1000);
}

QStringList Phone::mistakes()
{
    const QStringList out = said;
    said.clear();
    return out;
}

namespace {

// Protobuf's JSON has bytes in base64, and the app's maps in hex. In the
// examples all of them end with the sign that fills them up, and no text does.
QVariant inHex(const QVariant &v)
{
    if (v.userType() == QMetaType::QVariantMap) {
        QVariantMap m = v.toMap();
        for (QVariant &one : m)
            one = inHex(one);
        return m;
    }
    if (v.userType() == QMetaType::QVariantList) {
        QVariantList l = v.toList();
        for (QVariant &one : l)
            one = inHex(one);
        return l;
    }
    static const QRegularExpression base64(QStringLiteral("^(?:[A-Za-z0-9+/]{4})*[A-Za-z0-9+/]{2}[A-Za-z0-9+/=]=$"));
    const QString text = v.toString();
    if (v.userType() == QMetaType::QString && text.size() % 4 == 0 && base64.match(text).hasMatch())
        return QString::fromLatin1(QByteArray::fromBase64(text.toLatin1()).toHex());
    return v;
}

} // namespace

QList<Example> examples(const QString &file)
{
    QFile f(QStringLiteral(CBB_ROOT "/screens/examples/") + file + QStringLiteral(".json"));
    if (!f.open(QIODevice::ReadOnly))
        qFatal("%s", qPrintable(f.errorString()));
    const QJsonObject all = QJsonDocument::fromJson(f.readAll()).object();
    QList<Example> out;
    QSet<QByteArray> there;
    for (const QJsonValue &one : all.value(QLatin1String("examples")).toArray()) {
        const QJsonObject example = one.toObject();
        QJsonArray steps;
        for (const QJsonValue &input : all.value(QLatin1String("begins")).toObject().value(example.value(QLatin1String("begin")).toString()).toArray())
            steps << QJsonObject{{QStringLiteral("in"), input}};
        for (const QJsonValue &step : example.value(QLatin1String("steps")).toArray())
            steps << step;
        cbb_screens *const logic = cbb_screens_new();
        QVariantMap key;
        for (const QJsonValue &step : steps) {
            QString problem;
            QByteArray in = Api::writeBytes<cbb_api_v1_ScreenInput>(
                cbb_api_v1_ScreenInput_fields, inHex(step.toObject().value(QLatin1String("in")).toVariant()).toMap(), &problem);
            if (!problem.isEmpty())
                qFatal("%s: %s", qPrintable(file), qPrintable(problem));
            size_t n = 0;
            uint8_t *const bytes = cbb_screens_take(logic, reinterpret_cast<uint8_t *>(in.data()), size_t(in.size()), &n);
            const QVariantMap given = Api::readBytes<cbb_api_v1_ScreenOutput>(
                cbb_api_v1_ScreenOutput_fields, QByteArray(reinterpret_cast<const char *>(bytes), int(n)), &problem);
            cbb_screens_done(bytes, n);
            for (const QVariant &s : given.value(QStringLiteral("screens")).toList()) {
                const QVariantMap screen = s.toMap();
                // Only the steps of the example itself are drawn.
                const QVariantMap create = screen.value(QStringLiteral("create")).toMap(), move = screen.value(QStringLiteral("move")).toMap();
                for (const QVariantMap &at : {create, move})
                    if (!at.value(QStringLiteral("key")).toMap().value(QStringLiteral("text")).toList().isEmpty())
                        key = at.value(QStringLiteral("key")).toMap();
                if (!step.toObject().contains(QLatin1String("screen")))
                    continue;
                QVariantMap same = screen;
                same.remove(QStringLiteral("version"));
                const QByteArray which = QJsonDocument::fromVariant(same).toJson(QJsonDocument::Compact);
                if (screen.size() <= 2 || there.contains(which))
                    continue;
                there.insert(which);
                const bool shows = create.value(QStringLiteral("step")) == QLatin1String("KEY") || move.value(QStringLiteral("step")) == QLatin1String("NEW_KEY");
                out << Example{screen, shows ? key : QVariantMap()};
            }
        }
        cbb_screens_free(logic);
    }
    return out;
}

#include "phone.moc"
