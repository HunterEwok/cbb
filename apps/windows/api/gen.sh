#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Writes the app API's C# types for the Windows app (docs/api.md) from
# api/proto into apps/windows/Core/Api. The folder is committed: CI runs this
# again and fails when the files differ. The compiler is that of the package
# Google.Protobuf.Tools, of the version of Google.Protobuf in
# apps/windows/Directory.Packages.props.
set -eu
version=3.37.1
sum=7d81043519b4ef7f3c392d925731b5015f1413bbf0b661dab83a5b31ef262a43
root=$(cd "$(dirname "$0")/../../.." && pwd)
out=$root/apps/windows/Core/Api
grep -q "Include=\"Google.Protobuf\" Version=\"$version\"" "$root/apps/windows/Directory.Packages.props" || {
	echo "gen.sh: Google.Protobuf in Directory.Packages.props is not $version" >&2
	exit 1
}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL --retry 4 -o "$tmp/tools.zip" \
	"https://api.nuget.org/v3-flatcontainer/google.protobuf.tools/$version/google.protobuf.tools.$version.nupkg"
echo "$sum  $tmp/tools.zip" | sha256sum -c - >/dev/null
unzip -q "$tmp/tools.zip" 'tools/linux_x64/*' 'tools/google/*' -d "$tmp"
chmod +x "$tmp/tools/linux_x64/protoc"
rm -rf "$out"
mkdir -p "$out"
cd "$root/api/proto"
"$tmp/tools/linux_x64/protoc" -I . -I "$tmp/tools" --csharp_out="$out" cbb/api/v1/*.proto
