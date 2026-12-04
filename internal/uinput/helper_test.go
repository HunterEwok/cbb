// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package uinput

import (
	"context"
	"io"
	"net"
	"os"
	"path/filepath"
	"strings"
	"sync/atomic"
	"testing"
	"time"
)

// TestNoSessionNoService: without a graphical session on the computer's
// screen (CI's case), or with no paste the service handed, the keys are
// refused, and the refusal says why.
func TestNoSessionNoService(t *testing.T) {
	if os.Getenv("XDG_SESSION_TYPE") == "" {
		if why := Allowed(uint32(os.Getuid())); why == "" { //nolint:gosec // G115: a user ID fits 32 bits
			t.Error("allowed with no session on the screen")
		}
	}
	if why := AskService(uint32(os.Getuid()), "paste", "no-such-grant"); why == "" { //nolint:gosec // G115: a user ID fits 32 bits
		t.Error("allowed with no paste handed")
	}
}

type pressed struct{ n atomic.Int32 }

func (p *pressed) Press([]Key) error { p.n.Add(1); return nil }

func serveHelper(t *testing.T) (string, *pressed) {
	t.Helper()
	sock := filepath.Join(t.TempDir(), "keys")
	ln, err := net.ListenUnix("unix", &net.UnixAddr{Name: sock, Net: "unix"})
	if err != nil {
		t.Fatal(err)
	}
	p := &pressed{}
	h := &Helper{
		Keys:  p,
		Logf:  t.Logf,
		Check: func(uint32) string { return "" },
		Grant: func(uint32, string, string) string { return "" },
	}
	ctx, cancel := context.WithCancel(context.Background())
	t.Cleanup(cancel)
	go func() { _ = h.Serve(ctx, ln) }()
	return sock, p
}

// TestHelperBoundsItsInput checks that the root helper reads no more than
// a short line and serves a bounded number of connections at a time.
func TestHelperBoundsItsInput(t *testing.T) {
	sock, p := serveHelper(t)
	ask := func(line string) string {
		c, err := net.Dial("unix", sock)
		if err != nil {
			t.Fatal(err)
		}
		defer func() { _ = c.Close() }()
		_ = c.SetDeadline(time.Now().Add(3 * time.Second))
		go func() { _, _ = c.Write([]byte(line)) }()
		b, _ := io.ReadAll(c)
		return string(b)
	}
	if got := ask("paste grant\n"); got != "ok\n" {
		t.Fatalf("a short request: %q", got)
	}
	start := time.Now()
	if got := ask("paste " + strings.Repeat("g", 1<<20) + "\n"); got != "" {
		t.Fatalf("a long request was answered: %q", got)
	}
	if time.Since(start) > 2*time.Second {
		t.Fatal("a long request held its connection")
	}
	var held []net.Conn
	for range maxConns {
		c, err := net.Dial("unix", sock)
		if err != nil {
			t.Fatal(err)
		}
		held = append(held, c)
	}
	// The held connections take every slot once the helper accepted them;
	// one more is closed without a word.
	want := int32(1)
	for {
		c, err := net.Dial("unix", sock)
		if err != nil {
			t.Fatal(err)
		}
		_ = c.SetDeadline(time.Now().Add(3 * time.Second))
		_, _ = c.Write([]byte("paste grant\n"))
		b, _ := io.ReadAll(c)
		_ = c.Close()
		if len(b) == 0 {
			break
		}
		want++
		t.Log("the helper had not yet taken every held connection")
	}
	for _, c := range held {
		_ = c.Close()
	}
	if n := p.n.Load(); n != want {
		t.Fatalf("pressed %d times, want %d", n, want)
	}
}
