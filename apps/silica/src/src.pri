# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# The app's code that is the same on every system, for the app
# (tools.cbb.aurora.pro) and its tests (tests/qt). What differs by system is
# src/platform.
CONFIG += c++11
QT += network dbus qml quick

INCLUDEPATH += $$PWD $$PWD/api $$PWD/../third_party/nanopb
# The engine API's messages (src/api, written by api/gen.sh from
# api/proto) are decoded with nanopb into memory it allocates.
DEFINES += PB_ENABLE_MALLOC

SOURCES += \
    $$PWD/app.cpp \
    $$PWD/blekeyboard.cpp \
    $$PWD/bugs.cpp \
    $$PWD/core.cpp \
    $$PWD/engine.cpp \
    $$PWD/errors.cpp \
    $$PWD/events.cpp \
    $$PWD/filedesk.cpp \
    $$PWD/filenames.cpp \
    $$PWD/flows.cpp \
    $$PWD/member.cpp \
    $$PWD/membership.cpp \
    $$PWD/messages.cpp \
    $$PWD/outbox.cpp \
    $$PWD/screens.cpp \
    $$PWD/text.cpp \
    $$PWD/words.cpp \
    $$PWD/platform/osinfo.cpp \
    $$PWD/api/names.c \
    $$files($$PWD/api/cbb/api/v1/*.pb.c) \
    $$PWD/../third_party/nanopb/pb_common.c \
    $$PWD/../third_party/nanopb/pb_decode.c \
    $$PWD/../third_party/nanopb/pb_encode.c
HEADERS += \
    $$PWD/app.h \
    $$PWD/blekeyboard.h \
    $$PWD/boardorder.h \
    $$PWD/bugs.h \
    $$PWD/core.h \
    $$PWD/engine.h \
    $$PWD/errors.h \
    $$PWD/events.h \
    $$PWD/filedesk.h \
    $$PWD/filenames.h \
    $$PWD/flows.h \
    $$PWD/imagefit.h \
    $$PWD/member.h \
    $$PWD/membership.h \
    $$PWD/messages.h \
    $$PWD/names.h \
    $$PWD/outbox.h \
    $$PWD/ownerseal.h \
    $$PWD/pinrule.h \
    $$PWD/screennames.h \
    $$PWD/screens.h \
    $$PWD/text.h \
    $$PWD/words.h \
    $$PWD/platform/keystore.h \
    $$PWD/platform/osinfo.h \
    $$PWD/platform/shell.h \
    $$files($$PWD/api/cbb/api/v1/*.pb.h) \
    $$PWD/../third_party/nanopb/pb.h \
    $$PWD/../third_party/nanopb/pb_common.h \
    $$PWD/../third_party/nanopb/pb_decode.h \
    $$PWD/../third_party/nanopb/pb_encode.h
