// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Draws every example of the shared screens (screens/examples, docs/screens.md)
// with the app's own pages: exactly the buttons that the logic names are there,
// and those can be pressed that it says can.

#include "phone.h"
#include "screennames.h"

#include <QGuiApplication>
#include <QRegularExpression>
#include <QTranslator>
#include <QtTest>

class SilicaTest : public QObject
{
    Q_OBJECT

private:
    QTranslator m_english, m_russian;

    // The screen as the app gives it to its pages.
    static QVariantMap given(Phone &p, QVariantMap screen)
    {
        screen.insert(QStringLiteral("said"), p.app.problem(screen));
        return screen;
    }

    static QVariantMap part(const QVariantMap &m, const char *key) { return m.value(QString::fromLatin1(key)).toMap(); }
    static QString text(const QVariantMap &m, const char *key) { return m.value(QString::fromLatin1(key)).toString(); }
    static bool flag(const QVariantMap &m, const char *key) { return m.value(QString::fromLatin1(key)).toBool(); }

    // Shows the screen with the app's view of it. Leaving covers the whole
    // app, without a page.
    static QQuickItem *show(Phone &p, const Example &e, const QVariantMap &screen)
    {
        QString page, view;
        QVariantMap with{{QStringLiteral("screen"), screen}};
        const QString name = text(screen, "name");
        if (!e.key.isEmpty()) {
            page = QStringLiteral("RecoveryPage");
            with.insert(QStringLiteral("name"), name);
            with.insert(QStringLiteral("key"), e.key);
        } else if (screen.contains(QStringLiteral("move"))) {
            page = QStringLiteral("MovePage");
        } else if (screen.contains(QStringLiteral("joining"))) {
            page = QStringLiteral("JoiningPage");
            with.insert(QStringLiteral("name"), name);
        } else if (screen.contains(QStringLiteral("create"))) {
            page = QStringLiteral("CreatePage");
        } else if (screen.contains(QStringLiteral("files"))) {
            if (part(screen, "files").contains(QStringLiteral("opened")))
                page = QStringLiteral("OpenedPage");
            else
                view = QStringLiteral("FilesCards");
        } else if (screen.contains(QStringLiteral("send"))) {
            page = QStringLiteral("SendPage");
        } else if (screen.contains(QStringLiteral("paste"))) {
            page = QStringLiteral("PastePage");
        } else if (screen.contains(QStringLiteral("device"))) {
            view = QStringLiteral("DeviceActions");
        } else if (screen.contains(QStringLiteral("copies"))) {
            page = QStringLiteral("CopiesPage");
        } else if (screen.contains(QStringLiteral("notices"))) {
            view = QStringLiteral("Notices");
        } else if (screen.contains(QStringLiteral("why"))) {
            view = QStringLiteral("WhySection");
        } else if (screen.contains(QStringLiteral("server"))) {
            page = QStringLiteral("ServerPage");
        } else if (screen.contains(QStringLiteral("home"))) {
            view = part(screen, "home").value(QStringLiteral("asks")).toBool() ? QStringLiteral("InternetDialog") : QStringLiteral("HomeTop");
        } else if (screen.contains(QStringLiteral("leave"))) {
            page = QStringLiteral("LeaveDialog");
            with.insert(QStringLiteral("failed"), screen.contains(QStringLiteral("problem")));
        }
        if (view == QLatin1String("InternetDialog")) {
            page = view;
            view.clear();
            with.clear();
        }
        const QString folder = QStringLiteral("file://" CBB_ROOT "/apps/silica/qml/pages/%1.qml");
        QVariant url = folder.arg(page);
        if (page.isEmpty()) {
            url = p.window()->property("host");
            with = QVariantMap{{QStringLiteral("view"), folder.arg(view)}, {QStringLiteral("given"), with}};
        }
        QVariant shown;
        QMetaObject::invokeMethod(p.stack(), "push", Q_RETURN_ARG(QVariant, shown), Q_ARG(QVariant, url), Q_ARG(QVariant, with), Q_ARG(QVariant, QVariant()));
        QMetaObject::invokeMethod(p.stack(), "completeAnimation");
        return shown.value<QQuickItem *>();
    }

