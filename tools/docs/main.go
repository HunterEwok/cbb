// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command docs checks how the documentation is written: it runs Vale with
// Google's developer documentation style (third_party/Google) and the
// project's own rules (styles/Cbb) on every page of docs/ and the Markdown
// files at the top of the repository, the changelog left out.
//
//	go run ./tools/docs              count the warnings by rule and by page; fail on an error
//	go run ./tools/docs -v           show every warning as file:line
//	go run ./tools/docs FILE...      check these pages only, and show every warning
//
// An error fails the check (CI runs it); a warning is counted, so that a
// rule can become an error once its count reaches zero (CONTRIBUTING.md,
// "Documentation"). Run it from anywhere inside the repository.
package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"sort"
	"strings"
)

// vale is the Vale the check runs, by its module and version, the same as
// tools/strings runs: go run fetches it once, checks it against the Go
// checksum database and keeps it in the build cache.
const vale = "github.com/vale-cli/vale/v3/cmd/vale@v3.28.1"

// here is this tool's folder, from the top of the repository.
const here = "tools/docs"

// canary is a page that the check hands Vale with the others, which
// Cbb.AwayFromHome must flag: else Vale's settings did not reach the pages
// and it checked nothing.
const canary = "cbb-canary.md"

// alert is the part of Vale's JSON output that the check reads.
type alert struct {
	Check    string
	Message  string
	Severity string
	Line     int
}

