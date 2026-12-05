// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package desktop

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/godbus/dbus/v5"
	"github.com/godbus/dbus/v5/prop"

	"github.com/HunterEwok/cbb/internal/connector"
	"github.com/HunterEwok/cbb/internal/ei"
	"github.com/HunterEwok/cbb/internal/ei/eitest"
)

// fakePortal plays xdg-desktop-portal's RemoteDesktop on a private bus,
// with an EIS server for each session.
type fakePortal struct {
	t    *testing.T
	conn *dbus.Conn

	mu       sync.Mutex
	decline  bool          // the user says no in the dialog
	answer   chan struct{} // if set, the user answers in the dialog once it is closed
	restored []string      // the restore tokens the client brought
	servers  []*eitest.Server

	noSession bool   // CreateSession answers without a session
	startCode uint32 // Start's answer, when not 0 (success) or 1 (declined)
	noEIS     bool   // ConnectToEIS fails
}

func (f *fakePortal) respond(sender dbus.Sender, opts map[string]dbus.Variant, code uint32, results map[string]dbus.Variant, after <-chan struct{}) dbus.ObjectPath {
	tok, _ := opts["handle_token"].Value().(string)
	name := strings.ReplaceAll(strings.TrimPrefix(string(sender), ":"), ".", "_")
	path := dbus.ObjectPath(fmt.Sprintf("/org/freedesktop/portal/desktop/request/%s/%s", name, tok))
	go func() {
		if after != nil {
			<-after
		}
		_ = f.conn.Emit(path, portalRequest+".Response", code, results)
	}()
	return path
}

func (f *fakePortal) CreateSession(sender dbus.Sender, opts map[string]dbus.Variant) (dbus.ObjectPath, *dbus.Error) {
	f.mu.Lock()
	none := f.noSession
	f.mu.Unlock()
	if none {
		return f.respond(sender, opts, 0, map[string]dbus.Variant{}, nil), nil
	}
	return f.respond(sender, opts, 0, map[string]dbus.Variant{"session_handle": dbus.MakeVariant("/org/freedesktop/portal/desktop/session/1")}, nil), nil
}

func (f *fakePortal) SelectDevices(sender dbus.Sender, session dbus.ObjectPath, opts map[string]dbus.Variant) (dbus.ObjectPath, *dbus.Error) {
	if types, _ := opts["types"].Value().(uint32); types != portalKeyboard {
		f.t.Errorf("SelectDevices asked for devices %d", types)
	}
	f.mu.Lock()
	if t, ok := opts["restore_token"].Value().(string); ok {
		f.restored = append(f.restored, t)
	}
	f.mu.Unlock()
	return f.respond(sender, opts, 0, map[string]dbus.Variant{}, nil), nil
}

func (f *fakePortal) Start(sender dbus.Sender, session dbus.ObjectPath, parent string, opts map[string]dbus.Variant) (dbus.ObjectPath, *dbus.Error) {
	f.mu.Lock()
	decline, answer, code := f.decline, f.answer, f.startCode
	f.mu.Unlock()
	if code != 0 {
		return f.respond(sender, opts, code, map[string]dbus.Variant{}, answer), nil
	}
	if decline {
		return f.respond(sender, opts, 1, map[string]dbus.Variant{}, answer), nil
	}
	return f.respond(sender, opts, 0, map[string]dbus.Variant{"devices": dbus.MakeVariant(portalKeyboard),
		"restore_token": dbus.MakeVariant("restore-1")}, answer), nil
}

func (f *fakePortal) ConnectToEIS(session dbus.ObjectPath, opts map[string]dbus.Variant) (dbus.UnixFD, *dbus.Error) {
	f.mu.Lock()
	no := f.noEIS
	f.mu.Unlock()
	if no {
		return 0, dbus.MakeFailedError(errors.New("no EIS here"))
	}
	s, fd, err := eitest.New()
	if err != nil {
		return 0, dbus.MakeFailedError(err)
	}
	f.mu.Lock()
	f.servers = append(f.servers, s)
	f.mu.Unlock()
	return dbus.UnixFD(fd), nil //nolint:gosec // G115: a file descriptor fits 32 bits
}

// server is the EIS server of the latest session.
func (f *fakePortal) server() *eitest.Server {
	f.mu.Lock()
	defer f.mu.Unlock()
	if len(f.servers) == 0 {
		return nil
	}
	return f.servers[len(f.servers)-1]
}

