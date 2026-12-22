// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"hash/crc32"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/actions"
	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/forward"
	"github.com/HunterEwok/cbb/internal/group"
	"github.com/HunterEwok/cbb/internal/mdns"
	"github.com/HunterEwok/cbb/internal/remotepaste"
	"github.com/HunterEwok/cbb/internal/tunnel"
	"github.com/HunterEwok/cbb/internal/vless/vlesstest"
)

// publishMember publishes a member by mDNS, as the real one publishes
// itself: TXT v, g and the extra strings, at this computer's addresses and
// port, until the end of the test.
func publishMember(t *testing.T, id, tag string, port int, extra ...string) {
	t.Helper()
	r, err := mdns.New(mdns.Config{ID: id, Port: uint16(port), TXT: append([]string{"v=1", "g=" + tag}, extra...)}) //nolint:gosec // G115: a port fits 16 bits
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan struct{})
	go func() { _ = r.Run(ctx); close(done) }()
	t.Cleanup(func() { cancel(); <-done })
}

// TestListenDialed: a member dials a member of the group that does not
// dial (TXT r=listen) as soon as it finds it, though its device ID is the
// higher one, which would otherwise wait for the other to dial. Only
// devices the records hold are dialed, so the one that listens takes the
// device ID of the other member, which stops.
func TestListenDialed(t *testing.T) {
	// On every address: the services dial the addresses mDNS publishes.
	ln, err := net.Listen("tcp", ":0")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = ln.Close() }()
	var dialed atomic.Int32
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			dialed.Add(1)
			_ = c.Close()
		}
	}()
	var h hub
	pi := startService(t, &h, "pi")
	laptop := startService(t, &h, "laptop")
	pairWith(t, pi, laptop) // the group exists from here
	group := pi.status(t).Group
	// The lower device ID stops and listens: the member left, with the
	// higher one, would wait 30 s for it to dial.
	lower := pi
	if laptop.status(t).Device < pi.status(t).Device {
		lower = laptop
	}
	id := lower.status(t).Device
	lower.stop()
	publishMember(t, id, group, ln.Addr().(*net.TCPAddr).Port, "r=listen")
	waitFor(t, "the member dialed the member that listens", func() bool { return dialed.Load() > 0 })
}

// startAlone runs the small device (Rust, member/) with the state in
// dir; it is stopped by stop or at the end of the test.
func startAlone(t *testing.T, bin, dir string, args ...string) *testService {
	t.Helper()
	return startAloneEnv(t, bin, dir, nil, args...)
}

// startAloneEnv is startAlone with env added to the small device's
// environment.
func startAloneEnv(t *testing.T, bin, dir string, env []string, args ...string) *testService {
	t.Helper()
	s := &testService{name: "small", dir: dir, socket: filepath.Join(dir, "c.sock")}
	cmd := exec.Command(bin, append([]string{"-state", dir, "-socket", s.socket, "-debug", "service"}, args...)...)
	if env != nil {
		cmd.Env = append(os.Environ(), env...)
	}
	// Each line names the service, by its -name when it has one, so that
	// a failing test's log tells the members apart.
	prefix := "small: "
	if i := slices.Index(args, "-name"); i >= 0 && i+1 < len(args) {
		prefix = args[i+1] + ": "
	}
	cmd.Stdout, cmd.Stderr = testWriter{t, prefix, s}, testWriter{t, prefix, s}
	// A child of cbb's that outlives it, such as a cbb-helper, keeps the
	// log's pipes open: the wait ends anyway, so that the test fails where
	// it went wrong rather than hanging the package.
	cmd.WaitDelay = 10 * time.Second
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	done := make(chan error, 1)
	s.done = done
	go func() { done <- cmd.Wait() }()
	s.cancel = func() {
		_ = cmd.Process.Signal(os.Interrupt)
		time.AfterFunc(5*time.Second, func() { _ = cmd.Process.Kill() })
	}
	t.Cleanup(s.stop)
	// The admin socket, which the tests dial, opens after the control socket.
	deadline := time.Now().Add(10 * time.Second)
	for {
		if c, err := control.Dial(control.AdminSocketFor(s.socket)); err == nil {
			_ = c.Close()
			return s
		}
		select {
		case err := <-s.done:
			s.cancel = nil
			t.Fatalf("the small device ended at the start: %v", err)
		default:
		}
		if time.Now().After(deadline) {
			t.Fatal("the admin socket of the small device never appeared")
		}
		time.Sleep(20 * time.Millisecond)
	}
}

