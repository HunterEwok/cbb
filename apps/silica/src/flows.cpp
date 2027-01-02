// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "flows.h"

#include "screennames.h"
#include "text.h"
#include "words.h"

namespace {

const QString screenKey = QStringLiteral("screen");
const QString codeKey = QStringLiteral("code");
const QString requestKey = QStringLiteral("request");
const QString stepKey = QStringLiteral("step");
const QString problemKey = QStringLiteral("problem");

bool is(const QString &name, const char *screen)
{
    return name == QLatin1String(screen);
}

bool isServerLink(const QString &text)
{
    return text.startsWith(QLatin1String("cbb://server?"), Qt::CaseInsensitive);
}

// The screen that takes the code of a link that the system opens in the app
// (docs/scenario.md, ST7): that of a new device AD, that of a main device JN,
// an invitation JI; none for another link.
QString joiningScreen(const QString &link)
{
    if (link.startsWith(QLatin1String("cbb://joiner?"), Qt::CaseInsensitive) || link.startsWith(QLatin1String("cbb://watch?"), Qt::CaseInsensitive))
        return QString::fromLatin1(Screen::AD::name);
    if (link.startsWith(QLatin1String("cbb://pair?"), Qt::CaseInsensitive))
        return QString::fromLatin1(Screen::JN::name);
    return link.startsWith(QLatin1String("cbb://join#"), Qt::CaseInsensitive) ? QString::fromLatin1(Screen::JI::name) : QString();
}

// The button that takes the code of such a screen.
QString codeButton(const QString &screen)
{
    return QString::fromLatin1(is(screen, Screen::AD::name) ? Screen::AD::code : is(screen, Screen::JI::name) ? Screen::JI::code : Screen::JN::code);
}

QVariantMap cardWith(const QString &pin)
{
    return QVariantMap{{QStringLiteral("card"), QVariantMap{{QStringLiteral("pin"), pin}}}};
}

} // namespace

Flows::Flows(Screens *screens, const Host &host, QObject *parent) : QObject(parent), m_screens(screens), m_host(host) {}

void Flows::setHome(bool on)
{
    if (on == m_home)
        return;
    m_home = on;
    emit changed();
}

void Flows::setBusy(bool on)
{
    m_busy = on;
    emit changed();
}

bool Flows::stepIs(const char *screen, const char *kind, const char *step) const
{
    return m_screens->content(QString::fromLatin1(screen), kind).value(stepKey).toString() == QLatin1String(step);
}

void Flows::pressing(const QString &button, const QString &on, const QVariantMap &given, const Screens::Done &then)
{
    setBusy(true);
    m_host.say(QString());
    m_screens->pressed(button, on, given, [this, then]() {
        setBusy(false);
        then();
    });
}

// A device that joins.

void Flows::join(const QString &screen, const QString &code, const QString &request)
{
    const bool open = m_joins.value(screenKey).toString() == screen && m_screens->isOpen(screen);
    m_joins = QVariantMap{{screenKey, screen}, {codeKey, code}, {requestKey, request}};
    if (is(screen, Screen::AD::name) || is(screen, Screen::IN::name))
        m_highlightAdd = false;
    emit changed();
    if (open)
        return giveCode(); // a link, while the screen is open
    m_host.say(QString());
    if (!is(screen, Screen::AD::name) || m_host.inGroup())
        return openJoining();
    makeGroup([this](bool made) {
        if (made)
            return openJoining();
        m_joins.clear();
        emit changed();
    });
}

void Flows::openJoining()
{
    m_screens->open(
        QVariantMap{{screenKey, m_joins.value(screenKey)},
                    {requestKey, m_joins.value(requestKey)},
                    {QStringLiteral("camera"), m_host.camera() ? QStringLiteral("FIRST") : QStringLiteral("CAMERA_UNSPECIFIED")}},
        [this]() { giveCode(); });
}

// Hands the code of a link to the open screen.
void Flows::giveCode()
{
    const QString code = m_joins.value(codeKey).toString();
    const QString screen = m_joins.value(screenKey).toString();
    if (!code.isEmpty())
        m_screens->press(codeButton(screen), screen, QVariantMap{{codeKey, code}});
}

