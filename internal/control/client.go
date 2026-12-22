// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package control

import (
	"errors"
	"net"
	"os"
	"time"
)

// SocketPath returns the control socket to use: $CBB_SOCKET, or
// DefaultSocket.
func SocketPath() string {
	if p := os.Getenv("CBB_SOCKET"); p != "" {
		return p
	}
	return DefaultSocket
}

// A Client is a connection to the service.
type Client struct {
	c net.Conn
	r *Reader
}

// Dial connects to the service.
func Dial(path string) (*Client, error) {
	return dial(path, "no permission to use the CBB service; "+permissionHint)
}

func dial(path, denied string) (*Client, error) {
	c, err := net.DialTimeout("unix", path, 5*time.Second)
	if err != nil {
		if errors.Is(err, os.ErrPermission) {
			return nil, &DialError{Msg: denied, Denied: true, Err: err}
		}
		return nil, &DialError{Msg: "the CBB service is not running; " + startHint, Err: err}
	}
	SetBuffers(c)
	c = wake(c, readPoll)
	return &Client{c: c, r: NewReader(c)}, nil
}

// socketBuffer is the size of a control connection's socket buffers.
const socketBuffer = 1 << 20

// SetBuffers gives a control connection socket buffers of 1 MiB each way.
// A Unix socket's are 8 KiB on macOS, so a copy of files there woke the
// sender and the service a hundred times or more for each MiB. The system
// may give less, and an error leaves the defaults.
func SetBuffers(c net.Conn) {
	if u, ok := c.(*net.UnixConn); ok {
		_ = u.SetReadBuffer(socketBuffer)
		_ = u.SetWriteBuffer(socketBuffer)
	}
}

// A DialError is a connection to the service that failed: Denied when the
// socket's permissions keep this user out, else the service is not
// running. Msg is for the user, and Err is the error underneath, which
// cbb shows only in debug mode (CBB_DEBUG).
type DialError struct {
	Msg    string
	Denied bool
	Err    error
}

func (e *DialError) Error() string { return e.Msg }

func (e *DialError) Unwrap() error { return e.Err }

// Close closes the connection.
func (c *Client) Close() error { return c.c.Close() }

// SetDeadline sets the deadline for sending and receiving.
func (c *Client) SetDeadline(t time.Time) error { return c.c.SetDeadline(t) }

// Send sends a message.
func (c *Client) Send(m *Message) error { return Write(c.c, m) }

// Receive reads the next message. An answer with an error becomes the
// error.
func (c *Client) Receive() (*Message, error) {
	m, err := c.r.Read()
	if err != nil {
		return nil, err
	}
	if m.Error != "" {
		return m, &RequestError{Msg: m.Error, Detail: m.Detail}
	}
	return m, nil
}

// A RequestError is a request the service refused or could not do: Msg for
// the user, and Detail, when there is one, for debugging.
type RequestError struct {
	Msg, Detail string
}

func (e *RequestError) Error() string { return e.Msg }

// Do sends a request and returns its single answer.
func (c *Client) Do(m *Message) (*Message, error) {
	if err := c.Send(m); err != nil {
		return nil, err
	}
	return c.Receive()
}