    // What does not agree with the logic.
    static QStringList looked(Phone &p, const Example &e, const QStringList &names, const QString &at)
    {
        namespace S = Screen;
        const QVariantMap screen = given(p, e.screen);
        const QString name = text(screen, "name");
        QStringList wrong;
        p.app.m_screens.m_open.insert(name, e.screen);
        p.app.m_screens.show(name);
        QQuickItem *const page = show(p, e, screen);
        if (!page)
            return QStringList{QStringLiteral("it is not drawn")};
        // Pictures for a look at the pages, which the stand-in of Silica draws
        // only roughly.
        const QString pictures = QString::fromLocal8Bit(qgetenv("CBB_PICTURES"));
        if (!pictures.isEmpty())
p.picture(QStringLiteral("%1/%2.png").arg(pictures, at));
        const auto able = [](QQuickItem *i) {
            return i->property("canAccept").isValid() ? i->property("canAccept").toBool() : Phone::able(i);
        };
        // A control is there, as many times as count says, and one of them can
        // be pressed just when can says.
        const auto check = [&](const QString &id, int count, bool can) {
            const QList<QQuickItem *> there = p.all(id);
            if (there.size() != count)
                wrong << QStringLiteral("%1 is there %2 times, not %3").arg(id).arg(there.size()).arg(count);
            if (std::any_of(there.begin(), there.end(), able) != (can && count > 0))
                wrong << QStringLiteral("%1 can be pressed: %2").arg(id, can ? QStringLiteral("no") : QStringLiteral("yes"));
        };
        const auto has = [&screen](const QString &b) { return !Screens::button(screen, b).isEmpty(); };
        const auto can = [&screen](const QString &b) { return Screens::can(screen, b); };
        const auto is = [](const QString &b, std::initializer_list<const char *> of) {
            return std::any_of(of.begin(), of.end(), [&b](const char *o) { return b == QLatin1String(o); });
        };

        // A word with _ is the name of a text that is not there, except in the
        // details of an error.
        static const QRegularExpression broken(QStringLiteral("undefined|\\bnull\\b|NaN|\\[object|%\\d|\\b[a-z]+_[a-z_]+\\b"));
        QRegularExpressionMatchIterator bad = broken.globalMatch(p.words());
        while (bad.hasNext()) {
            const QString says = bad.next().captured();
            // Two reasons that only a watch has go by their codes here.
            if (is(says, {"server_certificate", "internet_off"}))
                continue;
            if (!p.app.errorDetails() || !says.contains(QLatin1Char('_')))
                wrong << QStringLiteral("it says ") + says;
        }

        // What was pasted is there, and the page is gone.
        if (flag(part(screen, "paste"), "done")) {
            if (p.page() == page)
                wrong << QStringLiteral("it stays");
            return wrong;
        }
        // A paste on its way says what it waits for in its place.
        const bool problem = screen.contains(QStringLiteral("problem")) && !(name == QLatin1String(S::PS::name) && screen.contains(QStringLiteral("wait")))
                             && !(!e.key.isEmpty() && screen.contains(QStringLiteral("wait")));
        if (p.has(name + QStringLiteral(".problem")) != problem)
            wrong << QStringLiteral("the problem is there: %1").arg(problem ? QStringLiteral("no") : QStringLiteral("yes"));

        // The new key's page has its own buttons for its answers.
        if (!e.key.isEmpty()) {
            for (const char *own : {".sheet", ".yubikey", ".done"})
                check(name + QLatin1String(own), 1, QLatin1String(own) == QLatin1String(".sheet") || !screen.contains(QStringLiteral("wait")));
            return wrong;
        }
        // What leaving covers the whole screen with has no buttons, nor has the
        // dialog that says why it failed.
        if (screen.contains(QStringLiteral("leave")) && (problem || screen.contains(QStringLiteral("wait"))))
            return wrong;
        for (const QVariant &d : part(screen, "move").value(QStringLiteral("devices")).toList())
            check(QString::fromLatin1(S::MV::device) + QLatin1Char('.') + text(part(d.toMap(), "device"), "id"), 1, can(QString::fromLatin1(S::MV::device)) && !flag(d.toMap(), "me"));

        const QVariantMap files = part(screen, "files");
        const bool opened = files.contains(QStringLiteral("opened"));
        for (const QString &b : names) {
            // In a list of its own, on the tiles, or looked at below.
            if (is(b, {S::DC::actionsOff, S::HM::mute, S::MV::device, S::MV::keyCard, S::MV::earlierSheet, S::MV::earlierCard, S::FL::send}))
                continue;
            if (is(b, {S::HM::agree, S::HM::decline})) {
                // The dialog's two answers.
                if (b == QLatin1String(S::HM::agree) && has(b) && (page->objectName() != b || !able(page)))
                    wrong << QStringLiteral("%1 is not asked").arg(b);
            } else if (part(screen, "home").value(QStringLiteral("asks")).toBool()) {
                continue;
            } else if (screen.contains(QStringLiteral("leave"))) {
                if ((page->objectName() == b) != has(b) || (has(b) && able(page) != can(b)))
                    wrong << QStringLiteral("%1 is asked: %2").arg(b, page->objectName());
            } else if (is(b, {S::MV::cancel, S::CR::cancel, S::FL::close})) {
                // The pages have it always, and it can be pressed when it can.
                if (b == QLatin1String(S::FL::close) ? opened : true)
                    check(b, 1, can(b));
            } else if (is(b, {S::AD::code, S::JN::code, S::JI::code})) {
                // A code is typed before it can go.
                if (!p.all(b).isEmpty() && able(p.find(b)))
                    wrong << QStringLiteral("%1 goes on with nothing typed").arg(b);
                if (p.has(b) != (has(b) && text(part(screen, "joining"), "step") != QLatin1String("SEND")))
                    wrong << QStringLiteral("%1 is there: %2").arg(b).arg(p.has(b));
            } else if (b == QLatin1String(S::WH::update)) {
                // The store updates the app.
                check(b, 0, false);
            } else if (b == QLatin1String(S::FL::open)) {
                // A card stands for each of the files, also while none can be
                // pressed.
                check(b, opened ? 0 : files.value(QStringLiteral("came")).toList().size(), can(b));
            } else if (is(b, {S::FL::sendAgain, S::FL::drop})) {
                const QVariantList going = files.value(QStringLiteral("going")).toList();
                check(b, opened ? 0 : int(std::count_if(going.begin(), going.end(), [](const QVariant &g) { return g.toMap().contains(QStringLiteral("problem")); })), can(b));
            } else if (b == QLatin1String(S::SF::device)) {
                check(b, text(part(screen, "send"), "step") == QLatin1String("CHOOSE") ? part(screen, "send").value(QStringLiteral("devices")).toList().size() : 0, can(b));
            } else if (is(b, {S::MV::keySheet, S::SV::link, S::PS::paste})) {
                // They go on with what the person types, and nothing is typed.
                check(b, has(b) ? 1 : 0, false);
            } else if (is(b, {S::GC::keep, S::GC::drop, S::NT::notMe, S::NT::close, S::NT::answer, S::NT::erase, S::NT::gone, S::NT::move, S::NT::device, S::WH::trust})) {
                // Each device and each notice has its own.
                const QList<QQuickItem *> there = p.all(b);
                if (there.isEmpty() == has(b) || std::any_of(there.begin(), there.end(), able) != can(b))
                    wrong << QStringLiteral("%1 is there %2 times").arg(b).arg(there.size());
            } else {
                check(b, has(b) ? 1 : 0, can(b));
            }
        }
        if (screen.contains(QStringLiteral("move")))
            ways(p, screen, &wrong);
        return wrong;
    }