// testWriter logs what a child process writes, and keeps it in the lines
// of s, if given, for logged.
type testWriter struct {
	t      *testing.T
	prefix string
	s      *testService
}

func (w testWriter) Write(p []byte) (int, error) {
	for _, line := range strings.Split(strings.TrimRight(string(p), "\n"), "\n") {
		w.t.Log(w.prefix + line)
		if w.s != nil {
			w.s.logMu.Lock()
			w.s.lines = append(w.s.lines, line)
			w.s.logMu.Unlock()
		}
	}
	return len(p), nil
}

// joinAlone has the small device join pi's group: cbb pair on pi shows a
// code, and cbb pair -code on the small device reads it from standard input
// and joins at pi's address. In a group of 0.6 it reads the link of the
// window's QR code, which names the window's ID: the address given here is
// the loopback one, which no window announces by mDNS. It returns the
// small device's state directory.
func joinAlone(t *testing.T, bin string, pi *testService) string {
	t.Helper()
	return joinAloneEnv(t, bin, pi, nil)
}

// joinAloneEnv is joinAlone with env added to cbb pair's environment.
func joinAloneEnv(t *testing.T, bin string, pi *testService, env []string) string {
	t.Helper()
	return joinAloneAs(t, bin, pi, "small", env)
}

// joinAloneAs is joinAloneEnv for a device of the name given.
func joinAloneAs(t *testing.T, bin string, pi *testService, name string, env []string) string {
	t.Helper()
	c, code, link := openWindowLink(t, pi)
	defer func() { _ = c.Close() }()
	if link != "" {
		code = link
	}
	pa := pi.addr()
	dir := t.TempDir()
	join := exec.Command(bin, "-state", dir, "-debug", "pair", "-name", name, "-code", pa)
	join.Stdin = strings.NewReader(code + "\n")
	if env != nil {
		join.Env = append(os.Environ(), env...)
	}
	join.Stderr = testWriter{t, name + " join: ", nil}
	out, err := join.Output()
	if err != nil || !strings.Contains(string(out), "Joined the group") {
		t.Fatalf("cbb pair: %v; %s", err, out)
	}
	if m, err := c.Receive(); err != nil || m.Name != name {
		t.Fatalf("pair on pi ended with %+v, %v", m, err)
	}
	if link != "" {
		// A group of 0.6 has no CA keys: the device keeps the group's
		// records and its own key, and no identity.json.
		if _, err := os.Stat(filepath.Join(dir, "group.cbor")); err != nil {
			t.Fatalf("%s keeps no records of 0.6: %v", name, err)
		}
		return dir
	}
	raw, err := os.ReadFile(filepath.Join(dir, "identity.json"))
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(raw), "_key") {
		t.Errorf("%s saved a CA key", name)
	}
	return dir
}

