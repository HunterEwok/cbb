#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Writes the app API's Swift types (docs/api.md) from api/proto with
# swift-protobuf's generator into apps/ios/CBBKit/Sources/CBBAPI, the
# module the phone kit and the Mac app share, which is committed: CI runs it
# again and fails when the files differ. It needs protoc from the packages of
# requirements.txt and the generator built from the swift-protobuf that
# Package.resolved pins:
#   pip install --require-hashes --only-binary :all: -r apps/ios/CBBKit/api/requirements.txt
#   swift build -c release --static-swift-stdlib --package-path <swift-protobuf> --product protoc-gen-swift
#   apps/ios/CBBKit/api/gen.sh <the built protoc-gen-swift>
set -eu
if [ $# -ne 1 ]; then
	echo "usage: gen.sh PROTOC_GEN_SWIFT" >&2
	exit 2
fi
plugin=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
root=$(cd "$(dirname "$0")/../../../.." && pwd)
out=$root/apps/ios/CBBKit/Sources/CBBAPI
rm -f "$out"/*.pb.swift
mkdir -p "$out"
cd "$root/api/proto"
# shellcheck disable=SC2046 # one argument per schema file
python3 -m grpc_tools.protoc --plugin=protoc-gen-swift="$plugin" --swift_out="$out" \
	--swift_opt=Visibility=Public --swift_opt=FileNaming=DropPath -I . $(ls cbb/api/v1/*.proto)