    // The ways to give a recovery key, and the one to add an earlier key, each
    // behind a button of its own.
    static void ways(Phone &p, const QVariantMap &screen, QStringList *wrong)
    {
        namespace S = Screen;
        const auto has = [&screen](const char *b) { return !Screens::button(screen, QString::fromLatin1(b)).isEmpty(); };
        const auto can = [&screen](const char *b) { return Screens::can(screen, QString::fromLatin1(b)); };
        // Whether it is there, and can be pressed.
        const auto stands = [&p](const char *b) {
            QQuickItem *const i = p.find(QString::fromLatin1(b));
            return QPair<bool, bool>(i != nullptr, Phone::able(i));
        };
        const auto both = [&](const char *sheet, const char *card) {
            if (stands("MV.other") != qMakePair(true, can(card)))
                *wrong << QStringLiteral("the other way can be chosen: %1").arg(!can(card));
            if (!can(card))
                return;
            p.press(QStringLiteral("MV.other"));
            if (stands(card) != qMakePair(true, false))
                *wrong << QStringLiteral("%1 is not there, or goes on with nothing typed").arg(QString::fromLatin1(card));
            if (stands(sheet).first)
                *wrong << QStringLiteral("%1 is there beside the other way").arg(QString::fromLatin1(sheet));
        };
        if (has(S::MV::keyCard))
            both(S::MV::keySheet, S::MV::keyCard);
        if (stands("MV.earlier") != qMakePair(has(S::MV::earlierSheet), can(S::MV::earlierSheet)))
            *wrong << QStringLiteral("an earlier key can be added: %1").arg(stands("MV.earlier").second);
        if (stands("MV.earlier").second) {
            p.press(QStringLiteral("MV.earlier"));
            if (stands(S::MV::earlierSheet) != qMakePair(true, false))
                *wrong << QStringLiteral("%1 is not there, or goes on with nothing typed").arg(QString::fromLatin1(S::MV::earlierSheet));
            both(S::MV::earlierSheet, S::MV::earlierCard);
        }
    }

private slots:
    void initTestCase()
    {
        // The words are those of the package.
        QVERIFY(m_english.load(QStringLiteral("cbb-en"), QCoreApplication::applicationDirPath() + QStringLiteral("/../translations")));
        QVERIFY(m_russian.load(QStringLiteral("cbb-ru"), QCoreApplication::applicationDirPath() + QStringLiteral("/../translations")));
        QVERIFY(QCoreApplication::installTranslator(&m_english));
    }

