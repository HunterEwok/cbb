// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package forward is the forwarder for sync over the internet: a server that
// holds no keys and passes encrypted WireGuard packets between a group's
// clients and that group's hub, for homes that clients cannot reach
// directly, such as those behind carrier-grade NAT (docs/design.md, "The
// forwarder"; docs/protocol.md, section 13).
//
// It listens on one port, UDP for the packets and TCP for the hubs'
// registrations (`cbb-forward/3`). A hub keeps one TLS connection to it,
// shows there the certificate of its server key and its group's hubs'
// credential that lists that key (read by internal/blind), proves it holds
// its WireGuard key, and then sends hellos
// from its WireGuard port so that the forwarder learns where that port is
// reached. A client's handshake goes to the hub whose public key its mac1
// field is keyed with; the hub's answer and the data that follow go by the
// indices the two chose. Nothing is added to the packets, so the network
// cannot tell groups apart, and a packet goes only to its own group's hub
// or to a client of that hub. The forwarder keeps everything in memory and
// writes nothing about the groups or their devices, not even to its log;
// with a state file it keeps there only, under a hash of each period's tag,
// the version of the group's newest hubs' credential and a hash of its
// period key (versions).
package forward

import (
	"container/list"
	"context"
	"crypto/rand"
	"crypto/tls"
	"errors"
	"fmt"
	"net"
	"net/netip"
	"slices"
	"sync"
	"time"

	"github.com/HunterEwok/cbb/internal/budget"
	"github.com/HunterEwok/cbb/internal/refused"
	"github.com/HunterEwok/cbb/internal/tunnel"
	"github.com/HunterEwok/cbb/internal/vless"
)

// Limits bound what one group, one source and all of them may take, so
// that no group can slow down another.
type Limits struct {
	Groups     int     // registered hubs
	Clients    int     // client addresses of one group
	Pending    int     // handshakes of one group waiting for the hub's answer
	PacketRate float64 // packets per second of one group, both ways
	ByteRate   float64 // bytes per second of one group, both ways
	SourceRate float64 // handshakes per second from one address
	// ScanRate bounds the groups that handshakes to a new group are
	// checked against, per second, all sources together: each such
	// handshake costs one check per group, under the forwarder's lock, and
	// source addresses can be forged.
	ScanRate    float64
	Connections int // registrations being set up at a time
	// NetworkScanRate is ScanRate for the handshakes from one network (an
	// IPv4 /24 or an IPv6 /64), so that one network cannot use up the
	// budget of all; ScanRate/16 if zero.
	NetworkScanRate float64
	// PerAddress, PerNetwork and PerWide bound the registrations, held or
	// being set up, from one address, from one network (an IPv4 /24 or an
	// IPv6 /64) and from one wide network (an IPv4 /16 or an IPv6 /48), so
	// that nobody fills the forwarder from a few hosts; 16, 64 and 256 if
	// zero. PerProvider bounds them from one IPv6 /32, which holds tens of
	// thousands of /48s; 1024 if zero.
	PerAddress, PerNetwork, PerWide, PerProvider int
	// OverVLESS bounds the registrations, held or being set up, that came
	// over VLESS, which are also charged to their source like the others
	// when the VLESS server knows it; 1024 if zero.
	OverVLESS int
	// Sessions and ClientSessions bound the sessions of one group and of
	// one client address with it; 256 and 32 if zero. A new session past
	// either takes the place of the oldest.
	Sessions, ClientSessions int
}

// DefaultLimits are generous for clipboard texts and small enough that a
// small server keeps many groups.
var DefaultLimits = Limits{
	Groups:         100_000,
	Clients:        16,
	Pending:        64,
	PacketRate:     1000,
	ByteRate:       2 << 20,
	SourceRate:     10,
	ScanRate:       500_000,
	Connections:    256,
	PerAddress:     16,
	PerNetwork:     64,
	PerWide:        256,
	PerProvider:    1024,
	OverVLESS:      1024,
	Sessions:       256,
	ClientSessions: 32,
}

// How long the forwarder remembers a handshake and a session. WireGuard
// drops a session after 180 seconds; its initiator makes a new one every
// 120 seconds while it is in use.
const (
	pendingFor = 10 * time.Second
	sessionFor = 200 * time.Second
	sweepEvery = 10 * time.Second
)

