// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func TestVerdict(t *testing.T) {
	for _, tc := range []struct {
		name, log string
		enough    bool
		want      string
	}{
		{
			name: "grew late",
			log:  "start 1\n0 #2 INITED cov: 10 ft: 20 corp: 1/1b\n3000 #9 NEW cov: 12 ft: 25 corp: 3/9b\n3600 #12 pulse cov: 12 ft: 25 corp: 3/9b\n",
			want: "still grew in the last third",
		},
		{
			name:   "quiet for the last third",
			log:    "0 #2 INITED cov: 10 ft: 20 corp: 1/1b\n1000 #9 NEW cov: 12 ft: 25 corp: 4/9b\n3600 #12 pulse cov: 12 ft: 24 corp: 4/9b\n",
			enough: true,
			want:   "4 inputs kept, coverage 12 (code), 25 (code and group states), last growth at 16m40s; enough",
		},
		{
			name: "too short",
			log:  "0 #2 INITED cov: 10 ft: 20 corp: 1/1b\n60 #3 pulse cov: 10 ft: 20 corp: 1/1b\n",
			want: "shorter than 30m0s",
		},
		{
			name:   "fork mode lines",
			log:    "0 #1000: cov: 50 ft: 90 corp: 7 exec/s: 1 oom/timeout/crash: 0/0/0 time: 10s job: 1\n5400 #9000: cov: 50 ft: 90 corp: 7 exec/s: 1 oom/timeout/crash: 0/0/0 time: 5400s job: 9\n",
			enough: true,
			want:   "coverage 50 (code)",
		},
	} {
		t.Run(tc.name, func(t *testing.T) {
			s, err := readSearch(strings.NewReader(tc.log))
			if err != nil {
				t.Fatal(err)
			}
			v := s.verdict(30 * time.Minute)
			if v.enough != tc.enough || !strings.Contains(v.text, tc.want) {
				t.Errorf("verdict %v %q, want %v and %q", v.enough, v.text, tc.enough, tc.want)
			}
		})
	}
}

func TestReadSearchCountsFailures(t *testing.T) {
	s, err := readSearch(strings.NewReader("0 #1 INITED cov: 1 ft: 1 corp: 1/1b\n5 thread '<unnamed>' panicked at core/src/sim/mod.rs:1:1:\n6 sim schedule failed: x\nbad line\n7\n"))
	if err != nil {
		t.Fatal(err)
	}
	if s.failures != 2 {
		t.Errorf("failures %d, want 2", s.failures)
	}
}

func TestReadSearchWithoutCoverage(t *testing.T) {
	if _, err := readSearch(strings.NewReader("start 5\n1 INFO: Seed: 3\n")); err == nil {
		t.Error("a log without coverage was read")
	}
}

func TestEnoughCmd(t *testing.T) {
	dir := t.TempDir()
	log := filepath.Join(dir, "log.txt")
	if err := os.WriteFile(log, []byte("0 #2 INITED cov: 10 ft: 20 corp: 1/1b\n60 #3 pulse cov: 10 ft: 20 corp: 1/1b\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	if err := enoughCmd([]string{log}, &out); err != nil {
		t.Errorf("without -require: %v", err)
	}
	if err := enoughCmd([]string{"-require", log}, &out); !errors.Is(err, errNotEnough) {
		t.Errorf("with -require: %v, want %v", err, errNotEnough)
	}
	if err := enoughCmd([]string{"-require", "-min", "1m", log}, &out); err != nil {
		t.Errorf("with -min 1m: %v", err)
	}
	if err := enoughCmd(nil, &out); err == nil {
		t.Error("no log was taken")
	}
	if err := enoughCmd([]string{filepath.Join(dir, "none")}, &out); err == nil {
		t.Error("a missing log was taken")
	}
	if !strings.Contains(out.String(), "not enough") {
		t.Errorf("output %q", out.String())
	}
}
