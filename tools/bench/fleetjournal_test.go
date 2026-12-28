// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"io"
	"strings"
	"testing"
)

// TestSecretsInALog finds what no log may show, and nothing in one that is fine.
func TestSecretsInALog(t *testing.T) {
	var s secrets
	s.note("an invitation", "cbb://join#AAAABBBBCCCCDDDDEEEEFFFF")
	s.note("a text", "the longest line of a text that somebody copied\nand more")
	s.note("an answer", "yes")
	for log, want := range map[string]string{
		"cbb: wrote a text of 53 bytes from m03, yes":                                      "",
		"cbb: the code is AAAABBBBCCCCDDDDEEEEFFFF":                                        "an invitation",
		"cbb: the longest line of a text that somebody copied, 47 bytes":                   "a text",
		"mailbox: only whoever has the link may use this server; cbb-mailbox link ADDRESS": "",
		"mailbox: cbb://server?a=192.0.2.1:8765&k=0123456789":                              "a link with a secret",
		"cbb: wrote cbb-bench 20270101T000000-0a1b2c3d while it slept":                     "a text of the run",
	} {
		if got := s.in(log); got != want {
			t.Errorf("%q shows %q, not %q", log, got, want)
		}
	}
}

// TestLastBytes keeps the end of a long log, in whole lines.
func TestLastBytes(t *testing.T) {
	if got := lastBytes("one\ntwo\nthree\n", 9); got != "three\n" {
		t.Errorf("the end is %q", got)
	}
	if got := lastBytes("one\n", 4); got != "one\n" {
		t.Errorf("a short log became %q", got)
	}
	if got := len(lastBytes(strings.Repeat("a line of a log\n", journalMax/8), journalMax)); got > journalMax || got < journalMax-16 {
		t.Errorf("%d bytes are kept", got)
	}
}

// TestEachFailureIsLookedAt calls for the logs once for each case that failed.
func TestEachFailureIsLookedAt(t *testing.T) {
	r := NewReport("test", io.Discard, false)
	var failed []string
	r.onFailure(func(name string) { failed = append(failed, name) })
	r.Case("a/passes", func() error { return nil })
	r.Case("a/skips", func() error { return Skipped("no reason") })
	r.Case("a/fails", func() error { return errors.New("no") })
	r.Whole("b", func() { panic("a mistake") })
	if got := strings.Join(failed, " "); got != "a/fails b/whole" {
		t.Errorf("looked at %q", got)
	}
}

// TestPlain reads what systemd tells a terminal.
func TestPlain(t *testing.T) {
	said := "\x1b[0;1;31mFailed to allocate manager object: Too many open files\x1b[0m\r\n[\x1b[0;1;31m!!!!!!\x1b[0m] Exiting PID 1...\x1b[0m\r\n"
	if got := plain(said); got != "Failed to allocate manager object: Too many open files [!!!!!!] Exiting PID 1..." {
		t.Errorf("it says %q", got)
	}
}
