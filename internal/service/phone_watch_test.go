// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"encoding/json"
	"fmt"
	"strings"
	"testing"
)

// TestFFIPhoneWatch: the root phone adds its watch to a group of 0.6 as no
// admin, with a member key nobody keeps (add_watch; docs/protocol.md,
// section 10, "Watches"), and makes it an admin with the key the watch
// offered (D-140): the watch is listed as a watch, and a command from the
// wrist goes out signed on the watch, which read what it signed through
// the core (describe_signed); a watch that refuses signs nothing.
func TestFFIPhoneWatch(t *testing.T) {
	var h hub
	next, in, _, _, _, laptopID := rootPhoneWithLaptop(t, &h)
	_, _ = fmt.Fprintln(in, "WATCH ADD Wrist")
	var added struct {
		OK struct {
			Device string `json:"device"`
			Name   string `json:"name"`
		} `json:"ok"`
	}
	if got := next("WATCH ADDED "); json.Unmarshal([]byte(got), &added) != nil || added.OK.Device == "" || added.OK.Name != "Wrist" {
		t.Fatalf("adding the watch: %s", got)
	}
	devices := func() []struct {
		ID    string `json:"id"`
		Name  string `json:"name"`
		Role  string `json:"role"`
		Admin bool   `json:"admin"`
	} {
		_, _ = fmt.Fprintln(in, "DEVICES")
		var list []struct {
			ID    string `json:"id"`
			Name  string `json:"name"`
			Role  string `json:"role"`
			Admin bool   `json:"admin"`
		}
		if got := next("DEVICES "); json.Unmarshal([]byte(got), &list) != nil {
			t.Fatalf("the devices: %s", got)
		}
		return list
	}
	watchIs := func(admin bool) bool {
		for _, d := range devices() {
			if d.ID == added.OK.Device && d.Name == "Wrist" && d.Role == "watch" && d.Admin == admin {
				return true
			}
		}
		return false
	}
	if !watchIs(false) {
		t.Fatalf("the watch is not listed as a watch that is no admin: %+v", devices())
	}
	_, _ = fmt.Fprintln(in, "WATCH ADD Wrist")
	if got := next("WATCH ADDED "); !strings.Contains(got, "error") {
		t.Fatalf("the same watch was added twice: %s", got)
	}
	_, _ = fmt.Fprintln(in, `WATCH {"action":"paste_off","device":"`+laptopID+`"}`)
	if seen, got := next("WATCH SAW "), next("WATCHED "); !strings.Contains(got, "error") {
		t.Fatalf("a watch that is no admin was obeyed: shown %q, answered %s", seen, got)
	}
	_, _ = fmt.Fprintln(in, "WATCH ADMIN")
	if got := next("WATCH ADMINED "); strings.Contains(got, "error") {
		t.Fatalf("making the watch an admin: %s", got)
	}
	if !watchIs(true) {
		t.Fatalf("the watch is no admin after make_admin: %+v", devices())
	}
	_, _ = fmt.Fprintln(in, `WATCH {"action":"paste_off","device":"`+laptopID+`","refuse":true}`)
	if seen, got := next("WATCH SAW "), next("WATCHED "); seen != "command paste-off" || !strings.Contains(got, "error") {
		t.Fatalf("a watch that refused: shown %q, answered %s", seen, got)
	}
	_, _ = fmt.Fprintln(in, `WATCH {"action":"paste_off","device":"`+laptopID+`"}`)
	if seen, got := next("WATCH SAW "), next("WATCHED "); seen != "command paste-off" || !strings.Contains(got, `"status":"done"`) {
		t.Fatalf("a command from the wrist: shown %q, answered %s", seen, got)
	}
}
