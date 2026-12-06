// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package release

import (
	"encoding/json"
	"fmt"
	"strings"
	"testing"
	"time"
)

// TestEntriesBounds: entries.json holds a sequence number from 1, at most
// 16 forwarders with at most 8 ways in each, and at most 16 relays with at
// most 8 addresses each (docs/protocol.md, section 16); a list past any
// bound is refused before its contents are read. A forwarder it does not
// list is not found.
func TestEntriesBounds(t *testing.T) {
	forwarder := func(i int) EntryForwarder {
		return EntryForwarder{Name: fmt.Sprintf("f%d.cbb.tools:8764", i)}
	}
	relay := func(i int) EntryRelay { return EntryRelay{Name: fmt.Sprintf("r%d.cbb.tools:8765", i)} }
	way := EntryVLESS{Transport: "xhttp", ServerName: "cbb.tools", Port: 443, Path: "/banMEJvnYJJap8S"}
	for _, c := range []struct {
		name, want string
		edit       func(*Entries)
	}{
		{"no sequence number", "no sequence number", func(e *Entries) { e.Seq = 0 }},
		{"17 forwarders", "too long a one", func(e *Entries) {
			e.Forwarders = nil
			for i := range 17 {
				e.Forwarders = append(e.Forwarders, forwarder(i))
			}
		}},
		{"9 ways in", "too many ways in", func(e *Entries) {
			for range 8 {
				e.Forwarders[0].VLESS = append(e.Forwarders[0].VLESS, way)
			}
		}},
		{"17 relays", "too long a list of relays", func(e *Entries) {
			for i := range 17 {
				e.Relays = append(e.Relays, relay(i))
			}
		}},
		{"9 addresses", "too many addresses", func(e *Entries) {
			r := relay(0)
			for i := range 9 {
				r.Endpoints = append(r.Endpoints, fmt.Sprintf("a%d.cbb.tools:8765", i))
			}
			e.Relays = []EntryRelay{r}
		}},
	} {
		b := entriesBody(1, nowMS-1000, 30*24*time.Hour)
		c.edit(&b)
		data, err := json.Marshal(b)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := decodeEntries(data); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s: %v, want %q", c.name, err, c.want)
		}
	}

	// At the bounds it passes.
	b := entriesBody(1, nowMS-1000, 30*24*time.Hour)
	for i := 1; i < 16; i++ {
		b.Forwarders = append(b.Forwarders, forwarder(i))
	}
	for range 7 {
		b.Forwarders[0].VLESS = append(b.Forwarders[0].VLESS, way)
	}
	r := relay(0)
	for i := range 8 {
		r.Endpoints = append(r.Endpoints, fmt.Sprintf("a%d.cbb.tools:8765", i))
	}
	b.Relays = []EntryRelay{r}
	for i := 1; i < 16; i++ {
		b.Relays = append(b.Relays, relay(i))
	}
	data, err := json.Marshal(b)
	if err != nil {
		t.Fatal(err)
	}
	e, err := decodeEntries(data)
	if err != nil {
		t.Fatalf("at the bounds: %v", err)
	}
	if _, ok := e.Forwarder("elsewhere.cbb.tools:8764"); ok {
		t.Error("a forwarder the list does not name was found")
	}
}

// TestStatusWithoutItsList: attest-status.json always carries its list of
// revoked serial numbers, empty when Google revoked none; one whose list
// is null or missing is refused.
func TestStatusWithoutItsList(t *testing.T) {
	at := nowMS - 1000
	body := fmt.Sprintf(`{"android_revoked":[],"expires_ms":%d,"seq":1,"time_ms":%d,"type":"attest-status","v":1}`, at+3600_000, at)
	if _, err := decodeStatus([]byte(body)); err != nil {
		t.Errorf("an empty list: %v", err)
	}
	for _, bad := range []string{strings.Replace(body, "[]", "null", 1), strings.Replace(body, `"android_revoked":[],`, "", 1)} {
		if _, err := decodeStatus([]byte(bad)); err == nil {
			t.Errorf("%s was taken", bad)
		}
	}
}
