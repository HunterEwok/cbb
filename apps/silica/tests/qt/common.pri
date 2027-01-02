# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
CONFIG += c++11 debug warn_on
CONFIG -= app_bundle
QT += network dbus qml quick testlib
# The tests look into the app.
QMAKE_CXXFLAGS += -Werror -fno-access-control
INCLUDEPATH += \
    $$PWD/../../src \
    $$PWD/../../src/api \
    $$PWD/../../third_party/nanopb \
    $$PWD/../../../../ffi/include \
    $$PWD/../../../../screens/include
DEFINES += PB_ENABLE_MALLOC CBB_VERSION=\\\"0.0.0\\\" CBB_APP_NAME=\\\"aurora\\\"
coverage {
    # The engine calls back on threads of its own, which count at once.
    QMAKE_CXXFLAGS += --coverage -fprofile-update=atomic
    QMAKE_LFLAGS += --coverage
}
!equals(TARGET, silica) {
    LIBS += -L$$OUT_PWD/../lib -lsilica $$CBB_FFI_LIB -ldl -lpthread -lm
    PRE_TARGETDEPS += $$OUT_PWD/../lib/libsilica.a $$CBB_FFI_LIB
}
