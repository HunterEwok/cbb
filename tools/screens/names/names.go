// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package names reads screens/names.json, writes the constants of each
// language from it, and checks that the names, the examples and
// docs/scenario.md have the same rows.
package names

import (
	"bytes"
	"encoding/json"
	"fmt"
	"regexp"
	"slices"
	"strings"
	"unicode"
)

const (
	source   = "screens/names.json"
	scenario = "docs/scenario.md"
	rust     = "screens/src/names.rs"
	swift    = "apps/ios/CBBKit/Sources/CBBScreens/Names.swift"
	kotlin   = "apps/android/kit/src/main/kotlin/tools/cbb/kit/Screens.kt"
	arkts    = "apps/harmony/entry/src/main/ets/core/Screens.ets"
	cpp      = "apps/silica/src/screennames.h"
	qml      = "apps/silica/qml/pages/screens.js"
	csharp   = "apps/windows/Core/Screens/Names.cs"
	license  = "// SPDX-License-Identifier: AGPL-3.0-only\n// Copyright (C) 2026 HunterEwok\n\n"
	written  = "// Written by go run ./tools/screens from screens/names.json; do not edit.\n\n"
)

// Source is screens/names.json.
type Source struct {
	Comment string   `json:"comment"`
	Screens []Screen `json:"screens"`
}

// A Screen of docs/scenario.md that the shared logic has.
type Screen struct {
	Name    string   `json:"name"`
	What    string   `json:"what"`
	Buttons []Button `json:"buttons"`
	// The rows that no example shows, each with the reason.
	Elsewhere map[string]string `json:"elsewhere"`
}

// A Button is named by its row and, where a row has several, by a word.
type Button struct {
	Name  string `json:"name"`
	Const string `json:"const"`
	What  string `json:"what"`
}

// Load reads the names.
func Load(read func(string) ([]byte, error)) (*Source, error) {
	text, err := read(source)
	if err != nil {
		return nil, err
	}
	var s Source
	d := json.NewDecoder(bytes.NewReader(text))
	d.DisallowUnknownFields()
	if err := d.Decode(&s); err != nil {
		return nil, fmt.Errorf("%s: %w", source, err)
	}
	return &s, nil
}

// Generate gives the files of each language by their paths.
func (s *Source) Generate() map[string][]byte {
	var rs, sw, kt, ts, cc, js, cs strings.Builder
	rs.WriteString(license + "//! The names of the screens and their buttons, by the rows of docs/scenario.md.\n" + written)
	sw.WriteString(license + "// The names of the screens and their buttons, by the rows of docs/scenario.md.\n" + written + "public enum Screens {\n")
	kt.WriteString(license + written + "package tools.cbb.kit\n\n/** The names of the screens and their buttons, by the rows of docs/scenario.md. */\nobject Screens {\n")
	ts.WriteString(license + "// The names of the screens and their buttons, by the rows of docs/scenario.md.\n" + written)
	cc.WriteString(license + "// The names of the screens and their buttons, by the rows of docs/scenario.md.\n" + written + "#pragma once\n\nnamespace Screen {\n\n")
	js.WriteString(license + "// The names of the screens and their buttons, by the rows of docs/scenario.md.\n" + written + ".pragma library\n\n")
	cs.WriteString(license + "// The names of the screens and their buttons, by the rows of docs/scenario.md.\n" + written + "namespace Cbb.Screens;\n\n")
	for i, screen := range s.Screens {
		if i > 0 {
			cc.WriteString("\n")
			js.WriteString("\n")
			cs.WriteString("\n")
			rs.WriteString("\n")
			sw.WriteString("\n")
			kt.WriteString("\n")
			ts.WriteString("\n")
		}
		fmt.Fprintf(&rs, "/// %s.\npub const %s: &str = %q;\n\n", screen.What, screen.Name, screen.Name)
		fmt.Fprintf(&rs, "/// The buttons of [`%s`].\npub mod %s {\n", screen.Name, rustName(screen.Name))
		fmt.Fprintf(&sw, "    /// %s.\n    public enum %s {\n        public static let name = %q\n", screen.What, screen.Name, screen.Name)
		fmt.Fprintf(&kt, "    /** %s. */\n    object %s {\n        const val name = %q\n", screen.What, screen.Name, screen.Name)
		// A class has a name of its own in JavaScript, so the screen's is screen.
		fmt.Fprintf(&ts, "// %s.\nexport class %s {\n  static readonly screen: string = '%s';\n", screen.What, screen.Name, screen.Name)
		fmt.Fprintf(&cc, "// %s.\nnamespace %s {\nconst char name[] = %q;\n", screen.What, screen.Name, screen.Name)
		fmt.Fprintf(&js, "// %s.\nvar %s = {\n    screen: %q", screen.What, screen.Name, screen.Name)
		// A class has no member of its own name in C#, so the screen's is Screen.
		fmt.Fprintf(&cs, "/// <summary>%s.</summary>\npublic static class %s\n{\n    public const string Screen = %q;\n", screen.What, screen.Name, screen.Name)
		for _, b := range screen.Buttons {
			fmt.Fprintf(&cs, "\n    /// <summary>%s.</summary>\n    public const string %s = %q;\n", b.What, strings.ToUpper(b.Const[:1])+b.Const[1:], b.Name)
			fmt.Fprintf(&cc, "// %s.\nconst char %s[] = %q;\n", b.What, cppName(b.Const), b.Name)
			fmt.Fprintf(&js, ",\n    // %s.\n    %s: %q", b.What, b.Const, b.Name)
			fmt.Fprintf(&rs, "    /// %s.\n    pub const %s: &str = %q;\n", b.What, snake(b.Const), b.Name)
			fmt.Fprintf(&sw, "        /// %s.\n        public static let %s = %q\n", b.What, b.Const, b.Name)
			fmt.Fprintf(&kt, "\n        /** %s. */\n        const val %s = %q\n", b.What, b.Const, b.Name)
			fmt.Fprintf(&ts, "  // %s.\n  static readonly %s: string = '%s';\n", b.What, b.Const, b.Name)
		}
		rs.WriteString("}\n")
		sw.WriteString("    }\n")
		kt.WriteString("    }\n")
		ts.WriteString("}\n")
		fmt.Fprintf(&cc, "} // namespace %s\n", screen.Name)
		js.WriteString("\n}\n")
		cs.WriteString("}\n")
	}
	cc.WriteString("\n} // namespace Screen\n")
	sw.WriteString("}\n")
	kt.WriteString("}\n")
	return map[string][]byte{rust: []byte(rs.String()), swift: []byte(sw.String()), kotlin: []byte(kt.String()), arkts: []byte(ts.String()),
		cpp: []byte(cc.String()), qml: []byte(js.String()), csharp: []byte(cs.String())}
}

