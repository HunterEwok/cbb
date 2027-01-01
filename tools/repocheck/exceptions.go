// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"fmt"
	"path"
	"regexp"
	"sort"
	"strings"
	"time"

	"github.com/BurntSushi/toml"
)

// exceptionsFile lists every place where the repository steps around one of
// its own checks: a test that is skipped or left out, a lint that is turned
// off, an advisory let through, a dependency held back, a workaround. Each
// entry says why and when to look again (CONTRIBUTING.md, "Exceptions").
const exceptionsFile = "exceptions.toml"

// exception is one entry of exceptions.toml: count places of one kind in one
// file, named by what (a test, a lint, an advisory, a dependency or a word).
type exception struct {
	Kind   string    `toml:"kind"`
	File   string    `toml:"file"`
	What   string    `toml:"what"`
	Count  int       `toml:"count"`
	Reason string    `toml:"reason"`
	Runs   string    `toml:"runs"`
	Review time.Time `toml:"review"`
}

// exceptionKinds are the kinds of exception, with what each one names. A
// skipped test also says where it does run: a test that runs nowhere is
// dead and goes. A kind found outside the repository's files (elsewhere)
// is checked by the tool that finds it, such as tools/mobsf in CI.
var exceptionKinds = map[string]struct {
	about     string
	runs      bool
	elsewhere bool
}{
	"rust-ignore": {"a Rust test marked #[ignore], also by cfg_attr, by its name", true, false},
	"go-skip":     {"a call of t.Skip in a Go function, by its name", true, false},
	"kotlin-skip": {"an @Ignore or assume in a Kotlin test, by its name", true, false},
	"swift-skip":  {"an XCTSkip in a Swift test, by its name", true, false},
	"rust-allow":  {"a Rust #[allow] or #[expect], by its lint", false, false},
	"lint":        {"a linter turned off in place, by its tool and rule", false, false},
	"workaround":  {"a comment that names a workaround, by its word", false, false},
	"osv":         {"an advisory that OSV-Scanner lets pass, by its id", false, false},
	"dependabot":  {"a dependency that Dependabot holds back, by its name", false, false},
	"deny-git":    {"a git source that cargo-deny allows, by its address", false, false},
	"ci-continue": {"a CI step or job that may fail, by continue-on-error", false, false},
	"goleak":      {"a goroutine that goleak lets outlive the tests, by its function", false, false},
	"mobsf":       {"a finding of high severity MobSF makes in the Android apps, by its key (tools/mobsf)", false, true},
	"long-page":   {"a documentation page longer than 500 lines (CONTRIBUTING.md, \"Documentation\")", false, false},
}

// docPageLines is the most lines a documentation page may have: a page
// that grows past it is split into pages a reader can take in one sitting
// (CONTRIBUTING.md, "Documentation").
const docPageLines = 500

// docPage tells whether a file is a page of the documentation whose length
// counts: the pages of docs/ and the Markdown files at the top of the
// repository, but not the changelog, whose history only grows.
func docPage(name string) bool {
	if path.Ext(name) != ".md" || name == "CHANGELOG.md" {
		return false
	}
	return strings.HasPrefix(name, "docs/") || !strings.Contains(name, "/")
}

// exceptionKey names the places that one entry covers.
type exceptionKey struct{ kind, file, what string }

func (k exceptionKey) String() string { return k.file + ": " + k.kind + " " + k.what }

// ignoreIf is #[cfg_attr(…, ignore)], on one line or on several. The word
// counts as the attribute only outside the texts in quotes.
const ignoreIf = `#\[\s*cfg_attr\s*\((?:[^\]"]|"(?:[^"\\]|\\.)*")*,\s*ignore\b(?:[^\]"]|"(?:[^"\\]|\\.)*")*\]`

var (
	rustIgnore    = regexp.MustCompile(`#\[\s*ignore\b[^\]]*\]|` + ignoreIf)
	rustIgnoreIf  = regexp.MustCompile(ignoreIf)
	rustFnAfter   = regexp.MustCompile(`\bfn\s+(\w+)`)
	rustAllow     = regexp.MustCompile(`#!?\[\s*(?:allow|expect)\s*\(([^)]*)\)`)
	goSkip        = regexp.MustCompile(`\b(?:t|tb|b|f)\.Skip(?:f|Now)?\s*\(`)
	goFunc        = regexp.MustCompile(`(?m)^func\s+(?:\([^)]*\)\s*)?(\w+)`)
	kotlinSkip    = regexp.MustCompile(`@Ignore\b|@Disabled\b|\bassume(?:True|False|That|NotNull)\s*\(`)
	kotlinFun     = regexp.MustCompile("\\bfun\\s+(`[^`]+`|\\w+)")
	swiftSkip     = regexp.MustCompile(`\bXCTSkip(?:If|Unless)?\b`)
	swiftFunc     = regexp.MustCompile(`\bfunc\s+(\w+)`)
	workaroundRe  = regexp.MustCompile(`(?i)\b(workaround|work around|hack|kludge|stopgap|temporarily|for now|temporary (?:fix|solution|measure))\b`)
	ciContinue    = regexp.MustCompile(`(?m)^\s*continue-on-error\s*:\s*(\S+)`)
	goleakIgnore  = regexp.MustCompile(`goleak\.Ignore(?:Top|Any)Function\(\s*"([^"]+)"`)
	dependabotDep = regexp.MustCompile(`^\s*-\s*dependency-name:\s*"?([^"\s]+)"?`)
)

