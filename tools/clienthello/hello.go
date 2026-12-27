// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"errors"
	"fmt"
	"slices"
	"sort"
	"strings"
)

// Hello is what a TLS client's first message says, without what changes from
// one connection to the next: random bytes and keys count by their length, a
// number of GREASE (RFC 8701) is "GREASE", and the extensions have no order.
type Hello struct {
	// JA4 is the fingerprint that FoxIO's JA4 gives the hello.
	JA4 string `json:"ja4"`
	// Version is the client_version, SessionID the length of the session ID.
	Version   string   `json:"version"`
	SessionID int      `json:"session_id"`
	Ciphers   []string `json:"ciphers"`
	// Compression is the list of compression methods.
	Compression string `json:"compression"`
	// First and Last are the first and the last extension: its type and body.
	First string `json:"first"`
	Last  string `json:"last"`
	// Extensions are the others by their type: the values of a list, or the
	// whole body as one value.
	Extensions map[string][]string `json:"extensions"`
}

// seen is a hello as it came: what Hello leaves out, to compare the two hellos
// of one connection.
type seen struct {
	Hello
	random, sessionID []byte
	order             []uint16
	bodies            map[uint16][]byte
	grease            []uint16
}

const grease = "GREASE"

// The extensions whose body has a form of its own here.
const (
	extServerName = 0x0000
	extGroups     = 0x000a
	extSignatures = 0x000d
	extALPN       = 0x0010
	extVersions   = 0x002b
	extKeyShare   = 0x0033
	extEncrypted  = 0xfe0d
)

var errShort = errors.New("the hello ends too early")

// reader reads the fields of a hello; its first error stays.
type reader struct {
	b   []byte
	err error
}

func (r *reader) take(n int) []byte {
	if r.err != nil || n > len(r.b) {
		r.err = errShort
		return nil
	}
	b := r.b[:n]
	r.b = r.b[n:]
	return b
}

func (r *reader) u8() int {
	b := r.take(1)
	if b == nil {
		return 0
	}
	return int(b[0])
}

func (r *reader) u16() uint16 {
	b := r.take(2)
	if b == nil {
		return 0
	}
	return binary.BigEndian.Uint16(b)
}

// list reads a list behind its length in one or two bytes.
func (r *reader) list(size int) *reader {
	n := 0
	if size == 1 {
		n = r.u8()
	} else {
		n = int(r.u16())
	}
	return &reader{b: r.take(n), err: r.err}
}

// done reports what went wrong, or that bytes are left.
func (r *reader) done() error {
	if r.err == nil && len(r.b) != 0 {
		return fmt.Errorf("%d bytes too many", len(r.b))
	}
	return r.err
}

func isGrease(v uint16) bool { return v>>8 == v&0xff && v&0x0f == 0x0a }

func name(v uint16) string {
	if isGrease(v) {
		return grease
	}
	return fmt.Sprintf("%04x", v)
}

// numbers reads a list of 16-bit numbers to its end.
func (s *seen) numbers(r *reader) ([]string, error) {
	var out []string
	for r.err == nil && len(r.b) > 0 {
		v := r.u16()
		if isGrease(v) {
			s.grease = append(s.grease, v)
		}
		out = append(out, name(v))
	}
	return out, r.err
}

// parse reads a ClientHello, a handshake message with its header.
func parse(msg []byte) (*seen, error) {
	r := &reader{b: msg}
	if kind := r.u8(); r.err == nil && kind != 1 {
		return nil, fmt.Errorf("a handshake message of type %d, not a client's hello", kind)
	}
	if size := r.u8()<<16 | int(r.u16()); r.err != nil || size != len(r.b) {
		return nil, errShort
	}
	s := &seen{bodies: map[uint16][]byte{}}
	s.Extensions = map[string][]string{}
	s.Version = fmt.Sprintf("%04x", r.u16())
	s.random = r.take(32)
	s.sessionID = r.list(1).b
	s.SessionID = len(s.sessionID)
	var err error
	if s.Ciphers, err = s.numbers(r.list(2)); err != nil {
		return nil, err
	}
	s.Compression = hex.EncodeToString(r.list(1).b)
	exts := r.list(2)
	if err := r.done(); err != nil {
		return nil, err
	}
	for exts.err == nil && len(exts.b) > 0 {
		kind := exts.u16()
		body := exts.list(2).b
		if _, twice := s.bodies[kind]; twice {
			return nil, fmt.Errorf("the extension %04x comes twice", kind)
		}
		s.order = append(s.order, kind)
		s.bodies[kind] = body
	}
	if exts.err != nil {
		return nil, exts.err
	}
	for i, kind := range s.order {
		body := s.bodies[kind]
		if isGrease(kind) {
			s.grease = append(s.grease, kind)
			text := grease + " " + hex.EncodeToString(body)
			switch i {
			case 0:
				s.First = text
			case len(s.order) - 1:
				s.Last = text
			default:
				return nil, fmt.Errorf("an extension of GREASE at place %d of %d", i+1, len(s.order))
			}
			continue
		}
		values, err := s.values(kind, body)
		if err != nil {
			return nil, fmt.Errorf("the extension %04x: %w", kind, err)
		}
		s.Extensions[name(kind)] = values
	}
	s.JA4 = s.ja4()
	return s, nil
}

