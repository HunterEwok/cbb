// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build unix

package service

import (
	"fmt"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/porttest"
)

// heldAddress is a loopback address that is kept for one server, also while
// it does not run.
func heldAddress(t *testing.T) string {
	t.Helper()
	port, release, err := porttest.Hold(1)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(release)
	return fmt.Sprintf("127.0.0.1:%d", port)
}

// TestServerOfOnesOwn: a person runs cbb-mailbox and gives the group its
// link on standard input. The group's device meets the others there, says
// when the server is gone, and comes back to it, also after a start of its
// own. Neither what the commands say nor a log has the secret path.
func TestServerOfOnesOwn(t *testing.T) {
	bin := filepath.Join(filepath.Dir(rustService(t)), "cbb-mailbox")
	if other := os.Getenv("CBB_TEST_MAILBOX"); other != "" {
		bin = other
	}
	if _, err := os.Stat(bin); err != nil {
		t.Fatalf("cbb-mailbox belongs beside the cbb under test, or where CBB_TEST_MAILBOX says: build it with cargo build -p cbb-mailbox: %v", err)
	}
	dir, at := t.TempDir(), heldAddress(t)
	settings, log := filepath.Join(dir, "settings"), filepath.Join(dir, "log")
	if err := os.WriteFile(settings, []byte("listen = "+at+"\nfolder = "+filepath.Join(dir, "data")+"\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	server := func() *exec.Cmd {
		t.Helper()
		out, err := os.OpenFile(log, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o600)
		if err != nil {
			t.Fatal(err)
		}
		defer func() { _ = out.Close() }()
		c := exec.Command(bin, "-settings", settings)
		c.Env = append(os.Environ(), "CBB_DEBUG=1")
		c.Stdout, c.Stderr = out, out
		if err := c.Start(); err != nil {
			t.Fatal(err)
		}
		t.Cleanup(func() {
			_ = c.Process.Kill()
			_ = c.Wait()
		})
		waitFor(t, "the server listens", func() bool {
			c, err := net.Dial("tcp", at)
			if err != nil {
				return false
			}
			_ = c.Close()
			return true
		})
		return c
	}
	first := server()
	said, err := exec.Command(bin, "link", at, "-settings", settings).CombinedOutput()
	link := strings.TrimSpace(string(said))
	if err != nil || !strings.HasPrefix(link, "cbb://server?") {
		t.Fatalf("the link: %v: %s", err, said)
	}
	_, path, ok := strings.Cut(link, "path=")
	path, _, _ = strings.Cut(path, "&")
	if !ok || len(path) != 32 {
		t.Fatalf("the link has no secret path: %s", link)
	}

	pi := startInGroup(t, "pi")
	var heard strings.Builder
	run := func(stdin string, args ...string) (string, int) {
		t.Helper()
		out, code := pi.run(t, stdin, args...)
		heard.WriteString(out)
		return out, code
	}
	wrong := strings.Replace(link, path, strings.Repeat("0", 32), 1)
	if out, code := run(wrong+"\n", "global", "server", "-yes", "-"); code == 0 {
		t.Errorf("the group took a server that does not answer to the link: %s", out)
	}
	if out, _ := run("", "global", "server"); !strings.Contains(out, "cbb.tools:443") {
		t.Errorf("the server after a link that was refused: %s", out)
	}
	if out, code := run(link+"\n", "global", "server", "-yes", "-"); code != 0 || !strings.Contains(out, "The server of the group: "+at) {
		t.Fatalf("cbb global server exited with %d: %s", code, out)
	}
	if out, code := run("", "global", "on", "-yes"); code != 0 {
		t.Fatalf("cbb global on exited with %d: %s", code, out)
	}
	connected := func() bool {
		a := pi.status(t).Away
		return a != nil && a.On && a.Connected && a.Address == at && a.SecretPath && !a.Project && a.Problem == nil
	}
	waitFor(t, "the device has its mailbox at the server", connected)

	_ = first.Process.Kill()
	waitFor(t, "the device says that the server is gone", func() bool {
		a := pi.status(t).Away
		return a != nil && !a.Connected && a.Problem != nil && a.Problem.Message != "" && a.Problem.Details != ""
	})
	run("", "global")
	server()
	waitUpTo(t, 40*time.Second, "the device is at the server again", connected)
	pi = restartService(t, pi)
	waitFor(t, "the device is at the server after a start of its own", connected)
	run("", "global")
	run("", "status")

	ofServer, err := os.ReadFile(log)
	if err != nil {
		t.Fatal(err)
	}
	for what, text := range map[string]string{"what the commands said": heard.String(), "the server's log": string(ofServer)} {
		if strings.Contains(text, path) {
			t.Errorf("%s has the secret path: %s", what, text)
		}
	}
	if pi.logged(path) {
		t.Error("the log of the device has the secret path")
	}
}