// lintMarks are the ways a linter is turned off in place, each with how its
// rule is named.
var lintMarks = []struct {
	re   *regexp.Regexp
	name func(m []string) string
}{
	{regexp.MustCompile(`//\s*nolint(?::([\w,-]+))?`), func(m []string) string { return "nolint:" + or(m[1], "all") }},
	{regexp.MustCompile(`//lint:ignore\s+(\S+)`), func(m []string) string { return "lint:ignore " + m[1] }},
	{regexp.MustCompile(`@(?:file:)?Suppress(?:Lint)?\(([^)]*)\)`), func(m []string) string { return "Suppress " + unquote(m[1]) }},
	{regexp.MustCompile(`swiftlint:disable(?::next|:this|:previous)?\s+(\S+)`), func(m []string) string { return "swiftlint " + m[1] }},
	{regexp.MustCompile(`eslint-disable(?:-next-line|-line)?(?:\s+([\w/@,-]+))?`), func(m []string) string { return "eslint " + or(m[1], "all") }},
	{regexp.MustCompile(`\bNOLINT(?:NEXTLINE)?(?:\(([^)]*)\))?`), func(m []string) string { return "NOLINT " + or(m[1], "all") }},
	{regexp.MustCompile(`#\s*noqa(?::\s*([\w,]+))?`), func(m []string) string { return "noqa " + or(m[1], "all") }},
	{regexp.MustCompile(`@ts-(?:ignore|nocheck|expect-error)`), func(m []string) string { return strings.TrimPrefix(m[0], "@") }},
	{regexp.MustCompile(`shellcheck\s+disable=([\w,]+)`), func(m []string) string { return "shellcheck " + m[1] }},
}

func or(s, def string) string {
	if s == "" {
		return def
	}
	return s
}

func unquote(s string) string {
	s = strings.NewReplacer(`"`, "", " ", "").Replace(s)
	return s
}

// generatedFiles are files that a tool writes whole and nobody edits, which
// carry no marker: the Gradle wrapper's script and protobuf.js's output for
// the HarmonyOS app (apps/harmony/api/gen.sh).
var generatedFiles = map[string]bool{
	"apps/android/gradlew":                       true,
	"apps/harmony/entry/src/main/ets/api/cbb.js": true,
}

// exceptionScanned tells whether a file's places count: product and test
// code, scripts and CI, but not the code copied from other projects or
// generated, the documentation, the translations, exceptions.toml and the
// check itself, whose patterns name what it looks for.
func exceptionScanned(name string, data []byte) bool {
	if strings.Contains(name, "third_party/") || name == exceptionsFile || generatedFiles[name] ||
		name == "tools/repocheck/exceptions.go" || name == "tools/repocheck/exceptions_test.go" {
		return false
	}
	head := data[:min(len(data), 512)]
	if bytes.Contains(head, []byte("DO NOT EDIT")) || bytes.Contains(head, []byte("@generated")) {
		return false
	}
	switch path.Ext(name) {
	case ".md", ".json", ".lock", ".xcstrings", ".tsv", ".txt", ".svg", ".html", ".css", ".xml", ".ts", ".po":
		return false
	}
	return !strings.HasPrefix(name, "docs/") && !strings.HasPrefix(name, "site/")
}

