#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Builds the Rust core's entry point, the C functions of include/cbb_core.h
# (docs/core-api.md), for the phone apps and the phone kits' tests:
#   bind.sh ios OUT       OUT/iphoneos/libcbb_ffi.a and OUT/iphonesimulator/libcbb_ffi.a,
#                         for the iPhone app (needs Xcode)
#   bind.sh ios-sim OUT   only OUT/iphonesimulator/libcbb_ffi.a, for this Mac's
#                         processor: what the simulator's tests link (CI's iPhone app)
#   bind.sh android OUT   OUT/jniLibs/<abi>/libcbb_ffi.so, for the Android app (needs
#                         ANDROID_NDK_HOME and cargo-ndk)
#   bind.sh watch OUT     OUT/watchos/libcbb_ffi.a and OUT/watchsimulator/libcbb_ffi.a,
#                         for the Apple Watch app, which reads what it signs through
#                         cbb_call and runs the member with its tunnel on its own
#                         network (D-146) (needs Xcode; watchOS is a tier 3
#                         target of Rust, built from source with a pinned nightly,
#                         CBB_WATCH_TOOLCHAIN to choose another)
#   bind.sh watch-sim OUT only OUT/watchsimulator/libcbb_ffi.a, for the arm64
#                         simulator, the only one the watch app builds for
#                         (apps/ios/project.yml): what the iPhone app's simulator
#                         build links
#   bind.sh host OUT      OUT/libcbb_ffi.a, for the Swift kit's tests on this computer:
#                         swift test -Xlinker -LOUT
#   bind.sh aurora OUT    OUT/arm/libcbb_ffi.a and OUT/arm64/libcbb_ffi.a, for the
#                         Aurora and Sailfish app (apps/silica/build.sh)
#   bind.sh harmony OUT   OUT/arm64-v8a/libcbb_ffi.a, for the HarmonyOS app's native
#                         module (apps/harmony; needs OHOS_NDK_HOME, OpenHarmony's
#                         native SDK, which ffi/ohos-sdk.sh downloads)
# OUT is made absolute; nothing it writes belongs in git. The Kotlin kit's
# tests build the host's shared library themselves (apps/android/kit). Every
# library carries the member (the feature member, docs/core-api.md, "The
# member"), which the phones' apps sync through, and the tunnel (the feature
# tunnel), which takes them to the hub over the internet; the watch's too, whose
# member goes through the app's URLSession (cbb_member_set_web) on the watch's
# own network and otherwise syncs through its iPhone.
set -eu
if [ $# -ne 2 ]; then
	echo "usage: bind.sh ios|ios-sim|watch|watch-sim|android|host|aurora|harmony OUT" >&2
	exit 2
fi
target=$1
case $2 in
/*) out=$2 ;;
*) out=$(pwd)/$2 ;;
esac
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
mkdir -p "$out"

# The same library from any checkout: the paths of this checkout and of
# cargo's sources are written as fixed names into what the library keeps of
# them, so F-Droid's build of the APK is the same as ours.
cargo_home=${CARGO_HOME:-$HOME/.cargo}
# rustup's cargo where a build's PATH has none (F-Droid's gradle step).
command -v cargo >/dev/null || PATH=$cargo_home/bin:$PATH
RUSTFLAGS="--remap-path-prefix=$root=/cbb --remap-path-prefix=$cargo_home=/cargo"
export RUSTFLAGS
# The apps' library unwinds a panic, which the C functions catch and answer
# (docs/core-api.md, "Panics"); the computers' cbb aborts, and the system's
# service manager starts it again.
CARGO_PROFILE_RELEASE_PANIC=unwind
export CARGO_PROFILE_RELEASE_PANIC

case $target in
ios)
	for t in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
		rustup target add "$t" >/dev/null
		IPHONEOS_DEPLOYMENT_TARGET=17.0 cargo build --locked -p cbb-ffi --features member,tunnel --release --target "$t"
	done
	mkdir -p "$out/iphoneos" "$out/iphonesimulator"
	cp target/aarch64-apple-ios/release/libcbb_ffi.a "$out/iphoneos/"
	lipo -create target/aarch64-apple-ios-sim/release/libcbb_ffi.a target/x86_64-apple-ios/release/libcbb_ffi.a \
		-output "$out/iphonesimulator/libcbb_ffi.a"
	;;
ios-sim)
	case $(uname -m) in
	arm64) t=aarch64-apple-ios-sim ;;
	*) t=x86_64-apple-ios ;;
	esac
	rustup target add "$t" >/dev/null
	# For the simulator's tests, not for a phone: without the release's
	# link-time optimization and single code generation unit, where the
	# build spent most of its minutes.
	CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
		IPHONEOS_DEPLOYMENT_TARGET=17.0 cargo build --locked -p cbb-ffi --features member,tunnel --release --target "$t"
	mkdir -p "$out/iphonesimulator"
	cp "target/$t/release/libcbb_ffi.a" "$out/iphonesimulator/"
	;;
watch | watch-sim)
	# watchOS is a tier 3 target: no standard library from rustup, so
	# cargo builds it from rust-src, which only a nightly allows.
	tc=${CBB_WATCH_TOOLCHAIN:-nightly-2026-12-01}
	rustup toolchain install "$tc" --profile minimal --component rust-src >/dev/null
	if [ "$target" = watch-sim ]; then
		targets=aarch64-apple-watchos-sim
	else
		targets="arm64_32-apple-watchos aarch64-apple-watchos aarch64-apple-watchos-sim"
	fi
	for t in $targets; do
		WATCHOS_DEPLOYMENT_TARGET=10.0 cargo "+$tc" build --locked -p cbb-ffi --features member,tunnel --release \
			--target "$t" -Z build-std=std,panic_unwind
	done
	if [ "$target" = watch-sim ]; then
		mkdir -p "$out/watchsimulator"
		cp "target/$targets/release/libcbb_ffi.a" "$out/watchsimulator/"
		exit 0
	fi
	mkdir -p "$out/watchos" "$out/watchsimulator"
	lipo -create target/arm64_32-apple-watchos/release/libcbb_ffi.a target/aarch64-apple-watchos/release/libcbb_ffi.a \
		-output "$out/watchos/libcbb_ffi.a"
	cp target/aarch64-apple-watchos-sim/release/libcbb_ffi.a "$out/watchsimulator/"
	;;
android)
	rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android >/dev/null
	for abi in arm64-v8a armeabi-v7a x86 x86_64; do
		cargo ndk --platform 29 -t "$abi" -o "$out/jniLibs" build --locked -p cbb-ffi --features member,tunnel --release
	done
	;;
host)
	# Only the static library: the linker would take a shared one beside it,
	# which the tests would then have to find at run time.
	cargo build --locked -p cbb-ffi --features member,tunnel --release
	cp target/release/libcbb_ffi.a "$out/"
	;;
aurora)
	# The Aurora and Sailfish apps' static libraries, by qmake's QT_ARCH. Only
	# the static library: building the shared one needs the SDK's linker.
	# With member (and join): the app joins by its QR code and syncs as a
	# member, with its key in OP-TEE; with tunnel, it syncs over the internet
	# through the group's hub as the other phones do.
	# GotaTun, which the tunnel takes, is also a shared library, which needs
	# the target's linker even here: the GNU cross compilers, or LINKER_ARM and
	# LINKER_ARM64 in the environment.
	export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER="${LINKER_ARM:-arm-linux-gnueabihf-gcc}"
	export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="${LINKER_ARM64:-aarch64-linux-gnu-gcc}"
	for pair in arm:armv7-unknown-linux-gnueabihf arm64:aarch64-unknown-linux-gnu; do
		arch=${pair%%:*}
		t=${pair#*:}
		rustup target add "$t" >/dev/null
		cargo rustc --locked -p cbb-ffi --features member,tunnel --lib --release --target "$t" --crate-type staticlib
		mkdir -p "$out/$arch"
		cp "target/$t/release/libcbb_ffi.a" "$out/$arch/"
	done
	;;
harmony)
	# The HarmonyOS app's static library (HarmonyOS 5 and later, without
	# Android's layer), linked into its Node-API module; with member and
	# tunnel, as Aurora's. The target's libc is musl; the SDK's clang
	# wrappers pass the target and the sysroot, to cargo as the linker
	# (GotaTun's shared library needs one even here) and to cc as the C
	# compiler.
	ndk=${OHOS_NDK_HOME:?"set OHOS_NDK_HOME to the OpenHarmony native SDK (ffi/ohos-sdk.sh)"}
	t=aarch64-unknown-linux-ohos
	export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$ndk/llvm/bin/$t-clang"
	export CC_aarch64_unknown_linux_ohos="$ndk/llvm/bin/$t-clang"
	export CXX_aarch64_unknown_linux_ohos="$ndk/llvm/bin/$t-clang++"
	export AR_aarch64_unknown_linux_ohos="$ndk/llvm/bin/llvm-ar"
	rustup target add "$t" >/dev/null
	cargo rustc --locked -p cbb-ffi --features member,tunnel --lib --release --target "$t" --crate-type staticlib
	mkdir -p "$out/arm64-v8a"
	cp "target/$t/release/libcbb_ffi.a" "$out/arm64-v8a/"
	;;
*)
	echo "bind.sh: unknown target $target" >&2
	exit 2
	;;
esac
