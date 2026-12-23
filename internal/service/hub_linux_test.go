// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package service

import (
	"fmt"
	"net"
	"os"
	"os/exec"
	"os/user"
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

// freeAddress is a loopback address on which nothing listens.
func freeAddress(t *testing.T) string {
	t.Helper()
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = l.Close() }()
	return l.Addr().String()
}

// TestHubWithAServerApart: the service of a hub takes the server that waits
// at the socket the installers name, starts none of its own, says when that
// one is gone, and goes on when it is back.
func TestHubWithAServerApart(t *testing.T) {
	bin := rustService(t)
	me, err := user.Current()
	if err != nil {
		t.Fatal(err)
	}
	dir, err := os.MkdirTemp("", "ch")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	socket, data, log := filepath.Join(dir, "hub.sock"), filepath.Join(dir, "data"), filepath.Join(dir, "log")
	server := func() *exec.Cmd {
		c := exec.Command(bin, "hub-server", "-for", me.Username, "-socket", socket, "-dir", data, "-log", log)
		if err := c.Start(); err != nil {
			t.Fatal(err)
		}
		t.Cleanup(func() {
			_ = c.Process.Kill()
			_ = c.Wait()
		})
		return c
	}
	first := server()
	pi := start(t, bin, "pi", filepath.Join(dir, "s"), []string{"CBB_TEST_GROUP=host"}, "-no-listen", "-no-mdns", "-hub-socket", socket)
	at := freeAddress(t)
	for _, args := range [][]string{{"global", "on", "-yes", "-firewall", "no"}, {"global", "hub", at, "-firewall", "no"}} {
		if out, code := pi.run(t, "", args...); code != 0 {
			t.Fatalf("cbb %s exited with %d: %s", strings.Join(args, " "), code, out)
		}
	}
	serves := func() bool {
		out, _ := pi.run(t, "", "global")
		return strings.HasSuffix(out, "this computer is a hub of the group.\n") && strings.Count(out, "\n") == 1
	}
	waitFor(t, "the server serves and the service has its mailbox there", func() bool {
		return serves() && pi.logged("connected to "+at)
	})
	if n := hubServers(t, pi); len(n) != 0 {
		t.Errorf("the service started servers of its own: %v", n)
	}
	if _, err := os.Stat(filepath.Join(pi.dir, "hub")); !os.IsNotExist(err) {
		t.Errorf("the service keeps something of the server: %v", err)
	}
	key, err := os.ReadFile(filepath.Join(data, "cert.der"))
	if err != nil {
		t.Fatal(err)
	}

	_ = first.Process.Kill()
	waitFor(t, "the service says that the server is gone", func() bool {
		out, _ := pi.run(t, "", "global")
		return strings.Contains(out, "The server of this hub")
	})
	server()
	waitFor(t, "the hub serves again", serves)
	if again, err := os.ReadFile(filepath.Join(data, "cert.der")); err != nil || string(again) != string(key) {
		t.Errorf("the hub has another key: %v", err)
	}
	if said, err := os.ReadFile(log); err != nil || !strings.Contains(string(said), "mailbox: listening on ") || !strings.Contains(string(said), at[strings.LastIndex(at, ":"):]+"\n") {
		t.Errorf("the log of the server: %v: %s", err, said)
	}
}

// TestHub: a computer serves its group over the internet with a server of
// its own beside the service, which keeps its key and starts again when it
// ends; it ends with the setting, and with the service.
func TestHub(t *testing.T) {
	pi := startInGroup(t, "pi")
	at := freeAddress(t)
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
		said := strings.Contains(out, "this computer is a hub of the group.\n") && strings.Count(out, "\n") == 2
		// Nobody made the server a user of its own here.
		return said && strings.Contains(out, "\n  Its server runs as the user of the CBB service") &&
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