// scanExceptions counts the exceptions in the files, by the entry that
// would cover them.
func scanExceptions(files map[string][]byte) (map[exceptionKey]int, error) {
	out := map[exceptionKey]int{}
	add := func(kind, file, what string) { out[exceptionKey{kind, file, what}]++ }
	for name, data := range files {
		if bytes.IndexByte(data, 0) >= 0 {
			continue
		}
		if docPage(name) && bytes.Count(data, []byte("\n")) > docPageLines {
			add("long-page", name, "lines")
		}
		switch {
		case path.Base(name) == "osv-scanner.toml":
			var c struct {
				IgnoredVulns []struct {
					ID string `toml:"id"`
				}
			}
			if _, err := toml.Decode(string(data), &c); err != nil {
				return nil, fmt.Errorf("%s: %w", name, err)
			}
			for _, v := range c.IgnoredVulns {
				add("osv", name, v.ID)
			}
			continue
		case path.Base(name) == "deny.toml":
			var c struct {
				Sources struct {
					AllowGit []string `toml:"allow-git"`
				} `toml:"sources"`
			}
			if _, err := toml.Decode(string(data), &c); err != nil {
				return nil, fmt.Errorf("%s: %w", name, err)
			}
			for _, u := range c.Sources.AllowGit {
				add("deny-git", name, u)
			}
			continue
		case name == ".github/dependabot.yml":
			for _, dep := range dependabotHeld(string(data)) {
				add("dependabot", name, dep)
			}
			continue
		}
		if !exceptionScanned(name, data) {
			continue
		}
		src := string(data)
		if strings.HasPrefix(name, ".github/") && (strings.HasSuffix(name, ".yml") || strings.HasSuffix(name, ".yaml")) {
			for _, m := range ciContinue.FindAllStringSubmatch(src, -1) {
				if m[1] != "false" {
					add("ci-continue", name, "continue-on-error")
				}
			}
		}
		switch {
		case strings.HasSuffix(name, ".rs"):
			for _, at := range rustIgnore.FindAllStringIndex(src, -1) {
				what := "?"
				if m := rustFnAfter.FindStringSubmatch(src[at[1]:]); m != nil {
					what = m[1]
				}
				add("rust-ignore", name, what)
			}
			for _, m := range rustAllow.FindAllStringSubmatch(src, -1) {
				for _, lint := range strings.Split(m[1], ",") {
					if lint = strings.TrimSpace(lint); lint != "" && !strings.HasPrefix(lint, "reason") {
						add("rust-allow", name, lint)
					}
				}
			}
		case strings.HasSuffix(name, ".go"):
			for _, at := range goSkip.FindAllStringIndex(src, -1) {
				add("go-skip", name, lastName(goFunc, src[:at[0]]))
			}
			for _, m := range goleakIgnore.FindAllStringSubmatch(src, -1) {
				add("goleak", name, m[1])
			}
		case strings.HasSuffix(name, ".kt") && (strings.Contains(name, "/src/test/") || strings.Contains(name, "/src/androidTest/")):
			for _, at := range kotlinSkip.FindAllStringIndex(src, -1) {
				var what string
				if strings.HasPrefix(src[at[0]:], "@") {
					what = "?"
					if m := kotlinFun.FindStringSubmatch(src[at[1]:]); m != nil {
						what = strings.Trim(m[1], "`")
					}
				} else {
					what = strings.Trim(lastName(kotlinFun, src[:at[0]]), "`")
				}
				add("kotlin-skip", name, what)
			}
		case swiftTest(name):
			for _, at := range swiftSkip.FindAllStringIndex(src, -1) {
				add("swift-skip", name, lastName(swiftFunc, src[:at[0]]))
			}
		}
		for _, line := range strings.Split(src, "\n") {
			for _, l := range lintMarks {
				for _, m := range l.re.FindAllStringSubmatch(line, -1) {
					add("lint", name, l.name(m))
				}
			}
			for _, m := range workaroundRe.FindAllStringSubmatch(line, -1) {
				add("workaround", name, strings.ToLower(m[1]))
			}
		}
	}
	return out, nil
}

// lastName returns the name of the last declaration that re finds in src,
// the function that a place at the end of src is in.
func lastName(re *regexp.Regexp, src string) string {
	ms := re.FindAllStringSubmatch(src, -1)
	if len(ms) == 0 {
		return "?"
	}
	return ms[len(ms)-1][1]
}

// dependabotHeld returns the dependencies named in the ignore lists of a
// Dependabot configuration, once for each entry.
func dependabotHeld(src string) []string {
	var out []string
	indent := -1
	for _, line := range strings.Split(src, "\n") {
		trimmed := strings.TrimSpace(line)
		if trimmed == "" || strings.HasPrefix(trimmed, "#") {
			continue
		}
		at := len(line) - len(strings.TrimLeft(line, " "))
		if indent >= 0 && at <= indent {
			indent = -1
		}
		if trimmed == "ignore:" {
			indent = at
			continue
		}
		if indent >= 0 {
			if m := dependabotDep.FindStringSubmatch(line); m != nil {
				out = append(out, m[1])
			}
		}
	}
	return out
}

// today is the date the review dates are checked against; the tests move it.
var today = func() time.Time { return time.Now().UTC() }