// Forwarder is a running forwarder.
type Forwarder struct {
	udp    *net.UDPConn
	tcp    net.Listener
	tlsCfg *tls.Config
	limits Limits
	logf   func(string, ...any)

	mu        stateMu
	regs      map[string]*reg // by group tag
	versions  *versions       // the newest credential of each group that registers with one
	byID      map[uint64]*reg // by registration ID, for hellos
	byHubEP   map[netip.AddrPort]*reg
	pending   map[clientKey]pending
	byHubIdx  map[uint32]*session
	byClient  map[clientKey]*session
	byAddr    map[netip.AddrPort]map[*reg]int // client addresses and the groups they have handshakes and sessions with
	byInit    map[int][]*reg                  // obfuscated groups by the size of their handshake initiation
	sources   *lru[sourceKey, *bucket]        // SourceRate
	scans     *bucket                         // ScanRate
	netScans  *lru[scanKey, *bucket]          // NetworkScanRate
	from      *budget.Count                   // registrations held or being set up, by source
	setting   int                             // registrations being set up
	overVLESS int                             // registrations over VLESS, held or being set up
	vlessSet  int                             // of them, being set up from an address not known
	mask      [32]byte                        // the key of the hellos' mask, given to every hub
	vless     *vless.Server
	vlessUser func(netip.AddrPort) (string, bool) // vless.Server.User
	vlessCfg  *VLESSConfig
	byVLESS   map[string]*reg // by the group's VLESS user ID
	refused   *refused.List

	closeOnce sync.Once
	done      chan struct{}
	wg        sync.WaitGroup
}

// reg is a hub's registration.
type reg struct {
	tag       string
	key       [32]byte            // the hub's WireGuard public key
	mac1      [32]byte            // mac1Key(key)
	obf       *tunnel.Obfuscation // the group's AmneziaWG settings; nil for plain WireGuard
	vlessID   string              // the group's VLESS user ID; empty without VLESS
	vlessPath string              // the group's own part of the XHTTP path; empty without XHTTP
	id        uint64
	helloKey  [32]byte
	counter   uint64         // the last hello's
	hubEP     netip.AddrPort // where the hub's WireGuard port is reached; zero before its first hello
	seen      chan netip.AddrPort
	clients   map[netip.AddrPort]int // client addresses and their handshakes and sessions
	sessions  map[*session]struct{}  // the group's sessions
	waiting   int                    // handshakes that wait for the hub's answer
	packets   bucket
	bytes     bucket
	closed    bool
	conn      net.Conn // the registration's TLS
	raw       net.Conn // its TCP connection, which closes without waiting, unlike TLS
}

// clientKey names a client's session by the index it chose; indices are
// unique only per hub.
type clientKey struct {
	reg *reg
	idx uint32
}

type pending struct {
	from netip.AddrPort
	at   time.Time
}

// session is a WireGuard session between a client and a hub.
type session struct {
	reg       *reg
	client    netip.AddrPort
	clientIdx uint32
	hubIdx    uint32
	at        time.Time
}

// Config configures a forwarder.
type Config struct {
	Listen string          // the address to listen on, UDP and TCP, such as ":8764"
	Cert   tls.Certificate // the forwarder's own, whose key the hubs pin
	Limits Limits          // DefaultLimits if zero
	VLESS  *VLESSConfig    // nil without VLESS
	// StateFile, if set, is where the forwarder keeps the version of each
	// group's newest credential, under a hash of its tag, so that a hub
	// the group removed cannot register with an older one after a
	// restart; "" keeps them in memory only.
	StateFile string
	// Refused, if set, is the list of groups the operator refuses after an
	// abuse report (docs/relay-budget.md, "Abuse reports"), read again
	// when its file changes; registered hubs of a group put on it are
	// dropped.
	Refused *refused.List
	Logf    func(format string, args ...any)
}

// VLESSConfig configures the forwarder's VLESS, for the clients of hubs
// that ask for it (docs/design.md, "Blocked networks"): over XHTTP behind
// the web server of the forwarder's own site.
type VLESSConfig struct {
	Listen string // the loopback's TCP address to listen on, such as 127.0.0.1:3276
	// XHTTP is the web server in front; it must be set.
	XHTTP *XHTTPConfig
	// Mirror, if set, is the TCP address, host:port, of the mirror of the
	// releases on this server, which the clients of registered groups
	// reach over VLESS for their updates, and nothing else (docs/protocol.md,
	// section 13, "VLESS").
	Mirror string
}

// XHTTPConfig is the web server in front of the forwarder's XHTTP: it ends
// the TLS of the site Host, on TCP Port at the forwarder's address, and
// passes Path to the forwarder's VLESS listener as plain HTTP.
type XHTTPConfig struct {
	Host string // the site's name, which its certificate carries, such as cbb.tools
	Port uint16 // the web server's TCP port, 443
	Path string // the path it passes, such as /AbC-12_xyz0123456
}

// listenPair opens UDP and TCP on the same port of host. Windows reserves
// ranges of ports, for TCP and for UDP apart, that it never hands out but
// that a pick of the other protocol can land in, and its picks run in
// order, so a whole run of them may fall in one range. A port of 0 is
// therefore picked by TCP and by UDP in turn; a pick whose other side is
// refused is given back and another one is tried.
func listenPair(host string, port int) (*net.UDPConn, net.Listener, error) {
	tries := 1
	if port == 0 {
		tries = 40
	}
	var err error
	for i := range tries {
		var udp *net.UDPConn
		var tcp net.Listener
		if i%2 == 0 {
			tcp, udp, err = tcpFirst(host, port)
		} else {
			udp, tcp, err = udpFirst(host)
		}
		if err == nil {
			return udp, tcp, nil
		}
	}
	return nil, nil, err
}

