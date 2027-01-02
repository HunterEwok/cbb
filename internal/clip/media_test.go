// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package clip

import (
	"bytes"
	"encoding/json"
	"flag"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestNames(t *testing.T) {
	for _, name := range []string{"a.txt", "R\u00e9sum\u00e9 2026.pdf", "con", "LPT9.log", "a.", "a ", "", ".", "..", "a/b", "a:b", "tab\there", strings.Repeat("\u00e9", 200), "\xff",
		// Near the limit: a reserved base and a dot at the end both add to it.
		"CON." + strings.Repeat("a", 759) + ".x", "con." + strings.Repeat("a", 760) + ".", strings.Repeat("a", 764) + ".", strings.Repeat("a", 765), strings.Repeat("\u00e9", 382) + " "} {
		clean := CleanName(name)
		if err := CheckName(clean); err != nil {
			t.Errorf("CleanName(%q) = %q: %v", name, clean, err)
		}
		if CheckName(name) == nil && clean != name && !device(name) {
			t.Errorf("CleanName(%q) = %q, changed a valid name", name, clean)
		}
	}
	// The same as the kits' tests.
	for given, want := range map[string]string{
		strings.Repeat("x", 800):                 strings.Repeat("x", 765),
		"CON." + strings.Repeat("a", 759) + ".x": "CON_." + strings.Repeat("a", 759),
		strings.Repeat("a", 764) + ".":           strings.Repeat("a", 764),
	} {
		if got := CleanName(given); got != want {
			t.Errorf("CleanName(%q) = %q, want %q", given, got, want)
		}
	}
	for _, name := range []string{"CON", "nul.txt", "com1", "Lpt3.doc"} {
		if CheckName(name) == nil {
			t.Errorf("CheckName(%q) took a name Windows reserves", name)
		}
	}
	for _, name := range []string{"console", "com0", "lpt", "comX"} {
		if err := CheckName(name); err != nil {
			t.Errorf("CheckName(%q): %v", name, err)
		}
	}
}

var update = flag.Bool("update", false, "write testdata/interop/media-names.json")

// A nameVector is a name a system or a sender may give, with whether
// CheckName takes it in a manifest, the name a receiver writes it under
// (SaveName, for a name CheckName takes) and the name CleanName makes of
// it.
type nameVector struct {
	Name  string `json:"name"`
	Valid bool   `json:"valid"`
	Save  string `json:"save,omitempty"`
	Clean string `json:"clean"`
}

// TestNameVectors checks testdata/interop/media-names.json, which the Rust
// core and both kits read too (go test -update writes it): the device names
// of Windows that a manifest may hold are renamed when written and when a
// sender cleans a name, never refused.
func TestNameVectors(t *testing.T) {
	var v []nameVector
	for _, name := range []string{
		"report.pdf", "CON", "con.txt", "nul.tar.gz", "Aux", "PRN.", "com1", "LPT9.log",
		"COM0", "lpt0.txt", "COM\u00b9", "lpt\u00b2.doc", "COM\u00b3.x.y", "COM\u2074", "COM10", "COMx", "LPT",
		"CONIN$", "conout$.log", "CONIN", "CONERR$",
		"CON .txt", "nul  .x", "COM1 .txt", "com0 ", " CON.txt", "CON_.txt",
		"con\u0131n$", "\u017fom1", "CON.\u0301", "CON\u0301.txt", "\uff23\uff2f\uff2e",
		"console", "comX.txt",
		"end.", "report.pdf.", "end ", "a\x1fb", "a:b",
	} {
		c := nameVector{Name: name, Valid: CheckName(name) == nil, Clean: CleanName(name)}
		if c.Valid {
			c.Save = SaveName(name)
		}
		v = append(v, c)
	}
	want, err := json.MarshalIndent(v, "", "\t")
	if err != nil {
		t.Fatal(err)
	}
	want = append(want, '\n')
	path := filepath.Join("..", "..", "testdata", "interop", "media-names.json")
	if *update {
		if err := os.WriteFile(path, want, 0o644); err != nil {
			t.Fatal(err)
		}
	}
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(data, want) {
		t.Fatal("media-names.json is not what the rules give: run go test ./internal/clip -run TestNameVectors -update")
	}
	for _, c := range v {
		if CheckName(c.Clean) != nil || device(c.Clean) {
			t.Errorf("CleanName(%q) = %q, which a receiver refuses or renames", c.Name, c.Clean)
		}
		if c.Valid && (CheckName(c.Save) != nil || device(c.Save)) {
			t.Errorf("SaveName(%q) = %q, which a receiver refuses or renames", c.Name, c.Save)
		}
	}
	// Names Windows reserves beyond the first list are taken in a manifest
	// and renamed, so that the copies of earlier members still arrive.
	for _, name := range []string{"COM0", "CONIN$", "CON .txt", "lpt\u00b9"} {
		if err := CheckName(name); err != nil {
			t.Errorf("CheckName(%q): %v", name, err)
		}
		if SaveName(name) == name {
			t.Errorf("SaveName(%q) kept a device name", name)
		}
	}
	if got := SavePath("a/COM0/CON .txt"); got != "a/COM0_/CON _.txt" {
		t.Errorf("SavePath = %q", got)
	}
}
