// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package peripheral

import (
	"context"
	"errors"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/tvremote"
	"github.com/HunterEwok/cbb/internal/tvremote/androidtv"
	"github.com/HunterEwok/cbb/internal/tvremote/androidtv/atvtest"
	appleatv "github.com/HunterEwok/cbb/internal/tvremote/appletv/atvtest"
)

func remote(t *testing.T, h *Host, m control.Message) error {
	t.Helper()
	return h.Remote(context.Background(), &m)
}

// TestRemoteAndroidTV walks cbb remote with an Android TV
// (docs/reference/cli.md, cbb remote): add starts the pairing, which cbb
// status shows; code finishes it with the code the TV shows, and the TV is
// kept by the name given; pastes sends the remote pastes there, one TV at
// a time; type types into the TV's open text field; remove forgets it.
func TestRemoteAndroidTV(t *testing.T) {
	tv := atvtest.New(t)
	h := &Host{Dir: t.TempDir(), Name: "Desk", Logf: t.Logf}
	defer h.Close()
	if err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: tv.Addr(), NewName: "Living room"}}); err != nil {
		t.Fatal(err)
	}
	if st := h.TVStatus(); len(st) != 1 || !st[0].Pairing || st[0].Kind != tvremote.AndroidTV || st[0].Name != "Living room" {
		t.Fatalf("while pairing: %+v", st)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "code", Code: tv.Code()}}); err != nil {
		t.Fatal(err)
	}
	st := h.TVStatus()
	if len(st) != 1 || st[0].Pairing || st[0].Name != "Living room" || st[0].Host != tv.Addr() || st[0].Pastes {
		t.Fatalf("after pairing: %+v", st)
	}
	if got := h.Targets(); len(got) != 0 {
		t.Errorf("pastes go to %v before the user sends them", got)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "pastes", Device: "Living room", Value: "on"}}); err != nil {
		t.Fatal(err)
	}
	if got := h.Targets(); len(got) != 1 || got[0] != TargetTV {
		t.Errorf("pastes go to %v", got)
	}
	// With no text field open the TV takes nothing, and says so.
	err := remote(t, h, control.Message{Header: control.Header{Name: "type", Device: "Living room"}, Payload: []byte("hi")})
	if !errors.Is(err, androidtv.ErrNoField) || !strings.Contains(err.Error(), "Living room (Android TV)") {
		t.Errorf("no field open: %v", err)
	}
	tv.Focus()
	if err := remote(t, h, control.Message{Header: control.Header{Name: "type", Device: "Living room"}, Payload: []byte("hello\r\n")}); err != nil {
		t.Fatal(err)
	}
	tv.Wait(t, 1)
	if text, _ := tv.Text(); len(text) == 0 || !strings.Contains(strings.Join(text, ""), "hello") {
		t.Errorf("the TV has %q", text)
	}
	// A paste goes there too; a line break is Enter, refused unless allowed.
	if r, ok := h.Paste("a\nb", false, false, func() bool { return true }); !ok || r.Status != Refused || !strings.Contains(r.Reason, "line break") {
		t.Errorf("a paste with a line break: %+v, %v", r, ok)
	}
	if r, ok := h.Paste("pasted", false, false, func() bool { return true }); !ok || r.Status != Done {
		t.Errorf("a paste: %+v, %v", r, ok)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "pastes", Device: "Living room", Value: "maybe"}}); err == nil {
		t.Error("pastes took maybe")
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "pastes", Device: "Living room", Value: "off"}}); err != nil {
		t.Fatal(err)
	}
	if got := h.Targets(); len(got) != 0 {
		t.Errorf("pastes still go to %v", got)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "remove", Device: "Living room"}}); err != nil {
		t.Fatal(err)
	}
	if st := h.TVStatus(); len(st) != 0 {
		t.Errorf("after remove: %+v", st)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "remove", Device: "Living room"}}); err == nil {
		t.Error("removed a TV that is not there")
	}
}

