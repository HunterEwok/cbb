// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package wire

import (
	"bytes"
	"errors"
	"io"
	"net"
	"strings"
	"testing"
)

// A Companion frame's length is three bytes, and the remote takes no
// payload over MaxFrame on either side; a frame cut short, a frame that
// holds no OPACK map and a key that is not 32 bytes (ChaCha20-Poly1305,
// RFC 8439) are refused.
func TestFramesRefused(t *testing.T) {
	a, b := net.Pipe()
	t.Cleanup(func() { _ = a.Close(); _ = b.Close() })
	ca, cb := NewConn(a), NewConn(b)

	short := bytes.Repeat([]byte{1}, 16)
	key := bytes.Repeat([]byte{1}, 32)
	if err := ca.Encrypt(short, key); err == nil {
		t.Error("a 16-byte key to write with was taken")
	}
	if err := ca.Encrypt(key, short); err == nil {
		t.Error("a 16-byte key to read with was taken")
	}
	if _, err := Seal(short, "PS-Msg05", []byte("x")); err == nil {
		t.Error("Seal took a 16-byte key")
	}
	if _, err := Open(short, "PS-Msg05", []byte("x")); err == nil {
		t.Error("Open took a 16-byte key")
	}

	// Writing: a payload over the limit, in the clear or sealed, sends nothing.
	if err := ca.WriteFrame(FrameUOPACK, make([]byte, MaxFrame+1)); err == nil || !strings.Contains(err.Error(), "too long") {
		t.Errorf("a frame over the limit: %v", err)
	}
	sealed := NewConn(a)
	if err := sealed.Encrypt(key, key); err != nil {
		t.Fatal(err)
	}
	// MaxFrame bytes fit in the clear, not with the 16-byte tag.
	if err := sealed.WriteFrame(FrameEOPACK, make([]byte, MaxFrame)); err == nil || !strings.Contains(err.Error(), "too long") {
		t.Errorf("a sealed frame over the limit with its tag: %v", err)
	}
	if err := ca.WriteOPACK(FrameUOPACK, map[string]any{"c": make(chan int)}); err == nil {
		t.Error("a map OPACK cannot hold was written")
	}

	read := func(raw []byte) error {
		go func() { _, _ = a.Write(raw) }()
		_, _, err := cb.ReadFrame()
		return err
	}
	// Reading: a header over the limit is refused before its payload.
	if err := read([]byte{FrameUOPACK, 0x10, 0, 1}); err == nil || !strings.Contains(err.Error(), "too long") {
		t.Errorf("a header of MaxFrame+1 bytes: %v", err)
	}

	// A frame that holds an OPACK value other than a map.
	list, err := Pack([]any{int64(1)})
	if err != nil {
		t.Fatal(err)
	}
	go func() { _ = ca.WriteFrame(FrameUOPACK, list) }()
	if _, _, err := cb.ReadOPACK(); !errors.Is(err, ErrOPACK) || !strings.Contains(err.Error(), "not a map") {
		t.Errorf("a frame of a list: %v", err)
	}
	// A frame that holds no OPACK at all.
	go func() { _ = ca.WriteFrame(FrameUOPACK, []byte{0xff}) }()
	if _, _, err := cb.ReadOPACK(); err == nil {
		t.Error("a frame of no OPACK was read")
	}

	// A frame cut short: the header says 8 bytes, 3 come.
	go func() {
		_, _ = a.Write([]byte{FrameUOPACK, 0, 0, 8, 1, 2, 3})
		_ = a.Close()
	}()
	if _, _, err := cb.ReadOPACK(); !errors.Is(err, io.ErrUnexpectedEOF) {
		t.Errorf("a frame cut short: %v", err)
	}
	// A header cut short.
	if _, _, err := cb.ReadFrame(); err == nil {
		t.Error("a closed connection gave a frame")
	}
}
