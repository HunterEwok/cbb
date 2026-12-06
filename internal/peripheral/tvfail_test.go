// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package peripheral

import (
	"context"
	"errors"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/tvremote"
)

// closedAddr is an address on this machine where nothing listens.
func closedAddr(t *testing.T) string {
	t.Helper()
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	addr := l.Addr().String()
	_ = l.Close()
	return addr
}

// cbb remote add names the TV it cannot reach or pair with, and keeps the
// cause as a detail; a Roku takes the name the user gives over the one it
// tells; a TVs file that does not read refuses every remote command.
func TestRemoteTVUnreachable(t *testing.T) {
	defer func(d func(context.Context, string, string) (net.Conn, error)) { TVDial = d }(TVDial)
	TVDial = (&net.Dialer{}).DialContext
	old := AppleTVName
	AppleTVName = func(context.Context, string) string { return "" }
	t.Cleanup(func() { AppleTVName = old })
	h := &Host{Dir: t.TempDir(), Name: "Desk", Logf: t.Logf}
	defer h.Close()
	addr := closedAddr(t)
	for _, c := range []struct {
		kind, want string
	}{
		{tvremote.Roku, "reaching " + addr + " (Roku)"},
		{tvremote.AndroidTV, "pairing with " + addr + " (Android TV)"},
		{tvremote.AppleTV, "pairing with " + addr + " (Apple TV)"},
	} {
		err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: addr, Value: c.kind, Consent: true}})
		var ce *causeError
		if err == nil || !strings.HasPrefix(err.Error(), c.want+": ") || !errors.As(err, &ce) || errors.Unwrap(err) == nil {
			t.Errorf("%s not reached: %v", c.kind, err)
		}
	}
	if st := h.TVStatus(); len(st) != 0 {
		t.Errorf("TVs kept that were never reached: %+v", st)
	}

	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/query/device-info" {
			_, _ = w.Write([]byte(`<?xml version="1.0"?><device-info><user-device-name>Living room</user-device-name></device-info>`))
			return
		}
		http.NotFound(w, r)
	}))
	defer srv.Close()
	host := srv.Listener.Addr().String()
	if err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: host, Value: tvremote.Roku, Consent: true, NewName: "Kitchen"}}); err != nil {
		t.Fatal(err)
	}
	if st := h.TVStatus(); len(st) != 1 || st[0].Name != "Kitchen" || st[0].Kind != tvremote.Roku || st[0].Host != host {
		t.Errorf("the Roku named by the user: %+v", st)
	}
	// The same Roku again under the name it already has is one TV.
	if err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: host, Value: tvremote.Roku, Consent: true, NewName: "Kitchen"}}); err != nil {
		t.Errorf("the same Roku again: %v", err)
	}
	if st := h.TVStatus(); len(st) != 1 {
		t.Errorf("the same Roku twice: %+v", st)
	}

	if err := os.WriteFile(filepath.Join(h.Dir, "tvs.json"), []byte("{broken"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := remote(t, h, control.Message{}); err == nil || !strings.Contains(err.Error(), "reading the TVs") {
		t.Errorf("a broken TVs file: %v", err)
	}
	if h.tvPastes() {
		t.Error("pastes go to a TV from a broken TVs file")
	}
}
