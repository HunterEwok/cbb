// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command screens writes the names of the apps' shared screens
// (docs/screens.md) for each language from their one source,
// screens/names.json.
//
//	go run ./tools/screens          write the constants
//	go run ./tools/screens -check   fail if they are out of date, if a row of
//	                                docs/scenario.md has no example, or if an
//	                                example or a button has no row
//
// CI runs the check.
package main

import (
	"flag"
	"fmt"
	"os"

	"github.com/HunterEwok/cbb/tools/screens/names"
)

func main() {
	check := flag.Bool("check", false, "report what does not fit instead of writing")
	flag.Parse()
	if *check {
		problems := names.Check(os.ReadFile)
		for _, p := range problems {
			fmt.Fprintln(os.Stderr, p)
		}
		if len(problems) > 0 {
			os.Exit(1)
		}
		return
	}
	src, err := names.Load(os.ReadFile)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	for path, text := range src.Generate() {
		if err := os.WriteFile(path, text, 0o644); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
	}
}
