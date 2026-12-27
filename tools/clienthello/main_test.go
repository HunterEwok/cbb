// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"crypto/tls"
	"encoding/binary"
	"encoding/json"
	"errors"
	"io"
	"net"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"golang.org/x/crypto/cryptobyte"
)

func u16s(values ...uint16) []byte {
	var b []byte
	for _, v := range values {
		b = binary.BigEndian.AppendUint16(b, v)
	}
	return b
}

func sized(b []byte) []byte {
	var out cryptobyte.Builder
	out.AddUint16LengthPrefixed(func(c *cryptobyte.Builder) { c.AddBytes(b) })
	return out.BytesOrPanic()
}

type extension struct {
	kind uint16
	body []byte
}

// message builds a hello of these suites and extensions.
func message(suites []uint16, extensions []extension) []byte {
	var list []byte
	for _, e := range extensions {
		list = append(append(list, u16s(e.kind)...), sized(e.body)...)
	}
	var out cryptobyte.Builder
	out.AddUint8(1)
	out.AddUint24LengthPrefixed(func(b *cryptobyte.Builder) {
		b.AddUint16(tls.VersionTLS12)
		b.AddBytes(bytes.Repeat([]byte{7}, 32))
		b.AddUint8LengthPrefixed(func(b *cryptobyte.Builder) { b.AddBytes(bytes.Repeat([]byte{8}, 32)) })
		b.AddBytes(sized(u16s(suites...)))
		b.AddBytes([]byte{1, 0})
		b.AddBytes(sized(list))
	})
	return out.BytesOrPanic()
}

// documented is the hello that JA4's own description takes as its example.
func documented(grease uint16) []byte {
	share := append(u16s(grease, 1), 0)
	share = append(append(share, u16s(0x001d, 32)...), make([]byte, 32)...)
	return message(
		[]uint16{grease, 0x1301, 0x1302, 0x1303, 0xc02b, 0xc02f, 0xc02c, 0xc030, 0xcca9, 0xcca8, 0xc013, 0xc014, 0x009c, 0x009d, 0x002f, 0x0035},
		[]extension{
			{grease, nil},
			{0x001b, []byte{2, 0, 2}},
			{0x0000, sized(append([]byte{0}, sized([]byte("example.test"))...))},
			{0x0033, sized(share)},
			{0x0010, sized([]byte("\x02h2\x08http/1.1"))},
			{0x4469, []byte{0, 3, 2, 'h', '2'}},
			{0x0017, nil},
			{0x002d, []byte{1, 1}},
			{0x000d, sized(u16s(0x0403, 0x0804, 0x0401, 0x0503, 0x0805, 0x0501, 0x0806, 0x0601))},
			{0x0005, []byte{1, 0, 0, 0, 0}},
			{0x0023, nil},
			{0x0012, nil},
			{0x002b, append([]byte{6}, u16s(grease, 0x0304, 0x0303)...)},
			{0xff01, []byte{0}},
			{0x000b, []byte{1, 0}},
			{0x000a, sized(u16s(grease, 0x001d, 0x0017, 0x0018))},
			{0x0015, make([]byte, 8)},
		})
}

func TestJA4OfItsDescription(t *testing.T) {
	got, err := parse(documented(0x1a1a))
	if err != nil {
		t.Fatal(err)
	}
	if want := "t13d1516h2_8daaf6152771_e5627efa2ab1"; got.JA4 != want {
		t.Errorf("JA4 %s, want %s", got.JA4, want)
	}
}

func TestDifferences(t *testing.T) {
	one, err := parse(documented(0x1a1a))
	if err != nil {
		t.Fatal(err)
	}
	other, err := parse(documented(0xfafa))
	if err != nil {
		t.Fatal(err)
	}
	if d := differences(&one.Hello, &other.Hello); len(d) > 0 {
		t.Errorf("another number of GREASE is a difference: %v", d)
	}
	other.Extensions["9999"] = []string{"00"}
	delete(other.Extensions, "0017")
	other.Extensions["0010"] = []string{"http/1.1"}
	d := strings.Join(differences(&one.Hello, &other.Hello), "\n")
	for _, want := range []string{"extension 9999: new", "extension 0017: gone", "extension 0010: [http/1.1], was [h2 http/1.1]"} {
		if !strings.Contains(d, want) {
			t.Errorf("no %q in:\n%s", want, d)
		}
	}
}

func TestACutHelloIsAnError(t *testing.T) {
	whole := documented(0x1a1a)
	for n := range whole {
		if _, err := parse(whole[:n]); err == nil {
			t.Fatalf("%d bytes of %d are a hello", n, len(whole))
		}
	}
}

// TestHellosOfAClient takes both hellos of Go's own client.
func TestHellosOfAClient(t *testing.T) {
	client, server := net.Pipe()
	done := make(chan error, 1)
	go func() {
		c := tls.Client(client, &tls.Config{
			ServerName: host, NextProtos: []string{"h2"}, MinVersion: tls.VersionTLS13,
			CurvePreferences: []tls.CurveID{tls.X25519MLKEM768, tls.CurveP384},
		})
		done <- c.Handshake()
	}()
	first, second, err := hellos(server)
	if err != nil {
		t.Fatalf("%v; the client: %v", err, <-done)
	}
	_ = server.Close()
	if <-done == nil {
		t.Error("the handshake ended without a server")
	}
	if !strings.HasPrefix(first.JA4, "t13d") || !strings.Contains(first.JA4, "h2_") {
		t.Errorf("JA4 %s", first.JA4)
	}
	if d := retryDifferences(first, second, retryGroup); len(d) > 0 {
		t.Errorf("the second hello: %v", d)
	}
	if d := retryDifferences(second, first, retryGroup); len(d) == 0 {
		t.Error("the first hello's key shares pass for the second's")
	}
}

func TestReadHelloRefusesOtherRecords(t *testing.T) {
	for name, record := range map[string][]byte{
		"an alert":         {alert, 3, 3, 0, 2, 2, 40},
		"no TLS":           []byte("GET / HTTP/1.1\r\n\r\n"),
		"two messages":     {handshake, 3, 3, 0, 5, 1, 0, 0, 0, 1},
		"too long a hello": {handshake, 3, 3, 0, 4, 1, 0xff, 0, 0},
		"a cut record":     {handshake, 3, 3, 0, 9, 1},
	} {
		if msg, err := readHello(bytes.NewReader(record)); err == nil {
			t.Errorf("%s: %x", name, msg)
		}
	}
	if _, err := readHello(bytes.NewReader(nil)); !errors.Is(err, io.EOF) {
		t.Errorf("nothing: %v", err)
	}
}

// TestTheReference checks that the file in the core is one that this program
// reads whole.
func TestTheReference(t *testing.T) {
	b, err := os.ReadFile(filepath.Join("..", "..", filepath.FromSlash(reference)))
	if err != nil {
		t.Fatal(err)
	}
	d := json.NewDecoder(bytes.NewReader(b))
	d.DisallowUnknownFields()
	var want taken
	if err := d.Decode(&want); err != nil {
		t.Fatal(err)
	}
	if want.Hello == nil || want.Hello.JA4 == "" || want.Browser == "" {
		t.Errorf("%s: %+v", reference, want)
	}
}

func TestUsage(t *testing.T) {
	for _, args := range [][]string{nil, {"other"}, {"compare", "-browser", "no-such-browser"}} {
		if err := run(args, io.Discard); err == nil {
			t.Errorf("run(%q) went on", args)
		}
	}
}
