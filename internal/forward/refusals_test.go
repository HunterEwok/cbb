// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package forward

import (
	"crypto/ecdh"
	"crypto/rand"
	"encoding/json"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/tunnel"
	"github.com/HunterEwok/cbb/internal/vless"
)

// TestRegistrationRefusals: a hub's registration is refused, and says why
// (docs/protocol.md, forward/error), when its WireGuard key is of the
// wrong length or of low order, when its AmneziaWG settings are ones the
// forwarder cannot route by, and when the VLESS user it asks for is no
// UUID or the registrations' own; the group is not registered.
func TestRegistrationRefusals(t *testing.T) {
	path, err := tunnel.NewVLESSPath()
	if err != nil {
		t.Fatal(err)
	}
	f, pin := startForwarderWith(t, Config{VLESS: &VLESSConfig{Listen: "127.0.0.1:0",
		XHTTP: &XHTTPConfig{Host: "cbb.example.org", Port: 443, Path: path}}})
	cert, tag, g := member(t)
	k, err := ecdh.X25519().GenerateKey(rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	auth := func(edit func(*register)) hubAuth {
		a := g.auth(t)
		a.edit = edit
		return a
	}
	for _, c := range []struct {
		name, why string
		key       []byte
		edit      func(*register)
	}{
		{"a key of 31 bytes", "breaks the format", k.PublicKey().Bytes()[:31], nil},
		{"a key of low order", "not an X25519 key", make([]byte, 32), nil},
		{"settings it cannot route by", "obfuscation settings are not usable", k.PublicKey().Bytes(), func(r *register) {
			// Header ranges that overlap (AmneziaWG's H1 to H4 are apart).
			var o tunnel.Obfuscation
			if err := json.Unmarshal([]byte(`{"jc":4,"jmin":50,"jmax":200,"s1":20,"s2":30,"s3":20,"s4":20,"h1":"100-200","h2":"150-400","h3":"500-600","h4":"700-800","header_protection_key":"BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQU="}`), &o); err != nil {
				t.Fatal(err)
			}
			r.Obfuscation = &o
		}},
		{"the registrations' VLESS user", "VLESS user ID is not usable", k.PublicKey().Bytes(), func(r *register) {
			r.VLESS = vless.RegistrationID
		}},
	} {
		if a := rawRegister(t, f, pin, cert, c.key, k, auth(c.edit)); !strings.Contains(a.Error, c.why) {
			t.Errorf("%s: %+v, want a refusal for %q", c.name, a, c.why)
		}
		if f.registered(tag) {
			t.Fatalf("%s: the group is registered", c.name)
		}
	}
}

// TestListenRefusesVLESS: VLESS without the web server in front, with a
// site name that is none, without the web server's port or on an address
// it cannot take stops the forwarder from starting (VLESSConfig); one on
// every address passes VLESS's packets to its UDP port over the loopback.
func TestListenRefusesVLESS(t *testing.T) {
	cert, err := LoadCert(filepath.Join(t.TempDir(), "forward.pem"))
	if err != nil {
		t.Fatal(err)
	}
	path, err := tunnel.NewVLESSPath()
	if err != nil {
		t.Fatal(err)
	}
	for name, v := range map[string]*VLESSConfig{
		"no web server":   {Listen: "127.0.0.1:0"},
		"not a site name": {Listen: "127.0.0.1:0", XHTTP: &XHTTPConfig{Host: "not a name", Port: 443, Path: path}},
		"no port":         {Listen: "127.0.0.1:0", XHTTP: &XHTTPConfig{Host: "cbb.example.org", Path: path}},
		"bad address":     {Listen: "nohost", XHTTP: &XHTTPConfig{Host: "cbb.example.org", Port: 443, Path: path}},
	} {
		if f, err := Listen(Config{Listen: "127.0.0.1:0", Cert: cert, VLESS: v}); err == nil {
			_ = f.Close()
			t.Errorf("%s: started", name)
		}
	}
	f, err := Listen(Config{Listen: "0.0.0.0:0", Cert: cert, VLESS: &VLESSConfig{Listen: "127.0.0.1:0",
		XHTTP: &XHTTPConfig{Host: "cbb.example.org", Port: 443, Path: path}}})
	if err != nil {
		t.Fatal(err)
	}
	_ = f.Close()
}
