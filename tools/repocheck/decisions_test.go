// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"strings"
	"testing"
)

// decision is the file of one decision, with its ID, title and status.
func decision(id, title, status string) []byte {
	return []byte("<!-- SPDX-License-Identifier: AGPL-3.0-only -->\n# " + id + ": " + title + "\n\n- Status: " + status + "\n\n## Decision\n\nText.\n")
}

func TestCheckDecisions(t *testing.T) {
	good := map[string][]byte{
		"docs/decisions/README.md": []byte("# Decisions\n\n## Decisions in force\n\n| ID | Decision | Status |\n|---|---|---|\n" +
			"| [D-1](0001-a.md) | A | accepted |\n| [D-3](0003-c.md) | C | partly replaced by [D-4](0004-d.md) |\n| [D-4](0004-d.md) | D | accepted |\n\n" +
			"## Replaced decisions\n\n| ID | Decision | Status |\n|---|---|---|\n| [D-2](0002-b.md) | B | replaced by [D-4](0004-d.md) |\n"),
		"docs/decisions/0001-a.md": decision("D-1", "A", "accepted"),
		"docs/decisions/0002-b.md": decision("D-2", "B", "replaced by [D-4](0004-d.md)"),
		"docs/decisions/0003-c.md": decision("D-3", "C", "partly replaced by [D-4](0004-d.md)"),
		"docs/decisions/0004-d.md": decision("D-4", "D", "accepted"),
	}
	if got := checkDecisions(good); len(got) != 0 {
		t.Fatalf("checkDecisions(good) = %q, want nothing", got)
	}
	bad := map[string][]byte{
		"docs/decisions/README.md": []byte("## Decisions in force\n\n| [D-1](0001-a.md) | A | accepted |\n| [D-2](0002-b.md) | B | replaced by D-4 |\n" +
			"| [D-1](0001-a.md) | A | accepted |\n| [D-5](0005-e.md) | E | partly replaced by D-9 |\n| [D-6](0006-f.md) | F | gone |\n\n" +
			"## Replaced decisions\n\n| [D-7](0008-g.md) | G | accepted |\n| [D-10](0010-j.md) | J | replaced by D-4 |\n"),
		"docs/decisions/0001-a.md":     decision("D-1", "A", "accepted"),
		"docs/decisions/0002-b.md":     decision("D-2", "B", "replaced by D-4"),
		"docs/decisions/0005-e.md":     decision("D-5", "E", "accepted"),
		"docs/decisions/0006-f.md":     decision("D-6", "Other", "gone"),
		"docs/decisions/0010-j.md":     decision("D-11", "J", "replaced by D-4"),
		"docs/decisions/0099-stray.md": decision("D-99", "Stray", "accepted"),
	}
	got := checkDecisions(bad)
	want := []string{
		"README.md:4: D-2 is replaced by D-4; move",
		"README.md:5: D-1 is used already on line 3",
		"0005-e.md: its \"- Status:\" line differs",
		"0006-f.md: its title \"Other\" differs from the register's \"F\"",
		"README.md:7: D-6 has the status",
		"README.md:11: D-7 links to 0008-g.md; its file is docs/decisions/0007-short-title.md",
		"README.md:11: D-7 is accepted; it belongs",
		"0010-j.md: the file does not start its title with \"# D-10: \"",
		"README.md:4: D-2 names D-4, which",
		"README.md:6: D-5 names D-9, which",
		"README.md:12: D-10 names D-4, which",
		"0099-stray.md: a decision the register",
	}
	if len(got) != len(want) {
		t.Fatalf("checkDecisions(bad) = %q, want %d problems", got, len(want))
	}
	for i, w := range want {
		if !strings.Contains(got[i], w) {
			t.Errorf("problem %d = %q, want it to contain %q", i, got[i], w)
		}
	}
}

func TestCheckReplacedCites(t *testing.T) {
	register := "## Decisions in force\n\n| [D-903](0903-c.md) | C | partly replaced by [D-904](0904-d.md) |\n| [D-904](0904-d.md) | D | accepted |\n\n" +
		"## Replaced decisions\n\n| [D-902](0902-b.md) | B | replaced by [D-904](0904-d.md) |\n"
	files := map[string][]byte{
		"docs/decisions/README.md": []byte(register),
		"docs/decisions/0904-d.md": []byte("Replaces the old way (D-902).\n"),
		"CHANGELOG.md":             []byte("- Done (D-902).\n"),
		"docs/design.md":           []byte("Holds (D-903, D-904).\nHeld once\n(D-904 and D-902).\nSince D-902 it was so.\n"),
	}
	got := checkReplacedCites(files)
	if len(got) != 1 || !strings.Contains(got[0], "docs/design.md:3: cites D-902, which D-904 replaced") {
		t.Fatalf("checkReplacedCites = %q, want one problem on docs/design.md:3", got)
	}
}
