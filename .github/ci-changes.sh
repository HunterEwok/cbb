#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Which parts of the repository a pull request changes, so CI runs only the
# jobs that build or test them. Usage: ci-changes.sh BASE HEAD, with BASE the
# commit of main the pull request was compared with; it prints name=true or
# name=false for each part, for $GITHUB_OUTPUT.
#
# A pull request is up to date with main before it merges, so a job that does
# not run has nothing new to test: every file it reads is main's, which ran it
# when they changed. A part therefore lists every path its jobs read. A path
# that no part names runs everything, as do this script, the workflow and the
# files every part reads.
set -eu

base=$1
head=$2

core=false     # the Go service: cmd, internal, packaging, the e2e scripts
tools=false    # Go tools under tools/, tested by the test job
rust=false     # cbb in Rust, the core and the firmware
ios=false      # the Swift kit, the iPhone and Watch apps
iosapp=false   # the iPhone and Watch apps' build and UI tests, which read no Go
padkeys=false  # the arrow keys on the iPad: their test runs twenty times
macos=false    # the Mac app, which shares the iPhone app's theme
desktop=false  # the tray app
winapp=false   # the Windows app
linuxapp=false # the Linux app
android=false  # the Kotlin kit, the Android and Wear OS apps, the F-Droid build
zxnext=false   # the ZX Spectrum Next dot command
silica=false   # the app for Aurora OS and Sailfish OS
harmony=false  # the HarmonyOS app (its native module and the core it links)
design=false   # the design tokens and the icon, which every app and the site use
site=false     # the website and the documentation it publishes
all=false

files=$(git diff --name-only "$base...$head")
for f in $files; do
	case $f in
	.github/workflows/ci.yml | .github/actions/* | .github/ci-changes.sh | .github/differential.sh | go.mod | go.sum | testdata/*) all=true ;;
	packaging/zxnext/*) zxnext=true ;; # the Next's files for the site, not the members' packages
	packaging/flatpak/*) linuxapp=true ;; # its job builds and tries the Flatpak
	packaging/macos/*) core=true; macos=true ;; # the Mac app's job tests the .pkg
	packaging/build.sh | packaging/mips.sh | packaging/notices.sh) core=true; rust=true ;; # cbb in Rust, built for the release
	cmd/* | internal/* | packaging/* | tools/e2e/*) core=true ;;
	tools/tokens/* | tools/icon/* | apps/design/*) design=true; tools=true ;;
	tools/site/*) site=true; tools=true ;;
	tools/sbom/*) core=true; tools=true ;; # the packaging job and the Android job run it
	tools/size/*) rust=true; tools=true ;; # the esp32 job measures the core with it
	tools/mobsf/*) android=true; tools=true ;; # the mobsf job runs it
	tools/*) tools=true ;;
	# The Rust core's rules, which the phone kits and the Aurora app link.
	core/*) rust=true; ios=true; android=true; silica=true; harmony=true ;;
	# What the Linux app and the console show and do.
	desk/*) rust=true; linuxapp=true ;;
	console/*) rust=true ;; # the app for the terminal, a part of cbb
	ffi/* | Cargo.toml | Cargo.lock) rust=true; ios=true; android=true; silica=true; harmony=true ;;
	# The shared logic of the screens, which the apps link.
	screens/*) rust=true; ios=true; macos=true; android=true; silica=true; harmony=true ;;
	# The computers' cbb, which the kits' interop tests run as the computer.
	member/*) rust=true; ios=true; android=true; harmony=true ;;
	esp32/* | .cargo/* | deny.toml | rustfmt.toml) rust=true ;;
	apps/ios/*) ios=true; macos=true ;;
	apps/macos/*) macos=true ;;
	apps/desktop/*) desktop=true ;;
	apps/windows/*) winapp=true ;;
	apps/linux/*) linuxapp=true ;;
	apps/android/*) android=true ;;
	apps/zxnext/*) zxnext=true ;;
	apps/silica/*) silica=true; tools=true ;; # a Go test reads its texts and its QML
	apps/harmony/*) harmony=true ;;
	site/* | docs/* | *.md | LICENSE) site=true ;;
	.github/*.sh | .github/*.ps1) all=true ;; # the scripts ci.yml's jobs run
	.github/workflows/release.yml) all=true ;; # its lists and steps, which the check job and the rehearsal read
	.github/*) ;; # other workflows, templates and settings: no job of ci.yml reads them
	*) all=true ;;
	esac
	case $f in
	apps/ios/CBB/Views/ArrowKeys.swift | apps/ios/CBB/Views/PadHome.swift | apps/ios/CBBUITests/PadUITests.swift) padkeys=true ;;
	esac
done

# The iPhone app's job reads the Swift kit, the apps and the Rust core, but
# no Go: the kit's interop tests run the Go cbb-helper, the app's tests do not.
# So a change to the Go service runs the kit's jobs and not the app's, which
# take the most of the few macOS runners.
iosapp=$ios

# The jobs of one part that also read another's files.
[ "$core" = false ] || { ios=true; desktop=true; winapp=true; linuxapp=true; android=true; rust=true; } # the installer packs the Windows app and the Linux one
[ "$rust" = false ] || { zxnext=true; winapp=true; linuxapp=true; }
[ "$design" = false ] || { ios=true; iosapp=true; macos=true; desktop=true; winapp=true; linuxapp=true; android=true; silica=true; harmony=true; site=true; }

if [ "$all" = true ]; then
	core=true tools=true rust=true ios=true iosapp=true macos=true desktop=true winapp=true linuxapp=true android=true zxnext=true silica=true harmony=true design=true site=true
fi
printf 'core=%s\ntools=%s\nrust=%s\nios=%s\niosapp=%s\npadkeys=%s\nmacos=%s\ndesktop=%s\nwinapp=%s\nlinuxapp=%s\nandroid=%s\nzxnext=%s\nsilica=%s\nharmony=%s\ndesign=%s\nsite=%s\n' \
	"$core" "$tools" "$rust" "$ios" "$iosapp" "$padkeys" "$macos" "$desktop" "$winapp" "$linuxapp" "$android" "$zxnext" "$silica" "$harmony" "$design" "$site"
