// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"regexp"
)

// buildFolder matches a file in a folder that a build or a fuzzer fills; the
// first group is the folder.
var buildFolder = regexp.MustCompile(`^((?:.*/)?(?:target|node_modules|\.build|\.gradle|\.kotlin|__pycache__|DerivedData|fuzz/(?:artifacts|corpus|coverage)))/`)

// buildFolders takes the files in such folders out of names, so that nobody
// reads their hundreds of megabytes, and reports each folder once.
func buildFolders(names []string) (rest, problems []string) {
	files := map[string]int{}
	var folders []string
	for _, name := range names {
		m := buildFolder.FindStringSubmatch(name)
		if m == nil {
			rest = append(rest, name)
			continue
		}
		if files[m[1]] == 0 {
			folders = append(folders, m[1])
		}
		files[m[1]]++
	}
	for _, f := range folders {
		problems = append(problems, fmt.Sprintf("%s: a folder of build output with %d file(s); list it in .gitignore, and take it out of every commit that has it", f, files[f]))
	}
	return rest, problems
}
