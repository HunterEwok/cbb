// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/peripheral"
	"github.com/HunterEwok/cbb/internal/tvremote/androidtv/atvtest"
	appletvtest "github.com/HunterEwok/cbb/internal/tvremote/appletv/atvtest"
)

// TestRemote: cbb remote against a fake Android TV: pairing with the code,
// typing, a target of remote pastes, and removing it.
func TestRemote(t *testing.T) {
	tv := atvtest.New(t)
	deck := startInGroup(t, "deck")
	deck.refused(t, control.Header{Op: control.OpRemote, Name: "add", Address: "8.8.8.8"}, "", "local network")
	if _, err := deck.do(t, control.Header{Op: control.OpRemote, Name: "code", Code: "123456"}, ""); err == nil {
		t.Error("a code with no pairing was taken")
	}
	// Adding an Android TV makes the remote's 2048-bit RSA key, which takes
	// far longer than one request's usual deadline on an emulated CPU (the
	// linux/mips job under QEMU).
	c := deck.dial(t)
	_ = c.SetDeadline(time.Now().Add(3 * time.Minute))
	m, err := c.Do(&control.Message{Header: control.Header{Op: control.OpRemote, Name: "add", Address: tv.Addr()}})
	_ = c.Close()
	if err != nil {
		t.Fatal(err)
	}
	if tvs := m.Status.TVs; len(tvs) != 1 || !tvs[0].Pairing {
		t.Fatalf("pairing: %+v", tvs)
	}
	m = deck.must(t, control.Header{Op: control.OpRemote, Name: "code", Code: tv.Code()}, "")
	if tvs := m.Status.TVs; len(tvs) != 1 || tvs[0].Name != "Fake TV" || tvs[0].Kind != "androidtv" || tvs[0].Pairing {
		t.Fatalf("paired: %+v", tvs)
	}

	deck.refused(t, control.Header{Op: control.OpRemote, Name: "type"}, "hi", "no text field")
	tv.Focus()
	deck.must(t, control.Header{Op: control.OpRemote, Name: "type"}, "hi")
	tv.Wait(t, 1)
	if text, _ := tv.Text(); !slices.Equal(text, []string{"hi"}) {
		t.Errorf("the TV got %q", text)
	}

	deck.must(t, control.Header{Op: control.OpReceive, Name: "on"}, "")
	deck.must(t, control.Header{Op: control.OpRemote, Name: "pastes", Device: "fake tv", Value: "on"}, "")
	if p := deck.status(t).Paste; !slices.Contains(p.Targets, peripheral.TargetTV) {
		t.Errorf("the paste targets: %v", p.Targets)
	}
	// A TV that was reset refuses the remote: the error names it.
	tv.Forget()
	deck.refused(t, control.Header{Op: control.OpRemote, Name: "type"}, "x", "Fake TV (Android TV)")

	m = deck.must(t, control.Header{Op: control.OpRemote, Name: "remove", Device: "Fake TV"}, "")
	if len(m.Status.TVs) != 0 || slices.Contains(m.Status.Paste.Targets, peripheral.TargetTV) {
		t.Errorf("after remove: %+v, %v", m.Status.TVs, m.Status.Paste.Targets)
	}
}

