// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"regexp"
	"strings"
)

// conflictMark is what git leaves where two branches changed the same lines.
// It begins a line of the file or, in a catalog, a line within a text.
var conflictMark = regexp.MustCompile(`(?m)(?:^|\\n|")(?:<{7}|>{7}|\|{7})(?: |\\n|\r?$)`)

// checkConflicts reports a conflict of a merge that nobody resolved.
func checkConflicts(name string, data []byte) []string {
	var problems []string
	text := string(data)
	for _, m := range conflictMark.FindAllStringIndex(text, -1) {
		line := strings.Count(text[:m[0]], "\n") + 1
		problems = append(problems, fmt.Sprintf("%s:%d: a conflict of a merge; resolve it", name, line))
	}
	return problems
}
