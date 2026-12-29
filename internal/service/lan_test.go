// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"context"
	"encoding/base64"
	"io"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// startMember starts a service that is one device of the ready-made test
// group: host, one or two. It knows the others by -peer alone.
func startMember(t *testing.T, device string, args ...string) *testService {
	t.Helper()
	return startMemberEnv(t, device, nil, append(args, "-no-mdns")...)
}

// startFinder starts such a service that looks for the others by mDNS.
func startFinder(t *testing.T, device string, args ...string) *testService {
	t.Helper()
	return startMemberEnv(t, device, nil, args...)
}

// startMemberEnv starts such a service with env added to its environment.
func startMemberEnv(t *testing.T, device string, env []string, args ...string) *testService {
	t.Helper()
	bin := rustService(t)
	dir, err := os.MkdirTemp("", "cb")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	return start(t, bin, device, dir, append(env, "CBB_TEST_GROUP="+device, "CBB_TPM=off"), args...)
}

// startTwo starts the host and another device of the group and waits until
// they are connected; the other has env added to its environment.
func startTwo(t *testing.T, env ...string) (host, one *testService) {
	t.Helper()
	host = startMember(t, "host", "-port", "0")
	one = startMemberEnv(t, "one", env, "-no-mdns", "-no-listen", "-peer", host.addr(t))
	online(t, host, one)
	return host, one
}

// nameOf is the name under which s lists other, or itself.
func (s *testService) nameOf(t *testing.T, other *testService) string {
	t.Helper()
	d := s.device(t, other.status(t).Device)
	if d == nil {
		t.Fatalf("%s does not list %s", s.name, other.name)
	}
	return d.Name
}

// device is the device with this ID as s lists it, nil without one.
func (s *testService) device(t *testing.T, id string) *control.Device {
	t.Helper()
	all := s.must(t, control.Header{Op: control.OpDevices}, "").Devices
	i := slices.IndexFunc(all, func(d control.Device) bool { return d.ID == id })
	if i < 0 {
		return nil
	}
	return &all[i]
}

// restartMember starts a service again with other arguments.
func restartMember(t *testing.T, s *testService, args ...string) *testService {
	t.Helper()
	s.stop()
	s.args = append(args, "-no-mdns")
	return restartService(t, s)
}

// addr is where the service takes the other devices.
func (s *testService) addr(t *testing.T) string {
	t.Helper()
	// It opens once the service knows its networks. A computer with no
	// private address opens none.
	port := 0
	waitFor(t, s.name+" has a port", func() bool {
		port = s.status(t).Port
		return port != 0
	})
	return net.JoinHostPort("127.0.0.1", strconv.Itoa(port))
}

// online waits until each service is connected to all the others.
func online(t *testing.T, all ...*testService) {
	t.Helper()
	for _, s := range all {
		waitUpTo(t, 30*time.Second, s.name+" is connected", func() bool { return len(s.status(t).Peers) == len(all)-1 })
	}
}

// groupTime is what a device logs when it takes the time of the group.
var groupTime = regexp.MustCompile(`the time of the group is (-?\d+) ms ahead of this device's`)

// untilNewer waits until a copy that the host makes now is newer than one that
// s made before. Two copies made within the error of the clocks may stand in
// the other order (docs/bus-exchange.md, "Which copy is current"). The services
// of a test have one clock, so what s adds to it is that error.
func (s *testService) untilNewer(t *testing.T) {
	t.Helper()
	made := time.Now()
	var last []string
	waitFor(t, s.name+" has the time of the group", func() bool {
		s.logMu.Lock()
		defer s.logMu.Unlock()
		for _, l := range s.lines {
			if m := groupTime.FindStringSubmatch(l); m != nil {
				last = m
			}
		}
		return last != nil
	})
	ms, err := strconv.Atoi(last[1])
	if err != nil {
		t.Fatal(err)
	}
	// Two milliseconds more, since both copies count whole ones.
	time.Sleep(time.Until(made.Add(time.Duration(ms+2) * time.Millisecond)))
}

// exchange copies on each service what every other one then has.
func exchange(t *testing.T, all ...*testService) {
	t.Helper()
	for _, from := range all {
		text := "from " + from.name + " at " + time.Now().String()
		from.must(t, control.Header{Op: control.OpCopy}, text)
		for _, to := range all {
			waitFor(t, to.name+" has the copy "+text, func() bool { return to.paste(t) == text })
		}
	}
}

// freeAddr is an address of this computer where nobody listens now.
func freeAddr(t *testing.T) string {
	t.Helper()
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = ln.Close() }()
	return ln.Addr().String()
}

func portOf(t *testing.T, addr string) string {
	t.Helper()
	_, port, err := net.SplitHostPort(addr)
	if err != nil {
		t.Fatal(err)
	}
	return port
}

