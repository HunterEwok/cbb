# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
TEMPLATE = app
TARGET = units
include(../common.pri)
SOURCES += tst_silica.cpp ../../../src/platform/keystore_file.cpp
