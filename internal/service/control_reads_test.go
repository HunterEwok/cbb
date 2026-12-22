// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"encoding/json"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestControlReads asks the control socket what the apps and cbb update read
// of it: the version it runs, in a group or not; the tiles to draw and a
// change of their order, which a restart keeps; the signed release it holds
// and a waiting bug report, none here.
func TestControlReads(t *testing.T) {
	alone := startService(t, "pi")
	if m := alone.must(t, control.Header{Op: "version"}, ""); m.Status == nil || m.Status.Version == "" || m.Status.Role != "member" {
		t.Fatalf("version before a group: %+v", m)
	}
	if _, err := alone.do(t, control.Header{Op: control.OpView}, ""); err == nil {
		t.Error("the tiles of no group")
	}

	pi := startInGroup(t, "pi")
	if m := pi.must(t, control.Header{Op: "version"}, ""); m.Status.Version == "" {
		t.Fatalf("version in a group: %+v", m)
	}
	view := func() string {
		t.Helper()
		m := pi.must(t, control.Header{Op: control.OpView}, "")
		var v map[string]any
		if err := json.Unmarshal(m.View, &v); err != nil {
			t.Fatalf("view %s: %v", m.View, err)
		}
		return string(m.View)
	}
	if v := view(); !strings.Contains(v, pi.status(t).Device) {
		t.Errorf("the view does not show this device: %s", v)
	}
	newSet := json.RawMessage(`{"op":"new","name":"desk","devices":[]}`)
	if m := pi.must(t, control.Header{Op: control.OpArrange, Arrange: newSet}, ""); !strings.Contains(string(m.View), "desk") {
		t.Errorf("arrange new: %s", m.View)
	}
	pi.refused(t, control.Header{Op: control.OpArrange}, "", "which change")
	pi.refused(t, control.Header{Op: control.OpArrange, Arrange: json.RawMessage(`{"op":"fly"}`)}, "", "does not read")
	pi.refused(t, control.Header{Op: control.OpReleaseHeld}, "", "no signed release")
	pi.refused(t, control.Header{Op: control.OpUpdateWay}, "", "cannot do this yet")
	if m := pi.must(t, control.Header{Op: control.OpBug}, ""); len(m.Payload) != 0 {
		t.Errorf("bug with none waiting: %+v", m)
	}

	pi = restartService(t, pi)
	if v := view(); !strings.Contains(v, "desk") {
		t.Errorf("the view after a restart: %s", v)
	}
}
