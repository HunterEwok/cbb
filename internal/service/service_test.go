// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// testService is a cbb service that a test runs.
type testService struct {
	name   string
	dir    string
	socket string // the control socket
	env    []string
	args   []string // what follows cbb service
	cmd    *exec.Cmd
	done   chan error

	logMu sync.Mutex
	lines []string // what it logged
}

// rustService is the cbb under test (member/) that CBB_TEST_RUST_SERVICE
// names, with cbb-helper beside it. It is a build that reads the tests'
// hooks, which a release's ignores.
func rustService(t *testing.T) string {
	t.Helper()
	bin := os.Getenv("CBB_TEST_RUST_SERVICE")
	if bin == "" {
		t.Skip("CBB_TEST_RUST_SERVICE is not set: the service's tests run cbb, with cbb-helper beside it")
	}
	if ok, err := testHooksBuilt(); err != nil {
		t.Fatalf("cbb version: %v", err)
	} else if !ok {
		t.Fatal("the service's tests steer cbb through their hooks: build it with cargo build --release -p cbb-member --features testhooks, and cbb-helper with go build -tags testhooks")
	}
	return bin
}

// testHooksBuilt tells, once, whether the cbb under test reads the tests'
// hooks (CBB_TEST_*): its version names the feature testhooks.
var testHooksBuilt = sync.OnceValues(func() (bool, error) {
	out, err := exec.Command(os.Getenv("CBB_TEST_RUST_SERVICE"), "version").Output()
	if err != nil {
		return false, err
	}
	first, _, _ := strings.Cut(string(out), "\n")
	return strings.Contains(first, "testhooks"), nil
})

// startService starts a service in no group, with env added to its
// environment (docs/reference/config.md); it stops with the test.
func startService(t *testing.T, name string, env ...string) *testService {
	t.Helper()
	bin := rustService(t)
	// The path of a socket is short on some systems.
	dir, err := os.MkdirTemp("", "cb")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	return start(t, bin, name, dir, env, "-no-listen", "-no-mdns")
}

// startInGroup starts a service that is the host of the ready-made test
// group, whose other devices are off.
func startInGroup(t *testing.T, name string, env ...string) *testService {
	t.Helper()
	return startService(t, name, append(env, "CBB_TEST_GROUP=host")...)
}

// restartService stops a service and starts it again with its state.
func restartService(t *testing.T, s *testService) *testService {
	t.Helper()
	s.stop()
	return start(t, rustService(t), s.name, s.dir, s.env, s.args...)
}

func start(t *testing.T, bin, name, dir string, env []string, args ...string) *testService {
	t.Helper()
	s := &testService{name: name, dir: dir, socket: filepath.Join(dir, "c.sock"), env: env, args: args, done: make(chan error, 1)}
	all := append([]string{"-state", dir, "-socket", s.socket, "-debug", "service", "-name", name}, args...)
	s.cmd = exec.Command(bin, all...)
	s.cmd.Env = append(os.Environ(), env...)
	s.cmd.Stdout, s.cmd.Stderr = testWriter{t, name + ": ", s}, testWriter{t, name + ": ", s}
	// A child of cbb's that outlives it, such as a cbb-helper, keeps the
	// log's pipes open: the wait ends anyway, so that the test fails where
	// it went wrong rather than hanging the package.
	s.cmd.WaitDelay = 10 * time.Second
	if err := s.cmd.Start(); err != nil {
		t.Fatal(err)
	}
	go func() { s.done <- s.cmd.Wait() }()
	t.Cleanup(s.stop)
	// The admin socket, which the tests dial, opens after the control socket.
	for deadline := time.Now().Add(10 * time.Second); ; time.Sleep(20 * time.Millisecond) {
		if c, err := control.Dial(adminSocket(s.socket)); err == nil {
			_ = c.Close()
			return s
		}
		select {
		case err := <-s.done:
			s.cmd = nil
			t.Fatalf("%s ended at the start: %v", name, err)
		default:
		}
		if time.Now().After(deadline) {
			t.Fatalf("the admin socket of %s never appeared", name)
		}
	}
}

// adminSocket is where the service whose control socket is at path takes the
// commands that change the group (admin_socket, member/src/control.rs).
func adminSocket(path string) string {
	dir := filepath.Dir(path)
	if runtime.GOOS == "windows" {
		dir = filepath.Join(dir, "admin")
	}
	return filepath.Join(dir, "admin.sock")
}

