// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package mediafile

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/clip"
	"github.com/HunterEwok/cbb/internal/control"
)

func TestCollect(t *testing.T) {
	dir := t.TempDir()
	tree := filepath.Join(dir, "trip")
	if err := os.MkdirAll(filepath.Join(tree, "day 1"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(tree, "day 1", "a.jpg"), []byte("jpeg"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(tree, "notes."), []byte("x"), 0o644); err != nil {
		t.Fatal(err)
	} // Windows cannot hold this name
	single := filepath.Join(dir, "con.txt")
	if err := os.WriteFile(single, []byte("hi"), 0o644); err != nil {
		t.Fatal(err)
	}
	links := 0
	if runtime.GOOS != "windows" {
		if err := os.Symlink("/etc/passwd", filepath.Join(tree, "link")); err != nil {
			t.Fatal(err)
		}
		links = 1
	}
	parts, skipped, err := Collect([]string{tree, single})
	if err != nil {
		t.Fatal(err)
	}
	if skipped != links {
		t.Errorf("left out %d, want %d", skipped, links)
	}
	notes := "trip/notes._"
	if runtime.GOOS == "windows" {
		notes = "trip/notes" // Windows drops the trailing dot when it creates the file
	}
	want := []control.Part{{Path: "trip", Dir: true}, {Path: "trip/day 1", Dir: true}, {Path: "trip/day 1/a.jpg", Size: 4}, {Path: notes, Size: 1}, {Path: "con_.txt", Size: 2}}
	if len(parts) != len(want) {
		t.Fatalf("parts %+v", parts)
	}
	for i, p := range parts {
		if p.Part != want[i] {
			t.Errorf("part %d = %+v, want %+v", i, p.Part, want[i])
		}
	}
	if _, _, err := Collect([]string{single, single}); err == nil {
		t.Error("the same file twice was taken")
	}
	for _, p := range []control.Part{{Path: "../x"}, {Path: "/etc/x"}, {Type: "image/webp"}} {
		if _, err := SavedName(p); err == nil {
			t.Errorf("SavedName(%+v) succeeded", p)
		}
	}
	if name, err := SavedName(control.Part{Type: "image/png"}); err != nil || name != "image.png" {
		t.Errorf("savedName of an image = %q, %v", name, err)
	}
}

// TestCollectFollowsACopiedLink: a link the user copied goes as what it
// leads to, a folder with its tree, under the link's own name; a link inside
// that folder is still left out.
func TestCollectFollowsACopiedLink(t *testing.T) {
	dir := t.TempDir()
	tree := filepath.Join(dir, "trip")
	if err := os.Mkdir(tree, 0o755); err != nil {
		t.Fatal(err)
	}
	file := filepath.Join(tree, "a.jpg")
	if err := os.WriteFile(file, []byte("jpeg"), 0o600); err != nil {
		t.Fatal(err)
	}
	toFolder, toFile := filepath.Join(dir, "latest"), filepath.Join(dir, "cover.jpg")
	for link, to := range map[string]string{toFolder: tree, toFile: file, filepath.Join(tree, "inside"): dir} {
		if err := os.Symlink(to, link); err != nil {
			if runtime.GOOS == "windows" {
				return // Windows lets only some users make links
			}
			t.Fatal(err)
		}
	}
	parts, skipped, err := Collect([]string{toFolder, toFile})
	if err != nil {
		t.Fatal(err)
	}
	want := []control.Part{{Path: "latest", Dir: true}, {Path: "latest/a.jpg", Size: 4}, {Path: "cover.jpg", Size: 4}}
	var got []control.Part
	for _, p := range parts {
		got = append(got, p.Part)
	}
	if !slices.Equal(got, want) {
		t.Errorf("parts %+v, want %+v", got, want)
	}
	if skipped != 1 {
		t.Errorf("left out %d, want the one link inside the folder", skipped)
	}
}

// TestCollectRefuses: a copy of more than 10 000 files and folders, or of
// names longer than 2 MiB together (docs/protocol.md, media::MAX_PARTS and
// media::MAX_PATHS), or of a path that is not there is refused.
func TestCollectRefuses(t *testing.T) {
	many := t.TempDir()
	for i := range clip.MaxParts { // with the folder itself, one more
		if err := os.WriteFile(filepath.Join(many, fmt.Sprintf("%05d", i)), nil, 0o600); err != nil {
			t.Fatal(err)
		}
	}
	if _, _, err := Collect([]string{many}); err == nil || !strings.Contains(err.Error(), "at most") {
		t.Errorf("%d files and their folder: %v", clip.MaxParts, err)
	}
	long := t.TempDir()
	name := strings.Repeat("n", 250)
	for i := range clip.MaxPaths/len(name) + 1 { // each name and its folder's longer than name
		if err := os.WriteFile(filepath.Join(long, fmt.Sprintf("%s%05d", name, i)), nil, 0o600); err != nil {
			t.Fatal(err)
		}
	}
	if _, _, err := Collect([]string{long}); err == nil || !strings.Contains(err.Error(), "too long together") {
		t.Errorf("long names: %v", err)
	}
	if _, _, err := Collect([]string{filepath.Join(t.TempDir(), "gone")}); err == nil {
		t.Error("collected a path that is not there")
	}
	twice := t.TempDir()
	if err := os.WriteFile(filepath.Join(twice, "a"), nil, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, _, err := Collect([]string{twice, twice}); err == nil || !strings.Contains(err.Error(), "two files would be") {
		t.Errorf("one folder twice: %v", err)
	}
}