// tcpFirst listens on TCP at port, then on UDP at the same port.
func tcpFirst(host string, port int) (net.Listener, *net.UDPConn, error) {
	tcp, err := net.Listen("tcp", net.JoinHostPort(host, fmt.Sprint(port)))
	if err != nil {
		return nil, nil, err
	}
	udp, err := listenUDP(host, tcp.Addr().(*net.TCPAddr).Port)
	if err != nil {
		_ = tcp.Close()
		return nil, nil, err
	}
	return tcp, udp, nil
}

// udpFirst listens on UDP at a port the system picks, then on TCP at the
// same port.
func udpFirst(host string) (*net.UDPConn, net.Listener, error) {
	udp, err := listenUDP(host, 0)
	if err != nil {
		return nil, nil, err
	}
	tcp, err := net.Listen("tcp", net.JoinHostPort(host, fmt.Sprint(udp.LocalAddr().(*net.UDPAddr).Port)))
	if err != nil {
		_ = udp.Close()
		return nil, nil, err
	}
	return udp, tcp, nil
}

func listenUDP(host string, port int) (*net.UDPConn, error) {
	ua, err := net.ResolveUDPAddr("udp", net.JoinHostPort(host, fmt.Sprint(port)))
	if err != nil {
		return nil, err
	}
	return net.ListenUDP("udp", ua)
}

// Listen opens the forwarder's ports. Serve then runs it.
func Listen(cfg Config) (*Forwarder, error) {
	logf := cfg.Logf
	if logf == nil {
		logf = func(string, ...any) {}
	}
	// The forwarder keeps no logs about the hubs and their clients: what it
	// logs goes without the addresses in it.
	logf = tunnel.Redacted(logf)
	limits := cfg.Limits
	if limits == (Limits{}) {
		limits = DefaultLimits
	}
	ua, err := net.ResolveUDPAddr("udp", cfg.Listen)
	if err != nil {
		return nil, fmt.Errorf("forward: %w", err)
	}
	host, _, err := net.SplitHostPort(cfg.Listen)
	if err != nil {
		return nil, fmt.Errorf("forward: %w", err)
	}
	udp, tcp, err := listenPair(host, ua.Port)
	if err != nil {
		return nil, fmt.Errorf("forward: %w", err)
	}
	f := &Forwarder{
		udp: udp, tcp: tcp, limits: limits, logf: logf,
		regs: map[string]*reg{}, byID: map[uint64]*reg{}, byHubEP: map[netip.AddrPort]*reg{},
		pending: map[clientKey]pending{}, byHubIdx: map[uint32]*session{}, byClient: map[clientKey]*session{},
		byAddr: map[netip.AddrPort]map[*reg]int{}, byInit: map[int][]*reg{},
		sources: newLRU[sourceKey, *bucket](4 * limits.Groups), netScans: newLRU[scanKey, *bucket](4 * limits.Groups),
		refused: cfg.Refused, done: make(chan struct{}),
	}
	if f.versions, err = newVersions(cfg.StateFile, cfg.Cert.PrivateKey); err != nil {
		_ = udp.Close()
		_ = tcp.Close()
		return nil, fmt.Errorf("forward: the state file: %w", err)
	}
	f.versions.logf = logf
	if f.limits.ScanRate <= 0 {
		f.limits.ScanRate = DefaultLimits.ScanRate
	}
	if f.limits.NetworkScanRate <= 0 {
		f.limits.NetworkScanRate = f.limits.ScanRate / 16
	}
	if f.limits.PerAddress <= 0 {
		f.limits.PerAddress = DefaultLimits.PerAddress
	}
	if f.limits.Sessions <= 0 {
		f.limits.Sessions = DefaultLimits.Sessions
	}
	if f.limits.ClientSessions <= 0 {
		f.limits.ClientSessions = DefaultLimits.ClientSessions
	}
	if f.limits.PerNetwork <= 0 {
		f.limits.PerNetwork = DefaultLimits.PerNetwork
	}
	if f.limits.PerWide <= 0 {
		f.limits.PerWide = DefaultLimits.PerWide
	}
	if f.limits.PerProvider <= 0 {
		f.limits.PerProvider = DefaultLimits.PerProvider
	}
	f.from = budget.NewCount(budget.Caps{Address: f.limits.PerAddress, Network: f.limits.PerNetwork, Wide: f.limits.PerWide, Provider: f.limits.PerProvider})
	f.scans = newBucket(f.limits.ScanRate, time.Now())
	if _, err := rand.Read(f.mask[:]); err != nil {
		_ = udp.Close()
		_ = tcp.Close()
		return nil, fmt.Errorf("forward: %w", err)
	}
	if v := cfg.VLESS; v != nil {
		x := v.XHTTP
		if x == nil {
			_ = udp.Close()
			_ = tcp.Close()
			return nil, errors.New("forward: VLESS needs the web server in front for XHTTP")
		}
		if err := tunnel.CheckServerName(x.Host); err != nil {
			_ = udp.Close()
			_ = tcp.Close()
			return nil, fmt.Errorf("forward: %w", err)
		}
		if x.Port == 0 {
			_ = udp.Close()
			_ = tcp.Close()
			return nil, errors.New("forward: the web server's port for XHTTP is missing")
		}
		sc := vless.ServerConfig{Listen: v.Listen, Path: x.Path}
		// VLESS passes the packets to the UDP port, from the loopback.
		to := f.Addr()
		if to.Addr().IsUnspecified() {
			to = netip.AddrPortFrom(netip.MustParseAddr("127.0.0.1"), to.Port())
		}
		sc.To, sc.Mirror, sc.Register = to, v.Mirror, f.registrationOverVLESS
		if f.vless, err = vless.Listen(sc); err != nil {
			_ = udp.Close()
			_ = tcp.Close()
			return nil, fmt.Errorf("forward: %w", err)
		}
		f.vlessCfg, f.byVLESS, f.vlessUser = v, map[string]*reg{}, f.vless.User
	}
	f.tlsCfg = f.serverTLS(cfg.Cert)
	return f, nil
}