// stop asks the service to stop and waits for its end.
func (s *testService) stop() {
	if s.cmd == nil {
		return
	}
	_ = s.cmd.Process.Signal(os.Interrupt)
	kill := time.AfterFunc(5*time.Second, func() { _ = s.cmd.Process.Kill() })
	err := <-s.done
	kill.Stop()
	s.cmd = nil
	if err != nil {
		s.logMu.Lock()
		s.lines = append(s.lines, "it ended: "+err.Error())
		s.logMu.Unlock()
	}
}

// logged reports whether the service logged a line that contains part.
func (s *testService) logged(part string) bool {
	s.logMu.Lock()
	defer s.logMu.Unlock()
	return slices.ContainsFunc(s.lines, func(l string) bool { return strings.Contains(l, part) })
}

// testWriter logs what a service writes, and keeps it for logged.
type testWriter struct {
	t      *testing.T
	prefix string
	s      *testService
}

func (w testWriter) Write(p []byte) (int, error) {
	for _, line := range strings.Split(strings.TrimRight(string(p), "\n"), "\n") {
		w.t.Log(w.prefix + line)
		w.s.logMu.Lock()
		w.s.lines = append(w.s.lines, line)
		w.s.logMu.Unlock()
	}
	return len(p), nil
}

// dial connects to the service's admin socket, which takes every operation,
// with a deadline, so that a missing answer fails the test instead of
// hanging it.
func (s *testService) dial(t *testing.T) *control.Client {
	t.Helper()
	return dialSocket(t, adminSocket(s.socket))
}

// dialUser connects to the socket every user of the computer reaches.
func (s *testService) dialUser(t *testing.T) *control.Client {
	t.Helper()
	return dialSocket(t, s.socket)
}

func dialSocket(t *testing.T, path string) *control.Client {
	t.Helper()
	c, err := control.Dial(path)
	if err != nil {
		t.Fatal(err)
	}
	_ = c.SetDeadline(time.Now().Add(20 * time.Second))
	return c
}

func (s *testService) do(t *testing.T, h control.Header, payload string) (*control.Message, error) {
	t.Helper()
	c := s.dial(t)
	defer func() { _ = c.Close() }()
	return c.Do(&control.Message{Header: h, Payload: []byte(payload)})
}

// must is do for a request that is not refused.
func (s *testService) must(t *testing.T, h control.Header, payload string) *control.Message {
	t.Helper()
	m, err := s.do(t, h, payload)
	if err != nil {
		t.Fatalf("%s %s: %v", h.Op, h.Name, err)
	}
	return m
}

// refused checks that a request is refused with reason in its words.
func (s *testService) refused(t *testing.T, h control.Header, payload, reason string) {
	t.Helper()
	if _, err := s.do(t, h, payload); err == nil || !strings.Contains(err.Error(), reason) {
		t.Errorf("%s %s: %v, want %q", h.Op, h.Name, err, reason)
	}
}

func (s *testService) status(t *testing.T) *control.Status {
	t.Helper()
	return s.must(t, control.Header{Op: control.OpStatus}, "").Status
}

func (s *testService) paste(t *testing.T) string {
	t.Helper()
	m, err := s.do(t, control.Header{Op: control.OpPaste}, "")
	if err != nil {
		return ""
	}
	return string(m.Payload)
}

// run runs the command line of cbb against the service, with stdin, and
// returns what it wrote and how it exited.
func (s *testService) run(t *testing.T, stdin string, args ...string) (string, int) {
	t.Helper()
	cmd := exec.Command(rustService(t), append([]string{"-state", s.dir, "-socket", s.socket}, args...)...)
	cmd.Stdin = strings.NewReader(stdin)
	var out bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &out
	if err := cmd.Run(); err != nil && cmd.ProcessState == nil {
		t.Fatalf("cbb %s: %v", strings.Join(args, " "), err)
	}
	return out.String(), cmd.ProcessState.ExitCode()
}

// buildHelper builds cbb-helper into a folder of the test.
func buildHelper(t *testing.T) string {
	t.Helper()
	helper := filepath.Join(t.TempDir(), "cbb-helper")
	if out, err := exec.Command("go", "build", "-tags", "testhooks", "-o", helper, "github.com/HunterEwok/cbb/cmd/cbb-helper").CombinedOutput(); err != nil {
		t.Fatalf("go build cbb-helper: %v\n%s", err, out)
	}
	return helper
}

func waitFor(t *testing.T, what string, ok func() bool) {
	t.Helper()
	waitUpTo(t, 10*time.Second, what, ok)
}

