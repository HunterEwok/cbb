// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

const ms = int64(time.Millisecond)

// beatsAt is what a beat writes at these milliseconds.
func beatsAt(at ...int64) string {
	var b strings.Builder
	for _, t := range at {
		fmt.Fprintln(&b, t*ms)
	}
	return b.String()
}

func TestHeldUp(t *testing.T) {
	got := heldUp(beatsAt(1000, 1110, 1230, 3230, 3340) + "broken\n")
	if len(got) != 1 || got[0] != (span{1330 * ms, 3230 * ms}) {
		t.Fatalf("held up: %v", got)
	}
	// Two devices held up at once count once, and only within the trip.
	two := []span{{2000 * ms, 4000 * ms}, {1000 * ms, 3000 * ms}, {9000 * ms, 9500 * ms}}
	if h := heldIn(two, span{1500 * ms, 9100 * ms}); h != 2600*time.Millisecond {
		t.Errorf("held up within: %v", h)
	}
	if h := heldIn(nil, span{0, 9000 * ms}); h != 0 {
		t.Errorf("held up by nothing: %v", h)
	}
}

// tripsOf are 20 copies a second apart, each seen 150 ms later, and then
// changed.
func tripsOf(change func([]trip)) []trip {
	ts := make([]trip, 20)
	for i := range ts {
		at := int64(i+1) * 1000 * ms
		ts[i] = trip{at, at + 150*ms}
	}
	change(ts)
	return ts
}

func TestTripTimes(t *testing.T) {
	const limit = time.Second
	slow := func(took int64) func([]trip) {
		return func(ts []trip) { ts[4].seen = ts[4].made + took*ms }
	}
	lost := func(ts []trip) { ts[4].seen = 0 }
	frozen := []span{{5050 * ms, 6950 * ms}} // the fifth copy is made at 5000
	for name, c := range map[string]struct {
		change func([]trip)
		held   []span
		p95    time.Duration
		busy   bool
		fails  bool
	}{
		"quick":                             {slow(150), nil, 150 * time.Millisecond, false, false},
		"quick on a busy computer":          {slow(900), frozen, 900 * time.Millisecond, false, false},
		"held up":                           {slow(2000), frozen, 2 * time.Second, true, false},
		"slow by itself":                    {slow(2000), nil, 2 * time.Second, false, false},
		"slow by itself, held up elsewhere": {slow(2000), []span{{12000 * ms, 14000 * ms}}, 2 * time.Second, false, false},
		"slow also without the time held":   {slow(3200), frozen, 3200 * time.Millisecond, false, false},
		// The next copy, made a second later, is seen 1150 ms after the lost one.
		"not seen while held up":          {lost, []span{{5050 * ms, 6140 * ms}}, 1150 * time.Millisecond, true, false},
		"not seen, and held up too short": {lost, []span{{5050 * ms, 5060 * ms}}, 1150 * time.Millisecond, false, false},
		"never came":                      {lost, nil, 0, false, true},
		// The bench looked last five seconds after the last copy.
		"held up until the end":     {func(ts []trip) { ts[19].seen = 0 }, []span{{20050 * ms, 25000 * ms}}, 5 * time.Second, true, false},
		"the last one did not come": {func(ts []trip) { ts[19].seen = 0 }, []span{{20050 * ms, 21000 * ms}}, 5 * time.Second, false, false},
	} {
		p95, busy, err := tripTimes(tripsOf(c.change), c.held, 25000*ms, limit)
		if p95 != c.p95 || (busy != "") != c.busy || (err != nil) != c.fails {
			t.Errorf("%s: %v, %q, %v", name, p95, busy, err)
		}
	}
}

// The excuse of a copy that was not seen follows the limit.
func TestAMissingCopyKeepsToTheLimit(t *testing.T) {
	trips := tripsOf(func(ts []trip) { ts[4].seen = 0 })
	held := []span{{5050 * ms, 5650 * ms}} // leaves 550 ms of cbb's own
	for limit, busy := range map[time.Duration]bool{600 * time.Millisecond: true, 500 * time.Millisecond: false} {
		p95, why, err := tripTimes(trips, held, 25000*ms, limit)
		if err != nil || (why != "") != busy || p95 <= limit {
			t.Errorf("limit %s: %s, %q, %v", limit, p95, why, err)
		}
	}
}

func TestMeasured(t *testing.T) {
	for name, c := range map[string]struct {
		busy  int // how many measurements do not count
		tries int
		none  bool
	}{
		"at once": {0, 1, false}, "the third": {2, 3, false}, "never": {9, 3, true},
	} {
		n, notes := 0, 0
		p95, err := measured(func() (time.Duration, string, error) {
			n++
			if n <= c.busy {
				return 5 * time.Second, "held up", nil
			}
			return 2 * time.Second, "", nil // over the limit, and it counts
		}, func(string) { notes++ })
		var busy busyError
		if n != c.tries || errors.As(err, &busy) != c.none || !c.none && p95 != 2*time.Second || notes != min(c.busy, tries) {
			t.Errorf("%s: %d measurements, %v, %v, %d notes", name, n, p95, err, notes)
		}
	}
	broke := errors.New("no")
	if _, err := measured(func() (time.Duration, string, error) { return 0, "", broke }, func(string) {}); !errors.Is(err, broke) {
		t.Errorf("an error: %v", err)
	}
}

// What was not measured did not fail and did not pass, and the run is not good.
func TestNotMeasured(t *testing.T) {
	var out, errs strings.Builder
	r := NewReport("fleet", &out, false)
	looked := 0
	r.onFailure(func(string) { looked++ })
	r.Case("fleet/a", func() error { return nil })
	if err := r.Do("fleet/b", func() error { return fmt.Errorf("p95: %w", NotMeasured("held up")) }); err == nil {
		t.Error("the next steps go on")
	}
	dir := t.TempDir()
	if code := finish(r, dir, &errs); code != exitBusy || r.Failed() != 0 || r.Unmeasured() != 1 || looked != 0 {
		t.Errorf("exit %d, %d failed, %d not measured, %d looked at", code, r.Failed(), r.Unmeasured(), looked)
	}
	const line = "BUSY fleet/b (0.0s): not measured, the server is busy: held up\n"
	if !strings.Contains(out.String(), line) {
		t.Errorf("printed %q", out.String())
	}
	for file, want := range map[string]string{
		"report.txt": "BUSY fleet/b: not measured, the server is busy: held up\n",
		"report.xml": `errors="1"`,
	} {
		if b, err := os.ReadFile(filepath.Join(dir, file)); err != nil || !strings.Contains(string(b), want) {
			t.Errorf("%s: %q, %v", file, b, err)
		}
	}
	r.Case("fleet/c", func() error { return errors.New("no") })
	if code := finish(r, "", io.Discard); code != 1 {
		t.Errorf("a failure beside it: exit %d", code)
	}
	if fl := r.Flaky(); len(fl) != 0 {
		t.Errorf("flaky: %v", fl)
	}
}