// TestAloneMember runs the small device among Go members: it joins with the
// code of cbb pair, gets no CA keys, is listed as a small device and syncs
// both ways. (Joining by the phone's QR code, where the phone dials the
// small device, is covered by the phone kits' tests.) CBB_TEST_ALONE names the
// small device's binary (cargo build at the top).
func TestAloneMember(t *testing.T) {
	bin := os.Getenv("CBB_TEST_ALONE")
	if bin == "" {
		t.Skip("CBB_TEST_ALONE is not set")
	}
	var h hub
	pi := startService(t, &h, "pi")
	laptop := startService(t, &h, "laptop")
	pairWith(t, pi, laptop)

	dir := joinAlone(t, bin, pi)
	pa := pi.addr()

	// The small device dials the computers, the desk too, and syncs with them.
	desk := startService(t, &h, "desk")
	pairWith(t, pi, desk)
	la := laptop.addr()
	da := desk.addr()
	free, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	port := free.Addr().(*net.TCPAddr).Port
	_ = free.Close()
	small := startAlone(t, bin, dir, "-no-mdns", "-port", strconv.Itoa(port), "-peer", pa, "-peer", la, "-peer", da)
	// The control socket answers while the service still loads its identity.
	waitFor(t, "the small device in the group", func() bool {
		_, err := small.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil
	})
	st := small.status(t)
	if st.Group != pi.status(t).Group || st.Role != "member" {
		t.Fatalf("small status %+v, want the group %s", st, pi.status(t).Group)
	}
	waitFor(t, "the small device connected", func() bool { return len(small.status(t).Peers) == 3 })
	if _, err := small.do(t, control.Header{Op: control.OpCopy}, "from the small device"); err != nil {
		t.Fatal(err)
	}
	for _, s := range []*testService{pi, laptop, desk} {
		waitFor(t, s.name+" has the small device text", func() bool { return s.paste(t) == "from the small device" })
	}
	if _, err := laptop.do(t, control.Header{Op: control.OpCopy}, "from the laptop"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the small device has the laptop text", func() bool { return small.paste(t) == "from the laptop" })

	// The ZX Spectrum Next's front end: texts in the Spectrum character set,
	// with their length and CRC-32 (member/README.md, "ZX Spectrum Next").
	zx := []byte("ZX \x605\rnext")
	next := exec.Command(bin, "-socket", small.socket, "next", "copy", strconv.Itoa(len(zx)), fmt.Sprintf("%08x", crc32.ChecksumIEEE(zx)))
	next.Stdin = bytes.NewReader(zx)
	if out, err := next.Output(); err != nil || string(out) != "CBBGO\rCBBOK\r" {
		t.Fatalf("cbb next copy: %v; %q", err, out)
	}
	waitFor(t, "the laptop has the Next's text", func() bool { return laptop.paste(t) == "ZX £5\nnext" })
	// .cbb text -s: a secret from the Next arrives as a secret.
	pw := []byte("hunter2")
	next = exec.Command(bin, "-socket", small.socket, "next", "copy", "-secret", strconv.Itoa(len(pw)), fmt.Sprintf("%08x", crc32.ChecksumIEEE(pw)))
	next.Stdin = bytes.NewReader(pw)
	if out, err := next.Output(); err != nil || string(out) != "CBBGO\rCBBOK\r" {
		t.Fatalf("cbb next copy -secret: %v; %q", err, out)
	}
	waitFor(t, "the laptop has the Next's secret", func() bool {
		m, err := laptop.do(t, control.Header{Op: control.OpPaste}, "")
		return err == nil && string(m.Payload) == "hunter2" && m.Kind == control.KindSecret
	})
	if _, err := laptop.do(t, control.Header{Op: control.OpCopy}, "to the `Next` £\nαβγδ"); err != nil {
		t.Fatal(err)
	}
	want := []byte("to the ?Next? \x60\r????")
	waitFor(t, "the small device has the laptop text for the Next", func() bool { return strings.HasPrefix(small.paste(t), "to the") })
	zxOut, err := exec.Command(bin, "-socket", small.socket, "next", "paste").Output()
	if wantOut := fmt.Sprintf("CBB1 %d %08x\r%s\rCBBOK\r", len(want), crc32.ChecksumIEEE(want), want); err != nil || string(zxOut) != wantOut {
		t.Fatalf("cbb next paste: %v; %q, want %q", err, zxOut, wantOut)
	}

	// Every member lists it as a small device, not an admin.
	for _, s := range []*testService{pi, laptop, small} {
		waitFor(t, s.name+" lists the small device", func() bool {
			for _, d := range s.devices(t) {
				if d.ID == st.Device {
					return d.Role == group.RoleMember && !d.Admin && d.Name == "small"
				}
			}
			return false
		})
	}

	// A new small device syncs and says so in its hello; the root turns its
	// sync off with a command, and it keeps it.
	if m := small.status(t).Mode; m != "shared" {
		t.Errorf("a new small device's mode is %q, want shared", m)
	}
	waitFor(t, "the laptop sees the small device's mode", func() bool {
		for _, d := range laptop.devices(t) {
			if d.ID == st.Device {
				return d.Mode == "shared"
			}
		}
		return false
	})
	// The small device offers its key for sealed messages in its own
	// statement, which the root keeps beside the records: the root's
	// command, sealed to that key, goes once the root has it.
	waitFor(t, "the root commands the small device, sealed to its key", func() bool {
		_, err := pi.do(t, control.Header{Op: control.OpSync, Device: st.Device, On: control.Bool(false)}, "")
		return err == nil
	})
	if m := small.status(t).Mode; m != "own" {
		t.Errorf("after the root's command the small device's mode is %q, want own", m)
	}
	// A command with orders is always sealed (format section 6); the
	// device says what it carried out.
	if !small.logged("turned sync off here") {
		t.Error("the small device did not open the command sealed to it")
	}
	if b, err := os.ReadFile(filepath.Join(dir, syncFile)); err != nil || !strings.Contains(string(b), `"off":true`) {
		t.Errorf("the small device's %s: %q, %v", syncFile, b, err)
	}
	if _, err := laptop.do(t, control.Header{Op: control.OpSync, Device: st.Device, On: control.Bool(true)}, ""); err == nil {
		t.Error("a device that is no admin turned the small device's sync on")
	}
	if _, err := small.do(t, control.Header{Op: control.OpSync, On: control.Bool(true)}, ""); err != nil || small.status(t).Mode != "shared" {
		t.Errorf("cbb sync on on the small device: %v", err)
	}

	// The small device and the desk dial each other, the lower device ID
	// first; with the other computers off the two still sync.
	publishMember(t, st.Device, st.Group, port)
	waitUpTo(t, 45*time.Second, "the desk connected to all three", func() bool { return len(desk.status(t).Peers) == 3 })
	pi.stop()
	laptop.stop()
	waitFor(t, "the desk and the small device alone", func() bool {
		return len(desk.status(t).Peers) == 1 && len(small.status(t).Peers) == 1
	})
	if _, err := desk.do(t, control.Header{Op: control.OpCopy}, "from the desk"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the small device has the desk text", func() bool { return small.paste(t) == "from the desk" })
	if _, err := small.do(t, control.Header{Op: control.OpCopy}, "back from the small device"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the desk has the small device text", func() bool { return desk.paste(t) == "back from the small device" })
}

// TestAloneRemotePaste: an admin's paste reaches the small device's tmux
// target, played here by the test, once the small device's own user turned
// remote paste on; the small device keeps the full member's rules and log,
// and any admin turns it off there.
func TestAloneRemotePaste(t *testing.T) {
	bin := os.Getenv("CBB_TEST_ALONE")
	if bin == "" {
		t.Skip("CBB_TEST_ALONE is not set")
	}
	var h hub
	pi := startService(t, &h, "pi")
	dir := joinAlone(t, bin, pi)
	pa := pi.addr()
	// The small device's clock, for its limit of one a second.
	clock := newTestClock(t, 0)
	small := startAloneEnv(t, bin, dir, []string{clock.env()}, "-no-mdns", "-no-listen", "-peer", pa)
	waitFor(t, "the small device connected", func() bool {
		m, err := small.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil && len(m.Status.Peers) == 1
	})
	// pi sends to the small device, so it must see the connection too: under
	// qemu it can come a moment after the small device's side.
	waitFor(t, "pi has the small device", func() bool { return len(pi.status(t).Peers) == 1 })
	paste := func(text string, h control.Header) error {
		h.Op, h.Device = control.OpPasteOn, "small"
		_, err := pi.do(t, h, text)
		return err
	}
	wantRefused := func(what, text string, h control.Header, reason string) {
		t.Helper()
		if err := paste(text, h); err == nil || !strings.Contains(err.Error(), reason) {
			t.Errorf("%s: %v, want %q", what, err, reason)
		}
		clock.nextSecond(t) // one paste a second from one sender
	}
	// Remote paste is on from the join (D-152): its user turns it off.
	if m, err := small.do(t, control.Header{Op: control.OpReceive, Name: "off"}, ""); err != nil || m.Status == nil || m.Status.Paste == nil || m.Status.Paste.On {
		t.Fatalf("paste-receive off: %+v, %v", m, err)
	}
	wantRefused("off", "ls", control.Header{}, "remote paste is off on this device")
	if m, err := small.do(t, control.Header{Op: control.OpReceive, Name: "on"}, ""); err != nil || m.Status == nil || m.Status.Paste == nil || !m.Status.Paste.On {
		t.Fatalf("paste-receive on: %+v, %v", m, err)
	}
	wantRefused("no target", "ls", control.Header{}, "nothing on this device can paste")

	// The tmux helper offers to paste.
	w := small.dial(t)
	defer func() { _ = w.Close() }()
	if _, err := w.Do(&control.Message{Header: control.Header{Op: control.OpWatch, Inject: targetTmux}}); err != nil {
		t.Fatal(err)
	}
	got := make(chan *control.Message, 4)
	go func() {
		for {
			m, err := w.Receive()
			if err != nil {
				return
			}
			if m.Op != control.OpInject {
				t.Errorf("the tmux helper got %q", m.Op)
				continue
			}
			got <- m
			ans := control.Header{Op: control.OpInjected, Seq: m.Seq}
			if strings.Contains(string(m.Payload), "locked") {
				ans.Error, ans.Refused = "the tmux client is locked", true
			}
			_ = w.Send(&control.Message{Header: ans})
		}
	}()
	waitFor(t, "the small device offers tmux", func() bool {
		p := small.status(t).Paste
		return p != nil && len(p.Targets) == 1 && p.Targets[0] == targetTmux
	})
	out, err := exec.Command(bin, "-socket", small.socket, "paste-receive").Output()
	if err != nil || !strings.Contains(string(out), "Remote paste is on: the group's admins may paste here, without Enter.") {
		t.Errorf("cbb paste-receive: %v; %s", err, out)
	}
	if err := paste("echo \x1b[31mhi\x1b[0m", control.Header{Method: "type"}); err != nil {
		t.Fatal(err)
	}
	if m := <-got; string(m.Payload) != "echo hi" || m.Method != "type" || m.Enter || m.Name != "pi" {
		t.Errorf("tmux got %q %+v", m.Payload, m.Header)
	}
	clock.nextSecond(t)
	wantRefused("a line break", "two\nlines", control.Header{}, "the text has a line break")
	wantRefused("enter", "ls", control.Header{Enter: true}, "without Enter only")
	wantRefused("locked", "locked", control.Header{}, "the tmux client is locked")
	<-got
	if len(got) != 0 {
		t.Error("a refused paste reached tmux")
	}

	// The log keeps who and how, never the text, in the full member's file.
	log, err := remotepaste.ReadLog(dir)
	if err != nil || len(log) != 6 {
		t.Fatalf("the log: %+v, %v", log, err)
	}
	if e := log[2]; e.Result != "done" || e.Len != len("echo hi") || e.Method != "type" || e.Name != "pi" {
		t.Errorf("the paste's entry: %+v", e)
	}

	// Any admin turns it off.
	if _, err := pi.do(t, control.Header{Op: control.OpReceive, Name: "off", Device: "small"}, ""); err != nil {
		t.Fatal(err)
	}
	if p := small.status(t).Paste; p == nil || p.On {
		t.Errorf("after paste-off: %+v", p)
	}
	if set, err := remotepaste.Load(dir); err != nil || set.On {
		t.Errorf("the small device's settings: %+v, %v", set, err)
	}
}

// TestAloneKeysGrant: the Rust service lets the uinput helper press the keys
// of a remote paste it handed to a desktop session only, for that session's
// user: the paste keys once, Enter once when the command asked for it, and
// none after the session answered, as TestKeysGrant on the Go service.
func TestAloneKeysGrant(t *testing.T) {
	bin := os.Getenv("CBB_TEST_ALONE")
	if bin == "" {
		t.Skip("CBB_TEST_ALONE is not set")
	}
	var h hub
	pi := startService(t, &h, "pi")
	dir := joinAlone(t, bin, pi)
	small := startAlone(t, bin, dir, "-no-mdns", "-no-listen", "-peer", pi.addr())
	waitFor(t, "the small device connected", func() bool {
		m, err := small.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil && len(m.Status.Peers) == 1
	})
	waitFor(t, "pi has the small device", func() bool { return len(pi.status(t).Peers) == 1 })
	if _, err := small.do(t, control.Header{Op: control.OpReceive, Name: "on", Enter: true}, ""); err != nil {
		t.Fatal(err)
	}
	uid := strconv.Itoa(os.Getuid())
	keys := func(grant, req string) error {
		c, err := control.Dial(small.socket)
		if err != nil {
			t.Fatal(err)
		}
		defer func() { _ = c.Close() }()
		_ = c.SetDeadline(time.Now().Add(10 * time.Second))
		_, err = c.Do(&control.Message{Header: control.Header{Op: control.OpKeys, Name: req, Value: uid, Keys: grant}})
		return err
	}
	w := small.dial(t)
	defer func() { _ = w.Close() }()
	_ = w.SetDeadline(time.Now().Add(60 * time.Second))
	if _, err := w.Do(&control.Message{Header: control.Header{Op: control.OpWatch, Inject: targetDesktop, PasteOnly: true}}); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the small device offers the desktop", func() bool {
		p := small.status(t).Paste
		return p != nil && len(p.Targets) == 1 && p.Targets[0] == targetDesktop
	})
	pasted := make(chan error, 1)
	go func() {
		_, err := pi.do(t, control.Header{Op: control.OpPasteOn, Device: "small", Enter: true}, "ls")
		pasted <- err
	}()
	m, err := w.Receive()
	if err != nil || m.Op != control.OpInject || len(m.Keys) != 32 || !m.Enter {
		t.Fatalf("the desktop session got %+v, %v", m, err)
	}
	if err := keys(m.Keys, "enter"); err == nil {
		t.Error("Enter before the paste keys")
	}
	// Another grant differs in its first byte; one grant in 256 starts
	// with 00 itself.
	other := "00" + m.Keys[2:]
	if other == m.Keys {
		other = "ff" + m.Keys[2:]
	}
	if err := keys(other, "paste"); err == nil {
		t.Error("the paste keys under another grant")
	}
	if err := keys(m.Keys, "paste"); err != nil {
		t.Errorf("the paste keys: %v", err)
	}
	if err := keys(m.Keys, "paste"); err == nil {
		t.Error("the paste keys twice")
	}
	if err := keys(m.Keys, "enter"); err != nil {
		t.Errorf("Enter after the paste: %v", err)
	}
	if err := keys(m.Keys, "enter"); err == nil {
		t.Error("Enter twice")
	}
	if err := w.Send(&control.Message{Header: control.Header{Op: control.OpInjected, Seq: m.Seq}}); err != nil {
		t.Fatal(err)
	}
	if err := <-pasted; err != nil {
		t.Fatalf("the paste: %v", err)
	}
	if err := keys(m.Keys, "paste"); err == nil {
		t.Error("keys after the session answered")
	}
}

// TestAloneQuickActions: the small device runs only the actions its own user
// turned on, for the signers they allow, and restarts at an admin's request by ending with an error, after which
// systemd starts it again. A reboot is not run here.
func TestAloneQuickActions(t *testing.T) {
	bin := os.Getenv("CBB_TEST_ALONE")
	if bin == "" {
		t.Skip("CBB_TEST_ALONE is not set")
	}
	var h hub
	pi := startService(t, &h, "pi")
	dir := joinAlone(t, bin, pi)
	pa := pi.addr()
	// The small device's clock, for its limit of one a second.
	clock := newTestClock(t, 0)
	small := startAloneEnv(t, bin, dir, []string{clock.env()}, "-no-mdns", "-no-listen", "-peer", pa)
	waitFor(t, "the small device connected", func() bool {
		m, err := small.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil && len(m.Status.Peers) == 1
	})
	// pi sends to the small device, so it must see the connection too: under
	// qemu it can come a moment after the small device's side.
	waitFor(t, "pi has the small device", func() bool { return len(pi.status(t).Peers) == 1 })
	run := func(name string) error {
		clock.nextSecond(t) // one action a second from one sender
		_, err := pi.do(t, control.Header{Op: control.OpActionOn, Device: "small", Name: name}, "")
		return err
	}
	set := func(a control.Action) {
		t.Helper()
		if _, err := small.do(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{a}}, ""); err != nil {
			t.Fatalf("setting %+v: %v", a, err)
		}
	}
	wantRefused := func(name, reason string) {
		t.Helper()
		if err := run(name); err == nil || !strings.Contains(err.Error(), reason) {
			t.Errorf("%s: %v, want %q", name, err, reason)
		}
	}

	// Every action is on from the join (D-152): its user turns them off.
	for _, name := range actions.Presets {
		set(control.Action{Name: name})
	}
	wantRefused(actions.Restart, "the action restart is off on this device")
	wantRefused(actions.Lock, "the action lock is off on this device")
	wantRefused("backup", "this device has no action")
	// pi's keys are in files: reboot takes it only with any key, which this
	// test leaves off.
	set(control.Action{Name: actions.Reboot, On: true})
	wantRefused(actions.Reboot, "keys are in hardware")
	set(control.Action{Name: actions.Restart, On: true, By: []string{actions.ByPhone}})
	wantRefused(actions.Restart, "only for phone")
	set(control.Action{Name: actions.Restart, On: true})
	st := small.status(t)
	if len(st.Actions) != len(actions.Presets) || st.Actions[2].Name != actions.Reboot || !st.Actions[2].On || st.Actions[4].On || !st.Actions[5].On {
		t.Errorf("the small device's actions: %+v", st.Actions)
	}
	out, err := exec.Command(bin, "-socket", small.socket, "action").Output()
	if err != nil || !strings.Contains(string(out), "reboot           on, for every admin, keys in hardware only\n") {
		t.Errorf("cbb action: %v; %s", err, out)
	}
	if err := run(actions.Restart); err != nil {
		t.Fatal(err)
	}
	select {
	case err := <-small.done:
		small.cancel = nil
		if err == nil {
			t.Error("the small device ended without an error, so systemd would not start it again")
		}
	case <-time.After(10 * time.Second):
		t.Fatal("the small device did not restart")
	}

	// The log keeps who asked and how it ended, in the full member's file.
	log, err := actions.ReadLog(dir)
	if err != nil || len(log) != 6 {
		t.Fatalf("the log: %+v, %v", log, err)
	}
	if e := log[5]; e.Action != actions.Restart || e.Result != "done" || e.Name != "pi" {
		t.Errorf("the restart's entry: %+v", e)
	}

	// Started again, it keeps them, and any admin turns them off.
	small = startAlone(t, bin, dir, "-no-mdns", "-no-listen", "-peer", pa)
	waitFor(t, "the small device connected again", func() bool {
		m, err := small.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil && len(m.Status.Peers) == 1
	})
	// pi may still hold the connection from before the restart a moment,
	// so the first try can find no small device to send to.
	waitFor(t, "pi turned the quick actions off", func() bool {
		_, err := pi.do(t, control.Header{Op: control.OpActionOff, Device: "small"}, "")
		if err != nil {
			t.Logf("actions-off: %v", err)
		}
		return err == nil
	})
	if set, err := actions.Load(dir); err != nil || len(set.On()) != 0 {
		t.Errorf("after actions-off: %+v, %v", set, err)
	}
}