// Addr returns the forwarder's UDP address.
func (f *Forwarder) Addr() netip.AddrPort {
	return f.udp.LocalAddr().(*net.UDPAddr).AddrPort()
}

// VLESSPort returns the port of the forwarder's VLESS listener, 0 without
// VLESS.
func (f *Forwarder) VLESSPort() uint16 {
	if f.vless == nil {
		return 0
	}
	return f.vless.Port()
}

// Serve forwards packets and takes registrations until ctx is done or the
// forwarder is closed; when registrations can no longer be taken, it stops
// and answers why.
func (f *Forwarder) Serve(ctx context.Context) error {
	f.wg.Add(3)
	accepting := make(chan error, 1)
	go func() {
		defer f.wg.Done()
		err := f.acceptRegistrations()
		if err != nil {
			f.logf("cbb forward: %v; stopping, for the service to start again", err)
			_ = f.Close()
		}
		accepting <- err
	}()
	go func() {
		defer f.wg.Done()
		f.sweep()
	}()
	go func() {
		defer f.wg.Done()
		select {
		case <-ctx.Done():
			_ = f.Close()
		case <-f.done:
		}
	}()
	err := f.forward()
	_ = f.Close()
	f.wg.Wait()
	if aerr := <-accepting; aerr != nil {
		return aerr
	}
	if ctx.Err() != nil {
		return nil
	}
	return err
}

// Close stops the forwarder; every hub's registration ends with it.
func (f *Forwarder) Close() error {
	f.closeOnce.Do(func() {
		close(f.done)
		_ = f.udp.Close()
		_ = f.tcp.Close()
		if f.vless != nil {
			_ = f.vless.Close()
		}
		f.mu.Lock()
		for _, r := range f.regs {
			_ = r.raw.Close()
		}
		f.mu.Unlock()
		if err := f.versions.flush(); err != nil {
			f.logf("forward: keeping the state: %v", err)
		}
	})
	return nil
}

// forward reads the UDP port and passes each packet on, or drops it.
func (f *Forwarder) forward() error {
	buf := make([]byte, 65536)
	for {
		n, from, err := f.udp.ReadFromUDPAddrPort(buf)
		if err != nil {
			select {
			case <-f.done:
				return nil
			default:
			}
			var ne net.Error
			if errors.As(err, &ne) && ne.Timeout() {
				continue
			}
			return fmt.Errorf("forward: %w", err)
		}
		from = netip.AddrPortFrom(from.Addr().Unmap(), from.Port())
		if to, ok := f.route(from, buf[:n], time.Now()); ok {
			// A packet that cannot go out is lost, as on any network.
			_, _ = f.udp.WriteToUDPAddrPort(buf[:n], to)
		}
	}
}

// route decides where the packet p from goes: to its group's hub, to a
// client of the hub it came from, or nowhere.
func (f *Forwarder) route(from netip.AddrPort, p []byte, now time.Time) (netip.AddrPort, bool) {
	f.mu.Lock()
	defer f.mu.Unlock()
	if h, ok := openHello(&f.mask, p); ok && f.helloLocked(from, h) {
		return netip.AddrPort{}, false
	}
	var buf [initiationSize]byte
	if r := f.byHubEP[from]; r != nil {
		t, m := open(r.obf, p, &buf)
		if t == 0 {
			return netip.AddrPort{}, false
		}
		return f.fromHubLocked(r, t, m, len(p), now)
	}
	return f.fromClientLocked(from, p, &buf, now)
}