// The device is in the group: this phone, or one that it let in.
void Flows::joiningDone(const QVariantMap &screen)
{
    const QString name = screen.value(QStringLiteral("name")).toString();
    const QString device = screen.value(QStringLiteral("joining")).toMap().value(QStringLiteral("name")).toString();
    const bool here = is(name, Screen::JN::name) || is(name, Screen::JI::name);
    if (here) {
        m_host.joined();
    } else {
        ++m_added;
        m_host.refresh();
    }
    m_joins.clear();
    if (here)
        m_home = true;
    m_screens->closed(name, [this]() { m_joiningEnds = false; });
    if (is(name, Screen::JI::name))
        m_host.say(Text::of("invitation_joined"));
    else if (!here)
        m_host.say(is(name, Screen::AD::name) && !device.isEmpty() ? Text::of("event_added", {device}) : Text::of("invite_admitted"));
    emit changed();
}

void Flows::leaveJoining()
{
    if (m_joins.isEmpty())
        return;
    const QString screen = m_joins.value(screenKey).toString();
    m_joins.clear();
    m_screens->close(screen);
    if (m_host.inGroup())
        m_home = true;
    emit changed();
}

void Flows::joinLinked()
{
    const QVariantMap it = m_linked;
    m_linked.clear();
    emit changed();
    if (!it.isEmpty())
        join(it.value(screenKey).toString(), it.value(codeKey).toString());
}

void Flows::dropLinked()
{
    m_linked.clear();
    emit changed();
}

void Flows::open(const QString &link)
{
    const QString text = link.trimmed();
    if (isServerLink(text)) {
        if (!m_host.inGroup())
            return m_host.say(Text::of("link_server_open"));
        m_server = true;
        m_serverLink = text;
        emit changed();
        return;
    }
    const QString screen = joiningScreen(text);
    if (screen.isEmpty())
        return Errors::log(QStringLiteral("a link this app does not open: ") + text.section(QLatin1Char('?'), 0, 0).section(QLatin1Char('#'), 0, 0));
    const bool adds = is(screen, Screen::AD::name);
    if (adds && m_host.inGroup() && !m_host.admin())
        return m_host.say(Text::of("join_on_main"));
    if (!adds && m_home)
        return m_host.say(Text::of("invitation_has_group"));
    if (m_home || adds || !m_joins.isEmpty())
        return join(screen, text); // there is nothing to read first
    m_linked = QVariantMap{{screenKey, screen}, {codeKey, text}};
    emit changed();
}

void Flows::openServer()
{
    m_server = true;
    m_serverLink.clear();
    emit changed();
}

void Flows::leaveServer()
{
    m_server = false;
    m_serverLink.clear();
    emit changed();
}

// Making a group.

void Flows::createGroup()
{
    if (m_host.inGroup() || m_creates || m_busy)
        return;
    m_host.say(QString());
    makeGroup([this](bool made) {
        if (!made)
            return;
        m_home = true;
        m_highlightAdd = true;
        emit changed();
    });
}

// Opens CR; then runs once the phone is in the group that it made and the
// person is done with the recovery key, or once there is no group.
void Flows::makeGroup(const std::function<void(bool)> &then)
{
    m_made = then;
    m_creates = true;
    emit changed();
    m_screens->open(QVariantMap{{screenKey, QString::fromLatin1(Screen::CR::name)}});
}

void Flows::changedCreate(const QVariantMap &screen)
{
    const QVariantMap create = screen.value(QStringLiteral("create")).toMap();
    const QString step = create.value(stepKey).toString();
    if (create.contains(QStringLiteral("key")))
        m_newKey = create.value(QStringLiteral("key")).toMap();
    emit changed();
    if (step == QLatin1String("DONE") && m_made) {
        m_host.joined();
        if (!m_seals)
            createEnded(true, Failure());
    } else if (step == QLatin1String("OVER")) {
        const QVariantMap problem = screen.value(problemKey).toMap();
        createEnded(false, problem.isEmpty() ? Failure{Text::of("error_broken"), QStringLiteral("create: the group was not made")}
                                             : Words::failure(problem, QString::fromLatin1(Screen::CR::name)));
    }
}

