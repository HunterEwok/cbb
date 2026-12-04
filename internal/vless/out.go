// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package vless

import (
	"context"
	"errors"
	"io"
	"net"
	"net/netip"
	"sync"
	"sync/atomic"
	"time"

	"github.com/xtls/xray-core/common"
	"github.com/xtls/xray-core/common/buf"
	xnet "github.com/xtls/xray-core/common/net"
	"github.com/xtls/xray-core/common/serial"
	"github.com/xtls/xray-core/common/session"
	"github.com/xtls/xray-core/common/signal"
	"github.com/xtls/xray-core/transport"
)

// idle ends a client's UDP flow to the forwarder after this long without a
// packet either way, as Xray's freedom outbound does by default.
const idle = 5 * time.Minute

// mirrorIdle ends a client's stream to the mirror after this long without
// a byte either way, and mirrorStreams is how many streams one group may
// have open to it at once: enough for cbb update, little for anything else.
const (
	mirrorIdle    = 2 * time.Minute
	mirrorStreams = 4
)

// toForwarder is the forwarder's side's only outbound: it passes a client's
// UDP packets to the forwarder's UDP port, whatever the client asked for,
// from a port of its own for each flow, and the answers back. It remembers
// which VLESS user each of those ports serves, so that the forwarder can
// tell the clients of one group from those of another though all of them
// come from its own address (Server.User). A TCP stream goes to the
// forwarder's registrations when it names RegistrationPort, else to the
// mirror, when there is one, never where the client asked: it would reach
// the internet. RegistrationID reaches the registrations and nothing else.
type toForwarder struct {
	to       netip.AddrPort
	mirror   string                     // host:port, or ""
	register func(net.Conn, netip.Addr) // or nil

	mu      sync.Mutex
	users   map[netip.AddrPort]string // by the address each flow is sent from
	streams map[string]int            // the streams to the mirror, by VLESS user
	// ended, if set, is woken as a stream to the mirror ends: tests wait
	// on it, with mu, for the streams to end.
	ended *sync.Cond
}

func (o *toForwarder) Tag() string                          { return "to-forwarder" }
func (o *toForwarder) Start() error                         { return nil }
func (o *toForwarder) Close() error                         { return nil }
func (o *toForwarder) SenderSettings() *serial.TypedMessage { return nil }
func (o *toForwarder) ProxySettings() *serial.TypedMessage  { return nil }

// user returns the VLESS user whose packets are sent from the address.
func (o *toForwarder) user(from netip.AddrPort) (string, bool) {
	o.mu.Lock()
	defer o.mu.Unlock()
	u, ok := o.users[netip.AddrPortFrom(from.Addr().Unmap(), from.Port())]
	return u, ok
}

// Dispatch carries one flow of a client.
func (o *toForwarder) Dispatch(ctx context.Context, link *transport.Link) {
	if err := o.carry(ctx, link); err != nil && !errors.Is(err, io.EOF) {
		_ = common.Interrupt(link.Writer)
		_ = common.Interrupt(link.Reader)
		return
	}
	_ = common.Close(link.Writer)
	_ = common.Interrupt(link.Reader)
}