// fromHubLocked passes a hub's answer or data, the message m of type t in
// a packet of n bytes, to the client whose index it names. A hub's own
// handshake to a client has nowhere to go: its mac1 is keyed with the
// client's key, which the forwarder does not know; clients make the
// handshakes and keep their sessions fresh.
func (f *Forwarder) fromHubLocked(r *reg, t byte, m []byte, n int, now time.Time) (netip.AddrPort, bool) {
	if !r.take(n, now) {
		return netip.AddrPort{}, false
	}
	ck := clientKey{r, receiverIndex(t, m)}
	switch t {
	case msgResponse:
		pd, ok := f.pending[ck]
		if !ok {
			return netip.AddrPort{}, false
		}
		f.unpendLocked(ck, pd)
		hubIdx := senderIndex(m)
		if old := f.byHubIdx[hubIdx]; old != nil {
			// Another session took the same index; the newer wins, and the
			// older's client makes a new handshake when it hears nothing.
			f.dropSessionLocked(old)
		}
		if old := f.byClient[ck]; old != nil {
			f.dropSessionLocked(old)
		}
		f.roomForSessionLocked(r, pd.from)
		s := &session{reg: r, client: pd.from, clientIdx: ck.idx, hubIdx: hubIdx, at: now}
		f.byHubIdx[hubIdx], f.byClient[ck] = s, s
		r.sessions[s] = struct{}{}
		f.addClientLocked(r, pd.from)
		return pd.from, true
	case msgCookie:
		if pd, ok := f.pending[ck]; ok {
			return pd.from, true
		}
		if s := f.byClient[ck]; s != nil {
			return s.client, true
		}
	case msgData:
		if s := f.byClient[ck]; s != nil {
			return s.client, true
		}
	}
	return netip.AddrPort{}, false
}

// fromClientLocked passes a client's handshake to the hub it is addressed
// to, and its data to the hub of its session. A plain packet is read as
// it is; an obfuscated one with the settings of each obfuscated group the
// address already has a handshake or session with, and a handshake to a new
// group with the settings of each obfuscated group whose handshake
// initiation has the packet's size.
func (f *Forwarder) fromClientLocked(from netip.AddrPort, p []byte, buf *[initiationSize]byte, now time.Time) (netip.AddrPort, bool) {
	if user := f.userOf(from); user != "" {
		return f.fromVLESSLocked(from, user, p, buf, now)
	}
	switch messageType(p) {
	case msgInitiation:
		// A client that has a handshake or a session with its group from
		// this address makes its next handshakes from there too: they are
		// checked against that group first, which costs no share of the
		// scan budget, and charged to that address with that group once
		// their mac1 shows they are meant for it, so that handshakes forged
		// from the address do not spend the client's own.
		for r := range f.byAddr[from] {
			if !r.closed && r.obf == nil && hasMac1(&r.mac1, p) {
				if !f.sourceLocked(from, r.id, now) {
					return netip.AddrPort{}, false
				}
				return f.initiationLocked(from, r, p, len(p), now)
			}
		}
		if !f.sourceLocked(from, 0, now) {
			return netip.AddrPort{}, false
		}
		if !f.scanLocked(from, len(f.regs), now) {
			return netip.AddrPort{}, false
		}
		if r := f.addressedLocked(p); r != nil {
			return f.initiationLocked(from, r, p, len(p), now)
		}
		return netip.AddrPort{}, false
	case msgData:
		if s := f.byHubIdx[receiverIndex(msgData, p)]; s != nil && s.reg.obf == nil {
			return f.dataLocked(s, len(p), now)
		}
	}
	for r := range f.byAddr[from] {
		if r.closed || r.obf == nil {
			continue
		}
		switch t, m := open(r.obf, p, buf); t {
		case msgData:
			if s := f.byHubIdx[receiverIndex(t, m)]; s != nil && s.reg == r {
				return f.dataLocked(s, len(p), now)
			}
		case msgInitiation:
			if hasMac1(&r.mac1, m) {
				if !f.sourceLocked(from, r.id, now) {
					return netip.AddrPort{}, false
				}
				return f.initiationLocked(from, r, m, len(p), now)
			}
		}
	}
	regs := f.byInit[len(p)]
	if len(regs) == 0 || !f.sourceLocked(from, 0, now) || !f.scanLocked(from, len(regs), now) {
		return netip.AddrPort{}, false
	}
	for _, r := range regs {
		if t, m := open(r.obf, p, buf); t == msgInitiation && hasMac1(&r.mac1, m) {
			return f.initiationLocked(from, r, m, len(p), now)
		}
	}
	// A client answers no handshake: the forwarder passes none from a hub.
	return netip.AddrPort{}, false
}

