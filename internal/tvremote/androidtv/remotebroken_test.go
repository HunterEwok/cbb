// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package androidtv

import (
	"crypto/tls"
	"net"
	"testing"

	"google.golang.org/protobuf/encoding/protowire"

	"github.com/HunterEwok/cbb/internal/tvremote/androidtv/wire"
)

// What a TV says out of shape ends the remote with the reason, never with
// an answer to half a message; text does not go to a TV that is gone.
func TestRemoteRefusesBrokenMessages(t *testing.T) {
	here, there := net.Pipe()
	defer func() { _ = here.Close() }()
	r := &Remote{conn: tls.Client(here, &tls.Config{ServerName: "tv"}), started: make(chan struct{}), done: make(chan struct{}), focus: make(chan struct{})}
	broken := string([]byte{0x80}) // no message
	inside := func(num protowire.Number, body string) wire.Builder { return wire.New().Str(num, body) }
	for name, m := range map[string]wire.Builder{
		"a ping":                  inside(rmPingReq, broken),
		"a text field":            inside(rmImeBatch, broken),
		"a keyboard":              inside(rmImeShow, broken),
		"a keyboard's text field": inside(rmImeShow, string(wire.New().Str(2, broken))),
		"a message":               wire.Builder(broken),
	} {
		if err := r.handle(m, func() { t.Errorf("%s started the remote", name) }); err == nil {
			t.Errorf("%s that is broken was taken", name)
		}
	}
	if r.focused {
		t.Error("a broken message opened a text field")
	}
	_ = there.Close()
	r.focused = true
	for _, text := range []string{"hello", "\n"} {
		if err := r.Type(text); err == nil {
			t.Errorf("%q went to a TV that is gone", text)
		}
	}
}
