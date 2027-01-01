// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux || freebsd

package mediafile

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/vectortest"
)

// TestMediaFileVectors checks testdata/agent/mediafile.json: which parts
// make a copy of files, and where a part that arrives is saved.
func TestMediaFileVectors(t *testing.T) {
	vectortest.Check(t, "mediafile.json", map[string]any{
		"saved_name": savedNameVectors(),
		"collect":    collectVectors(t),
	})
}

// A savedNameVector is a part and the name it is saved under, null where it
// is refused.
type savedNameVector struct {
	Type string  `json:"type"`
	Path string  `json:"path"`
	Want *string `json:"want"`
}

func savedNameVectors() []savedNameVector {
	var v []savedNameVector
	for _, p := range []control.Part{
		{Path: "a"}, {Path: "a/b.txt"}, {Path: ""}, {Path: "../x"}, {Path: "/etc/x"}, {Path: "a/../b"}, {Path: "a//b"},
		{Path: "a/"}, {Path: "."}, {Path: `a\b`}, {Path: "a:b"}, {Path: "com0/con .txt"}, {Path: "NUL"}, {Path: "a\x00b"},
		{Path: "trailing."}, {Path: "a/trailing "}, {Path: "-rf"}, {Path: ".hidden"}, {Path: "αρχείο.txt"}, {Path: "line\nbreak"},
		{Type: "image/png"}, {Type: "image/jpeg"}, {Type: "image/gif"}, {Type: "text/html"}, {Type: "image/webp"},
		{Type: "image/png", Path: "../x"}, {Type: "IMAGE/PNG"}, {Type: "text/plain"},
	} {
		c := savedNameVector{Type: p.Type, Path: p.Path}
		if name, err := SavedName(p); err == nil {
			c.Want = &name
		}
		v = append(v, c)
	}
	return v
}

// An entry of a collectVector's folder: a folder, a link to To, or a file
// of Size bytes.
type entry struct {
	Path string `json:"path"`
	Kind string `json:"kind"`
	Size int64  `json:"size"`
	To   string `json:"to,omitempty"`
}

// A collectVector copies Paths of the folder that the examples share: the
// parts in their order and how many entries stay out, or null where it is
// refused. The person's own link to a folder is a copy of that folder; a
// link inside a copied folder stays out, wherever it leads.
type collectVector struct {
	Paths []string     `json:"paths"`
	Want  *collectWant `json:"want"`
}

type collectWant struct {
	Parts   []entry `json:"parts"`
	Skipped int     `json:"skipped"`
}

func collectVectors(t *testing.T) map[string]any {
	dir := func(path string) entry { return entry{Path: path, Kind: "dir"} }
	file := func(path string, size int64) entry { return entry{Path: path, Kind: "file", Size: size} }
	link := func(path, to string) entry { return entry{Path: path, Kind: "link", To: to} }
	entries := []entry{
		dir("trip"), dir("trip/day 1"), file("trip/day 1/a.jpg", 4), file("trip/notes.", 1),
		dir("trip/empty"), file("trip/Z", 0), file("trip/.hidden", 2),
		file("con.txt", 2), file("CON.TXT", 3), file("a:b", 1),
		dir("outside"), file("outside/key", 7),
		link("trip/to-day", "trip/day 1"), link("trip/to-outside", "outside"), link("trip/to-key", "outside/key"),
		link("trip/to-nothing", "gone"),
		link("to-trip", "trip"), link("to-con", "con.txt"), link("to-nothing", "gone"),
	}
	v := []collectVector{
		{Paths: []string{"trip", "con.txt"}},
		{Paths: []string{"con.txt"}},
		{Paths: []string{"a:b"}},
		{Paths: []string{"con.txt", "con.txt"}},
		{Paths: []string{"con.txt", "CON.TXT"}},
		{Paths: []string{"gone"}},
		{Paths: []string{"to-trip"}},
		{Paths: []string{"to-con"}},
		{Paths: []string{"to-nothing"}},
		{Paths: []string{}},
	}
	root := t.TempDir()
	for _, e := range entries {
		at := filepath.Join(root, e.Path)
		var err error
		switch e.Kind {
		case "dir":
			err = os.Mkdir(at, 0o700)
		case "link":
			err = os.Symlink(filepath.Join(root, e.To), at)
		default:
			err = os.WriteFile(at, make([]byte, e.Size), 0o600)
		}
		if err != nil {
			t.Fatal(err)
		}
	}
	for i := range v {
		c := &v[i]
		paths := make([]string, 0, len(c.Paths))
		for _, p := range c.Paths {
			paths = append(paths, filepath.Join(root, p))
		}
		parts, skipped, err := Collect(paths)
		if err != nil {
			continue
		}
		c.Want = &collectWant{Parts: []entry{}, Skipped: skipped}
		for _, p := range parts {
			kind := "file"
			if p.Dir {
				kind = "dir"
			}
			c.Want.Parts = append(c.Want.Parts, entry{Path: p.Path, Kind: kind, Size: p.Size})
		}
	}
	return map[string]any{"entries": entries, "cases": v}
}
