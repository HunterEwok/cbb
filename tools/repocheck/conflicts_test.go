// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"strings"
	"testing"
)

func TestConflicts(t *testing.T) {
	mark := func(c string) string { return strings.Repeat(c, 7) + " a" }
	for _, bad := range []string{
		"x\n" + mark("<") + "\n",
		mark(">"),
		`{"a": "one\n` + mark("|") + `\ntwo"}`,
		`{"a": "` + mark("<") + `"}`,
		`{"a": "one\n` + strings.Repeat("|", 7) + `\ntwo"}`,
	} {
		if got := checkConflicts("member/l10n/ru.json", []byte(bad)); len(got) != 1 {
			t.Errorf("%q: %v", bad, got)
		}
	}
	for _, good := range []string{"Title\n" + strings.Repeat("=", 7) + "\n", "a <<<<<<< b", strings.Repeat("<", 8) + " x"} {
		if got := checkConflicts("README.md", []byte(good)); len(got) != 0 {
			t.Errorf("%q: %v", good, got)
		}
	}
}