// fromVLESSLocked passes what a client sent over VLESS, whose user ID is
// user: only to the hub of the group that registered that user ID, the one
// group the client may reach. Its handshakes are checked against that group
// alone, so they spend no share of the scan budget, however many groups'
// clients come over VLESS.
func (f *Forwarder) fromVLESSLocked(from netip.AddrPort, user string, p []byte, buf *[initiationSize]byte, now time.Time) (netip.AddrPort, bool) {
	r := f.byVLESS[user]
	if r == nil {
		return netip.AddrPort{}, false
	}
	switch t, m := open(r.obf, p, buf); t {
	case msgInitiation:
		if !f.sourceLocked(from, 0, now) || !hasMac1(&r.mac1, m) {
			return netip.AddrPort{}, false
		}
		return f.initiationLocked(from, r, m, len(p), now)
	case msgData:
		if s := f.byHubIdx[receiverIndex(t, m)]; s != nil && s.reg == r {
			return f.dataLocked(s, len(p), now)
		}
	}
	return netip.AddrPort{}, false
}

// sourceKey is what the per-source handshake limit counts: an address,
// or for what comes over VLESS the group's VLESS user ID, since all of it
// comes from the forwarder's own address; and the group, by its
// registration's ID, of a handshake from an address that already has one
// with it, 0 for any other.
type sourceKey struct {
	addr  netip.Addr
	user  string
	group uint64
}

// scanKey is the same for the budget of one network.
type scanKey struct {
	net  netip.Prefix
	user string
}

// userOf returns the VLESS user ID of the group whose client a packet from
// the address came from over VLESS, "" for any other packet. The
// forwarder's side of VLESS sends each client's packets from a port of
// their own and knows whose they are.
func (f *Forwarder) userOf(from netip.AddrPort) string {
	if f.vlessUser == nil {
		return ""
	}
	u, _ := f.vlessUser(from)
	return u
}

// sourceLocked charges a handshake to the address it came from, or what
// came over VLESS to the group whose user ID let its client in; false
// drops it. It bounds what one address, or the clients of one group over
// VLESS, may make the forwarder look for. The table keeps at most 4 per
// group and drops the source used least recently when it is full; a
// source that falls out starts again with a full bucket, so forged
// addresses cannot keep a real one out.
func (f *Forwarder) sourceLocked(from netip.AddrPort, group uint64, now time.Time) bool {
	k := sourceKey{addr: from.Addr(), user: f.userOf(from), group: group}
	src, ok := f.sources.get(k)
	if !ok {
		src = newBucket(f.limits.SourceRate, now)
		f.sources.add(k, src)
	}
	return src.take(1, now)
}

// network is the network of an address that the forwarder's per-network
// limits count: an IPv4 /24 or an IPv6 /64, where one host usually gets
// a whole /64.
func network(a netip.Addr) netip.Prefix { return budget.Of(a, budget.Network) }

// scanLocked charges a handshake that n groups are checked against to the
// budget of all sources and to that of its network; false drops it. One
// handshake costs a network at most its whole budget, so it still passes
// now and then on a forwarder with more groups than the budget. What comes
// over VLESS has the budget of a network for each
// group's VLESS user ID, so the clients of one group cannot spend that of
// the others. The table is bounded and drops the budget used least
// recently like sourceLocked's.
func (f *Forwarder) scanLocked(from netip.AddrPort, n int, now time.Time) bool {
	k := scanKey{net: network(from.Addr()), user: f.userOf(from)}
	b, ok := f.netScans.get(k)
	if !ok {
		b = newBucket(f.limits.NetworkScanRate, now)
		f.netScans.add(k, b)
	}
	cost := min(float64(n), 2*f.limits.NetworkScanRate)
	if !b.take(cost, now) {
		return false
	}
	if !f.scans.take(float64(n), now) {
		b.tokens += cost
		return false
	}
	return true
}

// initiationLocked passes the handshake initiation m, in a packet of n
// bytes from a client, to the hub of r, and waits for the hub's answer.
func (f *Forwarder) initiationLocked(from netip.AddrPort, r *reg, m []byte, n int, now time.Time) (netip.AddrPort, bool) {
	if !r.hubEP.IsValid() || !r.take(n, now) {
		return netip.AddrPort{}, false
	}
	if _, known := r.clients[from]; !known && len(r.clients) >= f.limits.Clients {
		return netip.AddrPort{}, false
	}
	ck := clientKey{r, senderIndex(m)}
	if old, again := f.pending[ck]; again {
		f.unpendLocked(ck, old)
	} else if r.waiting >= f.limits.Pending {
		return netip.AddrPort{}, false
	}
	f.pending[ck] = pending{from: from, at: now}
	f.addClientLocked(r, from)
	r.waiting++
	return r.hubEP, true
}

// dataLocked passes a client's data of n bytes to the hub of its session.
func (f *Forwarder) dataLocked(s *session, n int, now time.Time) (netip.AddrPort, bool) {
	if !s.reg.hubEP.IsValid() || !s.reg.take(n, now) {
		return netip.AddrPort{}, false
	}
	return s.reg.hubEP, true
}