func main() {
	verbose := flag.Bool("v", false, "show every warning as file:line")
	flag.Parse()
	if err := run(flag.Args(), *verbose); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(only []string, verbose bool) error {
	top, err := repoTop()
	if err != nil {
		return err
	}
	if err := os.Chdir(top); err != nil {
		return err
	}
	pages := only
	if len(pages) == 0 {
		if pages, err = docPages("."); err != nil {
			return err
		}
	} else {
		verbose = true
	}
	alerts, err := runVale(pages)
	if err != nil {
		return err
	}
	errs, report := summarize(alerts, verbose)
	fmt.Print(report)
	if errs > 0 {
		return fmt.Errorf("docs: %d errors (%s/vale.ini, CONTRIBUTING.md, \"Documentation\")", errs, here)
	}
	return nil
}

// repoTop returns the top of the repository the tool runs in.
func repoTop() (string, error) {
	out, err := exec.Command("git", "rev-parse", "--show-toplevel").Output()
	if err != nil {
		return "", fmt.Errorf("docs: run it inside the repository: %w", err)
	}
	return strings.TrimSpace(string(out)), nil
}

// isDocPage tells whether a file is a page the check reads: a Markdown page
// of docs/, or a Markdown file at the top of the repository other than the
// changelog, whose history only grows. It matches the pages whose length
// tools/repocheck counts.
func isDocPage(name string) bool {
	if filepath.Ext(name) != ".md" || name == "CHANGELOG.md" {
		return false
	}
	return strings.HasPrefix(name, "docs/") || !strings.Contains(name, "/")
}

// docPages returns the pages below root that the check reads, in order.
func docPages(root string) ([]string, error) {
	var out []string
	top, err := filepath.Glob(filepath.Join(root, "*.md"))
	if err != nil {
		return nil, err
	}
	for _, p := range top {
		if isDocPage(filepath.Base(p)) {
			out = append(out, filepath.ToSlash(rel(root, p)))
		}
	}
	err = filepath.WalkDir(filepath.Join(root, "docs"), func(p string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		name := filepath.ToSlash(rel(root, p))
		if !d.IsDir() && isDocPage(name) {
			out = append(out, name)
		}
		return nil
	})
	sort.Strings(out)
	return out, err
}

func rel(root, p string) string {
	r, err := filepath.Rel(root, p)
	if err != nil {
		return p
	}
	return r
}

// runVale puts the settings and both styles into a folder of their own,
// runs Vale on the pages and the canary, and returns its alerts by page.
func runVale(pages []string) (map[string][]alert, error) {
	dir, err := os.MkdirTemp("", "cbb-docs-")
	if err != nil {
		return nil, err
	}
	defer func() { _ = os.RemoveAll(dir) }()
	for _, c := range [][2]string{
		{filepath.Join(here, "vale.ini"), "vale.ini"},
		{filepath.Join(here, "styles", "Cbb"), filepath.Join("styles", "Cbb")},
		{filepath.Join(here, "styles", "config"), filepath.Join("styles", "config")},
		{filepath.Join(here, "third_party", "Google"), filepath.Join("styles", "Google")},
	} {
		if err := copyTree(c[0], filepath.Join(dir, c[1])); err != nil {
			return nil, err
		}
	}
	can := filepath.Join(dir, canary)
	if err := os.WriteFile(can, []byte("# Canary\n\nSync away "+"from home.\n"), 0o644); err != nil {
		return nil, err
	}
	args := append([]string{"run", vale, "--config", filepath.Join(dir, "vale.ini"), "--output", "JSON", "--no-exit"}, pages...)
	cmd := exec.Command("go", append(args, can)...)
	var stderr bytes.Buffer
	cmd.Stderr = &stderr
	got, err := cmd.Output()
	if err != nil {
		return nil, fmt.Errorf("vale: %w: %s", err, strings.TrimSpace(stderr.String()))
	}
	var alerts map[string][]alert
	if err := json.Unmarshal(got, &alerts); err != nil {
		return nil, fmt.Errorf("vale's output: %w: %s", err, bytes.TrimSpace(got))
	}
	sung := false
	for name, as := range alerts {
		if filepath.Base(name) != canary {
			continue
		}
		for _, a := range as {
			sung = sung || a.Check == "Cbb.AwayFromHome"
		}
		delete(alerts, name)
	}
	if !sung {
		return nil, errors.New("vale checked nothing: its settings did not reach the pages (" + here + "/vale.ini)")
	}
	return alerts, nil
}

// copyTree copies the file or folder src to dst.
func copyTree(src, dst string) error {
	return filepath.WalkDir(src, func(p string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		to := filepath.Join(dst, rel(src, p))
		if d.IsDir() {
			return os.MkdirAll(to, 0o755)
		}
		data, err := os.ReadFile(p)
		if err != nil {
			return err
		}
		return os.WriteFile(to, data, 0o644)
	})
}

// summarize returns the number of errors and a report: every error, the
// warnings counted by rule and by page, and with verbose every warning.
func summarize(alerts map[string][]alert, verbose bool) (int, string) {
	var b strings.Builder
	byRule := map[string]int{}
	byPage := map[string]int{}
	var errs, warns []string
	for _, name := range sortedKeys(alerts) {
		as := alerts[name]
		sort.SliceStable(as, func(i, j int) bool { return as[i].Line < as[j].Line })
		for _, a := range as {
			line := fmt.Sprintf("%s:%d: %s (%s)", name, a.Line, a.Message, a.Check)
			if a.Severity == "error" {
				errs = append(errs, line)
				continue
			}
			byRule[a.Check]++
			byPage[name]++
			warns = append(warns, line)
		}
	}
	for _, e := range errs {
		fmt.Fprintln(&b, "error:", e)
	}
	if verbose {
		for _, w := range warns {
			fmt.Fprintln(&b, "warning:", w)
		}
	}
	fmt.Fprintf(&b, "%d warnings, %d errors\n", len(warns), len(errs))
	if len(warns) > 0 {
		fmt.Fprintln(&b, "warnings by rule:")
		for _, k := range byCount(byRule) {
			fmt.Fprintf(&b, "  %6d  %s\n", byRule[k], k)
		}
		fmt.Fprintln(&b, "warnings by page (first 15):")
		for i, k := range byCount(byPage) {
			if i == 15 {
				break
			}
			fmt.Fprintf(&b, "  %6d  %s\n", byPage[k], k)
		}
	}
	return len(errs), b.String()
}

// byCount returns the keys of m, the largest count first.
func byCount(m map[string]int) []string {
	keys := sortedKeys(m)
	sort.SliceStable(keys, func(i, j int) bool { return m[keys[i]] > m[keys[j]] })
	return keys
}

func sortedKeys[V any](m map[string]V) []string {
	keys := make([]string, 0, len(m))
	for k := range m {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	return keys
}