// TestListenDialed: a device that knows nobody's address is reached by the
// one that knows its own, and the two exchange copies both ways.
func TestListenDialed(t *testing.T) {
	host := startMember(t, "host", "-port", "0")
	one := startMember(t, "one", "-no-listen", "-peer", host.addr(t))
	online(t, host, one)
	exchange(t, host, one)
	if p := one.status(t).Port; p != 0 {
		t.Errorf("the device that opens no port says %d", p)
	}
}

// TestDevicesFindEachOther: devices that know nobody's address find each
// other, and again after one has started anew at another port. The names they
// show on the network are of that start alone.
func TestDevicesFindEachOther(t *testing.T) {
	host := startFinder(t, "host", "-port", "0")
	one := startFinder(t, "one", "-port", "0")
	online(t, host, one)
	exchange(t, host, one)
	two := startFinder(t, "two", "-port", "0")
	online(t, host, one, two)
	exchange(t, host, one, two)
	one = restartService(t, one)
	online(t, host, one, two)
	exchange(t, host, one, two)
}

// TestAvahiFindsTheService: avahi and the service share the mDNS port, and
// avahi shows the service's port under a name that is no device's, with the
// version and the marks alone.
func TestAvahiFindsTheService(t *testing.T) {
	if os.Getenv("CBB_TEST_AVAHI") == "" {
		t.Skip("set CBB_TEST_AVAHI to run it beside a running avahi-daemon")
	}
	host := startFinder(t, "host", "-port", "0")
	port := portOf(t, host.addr(t))
	one := startFinder(t, "one", "-port", "0")
	online(t, host, one)
	random := regexp.MustCompile(`^=;[^;]*;IPv[46];[0-9a-f]{16};_cbb\._tcp;local;[0-9a-f]{16}\.local;[^;]*;` + port + `;(?:"m=[0-9A-Za-z_-]{64}" "v=3"|"v=3" "m=[0-9A-Za-z_-]{64}")$`)
	var out []byte
	waitFor(t, "avahi finds the service", func() bool {
		out = avahiBrowse(t)
		return slices.ContainsFunc(strings.Split(string(out), "\n"), random.MatchString)
	})
	if id := host.status(t).Device; strings.Contains(string(out), id[:8]) {
		t.Errorf("the device's ID is on the network:\n%s", out)
	}
	host.stop()
	waitFor(t, "the service says goodbye", func() bool {
		out = avahiBrowse(t)
		return !strings.Contains(string(out), ";"+port+";")
	})
}

// avahiBrowse asks avahi for the services of CBB. The tool ends by itself
// within seconds; one that hangs is stopped, and the wait around it asks again
// and in the end says what it heard.
func avahiBrowse(t *testing.T) []byte {
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	out, err := exec.CommandContext(ctx, "avahi-browse", "-prt", "_cbb._tcp").CombinedOutput()
	if err != nil {
		t.Logf("avahi-browse: %v (%v)", err, ctx.Err())
	}
	return out
}

// TestStrangeNetwork: where a device never met its group it looks for the
// others, but opens no port and is not found. So two of them do not meet
// until the person says on one that the group is there; the other one, which
// still opens no port, then finds it.
func TestStrangeNetwork(t *testing.T) {
	strange := func(name string) *testService {
		d := startFinder(t, name, "-port", "0")
		d.addr(t)
		d.stop()
		// A list of networks without this one.
		list := `{"key":"` + base64.StdEncoding.EncodeToString(make([]byte, 32)) + `","known":[]}`
		if err := os.WriteFile(filepath.Join(d.dir, "networks.json"), []byte(list), 0o600); err != nil {
			t.Fatal(err)
		}
		return restartService(t, d)
	}
	host, one := strange("host"), strange("one")
	for _, d := range []*testService{host, one} {
		waitFor(t, "the device knows that the network is strange", func() bool { return len(d.status(t).Quiet) > 0 })
	}
	time.Sleep(3 * time.Second)
	for _, d := range []*testService{host, one} {
		s := d.status(t)
		if s.Port != 0 || len(s.Peers) != 0 {
			t.Errorf("in a strange network: port %d, connected to %v", s.Port, s.Peers)
		}
		if len(s.Why) != 1 || s.Why[0].Code != "new_network" {
			t.Errorf("why: %+v", s.Why)
		}
	}
	host.must(t, control.Header{Op: "network"}, "")
	online(t, host, one)
	if q := host.status(t).Quiet; len(q) != 0 {
		t.Errorf("still strange: %v", q)
	}
	if s := one.status(t); s.Port != 0 || len(s.Quiet) == 0 {
		t.Errorf("the other one: port %d, strange %v", s.Port, s.Quiet)
	}
	host = restartService(t, host)
	online(t, host, one)
}

