// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package roku

import (
	"context"
	"errors"
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
)

func TestType(t *testing.T) {
	var mu sync.Mutex
	var keys []string
	off := false
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		mu.Lock()
		defer mu.Unlock()
		if off {
			w.WriteHeader(http.StatusForbidden)
			return
		}
		switch {
		case r.Method == http.MethodGet && r.URL.Path == "/query/device-info":
			_, _ = w.Write([]byte(`<?xml version="1.0"?><device-info><user-device-name>Living room</user-device-name></device-info>`))
		case r.Method == http.MethodPost && strings.HasPrefix(r.URL.Path, "/keypress/"):
			keys = append(keys, strings.TrimPrefix(r.URL.EscapedPath(), "/keypress/"))
		default:
			http.NotFound(w, r)
		}
	}))
	defer srv.Close()
	c := New(strings.TrimPrefix(srv.URL, "http://"), nil)
	name, err := c.Name(context.Background())
	if err != nil || name != "Living room" {
		t.Fatalf("Name: %q, %v", name, err)
	}
	if err := c.Type(context.Background(), "a é/\r\nb"); err != nil {
		t.Fatal(err)
	}
	want := []string{"Lit_a", "Lit_%20", "Lit_%C3%A9", "Lit_%2F", "Enter", "Lit_b"}
	if !slices.Equal(keys, want) {
		t.Fatalf("keys %q, want %q", keys, want)
	}
	mu.Lock()
	off = true
	mu.Unlock()
	if err := c.Type(context.Background(), "x"); !errors.Is(err, ErrOff) {
		t.Fatalf("Type with ECP off: %v", err)
	}
	if _, err := c.Name(context.Background()); !errors.Is(err, ErrOff) {
		t.Fatalf("Name with ECP off: %v", err)
	}
}

// TestName: the Roku's name is its user-device-name, else its
// friendly-model-name, else "Roku" (ECP's query/device-info); a Roku that
// answers 403 has control by the network off, and another status, a
// redirect or an answer that is no XML is refused.
func TestName(t *testing.T) {
	answer := func(status int, body string) *Client {
		srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			if r.URL.Path != "/query/device-info" {
				http.NotFound(w, r)
				return
			}
			if status == http.StatusFound {
				http.Redirect(w, r, "http://example.com/", status)
				return
			}
			w.WriteHeader(status)
			_, _ = w.Write([]byte(body))
		}))
		t.Cleanup(srv.Close)
		return New(srv.Listener.Addr().String(), nil)
	}
	for body, want := range map[string]string{
		`<device-info><user-device-name>Den</user-device-name><friendly-model-name>Roku Ultra</friendly-model-name></device-info>`: "Den",
		`<device-info><friendly-model-name>Roku Ultra</friendly-model-name></device-info>`:                                         "Roku Ultra",
		`<device-info></device-info>`: "Roku",
	} {
		if got, err := answer(http.StatusOK, body).Name(t.Context()); err != nil || got != want {
			t.Errorf("%s: %q, %v, want %q", body, got, err, want)
		}
	}
	if _, err := answer(http.StatusForbidden, "").Name(t.Context()); !errors.Is(err, ErrOff) {
		t.Errorf("403: %v", err)
	}
	for name, c := range map[string]*Client{
		"500":      answer(http.StatusInternalServerError, ""),
		"redirect": answer(http.StatusFound, ""),
		"not XML":  answer(http.StatusOK, "not XML"),
	} {
		if _, err := c.Name(t.Context()); err == nil {
			t.Errorf("%s: named", name)
		}
	}
	if c := New("192.0.2.1", nil); c.base != "http://192.0.2.1:8060" {
		t.Errorf("without a port: %s", c.base)
	}
}

// TestPressRefused: a key the Roku answers with 403 is control by the
// network turned off, another status is refused, and a Roku gone cannot be
// reached.
func TestPressRefused(t *testing.T) {
	var status atomic.Int32
	status.Store(http.StatusForbidden)
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { w.WriteHeader(int(status.Load())) }))
	defer srv.Close()
	c := New(srv.Listener.Addr().String(), nil)
	if err := c.Type(t.Context(), "a"); !errors.Is(err, ErrOff) {
		t.Errorf("403: %v", err)
	}
	status.Store(http.StatusServiceUnavailable)
	if err := c.Type(t.Context(), "a"); err == nil || !strings.Contains(err.Error(), "503") {
		t.Errorf("503: %v", err)
	}
	srv.Close()
	if err := c.Type(t.Context(), "a"); err == nil || !strings.Contains(err.Error(), "cannot reach") {
		t.Errorf("gone: %v", err)
	}
}
