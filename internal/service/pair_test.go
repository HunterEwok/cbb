// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"encoding/json"
	"os"
	"slices"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// joining is where the joining of a device stands (control::Process,
// member/src/control.rs).
type joining struct {
	Version uint64 `json:"version"`
	State   string `json:"state"`
	Digits  string `json:"digits"`
	Name    string `json:"name"`
	Error   string `json:"error"`
}

// begin begins a joining and returns its code and where it stands.
func begin(t *testing.T, s *testService, op, typed string) (string, joining) {
	t.Helper()
	return stands(t, s.must(t, control.Header{Op: op}, typed))
}

func stands(t *testing.T, m *control.Message) (string, joining) {
	t.Helper()
	var j joining
	if err := json.Unmarshal(m.Payload, &j); err != nil {
		t.Fatalf("%q: %v", m.Payload, err)
	}
	return m.Code, j
}

// until follows the joining code of s until it is in state.
func until(t *testing.T, s *testService, code, state string) joining {
	t.Helper()
	var j joining
	waitUpTo(t, 30*time.Second, s.name+" is at "+state, func() bool {
		_, j = stands(t, s.must(t, control.Header{Op: control.OpProcess, Code: code, Name: "next", Seq: j.Version}, ""))
		return j.State == state
	})
	return j
}

// TestPair: a new computer joins the group of another one by the digits it
// shows, and by nothing else than the yes of the person there; then the two
// exchange copies.
func TestPair(t *testing.T) {
	host := startAlone(t, "desk")
	if out, code := host.run(t, "", "new", "-yes", "-keys-in-file"); code != 0 {
		t.Fatalf("cbb new exited with %d: %s", code, out)
	}
	laptop := startAlone(t, "laptop")

	code, shown := begin(t, laptop, control.OpJoin, "")
	if shown.State != "show" || len(shown.Digits) != 8 {
		t.Fatalf("the new device is at %q with %d digits", shown.State, len(shown.Digits))
	}
	// The main device shows a code of its own; what is typed there and is no
	// code is said, and the digits take the place of both.
	own, first := begin(t, host, control.OpPair, "")
	if first.State != "show" {
		t.Fatalf("the main device is at %q", first.State)
	}
	typed := control.Header{Op: control.OpProcess, Code: own, Name: "typed"}
	typed.Code, first = stands(t, host.must(t, typed, "1234"))
	if first.State != "failed" || first.Error == "" || typed.Code == own {
		t.Fatalf("after 1234 the main device is at %q, %q", first.State, first.Error)
	}
	adds, _ := stands(t, host.must(t, typed, shown.Digits))
	asks := until(t, host, adds, "confirm")
	if asks.Name != "laptop" {
		t.Errorf("the person is asked about %q", asks.Name)
	}
	until(t, laptop, code, "asked")
	if n := len(host.must(t, control.Header{Op: control.OpDevices}, "").Devices); n != 1 {
		t.Errorf("%d devices are listed before the yes", n)
	}
	host.must(t, control.Header{Op: control.OpProcess, Code: adds, Name: "yes", Seq: asks.Version}, "")
	until(t, laptop, code, "done")
	until(t, host, adds, "done")
	online(t, host, laptop)
	exchange(t, host, laptop)
	// The one that joined allows everything, and keeps what its user turns off.
	allows(t, host, nil, control.Paste{}, false)
	all := control.Paste{On: true, Enter: true, Console: true}
	every := []string{"lock", "sleep", "reboot", "shutdown", "cancel-shutdown", "restart", "keyboard-layout"}
	allows(t, laptop, every, all, true)
	laptop.must(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{{Name: "lock"}}}, "")
	allows(t, laptop, every[1:], all, true)

	laptop = restartService(t, laptop)
	allows(t, laptop, every[1:], all, true)
	online(t, host, laptop)
	exchange(t, host, laptop)
}

// TestPairRootless: a computer on which cbb is installed without root has no
// consoles and no action that needs a polkit rule, which only root writes; all
// the rest is on once it joins.
func TestPairRootless(t *testing.T) {
	host := startAlone(t, "desk")
	if out, code := host.run(t, "", "new", "-yes", "-keys-in-file"); code != 0 {
		t.Fatalf("cbb new exited with %d: %s", code, out)
	}
	laptop := startAlone(t, "laptop", "CBB_ROOTLESS=1")
	code, shown := begin(t, laptop, control.OpJoin, "")
	adds, _ := begin(t, host, control.OpPair, shown.Digits)
	asks := until(t, host, adds, "confirm")
	host.must(t, control.Header{Op: control.OpProcess, Code: adds, Name: "yes", Seq: asks.Version}, "")
	until(t, laptop, code, "done")
	allows(t, laptop, []string{"cancel-shutdown", "restart", "keyboard-layout"}, control.Paste{On: true, Enter: true}, true)
}

// allows checks what the group may do on s: the quick actions that are on,
// remote paste, and whether the internet is on.
func allows(t *testing.T, s *testService, actions []string, paste control.Paste, internet bool) {
	t.Helper()
	st := s.status(t)
	var on []string
	for _, a := range st.Actions {
		if a.On {
			on = append(on, a.Name)
		}
	}
	if !slices.Equal(on, actions) {
		t.Errorf("the actions that are on at %s: %q, want %q", s.name, on, actions)
	}
	p := st.Paste
	if p == nil || p.On != paste.On || p.Enter != paste.Enter || p.Console != paste.Console || p.NoLockCheck {
		t.Errorf("remote paste on %s: %+v, want %+v", s.name, p, paste)
	}
	if away := st.Away != nil && st.Away.On; away != internet {
		t.Errorf("the internet on %s: %+v", s.name, st.Away)
	}
}

// startAlone starts a service in no group that finds others by mDNS.
func startAlone(t *testing.T, name string, env ...string) *testService {
	t.Helper()
	bin := rustService(t)
	dir, err := os.MkdirTemp("", "cb")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	return start(t, bin, name, dir, append(env, "CBB_TPM=off"), "-port", "0")
}