// TestAloneMemberAwayXHTTP checks the small device's way over VLESS with
// XHTTP: the hub is reached only through a forwarder whose VLESS sits
// behind a TLS web server with an RSA certificate from a CA, which the small device
// member trusts through SSL_CERT_FILE. The offer's UDP address leads
// nowhere, so the small device tries it, then VLESS, and copies go both
// ways inside it. CBB_TEST_ALONE names the binary.
func TestAloneMemberAwayXHTTP(t *testing.T) {
	bin := os.Getenv("CBB_TEST_ALONE")
	if bin == "" {
		t.Skip("CBB_TEST_ALONE is not set")
	}
	path, err := tunnel.NewVLESSPath()
	if err != nil {
		t.Fatal(err)
	}
	// The web server reaches the forwarder's VLESS listener, on a port of
	// its own once the forwarder listens.
	var vlessBack vlessAddr
	web, ca := vlesstest.WebServerCA(t, path, vlessBack.get)
	roots := filepath.Join(t.TempDir(), "roots.pem")
	if err := os.WriteFile(roots, ca, 0o600); err != nil {
		t.Fatal(err)
	}
	cert, err := forward.NewCert()
	if err != nil {
		t.Fatal(err)
	}
	f, err := forward.Listen(forward.Config{Listen: "127.0.0.1:0", Cert: cert, Logf: t.Logf, StateFile: filepath.Join(t.TempDir(), "state.json"),
		VLESS: &forward.VLESSConfig{Listen: "127.0.0.1:0", XHTTP: &forward.XHTTPConfig{Host: vlesstest.WebName, Port: web.Port(), Path: path}}})
	if err != nil {
		t.Fatal(err)
	}
	vlessBack.set(f)
	ctx, cancel := context.WithCancel(context.Background())
	served := make(chan struct{})
	go func() {
		defer close(served)
		_ = f.Serve(ctx)
	}()
	defer func() {
		cancel()
		<-served
	}()

	var h hub
	pi := startService(t, &h, "pi")
	dir := joinAlone(t, bin, pi)
	// The root names itself the group's hub (cbb global hubs); its own forwarder
	// gets a face of its own, whose hubs' credential it registers with.
	if _, err := pi.do(t, control.Header{Op: control.OpHubs, Hubs: []string{"pi"}}, ""); err != nil {
		t.Fatal(err)
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
		t.Fatal(err)
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: freeUDP(t), Forwarder: f.Addr().String(),
		ForwarderKey: forward.Pin(cert.Leaf), VLESSOn: true}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the hub registers with the forwarder", func() bool {
		a := pi.status(t).Away
		return a != nil && a.Forwarder != nil && a.Forwarder.Registered
	})
	piID := pi.status(t).Device
	home := startAlone(t, bin, dir, "-no-mdns", "-no-listen", "-peer", pi.addr())
	waitFor(t, "the small device on the local network", func() bool {
		st, err := home.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil && len(st.Status.Peers) == 1
	})
	if _, err := home.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the small device keeps the hub's offer with VLESS", func() bool {
		a := home.status(t).Away
		return a != nil && a.HubDevice == piID
	})
	home.stop()

	// No UDP gets through: the offer's address becomes one that nobody
	// answers.
	dead, err := net.ListenUDP("udp", &net.UDPAddr{IP: net.IPv4(127, 0, 0, 1)})
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = dead.Close() }()
	file := filepath.Join(dir, "tunnel.json")
	raw, err := os.ReadFile(file)
	if err != nil {
		t.Fatal(err)
	}
	var st map[string]any
	if err := json.Unmarshal(raw, &st); err != nil {
		t.Fatal(err)
	}
	hubs, _ := st["hubs"].([]any)
	if len(hubs) != 1 {
		t.Fatalf("tunnel.json keeps %d hubs: %s", len(hubs), raw)
	}
	kept := hubs[0].(map[string]any)
	if kept["vless"] == nil || kept["obfuscation"] == nil {
		t.Fatalf("tunnel.json keeps no VLESS or AmneziaWG settings: %s", raw)
	}
	kept["endpoints"] = []string{dead.LocalAddr().String()}
	if raw, err = json.Marshal(st); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(file, raw, 0o600); err != nil {
		t.Fatal(err)
	}

	away := startAloneEnv(t, bin, dir, []string{"SSL_CERT_FILE=" + roots}, "-no-mdns", "-no-listen")
	waitUpTo(t, 60*time.Second, "the small device reaches the hub over VLESS", func() bool {
		m, err := away.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil && m.Status.Away != nil && m.Status.Away.Through && len(m.Status.Peers) == 1
	})
	if _, err := away.do(t, control.Header{Op: control.OpCopy}, "from the small device, over VLESS"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the hub has it", func() bool { return pi.paste(t) == "from the small device, over VLESS" })
	if _, err := pi.do(t, control.Header{Op: control.OpCopy}, "to the small device, over VLESS"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the small device has it", func() bool { return away.paste(t) == "to the small device, over VLESS" })
}

// TestAloneRootless runs the small device as a rootless install (D-79): its
// hello says so, the root records it as rootless, and it refuses the
// console and the reboot, which need root. CBB_TEST_ALONE names the binary.
func TestAloneRootless(t *testing.T) {
	bin := os.Getenv("CBB_TEST_ALONE")
	if bin == "" {
		t.Skip("CBB_TEST_ALONE is not set")
	}
	var h hub
	pi := startService(t, &h, "pi")
	if _, err := pi.do(t, control.Header{Op: control.OpNew}, ""); err != nil {
		t.Fatal(err)
	}
	dir := joinAlone(t, bin, pi)
	pa := pi.addr()
	free, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	port := free.Addr().(*net.TCPAddr).Port
	_ = free.Close()
	small := startAloneEnv(t, bin, dir, []string{"CBB_ROOTLESS=1"}, "-no-mdns", "-port", strconv.Itoa(port), "-peer", pa)
	waitFor(t, "small recorded as rootless", func() bool {
		for _, d := range pi.devices(t) {
			if d.Name == "small" {
				return d.Store == group.StoreRootless && d.Role == group.RoleMember
			}
		}
		return false
	})
	run := func(args ...string) (string, error) {
		cmd := exec.Command(bin, append([]string{"-socket", small.socket}, args...)...)
		cmd.Env = append(os.Environ(), "CBB_ROOTLESS=1")
		out, err := cmd.CombinedOutput()
		return string(out), err
	}
	if out, err := run("paste-receive", "on", "-console"); err == nil || !strings.Contains(out, "without root") {
		t.Fatalf("paste-receive -console, rootless: %v; %s", err, out)
	}
	if out, err := run("action", "enable", "reboot", "-yes"); err == nil || !strings.Contains(out, "without root") {
		t.Fatalf("action enable reboot, rootless: %v; %s", err, out)
	}
	if out, err := run("action", "enable", "restart", "-yes"); err != nil {
		t.Fatalf("action enable restart, rootless: %v; %s", err, out)
	}
}