    void init()
    {
        newPhone();
        Phone::mistakes();
    }

    void cleanup()
    {
        // No page may have a mistake in its QML.
        const QStringList all = Phone::mistakes();
        QVERIFY2(all.isEmpty(), qPrintable(all.join(QLatin1Char('\n'))));
    }

    void examplesAreDrawn_data()
    {
        QTest::addColumn<QString>("file");
        QTest::addColumn<int>("least");
        QTest::addColumn<bool>("russian");
        const QList<QPair<const char *, int>> files{{"mv", 20}, {"ad", 20}, {"jn", 5}, {"ji", 5}, {"in", 5}, {"cr", 8}, {"lv", 8}, {"fl", 5},
                                                    {"sf", 5},  {"dc", 9},  {"ps", 9}, {"gc", 9}, {"nt", 12}, {"hm", 12}, {"wh", 12}, {"sv", 12}};
        for (const auto &f : files) {
            QTest::newRow(f.first) << QString::fromLatin1(f.first) << f.second << false;
            QTest::newRow(qPrintable(QLatin1String(f.first) + QStringLiteral(" in Russian"))) << QString::fromLatin1(f.first) << f.second << true;
        }
    }

    void examplesAreDrawn()
    {
        QFETCH(QString, file);
        QFETCH(int, least);
        QFETCH(bool, russian);
        if (russian)
            QCoreApplication::installTranslator(&m_russian);
        QLocale::setDefault(QLocale(russian ? QStringLiteral("ru") : QStringLiteral("en")));
        const QList<Example> all = examples(file);
        QVERIFY2(all.size() >= least, qPrintable(QStringLiteral("%1 screens").arg(all.size())));
        QStringList names;
        for (const Example &e : all)
            for (const QVariant &b : e.screen.value(QStringLiteral("buttons")).toList())
                if (!names.contains(text(b.toMap(), "name")))
                    names << text(b.toMap(), "name");
        Phone p(QSize(540, 960), false);
        // The details of the errors on in one language, and off in the other.
        p.app.setErrorDetails(!russian);
        QStringList wrong;
        for (int i = 0; i < all.size(); ++i) {
            const QString at = QStringLiteral("%1-%2").arg(file).arg(i + 1, 2, 10, QLatin1Char('0'));
            for (const QString &w : looked(p, all.at(i), names, at))
                wrong << at + QStringLiteral(": ") + w;
            QMetaObject::invokeMethod(p.stack(), "completeAnimation");
            p.back();
            while (p.stack()->property("depth").toInt() > 1) {
                QMetaObject::invokeMethod(p.stack(), "completeAnimation");
                QMetaObject::invokeMethod(p.stack(), "pop", Q_ARG(QVariant, QVariant()), Q_ARG(QVariant, QVariant()));
            }
            QMetaObject::invokeMethod(p.stack(), "completeAnimation");
        }
        QCoreApplication::removeTranslator(&m_russian);
        QLocale::setDefault(QLocale(QStringLiteral("en")));
        if (!wrong.isEmpty())
            QFAIL(qPrintable(QLatin1Char('\n') + wrong.join(QLatin1Char('\n'))));
    }
};

int main(int argc, char **argv)
{
    return testOnPhone(argc, argv, []() -> QObject * { return new SilicaTest; });
}

#include "tst_pages.moc"