// The screen goes, and with it the recovery key. why says what kept the group
// from being made; nothing when the person left.
void Flows::createEnded(bool made, const Failure &why)
{
    if (!m_made)
        return;
    const std::function<void(bool)> then = m_made;
    m_made = nullptr;
    m_creates = false;
    m_newKey.clear();
    emit changed();
    m_screens->closed(QString::fromLatin1(Screen::CR::name), [this, made, why, then]() {
        if (!why.isNull())
            m_host.fail(why);
        then(made);
    });
}

void Flows::leaveCreate()
{
    createEnded(stepIs(Screen::CR::name, "create", "DONE"), Failure());
}

void Flows::newKeyDone(bool kept)
{
    if (m_busy)
        return;
    if (stepIs(Screen::CR::name, "create", "DONE"))
        return createEnded(true, Failure());
    pressing(QString::fromLatin1(kept ? Screen::CR::keySaved : Screen::CR::keySkip), QString::fromLatin1(Screen::CR::name), QVariantMap(), []() {});
}

void Flows::sealNewKey(const QString &pin)
{
    if (m_busy)
        return;
    m_seals = true;
    pressing(QString::fromLatin1(Screen::CR::keyCard), QString::fromLatin1(Screen::CR::name), cardWith(pin), [this]() {
        m_seals = false;
        const bool done = stepIs(Screen::CR::name, "create", "DONE");
        if (done)
            m_host.say(Text::of("yubikey_sealed"));
        emit sealed(done);
    });
}

// Moving the group here.

void Flows::openMove()
{
    if (m_moves)
        return;
    m_host.say(QString());
    m_movedKey.clear();
    m_moves = true;
    m_moved = m_restored = false;
    emit changed();
    m_screens->open(QVariantMap{{screenKey, QString::fromLatin1(Screen::MV::name)}});
}

void Flows::changedMove(const QVariantMap &screen)
{
    const QVariantMap move = screen.value(QStringLiteral("move")).toMap();
    const QString step = move.value(stepKey).toString();
    if (move.contains(QStringLiteral("key")))
        m_movedKey = move.value(QStringLiteral("key")).toMap();
    else if (step != QLatin1String("DONE") && step != QLatin1String("NEW_KEY"))
        m_movedKey.clear();
    emit changed();
    if (step != QLatin1String("DONE") || m_moved)
        return;
    m_moved = true;
    m_restored = move.value(QStringLiteral("restores")).toBool();
    if (m_restored)
        m_host.joined();
    else
        m_host.refresh();
    // Written to a YubiKey, and the person may save the sheet yet.
    if (m_movedKey.isEmpty())
        moveEnded();
}

void Flows::movedKeyDone(bool kept)
{
    if (m_busy)
        return;
    const auto ended = [this]() {
        if (!stepIs(Screen::MV::name, "move", "DONE"))
            return;
        m_movedKey.clear();
        moveEnded();
    };
    if (!stepIs(Screen::MV::name, "move", "NEW_KEY"))
        return ended();
    pressing(QString::fromLatin1(kept ? Screen::MV::newKeySaved : Screen::MV::newKeySkip), QString::fromLatin1(Screen::MV::name), QVariantMap(), ended);
}

void Flows::sealMovedKey(const QString &pin)
{
    if (m_busy)
        return;
    pressing(QString::fromLatin1(Screen::MV::newKeyCard), QString::fromLatin1(Screen::MV::name), cardWith(pin), [this]() {
        const bool done = stepIs(Screen::MV::name, "move", "DONE");
        if (done)
            m_host.say(Text::of("yubikey_sealed"));
        emit sealed(done);
    });
}

// The group is on this phone, and the person is done with the new key.
void Flows::moveEnded()
{
    if (!m_moves)
        return;
    m_moves = false;
    m_home = true;
    emit changed();
    m_host.refresh();
    m_host.say(Text::of(m_restored ? "group_restored_device" : "device_groups_main"));
    m_screens->close(QString::fromLatin1(Screen::MV::name));
}

void Flows::leaveMove()
{
    m_moves = false;
    m_movedKey.clear();
    emit changed();
    m_screens->close(QString::fromLatin1(Screen::MV::name));
}

