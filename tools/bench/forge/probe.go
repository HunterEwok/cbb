// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/tls"
	"crypto/x509"
	"crypto/x509/pkix"
	"errors"
	"fmt"
	"io"
	"math/big"
	"net"
	"os"
	"strings"
	"time"
)

// What a stranger on the network learns (D10, S21): forge tls-peek:HOST:PORT
// connects to a device as those of its group do, sends 96 random bytes where
// they prove that they belong to it, and prints what it hears until the device
// ends the connection: the protocol ("speaks ..."), the certificate ("subject
// ...", "issuer ...", "dns ..." and "ip ..." lines), when it ended ("closed after
// ...") and what it said ("said N bytes ..."); or the handshake's error.
func probeCase(arg string) bool { return strings.HasPrefix(arg, "tls-peek:") }

func runProbe(arg string) error { return tlsPeek(strings.TrimPrefix(arg, "tls-peek:")) }

// insecurePeekConfig is the TLS of a stranger on the LAN, which speaks as the
// group's devices do and has no way to check who answers: it takes any
// certificate, since what a device hands a stranger is what S21 looks at. (The
// name tells CodeQL that skipping the check is the point here.)
func insecurePeekConfig(own tls.Certificate) *tls.Config {
	return &tls.Config{
		Certificates:       []tls.Certificate{own},
		InsecureSkipVerify: true,
		MinVersion:         tls.VersionTLS13,
		CurvePreferences:   []tls.CurveID{tls.X25519MLKEM768},
		NextProtos:         []string{"cbb/5"},
	}
}

// strangersCert is a certificate as a device makes one, for a new key.
func strangersCert() (tls.Certificate, error) {
	key, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		return tls.Certificate{}, err
	}
	now := time.Now()
	t := &x509.Certificate{SerialNumber: big.NewInt(1), Subject: pkix.Name{CommonName: "cbb"}, NotBefore: now.Add(-time.Hour), NotAfter: now.Add(time.Hour)}
	der, err := x509.CreateCertificate(rand.Reader, t, t, key.Public(), key)
	return tls.Certificate{Certificate: [][]byte{der}, PrivateKey: key}, err
}

func tlsPeek(host string) error {
	own, err := strangersCert()
	if err != nil {
		return err
	}
	d := &net.Dialer{Timeout: 5 * time.Second}
	c, err := tls.DialWithDialer(d, "tcp", host, insecurePeekConfig(own))
	if err != nil {
		fmt.Println("handshake:", err)
		return nil
	}
	defer func() { _ = c.Close() }()
	fmt.Println("speaks", c.ConnectionState().NegotiatedProtocol)
	for _, cert := range c.ConnectionState().PeerCertificates {
		fmt.Println("subject", cert.Subject.String())
		fmt.Println("issuer", cert.Issuer.String())
		for _, n := range cert.DNSNames {
			fmt.Println("dns", n)
		}
		for _, ip := range cert.IPAddresses {
			fmt.Println("ip", ip)
		}
	}
	// The first message: its length and three proofs.
	proofs := make([]byte, 4+96)
	_, _ = rand.Read(proofs[4:])
	proofs[3] = 96
	if _, err := c.Write(proofs); err != nil {
		return err
	}
	start := time.Now()
	_ = c.SetReadDeadline(start.Add(30 * time.Second))
	said, err := io.ReadAll(io.LimitReader(c, 1<<20))
	after := time.Since(start).Round(time.Second)
	if errors.Is(err, os.ErrDeadlineExceeded) {
		fmt.Println("open after", after)
	} else {
		fmt.Println("closed after", after, err)
	}
	fmt.Printf("said %d bytes %q\n", len(said), said)
	return nil
}
