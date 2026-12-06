// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package appletv

import (
	"context"
	"crypto/ecdh"
	"crypto/ed25519"
	"crypto/rand"
	"errors"
	"net"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/tvremote/appletv/wire"
)

// verifyingTV answers pair-verify as the TV of tvKey named "TV" does, but
// for the step that mode breaks, then refuses every request.
func verifyingTV(t *testing.T, tvKey ed25519.PrivateKey, mode string) string {
	t.Helper()
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = l.Close() })
	go func() {
		raw, err := l.Accept()
		if err != nil {
			return
		}
		c := wire.NewConn(raw)
		defer func() { _ = c.Close() }()
		answer := func(items ...wire.TLVItem) {
			_ = c.WriteOPACK(wire.FramePVNext, map[string]any{"_pd": wire.TLV(items).Encode()})
		}
		state := func(n byte) wire.TLVItem { return wire.TLVItem{Type: wire.TLVState, Value: []byte{n}} }
		var shared []byte
		for {
			typ, m, err := c.ReadOPACK()
			if err != nil {
				return
			}
			if typ == wire.FrameEOPACK {
				x, _ := wire.Int(m, "_x")
				_ = c.WriteOPACK(wire.FrameEOPACK, map[string]any{"_t": int64(msgResponse), "_x": x, "_em": "not now"})
				continue
			}
			pd, _ := m["_pd"].([]byte)
			req, err := wire.DecodeTLV(pd)
			if err != nil {
				return
			}
			switch string(req[wire.TLVState]) {
			case "\x01":
				if mode == "forgot the remote at once" {
					answer(state(2), wire.TLVItem{Type: wire.TLVError, Value: []byte{wire.TLVErrAuthentication}})
					continue
				}
				eph, err := ecdh.X25519().GenerateKey(rand.Reader)
				if err != nil {
					return
				}
				client, err := ecdh.X25519().NewPublicKey(req[wire.TLVPublicKey])
				if err != nil {
					return
				}
				if shared, err = eph.ECDH(client); err != nil {
					return
				}
				pub := eph.PublicKey().Bytes()
				id := []byte("TV")
				sk := wire.Key(shared, "Pair-Verify-Encrypt-Salt", "Pair-Verify-Encrypt-Info")
				items := wire.TLV{{Type: wire.TLVID, Value: id}, {Type: wire.TLVSignature, Value: ed25519.Sign(tvKey, cat(pub, id, req[wire.TLVPublicKey]))}}
				switch mode {
				case "not sealed":
					answer(state(2), wire.TLVItem{Type: wire.TLVPublicKey, Value: pub})
					continue
				case "a short key":
					pub = pub[:16]
				case "a key of low order":
					pub = make([]byte, 32)
				case "sealed with another key":
					sk = make([]byte, 32)
				case "no ID":
					items = items[1:]
				case "another TV":
					items[0].Value = []byte("Other TV")
				case "signed wrongly":
					items[1].Value = ed25519.Sign(tvKey, []byte("other"))
				}
				sealed, err := wire.Seal(sk, "PV-Msg02", items.Encode())
				if err != nil {
					return
				}
				answer(state(2), wire.TLVItem{Type: wire.TLVPublicKey, Value: pub}, wire.TLVItem{Type: wire.TLVEncrypted, Value: sealed})
			case "\x03":
				switch mode {
				case "forgot the remote":
					answer(state(4), wire.TLVItem{Type: wire.TLVError, Value: []byte{wire.TLVErrAuthentication}})
					continue
				case "hangs up":
					return
				}
				answer(state(4))
				if err := c.Encrypt(wire.Key(shared, "", "ServerEncrypt-main"), wire.Key(shared, "", "ClientEncrypt-main")); err != nil {
					return
				}
			}
		}
	}()
	return l.Addr().String()
}

// Pair-verify (docs/apps.md, the Apple TV) takes only the paired TV: its identifier
// and the key it showed at pair-setup. A TV that does not seal, that
// shows another identifier or a signature of another key, that forgot
// this remote or hangs up, is not the TV, and the remote goes no further;
// one that refuses the remote's introduction leaves no remote either.
func TestDialAHostileTV(t *testing.T) {
	ctx := context.Background()
	tvPub, tvKey, err := ed25519.GenerateKey(rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	cr := Credentials{ID: "REMOTE", Key: make([]byte, ed25519.SeedSize), TV: []byte("TV"), TVKey: tvPub}
	for mode, want := range map[string]string{
		"not sealed":                "lacks item 0x5",
		"a short key":               "verify key",
		"a key of low order":        "low order",
		"sealed with another key":   "does not decrypt",
		"no ID":                     "lacks item 0x1",
		"another TV":                "another Apple TV answers",
		"signed wrongly":            "signature does not verify",
		"forgot the remote":         ErrNotPaired.Error(),
		"forgot the remote at once": ErrNotPaired.Error(),
		"hangs up":                  "EOF",
		"refuses the remote":        "refused _systemInfo",
	} {
		r, err := Dial(ctx, verifyingTV(t, tvKey, mode), cr, "deck")
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%s: %v, want %q", mode, err, want)
		}
		if r != nil {
			t.Errorf("%s: a remote", mode)
		}
		if strings.HasPrefix(mode, "forgot") && !errors.Is(err, ErrNotPaired) {
			t.Errorf("a TV that forgot the remote: %v", err)
		}
	}
}
