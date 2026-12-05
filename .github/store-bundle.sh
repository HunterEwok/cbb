#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Takes a store's bundle from the release run of the tag's commit, for
# published.yml's store jobs:
#
#   sh .github/store-bundle.sh ARTIFACT FILE
#
# It finds the release run of $GITHUB_SHA that succeeded last, downloads its
# artifact ARTIFACT (kept for 30 days, release.yml), checks that it holds FILE
# and that apps/android/version.properties names the tag's version, and
# writes BUNDLE=<path> to $GITHUB_ENV. Needs GH_TOKEN with actions: read.
set -eu

[ $# -eq 2 ] || {
	echo "usage: sh .github/store-bundle.sh ARTIFACT FILE" >&2
	exit 2
}
artifact=$1 file=$2
run=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?event=push&head_sha=$GITHUB_SHA&per_page=100" \
	--jq '[.workflow_runs[] | select(.path == ".github/workflows/release.yml" and .conclusion == "success")][0].id // empty')
if [ -z "$run" ]; then
	echo "::error::no successful release run for $GITHUB_REF_NAME ($GITHUB_SHA)"
	exit 1
fi
dir=$RUNNER_TEMP/$artifact
gh run download "$run" --repo "$GITHUB_REPOSITORY" --name "$artifact" --dir "$dir"
[ -f "$dir/$file" ] || {
	echo "::error::the release run $run has no $file in its $artifact artifact"
	exit 1
}
name=$(sed -n 's/^versionName=//p' apps/android/version.properties)
if [ "v$name" != "$GITHUB_REF_NAME" ]; then
	echo "::error::apps/android/version.properties names $name, the tag $GITHUB_REF_NAME"
	exit 1
fi
echo "BUNDLE=$dir/$file" >>"$GITHUB_ENV"
