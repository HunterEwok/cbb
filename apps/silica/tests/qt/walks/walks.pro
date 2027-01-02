# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
TEMPLATE = app
TARGET = walks
include(../common.pri)
DEFINES += CBB_ROOT=\\\"$$clean_path($$PWD/../../../../..)\\\"
INCLUDEPATH += ../pages
HEADERS += ../pages/phone.h
SOURCES += ../pages/phone.cpp ../pages/keystore.cpp tst_walks.cpp
