// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package appletv

import (
	"context"
	"errors"
	"net"
	"reflect"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/tvremote/appletv/wire"
)

// TestCall: a request's answer is the response with its _x (pyatv's
// Companion messages: _t 1 an event, 2 a request, 3 a response); the
// events and other frames the TV sends meanwhile are passed over, and a
// response with _em is the TV's refusal.
func TestCall(t *testing.T) {
	a, b := net.Pipe()
	t.Cleanup(func() { _ = a.Close(); _ = b.Close() })
	r := &Remote{conn: wire.NewConn(a)}
	tv := wire.NewConn(b)
	go func() {
		for i := 0; ; i++ {
			_, m, err := tv.ReadOPACK()
			if err != nil {
				return
			}
			if i == 2 {
				_ = b.Close() // the TV goes away before it answers
				return
			}
			x, _ := wire.Int(m, "_x")
			_ = tv.WriteFrame(wire.FrameUOPACK, []byte{0xe0})
			_ = tv.WriteOPACK(wire.FrameEOPACK, map[string]any{"_i": "_tiStarted", "_t": int64(1), "_c": map[string]any{}})
			_ = tv.WriteOPACK(wire.FrameEOPACK, map[string]any{"_t": int64(3), "_x": x + 100, "_c": map[string]any{"stale": true}})
			if i == 0 {
				_ = tv.WriteOPACK(wire.FrameEOPACK, map[string]any{"_t": int64(3), "_x": x, "_em": "no"})
				continue
			}
			_ = tv.WriteOPACK(wire.FrameEOPACK, map[string]any{"_t": int64(3), "_x": x, "_c": map[string]any{"ok": true}})
		}
	}()
	if _, err := r.Call("_tiStart", map[string]any{}); err == nil || !strings.Contains(err.Error(), "refused _tiStart") {
		t.Errorf("a refusal: %v", err)
	}
	c, err := r.Call("_tiStart", map[string]any{})
	if err != nil || !reflect.DeepEqual(c, map[string]any{"ok": true}) {
		t.Errorf("the answer: %v, %v", c, err)
	}
	if _, err := r.Call("_tiStop", map[string]any{}); err == nil || !strings.HasPrefix(err.Error(), "_tiStop: ") {
		t.Errorf("a TV gone: %v", err)
	}
}

// TestDialRefuses: credentials of the wrong size are no pairing, and a
// TV that is not there or outside the home network is not dialed.
func TestDialRefuses(t *testing.T) {
	ctx := context.Background()
	if _, err := Dial(ctx, "127.0.0.1:1", Credentials{}, "deck"); !errors.Is(err, ErrNotPaired) {
		t.Errorf("no credentials: %v", err)
	}
	cr := Credentials{Key: make([]byte, 32), TVKey: make([]byte, 32)}
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	addr := l.Addr().String()
	_ = l.Close()
	if _, err := Dial(ctx, addr, cr, "deck"); err == nil {
		t.Error("a TV that is not there was dialed")
	}
	if _, err := Dial(ctx, "8.8.8.8:49153", cr, "deck"); err == nil {
		t.Error("a TV outside the home network was dialed")
	}
}
