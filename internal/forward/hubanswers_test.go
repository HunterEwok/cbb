// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package forward

import (
	"context"
	"crypto/rand"
	"crypto/rsa"
	"crypto/tls"
	"crypto/x509"
	"errors"
	"math/big"
	"net/netip"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/blind"
)

// fakeForwarder accepts one registration over TLS with the registration
// protocol and plays serve on it.
func fakeForwarder(t *testing.T, serve func(c *tls.Conn)) Link {
	t.Helper()
	_, cert := newServerKey(t)
	ln, err := tls.Listen("tcp", "127.0.0.1:0", &tls.Config{MinVersion: tls.VersionTLS13, Certificates: []tls.Certificate{cert}, NextProtos: []string{Protocol}})
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = ln.Close() })
	go func() {
		c, err := ln.Accept()
		if err != nil {
			return
		}
		defer func() { _ = c.Close() }()
		tc := c.(*tls.Conn)
		if tc.Handshake() == nil {
			serve(tc)
		}
	}()
	leaf, err := x509.ParseCertificate(cert.Certificate[0])
	if err != nil {
		t.Fatal(err)
	}
	return Link{Endpoint: netip.MustParseAddrPort(ln.Addr().String()), Pin: Pin(leaf)}
}

// TestHubForwarderAnswers: the hub gives up its registration, and says
// why, when the forwarder refuses it (forward/error) before or after the
// challenge, sends another message than its challenge, a challenge that is
// no X25519 key or one of low order, closes the connection, or registers
// it without the hellos' mask; with no credential or no certificate of its
// own it does not register at all.
func TestHubForwarderAnswers(t *testing.T) {
	_, hubCert := newServerKey(t)
	var key [32]byte
	if _, err := rand.Read(key[:]); err != nil {
		t.Fatal(err)
	}
	read := func(c *tls.Conn) { _, _, _, _ = blind.ReadFrame(c, 1<<20) }
	challenge := func(c *tls.Conn) {
		var e [32]byte
		if _, err := rand.Read(e[:]); err != nil {
			t.Error(err)
		}
		e[0] &= 248 // a clamped X25519 key: not of low order
		_, _ = c.Write(msgChallenge(e[:]))
	}
	cases := []struct {
		name  string
		serve func(c *tls.Conn)
		want  string
	}{
		{"refused at once", func(c *tls.Conn) { _, _ = c.Write(msgError("closed to new groups")) }, "refused the registration: closed to new groups"},
		{"another message", func(c *tls.Conn) { _, _ = c.Write(msgSeen(netip.MustParseAddrPort("192.0.2.1:1"))) }, "not its challenge"},
		{"a short challenge", func(c *tls.Conn) { _, _ = c.Write(msgChallenge(make([]byte, 31))) }, "a bad challenge"},
		{"a challenge of low order", func(c *tls.Conn) { _, _ = c.Write(msgChallenge(make([]byte, 32))) }, "a bad challenge"},
		{"closed", func(c *tls.Conn) { _ = c.Close() }, "registering with the forwarder"},
		{"refused after the challenge", func(c *tls.Conn) {
			challenge(c)
			read(c)
			_, _ = c.Write(msgError("the group is refused"))
		}, "refused the registration: the group is refused"},
		{"no mask", func(c *tls.Conn) {
			challenge(c)
			read(c)
			_, _ = c.Write(msgRegistered(1, nil, nil))
		}, "no key for the hellos' mask"},
		{"closed after the challenge", func(c *tls.Conn) {
			challenge(c)
			read(c)
		}, "registering with the forwarder"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			cfg := HubConfig{
				Link:        fakeForwarder(t, c.serve),
				Key:         key,
				Credentials: func() [][]byte { return [][]byte{{0}} },
				HubCert:     func() (tls.Certificate, error) { return hubCert, nil },
				Allowed:     func(netip.Addr) bool { return true },
			}
			err := registerOnce(t.Context(), cfg, func(Report) {})
			if err == nil || !strings.Contains(err.Error(), c.want) {
				t.Fatalf("got %v, want an error saying %q", err, c.want)
			}
		})
	}
	none := HubConfig{Link: Link{Endpoint: netip.MustParseAddrPort("127.0.0.1:9")}, HubCert: func() (tls.Certificate, error) { return hubCert, nil },
		Credentials: func() [][]byte { return nil }}
	if err := registerOnce(context.Background(), none, func(Report) {}); !errors.Is(err, ErrNotListed) {
		t.Errorf("no credential: %v", err)
	}
	noCert := none
	noCert.Credentials = func() [][]byte { return [][]byte{{0}} }
	noCert.HubCert = func() (tls.Certificate, error) { return tls.Certificate{}, errors.New("no certificate yet") }
	if err := registerOnce(context.Background(), noCert, func(Report) {}); err == nil || !strings.Contains(err.Error(), "no certificate yet") {
		t.Errorf("no certificate: %v", err)
	}
}

