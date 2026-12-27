// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto/sha256"
	"crypto/tls"
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"net"
	"time"

	"golang.org/x/crypto/cryptobyte"
)

// The records of TLS.
const (
	changeCipherSpec = 20
	alert            = 21
	handshake        = 22
)

// retryGroup is P-384, for which no browser sends a share at once.
const retryGroup = 0x0018

// hellos reads the hello of a client, asks it for a share of retryGroup and
// reads the hello that answers.
func hellos(c net.Conn) (first, second *seen, err error) {
	if err := c.SetDeadline(time.Now().Add(10 * time.Second)); err != nil {
		return nil, nil, err
	}
	msg, err := readHello(c)
	if err != nil {
		return nil, nil, err
	}
	if first, err = parse(msg); err != nil {
		return nil, nil, err
	}
	request, err := helloRetryRequest(first.sessionID)
	if err != nil {
		return nil, nil, err
	}
	if _, err := c.Write(request); err != nil {
		return nil, nil, err
	}
	if msg, err = readHello(c); err != nil {
		return nil, nil, fmt.Errorf("the hello after the request for another key share: %w", err)
	}
	second, err = parse(msg)
	return first, second, err
}

// readHello reads the records of one handshake message.
func readHello(r io.Reader) ([]byte, error) {
	var msg []byte
	for {
		var head [5]byte
		if _, err := io.ReadFull(r, head[:]); err != nil {
			return nil, err
		}
		body := make([]byte, binary.BigEndian.Uint16(head[3:]))
		if _, err := io.ReadFull(r, body); err != nil {
			return nil, err
		}
		switch head[0] {
		case changeCipherSpec:
			continue
		case alert:
			return nil, fmt.Errorf("the client ended the handshake: alert %x", body)
		case handshake:
		default:
			return nil, fmt.Errorf("a record of type %d", head[0])
		}
		msg = append(msg, body...)
		if len(msg) < 4 {
			continue
		}
		size := 4 + (int(msg[1])<<16 | int(msg[2])<<8 | int(msg[3]))
		switch {
		case size > 1<<16:
			return nil, errors.New("a message of over 64 KiB")
		case len(msg) == size:
			return msg, nil
		case len(msg) > size:
			return nil, errors.New("more than one message")
		}
	}
}

// retryRandom is the random that makes a server's hello a HelloRetryRequest.
var retryRandom = sha256.Sum256([]byte("HelloRetryRequest"))

// helloRetryRequest is the record of a HelloRetryRequest for retryGroup (RFC
// 8446, section 4.1.4) with TLS_AES_128_GCM_SHA256.
func helloRetryRequest(sessionID []byte) ([]byte, error) {
	var b cryptobyte.Builder
	b.AddUint8(handshake)
	b.AddUint16(tls.VersionTLS12)
	b.AddUint16LengthPrefixed(func(b *cryptobyte.Builder) {
		b.AddUint8(2) // a server's hello
		b.AddUint24LengthPrefixed(func(b *cryptobyte.Builder) {
			b.AddUint16(tls.VersionTLS12)
			b.AddBytes(retryRandom[:])
			b.AddUint8LengthPrefixed(func(b *cryptobyte.Builder) { b.AddBytes(sessionID) })
			b.AddUint16(tls.TLS_AES_128_GCM_SHA256)
			b.AddUint8(0)
			b.AddUint16LengthPrefixed(func(b *cryptobyte.Builder) {
				b.AddUint16(extVersions)
				b.AddUint16LengthPrefixed(func(b *cryptobyte.Builder) { b.AddUint16(tls.VersionTLS13) })
				b.AddUint16(extKeyShare)
				b.AddUint16LengthPrefixed(func(b *cryptobyte.Builder) { b.AddUint16(retryGroup) })
			})
		})
	})
	return b.Bytes()
}
