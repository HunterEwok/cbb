// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package ei

import (
	"encoding/binary"
	"net"
	"os"
	"strings"
	"testing"
	"time"

	"golang.org/x/sys/unix"
)

// pair returns the client's descriptor of a socket pair and the fake
// server on its other end.
func pair(t *testing.T) (int, *fakeEIS) {
	t.Helper()
	fds, err := unix.Socketpair(unix.AF_UNIX, unix.SOCK_STREAM|unix.SOCK_CLOEXEC, 0)
	if err != nil {
		t.Fatal(err)
	}
	sf := os.NewFile(uintptr(fds[1]), "server")
	sc, err := net.FileConn(sf)
	_ = sf.Close()
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = sc.Close() })
	return fds[0], &fakeEIS{t: t, c: sc.(*net.UnixConn)}
}

// TestDialRefused: Dial gives up, and says why, when the server breaks
// the protocol (libei's protocol.xml: a message is at least its 16-byte
// header; ei_connection.disconnected carries the last serial, a reason
// and an explanation), closes the connection, even after passing a
// descriptor it does not use, or gives no keyboard in time.
func TestDialRefused(t *testing.T) {
	const conn = 0xff00000000000001
	cases := []struct {
		name  string
		serve func(f *fakeEIS)
		want  string
	}{
		{"a message shorter than its header", func(f *fakeEIS) {
			h := binary.NativeEndian.AppendUint64(nil, 0)
			h = binary.NativeEndian.AppendUint32(h, 8)
			h = binary.NativeEndian.AppendUint32(h, 0)
			_, _ = f.c.Write(h)
		}, "bad message length"},
		{"disconnected", func(f *fakeEIS) {
			f.send(0, hsEvHandshakeVersion, u32(1))
			f.send(0, hsEvConnection, u32(1), u64(conn))
			f.send(conn, connEvDisconnected, u32(2), u32(3), str("the user said no"))
		}, "(reason 3): the user said no"},
		{"an event shorter than its arguments", func(f *fakeEIS) {
			f.send(0, hsEvConnection, u32(1))
		}, "shorter than its arguments"},
		{"closed", func(f *fakeEIS) { _ = f.c.Close() }, "the connection ended"},
		{"a descriptor beside a message, then closed", func(f *fakeEIS) {
			r, w, err := os.Pipe()
			if err != nil {
				t.Fatal(err)
			}
			defer func() { _ = r.Close(); _ = w.Close() }()
			if _, _, err := f.c.WriteMsgUnix([]byte{0}, unix.UnixRights(int(r.Fd())), nil); err != nil {
				t.Fatal(err)
			}
			_ = f.c.Close()
		}, "the connection ended"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			fd, f := pair(t)
			c.serve(f)
			k, err := Dial(fd, "cbb test", time.Minute)
			if err == nil {
				_ = k.Close()
				t.Fatal("dialled")
			}
			if !strings.Contains(err.Error(), c.want) {
				t.Fatalf("error %q, want it to say %q", err, c.want)
			}
		})
	}
	t.Run("no keyboard in time", func(t *testing.T) {
		fd, _ := pair(t)
		if _, err := Dial(fd, "cbb test", 50*time.Millisecond); err == nil || !strings.Contains(err.Error(), "gave no keyboard") {
			t.Fatalf("got %v", err)
		}
	})
}

// TestDialNotAUnixSocket: a descriptor of another kind of socket is
// refused; the portal hands over a Unix socket.
func TestDialNotAUnixSocket(t *testing.T) {
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = ln.Close() }()
	c, err := net.Dial("tcp", ln.Addr().String())
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = c.Close() }()
	f, err := c.(*net.TCPConn).File()
	if err != nil {
		t.Fatal(err)
	}
	fd, err := unix.Dup(int(f.Fd()))
	_ = f.Close()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := Dial(fd, "cbb test", time.Minute); err == nil || !strings.Contains(err.Error(), "not a Unix socket") {
		t.Fatalf("got %v", err)
	}
	pr, pw, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = pw.Close() }()
	fd, err = unix.Dup(int(pr.Fd()))
	_ = pr.Close()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := Dial(fd, "cbb test", time.Minute); err == nil {
		t.Fatal("dialled a pipe")
	}
}
