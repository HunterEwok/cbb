// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
)

func TestIsDocPage(t *testing.T) {
	for name, want := range map[string]bool{
		"README.md":                true,
		"CONTRIBUTING.md":          true,
		"CHANGELOG.md":             false,
		"docs/guide/install.md":    true,
		"docs/images/copy.svg":     false,
		"site/docs/ru/guide/x.md":  false,
		"tools/docs/third_party/x": false,
		"member/README.md":         false,
	} {
		if got := isDocPage(name); got != want {
			t.Errorf("isDocPage(%q) = %v, want %v", name, got, want)
		}
	}
}

func TestDocPages(t *testing.T) {
	root := t.TempDir()
	for _, f := range []string{"README.md", "CHANGELOG.md", "docs/a.md", "docs/guide/b.md", "docs/images/c.svg", "site/docs/ru/d.md"} {
		p := filepath.Join(root, f)
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(p, []byte("# x\n"), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	got, err := docPages(root)
	if err != nil {
		t.Fatal(err)
	}
	want := []string{"README.md", "docs/a.md", "docs/guide/b.md"}
	if !reflect.DeepEqual(got, want) {
		t.Errorf("docPages = %q, want %q", got, want)
	}
}

func TestSummarize(t *testing.T) {
	alerts := map[string][]alert{
		"docs/a.md": {
			{Check: "Cbb.SentenceLength", Message: "long", Severity: "warning", Line: 9},
			{Check: "Google.Latin", Message: "e.g.", Severity: "error", Line: 3},
		},
		"docs/b.md": {
			{Check: "Cbb.SentenceLength", Message: "long", Severity: "warning", Line: 1},
			{Check: "Google.Passive", Message: "is checked", Severity: "warning", Line: 2},
		},
	}
	errs, report := summarize(alerts, false)
	if errs != 1 {
		t.Errorf("errors = %d, want 1", errs)
	}
	for _, want := range []string{
		"error: docs/a.md:3: e.g. (Google.Latin)",
		"3 warnings, 1 errors",
		"     2  Cbb.SentenceLength",
		"     2  docs/b.md",
	} {
		if !strings.Contains(report, want) {
			t.Errorf("report lacks %q:\n%s", want, report)
		}
	}
	if strings.Contains(report, "warning: ") {
		t.Errorf("warnings shown without -v:\n%s", report)
	}
	if _, report := summarize(alerts, true); !strings.Contains(report, "warning: docs/b.md:1: long (Cbb.SentenceLength)") {
		t.Errorf("-v does not show the warnings:\n%s", report)
	}
}