// TestRemoteAppleTV: cbb remote against a fake Apple TV: pairing with its
// PIN, typing, and a TV that forgot the remote.
func TestRemoteAppleTV(t *testing.T) {
	tv := appletvtest.New(t)
	deck := startInGroup(t, "deck")
	add := control.Header{Op: control.OpRemote, Name: "add", Address: tv.Addr(), Value: "appletv", NewName: "Lounge"}
	m := deck.must(t, add, "")
	if tvs := m.Status.TVs; len(tvs) != 1 || !tvs[0].Pairing || tvs[0].Kind != "appletv" {
		t.Fatalf("pairing: %+v", tvs)
	}
	wrong := "0000"
	if tv.PIN() == wrong {
		wrong = "1111"
	}
	deck.refused(t, control.Header{Op: control.OpRemote, Name: "code", Code: wrong}, "", "not the PIN")
	deck.must(t, add, "")
	m = deck.must(t, control.Header{Op: control.OpRemote, Name: "code", Code: tv.PIN()}, "")
	if tvs := m.Status.TVs; len(tvs) != 1 || tvs[0].Name != "Lounge" || tvs[0].Kind != "appletv" || tvs[0].Pairing {
		t.Fatalf("paired: %+v", tvs)
	}
	if names := tv.Names(); len(names) != 1 || names[0] != "CBB deck" {
		t.Errorf("the TV knows the remote as %q", names)
	}

	deck.refused(t, control.Header{Op: control.OpRemote, Name: "type"}, "hi", "no text field")
	tv.Focus()
	const text = "\u041f\u0440\u0438\u0432\u0435\u0442"
	deck.must(t, control.Header{Op: control.OpRemote, Name: "type"}, text)
	tv.Wait(t, 1)
	if got := tv.Text(); !slices.Equal(got, []string{text}) {
		t.Errorf("the TV got %q", got)
	}
	tv.Forget()
	deck.refused(t, control.Header{Op: control.OpRemote, Name: "type"}, "x", "Lounge (Apple TV)")
	deck.refused(t, control.Header{Op: control.OpRemote, Name: "type"}, "x", "pair it again")
}

// TestRemoteAppleTVName: an Apple TV added without a name gets the one it
// announces by mDNS, and its address when it announces none.
func TestRemoteAppleTVName(t *testing.T) {
	for _, announced := range []string{"Den TV", ""} {
		tv := appletvtest.New(t)
		deck := startService(t, "deck", "CBB_TEST_APPLETV_NAME="+announced)
		if _, err := deck.do(t, control.Header{Op: control.OpRemote, Name: "add", Address: tv.Addr(), Value: "appletv"}, ""); err != nil {
			t.Fatal(err)
		}
		m, err := deck.do(t, control.Header{Op: control.OpRemote, Name: "code", Code: tv.PIN()}, "")
		if err != nil {
			t.Fatal(err)
		}
		want := announced
		if want == "" {
			want = tv.Addr()
		}
		if tvs := m.Status.TVs; len(tvs) != 1 || tvs[0].Name != want {
			t.Errorf("announced %q: the TV is %+v, want the name %q", announced, tvs, want)
		}
	}
}

// TestRemoteRoku: a Roku needs the user's consent, and types key by key.
func TestRemoteRoku(t *testing.T) {
	var mu sync.Mutex
	var keys []string
	roku := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch {
		case r.URL.Path == "/query/device-info":
			_, _ = w.Write([]byte(`<device-info><user-device-name>Bedroom</user-device-name></device-info>`))
		case strings.HasPrefix(r.URL.Path, "/keypress/"):
			mu.Lock()
			keys = append(keys, strings.TrimPrefix(r.URL.Path, "/keypress/"))
			mu.Unlock()
		}
	}))
	defer roku.Close()
	deck := startService(t, "deck")
	addr := strings.TrimPrefix(roku.URL, "http://")
	if _, err := deck.do(t, control.Header{Op: control.OpRemote, Name: "add", Address: addr, Value: "roku"}, ""); err == nil || !strings.Contains(err.Error(), "plain HTTP") {
		t.Errorf("a Roku without consent: %v", err)
	}
	m, err := deck.do(t, control.Header{Op: control.OpRemote, Name: "add", Address: addr, Value: "roku", Consent: true}, "")
	if err != nil {
		t.Fatal(err)
	}
	if tvs := m.Status.TVs; len(tvs) != 1 || tvs[0].Name != "Bedroom" || tvs[0].Kind != "roku" {
		t.Fatalf("added: %+v", tvs)
	}
	if _, err := deck.do(t, control.Header{Op: control.OpRemote, Name: "type", Device: "bedroom"}, "ok\n"); err != nil {
		t.Fatal(err)
	}
	mu.Lock()
	defer mu.Unlock()
	if want := []string{"Lit_o", "Lit_k", "Enter"}; !slices.Equal(keys, want) {
		t.Errorf("keys %q, want %q", keys, want)
	}
}
