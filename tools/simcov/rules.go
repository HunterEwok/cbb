// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bufio"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
)

// The rules page: each subsection of docs/protocol.md, section 10,
// "Records in 0.6", with the code its "Source" and its text name in
// backquotes (eval::permitted, RecordSet::write_record), and each refusal
// of the record writers (a `pub const NAME: &str = crate::en!(...)` of
// core/src/records), against the simulation: whether a run entered that
// code, how much of it, and the first kept case that does. What no run
// reaches comes first.

func rulesCmd(args []string, w io.Writer) error {
	fs := flag.NewFlagSet("rules", flag.ContinueOnError)
	coverage := fs.String("coverage", "", "llvm-cov's export of all the runs (tools/sim/measure.sh)")
	cases := fs.String("cases", "", "a folder of one export per kept case (tools/sim/measure.sh with SPLIT=1)")
	top := fs.String("top", ".", "the repository")
	out := fs.String("o", "", "write the page here instead of to the output")
	if err := fs.Parse(args); err != nil {
		return err
	}
	if *coverage == "" {
		return errors.New("rules takes -coverage")
	}
	all, err := readExport(*coverage)
	if err != nil {
		return err
	}
	var each []namedExport
	if *cases != "" {
		files, err := filepath.Glob(filepath.Join(*cases, "*.json"))
		if err != nil {
			return err
		}
		sort.Strings(files)
		for _, f := range files {
			e, err := readExport(f)
			if err != nil {
				return err
			}
			each = append(each, namedExport{strings.TrimSuffix(filepath.Base(f), ".json"), e})
		}
	}
	proto, err := os.ReadFile(filepath.Join(*top, "docs/protocol.md"))
	if err != nil {
		return err
	}
	rules := protocolRules(string(proto))
	src := sources{top: *top, files: map[string][]string{}}
	refusals, err := src.refusals()
	if err != nil {
		return err
	}
	page := render(rules, refusals, &src, all, each)
	if *out == "" {
		_, err = io.WriteString(w, page)
		return err
	}
	return os.WriteFile(*out, []byte(page), 0o644)
}

// rule is a subsection of section 10 and the code it names.
type rule struct {
	title string
	code  []string // eval::permitted, RecordSet::write_record, records::sync
}

var codeRef = regexp.MustCompile("`((?:[a-z_]+|RecordSet|State)::[A-Za-z_]+)`")

// protocolRules reads the subsections of "Records in 0.6".
func protocolRules(text string) []rule {
	var rules []rule
	in := false
	for _, line := range strings.Split(text, "\n") {
		switch {
		case strings.HasPrefix(line, "### "):
			in = strings.TrimSpace(line) == "### Records in 0.6"
			continue
		case strings.HasPrefix(line, "## "):
			in = false
			continue
		case !in:
			continue
		case strings.HasPrefix(line, "#### "):
			rules = append(rules, rule{title: strings.TrimSpace(strings.TrimPrefix(line, "#### "))})
			continue
		}
		if len(rules) == 0 {
			continue
		}
		r := &rules[len(rules)-1]
		for _, m := range codeRef.FindAllStringSubmatch(line, -1) {
			// A constant (records::MAX_RECORDS) is a size, not code a run enters.
			if _, name, _ := strings.Cut(m[1], "::"); strings.ToUpper(name) == name {
				continue
			}
			if !contains(r.code, m[1]) {
				r.code = append(r.code, m[1])
			}
		}
	}
	return rules
}

func contains(v []string, s string) bool {
	for _, x := range v {
		if x == s {
			return true
		}
	}
	return false
}

// The files of the record rules, by the module path or type a reference
// starts with; a reference outside them is outside the simulation.
var ruleFiles = map[string]string{
	"eval":      "core/src/records/eval.rs",
	"keep":      "core/src/records/keep.rs",
	"set":       "core/src/records/set.rs",
	"RecordSet": "core/src/records/set.rs",
	"State":     "core/src/records/eval.rs",
	"sync":      "core/src/records/sync.rs",
	"body":      "core/src/records/body.rs",
	"pq":        "core/src/records/pq.rs",
}

// sources reads the core's files once each.
type sources struct {
	top   string
	files map[string][]string
}

func (s *sources) lines(file string) []string {
	if l, ok := s.files[file]; ok {
		return l
	}
	b, err := os.ReadFile(filepath.Join(s.top, file))
	var l []string
	if err == nil {
		l = strings.Split(string(b), "\n")
	}
	s.files[file] = l
	return l
}

// place is where a reference's code is: a function's lines, or a whole
// file for a module (records::sync).
type place struct {
	file      string
	from, to  int // 1-based lines, to inclusive; 0 when not found
	outside   bool
	wholeFile bool
	refName   string
	notInCode bool
}

