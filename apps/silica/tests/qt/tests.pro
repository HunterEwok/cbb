# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# The Aurora app's tests on the computer, with desktop Qt 5 (run.sh): lib is
# the app's code, units what needs no screen, bluetooth
# the phone as a keyboard, pages each example of the shared screens drawn by the
# app's QML on the stand-in for Silica (modules), and walks the whole app as a
# person goes through it.
TEMPLATE = subdirs
SUBDIRS = lib units bluetooth pages walks
units.depends = lib
bluetooth.depends = lib
pages.depends = lib
walks.depends = lib
