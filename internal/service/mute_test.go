// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestMute: a device of the group mutes another one, for a while or until
// it is unmuted. The muted one gives none of its copies and takes those of
// the others, also after a restart; every device shows it; and its own user
// ends the mute.
func TestMute(t *testing.T) {
	host, one := startTwo(t)
	name, id := host.nameOf(t, one), one.status(t).Device
	heard := host.watches(t, control.Header{Op: control.OpWatch})

	host.must(t, control.Header{Op: control.OpMute, Device: name, ForMS: time.Hour.Milliseconds()}, "")
	if st := one.status(t); !st.Muted || st.MutedUntilMS < time.Now().Add(59*time.Minute).UnixMilli() {
		t.Fatalf("after the mute: muted %v until %d", st.Muted, st.MutedUntilMS)
	}
	listed := func(muted bool) func() bool {
		return func() bool { d := host.device(t, id); return d != nil && d.Muted == muted }
	}
	waitFor(t, "the host lists the mute", listed(true))
	_, _ = one.do(t, control.Header{Op: control.OpCopy}, "noise")
	// Two copies made within some tens of milliseconds may stand in the other
	// order (docs/bus-exchange.md, "Which copy is current").
	time.Sleep(200 * time.Millisecond)
	host.must(t, control.Header{Op: control.OpCopy}, "from the host")
	waitFor(t, "the muted device has the host's copy", func() bool { return one.paste(t) == "from the host" })

	// It lasts over a restart.
	one = restartService(t, one)
	online(t, host, one)
	if !one.status(t).Muted {
		t.Fatal("the mute did not last over a restart")
	}
	waitFor(t, "the host still lists the mute", listed(true))

	// Its own user ends it, and what it copied meanwhile stayed there.
	one.must(t, control.Header{Op: control.OpUnmute, Device: one.nameOf(t, one)}, "")
	waitFor(t, "the host lists no mute", listed(false))
	one.must(t, control.Header{Op: control.OpCopy}, "from one")
	for _, want := range []string{"from the host", "from one"} {
		if m, err := heard.Receive(); err != nil || string(m.Payload) != want {
			t.Fatalf("the host's clipboard got %+v, %v, want %q", m, err, want)
		}
	}

	// Until it is unmuted, and by the device that did it.
	host.must(t, control.Header{Op: control.OpMute, Device: name}, "")
	if st := one.status(t); !st.Muted || st.MutedUntilMS != 0 {
		t.Errorf("after a mute with no end: muted %v until %d", st.Muted, st.MutedUntilMS)
	}
	host.must(t, control.Header{Op: control.OpUnmute, Device: name}, "")
	if one.status(t).Muted {
		t.Error("still muted after the unmute")
	}

	host.refused(t, control.Header{Op: control.OpMute}, "", "-on")
	host.refused(t, control.Header{Op: control.OpMute, Device: name, ForMS: 31 * 24 * time.Hour.Milliseconds()}, "", "30")
	one.stop()
	waitFor(t, "the host sees it go", func() bool { return len(host.status(t).Peers) == 0 })
	host.refused(t, control.Header{Op: control.OpMute, Device: name}, "", name)
}
