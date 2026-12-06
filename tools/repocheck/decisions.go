// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"path"
	"regexp"
	"strings"
)

// decisionsDir holds the decisions, one file each (NNNN-short-title.md), and
// their register, README.md.
const (
	decisionsDir      = "docs/decisions"
	decisionsRegister = decisionsDir + "/README.md"
)

var (
	decisionRow     = regexp.MustCompile(`^\| \[(D-\d+)\]\(([^)]+)\) \| ([^|]+?) \| (.+?) \|\s*$`)
	decisionStatus  = regexp.MustCompile(`^(accepted|replaced by (D-\d+)|partly replaced by (D-\d+))$`)
	decisionLink    = regexp.MustCompile(`\[(D-\d+)\]\([^)]*\)`)
	decisionFile    = regexp.MustCompile(`^docs/decisions/(\d{4})-[a-z0-9-]+\.md$`)
	decisionHeading = regexp.MustCompile(`(?m)^# (D-\d+): (.+?)\s*$`)
	decisionStatusL = regexp.MustCompile(`(?m)^- Status: (.+?)\s*$`)
)

// plainStatus is a status with its links to decisions written as their
// numbers: "replaced by [D-80](0080-x.md)" is "replaced by D-80".
func plainStatus(s string) string {
	return strings.TrimSpace(decisionLink.ReplaceAllString(s, "$1"))
}

// decisionNumber is the number a decision's ID gives its file: D-7 is 0007.
func decisionNumber(id string) string {
	return fmt.Sprintf("%04s", strings.TrimPrefix(id, "D-"))
}

// checkDecisions reports what is wrong with the register of decisions,
// docs/decisions/README.md, and the files it lists: a number used twice, a
// status it does not know, a status naming a decision that does not exist,
// a replaced decision left among the decisions in force or one in force
// among the replaced, a row whose file is missing, names another decision or
// gives another title or status, and a decision file the register does not list.
func checkDecisions(files map[string][]byte) []string {
	name := decisionsRegister
	data, ok := files[name]
	if !ok {
		return nil
	}
	type row struct {
		line              int
		id, status, ref   string
		replaced, inForce bool
	}
	var rows []row
	seen := map[string]int{}
	listed := map[string]bool{}
	var problems []string
	section := ""
	for i, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "## ") {
			section = strings.TrimPrefix(line, "## ")
			continue
		}
		m := decisionRow.FindStringSubmatch(line)
		if m == nil {
			continue
		}
		r := row{line: i + 1, id: m[1], status: plainStatus(m[4])}
		at := fmt.Sprintf("%s:%d: %s", name, r.line, r.id)
		if first, ok := seen[r.id]; ok {
			problems = append(problems, fmt.Sprintf("%s is used already on line %d; take the next free number", at, first))
		}
		seen[r.id] = r.line
		file := path.Join(decisionsDir, m[2])
		listed[file] = true
		if fm := decisionFile.FindStringSubmatch(file); fm == nil || fm[1] != decisionNumber(r.id) {
			problems = append(problems, fmt.Sprintf("%s links to %s; its file is %s/%s-short-title.md", at, m[2], decisionsDir, decisionNumber(r.id)))
		} else if body, ok := files[file]; !ok {
			problems = append(problems, fmt.Sprintf("%s links to %s, which does not exist", at, m[2]))
		} else {
			if h := decisionHeading.FindSubmatch(body); h == nil || string(h[1]) != r.id {
				problems = append(problems, fmt.Sprintf("%s: the file does not start its title with \"# %s: \"", file, r.id))
			} else if string(h[2]) != m[3] {
				problems = append(problems, fmt.Sprintf("%s: its title %q differs from the register's %q", file, h[2], m[3]))
			}
			if s := decisionStatusL.FindSubmatch(body); s == nil || plainStatus(string(s[1])) != r.status {
				problems = append(problems, fmt.Sprintf("%s: its \"- Status:\" line differs from the register's %q", file, r.status))
			}
		}
		s := decisionStatus.FindStringSubmatch(r.status)
		if s == nil {
			problems = append(problems, fmt.Sprintf("%s has the status %q; the statuses are accepted, replaced by D-N and partly replaced by D-N", at, r.status))
			continue
		}
		r.ref = s[2] + s[3]
		r.replaced = s[2] != ""
		switch section {
		case "Decisions in force":
			r.inForce = true
		case "Replaced decisions":
		default:
			problems = append(problems, fmt.Sprintf("%s is outside the sections \"Decisions in force\" and \"Replaced decisions\"", at))
			continue
		}
		if r.replaced && r.inForce {
			problems = append(problems, fmt.Sprintf("%s is %s; move its row to \"Replaced decisions\"", at, r.status))
		}
		if !r.replaced && !r.inForce {
			problems = append(problems, fmt.Sprintf("%s is %s; it belongs among the decisions in force", at, r.status))
		}
		rows = append(rows, r)
	}
	for _, r := range rows {
		if r.ref == "" {
			continue
		}
		if _, ok := seen[r.ref]; !ok {
			problems = append(problems, fmt.Sprintf("%s:%d: %s names %s, which the register does not have", name, r.line, r.id, r.ref))
		} else if r.ref == r.id {
			problems = append(problems, fmt.Sprintf("%s:%d: %s names itself", name, r.line, r.id))
		}
	}
	for _, f := range sortedKeys(files) {
		if strings.HasPrefix(f, decisionsDir+"/") && f != name && !listed[f] {
			problems = append(problems, fmt.Sprintf("%s: a decision the register %s does not list", f, name))
		}
	}
	return problems
}

// decisionCite matches a citation of decisions in parentheses, such as
// "(D-14)" or "(D-9, D-33 and D-51)": the form a document uses to say that
// a decision stands behind what it describes.
var decisionCite = regexp.MustCompile(`\((D-\d+(?:(?:, | and |, and )D-\d+)*)\)`)

// checkReplacedCites reports a citation of a replaced decision outside the
// decisions and the changelog: a text that cites one describes what no
// longer holds, as design.md did with D-10 and D-19. A decision replaced
// only in part may still be cited.
func checkReplacedCites(files map[string][]byte) []string {
	data, ok := files[decisionsRegister]
	if !ok {
		return nil
	}
	replacedBy := map[string]string{}
	for _, line := range strings.Split(string(data), "\n") {
		m := decisionRow.FindStringSubmatch(line)
		if m == nil {
			continue
		}
		if s := decisionStatus.FindStringSubmatch(plainStatus(m[4])); s != nil && s[2] != "" {
			replacedBy[m[1]] = s[2]
		}
	}
	idRef := regexp.MustCompile(`D-\d+`)
	var problems []string
	for _, name := range sortedKeys(files) {
		if strings.HasPrefix(name, decisionsDir+"/") || name == "CHANGELOG.md" {
			continue
		}
		text := string(files[name])
		for _, loc := range decisionCite.FindAllStringSubmatchIndex(text, -1) {
			for _, id := range idRef.FindAllString(text[loc[2]:loc[3]], -1) {
				if by, ok := replacedBy[id]; ok {
					line := strings.Count(text[:loc[0]], "\n") + 1
					problems = append(problems, fmt.Sprintf("%s:%d: cites %s, which %s replaced; cite the decision in force", name, line, id, by))
				}
			}
		}
	}
	return problems
}
