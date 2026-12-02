// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"regexp"
	"strings"
)

// A Label opened on a line of its own.
var qmlLabel = regexp.MustCompile(`^\s*Label\s*\{\s*$`)

// checkPlainLabels reports a Label of the Aurora OS app that does not say
// textFormat: Text.PlainText among its first lines: Qt Quick's default
// guesses from the text whether it is markup, and a label may show what
// another device sent (a copy, a device's name).
func checkPlainLabels(contents map[string][]byte) []string {
	var problems []string
	for name, data := range contents {
		if !strings.HasPrefix(name, "apps/silica/qml/") || !strings.HasSuffix(name, ".qml") {
			continue
		}
		lines := strings.Split(string(data), "\n")
		for i, line := range lines {
			if !qmlLabel.MatchString(line) {
				continue
			}
			plain := false
			for _, next := range lines[i+1 : min(i+3, len(lines))] {
				if strings.TrimSpace(next) == "textFormat: Text.PlainText" {
					plain = true
				}
			}
			if !plain {
				problems = append(problems, fmt.Sprintf("%s:%d: a Label without textFormat: Text.PlainText right after its id, if any", name, i+1))
			}
		}
	}
	return problems
}
