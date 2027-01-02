// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"encoding/json"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// What a watcher offers to paste into (member/src/service.rs).
const (
	targetDesktop = "desktop"
	targetTmux    = "tmux"
)

// pasteTarget is a watcher of s that offers to paste into target. It answers
// each paste with answer's error, empty for one that is in, and hands it on.
func (s *testService) pasteTarget(t *testing.T, h control.Header, answer func(*control.Message) string) <-chan *control.Message {
	t.Helper()
	h.Op = control.OpWatch
	w := s.watches(t, h)
	_ = w.SetDeadline(time.Time{})
	got := make(chan *control.Message, 4)
	go func() {
		for {
			m, err := w.Receive()
			if err != nil {
				return
			}
			if m.Op != control.OpInject {
				continue
			}
			reason, why := answer(m), ""
			if reason == sessionLocked {
				why = "locked"
			}
			got <- m
			_ = w.Send(&control.Message{Header: control.Header{Op: control.OpInjected, Seq: m.Seq, Error: reason, Refused: reason != "", Why: why}})
		}
	}()
	waitFor(t, s.name+" offers "+h.Inject, func() bool {
		p := s.status(t).Paste
		if p == nil {
			return false
		}
		for _, have := range p.Targets {
			if have == h.Inject {
				return true
			}
		}
		return false
	})
	return got
}

func taken(*control.Message) string { return "" }

// sessionLocked is what a paste target answers while its session is locked; it
// sends the word for it too, which the device that pastes shows.
const sessionLocked = "the session is locked"

// logEntry is an entry of the log of pastes or of actions.
type logEntry struct {
	Name, Method, Action, Result, Reason string
	Len                                  int
}

func readLog(t *testing.T, s *testService, name string) (log []logEntry) {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(s.dir, name))
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(data, &log); err != nil {
		t.Fatal(err)
	}
	return log
}

// TestRemotePaste: a device pastes on a computer whose user turned remote
// paste on, once a second, and the computer refuses what its user did not
// allow. The others turn it off and never on.
func TestRemotePaste(t *testing.T) {
	clock := newTestClock(t)
	host, deck := startTwo(t, clock.env())
	name := host.nameOf(t, deck)
	paste := func(h control.Header, text string) error {
		clock.nextSecond(t)
		h.Op, h.Device = control.OpPasteOn, name
		_, err := host.do(t, h, text)
		return err
	}
	wantRefused := func(what string, err error, reason string) {
		t.Helper()
		if err == nil || !strings.Contains(err.Error(), reason) {
			t.Errorf("%s: %v, want %q", what, err, reason)
		}
	}
	wantRefused("off", paste(control.Header{}, "ls"), "Remote paste is off")
	if n := deck.status(t).Notices; len(n) != 1 || n[0].Kind != "refused" {
		t.Errorf("the notices after a refused paste: %+v", n)
	}
	host.refused(t, control.Header{Op: control.OpReceive, Name: "on", Device: name}, "", "")
	m := deck.must(t, control.Header{Op: control.OpReceive, Name: "on"}, "")
	if m.Status.Paste == nil || !m.Status.Paste.On {
		t.Fatalf("paste-receive on: %+v", m.Status)
	}
	wantRefused("no target", paste(control.Header{}, "ls"), "Nothing on that device can paste")

	got := deck.pasteTarget(t, control.Header{Inject: targetDesktop}, func(m *control.Message) string {
		if string(m.Payload) == "locked" {
			return sessionLocked
		}
		return ""
	})
	if err := paste(control.Header{Method: "type"}, "echo \x1b[31mhi\x1b[0m"); err != nil {
		t.Fatal(err)
	}
	if m := <-got; string(m.Payload) != "echo hi" || m.Method != "type" || m.Enter || m.NoLockCheck || m.Name != deck.nameOf(t, host) {
		t.Errorf("the desktop got %q %+v", m.Payload, m.Header)
	}
	// The clock did not move: one paste a second from one device.
	_, err := host.do(t, control.Header{Op: control.OpPasteOn, Device: name}, "ls")
	wantRefused("too fast", err, "Too many")
	wantRefused("Enter", paste(control.Header{Enter: true}, "ls"), "Enter")
	wantRefused("locked", paste(control.Header{}, "locked"), "That device is locked")
	<-got
	if err := paste(control.Header{Kind: control.KindSecret}, "hunter2"); err != nil {
		t.Fatal(err)
	}
	if m := <-got; m.Kind != control.KindSecret {
		t.Errorf("a secret came as %q", m.Kind)
	}
	if len(got) != 0 {
		t.Errorf("a refused paste reached the desktop: %q", (<-got).Payload)
	}

	// The log keeps who and how, never the text, and no secret.
	log := readLog(t, deck, "pastes.json")
	if len(log) != 6 {
		t.Fatalf("the log: %+v", log)
	}
	if e := log[2]; e.Result != "done" || e.Len == 0 || e.Method != "type" || e.Name != deck.nameOf(t, host) {
		t.Errorf("the paste's entry: %+v", e)
	}
	if e := log[5]; e.Result != "refused" || !strings.Contains(e.Reason, "the session is locked") {
		t.Errorf("the entry of the paste onto a locked session: %+v", e)
	}
	if data, _ := os.ReadFile(filepath.Join(deck.dir, "pastes.json")); bytes.Contains(data, []byte("echo")) {
		t.Errorf("the log has the text: %s", data)
	}

	// Another device turns it off.
	host.must(t, control.Header{Op: control.OpReceive, Name: "off", Device: name}, "")
	if p := deck.status(t).Paste; p == nil || p.On {
		t.Errorf("after paste-receive off from the host: %+v", p)
	}
	wantRefused("off again", paste(control.Header{}, "ls"), "Remote paste is off")
}

