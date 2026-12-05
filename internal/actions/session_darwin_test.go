// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package actions

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"
)

// tools records the system tools a runner would run.
type tools chan string

func (c tools) run(_ context.Context, name string, args ...string) error {
	c <- name + " " + strings.Join(args, " ")
	return nil
}

func refused(t *testing.T, err error, want string) {
	t.Helper()
	var r *Refusal
	if !errors.As(err, &r) || !strings.Contains(r.Reason, want) {
		t.Fatalf("got %v, want a refusal saying %q", err, want)
	}
}

// TestMacPresets: lock puts the display to sleep and sleep the Mac, with
// pmset; reboot and shutdown send loginwindow Apple's restart and shut
// down events (Technical Q&A QA1134: kAERestart 'rrst', kAEShutDown
// 'rsdn') after the delay; an action it has not is refused.
func TestMacPresets(t *testing.T) {
	c := make(tools, 4)
	m := &mac{tool: c.run}
	for name, want := range map[string]string{Lock: "pmset displaysleepnow", Sleep: "pmset sleepnow"} {
		if err := m.Run(t.Context(), name); err != nil {
			t.Fatal(err)
		}
		if got := <-c; got != want {
			t.Errorf("%s ran %q, want %q", name, got, want)
		}
	}
	for name, event := range map[string]string{Reboot: "aevtrrst", Shutdown: "aevtrsdn"} {
		if err := m.Run(t.Context(), name); err != nil {
			t.Fatal(err)
		}
		want := `osascript -e tell application "loginwindow" to «event ` + event + `»`
		if got := <-c; got != want {
			t.Errorf("%s ran %q, want %q", name, got, want)
		}
		// The timer gave up its place before it ran the tool.
		m.mu.Lock()
		p := m.pending
		m.mu.Unlock()
		if p != nil {
			t.Errorf("%s is still pending after it ran", name)
		}
	}
	refused(t, m.Run(t.Context(), "dance"), `no action "dance"`)
}

// TestMacPending: a second reboot or shutdown while one waits is refused;
// cancel-shutdown stops the waiting one, and with none waiting is refused.
func TestMacPending(t *testing.T) {
	c := make(tools, 1)
	m := &mac{delay: time.Hour, tool: c.run}
	refused(t, m.Run(t.Context(), Cancel), "no reboot or shutdown is pending")
	if err := m.Run(t.Context(), Reboot); err != nil {
		t.Fatal(err)
	}
	refused(t, m.Run(t.Context(), Shutdown), "pending here already")
	if err := m.Run(t.Context(), Cancel); err != nil {
		t.Fatal(err)
	}
	refused(t, m.Run(t.Context(), Cancel), "no reboot or shutdown is pending")
	if len(c) != 0 {
		t.Errorf("a cancelled reboot ran %q", <-c)
	}
	if s, ok := Session().(*mac); !ok || s.delay != ScheduleDelay {
		t.Errorf("the session's runner is %#v", Session())
	}
}

// TestMacTool: a tool that fails says how; macOS's refusal of Apple events
// (errAEEventNotPermitted, -1743) is the user's to lift in System Settings.
func TestMacTool(t *testing.T) {
	if err := run(t.Context(), "true"); err != nil {
		t.Fatal(err)
	}
	err := run(t.Context(), "env", "sh", "-c", "echo broken; exit 3")
	if err == nil || !strings.Contains(err.Error(), "env:") || !strings.Contains(err.Error(), "broken") {
		t.Errorf("a failing tool gave %v", err)
	}
	refused(t, run(t.Context(), "env", "sh", "-c", "echo 'Not authorized to send Apple events to loginwindow. (-1743)' >&2; exit 1"), "Automation")
}
