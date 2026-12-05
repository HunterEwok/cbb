// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package winpaste

import (
	"context"
	"errors"
	"slices"
	"strings"
	"testing"
	"unsafe"

	"golang.org/x/sys/windows"

	"github.com/HunterEwok/cbb/internal/connector"
)

// TestInputSize checks INPUT's layout: SendInput refuses any other size.
func TestInputSize(t *testing.T) {
	want := uintptr(40)
	if unsafe.Sizeof(uintptr(0)) == 4 {
		want = 28
	}
	if got := unsafe.Sizeof(input{}); got != want {
		t.Errorf("INPUT is %d bytes, want %d", got, want)
	}
}

// TestIntegrity checks reading a process's integrity level: the test runs
// at medium or above.
func TestIntegrity(t *testing.T) {
	got, err := integrity(windows.CurrentProcess())
	if err != nil {
		t.Fatal(err)
	}
	if got < 0x2000 || got > 0x4000 {
		t.Errorf("the integrity level is %#x", got)
	}
	again, err := processIntegrity(windows.GetCurrentProcessId())
	if err != nil || again != got {
		t.Errorf("by its ID: %#x, %v", again, err)
	}
}

// TestLastSubAuthority reads Mandatory Label\High (S-1-16-12288) and
// rejects a SID that would run past the buffer.
func TestLastSubAuthority(t *testing.T) {
	buf := []byte{0xff, 0xff, 1, 1, 0, 0, 0, 0, 0, 16, 0x00, 0x30, 0, 0}
	if got, err := lastSubAuthority(buf, 2); err != nil || got != 0x3000 {
		t.Errorf("got %#x, %v", got, err)
	}
	if _, err := lastSubAuthority(buf[:13], 2); err == nil {
		t.Error("a cut SID was read")
	}
	if _, err := lastSubAuthority(buf, -1); err == nil {
		t.Error("an offset before the buffer was read")
	}
}

// TestInjectWithoutKeys: a method the desktop has not is refused; typing
// after the paste was given up, or media whose writing failed, sends no
// keys, and when keys cannot go to the window with the focus it says why.
func TestInjectWithoutKeys(t *testing.T) {
	tg := New(nil)
	if tg.Target() != "desktop" {
		t.Errorf("the target is %q", tg.Target())
	}
	var ref *connector.Refusal
	if err := tg.Inject(t.Context(), "x", "speak", false, false); !errors.As(err, &ref) || !strings.Contains(ref.Reason, `not "speak"`) {
		t.Errorf("an unknown method: %v", err)
	}
	why := ""
	if r := blocked(); r != nil {
		why = r.Reason
	}
	known := []string{"", "the secure desktop shows (the lock screen or an administrator prompt)", "no window has the focus",
		"the window with the focus runs as administrator, and Windows drops keys sent to it"}
	if !slices.Contains(known, why) {
		t.Errorf("blocked: %q", why)
	}
	ctx, cancel := context.WithCancel(t.Context())
	cancel()
	err := tg.Inject(ctx, "x", "type", true, false)
	if why == "" && !errors.Is(err, context.Canceled) || why != "" && (!errors.As(err, &ref) || ref.Reason != why) {
		t.Errorf("typing after the paste was given up: %v", err)
	}
	failed := errors.New("the clipboard is busy")
	err = tg.InjectMedia(t.Context(), func() error { return failed }, false)
	if why == "" && !errors.Is(err, failed) || why != "" && (!errors.As(err, &ref) || ref.Reason != why) {
		t.Errorf("media whose writing failed: %v", err)
	}
	if err := send(ctx, typeKeys("x")); !errors.Is(err, context.Canceled) {
		t.Errorf("keys after the paste was given up: %v", err)
	}
	if _, err := lastSubAuthority([]byte{1, 0, 0, 0, 0, 0, 0, 16}, 0); err == nil {
		t.Error("a label without a level was read")
	}
}