func (o *toForwarder) carry(ctx context.Context, link *transport.Link) error {
	in := session.InboundFromContext(ctx)
	outs := session.OutboundsFromContext(ctx)
	if in == nil || in.User == nil || in.User.Email == "" || len(outs) == 0 {
		return net.ErrClosed
	}
	target := outs[len(outs)-1].Target
	user := in.User.Email
	if target.Network == xnet.Network_TCP {
		switch {
		case target.Port == RegistrationPort && o.register != nil:
			return o.toRegister(link, sourceOf(in))
		case user != RegistrationID && o.mirror != "":
			return o.toMirror(ctx, link, user)
		}
		return net.ErrClosed
	}
	if target.Network != xnet.Network_UDP || user == RegistrationID {
		return net.ErrClosed
	}
	conn, err := net.DialUDP("udp", nil, net.UDPAddrFromAddrPort(o.to))
	if err != nil {
		return err
	}
	defer func() { _ = conn.Close() }()
	la := conn.LocalAddr().(*net.UDPAddr).AddrPort()
	from := netip.AddrPortFrom(la.Addr().Unmap(), la.Port())
	o.mu.Lock()
	if o.users == nil {
		o.users = map[netip.AddrPort]string{}
	}
	o.users[from] = user
	o.mu.Unlock()
	defer func() {
		o.mu.Lock()
		delete(o.users, from)
		o.mu.Unlock()
	}()

	var last atomic.Int64 // when a packet last went either way, Unix ns
	last.Store(time.Now().UnixNano())
	done := make(chan error, 2)
	go func() {
		// The client's packets, each a buffer, to the forwarder.
		for {
			mb, err := link.Reader.ReadMultiBuffer()
			for _, b := range mb {
				if !b.IsEmpty() {
					last.Store(time.Now().UnixNano())
					if _, werr := conn.Write(b.Bytes()); werr != nil && err == nil {
						err = werr
					}
				}
			}
			buf.ReleaseMulti(mb)
			if err != nil {
				done <- err
				return
			}
		}
	}()
	go func() {
		// The forwarder's answers, each a buffer, to the client, as from
		// what it asked for.
		for {
			b := buf.New()
			b.Resize(0, buf.Size)
			_ = conn.SetReadDeadline(time.Now().Add(idle))
			n, err := conn.Read(b.Bytes())
			if ne := net.Error(nil); errors.As(err, &ne) && ne.Timeout() && time.Since(time.Unix(0, last.Load())) < idle {
				b.Release()
				continue
			}
			if err != nil {
				b.Release()
				done <- err
				return
			}
			last.Store(time.Now().UnixNano())
			b.Resize(0, int32(n)) //nolint:gosec // G115: a read size below the buffer, far below 2 GiB
			b.UDP = &target
			if err := link.Writer.WriteMultiBuffer(buf.MultiBuffer{b}); err != nil {
				done <- err
				return
			}
		}
	}()
	err = <-done
	_ = conn.Close()
	_ = common.Interrupt(link.Reader)
	return err
}

// toMirror carries a client's TCP stream to the mirror, whatever address
// the client named; the TLS inside is the client's and the mirror's.
func (o *toForwarder) toMirror(ctx context.Context, link *transport.Link, user string) error {
	o.mu.Lock()
	if o.streams == nil {
		o.streams = map[string]int{}
	}
	if o.streams[user] >= mirrorStreams {
		o.mu.Unlock()
		return net.ErrClosed
	}
	o.streams[user]++
	o.mu.Unlock()
	defer func() {
		o.mu.Lock()
		if o.streams[user]--; o.streams[user] <= 0 {
			delete(o.streams, user)
		}
		if o.ended != nil {
			o.ended.Broadcast()
		}
		o.mu.Unlock()
	}()
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	d := net.Dialer{Timeout: 10 * time.Second}
	conn, err := d.DialContext(ctx, "tcp", o.mirror)
	if err != nil {
		return err
	}
	defer func() { _ = conn.Close() }()
	timer := signal.CancelAfterInactivity(ctx, cancel, mirrorIdle)
	context.AfterFunc(ctx, func() { _ = conn.Close() })
	up := make(chan error, 1)
	go func() {
		err := buf.Copy(link.Reader, buf.NewWriter(conn), buf.UpdateActivity(timer))
		if tc, ok := conn.(*net.TCPConn); ok {
			_ = tc.CloseWrite()
		}
		up <- err
	}()
	err = buf.Copy(buf.NewReader(conn), link.Writer, buf.UpdateActivity(timer))
	cancel()
	if uerr := <-up; err == nil {
		err = uerr
	}
	return err
}

// sourceOf returns the address the client's flow came from: over XHTTP
// the one the front named, as Xray takes it from the front's header; the
// loopback address when there is none.
func sourceOf(in *session.Inbound) netip.Addr {
	if in.Source.IsValid() && in.Source.Address.Family().IsIP() {
		if a, ok := netip.AddrFromSlice(in.Source.Address.IP()); ok {
			return a.Unmap()
		}
	}
	return netip.IPv6Loopback()
}

// toRegister hands a hub's registration stream to the forwarder, which
// bounds the registrations and their setup itself and charges them to
// from, and carries it while the registration lasts: it has no idle limit,
// as a registration sends little once it is set up.
func (o *toForwarder) toRegister(link *transport.Link, from netip.Addr) error {
	ours, theirs := net.Pipe()
	defer func() { _ = ours.Close() }()
	go o.register(theirs, from)
	up := make(chan error, 1)
	go func() {
		err := buf.Copy(link.Reader, buf.NewWriter(ours))
		_ = ours.Close()
		up <- err
	}()
	err := buf.Copy(buf.NewReader(ours), link.Writer)
	_ = ours.Close()
	_ = common.Interrupt(link.Reader)
	if uerr := <-up; err == nil {
		err = uerr
	}
	return err
}
