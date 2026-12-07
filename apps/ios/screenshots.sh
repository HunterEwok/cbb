#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Makes every App Store screenshot of apps/ios/fastlane/screenshots in one
# command, on a Mac with Xcode (docs/maintainers/store-pictures.md, "Store
# pictures"):
#
#   sh apps/ios/screenshots.sh
#
# The app's debug build shows a made-up group with -showcase and reads no
# live one. On an iPhone simulator with the Dynamic Island's medium display
# PhoneHomeUITests takes Home in every language and a device's card in
# English; on a 13-inch iPad simulator PadUITests takes Home, a card and
# Settings; on an Apple Watch simulator the watch app lists the group in
# every language. The pictures go to <App Store locale>/iphone, ipad and
# watch, replacing what was there, and `go run ./tools/stores check` then
# checks their sizes against Apple's. The simulators are named by
# CBB_IPHONE, CBB_IPAD and CBB_WATCH, as `xcrun simctl list devices` shows
# them; the defaults are the ones Apple's current sizes come from.
set -eu

iphone=${CBB_IPHONE:-iPhone 17 Pro}
ipad=${CBB_IPAD:-iPad Pro 13-inch (M5)}
watch=${CBB_WATCH:-Apple Watch Series 11 (46mm)}

root=$(cd "$(dirname "$0")/../.." && pwd)
ios=$root/apps/ios
shots=$ios/fastlane/screenshots
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The app's languages (ReadersUITests.languages) and their App Store
# locales; Swahili has none.
locales="ar:ar-SA en:en-US es:es-ES he:he hi:hi ru:ru zh-Hans:zh-Hans"

udid() {
	xcrun simctl list devices available -j | python3 -I -c '
import json, sys
name = sys.argv[1]
for runtime, devices in json.load(sys.stdin)["devices"].items():
    for d in devices:
        if d["name"] == name and d["isAvailable"]:
            print(d["udid"])
            sys.exit(0)
sys.exit("no available simulator named " + name + " (xcrun simctl list devices)")
' "$1"
}

boot() {
	xcrun simctl boot "$1" 2>/dev/null || true
	xcrun simctl bootstatus "$1" -b >/dev/null
}

sh "$ios/xcodegen.sh" "$ios"
cd "$ios"
sign="CODE_SIGN_IDENTITY=- CODE_SIGN_STYLE=Manual DEVELOPMENT_TEAM="

# The iPhone's and the iPad's pictures, from their UI tests' attachments.
for device in phone pad; do
	if [ "$device" = phone ]; then name=$iphone test=PhoneHomeUITests; else name=$ipad test=PadUITests; fi
	id=$(udid "$name")
	boot "$id"
	# shellcheck disable=SC2086 # the signing settings are three words
	xcodebuild test -project CBB.xcodeproj -disableAutomaticPackageResolution -scheme CBB \
		-destination "id=$id" -only-testing:"CBBUITests/$test" \
		-resultBundlePath "$work/$device.xcresult" $sign >"$work/$device.log" 2>&1 || {
		tail -n 40 "$work/$device.log"
		echo "screenshots: $test failed on $name; the log is above" >&2
		exit 1
	}
	xcrun xcresulttool export attachments --path "$work/$device.xcresult" --output-path "$work/$device"
	xcrun simctl shutdown "$id" || true
done

# Each attachment by its name to its place: <name>=<locale>/<set>/<n>.
places=""
for pair in $locales; do
	lang=${pair%%:*} locale=${pair#*:}
	places="$places phone-home-$lang=$locale/iphone/1"
done
places="$places phone-card-en=en-US/iphone/2 pad-home=en-US/ipad/1 pad-home-card=en-US/ipad/2 pad-settings=en-US/ipad/3"
# shellcheck disable=SC2086 # one argument for each place
python3 -I - "$work" "$shots" $places <<'EOF'
import json, os, shutil, sys
work, shots, places = sys.argv[1], sys.argv[2], dict(p.split("=", 1) for p in sys.argv[3:])
found = {}
for device in ("phone", "pad"):
    with open(os.path.join(work, device, "manifest.json")) as f:
        for test in json.load(f):
            for a in test.get("attachments", []):
                human = a.get("suggestedHumanReadableName", "")
                for name in places:
                    if human == name + ".png" or human.startswith(name + "_"):
                        found[name] = os.path.join(work, device, a["exportedFileName"])
missing = sorted(set(places) - set(found))
if missing:
    sys.exit("screenshots: the UI tests attached no " + ", ".join(missing))
sets = {os.path.dirname(p) for p in places.values()}
for s in sets:
    shutil.rmtree(os.path.join(shots, s), ignore_errors=True)
    os.makedirs(os.path.join(shots, s))
for name, place in places.items():
    shutil.copyfile(found[name], os.path.join(shots, place + ".png"))
    print(place + ".png")
EOF

# The watch's pictures: the watch app's debug build on its simulator.
id=$(udid "$watch")
boot "$id"
# shellcheck disable=SC2086 # the signing settings are three words
xcodebuild build -project CBB.xcodeproj -disableAutomaticPackageResolution -target Watch \
	-sdk watchsimulator -configuration Debug SYMROOT="$work/build" $sign >"$work/watch.log" 2>&1 || {
	tail -n 40 "$work/watch.log"
	echo "screenshots: the watch app did not build; the log is above" >&2
	exit 1
}
app=$(find "$work/build/Debug-watchsimulator" -maxdepth 1 -name '*.app' | head -n 1)
bundle=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Info.plist")
xcrun simctl install "$id" "$app"
for pair in $locales; do
	lang=${pair%%:*} locale=${pair#*:}
	region=$lang
	[ "$lang" = zh-Hans ] && region=zh_CN
	[ "$lang" = en ] && region=en_GB
	xcrun simctl terminate "$id" "$bundle" 2>/dev/null || true
	xcrun simctl launch "$id" "$bundle" -showcase -AppleLanguages "($lang)" -AppleLocale "$region" >/dev/null
	# The list draws in well under this; a picture of the launch screen
	# is worse than a few seconds.
	sleep 6
	rm -rf "${shots:?}/$locale/watch"
	mkdir -p "$shots/$locale/watch"
	xcrun simctl io "$id" screenshot "$shots/$locale/watch/1.png" >/dev/null
	echo "$locale/watch/1.png"
done
xcrun simctl shutdown "$id" || true

cd "$root"
go run ./tools/stores check
