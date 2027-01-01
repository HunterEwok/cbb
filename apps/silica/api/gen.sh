#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Writes the app API's C types for the Aurora app (docs/api.md) from
# api/proto with nanopb's generator into apps/silica/src/api, and beside them
# the names of their fields and values (names.py), which nanopb leaves out.
# The folder is committed: CI runs it again and fails when the files differ. It needs the
# packages of requirements.txt (nanopb, protobuf, grpcio-tools for protoc):
#   pip install --require-hashes --only-binary :all: -r apps/silica/api/requirements.txt
#   apps/silica/api/gen.sh
set -eu
root=$(cd "$(dirname "$0")/../../.." && pwd)
out=$root/apps/silica/src/api
rm -rf "$out"
mkdir -p "$out"
cd "$root/api/proto"
# shellcheck disable=SC2046 # one argument per schema file
nanopb_generator -q -f "$root/apps/silica/api/api.options" -D "$out" -I . $(ls cbb/api/v1/*.proto)
python3 "$root/apps/silica/api/names.py" "$out"