// TestPasteTargetHasNoClipboard: a tmux helper and the Mac app, which only
// paste, get no writes, and the next desktop connector still gets the text
// that came while none was there.
func TestPasteTargetHasNoClipboard(t *testing.T) {
	host, deck := startTwo(t)
	writes := make(chan *control.Message, 4)
	for _, h := range []control.Header{{Inject: targetTmux}, {Inject: targetDesktop, PasteOnly: true}} {
		h.Op = control.OpWatch
		c := deck.dial(t)
		defer func() { _ = c.Close() }()
		if _, err := c.Do(&control.Message{Header: h, Payload: []byte("not a clipboard")}); err != nil {
			t.Fatal(err)
		}
		go func() {
			for {
				m, err := c.Receive()
				if err != nil {
					return
				}
				writes <- m
			}
		}()
	}
	host.must(t, control.Header{Op: control.OpCopy}, "from the host")
	waitFor(t, "the text is here", func() bool { return deck.paste(t) == "from the host" })
	w := deck.watches(t, control.Header{Op: control.OpWatch, Inject: targetDesktop})
	if m, err := w.Receive(); err != nil || m.Op != control.OpWrite || string(m.Payload) != "from the host" {
		t.Errorf("the desktop connector got %+v, %v", m, err)
	}
	if len(writes) != 0 {
		m := <-writes
		t.Errorf("a paste target got %q %q", m.Op, m.Payload)
	}
}

// TestPasteLineBreaks: a line break may run the text on any target, so
// everywhere it needs the user's leave for Enter.
func TestPasteLineBreaks(t *testing.T) {
	clock := newTestClock(t)
	host, deck := startTwo(t, clock.env())
	name := host.nameOf(t, deck)
	deck.must(t, control.Header{Op: control.OpReceive, Name: "on"}, "")
	paste := func(text, method string) error {
		clock.nextSecond(t)
		_, err := host.do(t, control.Header{Op: control.OpPasteOn, Device: name, Method: method}, text)
		return err
	}
	for _, target := range []string{targetTmux, targetDesktop} {
		got := deck.pasteTarget(t, control.Header{Inject: target}, taken)
		for _, method := range []string{"paste", "type"} {
			if err := paste("rm -rf x\nls", method); err == nil || !strings.Contains(err.Error(), "line break") {
				t.Errorf("two lines into %s, %s: %v", target, method, err)
			}
		}
		if err := paste("one line", "paste"); err != nil {
			t.Fatal(err)
		}
		if m := <-got; string(m.Payload) != "one line" {
			t.Errorf("%s got %q", target, m.Payload)
		}
		if target == targetDesktop {
			deck.must(t, control.Header{Op: control.OpReceive, Name: "on", Enter: true}, "")
			if err := paste("a\nb", "paste"); err != nil {
				t.Fatal(err)
			}
			if m := <-got; string(m.Payload) != "a\nb" {
				t.Errorf("with Enter allowed the desktop got %q", m.Payload)
			}
		}
	}
}

