#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# What the tests of the phones' apps need beside Go, Rust and a C compiler: Node with npm,
# a JDK, the Android SDK with the NDK, the Rust targets of Android and cargo-ndk. For Linux
# on x86-64, without root, all of it under check/work/tools, where check/run.py finds it.
# It accepts Google's licenses of the SDK. What is there already is not fetched again.
#
#     check/tools.sh
#
# Aurora's tests need Qt 5 of the system, as root: apt-get install qtdeclarative5-dev
# qttools5-dev-tools qml-module-qtquick2 qml-module-qtquick-window2 dbus-daemon.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
tools=$here/work/tools
properties=$here/work/tree/apps/android/gradle.properties
[ -f "$properties" ] || { echo "tools.sh: check/run.py puts the tested branch in check/work/tree first" >&2; exit 1; }
of() { sed -n "s/^cbb\.$1=//p" "$properties"; }
export PATH="$PATH:$HOME/.cargo/bin"
mkdir -p "$tools"
cd "$tools"

# fetch FOLDER PROGRAM ADDRESS CHECKSUM: an archive whose one folder becomes FOLDER.
fetch() {
	rm -rf new
	mkdir new
	echo "$1"
	curl --fail --silent --show-error --location --retry 3 --output new/archive "$3"
	echo "$4  new/archive" | "$2" --check --quiet
	case $3 in
	*.zip) (cd new && python3 -m zipfile -e archive .) ;;
	*) tar -C new -xf new/archive ;;
	esac
	rm new/archive
	mkdir -p "$(dirname "$1")"
	mv new/* "$1"
	rmdir new
}

[ -d node ] || fetch node sha256sum https://nodejs.org/dist/v26.15.1/node-v26.15.1-linux-x64.tar.xz 382e7f8a496c242fcfa2063d23d7904cb5b0629a6cb059e26548f047511e41ae
[ -d jdk ] || fetch jdk sha256sum \
	"https://github.com/adoptium/temurin17-binaries/releases/download/jdk-17.0.21.1%2B2/OpenJDK17U-jdk_x64_linux_hotspot_17.0.21.1_2.tar.gz" \
	0b0ac5eab6db6abaec68c9913bcddb31321e5da411c45073d520d9c125e6f7b4
if [ ! -d sdk/cmdline-tools/latest ]; then
	fetch sdk/cmdline-tools/latest sha1sum \
		https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip \
		004febf4fc1c08a429c3a8bb9811ce5b48c69652
	chmod +x sdk/cmdline-tools/latest/bin/*
fi

export JAVA_HOME="$tools/jdk" ANDROID_HOME="$tools/sdk"
manager=$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager
echo "the packages of the Android SDK, 3 GB on the disk"
"$manager" --install "platforms;android-37.1" "build-tools;37.0.0" platform-tools "ndk;$(of ndk)" >sdk.log 2>&1 </dev/null || {
	cat sdk.log >&2
	exit 1
}

echo "Rust $(of rust) for Android, and cargo-ndk"
rustup toolchain install "$(of rust)" --profile minimal \
	--target aarch64-linux-android,armv7-linux-androideabi,i686-linux-android,x86_64-linux-android
[ -x cargo/bin/cargo-ndk ] || cargo install --quiet --locked --root cargo cargo-ndk@4.1.2

cat >env.sh <<END
export JAVA_HOME='$tools/jdk' ANDROID_HOME='$tools/sdk' GRADLE_USER_HOME='$tools/gradle'
export PATH="$tools/jdk/bin:$tools/cargo/bin:\$PATH"
END
. ./env.sh

# Maven Central refuses who asks it often, and one refused download fails a whole build: its
# files come from Google's mirror, as in CI, and Gradle and its plugins are asked for thrice.
mkdir -p "$GRADLE_USER_HOME/init.d"
cp "$here/work/tree/.github/actions/maven-mirror/maven-mirror.init.gradle.kts" "$GRADLE_USER_HOME/init.d/"
echo "Gradle and its plugins"
cd "$here/work/tree/apps/android"
for once in 1 2 3; do
	if ./gradlew --no-daemon -q -p kit help >/dev/null && ./gradlew --no-daemon -q help >/dev/null; then
		echo "all of it is in $tools"
		exit 0
	fi
	echo "a download failed, time $once of 3"
	sleep 10
done
exit 1
