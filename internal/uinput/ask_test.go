// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package uinput

import (
	"bufio"
	"context"
	"errors"
	"fmt"
	"net"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/connector"
	"github.com/HunterEwok/cbb/internal/control"
)

// answering is a keys helper that answers each request with line.
func answering(t *testing.T, line string) string {
	t.Helper()
	sock := filepath.Join(t.TempDir(), "keys")
	ln, err := net.Listen("unix", sock)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = ln.Close() })
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			if _, err := bufio.NewReader(c).ReadString('\n'); err == nil && line != "" {
				_, _ = fmt.Fprint(c, line)
			}
			_ = c.Close()
		}
	}()
	return sock
}

// TestAsk: the helper's answer, "ok", "refused" with why, or "error" with
// what failed, is what Ask gives; another answer, none, or no helper is an
// error.
func TestAsk(t *testing.T) {
	ctx := t.Context()
	if err := Ask(ctx, answering(t, "ok\n"), "paste", "g"); err != nil {
		t.Errorf("ok: %v", err)
	}
	var ref *connector.Refusal
	if err := Ask(ctx, answering(t, "refused the session is locked\n"), "paste", "g"); !errors.As(err, &ref) || ref.Reason != "the session is locked" {
		t.Errorf("refused: %v", err)
	}
	err := Ask(ctx, answering(t, "error no keyboard\n"), "enter", "g")
	if err == nil || errors.As(err, &ref) || !strings.Contains(err.Error(), "no keyboard") {
		t.Errorf("error: %v", err)
	}
	if err := Ask(ctx, answering(t, "maybe\n"), "paste", "g"); err == nil || !strings.Contains(err.Error(), `answered "maybe\n"`) {
		t.Errorf("another answer: %v", err)
	}
	if err := Ask(ctx, answering(t, ""), "paste", "g"); err == nil || !strings.Contains(err.Error(), "did not answer") {
		t.Errorf("no answer: %v", err)
	}
	if err := Ask(ctx, filepath.Join(t.TempDir(), "none"), "paste", "g"); err == nil {
		t.Error("asked a helper that is not there")
	}
}

// TestAskService: the helper asks the service, on its control socket,
// with the request, the user and the grant (control.OpKeys); the service's
// refusal is why the keys are not pressed, and with no service they are
// not pressed either.
func TestAskService(t *testing.T) {
	sock := filepath.Join(t.TempDir(), "control.sock")
	t.Setenv("CBB_SOCKET", sock)
	ln, err := net.Listen("unix", sock)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = ln.Close() }()
	got := make(chan control.Header, 2)
	go func() {
		for _, refusal := range []string{"", "no paste was handed under this grant"} {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			m, err := control.NewReader(c).Read()
			if err == nil {
				got <- m.Header
				_ = control.Write(c, &control.Message{Header: control.Header{Op: control.OpReply, Error: refusal}})
			}
			_ = c.Close()
		}
	}()
	const uid = 1000 // the service's answer, not the helper, checks the user
	if why := AskService(uid, "paste", "grant-1"); why != "" {
		t.Errorf("a handed paste: %q", why)
	}
	h := <-got
	if h.Op != control.OpKeys || h.Name != "paste" || h.Value != "1000" || h.Keys != "grant-1" {
		t.Errorf("asked %+v", h)
	}
	if why := AskService(uid, "enter", "grant-2"); why != "no paste was handed under this grant" {
		t.Errorf("a refused paste: %q", why)
	}
	<-got

	// A helper left to its own checks asks the service, which is gone now.
	_ = ln.Close()
	p := &pressed{}
	hs := filepath.Join(t.TempDir(), "keys")
	hl, err := net.ListenUnix("unix", &net.UnixAddr{Name: hs, Net: "unix"})
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithCancel(t.Context())
	defer cancel()
	go func() { _ = (&Helper{Keys: p, Logf: t.Logf}).Serve(ctx, hl) }()
	var ref *connector.Refusal
	if err := Ask(ctx, hs, "paste", "grant-3"); !errors.As(err, &ref) || !strings.Contains(ref.Reason, "cannot reach the service") {
		t.Errorf("with no service: %v", err)
	}
	if p.n.Load() != 0 {
		t.Error("pressed keys with no service")
	}
}
