// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package control

import (
	"errors"
	"net"
	"os"
	"sync"
	"time"
)

// wakeConn is a connection whose reads wait at most poll at a time and then
// ask again, until data comes, the connection ends or the caller's own
// deadline passes. On Windows a read on an AF_UNIX socket that started
// before the other end closed may miss the close and wait for ever; a read
// asked again sees it. The caller sees one read, as on any connection; a
// deadline the caller sets while a read waits ends it at most poll late.
type wakeConn struct {
	net.Conn
	poll time.Duration

	mu       sync.Mutex
	deadline time.Time // the caller's read deadline; zero for none
}

// wake wraps c when poll is above zero: on Windows (readPoll).
func wake(c net.Conn, poll time.Duration) net.Conn {
	if poll <= 0 {
		return c
	}
	return &wakeConn{Conn: c, poll: poll}
}

func (w *wakeConn) Read(p []byte) (int, error) {
	for {
		w.mu.Lock()
		d := w.deadline
		w.mu.Unlock()
		next := time.Now().Add(w.poll)
		own := !d.IsZero() && !d.After(next)
		if own {
			next = d
		}
		if w.Conn.SetReadDeadline(next) != nil {
			// A connection that takes no deadline now, such as one the
			// other end closed, reads as it is: the read says why.
			return w.Conn.Read(p)
		}
		n, err := w.Conn.Read(p)
		if n > 0 || err == nil || !errors.Is(err, os.ErrDeadlineExceeded) {
			return n, err
		}
		// A deadline passed: the caller's, or only the next ask.
		w.mu.Lock()
		d = w.deadline
		w.mu.Unlock()
		if own || (!d.IsZero() && !time.Now().Before(d)) {
			return n, err
		}
	}
}

func (w *wakeConn) SetDeadline(t time.Time) error {
	if err := w.SetReadDeadline(t); err != nil {
		return err
	}
	return w.Conn.SetWriteDeadline(t)
}

// SetReadDeadline keeps the caller's deadline for the reads, and sets it
// on the connection too, so a read under way ends by it.
func (w *wakeConn) SetReadDeadline(t time.Time) error {
	w.mu.Lock()
	w.deadline = t
	w.mu.Unlock()
	if t.IsZero() {
		return nil
	}
	return w.Conn.SetReadDeadline(t)
}
