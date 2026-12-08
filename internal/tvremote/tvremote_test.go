// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tvremote

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestState(t *testing.T) {
	dir := t.TempDir()
	st, err := Load(dir)
	if err != nil || len(st.TVs) != 0 {
		t.Fatalf("empty: %+v, %v", st, err)
	}
	if _, err := st.Find(""); err == nil {
		t.Error("Find found a TV in none")
	}
	_ = st.Put(TV{Name: "Living room", Kind: AndroidTV, Host: "192.168.1.5", Pin: []byte{1}})
	st.TVs[0].Pastes = true
	// The same address again replaces it and keeps where pastes go.
	_ = st.Put(TV{Name: "Lounge", Kind: AndroidTV, Host: "192.168.1.5", Pin: []byte{2}})
	_ = st.Put(TV{Name: "Bedroom", Kind: Roku, Host: "192.168.1.6"})
	if err := Save(dir, st); err != nil {
		t.Fatal(err)
	}
	st, err = Load(dir)
	if err != nil || len(st.TVs) != 2 {
		t.Fatalf("loaded %+v, %v", st, err)
	}
	if i, err := st.Find("lounge"); err != nil || st.TVs[i].Pin[0] != 2 {
		t.Errorf("Find(lounge): %d, %v", i, err)
	}
	if _, err := st.Find(""); err == nil {
		t.Error("Find with no name took one of two")
	}
	if p, ok := st.Pasting(); !ok || p.Name != "Lounge" {
		t.Errorf("Pasting: %+v, %v", p, ok)
	}
	for range MaxTVs {
		_ = st.Put(TV{Name: "x" + string(rune('a'+len(st.TVs))), Kind: Roku, Host: string(rune('a' + len(st.TVs)))}) //nolint:gosec // G115: test names of one letter
	}
	if len(st.TVs) != MaxTVs {
		t.Errorf("%d TVs, at most %d", len(st.TVs), MaxTVs)
	}
}

func TestCheckHost(t *testing.T) {
	for host, ok := range map[string]bool{
		"192.168.1.5": true, " 10.0.0.2 ": true, "127.0.0.1:6467": true, "fd00::5": true,
		"8.8.8.8": false, "[2001:db8::1]:6467": false, "": false,
	} {
		_, err := CheckHost(context.Background(), host)
		if ok != (err == nil) {
			t.Errorf("CheckHost(%q): %v", host, err)
		}
		if !ok && host != "" && !errors.Is(err, ErrOutside) {
			t.Errorf("CheckHost(%q): %v, not ErrOutside", host, err)
		}
	}
}

// TestCleanName checks that a TV's name from the network is kept with
// printable characters only, and no longer than MaxName.
func TestCleanName(t *testing.T) {
	for in, want := range map[string]string{
		"Living Room":                     "Living Room",
		"Salle de s\u00e9jour \U0001F4FA": "Salle de s\u00e9jour \U0001F4FA",
		"TV\r\ncbb: forged line":          "TVcbb: forged line",
		"\x1b[2J\x1b]0;title\x07Kitchen":  "[2J]0;titleKitchen",
		"a\u202eb\u200bc":                 "abc",
		strings.Repeat("\u00e9", 100):     strings.Repeat("\u00e9", MaxName),
		" \t ":                            "",
	} {
		if got := CleanName(in); got != want {
			t.Errorf("CleanName(%q) = %q, want %q", in, got, want)
		}
	}
	var s State
	if err := s.Put(TV{Name: "Den\n", Kind: Roku, Host: "192.168.1.9"}); err != nil {
		t.Fatal(err)
	}
	if err := s.Put(TV{Name: "\x1b", Kind: AppleTV, Host: "192.168.1.10"}); err != nil {
		t.Fatal(err)
	}
	if s.TVs[0].Name != "Den" || s.TVs[1].Name != "192.168.1.10" {
		t.Fatalf("kept %q and %q", s.TVs[0].Name, s.TVs[1].Name)
	}
}

// TestCheckHostByName: a TV named by a host name is taken when the name
// resolves to the local network, as localhost does; a name that does not
// resolve is no TV.
func TestCheckHostByName(t *testing.T) {
	if h, err := CheckHost(context.Background(), " localhost:6467 "); err != nil || h != "localhost:6467" {
		t.Errorf("localhost: %q, %v", h, err)
	}
	if _, err := CheckHost(context.Background(), "no-such-tv.invalid"); err == nil || !strings.Contains(err.Error(), "cannot find the TV") {
		t.Errorf("a name that does not resolve: %v", err)
	}
}

// TestTypeNeedsThePairing: typing on an Android TV or an Apple TV that is
// not paired says to pair it again, and a TV of a kind cbb does not know
// says so, all without a connection.
func TestTypeNeedsThePairing(t *testing.T) {
	ctx := context.Background()
	if err := Type(ctx, TV{Kind: AndroidTV, Host: "192.168.1.5"}, nil, "hi"); err == nil || !strings.Contains(err.Error(), "pair it again") {
		t.Errorf("an Android TV with no pairing: %v", err)
	}
	if err := Type(ctx, TV{Kind: AppleTV, Host: "192.168.1.6"}, nil, "hi"); err == nil {
		t.Error("an Apple TV with no pairing typed")
	}
	if err := Type(ctx, TV{Kind: "toaster", Host: "192.168.1.7"}, nil, "hi"); err == nil || !strings.Contains(err.Error(), `"toaster" is unknown`) {
		t.Errorf("an unknown kind: %v", err)
	}
}

// TestLoadRefusesWhatItCannotRead: a TV list that is not JSON, or a state
// folder that is a file, is an error, not an empty list.
func TestLoadRefusesWhatItCannotRead(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, stateFile), []byte("not json"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := Load(dir); err == nil || !strings.Contains(err.Error(), stateFile) {
		t.Errorf("not JSON: %v", err)
	}
	file := filepath.Join(dir, "file")
	if err := os.WriteFile(file, nil, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := Load(file); err == nil {
		t.Error("a folder that is a file read as no TVs")
	}
}
