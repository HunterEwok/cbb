// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import "testing"

// TestCheckInternal finds a decision's number and an internal page's path in
// every file, the history too, and leaves what only looks like one alone.
func TestCheckInternal(t *testing.T) {
	number, decisions, maintainers, roadmap := "D"+"-79", "docs/"+"decisions", "docs/"+"maintainers", "docs/"+"roadmap.md"
	for _, c := range []struct {
		file, content string
		want          int
	}{
		{"docs/a.md", "A rootless install (" + number + ") is a client.\n", 1},
		{"docs/a.md", "The one button (docs/design.md,\n" + number + ").\n", 1},
		{"CHANGELOG.md", "As " + number + " says.\n", 1},
		{"tools/repocheck/removed-tests.txt", "p/a_test.go TestA " + number + ": gone with its feature\n", 1},
		{"api/proto/a.proto", "// a hub (" + number + ").\n", 1},
		{"member/src/a.rs", "// see " + maintainers + "/ci.md\n", 1},
		{"README.md", "[x](" + decisions + "/README.md)\n", 1},
		{"CHANGELOG.md", "The pages are in `" + maintainers + "`.\n", 1},
		{"core/src/a.rs", "//! A keyboard (" + roadmap + ", item 25)\n", 1},
		{"a/third_party/x/a.c", "/* " + number + " */\n", 0},
		{"docs/a.md", "the AD-79 chip, ED-25519, D-N, D-pad and `D-…`\n", 0},
		{"docs/a.md", "a decision in docs/design.md, the project's maintainers\n", 0},
		{"a.png", "\x00" + number, 0},
	} {
		got := checkInternal(c.file, []byte(c.content))
		if len(got) != c.want {
			t.Errorf("checkInternal(%q, %q) = %q, want %d problems", c.file, c.content, got, c.want)
		}
	}
}
