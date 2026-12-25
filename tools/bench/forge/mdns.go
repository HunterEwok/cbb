// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"net"
	"os"
	"os/signal"
	"slices"
	"strconv"
	"strings"
	"syscall"
	"time"

	"golang.org/x/net/dns/dnsmessage"
)

// The devices' mDNS announcements (D3, D17, S21): forge -addr DIR mdns-browse
// browses _cbb._tcp for as long as it runs. It keeps the places it finds in
// DIR/places, one line each, "NAME PORT ADDRESS TXT...", sorted; each change in
// DIR/events, a line "found NAME" or "gone NAME"; and every packet that others
// sent, as it came, in DIR/packets. forge mdns:SECONDS:NAME:PORT:TXT,...
// announces a place of that name for SECONDS, with those TXT strings, and
// prints a line "dialed from ADDRESS" for each connection to the port. What it
// announces is what it is told, also what it heard from a device.

const mdnsService = "_cbb._tcp.local."

var mdnsGroup = &net.UDPAddr{IP: net.IPv4(224, 0, 0, 251), Port: 5353}

func mdnsCase(arg string) bool {
	return arg == "mdns-browse" || strings.HasPrefix(arg, "mdns:")
}

func runMDNS(dir, arg string) error {
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	c, err := joinMDNS()
	if err != nil {
		return err
	}
	defer func() { _ = c.Close() }()
	if arg == "mdns-browse" {
		return browse(ctx, c, dir)
	}
	f := strings.SplitN(strings.TrimPrefix(arg, "mdns:"), ":", 4)
	if len(f) != 4 {
		return fmt.Errorf("mdns:SECONDS:NAME:PORT:TXT,..., not %q", arg)
	}
	secs, err := strconv.Atoi(f[0])
	if err != nil {
		return err
	}
	port, err := strconv.ParseUint(f[2], 10, 16)
	if err != nil {
		return err
	}
	ctx, cancel := context.WithTimeout(ctx, time.Duration(secs)*time.Second)
	defer cancel()
	return announce(ctx, c, f[1], uint16(port), strings.Split(f[3], ","))
}

// lan is the interface of the container's network and its IPv4 address.
func lan() (*net.Interface, net.IP, error) {
	ifs, err := net.Interfaces()
	if err != nil {
		return nil, nil, err
	}
	for i := range ifs {
		if ifs[i].Flags&net.FlagLoopback != 0 || ifs[i].Flags&net.FlagUp == 0 {
			continue
		}
		addrs, err := ifs[i].Addrs()
		if err != nil {
			return nil, nil, err
		}
		for _, a := range addrs {
			if n, ok := a.(*net.IPNet); ok && n.IP.To4() != nil {
				return &ifs[i], n.IP.To4(), nil
			}
		}
	}
	return nil, nil, errors.New("mdns: no network with an IPv4 address")
}

func joinMDNS() (*net.UDPConn, error) {
	ifc, _, err := lan()
	if err != nil {
		return nil, err
	}
	return net.ListenMulticastUDP("udp4", ifc, mdnsGroup)
}

// place is what a device announces.
type place struct {
	port    uint16
	addr    string
	txt     []string
	expires time.Time
}

// places is what the browser knows, by the name of the place.
type places struct {
	known map[string]*place
	// hosts are the addresses of the host names.
	hosts map[string]string
	// of are the host names of the places.
	of map[string]string
}

// take reads one packet of answers.
func (p *places) take(m *dnsmessage.Message, now time.Time) {
	for _, rr := range append(m.Answers, m.Additionals...) {
		full := strings.ToLower(rr.Header.Name.String())
		ends := now.Add(time.Duration(rr.Header.TTL) * time.Second)
		if a, ok := rr.Body.(*dnsmessage.AResource); ok {
			p.hosts[full] = net.IP(a.A[:]).String()
			continue
		}
		if ptr, ok := rr.Body.(*dnsmessage.PTRResource); ok && full == mdnsService {
			full = strings.ToLower(ptr.PTR.String())
		}
		name, ok := strings.CutSuffix(full, "."+mdnsService)
		if !ok {
			continue
		}
		at := p.known[name]
		if at == nil {
			at = &place{}
			p.known[name] = at
		}
		at.expires = ends
		switch b := rr.Body.(type) {
		case *dnsmessage.SRVResource:
			at.port = b.Port
			p.of[name] = strings.ToLower(b.Target.String())
		case *dnsmessage.TXTResource:
			at.txt = b.TXT
		}
	}
	for name, at := range p.known {
		at.addr = p.hosts[p.of[name]]
	}
}

// now drops what is over and returns the places that are whole, a line each.
func (p *places) now(now time.Time) map[string]string {
	lines := map[string]string{}
	for name, at := range p.known {
		if !now.Before(at.expires) {
			delete(p.known, name)
			continue
		}
		if at.port != 0 && at.addr != "" && at.txt != nil {
			lines[name] = strings.Join(append([]string{name, strconv.Itoa(int(at.port)), at.addr}, at.txt...), " ")
		}
	}
	return lines
}

