// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package control

import (
	"errors"
	"io"
	"net"
	"os"
	"testing"
	"time"
)

// asks is a connection that tells each time a read deadline is set on it,
// so a test waits for wakeConn's polls rather than for a time.
type asks struct {
	net.Conn
	set chan struct{}
}

func newAsks(c net.Conn) *asks { return &asks{Conn: c, set: make(chan struct{}, 1024)} }

func (a *asks) SetReadDeadline(t time.Time) error {
	a.set <- struct{}{}
	return a.Conn.SetReadDeadline(t)
}

// polls waits until n more read deadlines were set.
func (a *asks) polls(n int) {
	for range n {
		<-a.set
	}
}

// A read through wakeConn asks again after each poll and still returns
// what comes later, whole, and the end of the connection.
func TestWakeConnReadsAcrossPolls(t *testing.T) {
	p, b := net.Pipe()
	a := newAsks(p)
	w := wake(a, time.Millisecond)
	if _, ok := w.(*wakeConn); !ok {
		t.Fatal("wake with a poll did not wrap the connection")
	}
	go func() {
		a.polls(3) // the read asked again, more than once
		_ = Write(b, &Message{Header: Header{Op: OpWrite}, Payload: []byte("late")})
		_ = b.Close()
	}()
	r := NewReader(w)
	m, err := r.Read()
	if err != nil || m.Op != OpWrite || string(m.Payload) != "late" {
		t.Fatalf("Read = %+v, %v", m, err)
	}
	if _, err := r.Read(); !errors.Is(err, io.EOF) {
		t.Errorf("Read after the close = %v, want EOF", err)
	}
}

// The caller's own deadline still ends a read, whether it was set before
// the read or while it waits, and a cleared one lets reads wait again.
func TestWakeConnKeepsTheCallersDeadline(t *testing.T) {
	p, b := net.Pipe()
	defer func() { _ = b.Close() }()
	a := newAsks(p)
	w := wake(a, time.Millisecond)
	buf := make([]byte, 1)
	if err := w.SetDeadline(time.Now().Add(20 * time.Millisecond)); err != nil {
		t.Fatal(err)
	}
	if _, err := w.Read(buf); !errors.Is(err, os.ErrDeadlineExceeded) {
		t.Fatalf("Read past the deadline = %v", err)
	}
	if _, err := w.Write([]byte("x")); !errors.Is(err, os.ErrDeadlineExceeded) {
		t.Errorf("Write past the deadline = %v", err)
	}
	if err := w.SetDeadline(time.Time{}); err != nil {
		t.Fatal(err)
	}
	ended := make(chan error, 1)
	go func() { _, err := w.Read(buf); ended <- err }()
	for len(a.set) > 0 {
		<-a.set
	}
	a.polls(3) // the read outlived several polls
	select {
	case err := <-ended:
		t.Fatalf("a read with no deadline ended: %v", err)
	default:
	}
	if err := w.SetReadDeadline(time.Now()); err != nil {
		t.Fatal(err)
	}
	if err := <-ended; !errors.Is(err, os.ErrDeadlineExceeded) {
		t.Errorf("Read after a deadline set while it waits = %v", err)
	}
}

// Closing the connection ends a read that waits.
func TestWakeConnCloseEndsARead(t *testing.T) {
	p, b := net.Pipe()
	defer func() { _ = b.Close() }()
	a := newAsks(p)
	w := wake(a, time.Millisecond)
	ended := make(chan error, 1)
	go func() { _, err := w.Read(make([]byte, 1)); ended <- err }()
	a.polls(2)
	_ = w.Close()
	if err := <-ended; err == nil || errors.Is(err, os.ErrDeadlineExceeded) {
		t.Errorf("Read after Close = %v", err)
	}
}

// With no poll, as off Windows, the connection is left as it is.
func TestWakeWithoutAPoll(t *testing.T) {
	a, b := net.Pipe()
	defer func() { _ = a.Close() }()
	defer func() { _ = b.Close() }()
	if wake(a, 0) != a {
		t.Error("wake with no poll wrapped the connection")
	}
}