// addClientLocked counts a handshake or session of the client at a with
// the group of r.
func (f *Forwarder) addClientLocked(r *reg, a netip.AddrPort) {
	r.clients[a]++
	regs := f.byAddr[a]
	if regs == nil {
		regs = map[*reg]int{}
		f.byAddr[a] = regs
	}
	regs[r]++
}

// removeClientLocked forgets one handshake or session of the client at a
// with the group of r.
func (f *Forwarder) removeClientLocked(r *reg, a netip.AddrPort) {
	r.clients[a]--
	if r.clients[a] <= 0 {
		delete(r.clients, a)
	}
	regs := f.byAddr[a]
	regs[r]--
	if regs[r] <= 0 {
		delete(regs, r)
	}
	if len(regs) == 0 {
		delete(f.byAddr, a)
	}
}

// addressedLocked returns the registration of a plain group whose hub the
// handshake initiation p is addressed to, or nil. It costs one keyed
// BLAKE2s per plain group.
func (f *Forwarder) addressedLocked(p []byte) *reg {
	for _, r := range f.regs {
		if r.obf == nil && hasMac1(&r.mac1, p) {
			return r
		}
	}
	return nil
}

// helloLocked takes a hub's hello h, without its mask: the hub's WireGuard
// port is where it came from. It tells whether h was a hello of a hub.
func (f *Forwarder) helloLocked(from netip.AddrPort, h []byte) bool {
	id, counter := readHello(h)
	r := f.byID[id]
	if r == nil || !checkHello(&r.helloKey, h) {
		return false
	}
	if counter <= r.counter {
		return true
	}
	r.counter = counter
	if r.hubEP == from {
		return true
	}
	// A hello proves its registration, not where it comes from: it does
	// not take the address of another group's hub, which keeps it until
	// its own next hello moves it, nor that of a client with handshakes or
	// sessions here.
	if other := f.byHubEP[from]; other != nil && other != r {
		return true
	}
	if len(f.byAddr[from]) > 0 {
		return true
	}
	delete(f.byHubEP, r.hubEP)
	r.hubEP = from
	f.byHubEP[from] = r
	select {
	case r.seen <- from:
	default:
	}
	return true
}

// roomForSessionLocked makes room for one more session of the client at
// a with the group of r: past the group's or the address's bound, the
// oldest such session goes, as a session whose index another took does.
func (f *Forwarder) roomForSessionLocked(r *reg, a netip.AddrPort) {
	for {
		var oldest, oldestOfClient *session
		ofClient := 0
		for s := range r.sessions {
			if oldest == nil || s.at.Before(oldest.at) {
				oldest = s
			}
			if s.client == a {
				ofClient++
				if oldestOfClient == nil || s.at.Before(oldestOfClient.at) {
					oldestOfClient = s
				}
			}
		}
		switch {
		case ofClient >= f.limits.ClientSessions:
			f.dropSessionLocked(oldestOfClient)
		case len(r.sessions) >= f.limits.Sessions:
			f.dropSessionLocked(oldest)
		default:
			return
		}
	}
}

// dropSessionLocked forgets a session.
func (f *Forwarder) dropSessionLocked(s *session) {
	delete(s.reg.sessions, s)
	if f.byHubIdx[s.hubIdx] == s {
		delete(f.byHubIdx, s.hubIdx)
	}
	ck := clientKey{s.reg, s.clientIdx}
	if f.byClient[ck] == s {
		delete(f.byClient, ck)
	}
	f.removeClientLocked(s.reg, s.client)
}

// dropRegLocked forgets a registration and everything of its group.
func (f *Forwarder) dropRegLocked(r *reg) {
	if r.closed {
		return
	}
	r.closed = true
	if f.regs[r.tag] == r {
		delete(f.regs, r.tag)
	}
	delete(f.byID, r.id)
	if r.vlessID != "" && f.byVLESS[r.vlessID] == r {
		delete(f.byVLESS, r.vlessID)
		_ = f.vless.RemoveUser(r.vlessID)
	}
	if r.vlessPath != "" {
		f.vless.RemovePath(r.vlessPath)
	}
	if r.obf != nil {
		f.byInit[initSize(r.obf)] = slices.DeleteFunc(f.byInit[initSize(r.obf)], func(o *reg) bool { return o == r })
		if len(f.byInit[initSize(r.obf)]) == 0 {
			delete(f.byInit, initSize(r.obf))
		}
	}
	if f.byHubEP[r.hubEP] == r {
		delete(f.byHubEP, r.hubEP)
	}
	r.hubEP = netip.AddrPort{}
	for ck, pd := range f.pending {
		if ck.reg == r {
			f.unpendLocked(ck, pd)
		}
	}
	for s := range r.sessions {
		f.dropSessionLocked(s)
	}
	_ = r.raw.Close()
}

