// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// rpmFile writes a file that opens as an RPM.
func rpmFile(t *testing.T, dir, name string) string {
	t.Helper()
	return write(t, filepath.Join(dir, name), string(rpmMagic)+"rest of the package")
}

// The Aurora OS set holds both RPMs, the texts, the pictures and the steps.
func TestHandSet(t *testing.T) {
	root := repoPages(t)
	in := t.TempDir()
	rpms := []string{
		rpmFile(t, in, "cbb-rustore-aurora-0.6.4-32bit.rpm"),
		rpmFile(t, in, "cbb-rustore-aurora-0.6.4-64bit.rpm"),
	}
	out := filepath.Join(t.TempDir(), "set")
	if err := handCommand("aurora")(append([]string{"-root", root, "-out", out}, rpms...)); err != nil {
		t.Fatal(err)
	}
	for _, f := range []string{
		"title.txt", "short_description.txt", "full_description.txt", "whats_new.txt", "STEPS.txt", "icon.png",
		"rpm/cbb-rustore-aurora-0.6.4-32bit.rpm", "rpm/cbb-rustore-aurora-0.6.4-64bit.rpm",
		"screenshots/1.png", "screenshots/2.png",
	} {
		if !exists(filepath.Join(out, f)) {
			t.Errorf("the set has no %s", f)
		}
	}
	notes, _ := os.ReadFile(filepath.Join(out, "whats_new.txt"))
	if string(notes) != "0.6.4 on aurora.\n" {
		t.Errorf("whats_new.txt is %q", notes)
	}
	steps, _ := os.ReadFile(filepath.Join(out, "STEPS.txt"))
	if !strings.Contains(string(steps), "version 0.6.4 (version code 604)") || !strings.Contains(string(steps), "1. RuStore Console") {
		t.Errorf("STEPS.txt is %q", steps)
	}
	if err := handCommand("aurora")(append([]string{"-root", root, "-out", out}, rpms...)); err == nil || !strings.Contains(err.Error(), "exists") {
		t.Errorf("a set over an old one: %v", err)
	}
}

// The set refuses what is not the release's: the wrong RPMs, a file that is
// no RPM, a page over RuStore's limits.
func TestHandSetRefuses(t *testing.T) {
	root := repoPages(t)
	in := t.TempDir()
	good := []string{
		rpmFile(t, in, "cbb-sailfish-0.6.4-armv7hl.rpm"),
		rpmFile(t, in, "cbb-sailfish-0.6.4-aarch64.rpm"),
	}
	out := filepath.Join(t.TempDir(), "set")
	for _, c := range []struct {
		name string
		args []string
		want string
	}{
		{"one RPM", good[:1], "takes -out DIR"},
		{"swapped", []string{good[1], good[0]}, "not the release's"},
		{"old version", []string{rpmFile(t, in, "cbb-sailfish-0.6.3-armv7hl.rpm"), good[1]}, "not the release's"},
		{"no RPM", []string{write(t, filepath.Join(t.TempDir(), "cbb-sailfish-0.6.4-armv7hl.rpm"), "text"), good[1]}, "is not an RPM"},
	} {
		err := handCommand("sailfish")(append([]string{"-root", root, "-out", out}, c.args...))
		if err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s: err %v, want %q", c.name, err, c.want)
		}
	}
	write(t, filepath.Join(root, handPages, "sailfish", "en-US", "full_description.txt"), "Also in Google Play.\n")
	if err := handCommand("sailfish")(append([]string{"-root", root, "-out", out}, good...)); err == nil {
		t.Error("a page naming another store was taken")
	}
	if exists(out) {
		t.Error("a refused set left files")
	}
}

// A store that is off makes no set and says why.
func TestHandSetOff(t *testing.T) {
	root := repoPages(t)
	configWith(t, root, "aurora", "enabled = true", "enabled = false\nreason = \"waiting for screenshots\"")
	in := t.TempDir()
	out := filepath.Join(t.TempDir(), "set")
	err := handCommand("aurora")([]string{"-root", root, "-out", out,
		rpmFile(t, in, "cbb-rustore-aurora-0.6.4-32bit.rpm"), rpmFile(t, in, "cbb-rustore-aurora-0.6.4-64bit.rpm")})
	if err != nil || exists(out) {
		t.Errorf("an aurora that is off: err %v, set made %v", err, exists(out))
	}
}

// checkHand holds the pages to RuStore's Aurora OS limits, each finding
// marked for its store.
func TestCheckHand(t *testing.T) {
	root := repoPages(t)
	if p := checkHand(root, 604); len(p) != 0 {
		t.Fatalf("good pages: %v", p)
	}
	dir := filepath.Join(root, handPages, "aurora", "ru-RU")
	write(t, filepath.Join(dir, "title.txt"), strings.Repeat("Clipboard ", 6)+"\n")
	pngFile(t, filepath.Join(dir, "images", "icon.png"), 216, 216)
	pngFile(t, filepath.Join(dir, "images", "phoneScreenshots", "3.png"), 800, 600)
	if err := os.RemoveAll(filepath.Join(root, handPages, "sailfish")); err != nil {
		t.Fatal(err)
	}
	got := strings.Join(checkHand(root, 604), "\n")
	for _, want := range []string{
		prechecked + "aurora " + filepath.Join(handPages, "aurora", "ru-RU") + "/title.txt: 59 characters",
		"the icon is 512 × 512",
		"800 × 600, RuStore asks for 9:16",
		prechecked + "sailfish " + filepath.Join(handPages, "sailfish") + ": no page",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("no %q in\n%s", want, got)
		}
	}
	if err := os.Remove(filepath.Join(dir, "changelogs", "604.txt")); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(checkHand(root, 604), "\n"); !strings.Contains(got, filepath.Join("changelogs", "604.txt")+" is missing") {
		t.Errorf("no notes: %s", got)
	}
}