// Leaving the group.

QString Flows::leaveButton() const
{
    const QVariantList buttons = m_screens->screen(QString::fromLatin1(Screen::LV::name)).value(QStringLiteral("buttons")).toList();
    return buttons.isEmpty() ? QString() : buttons.first().toMap().value(QStringLiteral("name")).toString();
}

void Flows::askToLeave()
{
    m_host.say(QString());
    m_screens->open(QVariantMap{{screenKey, QString::fromLatin1(Screen::LV::name)}}, [this]() {
        // A defect of the logic leaves no screen, and the app says so.
        if (leaveButton().isEmpty())
            return;
        m_leaves = QStringLiteral("asks");
        emit changed();
    });
}

void Flows::leave(const QString &button)
{
    if (m_busy)
        return;
    m_leaves.clear();
    setBusy(true);
    const QString name = QString::fromLatin1(Screen::LV::name);
    m_screens->pressed(button, name, QVariantMap(), [this, name]() {
        setBusy(false);
        const QVariantMap now = m_screens->screen(name);
        if (now.isEmpty() || m_leaving)
            return;
        if (now.contains(problemKey) || m_screens->unconfirmed(name))
            m_leaves = QStringLiteral("failed");
        else if (Screens::can(now, leaveButton()))
            m_leaves = QStringLiteral("asks");
        emit changed();
    });
}

void Flows::leaveAtOnce()
{
    m_host.say(QString());
    m_screens->open(QVariantMap{{screenKey, QString::fromLatin1(Screen::LV::name)}}, [this]() { leave(QString::fromLatin1(Screen::LV::leave)); });
}

void Flows::leaveAsked()
{
    m_leaves.clear();
    emit changed();
    m_screens->close(QString::fromLatin1(Screen::LV::name));
}

void Flows::changedLeave(const QVariantMap &screen)
{
    const QString step = screen.value(QStringLiteral("leave")).toMap().value(stepKey).toString();
    const auto over = [this]() {
        m_leaving = false;
        m_covering.clear();
        emit changed();
        m_screens->close(QString::fromLatin1(Screen::LV::name));
    };
    if (step == QLatin1String("LEFT")) {
        if (m_leaving)
            return;
        m_leaving = true;
        // The engine erased the group here.
        m_host.left([this, over]() {
            m_home = false;
            over();
        });
    } else if (step == QLatin1String("CLOSED")) {
        if (m_leaving)
            return;
        m_leaving = true;
        m_host.refresh();
        m_host.say(Text::of("group_closed_done"));
        over();
    } else {
        const QString what = screen.value(QStringLiteral("wait")).toMap().value(QStringLiteral("what")).toString();
        if (what == QLatin1String("LEAVES"))
            m_covering = Text::of("leaving_now");
        else if (what == QLatin1String("CLOSES"))
            m_covering = Text::of("closing_now");
        else if (what.isEmpty())
            m_covering.clear();
        emit changed();
    }
}

// The screens of the shared logic.

void Flows::screenChanged(const QVariantMap &screen)
{
    const QString name = screen.value(QStringLiteral("name")).toString();
    if (is(name, Screen::MV::name))
        return changedMove(screen);
    if (is(name, Screen::CR::name))
        return changedCreate(screen);
    if (is(name, Screen::LV::name))
        return changedLeave(screen);
    if (m_joins.value(screenKey).toString() != name)
        return;
    const QString step = screen.value(QStringLiteral("joining")).toMap().value(stepKey).toString();
    if (step == QLatin1String("DONE") && !m_joiningEnds) {
        m_joiningEnds = true;
        joiningDone(screen);
    } else if (step == QLatin1String("CLOSED")) {
        leaveJoining();
    }
}

void Flows::refused(const QString &screen, const Failure &why)
{
    if (is(screen, Screen::CR::name))
        createEnded(false, why);
}

void Flows::broke(const Failure &why)
{
    m_joins.clear();
    m_server = false;
    m_serverLink.clear();
    m_covering.clear();
    m_leaves.clear();
    m_moves = false;
    m_movedKey.clear();
    emit changed();
    createEnded(false, why);
}