// TestServerKeyOf: a hub shows the certificate of its P-256 server key
// alone (docs/protocol.md, forward/register): none, two, a CA's or one of
// another kind of key is refused.
func TestServerKeyOf(t *testing.T) {
	_, c := newServerKey(t)
	leaf, err := x509.ParseCertificate(c.Certificate[0])
	if err != nil {
		t.Fatal(err)
	}
	if _, err := serverKeyOf([]*x509.Certificate{leaf}); err != nil {
		t.Fatal(err)
	}
	ca := *leaf
	ca.IsCA = true
	rsaKey, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		t.Fatal(err)
	}
	tmpl := &x509.Certificate{SerialNumber: big.NewInt(1), NotBefore: time.Unix(0, 0), NotAfter: time.Unix(1<<31, 0)}
	der, err := x509.CreateCertificate(rand.Reader, tmpl, tmpl, rsaKey.Public(), rsaKey)
	if err != nil {
		t.Fatal(err)
	}
	rsaCert, err := x509.ParseCertificate(der)
	if err != nil {
		t.Fatal(err)
	}
	for name, certs := range map[string][]*x509.Certificate{
		"none":       nil,
		"two":        {leaf, leaf},
		"a CA's":     {&ca},
		"an RSA key": {rsaCert},
	} {
		if _, err := serverKeyOf(certs); err == nil {
			t.Errorf("%s: taken", name)
		}
	}
}

// TestRegistrationBrokenFrame: a registration that breaks the format after
// the challenge is refused, and the hub told why.
func TestRegistrationBrokenFrame(t *testing.T) {
	f, pin := startForwarderWith(t, Config{})
	_, cert := newServerKey(t)
	tc, err := tls.Dial("tcp", f.Addr().String(), TLSVerifiedByPin(cert, Protocol, "forwarder", pin))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = tc.Close() }()
	if ty, _, _, err := blind.ReadFrame(tc, maxSetup); err != nil || ty != tChallenge {
		t.Fatalf("the first message: %d, %v", ty, err)
	}
	if _, err := tc.Write(msgSeen(netip.MustParseAddrPort("192.0.2.1:1"))); err != nil {
		t.Fatal(err)
	}
	a, err := readAnswerFrom(tc)
	if err != nil || !strings.Contains(a.Error, "breaks the format") {
		t.Fatalf("answer %+v, %v", a, err)
	}
	// A client that does not speak the registration protocol gets no
	// registration.
	other, err := tls.Dial("tcp", f.Addr().String(), &tls.Config{MinVersion: tls.VersionTLS13, Certificates: []tls.Certificate{cert}, NextProtos: []string{"h2"}, InsecureSkipVerify: true})
	if err == nil {
		_, _, _, err = blind.ReadFrame(other, maxSetup)
		_ = other.Close()
	}
	if err == nil {
		t.Error("a client of another protocol got a challenge")
	}
}
