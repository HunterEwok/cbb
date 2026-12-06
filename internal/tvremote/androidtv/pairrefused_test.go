// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package androidtv

import (
	"bufio"
	"context"
	"crypto"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/tls"
	"crypto/x509"
	"errors"
	"math/big"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protowire"

	"github.com/HunterEwok/cbb/internal/tvremote/androidtv/wire"
)

// scriptedTV is a pairing port that answers each message of the remote
// with the next of answers; a nil answer hangs up.
func scriptedTV(t *testing.T, key crypto.Signer, answers ...wire.Builder) string {
	t.Helper()
	tmpl := &x509.Certificate{SerialNumber: big.NewInt(1), NotBefore: time.Now().Add(-time.Hour), NotAfter: time.Now().Add(time.Hour)}
	der, err := x509.CreateCertificate(rand.Reader, tmpl, tmpl, key.Public(), key)
	if err != nil {
		t.Fatal(err)
	}
	cfg := &tls.Config{Certificates: []tls.Certificate{{Certificate: [][]byte{der}, PrivateKey: key}}, ClientAuth: tls.RequireAnyClientCert}
	l, err := tls.Listen("tcp", "127.0.0.1:0", cfg)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = l.Close() })
	go func() {
		c, err := l.Accept()
		if err != nil {
			return
		}
		defer func() { _ = c.Close() }()
		r := bufio.NewReader(c)
		for _, a := range answers {
			if _, err := wire.Read(r); err != nil || a == nil {
				return
			}
			if err := wire.Write(c, a); err != nil {
				return
			}
		}
		_, _ = wire.Read(r)
	}()
	return l.Addr().String()
}

func answered(status uint64, part protowire.Number) wire.Builder {
	m := wire.New().Int(poloVersion, 2).Int(poloStatus, status)
	if part != 0 {
		m = m.Sub(part, wire.New())
	}
	return m
}

// The pairing (Polo) goes step by step: request, options, configuration;
// a TV that hangs up or refuses a step ends it there, and Finish needs
// the TV's certificate with an RSA key, the remote's own, and the TV's
// acknowledgement of the secret, a status 402 being a wrong code.
func TestPairRefused(t *testing.T) {
	client, err := NewClient("CBB test")
	if err != nil {
		t.Fatal(err)
	}
	rsaTV, err := NewClient("TV")
	if err != nil {
		t.Fatal(err)
	}
	tvKey, err := tls.X509KeyPair(rsaTV.CertPEM, rsaTV.KeyPEM)
	if err != nil {
		t.Fatal(err)
	}
	signer := tvKey.PrivateKey.(crypto.Signer)
	ctx := context.Background()
	steps := []wire.Builder{answered(statusOK, poloReqAck), answered(statusOK, poloOptions), answered(statusOK, poloConfAck)}
	for name, c := range map[string]struct {
		answers []wire.Builder
		want    string
	}{
		"hung up at the request":       {[]wire.Builder{nil}, "the TV's pairing"},
		"refused the options":          {[]wire.Builder{steps[0], answered(400, 0)}, "status 400"},
		"refused the configuration":    {[]wire.Builder{steps[0], steps[1], answered(400, 0)}, "status 400"},
		"answered the options wrongly": {[]wire.Builder{steps[0], answered(statusOK, poloConfAck)}, "something else"},
	} {
		if _, err := Pair(ctx, scriptedTV(t, signer, c.answers...), client, "CBB test"); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s: %v, want %q", name, err, c.want)
		}
	}
	if _, err := Pair(ctx, "127.0.0.1:1", client, "CBB test"); err == nil || !strings.Contains(err.Error(), "cannot reach the TV's pairing port") {
		t.Errorf("no TV: %v", err)
	}
	if _, err := Pair(ctx, "127.0.0.1:1", Client{CertPEM: []byte("x")}, "CBB test"); err == nil || !strings.Contains(err.Error(), "the remote's certificate") {
		t.Errorf("a broken client: %v", err)
	}

	// Finish with a code whose first byte checks the rest for this TV.
	code := func(t *testing.T) string {
		mine, err := publicKey(client.CertPEM)
		if err != nil {
			t.Fatal(err)
		}
		tv, err := publicKey(rsaTV.CertPEM)
		if err != nil {
			t.Fatal(err)
		}
		rest := []byte{0xab, 0xcd}
		return strings.ToUpper(string(hexByte(Secret(mine, tv, rest)[0])) + "ABCD")
	}
	finish := func(answers ...wire.Builder) error {
		p, err := Pair(ctx, scriptedTV(t, signer, append(append([]wire.Builder{}, steps...), answers...)...), client, "CBB test")
		if err != nil {
			t.Fatal(err)
		}
		_, err = p.Finish(code(t))
		return err
	}
	if err := finish(answered(statusBadKey, 0)); !errors.Is(err, ErrCode) {
		t.Errorf("status 402 to the secret: %v", err)
	}
	if err := finish(nil); err == nil || !strings.Contains(err.Error(), "the TV's pairing") {
		t.Errorf("hung up at the secret: %v", err)
	}
	if err := finish(answered(statusOK, poloSecAck)); err != nil {
		t.Errorf("the secret acknowledged: %v", err)
	}

	// A TV whose certificate has no RSA key cannot take the secret.
	ec, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	p, err := Pair(ctx, scriptedTV(t, ec, steps...), client, "CBB test")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := p.Finish("ABCDEF"); err == nil || !strings.Contains(err.Error(), "no RSA key") {
		t.Errorf("an EC TV: %v", err)
	}
	// Nor a remote whose own certificate is not PEM.
	p, err = Pair(ctx, scriptedTV(t, signer, steps...), client, "CBB test")
	if err != nil {
		t.Fatal(err)
	}
	p.client.CertPEM = []byte("x")
	if _, err := p.Finish("ABCDEF"); err == nil || !strings.Contains(err.Error(), "not PEM") {
		t.Errorf("a broken remote certificate: %v", err)
	}
}

func hexByte(b byte) []byte {
	const digits = "0123456789ABCDEF"
	return []byte{digits[b>>4], digits[b&15]}
}
