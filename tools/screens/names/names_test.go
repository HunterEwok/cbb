// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package names

import (
	"errors"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func TestTheRepositoryFits(t *testing.T) {
	read := func(path string) ([]byte, error) { return os.ReadFile(filepath.Join("../../..", path)) }
	for _, p := range Check(read) {
		t.Error(p)
	}
}

func TestWhatDoesNotFitIsSaid(t *testing.T) {
	files := map[string]string{
		source: `{"screens": [{"name": "MV", "what": "Move", "elsewhere": {"MV3": "the engine", "MV9": "gone"}, "buttons": [
			{"name": "MV1.sheet", "const": "keySheet", "what": "A key"}, {"name": "MV7", "const": "cancel", "what": "Leave"}]}]}`,
		scenario:                   "| MV1 | a | b |\n| MV2 | a | b |\n| MV3 | a | b |\n| AD1 | a | b |\n",
		"screens/examples/mv.json": `{"examples": [{"name": "one", "rows": ["MV1", "MV5"], "steps": [{"in": {"press": {"button": "MV1.sheet"}}}]}]}`,
	}
	read := func(path string) ([]byte, error) {
		if text, ok := files[path]; ok {
			return []byte(text), nil
		}
		return nil, errors.New("no " + path)
	}
	src, err := Load(read)
	if err != nil {
		t.Fatal(err)
	}
	for path, text := range src.Generate() {
		files[path] = string(text)
	}
	if s := files[rust]; !strings.Contains(s, `pub const KEY_SHEET: &str = "MV1.sheet";`) {
		t.Errorf("the constants of Rust: %s", s)
	}
	if s := files[swift]; !strings.Contains(s, `public static let keySheet = "MV1.sheet"`) {
		t.Errorf("the constants of Swift: %s", s)
	}
	if s := files[kotlin]; !strings.Contains(s, `const val keySheet = "MV1.sheet"`) {
		t.Errorf("the constants of Kotlin: %s", s)
	}
	if s := files[arkts]; !strings.Contains(s, `static readonly keySheet: string = 'MV1.sheet';`) {
		t.Errorf("the constants of ArkTS: %s", s)
	}
	if s := files[cpp]; !strings.Contains(s, `const char keySheet[] = "MV1.sheet";`) {
		t.Errorf("the constants of C++: %s", s)
	}
	if s := files[qml]; !strings.Contains(s, `keySheet: "MV1.sheet"`) {
		t.Errorf("the constants of QML: %s", s)
	}
	if s := files[csharp]; !strings.Contains(s, `public const string KeySheet = "MV1.sheet";`) {
		t.Errorf("the constants of C#: %s", s)
	}
	want := []string{
		"MV2 of docs/scenario.md has no example", "shows MV5, which", "no example presses MV7", "MV7 is no row", "MV9 is no row",
	}
	got := Check(read)
	for _, path := range []string{rust, swift} {
		files[path] = strings.ReplaceAll(files[path], "\n", "\r\n")
	}
	if windows := Check(read); !slices.Equal(windows, got) {
		t.Errorf("in a checkout of Windows: %q", windows)
	}
	for _, w := range want {
		if !slices.ContainsFunc(got, func(p string) bool { return strings.Contains(p, w) }) {
			t.Errorf("nothing says %q: %q", w, got)
		}
	}
	if len(got) != len(want) {
		t.Errorf("%d problems, not %d: %q", len(got), len(want), got)
	}
	files[swift] += "x"
	if got := Check(read); !slices.ContainsFunc(got, func(p string) bool { return strings.Contains(p, swift) }) {
		t.Errorf("a changed file is not said: %q", got)
	}
}
