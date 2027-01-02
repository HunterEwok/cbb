// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "screens.h"

#include "messages.h"
#include "screennames.h"
#include "words.h"

#include <cbb_screens.h>

namespace {

const char *const names[] = {
    Screen::MV::name, Screen::CR::name, Screen::LV::name, Screen::JN::name, Screen::JI::name, Screen::AD::name,
    Screen::IN::name, Screen::FL::name, Screen::SF::name, Screen::DC::name, Screen::PS::name, Screen::GC::name,
    Screen::NT::name, Screen::HM::name, Screen::WH::name, Screen::SV::name,
};

const QString nameKey = QStringLiteral("name");
const QString screenKey = QStringLiteral("screen");
const QString problemKey = QStringLiteral("problem");

// What a screen shows as not done, by the number of the files that did not go;
// 0 has why its last step did not work.
typedef QMap<qulonglong, QVariantMap> Problems;

Problems problems(const QVariantMap &screen)
{
    Problems all;
    const QVariantList going = screen.value(QStringLiteral("files")).toMap().value(QStringLiteral("going")).toList();
    for (const QVariant &g : going)
        all.insert(g.toMap().value(QStringLiteral("number")).toULongLong(), g.toMap().value(problemKey).toMap());
    all.insert(0, screen.value(problemKey).toMap());
    for (Problems::iterator p = all.begin(); p != all.end();)
        p = p->isEmpty() ? all.erase(p) : p + 1;
    return all;
}

} // namespace

Screens::Screens(const Send &send, QObject *parent) : QQmlPropertyMap(this, parent), m_send(send), m_logic(cbb_screens_new())
{
    // A page that asks for a screen before it opens hears of it only so.
    for (const char *name : names)
        insert(QString::fromLatin1(name), QVariant());
}

Screens::~Screens()
{
    cbb_screens_free(m_logic);
}

QVariantMap Screens::screen(const QString &name) const
{
    return m_open.value(name);
}

QVariantMap Screens::content(const QString &name, const char *kind) const
{
    return screen(name).value(QString::fromLatin1(kind)).toMap();
}

QVariantMap Screens::button(const QVariantMap &screen, const QString &name)
{
    for (const QVariant &b : screen.value(QStringLiteral("buttons")).toList()) {
        if (b.toMap().value(nameKey).toString() == name)
            return b.toMap();
    }
    return QVariantMap();
}

bool Screens::can(const QVariantMap &screen, const QString &name)
{
    return button(screen, name).value(QStringLiteral("can")).toBool();
}

void Screens::open(const QVariantMap &open, const Done &done)
{
    const QString name = open.value(screenKey).toString();
    m_open.remove(name);
    m_refusals.remove(name);
    m_pages.remove(name);
    m_opening.insert(name);
    show(name);
    gives(QVariantMap{{QStringLiteral("open"), open}}, [this, name, done]() {
        m_opening.remove(name);
        if (done)
            done();
    });
}

void Screens::pressed(const QString &button, const QString &on, const QVariantMap &given, const Done &done)
{
    const QVariantMap b = Screens::button(screen(on), button);
    if (!b.value(QStringLiteral("can")).toBool()) {
        if (done)
            done();
        return;
    }
    if (m_refusals.remove(on))
        show(on);
    if (!b.value(QStringLiteral("confirm")).toBool() || !confirming)
        return logicPress(button, on, given, done);
    confirming(
        button, [this, button, on, given, done](const Done &worked) {
            logicPress(button, on, given, [done, worked]() {
                worked();
                if (done)
                    done();
            });
        },
        [this, button, on, done](const Failure &why) {
            Errors::log(QStringLiteral("%1 was not confirmed: %2").arg(button, why.details));
            m_refusals.insert(on, why);
            show(on);
            if (refused)
                refused(on, why);
            if (done)
                done();
        });
}

void Screens::logicPress(const QString &button, const QString &on, const QVariantMap &given, const Done &done)
{
    const QVariantMap shown = screen(on);
    if (shown.isEmpty()) {
        if (done)
            done();
        return;
    }
    QVariantMap press = given;
    press.insert(screenKey, on);
    press.insert(QStringLiteral("version"), shown.value(QStringLiteral("version")));
    press.insert(QStringLiteral("button"), button);
    gives(QVariantMap{{QStringLiteral("press"), press}}, done);
}

void Screens::closed(const QString &name, const Done &done)
{
    m_open.remove(name);
    m_refusals.remove(name);
    m_pages.remove(name);
    show(name);
    gives(QVariantMap{{QStringLiteral("close"), QVariantMap{{screenKey, name}}}}, done);
}