// values gives the body of an extension without what changes.
func (s *seen) values(kind uint16, body []byte) ([]string, error) {
	r := &reader{b: body}
	switch kind {
	case extServerName:
		names := r.list(2)
		kind, host := names.u8(), names.list(2)
		if err := errors.Join(host.err, names.done(), r.done()); err != nil {
			return nil, err
		}
		return []string{fmt.Sprintf("a name of type %d", kind)}, nil
	case extGroups, extSignatures:
		return s.whole(r, r.list(2))
	case extVersions:
		return s.whole(r, r.list(1))
	case extALPN:
		var out []string
		list := r.list(2)
		for list.err == nil && len(list.b) > 0 {
			out = append(out, string(list.list(1).b))
		}
		return out, errors.Join(list.err, r.done())
	case extKeyShare:
		var out []string
		list := r.list(2)
		for list.err == nil && len(list.b) > 0 {
			group := list.u16()
			if isGrease(group) {
				s.grease = append(s.grease, group)
			}
			out = append(out, fmt.Sprintf("%s, %d bytes", name(group), len(list.list(2).b)))
		}
		return out, errors.Join(list.err, r.done())
	case extEncrypted:
		kind, kdf, aead := r.u8(), r.u16(), r.u16()
		r.u8() // the configuration
		key, payload := r.list(2).b, r.list(2).b
		if err := r.done(); err != nil {
			return nil, err
		}
		// A browser rounds the hidden hello to 32 bytes; the tag has 16.
		size := "of another length"
		if n := len(payload) - 16; n%32 == 0 && n >= 128 && n <= 224 {
			size = "of 128 to 224 bytes and a tag"
		}
		return []string{fmt.Sprintf("type %d, KDF %04x, AEAD %04x, a key of %d bytes, a hello %s", kind, kdf, aead, len(key), size)}, nil
	}
	return []string{hex.EncodeToString(body)}, nil
}

func (s *seen) whole(r, list *reader) ([]string, error) {
	out, err := s.numbers(list)
	return out, errors.Join(err, r.done())
}

// ja4 is the fingerprint of a hello over TCP
// (https://github.com/FoxIO-LLC/ja4/blob/main/technical_details/JA4.md).
func (s *seen) ja4() string {
	real := func(values []string) []string {
		return slices.DeleteFunc(slices.Clone(values), func(v string) bool { return v == grease })
	}
	version := "00"
	switch versions := real(s.Extensions["002b"]); {
	case slices.Contains(versions, "0304"):
		version = "13"
	case slices.Contains(versions, "0303") || s.Version == "0303":
		version = "12"
	}
	sni, count := "i", 0
	var kinds []string
	for _, kind := range s.order {
		if isGrease(kind) {
			continue
		}
		count++
		switch kind {
		case extServerName:
			sni = "d"
		case extALPN:
		default:
			kinds = append(kinds, name(kind))
		}
	}
	sort.Strings(kinds)
	alpn := "00"
	if p := s.Extensions["0010"]; len(p) > 0 && p[0] != "" {
		alpn = p[0][:1] + p[0][len(p[0])-1:]
	}
	ciphers := real(s.Ciphers)
	head := fmt.Sprintf("t%s%s%02d%02d%s", version, sni, min(len(ciphers), 99), min(count, 99), alpn)
	sort.Strings(ciphers)
	return head + "_" + short(strings.Join(ciphers, ",")) + "_" +
		short(strings.Join(kinds, ",")+"_"+strings.Join(real(s.Extensions["000d"]), ","))
}

func short(text string) string {
	sum := sha256.Sum256([]byte(text))
	return hex.EncodeToString(sum[:])[:12]
}

// differences lists where got differs from want.
func differences(want, got *Hello) []string {
	var out []string
	field := func(name string, w, g any) {
		if a, b := fmt.Sprint(w), fmt.Sprint(g); a != b {
			out = append(out, fmt.Sprintf("%s: %s, was %s", name, b, a))
		}
	}
	field("version", want.Version, got.Version)
	field("length of the session ID", want.SessionID, got.SessionID)
	field("cipher suites", want.Ciphers, got.Ciphers)
	field("compression", want.Compression, got.Compression)
	field("first extension", want.First, got.First)
	field("last extension", want.Last, got.Last)
	kinds := map[string]bool{}
	for k := range want.Extensions {
		kinds[k] = true
	}
	for k := range got.Extensions {
		kinds[k] = true
	}
	var sorted []string
	for k := range kinds {
		sorted = append(sorted, k)
	}
	sort.Strings(sorted)
	for _, k := range sorted {
		w, inWant := want.Extensions[k]
		g, inGot := got.Extensions[k]
		switch {
		case !inGot:
			out = append(out, fmt.Sprintf("extension %s: gone", k))
		case !inWant:
			out = append(out, fmt.Sprintf("extension %s: new, %v", k, g))
		default:
			field("extension "+k, w, g)
		}
	}
	field("JA4", want.JA4, got.JA4)
	return out
}

// retryDifferences lists what the second hello of a connection, which answers a
// HelloRetryRequest for group, has changed besides its key shares.
func retryDifferences(first, second *seen, group uint16) []string {
	var out []string
	if string(first.random) != string(second.random) || string(first.sessionID) != string(second.sessionID) {
		out = append(out, "another random or session ID")
	}
	if !slices.Equal(first.order, second.order) {
		out = append(out, "another order of the extensions")
	}
	for _, kind := range first.order {
		if kind != extKeyShare && string(first.bodies[kind]) != string(second.bodies[kind]) {
			out = append(out, fmt.Sprintf("another body of the extension %04x", kind))
		}
	}
	shares := second.Extensions[name(extKeyShare)]
	if len(shares) != 1 || !strings.HasPrefix(shares[0], name(group)+",") {
		out = append(out, fmt.Sprintf("the key shares %v", shares))
	}
	return out
}
