// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package qml checks the sources of the Aurora app that no compiler checks
// before a phone runs them: its texts by name, and the JavaScript of Qt 5.6.
package qml

import (
	"encoding/json"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// sources reads the files under dir with one of the endings, by their paths
// from the app's folder, without the lines that are comments.
func sources(t *testing.T, dir string, endings ...string) map[string]string {
	t.Helper()
	comment := regexp.MustCompile(`(?m)^\s*//.*$`)
	out := map[string]string{}
	err := filepath.WalkDir(filepath.Join("../..", dir), func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		for _, e := range endings {
			if strings.HasSuffix(path, e) {
				b, err := os.ReadFile(path)
				if err != nil {
					return err
				}
				out[strings.TrimPrefix(filepath.ToSlash(path), "../../")] = comment.ReplaceAllString(string(b), "")
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(out) == 0 {
		t.Fatalf("nothing in %s", dir)
	}
	return out
}

// texts are the names of the app's texts in apps/l10n.
func texts(t *testing.T) map[string]bool {
	t.Helper()
	b, err := os.ReadFile("../../../l10n/en.json")
	if err != nil {
		t.Fatal(err)
	}
	var all map[string]struct {
		In []string `json:"in"`
	}
	if err := json.Unmarshal(b, &all); err != nil {
		t.Fatal(err)
	}
	out := map[string]bool{}
	for _, text := range all {
		for _, at := range text.In {
			if name, ok := strings.CutPrefix(at, "aurora:"); ok {
				out[name] = true
			}
		}
	}
	if len(out) == 0 {
		t.Fatal("the catalog names no text of the app")
	}
	return out
}

var (
	// A text by its name, in QML (text.js) and in C++ (text.h).
	asked   = regexp.MustCompile(`\bT\.t\(|\bText::of\(|\bQT_TRID_NOOP\(`)
	literal = regexp.MustCompile(`"([a-z][a-z0-9_]*)"(\s*\+)?`)
)

// named gives the names that the calls of s ask for, a part of one that the
// code puts together with its "+".
func named(s string) []string {
	var out []string
	for _, at := range asked.FindAllStringIndex(s, -1) {
		depth, end := 1, at[1]
		for ; end < len(s) && depth > 0; end++ {
			switch s[end] {
			case '(', '[', '{':
				depth++
			case ')', ']', '}':
				depth--
			case ',':
				if depth == 1 {
					depth = 0
				}
			}
		}
		first := s[at[1]:end]
		for _, m := range literal.FindAllStringSubmatchIndex(first, -1) {
			// What a condition compares is no text.
			if before := strings.TrimRight(first[:m[0]], " "); strings.HasSuffix(before, "==") || strings.HasSuffix(before, "(") {
				continue
			}
			name := first[m[2]:m[3]]
			if m[4] >= 0 {
				name += "+"
			}
			out = append(out, name)
		}
	}
	return out
}

func TestNamed(t *testing.T) {
	got := strings.Join(named(`x: T.t("a_b", f("c")); y: T.t(s === "d" ? "e" : "f"); z: T.t("g_" + k) + Text::of("h", {"i"})`), " ")
	if want := "a_b e f g_+ h"; got != want {
		t.Errorf("got %q, want %q", got, want)
	}
}

// Each text that the app asks for has its words, and no words stay behind for a
// text that it does not ask for.
func TestTheTextsOfTheApp(t *testing.T) {
	known := texts(t)
	files := sources(t, "src", ".cpp", ".h")
	for path, s := range sources(t, "qml", ".qml", ".js") {
		files[path] = s
	}
	var quoted strings.Builder
	var starts []string
	for path, s := range files {
		for _, name := range named(s) {
			if start, ok := strings.CutSuffix(name, "+"); ok {
				starts = append(starts, start)
			} else if !known[name] {
				t.Errorf("%s asks for the text %q, which apps/l10n/en.json does not have", path, name)
			}
		}
		quoted.WriteString(s)
	}
	all := quoted.String()
	for name := range known {
		used := strings.Contains(all, `"`+name+`"`)
		for _, start := range starts {
			used = used || strings.HasPrefix(name, start)
		}
		if !used {
			t.Errorf("the app does not use its text aurora:%s", name)
		}
	}
}

// What the phones' Qt 5.6 does not read, and the computer's newer Qt, which
// runs the app's tests, does.
func TestTheLanguageOfQt56(t *testing.T) {
	newer := map[string]*regexp.Regexp{
		"an arrow function":                     regexp.MustCompile(`=>`),
		"let or const":                          regexp.MustCompile(`(?m)(^|[;{(])\s*(let|const)\s+[\w{\[]`),
		"a template string":                     regexp.MustCompile("`"),
		"?? or ?.":                              regexp.MustCompile(`\?\?|\?\.[A-Za-z_\[(]`),
		"a spread":                              regexp.MustCompile(`\.\.\.[A-Za-z_\[]`),
		"Qt.callLater":                          regexp.MustCompile(`Qt\.callLater`),
		"a method of a newer JavaScript":        regexp.MustCompile(`\.(includes|find|findIndex|flat|flatMap|padStart|padEnd|repeat|startsWith|endsWith)\(|Object\.(assign|entries|values)\(|Array\.(from|of)\(`),
		"a for…of loop":                         regexp.MustCompile(`for\s*\(\s*(var\s+)?\w+\s+of\s`),
		"function onFoo() in a Connections":     regexp.MustCompile(`(?m)^\s*function on[A-Z]\w*\(`),
		"a module newer than that Qt":           regexp.MustCompile(`(?m)^import QtQuick 2\.([7-9]|1\d)|^import QtMultimedia 5\.([7-9]|1\d)|^import QtQuick\.(Controls|Layouts)|^import QtQml 2\.([3-9]|1\d)`),
		"a required property or a typed method": regexp.MustCompile(`(?m)^\s*required property|^\s*function \w+\([^)]*:\s*\w`),
	}
	// A string of the code, in which all of it may stand.
	text := regexp.MustCompile(`"(\\.|[^"\\\n])*"`)
	for path, s := range sources(t, "qml", ".qml", ".js") {
		s = text.ReplaceAllString(s, `""`)
		for what, re := range newer {
			for _, at := range re.FindAllStringIndex(s, -1) {
				// The page stack of Silica has a find of its own.
				if strings.HasPrefix(s[at[0]:], ".find(") && (strings.HasSuffix(s[:at[0]], "stack") || strings.HasSuffix(s[:at[0]], "pageStack") || strings.HasSuffix(s[:at[0]], "Arrange")) {
					continue
				}
				t.Errorf("%s has %s: %q", path, what, strings.TrimSpace(s[at[0]:at[1]]))
			}
		}
	}
}