void Screens::event(const QVariantMap &event)
{
    for (const char *kind : {"process", "stateChanged", "clipFilesArrived", "clipFilesMoving"}) {
        if (event.contains(QString::fromLatin1(kind)))
            return gives(QVariantMap{{QStringLiteral("event"), event}}, Done());
    }
}

void Screens::engineGone()
{
    gives(QVariantMap{{QStringLiteral("engineGone"), QVariantMap()}}, Done());
}

void Screens::engineBack()
{
    gives(QVariantMap{{QStringLiteral("engineBack"), QVariantMap()}}, Done());
}

void Screens::came(const QVariantMap &open, QObject *page)
{
    this->open(open);
    m_pages.insert(open.value(screenKey).toString(), page);
}

void Screens::went(const QString &name, QObject *page)
{
    if (m_pages.value(name) == page)
        closed(name, Done());
}

void Screens::gives(const QVariantMap &input, const Done &done)
{
    sends(given(input), 0, done);
}

// The requests go one after another: the next once the engine answered all
// that followed from the one before.
void Screens::sends(const QVariantList &requests, int from, const Done &done)
{
    if (from >= requests.size()) {
        if (done)
            done();
        return;
    }
    const QVariantMap request = requests.at(from).toMap();
    m_send(request, [this, requests, from, done, request](const QVariantMap &answered) {
        QVariantMap answer = answered;
        // The engine counts its own.
        answer.insert(QStringLiteral("id"), request.value(QStringLiteral("id")));
        gives(QVariantMap{{QStringLiteral("answer"), answer}}, [this, requests, from, done]() { sends(requests, from + 1, done); });
    });
}

QVariantMap Screens::take(const QVariantMap &input)
{
    QString problem;
    QByteArray in = Api::writeBytes<cbb_api_v1_ScreenInput>(cbb_api_v1_ScreenInput_fields, input, &problem);
    QVariantMap output;
    if (problem.isEmpty()) {
        size_t len = 0;
        // The library overwrites the input.
        uint8_t *out = cbb_screens_take(m_logic, reinterpret_cast<uint8_t *>(in.data()), size_t(in.size()), &len);
        QByteArray read = QByteArray::fromRawData(reinterpret_cast<const char *>(out), int(len));
        output = Api::readBytes<cbb_api_v1_ScreenOutput>(cbb_api_v1_ScreenOutput_fields, read, &problem);
        cbb_screens_done(out, len);
    }
    if (!problem.isEmpty())
        output = QVariantMap{{QStringLiteral("bug"), QVariantMap{{QStringLiteral("code"), QStringLiteral("screens/bytes")},
                                                                 {QStringLiteral("kind"), QStringLiteral("BUG")},
                                                                 {QStringLiteral("message"), QStringLiteral("The screens' bytes do not read.")},
                                                                 {QStringLiteral("details"), problem}}}};
    return output;
}

QVariantList Screens::given(const QVariantMap &input)
{
    const QVariantMap output = take(input);
    if (output.contains(QStringLiteral("bug"))) {
        const Failure why = Words::failure(output.value(QStringLiteral("bug")).toMap(), QStringLiteral("the screens"));
        Errors::log(why.details);
        const QStringList were = m_open.keys();
        m_open.clear();
        m_refusals.clear();
        m_pages.clear();
        ++m_defects;
        for (const QString &name : were)
            show(name);
        if (broke)
            broke(why);
    }
    for (const QVariant &s : output.value(QStringLiteral("screens")).toList()) {
        const QVariantMap screen = s.toMap();
        const QString name = screen.value(nameKey).toString();
        const Problems known = problems(m_open.value(name)), all = problems(screen);
        for (Problems::const_iterator p = all.constBegin(); p != all.constEnd(); ++p) {
            if (known.value(p.key()) != *p)
                Errors::log(Words::failure(*p, name).details);
        }
        m_open.insert(name, screen);
        show(name);
        if (changed)
            changed(screen);
        // The person pressed it already, by what they gave before.
        const QString now = screen.value(QStringLiteral("now")).toString();
        if (!now.isEmpty())
            press(now, name, QVariantMap());
    }
    return output.value(QStringLiteral("requests")).toList();
}

void Screens::show(const QString &name)
{
    QVariantMap screen = m_open.value(name);
    if (screen.isEmpty()) {
        insert(name, QVariant());
        return;
    }
    const QHash<QString, Failure>::const_iterator unconfirmed = m_refusals.constFind(name);
    screen.insert(QStringLiteral("said"), unconfirmed != m_refusals.constEnd() ? Errors::said(*unconfirmed) : said ? said(screen) : QString());
    insert(name, screen);
}
