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
		{Path: "trailing."}, {Path: "a/trailing "}, {Path: "-rf"}, {Path: ".hidden"}, {Path: "файл.txt"}, {Path: "line\nbreak"},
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

// An entry of a collectVector's folder: a folder, a link, or a file of
// Size bytes.
type entry struct {
	Path string `json:"path"`
	Kind string `json:"kind"`
	Size int64  `json:"size"`
}

// A collectVector copies Paths of a folder that holds Entries: the parts in
// their order and how many entries stay out, or null where it is refused.
// A copied link to a folder is not here: Go sends nothing of it, and the
// Rust agent, as cbb copy, the folder that it names.
type collectVector struct {
	Entries []entry      `json:"entries"`
	Paths   []string     `json:"paths"`
	Want    *collectWant `json:"want"`
}

type collectWant struct {
	Parts   []entry `json:"parts"`
	Skipped int     `json:"skipped"`
}

func collectVectors(t *testing.T) []collectVector {
	trip := []entry{
		{"trip", "dir", 0}, {"trip/day 1", "dir", 0}, {"trip/day 1/a.jpg", "file", 4}, {"trip/notes.", "file", 1},
		{"trip/link", "link", 0}, {"trip/empty", "dir", 0}, {"trip/Z", "file", 0}, {"trip/.hidden", "file", 2},
		{"con.txt", "file", 2}, {"CON.TXT", "file", 3}, {"a:b", "file", 1},
	}
	v := []collectVector{
		{Entries: trip, Paths: []string{"trip", "con.txt"}},
		{Entries: trip, Paths: []string{"con.txt"}},
		{Entries: trip, Paths: []string{"a:b"}},
		{Entries: trip, Paths: []string{"con.txt", "con.txt"}},
		{Entries: trip, Paths: []string{"con.txt", "CON.TXT"}},
		{Entries: trip, Paths: []string{"gone"}},
		{Entries: trip, Paths: []string{}},
	}
	for i := range v {
		c := &v[i]
		dir := t.TempDir()
		for _, e := range c.Entries {
			at := filepath.Join(dir, e.Path)
			var err error
			switch e.Kind {
			case "dir":
				err = os.Mkdir(at, 0o700)
			case "link":
				err = os.Symlink(filepath.Join(dir, "trip"), at)
			default:
				err = os.WriteFile(at, make([]byte, e.Size), 0o600)
			}
			if err != nil {
				t.Fatal(err)
			}
		}
		paths := make([]string, 0, len(c.Paths))
		for _, p := range c.Paths {
			paths = append(paths, filepath.Join(dir, p))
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
			c.Want.Parts = append(c.Want.Parts, entry{p.Path, kind, p.Size})
		}
	}
	return v
}
