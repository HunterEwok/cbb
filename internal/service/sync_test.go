// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestSyncOnOff: with sync off a computer stays connected, takes no copies
// and gives none, and the others show it; it lasts over a restart, and with
// sync on again the next copy comes, and none that was made meanwhile.
func TestSyncOnOff(t *testing.T) {
	host, one := startTwo(t)
	id := one.status(t).Device
	heard := host.watches(t, control.Header{Op: control.OpWatch})
	mode := func(want string) func() bool {
		return func() bool { d := host.device(t, id); return d != nil && d.Mode == want }
	}
	waitFor(t, "the host lists sync as on", mode("shared"))

	one.refused(t, control.Header{Op: control.OpSync}, "", "on, true or false")
	one.must(t, control.Header{Op: control.OpSync, On: new(false)}, "")
	if st := one.status(t); st.Mode != "own" || st.SyncUntilMS != 0 {
		t.Fatalf("sync off: mode %q until %d", st.Mode, st.SyncUntilMS)
	}
	waitFor(t, "the host lists sync as off", mode("own"))
	_, _ = one.do(t, control.Header{Op: control.OpCopy}, "stays home")
	host.must(t, control.Header{Op: control.OpCopy}, "from the host")
	if m, err := heard.Receive(); err != nil || string(m.Payload) != "from the host" {
		t.Errorf("the host's clipboard got %+v, %v", m, err)
	}

	one = restartService(t, one)
	online(t, host, one)
	if m := one.status(t).Mode; m != "own" {
		t.Fatalf("after a restart the mode is %q", m)
	}
	if p := one.paste(t); p == "from the host" {
		t.Error("a copy came with sync off")
	}
	hears := one.watches(t, control.Header{Op: control.OpWatch})
	one.must(t, control.Header{Op: control.OpSync, On: new(true)}, "")
	waitFor(t, "the host lists sync as on again", mode("shared"))
	exchange(t, host, one)
	// A copy goes once: what the host copied meanwhile does not come later.
	if m, err := hears.Receive(); err != nil || !strings.HasPrefix(string(m.Payload), "from "+host.name+" at ") {
		t.Errorf("the first copy with sync on is %+v, %v", m, err)
	}
}

// TestSyncOffForAWhileTurnsOn: sync off for a while ends by itself, also
// when the service was stopped at that moment.
func TestSyncOffForAWhileTurnsOn(t *testing.T) {
	s := startInGroup(t, "pi")
	s.must(t, control.Header{Op: control.OpSync, On: new(false), ForMS: time.Hour.Milliseconds()}, "")
	if st, now := s.status(t), time.Now(); st.Mode != "own" || st.SyncUntilMS < now.UnixMilli() || st.SyncUntilMS > now.Add(time.Hour).UnixMilli() {
		t.Fatalf("sync off for an hour: mode %q until %d", st.Mode, st.SyncUntilMS)
	}
	s.refused(t, control.Header{Op: control.OpSync, On: new(false), ForMS: 31 * 24 * time.Hour.Milliseconds()}, "", "30")
	s.must(t, control.Header{Op: control.OpSync, On: new(false), ForMS: 500}, "")
	s = restartService(t, s)
	waitFor(t, "sync is on again", func() bool { return s.status(t).Mode == "shared" })
}

// TestSyncOfAnotherDevice: a device turns the sync of another one off and
// on, and its own user may turn it on again.
func TestSyncOfAnotherDevice(t *testing.T) {
	host, one := startTwo(t)
	sync := func(on bool) control.Header {
		return control.Header{Op: control.OpSync, Device: host.nameOf(t, one), On: new(on)}
	}
	host.must(t, sync(false), "")
	if m := one.status(t).Mode; m != "own" {
		t.Fatalf("the mode after the host turned sync off: %q", m)
	}
	host.must(t, sync(true), "")
	if m := one.status(t).Mode; m != "shared" {
		t.Fatalf("the mode after the host turned sync on: %q", m)
	}
	host.must(t, sync(false), "")
	one.must(t, control.Header{Op: control.OpSync, On: new(true)}, "")
	waitFor(t, "the host lists sync as on", func() bool {
		d := host.device(t, one.status(t).Device)
		return d != nil && d.Mode == "shared"
	})
	for_ := sync(false)
	for_.ForMS = 1000
	host.refused(t, for_, "", "with no time")
	host.refused(t, control.Header{Op: control.OpSync, Device: host.nameOf(t, host), On: new(false)}, "", "names this device")
}

// TestCopyLifetimes: the host sets how long a copy and a secret live, and
// every device takes them; another device may not set them.
func TestCopyLifetimes(t *testing.T) {
	host, one := startTwo(t)
	lives := func(s *testService, copyMS, secretMS int64) bool {
		st := s.status(t)
		return st.TTLMS == copyMS && st.SecretTTLMS == secretMS
	}
	if !lives(one, 300_000, 60_000) {
		t.Fatalf("the lifetimes before any setting: %+v", one.status(t))
	}
	host.refused(t, control.Header{Op: control.OpTTL, Value: "30s"}, "", "from 1m to 1h")
	host.refused(t, control.Header{Op: control.OpTTL, Value: "- 3m"}, "", "from 5s to 2m")
	one.refused(t, control.Header{Op: control.OpTTL, Value: "2m"}, "", "")
	host.must(t, control.Header{Op: control.OpTTL, Value: "2m 20s"}, "")
	waitFor(t, "the other device takes the lifetimes", func() bool { return lives(one, 120_000, 20_000) })

	// One that was away takes them when it is back.
	one.stop()
	host.must(t, control.Header{Op: control.OpTTL, Value: "3m"}, "")
	one = restartService(t, one)
	waitFor(t, "it takes the newer ones after a restart", func() bool { return lives(one, 180_000, 20_000) })
}