// startPortal runs a private bus with a fake portal on it and returns the
// bus's address.
func startPortal(t *testing.T, version uint32) (*fakePortal, string) {
	t.Helper()
	addr := startBus(t)
	conn, err := dbus.Connect(addr)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = conn.Close() })
	f := &fakePortal{t: t, conn: conn}
	if err := conn.Export(f, portalPath, portalRemote); err != nil {
		t.Fatal(err)
	}
	if _, err := prop.Export(conn, portalPath, prop.Map{portalRemote: {"version": {Value: version}}}); err != nil {
		t.Fatal(err)
	}
	if r, err := conn.RequestName(portalBus, dbus.NameFlagDoNotQueue); err != nil || r != dbus.RequestNameReplyPrimaryOwner {
		t.Fatalf("taking the portal's name: %v %v", r, err)
	}
	return f, addr
}

// startBus runs a private session bus and returns its address.
func startBus(t *testing.T) string {
	t.Helper()
	if _, err := exec.LookPath("dbus-daemon"); err != nil {
		if os.Getenv("CI") != "" {
			t.Fatal("no dbus-daemon")
		}
		t.Skip("no dbus-daemon")
	}
	cmd := exec.Command("dbus-daemon", "--session", "--nofork", "--print-address=1", "--address=unix:dir="+t.TempDir())
	out, err := cmd.StdoutPipe()
	if err != nil {
		t.Fatal(err)
	}
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		_ = cmd.Process.Kill()
		_ = cmd.Wait()
	})
	addr, err := bufio.NewReader(out).ReadString('\n')
	if err != nil {
		t.Fatal(err)
	}
	return strings.TrimSpace(addr)
}

func openPortal(t *testing.T, addr string) *portal {
	t.Helper()
	conn, err := dbus.Connect(addr)
	if err != nil {
		t.Fatal(err)
	}
	p := portalOn(conn, t.Logf)
	if p == nil {
		_ = conn.Close()
		return nil
	}
	t.Cleanup(p.close)
	return p
}

func wantKeys(t *testing.T, s *eitest.Server, want []eitest.Key) {
	t.Helper()
	for _, w := range want {
		if k := <-s.Keys; k != w {
			t.Fatalf("the EIS server got %+v, want %+v", k, w)
		}
	}
}

// TestPortal checks the RemoteDesktop session: the first paste starts it,
// the keys reach the compositor's EIS server, and the restore token the
// portal gives is kept and brought to the next session.
func TestPortal(t *testing.T) {
	t.Setenv("XDG_STATE_HOME", t.TempDir())
	f, addr := startPortal(t, 2)
	p := openPortal(t, addr)
	if p == nil {
		t.Fatal("no portal at version 2")
	}
	if err := p.ready(); err != nil {
		t.Fatal(err)
	}
	if err := p.press([]ei.Key{{Code: ei.KeyLeftShift, Press: true}, {Code: ei.KeyInsert, Press: true}, {Code: ei.KeyInsert}, {Code: ei.KeyLeftShift}}); err != nil {
		t.Fatal(err)
	}
	wantKeys(t, f.server(), []eitest.Key{{Code: ei.KeyLeftShift, Press: true}, {Code: ei.KeyInsert, Press: true}, {Code: ei.KeyInsert}, {Code: ei.KeyLeftShift}})
	dir, _ := stateDir()
	if b, err := os.ReadFile(filepath.Join(dir, portalTokenFile)); err != nil || strings.TrimSpace(string(b)) != "restore-1" {
		t.Errorf("the kept restore token: %q, %v", b, err)
	}

	// The compositor ends the session: the next paste starts a new one,
	// with the token, so the user is not asked again.
	p.mu.Lock()
	kbd := p.kbd
	p.mu.Unlock()
	_ = f.server().Close()
	kbd.Wait()
	if err := p.press([]ei.Key{{Code: ei.KeyEnter, Press: true}, {Code: ei.KeyEnter}}); err == nil {
		t.Fatal("keys went to a session that ended")
	}
	if err := p.ready(); err != nil {
		t.Fatal(err)
	}
	f.mu.Lock()
	restored := f.restored
	f.mu.Unlock()
	if len(restored) != 1 || restored[0] != "restore-1" {
		t.Errorf("the restore tokens brought: %q", restored)
	}
	if err := p.press([]ei.Key{{Code: ei.KeyEnter, Press: true}, {Code: ei.KeyEnter}}); err != nil {
		t.Fatal(err)
	}
	wantKeys(t, f.server(), []eitest.Key{{Code: ei.KeyEnter, Press: true}, {Code: ei.KeyEnter}})
}

