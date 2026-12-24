// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"encoding/json"
	"os"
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
		_, j = stands(t, s.must(t, control.Header{Op: "process", Code: code, Name: "next", Seq: j.Version}, ""))
		return j.State == state
	})
	return j
}

// TestPair: a new computer joins the group of another one by the digits it
// shows, and by nothing else than the yes of the person there; then the two
// exchange copies.
func TestPair(t *testing.T) {
	host := startAlone(t, "desk")
	if out, code := host.run(t, "", "new", "-yes"); code != 0 {
		t.Fatalf("cbb new exited with %d: %s", code, out)
	}
	laptop := startAlone(t, "laptop")

	code, shown := begin(t, laptop, control.OpJoin, "")
	if shown.State != "show" || len(shown.Digits) != 8 {
		t.Fatalf("the new device is at %q with %d digits", shown.State, len(shown.Digits))
	}
	adds, _ := begin(t, host, control.OpPair, shown.Digits)
	asks := until(t, host, adds, "confirm")
	if asks.Name != "laptop" {
		t.Errorf("the person is asked about %q", asks.Name)
	}
	until(t, laptop, code, "asked")
	if n := len(host.must(t, control.Header{Op: control.OpDevices}, "").Devices); n != 1 {
		t.Errorf("%d devices are listed before the yes", n)
	}
	host.must(t, control.Header{Op: "process", Code: adds, Name: "yes", Seq: asks.Version}, "")
	until(t, laptop, code, "done")
	until(t, host, adds, "done")
	online(t, host, laptop)
	exchange(t, host, laptop)

	laptop = restartService(t, laptop)
	online(t, host, laptop)
	exchange(t, host, laptop)
}

// startAlone starts a service in no group that finds others by mDNS.
func startAlone(t *testing.T, name string) *testService {
	t.Helper()
	bin := rustService(t)
	dir, err := os.MkdirTemp("", "cb")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	return start(t, bin, name, dir, []string{"CBB_TPM=off"}, "-port", "0")
}