// locate finds a reference's code.
func (s *sources) locate(ref string) place {
	mod, name, _ := strings.Cut(ref, "::")
	if mod == "records" {
		mod, name = name, ""
	}
	file, ok := ruleFiles[mod]
	p := place{file: file, refName: ref}
	if !ok {
		p.outside = true
		return p
	}
	lines := s.lines(file)
	if name == "" {
		p.wholeFile, p.from, p.to = true, 1, len(lines)
		return p
	}
	fnRe := regexp.MustCompile(`^\s*(pub(\([a-z]+\))?\s+)?fn ` + regexp.QuoteMeta(name) + `\b`)
	for i, l := range lines {
		if fnRe.MatchString(l) {
			p.from = i + 1
			p.to = fnEnd(lines, i)
			return p
		}
	}
	p.notInCode = true
	return p
}

// fnEnd is the line of the brace that closes the function starting at i.
func fnEnd(lines []string, i int) int {
	depth, opened := 0, false
	for j := i; j < len(lines); j++ {
		for _, c := range lines[j] {
			switch c {
			case '{':
				depth++
				opened = true
			case '}':
				depth--
			}
		}
		if opened && depth <= 0 {
			return j + 1
		}
		if !opened && strings.HasSuffix(strings.TrimSpace(lines[j]), ";") {
			return j + 1
		}
	}
	return len(lines)
}

// refusal is a writer's refusal text and the lines that return it.
type refusal struct {
	name, text string
	uses       []place
}

var refusalRe = regexp.MustCompile(`^pub const ([A-Z_0-9]+): &str = crate::en!\("(.*)"\);`)

func (s *sources) refusals() ([]refusal, error) {
	files, err := filepath.Glob(filepath.Join(s.top, "core/src/records/*.rs"))
	if err != nil {
		return nil, err
	}
	sort.Strings(files)
	var out []refusal
	for _, f := range files {
		rel, _ := filepath.Rel(s.top, f)
		for _, l := range s.lines(rel) {
			if m := refusalRe.FindStringSubmatch(strings.TrimSpace(l)); m != nil {
				out = append(out, refusal{name: m[1], text: m[2]})
			}
		}
	}
	for i := range out {
		use := regexp.MustCompile(`\b` + out[i].name + `\b`)
		for _, f := range files {
			rel, _ := filepath.Rel(s.top, f)
			if strings.Contains(rel, "/tests") {
				continue
			}
			for n, l := range s.lines(rel) {
				if use.MatchString(l) && !strings.Contains(l, "pub const") {
					out[i].uses = append(out[i].uses, place{file: rel, from: n + 1, to: n + 1})
				}
			}
		}
	}
	return out, nil
}

// export is the part of llvm-cov's JSON export the page reads.
type export struct {
	Data []struct {
		Files []struct {
			Filename string  `json:"filename"`
			Segments [][]any `json:"segments"`
		} `json:"files"`
		Functions []struct {
			Count     int64     `json:"count"`
			Regions   [][]int64 `json:"regions"`
			Filenames []string  `json:"filenames"`
		} `json:"functions"`
	} `json:"data"`
}

type namedExport struct {
	name string
	e    *coverageMap
}

// coverageMap is an export by file: the count of each line's segments
// and the regions of each function.
type coverageMap struct {
	lines map[string]map[int]int64 // file → line → highest count of a segment starting there
	funcs map[string][]fnCov       // file → functions
}

type fnCov struct {
	start, end int
	count      int64
	regions    int
	covered    int
}

func readExport(path string) (*coverageMap, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	var e export
	if err := json.NewDecoder(bufio.NewReader(f)).Decode(&e); err != nil {
		return nil, fmt.Errorf("%s: %w", path, err)
	}
	m := &coverageMap{lines: map[string]map[int]int64{}, funcs: map[string][]fnCov{}}
	for _, d := range e.Data {
		for _, file := range d.Files {
			key := relCore(file.Filename)
			if key == "" {
				continue
			}
			lm := m.lines[key]
			if lm == nil {
				lm = map[int]int64{}
				m.lines[key] = lm
			}
			for _, s := range file.Segments {
				if len(s) < 4 {
					continue
				}
				line, _ := s[0].(float64)
				count, _ := s[2].(float64)
				has, _ := s[3].(bool)
				if has && int64(count) > lm[int(line)] {
					lm[int(line)] = int64(count)
				} else if _, ok := lm[int(line)]; has && !ok {
					lm[int(line)] = 0
				}
			}
		}
		for _, fn := range d.Functions {
			if len(fn.Filenames) == 0 || len(fn.Regions) == 0 {
				continue
			}
			key := relCore(fn.Filenames[0])
			if key == "" {
				continue
			}
			c := fnCov{start: int(fn.Regions[0][0]), end: int(fn.Regions[0][2]), count: fn.Count}
			for _, r := range fn.Regions {
				// [line, col, end line, end col, count, file, expanded file, kind]: kind 0 is code.
				if len(r) >= 8 && r[5] == 0 && r[7] == 0 {
					c.regions++
					if r[4] > 0 {
						c.covered++
					}
				}
			}
			m.funcs[key] = append(m.funcs[key], c)
		}
	}
	return m, nil
}

