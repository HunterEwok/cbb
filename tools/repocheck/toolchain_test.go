// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"strings"
	"testing"
)

func TestCheckRustPins(t *testing.T) {
	pinned := map[string]string{
		rustToolchain:                    "[toolchain]\nchannel = \"1.100.1\"\nprofile = \"minimal\"\n",
		"apps/android/gradle.properties": "cbb.ndk=30\ncbb.rust=1.100.1\n",
		"packaging/fdroid/tools.cbb.yml": "      - rustup-init.sh -y --profile minimal --default-toolchain 1.100.1 --target x\n",
		".github/workflows/ci.yml":       "      - run: rustup toolchain install\n",
	}
	files := func(change map[string]string) map[string][]byte {
		out := make(map[string][]byte)
		for k, v := range pinned {
			out[k] = []byte(v)
		}
		for k, v := range change {
			out[k] = []byte(v)
		}
		return out
	}
	for _, tt := range []struct {
		name   string
		change map[string]string
		want   string
	}{
		{"the same Rust everywhere", nil, ""},
		{"an older Android Rust", map[string]string{"apps/android/gradle.properties": "cbb.rust=1.99.0\n"}, "gradle.properties: Rust 1.99.0"},
		{"an older F-Droid Rust", map[string]string{"packaging/fdroid/tools.cbb.yml": "--default-toolchain 1.99.0 \n"}, "tools.cbb.yml: Rust 1.99.0"},
		{"no channel", map[string]string{rustToolchain: "[toolchain]\n"}, "no channel line"},
		{"a default toolchain", map[string]string{".github/workflows/ci.yml": "        run: |\n          rustup default stable\n"}, "ci.yml:2: rustup default"},
		{"a one-line default", map[string]string{".github/workflows/ci.yml": "        run: rustup toolchain install stable && rustup default stable\n"}, "ci.yml:1: rustup default"},
	} {
		t.Run(tt.name, func(t *testing.T) {
			got := strings.Join(checkRustPins(files(tt.change)), "\n")
			if tt.want == "" && got != "" || !strings.Contains(got, tt.want) {
				t.Errorf("got %q, want %q", got, tt.want)
			}
		})
	}
	if got := checkRustPins(map[string][]byte{}); got != nil {
		t.Errorf("without %s: %v", rustToolchain, got)
	}
}
