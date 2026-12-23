// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package peripheral

import (
	"context"
	"fmt"
	"net"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/tvremote"
	"github.com/HunterEwok/cbb/internal/tvremote/androidtv/atvtest"
	appleatv "github.com/HunterEwok/cbb/internal/tvremote/appletv/atvtest"
)

// rokuAt is the address of a Roku that tells no name.
func rokuAt(t *testing.T) string {
	t.Helper()
	old := TVDial
	TVDial = (&net.Dialer{}).DialContext
	t.Cleanup(func() { TVDial = old })
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		_, _ = w.Write([]byte(`<?xml version="1.0"?><device-info></device-info>`))
	}))
	t.Cleanup(srv.Close)
	return srv.Listener.Addr().String()
}

// addEach adds a TV of each kind to h by its whole pairing, and gives each
// one's error.
func addEach(t *testing.T, h *Host) map[string]error {
	t.Helper()
	old := AppleTVName
	AppleTVName = func(context.Context, string) string { return "" }
	t.Cleanup(func() { AppleTVName = old })
	android, apple := atvtest.New(t), appleatv.New(t)
	errs := map[string]error{}
	errs[tvremote.Roku] = remote(t, h, control.Message{Header: control.Header{Name: "add", Address: rokuAt(t), Value: tvremote.Roku, Consent: true}})
	for kind, tv := range map[string]struct {
		addr string
		code func() string
	}{
		tvremote.AndroidTV: {android.Addr(), android.Code},
		tvremote.AppleTV:   {apple.Addr(), apple.PIN},
	} {
		err := remote(t, h, control.Message{Header: control.Header{Name: "add", Address: tv.addr, Value: kind}})
		if err == nil {
			err = remote(t, h, control.Message{Header: control.Header{Name: "code", Code: tv.code()}})
		}
		errs[kind] = err
	}
	return errs
}

// A device keeps so many TVs, of every kind, and one more is refused with
// the number.
func TestTVsAreFull(t *testing.T) {
	h := &Host{Dir: t.TempDir(), Name: "Desk", Logf: t.Logf}
	defer h.Close()
	var st tvremote.State
	for i := range tvremote.MaxTVs {
		if err := st.Put(tvremote.TV{Name: fmt.Sprint("TV ", i), Kind: tvremote.Roku, Host: fmt.Sprint("192.168.1.", i+1)}); err != nil {
			t.Fatal(err)
		}
	}
	if err := tvremote.Save(h.Dir, st); err != nil {
		t.Fatal(err)
	}
	for kind, err := range addEach(t, h) {
		if err == nil || !strings.Contains(err.Error(), "16 TVs already") {
			t.Errorf("one %s more: %v", kind, err)
		}
	}
	if got := h.TVStatus(); len(got) != tvremote.MaxTVs {
		t.Errorf("%d TVs are kept", len(got))
	}
}

// A TV that cannot be saved is not added: the command says so.
func TestTVsCannotBeSaved(t *testing.T) {
	h := &Host{Dir: filepath.Join(t.TempDir(), "gone"), Name: "Desk", Logf: t.Logf}
	defer h.Close()
	for kind, err := range addEach(t, h) {
		if err == nil || !strings.Contains(err.Error(), "saving the TVs") {
			t.Errorf("%s: %v", kind, err)
		}
	}
	if got := h.TVStatus(); len(got) != 0 {
		t.Errorf("TVs kept: %+v", got)
	}
}
