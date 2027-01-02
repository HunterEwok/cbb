#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# The tests of the Windows app on Linux, where Uno Platform draws its views:
#
#   CBB_NATIVE=target/debug sh apps/windows/test.sh [REPORT.xml [ARG...]]
#
# CBB_NATIVE is the folder with libcbb_ffi.so, the library the app links, and
# with cbb, the service that the tests start (cargo build -p cbb-ffi -p
# cbb-member). REPORT.xml gets the coverage in Cobertura's form. ARG goes to
# the test runner, such as --filter. It needs Microsoft's .NET 10 SDK (Ubuntu's
# package stops with NU1403), Xvfb and Noto fonts, and iproute2: two services
# find each other on the local network, and a container without one gets its own
# (tools/lan/lan.sh). On Windows, build.ps1 -Test runs them on WinUI.
set -eu

report=${1:-}
[ $# -eq 0 ] || shift
case $report in '' | /*) ;; *) report=$PWD/$report ;; esac
CBB_NATIVE=$(cd "${CBB_NATIVE:?the folder with libcbb_ffi.so and cbb}" && pwd)
export CBB_NATIVE
cd "$(dirname "$0")"
dotnet build Tests --nologo -v quiet
if [ -n "$report" ]; then
	set -- --coverage --coverage-output-format cobertura --coverage-output "$report" \
		--coverage-settings "$PWD/Tests/coverage.runsettings" "$@"
fi
exec sh ../../tools/lan/lan.sh xvfb-run -a -s "-screen 0 1200x900x24" Tests/bin/Debug/net10.0/Cbb.Tests --progress off "$@"