// snake writes newKeySaved as NEW_KEY_SAVED.
func snake(s string) string {
	var out strings.Builder
	for _, r := range s {
		if unicode.IsUpper(r) {
			out.WriteByte('_')
		}
		out.WriteRune(unicode.ToUpper(r))
	}
	return out.String()
}

// rustName is the module of a screen; IN would be a word of the language.
func rustName(screen string) string {
	if screen == "IN" {
		return "r#in"
	}
	return strings.ToLower(screen)
}

// cppName is the constant of a button; delete is a word of the language.
func cppName(name string) string {
	if name == "delete" {
		return "delete_"
	}
	return name
}

// rowRE is the first cell of a row in a table of docs/scenario.md.
var rowRE = regexp.MustCompile(`(?m)^\| ([A-Z]{2}[0-9]+) \|`)

// Check says what does not fit together.
func Check(read func(string) ([]byte, error)) []string {
	src, err := Load(read)
	if err != nil {
		return []string{err.Error()}
	}
	var problems []string
	for path, want := range src.Generate() {
		have, _ := read(path)
		// Git gives a Windows checkout CR LF.
		if have = bytes.ReplaceAll(have, []byte("\r\n"), []byte("\n")); !bytes.Equal(have, want) {
			problems = append(problems, path+" is not what "+source+" makes: run go run ./tools/screens")
		}
	}
	text, err := read(scenario)
	if err != nil {
		return append(problems, err.Error())
	}
	var rows []string
	for _, m := range rowRE.FindAllStringSubmatch(string(text), -1) {
		rows = append(rows, m[1])
	}
	for _, screen := range src.Screens {
		problems = append(problems, screen.check(read, rows)...)
	}
	slices.Sort(problems)
	return problems
}

// check compares one screen with its rows and its examples.
func (s *Screen) check(read func(string) ([]byte, error), rows []string) []string {
	path := "screens/examples/" + strings.ToLower(s.Name) + ".json"
	text, err := read(path)
	if err != nil {
		return []string{err.Error()}
	}
	type step struct {
		In struct {
			Press struct {
				Button string `json:"button"`
			} `json:"press"`
		} `json:"in"`
	}
	var file struct {
		Begins   map[string][]json.RawMessage `json:"begins"`
		Examples []struct {
			Name  string   `json:"name"`
			Rows  []string `json:"rows"`
			Steps []step   `json:"steps"`
		} `json:"examples"`
	}
	if err := json.Unmarshal(text, &file); err != nil {
		return []string{path + ": " + err.Error()}
	}
	var problems []string
	shown, pressed := map[string]bool{}, map[string]bool{}
	for _, x := range file.Examples {
		for _, r := range x.Rows {
			shown[r] = true
			if !slices.Contains(rows, r) {
				problems = append(problems, fmt.Sprintf("%s: %q shows %s, which %s does not have", path, x.Name, r, scenario))
			}
		}
		for _, st := range x.Steps {
			pressed[st.In.Press.Button] = true
		}
	}
	for _, r := range rows {
		if !strings.HasPrefix(r, s.Name) {
			continue
		}
		why, elsewhere := s.Elsewhere[r]
		switch {
		case shown[r] && elsewhere:
			problems = append(problems, fmt.Sprintf("%s: %s has an example, and %s says %q", path, r, source, why))
		case !shown[r] && why == "":
			problems = append(problems, fmt.Sprintf("%s: %s of %s has no example", path, r, scenario))
		}
	}
	for r := range s.Elsewhere {
		if !slices.Contains(rows, r) {
			problems = append(problems, fmt.Sprintf("%s: %s is no row of %s", source, r, scenario))
		}
	}
	for _, b := range s.Buttons {
		if row, _, _ := strings.Cut(b.Name, "."); !slices.Contains(rows, row) {
			problems = append(problems, fmt.Sprintf("%s: %s is no row of %s", source, b.Name, scenario))
		}
		if !pressed[b.Name] {
			problems = append(problems, fmt.Sprintf("%s: no example presses %s", path, b.Name))
		}
	}
	return problems
}
