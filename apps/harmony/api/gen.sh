#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Writes the app API's messages for the HarmonyOS app (docs/api.md) from
# api/proto with protobuf.js's static generator into
# apps/harmony/entry/src/main/ets/api (cbb.js and its types, cbb.d.ts),
# which is committed: CI runs it again and fails when the files differ.
# The code imports the OpenHarmony port of protobuf.js (@ohos/protobufjs)
# in place of protobufjs/minimal, and 64-bit numbers are plain numbers.
# With Node.js:
#   (cd apps/harmony/api && npm ci --ignore-scripts)
#   apps/harmony/api/gen.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
out=$root/apps/harmony/entry/src/main/ets/api
bin=$here/node_modules/.bin
rm -rf "$out"
mkdir -p "$out"
cd "$root/api/proto"
flags="-p . -t static-module -w es6 --force-number --no-verify --no-convert --no-delimited --no-service"
# The types come from the code's comments; the code goes without them.
# shellcheck disable=SC2046,SC2086 # the flags are words, one argument per schema file
"$bin/pbjs" $flags -o "$out/cbb.js" $(ls cbb/api/v1/*.proto)
"$bin/pbts" --no-comments -o "$out/cbb.d.ts" "$out/cbb.js"
# shellcheck disable=SC2046,SC2086
"$bin/pbjs" $flags --no-comments -o "$out/cbb.js" $(ls cbb/api/v1/*.proto)
# 64-bit numbers are numbers: the types need no Long.
sed -i.orig '/^import Long = require("long");$/d' "$out/cbb.d.ts"
# The port of protobuf.js for OpenHarmony, in place of its minimal build;
# $protobuf is the generated code's name, not the shell's.
# shellcheck disable=SC2016
sed -i.orig 's#^import \* as \$protobuf from "protobufjs/minimal";#import $protobuf from "@ohos/protobufjs";#' "$out/cbb.js"
# shellcheck disable=SC2016
sed -i.orig 's#^import \* as \$protobuf from "protobufjs";#import $protobuf from "@ohos/protobufjs";#' "$out/cbb.d.ts"
# The code goes without its indentation, which is most of its size: the file
# stays under the repository's limit for one file (tools/repocheck).
sed -i.orig 's/^ *//' "$out/cbb.js"
rm -f "$out/cbb.js.orig" "$out/cbb.d.ts.orig"
# shellcheck disable=SC2016
grep -q '^import \$protobuf from "@ohos/protobufjs";' "$out/cbb.js"
# shellcheck disable=SC2016
grep -q '^import \$protobuf from "@ohos/protobufjs";' "$out/cbb.d.ts"