// reloadRefused reads the list of refused groups again when its file
// changed, and drops the registrations of the groups now on it.
func (f *Forwarder) reloadRefused() {
	changed, err := f.refused.Reload()
	if err != nil {
		f.logf("forward: the list of refused groups, kept as it was: %v", err)
	}
	if !changed {
		return
	}
	f.logf("forward: the list of refused groups has %d now", f.refused.Len())
	f.mu.Lock()
	defer f.mu.Unlock()
	for tag, r := range f.regs {
		if f.refused.Refused(tag) {
			// Its registration's goroutine drops it once the
			// connection is gone.
			_ = r.raw.Close()
		}
	}
}

// sweep forgets old handshakes, sessions and sources.
func (f *Forwarder) sweep() {
	t := time.NewTicker(sweepEvery)
	defer t.Stop()
	for {
		select {
		case <-f.done:
			return
		case now := <-t.C:
			f.sweepAt(now)
		}
	}
}

func (f *Forwarder) sweepAt(now time.Time) {
	f.reloadRefused()
	f.mu.Lock()
	defer f.mu.Unlock()
	for ck, pd := range f.pending {
		if now.Sub(pd.at) > pendingFor {
			f.unpendLocked(ck, pd)
		}
	}
	for _, s := range f.byHubIdx {
		if now.Sub(s.at) > sessionFor {
			f.dropSessionLocked(s)
		}
	}
	f.sources.sweep(func(b *bucket) bool { return b.full(now) })
	f.netScans.sweep(func(b *bucket) bool { return b.full(now) })
}

// unpendLocked forgets a handshake that waited for the hub.
func (f *Forwarder) unpendLocked(ck clientKey, pd pending) {
	delete(f.pending, ck)
	r := ck.reg
	r.waiting--
	f.removeClientLocked(r, pd.from)
}

// take charges a packet of n bytes to the group; false drops it.
func (r *reg) take(n int, now time.Time) bool {
	return r.packets.take(1, now) && r.bytes.take(float64(n), now)
}

// bucket is a token bucket: rate tokens a second, up to two seconds' worth.
type bucket struct {
	rate, tokens float64
	at           time.Time
}

// lru is a table of at most max entries that drops the one used least
// recently when a new one comes, so that a flood of new keys cannot keep a
// genuine one out.
type lru[K comparable, V any] struct {
	m   map[K]*list.Element
	l   *list.List // front: most recently used
	max int
}

type lruEntry[K comparable, V any] struct {
	k K
	v V
}

func newLRU[K comparable, V any](max int) *lru[K, V] {
	return &lru[K, V]{m: map[K]*list.Element{}, l: list.New(), max: max}
}

func (t *lru[K, V]) len() int { return len(t.m) }

func (t *lru[K, V]) get(k K) (v V, ok bool) {
	e := t.m[k]
	if e == nil {
		return v, false
	}
	t.l.MoveToFront(e)
	return e.Value.(*lruEntry[K, V]).v, true
}

// add stores v under k, which is not in the table.
func (t *lru[K, V]) add(k K, v V) {
	if t.max > 0 && len(t.m) >= t.max {
		if e := t.l.Back(); e != nil {
			delete(t.m, e.Value.(*lruEntry[K, V]).k)
			t.l.Remove(e)
		}
	}
	t.m[k] = t.l.PushFront(&lruEntry[K, V]{k, v})
}

// sweep deletes the entries whose value drop says so.
func (t *lru[K, V]) sweep(drop func(V) bool) {
	for e := t.l.Back(); e != nil; {
		prev := e.Prev()
		if en := e.Value.(*lruEntry[K, V]); drop(en.v) {
			delete(t.m, en.k)
			t.l.Remove(e)
		}
		e = prev
	}
}

func newBucket(rate float64, now time.Time) *bucket {
	return &bucket{rate: rate, tokens: 2 * rate, at: now}
}

func (b *bucket) fill(now time.Time) {
	b.tokens = min(2*b.rate, b.tokens+now.Sub(b.at).Seconds()*b.rate)
	b.at = now
}

func (b *bucket) take(n float64, now time.Time) bool {
	b.fill(now)
	if b.tokens < n {
		return false
	}
	b.tokens -= n
	return true
}

func (b *bucket) full(now time.Time) bool {
	b.fill(now)
	return b.tokens >= 2*b.rate
}

// Stats counts what the forwarder holds now, for a debug log: no group,
// device or address is in it.
type Stats struct {
	Groups, Sessions, Waiting int
}

// Stats returns what the forwarder holds now.
func (f *Forwarder) Stats() Stats {
	f.mu.Lock()
	defer f.mu.Unlock()
	return Stats{Groups: len(f.regs), Sessions: len(f.byHubIdx), Waiting: len(f.pending)}
}

// stateMu guards the forwarder's state. A test may set changed, a
// condition on the mutex itself, to wait for the state to change: every
// Unlock wakes its waiters, which see the state under the lock.
type stateMu struct {
	sync.Mutex
	changed *sync.Cond
}

// Unlock wakes the waiters of changed, if set, and unlocks.
func (m *stateMu) Unlock() {
	if m.changed != nil {
		m.changed.Broadcast()
	}
	m.Mutex.Unlock()
}
