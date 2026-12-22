// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"regexp"
	"strings"
)

// logFormat is a line made with format! and handed straight to a log: the
// service's and the engines' logs (log, logf, log_line, a log field), whose
// lines must come from said!, which keeps their template for the bug report
// (docs/core-api.md, "Bug reports").
var logFormat = regexp.MustCompile(`(\blog|\blogf|\blog_line|\.log|\.logf)\)?\(\s*&?format!\(`)

// checkLogLines reports a line of the Rust service, engines or server logged with
// format! past said!: its template would never reach a bug report, and
// said! is the one way a line's words get there without its values.
func checkLogLines(name string, data []byte) []string {
	if !strings.HasSuffix(name, ".rs") ||
		!(strings.HasPrefix(name, "member/src/") || strings.HasPrefix(name, "ffi/src/") || strings.HasPrefix(name, "engine/src/") ||
			strings.HasPrefix(name, "mailbox/src/")) {
		return nil
	}
	text := string(data)
	// The tests, at the end of the file, may log as they like.
	if i := strings.Index(text, "\n#[cfg(test)]\n"); i >= 0 {
		text = text[:i]
	}
	var problems []string
	for _, m := range logFormat.FindAllStringIndex(text, -1) {
		line := strings.Count(text[:m[0]], "\n") + 1
		problems = append(problems, fmt.Sprintf("%s:%d: a log line made with format!; make it with cbb_core::said!, which keeps its template for the bug report", name, line))
	}
	return problems
}
