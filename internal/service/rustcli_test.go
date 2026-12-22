// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"strings"
	"testing"
)

// TestRustCommandLine runs cbb's commands against a service in a group:
// each says what it did, a wrong use exits with 2 and says how it is used,
// and what this version does not do yet ends with 1 and says so.
func TestRustCommandLine(t *testing.T) {
	pi := startInGroup(t, "pi")
	want := func(part string, args ...string) {
		t.Helper()
		if out, code := pi.run(t, "", args...); code != 0 || !strings.Contains(out, part) {
			t.Fatalf("cbb %s exited with %d: %s; want %q", strings.Join(args, " "), code, out, part)
		}
	}
	misuse := func(args ...string) {
		t.Helper()
		if out, code := pi.run(t, "", args...); code != 2 || !strings.Contains(out, "usage: ") {
			t.Fatalf("cbb %s exited with %d: %s; want a usage error", strings.Join(args, " "), code, out)
		}
	}
	notYet := func(args ...string) {
		t.Helper()
		if out, code := pi.run(t, "yes\n", args...); code != 1 || !strings.Contains(out, "cannot do this yet") {
			t.Fatalf("cbb %s exited with %d: %s; want that CBB cannot do it yet", strings.Join(args, " "), code, out)
		}
	}

	misuse("new", "now")
	misuse("ttl", "soon")
	misuse("ttl", "30s")
	misuse("keys", "a", "b")
	want("max-copy-away", "config")
	misuse("config", "max-copy")
	misuse("recovery", "now")
	want("Usage: cbb <command> [arguments]", "help")
	if out, code := pi.run(t, "", "install"); code != 2 || !strings.Contains(out, "is for Windows") {
		t.Fatalf("cbb install exited with %d: %s", code, out)
	}
	misuse("global", "sideways")
	if out, code := pi.run(t, "", "nope"); code != 2 || !strings.Contains(out, "unknown command") {
		t.Fatalf("cbb nope exited with %d: %s", code, out)
	}
	want("This device is the remote of no TV", "remote")
	misuse("remote", "-tv", "x", "add", "10.0.0.5")
	misuse("keyboard", "off", "-rate", "20")
	misuse("pair", "-now")
	misuse("rename", "deck")
	misuse("mute", "-on", "desk", "-for", "a while")
	misuse("copy", "-secret", "report.txt")
	misuse("sync", "-on", "desk", "off", "-for", "1h")
	misuse("remove")

	notYet("pair")
	notYet("ttl", "2m", "30s")
	notYet("copy", "-secret")
}
