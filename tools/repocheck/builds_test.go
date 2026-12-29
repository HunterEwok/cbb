// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"slices"
	"strings"
	"testing"
)

func TestBuildFolders(t *testing.T) {
	good := []string{
		"core/fuzz/fuzz_targets/http2.rs", "core/fuzz/kept/http2/a", "tools/coverage/main.go",
		"docs/target.md", "core/src/target.rs",
	}
	bad := []string{
		"core/fuzz/target/debug/a", "core/fuzz/target/debug/deps/b.rlib", "target/a", "member/fuzz/corpus/x/1",
		"core/fuzz/artifacts/http2/crash-1", "site/node_modules/a/index.js", "apps/ios/.build/a",
	}
	rest, problems := buildFolders(append(slices.Clone(bad), good...))
	if !slices.Equal(rest, good) {
		t.Errorf("left to check: %q", rest)
	}
	if len(problems) != 6 {
		t.Errorf("each folder is named once: %q", problems)
	}
	if !strings.HasPrefix(problems[0], "core/fuzz/target: ") || !strings.Contains(problems[0], "2 file(s)") {
		t.Errorf("%q", problems[0])
	}
}
