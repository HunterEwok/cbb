// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package androidtv

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/x509"
	"crypto/x509/pkix"
	"encoding/pem"
	"math/big"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/tvremote/androidtv/wire"
)

// TestPoloCheck: an answer of the pairing protocol (Polo) counts only with
// status 200 and the part the step expects; any other status, as 400 for
// an error, is the TV's refusal, and with it the status.
func TestPoloCheck(t *testing.T) {
	parse := func(b wire.Builder) wire.Message {
		t.Helper()
		m, err := wire.Parse(b)
		if err != nil {
			t.Fatal(err)
		}
		return m
	}
	answer := func(status uint64) wire.Builder {
		return wire.New().Int(poloVersion, 2).Int(poloStatus, status).Sub(poloSecAck, wire.New().Bytes(1, []byte{1}))
	}
	if err := check(parse(answer(statusOK)), poloSecAck); err != nil {
		t.Errorf("an answer as expected: %v", err)
	}
	if err := check(parse(answer(400)), poloSecAck); err == nil || !strings.Contains(err.Error(), "status 400") {
		t.Errorf("status 400: %v", err)
	}
	if err := check(parse(answer(statusOK)), poloSecret); err == nil || !strings.Contains(err.Error(), "something else") {
		t.Errorf("another part: %v", err)
	}
}

// TestRemoteCertificate: the pairing needs the remote's certificate in
// PEM with an RSA key; anything else is refused.
func TestRemoteCertificate(t *testing.T) {
	ec, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	tmpl := &x509.Certificate{SerialNumber: big.NewInt(1), Subject: pkix.Name{CommonName: "remote"}, NotBefore: time.Unix(0, 0), NotAfter: time.Unix(1<<31, 0)}
	der, err := x509.CreateCertificate(rand.Reader, tmpl, tmpl, ec.Public(), ec)
	if err != nil {
		t.Fatal(err)
	}
	for name, p := range map[string][]byte{
		"not PEM":         []byte("no certificate"),
		"another block":   pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: der}),
		"a broken one":    pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: []byte{1, 2, 3}}),
		"an EC key's one": pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: der}),
	} {
		if _, err := publicKey(p); err == nil {
			t.Errorf("%s: read", name)
		}
	}
}
