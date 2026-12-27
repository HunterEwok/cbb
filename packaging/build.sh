#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Builds cbb, the Rust program, for one of the release's targets, named as
# Go names it, and prints the folder that holds it:
#
#   sh packaging/build.sh GOOS/GOARCH[/GOARM] [cbb-mailbox]
#
# With cbb-mailbox it builds the server that a person may run instead
# (packaging/mailbox), which there is none of for Windows and MIPS.
# For Windows the folder holds cbb.exe and cbbw.exe, the same program
# without a console window. Linux's builds are static musl binaries linked
# with Rust's own lld (.cargo/config.toml); FreeBSD's and Windows' are linked
# with zig (cargo-zigbuild), and FreeBSD's ARM64, Tier 3 in Rust, builds the
# standard library from source on the nightly Rust that mips.sh pins; the
# routers' MIPS builds are mips.sh's, without sync over the internet; macOS's
# build on a Mac with Apple's linker, with cbb-owner-key beside cbb
# (packaging/macos/owner-key.sh). CBB_VERSION and CBB_SOURCE, when set,
# name the version and the commit that cbb version prints.
set -eu

cd "$(dirname "$0")/.."
nightly=$(sed -n 's/^nightly="\(.*\)"$/\1/p' packaging/mips.sh)
# The Rust that builds the release's programs and phone libraries: the one
# of rust-toolchain.toml, with which CI tests them.
rust=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
tool=build toolchain=$rust std='' features='' flags='' swift=''
package=${2:-cbb-member}
case $package:${1:-} in
cbb-mailbox:windows/* | cbb-mailbox:linux/mips*)
	echo "build.sh: there is no server for $1" >&2
	exit 2
	;;
cbb-member:* | cbb-mailbox:*) ;;
*)
	echo "build.sh: unknown package $package" >&2
	exit 2
	;;
esac
case ${1:-} in
linux/amd64) target=x86_64-unknown-linux-musl ;;
linux/arm64) target=aarch64-unknown-linux-musl ;;
linux/arm/7) target=armv7-unknown-linux-musleabihf ;;
linux/arm/6) target=arm-unknown-linux-musleabihf ;;
linux/mips | linux/mipsle)
	arch=mips
	[ "$1" = linux/mips ] || arch=mipsel
	bin=$(sh packaging/mips.sh "$arch" | tail -n 1)
	dirname "$bin"
	exit 0
	;;
freebsd/amd64) target=x86_64-unknown-freebsd tool=zigbuild ;;
freebsd/arm64) target=aarch64-unknown-freebsd tool=zigbuild toolchain=$nightly std=-Zbuild-std=std,panic_abort ;;
darwin/amd64) target=x86_64-apple-darwin swift=x86_64 ;;
darwin/arm64) target=aarch64-apple-darwin swift=arm64 ;;
windows/amd64) target=x86_64-pc-windows-gnu tool=zigbuild features=windowless ;;
windows/arm64)
	# Rust's std for gnullvm unwinds through LLVM's libunwind, which zig
	# links only when asked (from Rust 1.100).
	target=aarch64-pc-windows-gnullvm tool=zigbuild features=windowless flags=',"-Clink-arg=-lunwind"'
	;;
*)
	echo "usage: sh packaging/build.sh GOOS/GOARCH[/GOARM] [cbb-mailbox]" >&2
	exit 2
	;;
esac
# The architecture as the release's archives name it, which cbb update
# downloads for (member/src/update_os.rs).
CBB_ARCH=${1#*/}
case $CBB_ARCH in arm/*) CBB_ARCH=armv${CBB_ARCH#arm/} ;; esac
export CBB_ARCH
if [ -n "$std" ]; then
	rustup toolchain install "$toolchain" --profile minimal --component rust-src >&2
else
	rustup toolchain install "$toolchain" --profile minimal --target "$target" >&2
fi
# The crates' sources are named from /cargo, not from this computer's cargo
# home, so the same commit builds the same bytes anywhere (docs/own-build.md,
# "Checking a release"); the workspace's own paths are relative already. An
# array in --config joins the target's rustflags of .cargo/config.toml.
remap="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
# shellcheck disable=SC2086 # std and the features are one word or none
cargo "+$toolchain" "$tool" --locked --release -p "$package" --target "$target" \
	--config "target.$target.rustflags=[\"$remap\"$flags]" \
	${std} ${features:+--features "$features"} >&2
[ -z "$swift" ] || [ "$package" != cbb-member ] || sh packaging/macos/owner-key.sh "$swift" "target/$target/release" >&2
echo "target/$target/release"
