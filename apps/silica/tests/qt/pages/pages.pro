# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
TEMPLATE = app
TARGET = pages
include(../common.pri)
DEFINES += CBB_ROOT=\\\"$$clean_path($$PWD/../../../../..)\\\"
HEADERS += phone.h
SOURCES += phone.cpp keystore.cpp tst_pages.cpp
