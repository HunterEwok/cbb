// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"os"
	"path/filepath"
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
	misuse("copy", "-type", "png", "report.txt")
	misuse("send", "report.txt")
	misuse("sync", "-on", "desk", "off", "-for", "1h")
	misuse("remove")

	notYet("invite")
	want(" 2m in the group and a hidden text 30s", "ttl", "2m", "30s")

	if out, code := pi.run(t, "a hidden text", "copy", "-hidden"); code != 0 {
		t.Fatalf("cbb copy -hidden exited with %d: %s", code, out)
	}
	want("a hidden text", "paste")
	from, to := filepath.Join(t.TempDir(), "report.html"), t.TempDir()
	if err := os.WriteFile(from, []byte("<b>a report</b>"), 0o600); err != nil {
		t.Fatal(err)
	}
	if out, code := pi.run(t, "", "copy", from); code != 1 || !strings.Contains(out, "cbb send -on DEVICE") {
		t.Fatalf("cbb copy FILE exited with %d: %s", code, out)
	}
	if out, code := pi.run(t, "", "copy", "-type", "html", "-text", "a report", from); code != 0 {
		t.Fatalf("cbb copy -type html exited with %d: %s", code, out)
	}
	want("a report", "paste")
	want("clipboard.html", "paste", "-o", to)
	if b, err := os.ReadFile(filepath.Join(to, "clipboard.html")); err != nil || string(b) != "<b>a report</b>" {
		t.Errorf("cbb paste -o saved %q, %v", b, err)
	}
}
