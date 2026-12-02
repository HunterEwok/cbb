// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"path"
	"regexp"
	"sort"
	"strings"
)

// rustToolchain is the file that pins the one Rust everything builds with.
const rustToolchain = "rust-toolchain.toml"

var (
	toolchainChannel = regexp.MustCompile(`(?m)^channel = "([^"]+)"\s*$`)
	androidRust      = regexp.MustCompile(`(?m)^cbb\.rust=(\S+)\s*$`)
	fdroidRust       = regexp.MustCompile(`--default-toolchain (\S+)`)
	// rustupDefault is a step that sets rustup's default toolchain, which
	// rust-toolchain.toml overrides in the repository, so it changes nothing.
	rustupDefault = regexp.MustCompile(`(?m)^\s*(run:\s*)?.*\brustup default\b`)
)

// checkRustPins checks that the Android app's cbb.rust and F-Droid's
// recipe name the Rust of rust-toolchain.toml, and that no workflow sets
// rustup's default toolchain: a job that looks ahead puts another toolchain
// over the pin with RUSTUP_TOOLCHAIN instead.
func checkRustPins(files map[string][]byte) []string {
	data, ok := files[rustToolchain]
	if !ok {
		return nil
	}
	m := toolchainChannel.FindSubmatch(data)
	if m == nil {
		return []string{rustToolchain + ": no channel line"}
	}
	want := string(m[1])
	var problems []string
	for _, pin := range []struct {
		name string
		re   *regexp.Regexp
	}{
		{"apps/android/gradle.properties", androidRust},
		{"packaging/fdroid/tools.cbb.yml", fdroidRust},
	} {
		data, ok := files[pin.name]
		if !ok {
			continue
		}
		got := pin.re.FindSubmatch(data)
		switch {
		case got == nil:
			problems = append(problems, pin.name+": no Rust version found")
		case string(got[1]) != want:
			problems = append(problems, fmt.Sprintf("%s: Rust %s, %s pins %s", pin.name, got[1], rustToolchain, want))
		}
	}
	var workflows []string
	for name := range files {
		if ok, _ := path.Match(".github/workflows/*.yml", name); ok {
			workflows = append(workflows, name)
		}
	}
	sort.Strings(workflows)
	for _, name := range workflows {
		for i, line := range strings.Split(string(files[name]), "\n") {
			if rustupDefault.MatchString(line) {
				problems = append(problems, fmt.Sprintf("%s:%d: rustup default changes nothing beside %s; put another toolchain over it with RUSTUP_TOOLCHAIN", name, i+1, rustToolchain))
			}
		}
	}
	return problems
}
