// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// A phone with the whole app on it: its real C++ on an engine, and its real
// QML on the stand-in for Silica (../modules).
#pragma once

#include "app.h"

#include <QQuickItem>
#include <QQuickView>
#include <QScopedPointer>
#include <QStringList>
#include <QVariantMap>

#include <functional>

// Runs the test in a home folder of its own, which goes with it: nothing that
// the app writes or deletes lies in the home of who runs it.
int testOnPhone(int argc, char **argv, const std::function<QObject *()> &make);
// A phone that never ran the app: data and settings of its own, and a new key
// store.
void newPhone();

// What the key store of the tests (keystore.cpp) is like.
struct TestKeys
{
    // broken: it gives no key. failing: it answers neither a PIN nor a request
    // to erase.
    bool hardware = true, pin = false, broken = false, failing = false;
    QByteArray is;
    int triesLeft = 7;
    // Whether the login of the PIN is kept from running out now, and how many
    // times it was.
    bool kept = false;
    int timesKept = 0;
    void clear();
};
extern TestKeys testKeys;

// What the system shows of the app, as the stand-in tells it: the
// notifications.
class System : public QObject
{
    Q_OBJECT

public:
    QMap<int, QString> notes;
    Q_INVOKABLE int note() { return ++m_last; }
    Q_INVOKABLE void published(int id, const QString &body) { notes.insert(id, body); }
    Q_INVOKABLE void closed(int id) { notes.remove(id); }

private:
    int m_last = 0;
};

class Phone
{
public:
    // size: of the screen. Without qml only the stand-in's empty window.
    explicit Phone(const QSize &size = QSize(540, 960), bool qml = true);
    ~Phone();

    App app;
    System system;
    // The requests of the shared screens that went to the engine.
    QVariantList asked;
    int times(const char *request) const;
    QScopedPointer<QQuickView> view;

    QQuickItem *window() const { return view->rootObject(); }
    QObject *stack() const;
    // The page in front, and its file's name.
    QQuickItem *page() const;
    QString pageName() const;
    // The page stack stands still.
    bool settled();

    // The items that show under top with this name, in the order they lie;
    // without top, those of the page in front.
    QList<QQuickItem *> all(const QString &name, QQuickItem *top = nullptr) const;
    QQuickItem *find(const QString &name, QQuickItem *top = nullptr) const;
    bool has(const QString &name) const { return find(name) != nullptr; }
    // Every word that the page in front shows.
    QString words(QQuickItem *top = nullptr) const;
    bool sees(const QString &text) const { return words().contains(text); }

    // Saves a picture of the window.
    void picture(const QString &path) const;

    // Whether it can be pressed or typed in.
    static bool able(const QQuickItem *item);
    // A finger on the item: it scrolls there, and something else over it takes
    // the touch. false where it is not there or cannot be pressed.
    bool press(QQuickItem *item);
    bool press(const QString &name) { return press(find(name)); }
    bool hold(QQuickItem *item);
    // An item of the pull-down menu.
    bool menu(const QString &name);
    bool type(const QString &name, const QString &text);
    // An item of a ComboBox's menu, by its place.
    bool pick(const QString &name, int item);
    // The yes of the dialog in front, which has this name.
    bool yes(const QString &name);
    // The dialog in front: its answer, or the way back from a page.
    bool accept();
    void back();

    // Waits until it is so, for at most seconds.
    static bool until(const std::function<bool()> &so, int seconds = 5);

    // What QML said of a mistake in it, since the last call.
    static QStringList mistakes();
};

// The examples of the shared screens (screens/examples, docs/screens.md): each
// screen of a file once, as the library gives it.
struct Example
{
    QVariantMap screen;
    // The recovery key that it shows, where it shows one.
    QVariantMap key;
};
QList<Example> examples(const QString &file);
