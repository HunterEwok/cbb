// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"fmt"
	"regexp"
	"strings"
)

// decisionRef matches a decision cited by a number, and internalPage the path
// of a page that is not in this repository. The words are split so that this
// file does not match itself.
var (
	decisionRef  = regexp.MustCompile(`\bD` + `-[0-9]+\b`)
	internalPage = regexp.MustCompile(`\bdocs/(?:` + `decisions\b|` + `maintainers\b|` + `roadmap\.md)`)
)

// checkInternal reports a line that cites a decision by its number or names an
// internal page: a reader here has neither, so the line says what holds and why
// in words (CONTRIBUTING.md, "Documentation"). The code copied from other
// projects is left alone.
func checkInternal(name string, data []byte) []string {
	if thirdPartyDir(name) != "" || bytes.IndexByte(data, 0) >= 0 {
		return nil
	}
	var problems []string
	for i, line := range strings.Split(string(data), "\n") {
		if m := decisionRef.FindString(line); m != "" {
			problems = append(problems, fmt.Sprintf("%s:%d: cites the decision %s; say what holds and why in words", name, i+1, m))
		}
		if m := internalPage.FindString(line); m != "" {
			problems = append(problems, fmt.Sprintf("%s:%d: names %s, which is not in this repository", name, i+1, m))
		}
	}
	return problems
}