// checkExceptions reports the exceptions that exceptions.toml does not list
// or lists with another count, the entries without a reason (or, for a
// skipped test, without where it runs), and the entries whose review date
// has passed.
func checkExceptions(files map[string][]byte) []string {
	data, ok := files[exceptionsFile]
	if !ok {
		return []string{exceptionsFile + ": missing; it lists every exception (CONTRIBUTING.md, \"Exceptions\")"}
	}
	var doc struct {
		Exception []exception `toml:"exception"`
	}
	md, err := toml.Decode(string(data), &doc)
	if err != nil {
		return []string{fmt.Sprintf("%s: %v", exceptionsFile, err)}
	}
	var problems []string
	if und := md.Undecoded(); len(und) > 0 {
		problems = append(problems, fmt.Sprintf("%s: unknown fields %v", exceptionsFile, und))
	}
	found, err := scanExceptions(files)
	if err != nil {
		return append(problems, err.Error())
	}
	listed := map[exceptionKey]int{}
	// The file has dates without a time zone, which the decoder reads as local.
	day := today().Format(time.DateOnly)
	for i, e := range doc.Exception {
		k := exceptionKey{e.Kind, e.File, e.What}
		at := fmt.Sprintf("%s: entry %d (%s)", exceptionsFile, i+1, k)
		kind, known := exceptionKinds[e.Kind]
		switch {
		case !known:
			problems = append(problems, at+": unknown kind")
			continue
		case e.File == "" || e.What == "":
			problems = append(problems, at+": names no file or no what")
			continue
		case listed[k] > 0:
			problems = append(problems, at+": listed twice")
			continue
		}
		count := max(e.Count, 1)
		listed[k] = count
		if strings.TrimSpace(e.Reason) == "" {
			problems = append(problems, at+": no reason")
		}
		if kind.runs && strings.TrimSpace(e.Runs) == "" {
			problems = append(problems, at+": no runs: say where the test does run, or remove the test")
		}
		if e.Review.IsZero() {
			problems = append(problems, at+": no review date")
		} else if e.Review.Format(time.DateOnly) < day {
			problems = append(problems, fmt.Sprintf("%s: review date %s has passed: remove the exception, fix its cause or give a new reason and date", at, e.Review.Format(time.DateOnly)))
		}
		if n := found[k]; n != count && !kind.elsewhere {
			problems = append(problems, fmt.Sprintf("%s: lists %d, the file has %d", at, count, n))
		}
	}
	var keys []exceptionKey
	for k := range found {
		if _, ok := listed[k]; !ok {
			keys = append(keys, k)
		}
	}
	sort.Slice(keys, func(i, j int) bool { return keys[i].String() < keys[j].String() })
	for _, k := range keys {
		problems = append(problems, fmt.Sprintf("%s: %d not in %s (%s); remove it or list it with a reason and a review date", k, found[k], exceptionsFile, exceptionKinds[k.kind].about))
	}
	return problems
}

// listedExceptions returns the places that exceptions.toml lists.
func listedExceptions(files map[string][]byte) (map[exceptionKey]bool, error) {
	var doc struct {
		Exception []exception `toml:"exception"`
	}
	if _, err := toml.Decode(string(files[exceptionsFile]), &doc); err != nil {
		return nil, err
	}
	listed := map[exceptionKey]bool{}
	for _, e := range doc.Exception {
		listed[exceptionKey{e.Kind, e.File, e.What}] = true
	}
	return listed, nil
}

// draftExceptions writes an entry for each exception that exceptions.toml
// does not list yet, for a person to fill in (repocheck -draft-exceptions).
func draftExceptions(files map[string][]byte) (string, error) {
	listed, err := listedExceptions(files)
	if err != nil {
		return "", err
	}
	found, err := scanExceptions(files)
	if err != nil {
		return "", err
	}
	var keys []exceptionKey
	for k := range found {
		if !listed[k] {
			keys = append(keys, k)
		}
	}
	sort.Slice(keys, func(i, j int) bool {
		if keys[i].file != keys[j].file {
			return keys[i].file < keys[j].file
		}
		return keys[i].kind+keys[i].what < keys[j].kind+keys[j].what
	})
	var b strings.Builder
	for _, k := range keys {
		fmt.Fprintf(&b, "[[exception]]\nkind = %q\nfile = %q\nwhat = %q\n", k.kind, k.file, k.what)
		if found[k] > 1 {
			fmt.Fprintf(&b, "count = %d\n", found[k])
		}
		b.WriteString("reason = \"\"\n")
		if exceptionKinds[k.kind].runs {
			b.WriteString("runs = \"\"\n")
		}
		b.WriteString("review = 0000-00-00\n\n")
	}
	return b.String(), nil
}
