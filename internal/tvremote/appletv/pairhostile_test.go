// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package appletv

import (
	"context"
	"crypto/ed25519"
	"crypto/rand"
	"net"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/tvremote/appletv/wire"
)

// hostileTV answers pair-setup (HAP, as the Companion protocol carries it)
// as a real TV does, but for the step that mode breaks.
func hostileTV(t *testing.T, pin, mode string) string {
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
		answer := func(m map[string]any) { _ = c.WriteOPACK(wire.FramePSNext, m) }
		tlv := func(items ...wire.TLVItem) map[string]any { return map[string]any{"_pd": wire.TLV(items).Encode()} }
		var srp *wire.SRPServer
		var key []byte
		for {
			_, m, err := c.ReadOPACK()
			if err != nil {
				return
			}
			pd, _ := m["_pd"].([]byte)
			req, err := wire.DecodeTLV(pd)
			if err != nil {
				return
			}
			switch string(req[wire.TLVState]) {
			case "\x01":
				if srp, err = wire.NewSRPServer(pin); err != nil {
					return
				}
				switch mode {
				case "hangs up":
					return
				case "no data":
					answer(map[string]any{"x": int64(1)})
					continue
				case "broken data":
					answer(map[string]any{"_pd": []byte{wire.TLVState, 5, 1}})
					continue
				case "no salt":
					answer(tlv(wire.TLVItem{Type: wire.TLVState, Value: []byte{2}}, wire.TLVItem{Type: wire.TLVPublicKey, Value: srp.Public()}))
					continue
				case "another frame first":
					_ = c.WriteOPACK(wire.FrameEOPACK, map[string]any{"_i": "_systemInfo"})
				}
				answer(tlv(wire.TLVItem{Type: wire.TLVState, Value: []byte{2}},
					wire.TLVItem{Type: wire.TLVSalt, Value: srp.Salt},
					wire.TLVItem{Type: wire.TLVPublicKey, Value: srp.Public()}))
			case "\x03":
				m2, k, err := srp.Verify(req[wire.TLVPublicKey], req[wire.TLVProof])
				if err != nil {
					return
				}
				key = k
				if mode == "wrong proof" {
					m2[0] ^= 1
				}
				answer(tlv(wire.TLVItem{Type: wire.TLVState, Value: []byte{4}}, wire.TLVItem{Type: wire.TLVProof, Value: m2}))
			case "\x05":
				sk := wire.Key(key, "Pair-Setup-Encrypt-Salt", "Pair-Setup-Encrypt-Info")
				pub, priv, err := ed25519.GenerateKey(rand.Reader)
				if err != nil {
					return
				}
				id := []byte("TV")
				ax := wire.Key(key, "Pair-Setup-Accessory-Sign-Salt", "Pair-Setup-Accessory-Sign-Info")
				sig := ed25519.Sign(priv, append(append(append([]byte{}, ax...), id...), pub...))
				items := wire.TLV{{Type: wire.TLVID, Value: id}, {Type: wire.TLVPublicKey, Value: pub}, {Type: wire.TLVSignature, Value: sig}}
				switch mode {
				case "no M6":
					return
				case "M6 not sealed":
					answer(tlv(wire.TLVItem{Type: wire.TLVState, Value: []byte{6}}))
					continue
				case "M6 sealed with another key":
					sk = make([]byte, 32)
				case "M6 without an ID":
					items = items[1:]
				case "M6 with a short key":
					items[1].Value = pub[:16]
				case "M6 signed wrongly":
					items[2].Value = ed25519.Sign(priv, []byte("other"))
				}
				sealed, err := wire.Seal(sk, "PS-Msg06", items.Encode())
				if err != nil {
					return
				}
				answer(tlv(wire.TLVItem{Type: wire.TLVState, Value: []byte{6}}, wire.TLVItem{Type: wire.TLVEncrypted, Value: sealed}))
			}
		}
	}()
	return l.Addr().String()
}

// Pair-setup takes the TV's answers only as HAP has them (salt and key,
// then the SRP proof, then its long-term key, sealed and signed); a TV
// that breaks a step, or something between that answers for it, ends
// the pairing with no credentials.
func TestPairWithAHostileTV(t *testing.T) {
	ctx := context.Background()
	const pin = "1234"
	for mode, want := range map[string]string{
		"hangs up":    "EOF",
		"no data":     "has no data",
		"broken data": "TLV",
		"no salt":     "lacks item 0x2",
	} {
		if _, err := Pair(ctx, hostileTV(t, pin, mode), "CBB test"); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%s: %v, want %q", mode, err, want)
		}
	}
	for mode, want := range map[string]string{
		"another frame first":        "",
		"wrong proof":                "SRP proof does not match",
		"no M6":                      "EOF",
		"M6 not sealed":              "lacks item 0x5",
		"M6 sealed with another key": "does not decrypt",
		"M6 without an ID":           "lacks item 0x1",
		"M6 with a short key":        "has 16 bytes",
		"M6 signed wrongly":          "does not verify",
	} {
		p, err := Pair(ctx, hostileTV(t, pin, mode), "CBB test")
		if err != nil {
			t.Fatalf("%s: %v", mode, err)
		}
		cr, err := p.Finish(pin)
		if want == "" {
			if err != nil || len(cr.TVKey) != ed25519.PublicKeySize || string(cr.TV) != "TV" {
				t.Errorf("%s: %+v %v", mode, cr, err)
			}
			continue
		}
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%s: %v, want %q", mode, err, want)
		}
	}
	if _, err := Pair(ctx, "127.0.0.1:1", "CBB test"); err == nil || !strings.Contains(err.Error(), "cannot reach") {
		t.Errorf("no TV: %v", err)
	}
}