// TestRemotePasteMedia: a device pastes the group's copy of files. The
// computer hands it to a desktop connector whose clipboard takes files, which
// fetches that copy by its ID; tmux takes none.
func TestRemotePasteMedia(t *testing.T) {
	clock := newTestClock(t)
	host, deck := startTwo(t, clock.env())
	name := host.nameOf(t, deck)
	deck.must(t, control.Header{Op: control.OpReceive, Name: "on"}, "")
	paste := func() error {
		clock.nextSecond(t)
		_, err := host.do(t, control.Header{Op: control.OpPasteOn, Device: name, Kind: control.KindMedia}, "")
		return err
	}
	host.must(t, control.Header{Op: control.OpCopy}, "a text")
	if err := paste(); err == nil || !strings.Contains(err.Error(), "no images or files") {
		t.Errorf("a paste of a text copy as images or files: %v", err)
	}
	sent := file("report.pdf", randomBytes(70_000))
	if err := host.copyMedia(t, "", sent); err != nil {
		t.Fatal(err)
	}
	deck.pasteTarget(t, control.Header{Inject: targetTmux}, taken)
	if err := paste(); err == nil || !strings.Contains(err.Error(), "Nothing on that device can paste") {
		t.Errorf("a paste of files with only tmux: %v", err)
	}
	got := deck.pasteTarget(t, control.Header{Inject: targetDesktop, Files: true}, func(m *control.Message) string {
		if m.Kind != control.KindMedia || m.Method != "paste" {
			return "not a paste of images or files"
		}
		return ""
	})
	if err := paste(); err != nil {
		t.Fatal(err)
	}
	_, parts, err := deck.pasteMediaOf(t, string((<-got).Payload))
	if err != nil || len(parts) != 1 || parts[0].Part != sent.Part || !bytes.Equal(parts[0].data, sent.data) {
		t.Errorf("the desktop fetched %d parts, %v", len(parts), err)
	}
	if _, _, err := deck.pasteMediaOf(t, strings.Repeat("0", 32)); err == nil {
		t.Error("the service gave a copy that is not the current one")
	}
}

// TestActionOnAnotherDevice: a device runs a quick action of another one
// whose user turned it on, a reboot and a shutdown like the rest, though its
// keys are in a file.
func TestActionOnAnotherDevice(t *testing.T) {
	clock := newTestClock(t)
	ran := t.TempDir()
	host, deck := startTwo(t, clock.env(), "CBB_TEST_ACTIONS="+ran)
	name, hostName := host.nameOf(t, deck), deck.nameOf(t, host)
	run := func(action, reason string) {
		t.Helper()
		clock.nextSecond(t)
		host.refused(t, control.Header{Op: control.OpActionOn, Device: name, Name: action}, "", reason)
	}
	set := func(a control.Action) {
		t.Helper()
		deck.must(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{a}}, "")
	}
	run("restart", "is off on that device")
	run("backup", "no such quick action")
	for _, a := range []string{"reboot", "shutdown"} {
		run(a, "is off on that device")
		set(control.Action{Name: a, On: true})
		if runtime.GOOS != "linux" {
			// The user's session runs it there, and none is open here.
			run(a, "Nobody is signed in")
			continue
		}
		clock.nextSecond(t)
		host.must(t, control.Header{Op: control.OpActionOn, Device: name, Name: a}, "")
	}
	if runtime.GOOS == "linux" {
		if got, err := os.ReadFile(filepath.Join(ran, "ran")); err != nil || string(got) != "reboot\nshutdown\n" {
			t.Errorf("the system was asked for %q, %v", got, err)
		}
	}
	host.refused(t, control.Header{Op: control.OpActionOn, Device: host.nameOf(t, host), Name: "restart"}, "", "here")

	set(control.Action{Name: "restart", On: true})
	clock.nextSecond(t)
	host.must(t, control.Header{Op: control.OpActionOn, Device: name, Name: "restart"}, "")
	select {
	case err := <-deck.done:
		deck.cmd = nil
		if err == nil {
			t.Error("the service ended without an error, so systemd would not start it again")
		}
	case <-time.After(10 * time.Second):
		t.Fatal("the device did not restart")
	}
	log := readLog(t, deck, "actions-log.json")
	if n := len(log); n != 7 || log[n-1].Action != "restart" || log[n-1].Result != "done" || log[n-1].Name != hostName {
		t.Errorf("the log: %+v", log)
	}
}