// TestFallbackDial: of two devices that look for each other one has an
// address where nobody answers, as behind a firewall; the other one's way
// connects them.
func TestFallbackDial(t *testing.T) {
	host := startMember(t, "host", "-port", "0", "-peer", freeAddr(t))
	one := startMember(t, "one", "-port", "0", "-peer", host.addr(t))
	online(t, host, one)
	exchange(t, host, one)
	if !host.logged("no connection to ") {
		t.Error("the log does not say that nobody answers")
	}
}

// TestRestartWithANewPort: a device that starts again at another port is
// connected again, while the other one still looks for it at the old one.
func TestRestartWithANewPort(t *testing.T) {
	one := startMember(t, "one", "-port", "0")
	was := one.addr(t)
	host := startMember(t, "host", "-port", "0", "-peer", was)
	online(t, host, one)
	one = restartMember(t, one, "-port", "0", "-peer", host.addr(t))
	if one.addr(t) == was {
		t.Fatalf("it is at %s again", was)
	}
	online(t, host, one)
	exchange(t, host, one)
}

// TestPortTaken: another program at the port keeps no device from its group.
func TestPortTaken(t *testing.T) {
	ln, err := net.Listen("tcp", ":0")
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = ln.Close() }()
	taken := portOf(t, ln.Addr().String())
	host := startMember(t, "host", "-port", taken)
	if portOf(t, host.addr(t)) == taken || !host.logged("port "+taken+" is not free") {
		t.Errorf("with port %s taken the service is at %s", taken, host.addr(t))
	}
	online(t, host, startMember(t, "one", "-peer", host.addr(t), "-no-listen"))
}

// TestOneConnectionBetweenTwo: two devices that connect to each other keep
// one connection.
func TestOneConnectionBetweenTwo(t *testing.T) { steady(t, "host", "one") }

// TestAloneSteadyPeers: so do three, each given the other two.
func TestAloneSteadyPeers(t *testing.T) { steady(t, "host", "one", "two") }

// steady runs the devices, each of which looks for all the others, through
// proxies that count the connections: in the end each two have one, over
// which copies go, and nobody connects again.
func steady(t *testing.T, devices ...string) {
	t.Helper()
	proxies := make([]*countingProxy, len(devices))
	for i := range devices {
		proxies[i] = newCountingProxy(t)
	}
	all := make([]*testService, len(devices))
	for i, d := range devices {
		// The service takes a port itself: one chosen before may be gone by then, to a
		// connection that another service makes.
		args := []string{"-port", "0"}
		for j, p := range proxies {
			if j != i {
				args = append(args, "-peer", p.addr())
			}
		}
		all[i] = startMember(t, d, args...)
		to := all[i].addr(t)
		proxies[i].to.Store(&to)
	}
	online(t, all...)
	pairs := len(devices) * (len(devices) - 1) / 2
	live := func() (n int) {
		for _, p := range proxies {
			n += int(p.live.Load())
		}
		return n
	}
	made := func() (n []int64) {
		for _, p := range proxies {
			n = append(n, p.count.Load())
		}
		return n
	}
	// Each connects once to each address it was given, since only then does
	// it learn whose it is; of two connections one stays.
	var before []int64
	waitUpTo(t, time.Minute, "one connection for each two", func() bool {
		before = made()
		all := !slices.ContainsFunc(before, func(n int64) bool { return n < int64(len(devices)-1) })
		return all && live() == pairs
	})
	exchange(t, all...)
	// A device that looked for one it is connected to would do so every
	// second.
	time.Sleep(3 * time.Second)
	exchange(t, all...)
	if after := made(); live() != pairs || !slices.Equal(before, after) {
		t.Errorf("%d connections for %d devices; made %v, then %v", live(), len(devices), before, after)
	}
}

// countingProxy passes TCP connections on to a service's port and counts
// them: those it passes on now, and all it ever took.
type countingProxy struct {
	ln net.Listener
	// Where the service is; until it is there a connection ends at once.
	to          atomic.Pointer[string]
	live, count atomic.Int64
}

func newCountingProxy(t *testing.T) *countingProxy {
	t.Helper()
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	p := &countingProxy{ln: ln}
	t.Cleanup(func() { _ = ln.Close() })
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			go p.pass(c)
		}
	}()
	return p
}

func (p *countingProxy) pass(c net.Conn) {
	defer func() { _ = c.Close() }()
	to := p.to.Load()
	if to == nil {
		return
	}
	up, err := net.DialTimeout("tcp", *to, 5*time.Second)
	if err != nil {
		return
	}
	defer func() { _ = up.Close() }()
	p.count.Add(1)
	p.live.Add(1)
	defer p.live.Add(-1)
	done := make(chan struct{}, 2)
	pipe := func(dst, src net.Conn) {
		_, _ = io.Copy(dst, src)
		if tc, ok := dst.(*net.TCPConn); ok {
			_ = tc.CloseWrite()
		}
		done <- struct{}{}
	}
	go pipe(up, c)
	go pipe(c, up)
	<-done
	<-done
}

func (p *countingProxy) addr() string { return p.ln.Addr().String() }
