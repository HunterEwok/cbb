// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
)

// The hard gates hold from the first day, with no floor to fall to: every
// closed audit finding has a test, and the mutation runs leave no survivor
// the known list does not name. A gate whose inputs are missing is
// not measured.

// gate is one row of the gates' table.
type gate struct {
	name    string
	met, of int
	missing []string // what fails it, named in the table
	note    string   // why it is not measured
}

func (g gate) failed() bool { return g.note == "" && len(g.missing) > 0 }

// finding is one row of testdata/audit/closed.json: a closed finding's
// opaque id and the tests that hold it closed.
type finding struct {
	ID    string        `json:"id"`
	Tests []findingTest `json:"tests"`
}

type findingTest struct {
	Lang string `json:"lang"`
	File string `json:"file"`
	Name string `json:"name"`
}

// testDecl is how each language declares a test of that name.
var testDecl = map[string]func(name string) *regexp.Regexp{
	"go": func(n string) *regexp.Regexp { return regexp.MustCompile(`(?m)^func ` + regexp.QuoteMeta(n) + `\(`) },
	"rust": func(n string) *regexp.Regexp {
		return regexp.MustCompile(`\bfn ` + regexp.QuoteMeta(n) + `\s*(<[^>]*>)?\(`)
	},
	"swift": func(n string) *regexp.Regexp { return regexp.MustCompile(`\bfunc ` + regexp.QuoteMeta(n) + `\s*\(`) },
	"kotlin": func(n string) *regexp.Regexp {
		return regexp.MustCompile("\\bfun (" + regexp.QuoteMeta(n) + "|`" + regexp.QuoteMeta(n) + "`)\\s*\\(")
	},
	// ArkTS under Hypium: it('name', level, fn).
	"ets": func(n string) *regexp.Regexp { return regexp.MustCompile(`\bit\('` + regexp.QuoteMeta(n) + `',`) },
}

// auditGate checks that each closed finding names at least one test and that
// each named test is declared in its file, the paths taken from root.
func auditGate(file, root string) (gate, error) {
	g := gate{name: "closed audit findings with a test"}
	b, err := os.ReadFile(file)
	if err != nil {
		return g, err
	}
	var list []finding
	dec := json.NewDecoder(strings.NewReader(string(b)))
	dec.DisallowUnknownFields()
	if err := dec.Decode(&list); err != nil {
		return g, fmt.Errorf("%s: %w", file, err)
	}
	seen := map[string]bool{}
	sources := map[string]string{}
	for _, f := range list {
		if f.ID == "" || seen[f.ID] {
			return g, fmt.Errorf("%s: an empty or repeated id %q", file, f.ID)
		}
		seen[f.ID] = true
		g.of++
		ok := len(f.Tests) > 0
		for _, t := range f.Tests {
			decl := testDecl[t.Lang]
			if decl == nil {
				return g, fmt.Errorf("%s: %s: unknown lang %q", file, f.ID, t.Lang)
			}
			src, read := sources[t.File]
			if !read {
				b, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(t.File)))
				if err == nil {
					src = string(b)
				}
				sources[t.File] = src
			}
			if !decl(t.Name).MatchString(src) {
				ok = false
				g.missing = append(g.missing, fmt.Sprintf("%s: %s %s", f.ID, t.File, t.Name))
			}
		}
		if ok {
			g.met++
		}
	}
	return g, nil
}

var mutantPlace = regexp.MustCompile(`^([^:]+):[0-9]+:[0-9]+: `)

// mutantsGate counts the survivors in missed (cargo mutants' missed.txt)
// that known (tools/mutants/missed.txt) does not name, as check.sh does:
// without line and column, a survivor counted as often as it appears.
func mutantsGate(missed, known string) (gate, error) {
	g := gate{name: "surviving mutants the known list names"}
	m, err := os.ReadFile(missed)
	if err != nil {
		return g, err
	}
	k, err := os.ReadFile(known)
	if err != nil {
		return g, err
	}
	names := map[string]int{}
	for _, l := range strings.Split(string(k), "\n") {
		if l != "" && !strings.HasPrefix(l, "#") {
			names[l]++
		}
	}
	for _, l := range strings.Split(string(m), "\n") {
		if l == "" {
			continue
		}
		l = mutantPlace.ReplaceAllString(l, "$1: ")
		g.of++
		if names[l] > 0 {
			names[l]--
			g.met++
		} else {
			g.missing = append(g.missing, l)
		}
	}
	return g, nil
}

// gatesReport writes the gates' table.
func gatesReport(gates []gate) string {
	if len(gates) == 0 {
		return ""
	}
	var b strings.Builder
	b.WriteString("\n## Hard gates\n\n| Gate | Met | Of | |\n|---|---:|---:|---|\n")
	for _, g := range gates {
		switch {
		case g.note != "":
			fmt.Fprintf(&b, "| %s | | | not measured: %s |\n", g.name, g.note)
		case g.failed():
			fmt.Fprintf(&b, "| %s | %d | %d | failed: %s |\n", g.name, g.met, g.of, strings.Join(g.missing, "; "))
		default:
			fmt.Fprintf(&b, "| %s | %d | %d | ok |\n", g.name, g.met, g.of)
		}
	}
	return b.String()
}