// waitUpTo waits up to d for ok; on a timeout, the message has what each
// of state says.
func waitUpTo(t *testing.T, d time.Duration, what string, ok func() bool, state ...func() string) {
	t.Helper()
	for deadline := time.Now().Add(d); !ok(); time.Sleep(20 * time.Millisecond) {
		if time.Now().After(deadline) {
			for _, f := range state {
				what += "; " + f()
			}
			t.Fatalf("timed out waiting for %s", what)
		}
	}
}

// TestWatcher: a desktop connector gets what the command line copies into
// its clipboard, and the service takes what the desktop reports as copied.
func TestWatcher(t *testing.T) {
	s := startInGroup(t, "beta")
	w := s.dial(t)
	defer func() { _ = w.Close() }()
	if _, err := w.Do(&control.Message{Header: control.Header{Op: control.OpWatch}}); err != nil {
		t.Fatal(err)
	}
	s.must(t, control.Header{Op: control.OpCopy}, "for the desktop")
	m, err := w.Receive()
	if err != nil || m.Op != control.OpWrite || string(m.Payload) != "for the desktop" || m.Seq == 0 || m.Kind != control.KindText {
		t.Fatalf("watcher got %+v, %v", m, err)
	}
	for _, h := range []control.Header{
		{Op: control.OpCopied, Kind: control.KindText},
		{Op: control.OpCopied, Via: control.ViaUniversal},
	} {
		text := "from the desktop " + h.Via
		if err := w.Send(&control.Message{Header: h, Payload: []byte(text)}); err != nil {
			t.Fatal(err)
		}
		waitFor(t, "the service has "+text, func() bool { return s.paste(t) == text })
	}
}

// TestWatcherGetsAMissedWrite: a write made while no watcher was connected
// goes to the next one, instead of the stale text its clipboard holds.
func TestWatcherGetsAMissedWrite(t *testing.T) {
	s := startInGroup(t, "beta")
	s.must(t, control.Header{Op: control.OpCopy}, "while the desktop was away")
	w := s.dial(t)
	defer func() { _ = w.Close() }()
	if _, err := w.Do(&control.Message{Header: control.Header{Op: control.OpWatch}, Payload: []byte("stale desktop text")}); err != nil {
		t.Fatal(err)
	}
	m, err := w.Receive()
	if err != nil || m.Op != control.OpWrite || string(m.Payload) != "while the desktop was away" {
		t.Fatalf("watcher got %+v, %v", m, err)
	}
	if got := s.paste(t); got != "while the desktop was away" {
		t.Errorf("paste %q after the watcher started", got)
	}
	_ = w.Close()
	// Without a missed write, what the watcher reports is the clipboard.
	w2 := s.dial(t)
	defer func() { _ = w2.Close() }()
	if _, err := w2.Do(&control.Message{Header: control.Header{Op: control.OpWatch}, Payload: []byte("on the desktop")}); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the service knows the desktop text", func() bool { return s.paste(t) == "on the desktop" })
}

// TestControlSocketMode: the control socket is for the users of the
// service's group, the admin socket for root and the service's user only.
func TestControlSocketMode(t *testing.T) {
	pi := startService(t, "pi")
	for _, admin := range []bool{false, true} {
		path := pi.socket
		if admin {
			path = adminSocket(path)
		}
		fi, err := os.Lstat(path)
		if err != nil {
			t.Fatal(err)
		}
		checkSocketAccess(t, path, fi, admin)
	}
}

// TestAdminOpsOnlyOnTheAdminSocket: what changes the group is refused on the
// socket every user reaches, in a group or not.
func TestAdminOpsOnlyOnTheAdminSocket(t *testing.T) {
	for _, s := range []*testService{startService(t, "pi"), startInGroup(t, "host")} {
		for _, op := range []string{control.OpNew, control.OpPair, control.OpRemove, control.OpAway, control.OpMakeAdmin, "unknown"} {
			c := s.dialUser(t)
			_, err := c.Do(&control.Message{Header: control.Header{Op: op, Name: "x"}})
			_ = c.Close()
			if err == nil || !strings.Contains(err.Error(), "administrator") {
				t.Errorf("%s on the control socket of %s: %v", op, s.name, err)
			}
		}
		c := s.dialUser(t)
		if _, err := c.Do(&control.Message{Header: control.Header{Op: control.OpStatus}}); err != nil {
			t.Errorf("status on the control socket of %s: %v", s.name, err)
		}
		_ = c.Close()
	}
}