// relCore is a file's path from core/src on, or "" for one outside it.
func relCore(name string) string {
	i := strings.Index(name, "core/src/")
	if i < 0 {
		return ""
	}
	return name[i:]
}

// reach is what a set of runs did with a place.
type reach struct {
	entered          bool
	covered, regions int
}

func (m *coverageMap) reach(p place) reach {
	var r reach
	if p.outside || p.notInCode || p.from == 0 {
		return r
	}
	if p.from == p.to { // one line: a refusal's return
		r.regions = 1
		if m.lines[p.file][p.from] > 0 {
			r.entered, r.covered = true, 1
		}
		return r
	}
	for _, f := range m.funcs[p.file] {
		if f.start < p.from || f.start > p.to {
			continue
		}
		// A generic function has one record for each of its types; a
		// closure inside has its own: all of them count.
		if f.count > 0 {
			r.entered = true
		}
		r.regions += f.regions
		r.covered += f.covered
	}
	return r
}

func (r reach) share() string {
	if r.regions == 0 {
		return "-"
	}
	return fmt.Sprintf("%d%%", 100*r.covered/r.regions)
}

// firstCase is the first kept case (by name) whose run enters p.
func firstCase(each []namedExport, p place) string {
	for _, c := range each {
		if c.e.reach(p).entered {
			return c.name
		}
	}
	return ""
}

func render(rules []rule, refusals []refusal, src *sources, all *coverageMap, each []namedExport) string {
	type row struct {
		reached bool
		text    string
	}
	var ruleRows, refusalRows []row
	for _, r := range rules {
		if len(r.code) == 0 {
			ruleRows = append(ruleRows, row{false, fmt.Sprintf("| %s | (names no code) | not measured: the section names no function; its tests are the unit tests and the model | | |", r.title)})
			continue
		}
		for _, ref := range r.code {
			p := src.locate(ref)
			var state, share, by string
			reached := false
			switch {
			case p.outside:
				state = "outside the simulation (not a record rule file)"
			case p.notInCode:
				state = "**named in the protocol, not found in the code**"
			default:
				rc := all.reach(p)
				reached, share = rc.entered, rc.share()
				if reached {
					state = "reached"
					by = firstCase(each, p)
				} else {
					state = "**not reached**"
				}
			}
			ruleRows = append(ruleRows, row{reached || p.outside, fmt.Sprintf("| %s | `%s` | %s | %s | %s |", r.title, ref, state, share, by)})
		}
	}
	for _, rf := range refusals {
		reached := false
		by := ""
		var where []string
		for _, u := range rf.uses {
			where = append(where, fmt.Sprintf("%s:%d", strings.TrimPrefix(u.file, "core/src/records/"), u.from))
			if all.reach(u).entered {
				reached = true
				if by == "" {
					by = firstCase(each, u)
				}
			}
		}
		state := "**not reached**"
		if reached {
			state = "reached"
		}
		if len(rf.uses) == 0 {
			state = "never returned"
		}
		refusalRows = append(refusalRows, row{reached, fmt.Sprintf("| %s | %s | %s | %s |", rf.text, strings.Join(where, ", "), state, by)})
	}
	// What no run reaches first, else in the protocol's order.
	sort.SliceStable(ruleRows, func(i, j int) bool { return !ruleRows[i].reached && ruleRows[j].reached })
	sort.SliceStable(refusalRows, func(i, j int) bool { return !refusalRows[i].reached && refusalRows[j].reached })
	var b strings.Builder
	b.WriteString("# The record rules against the simulation\n\n")
	b.WriteString("<!-- Generated by `go run ./tools/simcov rules` from a coverage run of the kept cases\n")
	b.WriteString("     (tools/sim/measure.sh); do not edit by hand. -->\n\n")
	b.WriteString("Each subsection of [protocol.md](protocol.md), section 10, \"Records in 0.6\", with the code it\n")
	b.WriteString("names, and each refusal of the record writers: whether a run of the simulation's kept cases\n")
	b.WriteString("enters that code, the share of its regions the runs cover, and the first kept case that\n")
	b.WriteString("enters it ([testing.md](testing.md), \"The simulation\"). What no run reaches comes first.\n\n")
	b.WriteString("## Rules\n\n| Section | Code | Simulation | Regions | First kept case |\n|---|---|---|---|---|\n")
	for _, r := range ruleRows {
		b.WriteString(r.text + "\n")
	}
	b.WriteString("\n## Refusals of the writers\n\n| Refusal | Where | Simulation | First kept case |\n|---|---|---|---|\n")
	for _, r := range refusalRows {
		b.WriteString(r.text + "\n")
	}
	return b.String()
}