// TestPortalDialog checks the answers in the portal's dialog: while the
// user has not answered, a paste is refused so that the sender pastes
// again; once they declined, every paste is refused.
func TestPortalDialog(t *testing.T) {
	t.Setenv("XDG_STATE_HOME", t.TempDir())
	f, addr := startPortal(t, 2)
	f.mu.Lock()
	answer := make(chan struct{})
	f.decline, f.answer = true, answer
	f.mu.Unlock()
	p := openPortal(t, addr)
	// The paste's wait for the dialog ends when the test says.
	p.wait = func(d time.Duration) <-chan time.Time {
		if d != portalAnswer {
			t.Errorf("a paste waits %v for the dialog, want %v", d, portalAnswer)
		}
		c := make(chan time.Time, 1)
		c <- time.Time{}
		return c
	}
	var r *connector.Refusal
	if err := p.ready(); !errors.As(err, &r) || !strings.Contains(r.Reason, "paste again") {
		t.Fatalf("a paste while the dialog is open: %v", err)
	}
	// A paste meanwhile waits for the same dialog, it opens no second one.
	if err := p.ready(); !errors.As(err, &r) || !strings.Contains(r.Reason, "paste again") {
		t.Fatalf("a second paste while the dialog is open: %v", err)
	}
	// The user declines; the start ends.
	p.mu.Lock()
	starting := p.starting
	p.mu.Unlock()
	close(answer)
	<-starting
	if err := p.ready(); !errors.As(err, &r) || !strings.Contains(r.Reason, "declined") {
		t.Fatalf("a paste after the user declined: %v", err)
	}
	f.mu.Lock()
	n := len(f.servers)
	f.mu.Unlock()
	if n != 0 {
		t.Errorf("%d EIS connections after the user declined", n)
	}
}

// TestPortalVersion checks that a portal older than version 2, which has
// no ConnectToEIS, is not used.
func TestPortalVersion(t *testing.T) {
	_, addr := startPortal(t, 1)
	if p := openPortal(t, addr); p != nil {
		t.Error("a portal at version 1 is used")
	}
}

// TestPortalFails: a session the portal does not make, a start that ends
// otherwise than with the user's yes or no (xdg-desktop-portal's
// Request.Response: 2, "ended in some other way") or no EIS connection
// leaves no keyboard, and the paste says what failed; keys with no session
// are refused.
func TestPortalFails(t *testing.T) {
	t.Setenv("XDG_STATE_HOME", t.TempDir())
	for name, c := range map[string]struct {
		set  func(f *fakePortal)
		want string
	}{
		"no session":  {func(f *fakePortal) { f.noSession = true }, "returned no session"},
		"start ended": {func(f *fakePortal) { f.startCode = 2 }, "Start ended with code 2"},
		"no EIS":      {func(f *fakePortal) { f.noEIS = true }, "ConnectToEIS"},
	} {
		t.Run(name, func(t *testing.T) {
			f, addr := startPortal(t, 2)
			f.mu.Lock()
			c.set(f)
			f.mu.Unlock()
			p := openPortal(t, addr)
			p.wait = func(time.Duration) <-chan time.Time { return nil } // waits for the start to end
			err := p.ready()
			var r *connector.Refusal
			if err == nil || errors.As(err, &r) || !strings.Contains(err.Error(), c.want) {
				t.Fatalf("got %v, want an error saying %q", err, c.want)
			}
			if err := p.press(nil); err == nil || !strings.Contains(err.Error(), "session ended") {
				t.Errorf("keys with no session: %v", err)
			}
		})
	}
}

// TestPortalStateDir: the restore token is kept in $XDG_STATE_HOME/cbb, or
// without it in ~/.local/state/cbb (the XDG Base Directory
// Specification); one that cannot be kept is logged.
func TestPortalStateDir(t *testing.T) {
	home := t.TempDir()
	t.Setenv("HOME", home)
	t.Setenv("XDG_STATE_HOME", "")
	if dir, err := stateDir(); err != nil || dir != filepath.Join(home, ".local", "state", "cbb") {
		t.Errorf("without XDG_STATE_HOME: %q, %v", dir, err)
	}
	var logged []string
	// The token's file is taken by a folder.
	if err := os.Mkdir(filepath.Join(home, "state"), 0o700); err != nil {
		t.Fatal(err)
	}
	if err := os.Mkdir(filepath.Join(home, "state", portalTokenFile), 0o700); err != nil {
		t.Fatal(err)
	}
	p := &portal{state: filepath.Join(home, "state"), logf: func(f string, a ...any) { logged = append(logged, fmt.Sprintf(f, a...)) }}
	p.saveToken("t")
	if len(logged) != 1 || !strings.Contains(logged[0], "restore token") {
		t.Errorf("logged %q", logged)
	}
	if got := (&portal{}).restoreToken(); got != "" {
		t.Errorf("a token without a folder: %q", got)
	}
	(&portal{}).saveToken("t") // nowhere to keep it: nothing happens
}