// A wrong code ends the pairing and says to start again; cancel ends one
// too, after which code has nothing to finish.
func TestRemotePairingEnds(t *testing.T) {
	tv := atvtest.New(t)
	h := &Host{Dir: t.TempDir(), Name: "Desk", Logf: t.Logf}
	defer h.Close()
	if err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: tv.Addr()}}); err != nil {
		t.Fatal(err)
	}
	wrong := "000000"
	if tv.Code() == wrong {
		wrong = "111111"
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "code", Code: wrong}}); err == nil || !strings.Contains(err.Error(), "start again with cbb remote add") {
		t.Errorf("a wrong code: %v", err)
	}
	if st := h.TVStatus(); len(st) != 0 {
		t.Errorf("still pairing after a wrong code: %+v", st)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: tv.Addr()}}); err != nil {
		t.Fatal(err)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "cancel"}}); err != nil {
		t.Fatal(err)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "code", Code: "123456"}}); err == nil || !strings.Contains(err.Error(), "no TV is pairing") {
		t.Errorf("code after cancel: %v", err)
	}
}

// TestRemoteAppleTV: add -appletv pairs with an Apple TV by the PIN it
// shows, named as it announces itself unless the user names it.
func TestRemoteAppleTV(t *testing.T) {
	tv := appleatv.New(t)
	old := AppleTVName
	AppleTVName = func(context.Context, string) string { return "Bedroom" }
	t.Cleanup(func() { AppleTVName = old })
	h := &Host{Dir: t.TempDir(), Name: "Desk", Logf: t.Logf}
	defer h.Close()
	if err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: tv.Addr(), Value: tvremote.AppleTV}}); err != nil {
		t.Fatal(err)
	}
	if st := h.TVStatus(); len(st) != 1 || !st[0].Pairing || st[0].Kind != tvremote.AppleTV || st[0].Name != "Bedroom" {
		t.Fatalf("while pairing: %+v", st)
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "code", Code: tv.PIN()}}); err != nil {
		t.Fatal(err)
	}
	if st := h.TVStatus(); len(st) != 1 || st[0].Pairing || st[0].Name != "Bedroom" || st[0].Kind != tvremote.AppleTV {
		t.Fatalf("after pairing: %+v", st)
	}
	tv.Focus()
	if err := remote(t, h, control.Message{Header: control.Header{Name: "type", Device: "Bedroom"}, Payload: []byte("hello")}); err != nil {
		t.Fatal(err)
	}
	tv.Wait(t, 1)
}

// What cbb remote refuses: an address outside the home network, a Roku
// without -consent, a kind or a word it does not know, a pairing code
// with nothing pairing.
func TestRemoteRefuses(t *testing.T) {
	h := &Host{Dir: t.TempDir(), Name: "Desk", Logf: t.Logf}
	defer h.Close()
	for _, c := range []struct {
		m    control.Message
		want string
	}{
		{control.Message{Header: control.Header{Name: "add", Address: "8.8.8.8"}}, ""},
		{control.Message{Header: control.Header{Name: "add", Address: ""}}, "empty"},
		{control.Message{Header: control.Header{Name: "add", Address: "192.168.1.30", Value: tvremote.Roku}}, "-consent"},
		{control.Message{Header: control.Header{Name: "add", Address: "192.168.1.30", Value: "betamax"}}, "not \"betamax\""},
		{control.Message{Header: control.Header{Name: "rewind"}}, "not \"rewind\""},
		{control.Message{Header: control.Header{Name: "code", Code: "1234"}}, "no TV is pairing"},
		{control.Message{Header: control.Header{Name: "type", Device: "none"}}, ""},
	} {
		err := remote(t, h, c.m)
		if err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s %q: %v", c.m.Name, c.m.Address, err)
		}
	}
	if err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: "8.8.8.8"}}); !errors.Is(err, tvremote.ErrOutside) {
		t.Errorf("outside the home network: %v", err)
	}
	// The status with no TV is empty, and the paste goes to the screen.
	if err := remote(t, h, control.Message{}); err != nil || len(h.TVStatus()) != 0 {
		t.Errorf("status: %v, %+v", err, h.TVStatus())
	}
	if _, ok := h.Paste("x", true, false, func() bool { return true }); ok {
		t.Error("a paste went to a TV with none paired")
	}
}