func browse(ctx context.Context, c *net.UDPConn, dir string) error {
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return err
	}
	add := func(name string) (*os.File, error) {
		return os.OpenFile(dir+"/"+name, os.O_WRONLY|os.O_CREATE|os.O_APPEND, 0o644)
	}
	events, err := add("events")
	if err != nil {
		return err
	}
	defer func() { _ = events.Close() }()
	packets, err := add("packets")
	if err != nil {
		return err
	}
	defer func() { _ = packets.Close() }()
	_, own, err := lan()
	if err != nil {
		return err
	}
	service, err := dnsmessage.NewName(mdnsService)
	if err != nil {
		return err
	}
	ask := dnsmessage.Message{Questions: []dnsmessage.Question{{Name: service, Type: dnsmessage.TypePTR, Class: dnsmessage.ClassINET}}}
	q, err := ask.Pack()
	if err != nil {
		return err
	}
	fmt.Println("mdns: browsing")
	p := places{known: map[string]*place{}, hosts: map[string]string{}, of: map[string]string{}}
	seen := map[string]string{}
	var asked time.Time
	buf := make([]byte, 9000)
	for ctx.Err() == nil {
		if time.Since(asked) >= 2*time.Second {
			asked = time.Now()
			if _, err := c.WriteToUDP(q, mdnsGroup); err != nil {
				return err
			}
		}
		_ = c.SetReadDeadline(time.Now().Add(200 * time.Millisecond))
		if n, from, err := c.ReadFromUDP(buf); err == nil && !from.IP.Equal(own) {
			if _, err := packets.Write(buf[:n]); err != nil {
				return err
			}
			var m dnsmessage.Message
			if m.Unpack(buf[:n]) == nil && m.Response {
				p.take(&m, time.Now())
			}
		}
		now := p.now(time.Now())
		if maps.Equal(now, seen) {
			continue
		}
		for name := range now {
			if _, ok := seen[name]; !ok {
				_, _ = fmt.Fprintln(events, "found", name)
			}
		}
		for name := range seen {
			if _, ok := now[name]; !ok {
				_, _ = fmt.Fprintln(events, "gone", name)
			}
		}
		seen = now
		var text strings.Builder
		for _, l := range slices.Sorted(maps.Values(now)) {
			text.WriteString(l + "\n")
		}
		if err := os.WriteFile(dir+"/places.new", []byte(text.String()), 0o644); err != nil {
			return err
		}
		if err := os.Rename(dir+"/places.new", dir+"/places"); err != nil {
			return err
		}
	}
	return nil
}

// announcement is the packet that announces a place, with the time to live ttl.
func announcement(name string, port uint16, addr net.IP, txt []string, ttl uint32) ([]byte, error) {
	var names [3]dnsmessage.Name
	for i, n := range []string{mdnsService, name + "." + mdnsService, name + ".local."} {
		var err error
		if names[i], err = dnsmessage.NewName(n); err != nil {
			return nil, err
		}
	}
	service, instance, host := names[0], names[1], names[2]
	head := func(n dnsmessage.Name) dnsmessage.ResourceHeader {
		return dnsmessage.ResourceHeader{Name: n, Class: dnsmessage.ClassINET, TTL: ttl}
	}
	m := dnsmessage.Message{
		Header: dnsmessage.Header{Response: true, Authoritative: true},
		Answers: []dnsmessage.Resource{
			{Header: head(service), Body: &dnsmessage.PTRResource{PTR: instance}},
			{Header: head(instance), Body: &dnsmessage.SRVResource{Port: port, Target: host}},
			{Header: head(instance), Body: &dnsmessage.TXTResource{TXT: txt}},
			{Header: head(host), Body: &dnsmessage.AResource{A: [4]byte(addr.To4())}},
		},
	}
	return m.Pack()
}

func announce(ctx context.Context, c *net.UDPConn, name string, port uint16, txt []string) error {
	_, own, err := lan()
	if err != nil {
		return err
	}
	ln, err := net.Listen("tcp", fmt.Sprintf(":%d", port))
	if err != nil {
		return err
	}
	defer func() { _ = ln.Close() }()
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			host, _, _ := net.SplitHostPort(c.RemoteAddr().String())
			fmt.Println("dialed from", host)
			_ = c.Close()
		}
	}()
	say := func(ttl uint32) error {
		b, err := announcement(name, port, own, txt, ttl)
		if err != nil {
			return err
		}
		_, err = c.WriteToUDP(b, mdnsGroup)
		return err
	}
	// Once a second: whoever asks meanwhile has the answer.
	for ctx.Err() == nil {
		if err := say(120); err != nil {
			return err
		}
		select {
		case <-ctx.Done():
		case <-time.After(time.Second):
		}
	}
	return say(0)
}
