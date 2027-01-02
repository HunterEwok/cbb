// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "app.h"
#include "core.h"
#include "platform/shell.h"

#include <QFileInfo>
#include <QGuiApplication>
#include <QLocale>
#include <QQmlContext>
#include <QtQml>
#include <QQuickView>
#include <QScopedPointer>
#include <QSettings>
#include <QTranslator>
#include <QUrl>

#include <cstdio>
#include <cstring>

// Exported, as Jolla's store requires, so that the system's booster can
// start the app from its own process.
Q_DECL_EXPORT int main(int argc, char *argv[])
{
    // --test-panic: the wrapper's check (docs/core-api.md, "Panics") that a
    // panic in the core is the answer code 5 and the app goes on; the core
    // is asked again after it.
    if (argc == 2 && std::strcmp(argv[1], "--test-panic") == 0) {
        Failure f;
        const int code = Core::testPanic(&f).toInt();
        Failure after;
        const QString line = Core::versionLine(&after);
        std::printf("code %d\n%s\n%s\n", code, qPrintable(f.details), qPrintable(line));
        return code == 5 && f.details.contains(QStringLiteral("cbb_test_panic")) && after.isNull() ? 0 : 1;
    }
    // A cbb:// link, which the system opens with the app (the .desktop file's
    // MimeType): what it opens depends on the group of this phone.
    const QByteArray argument(argc == 2 ? argv[1] : "");
    const QString link = argument.startsWith("cbb://") ? QString::fromUtf8(argument) : QString();
    // cbb-showcase:[language]: the made-up group of the store's screenshots
    // (App::showcase), in the language given, else as below; nothing of
    // it is saved. A URL, as the only arguments sailjail passes on are
    // the files and URLs of Exec's %U.
    const char showcasePrefix[] = "cbb-showcase:";
    const bool showcase = argument.startsWith(showcasePrefix);
    const QString showcaseLanguage = showcase ? QString::fromLocal8Bit(argument.mid(int(sizeof showcasePrefix) - 1)) : QString();
    QScopedPointer<QGuiApplication> application(Shell::application(argc, argv));
    application->setOrganizationName(QStringLiteral("tools.cbb"));
    application->setApplicationName(QStringLiteral(CBB_APP_NAME));
    application->setApplicationVersion(QStringLiteral(CBB_VERSION));
    // The translation of the language Settings chose, else the system's,
    // from the package's share folder (tools.cbb.aurora.pro), English when
    // it has none.
    const QString chosen = !showcaseLanguage.isEmpty() ? showcaseLanguage : QSettings().value(QStringLiteral("ui/language")).toString();
    const QLocale locale = chosen.isEmpty() ? QLocale() : QLocale(chosen);
    // Numbers and dates follow the chosen language too (Aurora's guide:
    // QLocale::setDefault, QML has no way of its own), and Arabic and
    // Hebrew lay the pages out from the right.
    QLocale::setDefault(locale);
    application->setLayoutDirection(locale.textDirection());
    // The texts have no words of their own in the code, only names (text.h):
    // where a language lacks one, it is English under it.
    QTranslator english, translator;
    const QString texts = QStringLiteral("/usr/share/") + QFileInfo(QCoreApplication::applicationFilePath()).fileName() + QStringLiteral("/translations");
    if (english.load(QStringLiteral("cbb-en"), texts))
        application->installTranslator(&english);
    if (translator.load(locale, QStringLiteral("cbb"), QStringLiteral("-"), texts))
        application->installTranslator(&translator);

    const QString made = QStringLiteral("the app makes it");
    qmlRegisterUncreatableType<Member>("tools.cbb", 1, 0, "Member", made);
    qmlRegisterUncreatableType<Flows>("tools.cbb", 1, 0, "Flows", made);
    qmlRegisterUncreatableType<FileDesk>("tools.cbb", 1, 0, "FileDesk", made);
    qmlRegisterUncreatableType<BleKeyboard>("tools.cbb", 1, 0, "BleKeyboard", made);
    qmlRegisterUncreatableType<Events>("tools.cbb", 1, 0, "Events", made);
    qmlRegisterUncreatableType<Bugs>("tools.cbb", 1, 0, "Bugs", made);
    App app;
    QScopedPointer<QQuickView> view(Shell::view());
    view->rootContext()->setContextProperty(QStringLiteral("app"), &app);
    view->setSource(Shell::mainQml());
    view->show();
    if (showcase)
        app.showcase();
    else
        app.setUpKey();
    if (!link.isEmpty())
        app.linked(link);
    return application->exec();
}
