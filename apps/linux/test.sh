#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# The tests of the Linux app, as the app is installed and with the engine in
# it, under a display and a session bus of their own:
#
#   sh apps/linux/test.sh [--coverage REPORT.json] [NAME...]
#
# CBB_BIN is the service that the tests start, or else the one that
# cargo build makes in target/debug. REPORT.json gets the coverage in
# llvm-cov's form (cargo-llvm-cov), and REPORT.info beside it in LCOV's. NAME picks tests by a part of their name.
# It needs GTK 4.14, libadwaita 1.5, GStreamer's base and good plugins, Xvfb,
# dbus-run-session, Noto fonts and iproute2: the app and a service find each
# other on the local network, and a container without one gets its own
# (tools/lan/lan.sh).
set -eu

report=
if [ "${1:-}" = --coverage ]; then
	report=${2:?a file for the report}
	shift 2
fi
case $report in '' | /*) ;; *) report=$PWD/$report ;; esac
cd "$(dirname "$0")"
if [ -n "$report" ]; then
	env=$(cargo llvm-cov show-env --sh)
	eval "$env"
	# The views are desk's, and this app's tests draw them.
	export __CARGO_LLVM_COV_RUSTC_WRAPPER_CRATE_NAMES="$__CARGO_LLVM_COV_RUSTC_WRAPPER_CRATE_NAMES,cbb_desk"
	cargo llvm-cov clean --workspace
fi

# The tests play the desktop's portals themselves, so GTK's dialogs are its
# own, and the processor draws, as no runner has a graphics card.
export GDK_BACKEND=x11 GDK_DEBUG=no-portals GSK_RENDERER=cairo LANG=C.UTF-8
unset CBB_LANG || true
# The person's own programs and choices stay out of it: the browser here only
# writes down the link it gets.
own=$(mktemp -d)
trap 'rm -rf "$own"' EXIT
export XDG_DATA_HOME="$own/data" XDG_CONFIG_HOME="$own/config" CBB_TEST_BROWSER="$own/opened"
mkdir -p "$XDG_DATA_HOME/applications" "$XDG_CONFIG_HOME"
cat >"$own/browser" <<'EOF'
#!/bin/sh
echo "$1" >>"$CBB_TEST_BROWSER"
EOF
chmod +x "$own/browser"
cat >"$XDG_DATA_HOME/applications/browser.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Browser
Exec=$own/browser %u
MimeType=x-scheme-handler/https;
EOF
printf '[Default Applications]\nx-scheme-handler/https=browser.desktop\n' >"$XDG_CONFIG_HOME/mimeapps.list"
under() {
	sh ../../tools/lan/lan.sh xvfb-run -a -s "-screen 0 1280x1024x24" dbus-run-session -- "$@"
}
cargo test --locked --no-run
cargo test --locked --features inside --no-run
under cargo test --locked --lib -- "$@"
under cargo test --locked --features inside -- "$@"

if [ -n "$report" ]; then
	cargo llvm-cov report --json --output-path "$report"
	cargo llvm-cov report --lcov --output-path "${report%.json}.info"
fi
