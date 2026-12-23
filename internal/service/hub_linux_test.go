// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package service

import (
	"fmt"
	"net"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"syscall"
	"testing"
)

// hubServers are the servers of a hub that run beside the service.
func hubServers(t *testing.T, s *testService) []int {
	t.Helper()
	var found []int
	lists, err := filepath.Glob(fmt.Sprintf("/proc/%d/task/*/children", s.cmd.Process.Pid))
	if err != nil {
		t.Fatal(err)
	}
	for _, list := range lists {
		children, _ := os.ReadFile(list) // a thread that ended meanwhile has none
		for _, child := range strings.Fields(string(children)) {
			line, _ := os.ReadFile(filepath.Join("/proc", child, "cmdline"))
			if pid, err := strconv.Atoi(child); err == nil && strings.Contains(string(line), "\x00hub-server\x00") {
				found = append(found, pid)
			}
		}
	}
	return found
}

// TestHub: a computer serves its group over the internet with a server of
// its own beside the service, which keeps its key and starts again when it
// ends; it ends with the setting, and with the service.
func TestHub(t *testing.T) {
	pi := startInGroup(t, "pi")
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	at := l.Addr().String()
	_ = l.Close()
	run := func(args ...string) string {
		t.Helper()
		out, code := pi.run(t, "", args...)
		if code != 0 {
			t.Fatalf("cbb %s exited with %d: %s", strings.Join(args, " "), code, out)
		}
		return out
	}
	serves := func() bool {
		out := run("global")
		return strings.Contains(out, "this computer is a hub of the group.\n") && strings.Count(out, "\n") == 1 &&
			len(hubServers(t, pi)) == 1
	}

	if out := run("global", "hub", at, "-firewall", "no"); !strings.Contains(out, "off (cbb global on") {
		t.Errorf("a hub with sync over the internet off: %s", out)
	}
	if n := hubServers(t, pi); len(n) != 0 {
		t.Fatalf("servers without sync over the internet: %v", n)
	}
	run("global", "on", "-yes", "-firewall", "no")
	waitFor(t, "the server runs and the service has its mailbox there", func() bool {
		return serves() && pi.logged("connected to "+at)
	})
	key, err := os.ReadFile(filepath.Join(pi.dir, "hub", "cert.der"))
	if err != nil {
		t.Fatal(err)
	}

	// It ends, and the service starts another one with the same key.
	first := hubServers(t, pi)[0]
	if err := syscall.Kill(first, syscall.SIGKILL); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "another server runs", func() bool { return serves() && hubServers(t, pi)[0] != first })
	if !pi.logged("The server of this hub stopped. (signal: 9 (SIGKILL))") {
		t.Error("the log does not say how the server ended")
	}
	if again, err := os.ReadFile(filepath.Join(pi.dir, "hub", "cert.der")); err != nil || string(again) != string(key) {
		t.Errorf("the hub has another key: %v", err)
	}

	// The hub is a hub again after a restart of the service.
	last := hubServers(t, pi)[0]
	pi = restartService(t, pi)
	if err := syscall.Kill(last, 0); err == nil {
		waitFor(t, "the server ended with the service", func() bool { return syscall.Kill(last, 0) != nil })
	}
	waitFor(t, "the hub is there again", serves)

	if out, code := pi.run(t, "", "global", "hub", "off"); code == 0 || !strings.Contains(out, "no other hub") || !serves() {
		t.Errorf("the only hub ends without a word: exit code %d: %s", code, out)
	}
	run("global", "hub", "off", "-yes")
	waitFor(t, "the server ends with the setting", func() bool { return len(hubServers(t, pi)) == 0 })
	if out := run("global", "hub", "allow"); !strings.Contains(out, "The Hub setting is off") {
		t.Errorf("the setting: %s", out)
	}
}
