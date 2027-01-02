#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Writes the app API's messages for the HarmonyOS app (docs/api.md) from
# api/proto with protobuf.js's static generator into
# apps/harmony/entry/src/main/ets/api (cbb.js and its types, cbb.d.ts), and
# the part of protobuf.js that they run on, its minimal build, into
# ets/third_party/protobufjs. Both are committed: CI runs this again and fails
# when the files differ. 64-bit numbers are plain numbers.
# With Node.js:
#   (cd apps/harmony/api && npm ci --ignore-scripts)
#   apps/harmony/api/gen.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
out=$root/apps/harmony/entry/src/main/ets/api
lib=$root/apps/harmony/entry/src/main/ets/third_party/protobufjs
package=$here/node_modules/protobufjs
bin=$here/node_modules/.bin
rm -rf "$out"
mkdir -p "$out" "$lib"

# protobuf.js's own bundle, whole, inside an ES module: it hands itself to the
# CommonJS module that made stands for.
{
	printf '// protobuf.js, written here by apps/harmony/api/gen.sh (README.md).\n'
	printf 'const made = { exports: {} };\n(function (module) {\n'
	grep -v '^//# sourceMappingURL=' "$package/dist/minimal/protobuf.js"
	printf '})(made);\nexport default made.exports;\n'
} >"$lib/minimal.js"
cp "$package/LICENSE" "$lib/LICENSE"

cd "$root/api/proto"
flags="-p . -t static-module -w esm --dependency ../third_party/protobufjs/minimal --force-number --no-create --no-verify --no-convert --no-delimited --no-typeurl --no-service"
# The types come from the code's comments; the code goes without them.
# shellcheck disable=SC2046,SC2086 # the flags are words, one argument per schema file
"$bin/pbjs" $flags -o "$out/cbb.js" $(ls cbb/api/v1/*.proto)
"$bin/pbts" --no-comments -o "$out/cbb.d.ts" "$out/cbb.js"
# shellcheck disable=SC2046,SC2086
"$bin/pbjs" $flags --no-comments -o "$out/cbb.js" $(ls cbb/api/v1/*.proto)
# 64-bit numbers are numbers: the types need no Long.
sed -i.orig '/^import Long = require("long");$/d' "$out/cbb.d.ts"
# $protobuf is the generated code's name, not the shell's.
# shellcheck disable=SC2016
sed -i.orig 's#^import \* as \$protobuf from "protobufjs";#import $protobuf from "../third_party/protobufjs/minimal";#' "$out/cbb.d.ts"
# The code goes without its indentation, its empty lines and the long way to
# each message, which are most of its size: the file stays under the
# repository's limit for one file (tools/repocheck).
# shellcheck disable=SC2016
sed -i.orig -e 's/^ *//' -e '/^$/d' -e 's/\$root\.cbb\.api\.v1\./v1./g' "$out/cbb.js"
rm -f "$out/cbb.js.orig" "$out/cbb.d.ts.orig"
# shellcheck disable=SC2016
grep -q '^import \$protobuf from "../third_party/protobufjs/minimal";' "$out/cbb.js"
# shellcheck disable=SC2016
grep -q '^import \$protobuf from "../third_party/protobufjs/minimal";' "$out/cbb.d.ts"
