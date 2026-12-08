// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"context"
	"crypto/ecdh"
	"crypto/hkdf"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	mrand "math/rand/v2"
	"net"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/forward"
	"github.com/HunterEwok/cbb/internal/relay"
	"github.com/HunterEwok/cbb/internal/tunnel"
	"github.com/HunterEwok/cbb/internal/vless/vlesstest"
)

// syncOverInternetOff turns sync over the internet off on s and takes back
// the admins' leave to make it a hub, both on from the join (D-152), as
// its user does.
func syncOverInternetOff(t *testing.T, s *testService) {
	t.Helper()
	for _, h := range []control.Header{{Op: control.OpAway, Name: "off"}, {Op: "hub_allow", Name: "off"}} {
		if _, err := s.do(t, h, ""); err != nil {
			t.Fatalf("%s on %s: %v", h.Op, s.name, err)
		}
	}
}

// tunnelPaused reports whether s keeps its tunnel state with sync over the
// internet off: the keys and the hubs' offers stay, marked paused (D-150).
func tunnelPaused(t *testing.T, s *testService) bool {
	t.Helper()
	raw, err := os.ReadFile(filepath.Join(s.dir, tunnel.StateFile))
	if err != nil {
		t.Errorf("%s's tunnel state: %v", s.name, err)
		return false
	}
	var kept struct {
		Paused bool `json:"paused"`
	}
	if err := json.Unmarshal(raw, &kept); err != nil {
		t.Errorf("%s's tunnel state: %v", s.name, err)
	}
	return kept.Paused
}

func tunnelState(t *testing.T, s *testService) *tunnel.State {
	t.Helper()
	// On Windows a read fails for a moment while the service replaces the
	// file (a sharing violation), so a failed read is tried again.
	var err error
	for range 50 {
		var st *tunnel.State
		if st, err = tunnel.LoadState(s.dir); err == nil {
			return st
		}
		time.Sleep(20 * time.Millisecond)
	}
	t.Fatal(err)
	return nil
}

// turnTunnelOn writes a tunnel state, as cbb will when the user turns sync
// over the internet on.
func turnTunnelOn(t *testing.T, s *testService) {
	t.Helper()
	st, err := tunnel.NewState()
	if err != nil {
		t.Fatal(err)
	}
	if err := st.Save(s.dir); err != nil {
		t.Fatal(err)
	}
}

// nameHubs has root, the group's root, name the group's hubs (cbb global hubs),
// which on the records of 0.6 comes before a device serves as one.
func nameHubs(t *testing.T, root *testService, names ...string) {
	t.Helper()
	if _, err := root.do(t, control.Header{Op: control.OpHubs, Hubs: names}, ""); err != nil {
		t.Fatal(err)
	}
}

// keyToward is the public WireGuard key st's device uses toward the hub
// hubID on the records of 0.6: an X25519 key from HKDF-SHA256 of its
// tunnel key with the info "cbb tunnel key v1" and the hub's device ID
// (cbb_core::hubkey::key_for).
func keyToward(t *testing.T, st *tunnel.State, hubID string) []byte {
	t.Helper()
	id, err := hex.DecodeString(hubID)
	if err != nil {
		t.Fatal(err)
	}
	k, err := hkdf.Key(sha256.New, st.Key[:], nil, "cbb tunnel key v1"+string(id), 32)
	if err != nil {
		t.Fatal(err)
	}
	priv, err := ecdh.X25519().NewPrivateKey(k)
	if err != nil {
		t.Fatal(err)
	}
	return priv.PublicKey().Bytes()
}

// TestTunnelKeys checks that the hub admits the tunnel key of each member
// it meets, that each member and the hub agree on a preshared key toward it
// (on the records of 0.6 each member's keys toward a hub, `toward`, and the
// hub's of each member, `held`), and that the hub drops a member the group
// removes.
func TestTunnelKeys(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	deck := startService(t, &h, "deck")
	laptop := startService(t, &h, "laptop")
	for _, s := range []*testService{pi, deck, laptop} {
		turnTunnelOn(t, s)
	}
	pairWith(t, pi, deck)
	pairWith(t, pi, laptop)
	nameHubs(t, pi, "pi")

	// Make the pi the hub, as cbb global hub does.
	port := freeUDP(t)
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: port, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", port)}}, ""); err != nil {
		t.Fatal(err)
	}
	st := tunnelState(t, pi)
	if st.Group == "" {
		t.Fatal("the tunnel state names no group")
	}
	piID := pi.status(t).Device
	hubKey := st.Key.Public()

	for _, s := range []*testService{deck, laptop} {
		dev := s.status(t).Device
		waitUpTo(t, 30*time.Second, s.name+" keeps the hub's offer and the hub its key", func() bool {
			_, held := tunnelState(t, pi).Held[dev]
			return tunnelState(t, s).Hub(piID) != nil && held
		})
		mine := tunnelState(t, s)
		if got := mine.Hub(piID).PublicKey; got != hubKey {
			t.Errorf("%s keeps hub key %x, want %x", s.name, got, hubKey)
		}
		held := tunnelState(t, pi).Held[dev]
		if pub := keyToward(t, mine, piID); !bytes.Equal(held.Key, pub) {
			t.Errorf("the hub keeps %s with another key", s.name)
		}
		var shared bool
		for _, sent := range mine.Toward[piID].Sent {
			for _, got := range held.Received {
				shared = shared || bytes.Equal(sent, got)
			}
		}
		if !shared {
			t.Errorf("the hub and %s share no preshared key", s.name)
		}
	}
	if n := len(tunnelState(t, pi).Held); n != 2 {
		t.Errorf("the hub keeps %d members, want 2", n)
	}
	if len(tunnelState(t, pi).Hubs) != 0 {
		t.Error("the hub keeps an offer of its own")
	}

	// Any computer may be a hub: the deck making itself one in its own
	// state is one, and the laptop keeps its offer beside the pi's.
	laptopID := laptop.status(t).Device
	deckID := deck.status(t).Device
	deck.stop()
	dst := tunnelState(t, deck)
	dst.IsHub, dst.Hubs = true, nil
	if err := dst.Save(deck.dir); err != nil {
		t.Fatal(err)
	}
	deck = restartService(t, &h, deck)
	waitUpTo(t, 30*time.Second, "the deck meets the laptop again", func() bool {
		for _, p := range deck.status(t).Peers {
			if p.ID == laptopID {
				return true
			}
		}
		return false
	})
	// A copy from the deck comes after whatever the deck offered.
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "from the deck"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the laptop has the deck's copy", func() bool { return laptop.paste(t) == "from the deck" })
	waitUpTo(t, 30*time.Second, "the laptop keeps the deck's offer", func() bool {
		st := tunnelState(t, laptop)
		return st.Hub(piID) != nil && st.Hub(deckID) != nil
	})

	// Removing the laptop drops it from the hub.
	if _, err := pi.do(t, control.Header{Op: control.OpRemove, Device: "laptop"}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the hub drops the laptop", func() bool {
		_, held := tunnelState(t, pi).Held[laptopID]
		return !held
	})
}

// TestAwayOffCommand checks that an admin turns sync over the internet off on
// another member with an away-off command (cbb global off -on), which keeps
// its keys paused (D-150), and that a member that is no admin sends none.
func TestAwayOffCommand(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	deck := startService(t, &h, "deck")
	turnTunnelOn(t, deck)
	pairWith(t, pi, deck)
	waitFor(t, "connected", func() bool { return len(pi.status(t).Peers) == 1 })
	if st := deck.status(t); st.Away == nil {
		t.Fatal("sync over the internet is not on on the deck")
	}
	if _, err := deck.do(t, control.Header{Op: control.OpAway, Name: "off", Device: "pi"}, ""); err == nil || !strings.Contains(err.Error(), "only an admin") {
		t.Errorf("the deck turned it off on the pi: %v", err)
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "off", Device: "deck"}, ""); err != nil {
		t.Fatal(err)
	}
	if st := deck.status(t); st.Away != nil {
		t.Errorf("away is still on on the deck: %+v", st.Away)
	}
	if !tunnelPaused(t, deck) {
		t.Error("the deck's tunnel state is not paused")
	}
}

// TestTunnelOffByDefault checks a member where sync over the internet is
// off (on from the join, D-152, until its user turns it off): it keeps its
// tunnel keys paused and still offers its key to the group's hub, so that it
// knows its hub when it is turned on again (D-150), yet shows sync over the
// internet off and goes through no tunnel.
func TestTunnelOffByDefault(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	deck := startService(t, &h, "deck")
	turnTunnelOn(t, pi)
	pairWith(t, pi, deck)
	if _, err := deck.do(t, control.Header{Op: control.OpAway, Name: "off"}, ""); err != nil {
		t.Fatal(err)
	}

	// The pi becomes a hub that holds no key yet, and meets the deck again.
	pi.stop()
	st := tunnelState(t, pi)
	st.IsHub = true
	st.Held = nil
	if err := st.Save(pi.dir); err != nil {
		t.Fatal(err)
	}
	pi = restartService(t, &h, pi)
	deckID := deck.status(t).Device
	waitUpTo(t, 30*time.Second, "the hub holds the deck's key", func() bool {
		_, ok := tunnelState(t, pi).Held[deckID]
		return ok
	})
	if a := deck.status(t).Away; a != nil {
		t.Errorf("sync over the internet shows on on the deck: %+v", a)
	}
	if !tunnelPaused(t, deck) {
		t.Error("the deck's tunnel state is not paused")
	}
}

// TestAwayFromHome turns sync over the internet on, makes the pi the hub, and
// checks that the deck, once on another network, syncs with it through the
// tunnel, and that turning it off forgets the keys.
func TestAwayFromHome(t *testing.T) {
	t.Setenv("CBB_DEBUG", "1") // WireGuard's messages in the log, if it fails
	var h hub
	pi := startService(t, &h, "pi")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, deck)
	nameHubs(t, pi, "pi")

	if _, err := deck.do(t, control.Header{Op: control.OpAway, Name: "on"}, ""); err == nil || !strings.Contains(err.Error(), "consent") {
		t.Errorf("away on without consent: %v", err)
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Addrs: []string{"127.0.0.1:1"}}, ""); err == nil {
		t.Error("a hub while sync over the internet is off")
	}
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	port := freeUDP(t)
	m, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: port, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", port)}}, "")
	if err != nil {
		t.Fatal(err)
	}
	if a := m.Status.Away; a == nil || !a.Hub || a.Port != port || a.Error != "" {
		t.Fatalf("the hub's status: %+v", a)
	}
	piID := pi.status(t).Device
	waitFor(t, "the deck keeps the hub's offer", func() bool {
		a := deck.status(t).Away
		return a != nil && a.HubDevice == piID
	})

	// The deck leaves the local network: it reaches the pi only through
	// the tunnel.
	deckID := deck.status(t).Device
	deck.stop()
	h.hide(deckID)
	deck = restartService(t, &h, deck)
	// A first WireGuard handshake that is lost is sent again after the
	// rekey timeout of 5 s, and the TCP connection inside waits for it with
	// its own backoff; on Windows CI that has taken more than 10 s.
	waitUpTo(t, 30*time.Second, "the deck reaches the hub through the tunnel", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Through && len(st.Peers) == 1 && st.Peers[0].ID == piID
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "from far away"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "from far away" })
	if _, err := pi.do(t, control.Header{Op: control.OpCopy}, "from home"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the deck has it", func() bool { return deck.paste(t) == "from home" })

	// Off: the keys stay paused (D-150) and the deck no longer reaches the
	// pi.
	m, err = deck.do(t, control.Header{Op: control.OpAway, Name: "off"}, "")
	if err != nil {
		t.Fatal(err)
	}
	if m.Status.Away != nil {
		t.Errorf("away is still on: %+v", m.Status.Away)
	}
	if !tunnelPaused(t, deck) {
		t.Error("the tunnel state is not paused")
	}
	waitFor(t, "the deck is alone", func() bool { return len(deck.status(t).Peers) == 0 })
}

// TestHubKeyRotation checks that the hub takes a new WireGuard key and new
// AmneziaWG settings for each period of the server credentials: its offers
// give the next ones ahead of time, and a client that was away while the
// hub moved on to them reaches the hub with them.
func TestHubKeyRotation(t *testing.T) {
	t.Setenv("CBB_DEBUG", "1")
	every, ahead := renewEvery, hubKeyAhead
	renewEvery, hubKeyAhead = 200*time.Millisecond, 24*time.Hour
	t.Cleanup(func() { renewEvery, hubKeyAhead = every, ahead })
	clock := newTestClock(t, 0)
	var h hub
	pi := startEnv(t, &h, "pi", clock.env())
	// The deck's clock moves with the pi's: on the records of 0.6 a copy is
	// judged by its time, and one 25 hours behind the pi's is old there.
	deck := startEnv(t, &h, "deck", clock.env())
	pairWith(t, pi, deck)
	nameHubs(t, pi, "pi")
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	port := freeUDP(t)
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: port, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", port)}, ObfuscateOn: true}, ""); err != nil {
		t.Fatal(err)
	}
	piID := pi.status(t).Device
	// The pi replaces its state every renewEvery. On Windows a file cannot
	// be opened for the moment it is being replaced ("used by another
	// process"), so a read tries again for up to two seconds, as the
	// writer does (atomicfile).
	load := func(s *testService) *tunnel.State {
		t.Helper()
		deadline := time.Now().Add(2 * time.Second)
		for {
			st, err := tunnel.LoadState(s.dir)
			if err == nil {
				return st
			}
			if time.Now().After(deadline) {
				t.Fatal(err)
			}
			time.Sleep(20 * time.Millisecond)
		}
	}
	var old, next tunnel.Key
	var obf *tunnel.Obfuscation
	waitFor(t, "the deck keeps the hub's key for the next period", func() bool {
		st := load(pi)
		if st.Next.IsZero() {
			return false
		}
		old, next, obf = st.ServingKey().Public(), st.Next.Public(), st.Obfuscation
		l := load(deck).Hub(piID)
		return l != nil && l.PublicKey == old && l.Next == next
	})
	if obf == nil {
		t.Fatal("the hub is not obfuscated")
	}

	// The deck is away and off while the hub moves on to the new key.
	deckID := deck.status(t).Device
	deck.stop()
	h.hide(deckID)
	clock.set(t, 25*time.Hour)
	// It has the key after it at once, for the period after.
	waitFor(t, "the hub serves with the new key and settings", func() bool {
		st := load(pi)
		return st.ServingKey().Public() == next && !st.Next.IsZero() && st.Next.Public() != next && st.Obfuscation != nil && !st.Obfuscation.Equal(obf)
	})
	deck = restartService(t, &h, deck)
	// The deck tries the old key and the new one at once, so the old one,
	// which gets no answer, costs it no time.
	waitFor(t, "the deck reaches the hub with the new key", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Through && len(st.Peers) == 1 && st.Peers[0].ID == piID
	})
	waitFor(t, "the deck keeps the new key and settings", func() bool {
		l := load(deck).Hub(piID)
		return l != nil && l.PublicKey == next && !l.Next.IsZero() && l.Next != next && l.Obfuscation != nil && !l.Obfuscation.Equal(obf)
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "after the new period"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "after the new period" })
}

// TestAwayObfuscated makes the pi a hub that serves plain WireGuard by
// default and an obfuscated one when asked: the deck gets its AmneziaWG
// settings with the offer on the local network and syncs with it away, and setting the
// hub again, with no switch, keeps the settings.
func TestAwayObfuscated(t *testing.T) {
	t.Setenv("CBB_DEBUG", "1")
	var h hub
	pi := startService(t, &h, "pi")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, deck)
	nameHubs(t, pi, "pi")
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	port := freeUDP(t)
	hubAt := control.Header{Op: control.OpAway, Name: "hub", Port: port, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", port)}}
	m, err := pi.do(t, hubAt, "")
	if err != nil {
		t.Fatal(err)
	}
	if a := m.Status.Away; a == nil || !a.Hub || a.Obfuscated {
		t.Fatalf("a hub set with no switch serves plain WireGuard: %+v", a)
	}
	on := hubAt
	on.ObfuscateOn = true
	if m, err = pi.do(t, on, ""); err != nil {
		t.Fatal(err)
	}
	if a := m.Status.Away; a == nil || !a.Hub || !a.Obfuscated {
		t.Fatalf("the hub's status: %+v", a)
	}
	obf := tunnelState(t, pi).Obfuscation
	if obf == nil {
		t.Fatal("the hub keeps no obfuscation settings")
	}
	if _, err := pi.do(t, hubAt, ""); err != nil {
		t.Fatal(err)
	}
	if again := tunnelState(t, pi).Obfuscation; !again.Equal(obf) {
		t.Error("setting the hub again made new obfuscation settings")
	}
	// The apps' switch sets only how the tunnel hides and keeps the rest.
	keep := control.Header{Op: control.OpAway, Name: "hub", Keep: true}
	if _, err := pi.do(t, keep, ""); err != nil {
		t.Fatal(err)
	}
	if st := tunnelState(t, pi); !st.Obfuscation.Equal(obf) || st.ListenPort != port || len(st.Endpoints) != 1 || st.Endpoints[0].Port() != uint16(port) || st.Forwarder != nil { //nolint:gosec // G115: a port fits 16 bits
		t.Errorf("-keep changed the hub: port %d, endpoints %v, forwarder %+v", st.ListenPort, st.Endpoints, st.Forwarder)
	}
	piID := pi.status(t).Device
	waitFor(t, "the deck keeps the hub's offer with its settings", func() bool {
		a := deck.status(t).Away
		return a != nil && a.HubDevice == piID && a.Obfuscated
	})
	if got := tunnelState(t, deck).Hub(piID).Obfuscation; !got.Equal(obf) {
		t.Fatalf("the deck keeps %+v, the hub has %+v", got, obf)
	}

	deckID := deck.status(t).Device
	deck.stop()
	h.hide(deckID)
	deck = restartService(t, &h, deck)
	waitUpTo(t, 30*time.Second, "the deck reaches the hub through the obfuscated tunnel", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Through && len(st.Peers) == 1 && st.Peers[0].ID == piID
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "hidden on the way"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "hidden on the way" })

	keep.ObfuscateOff = true
	if _, err := pi.do(t, keep, ""); err != nil {
		t.Fatal(err)
	}
	if st := tunnelState(t, pi); st.Obfuscation != nil || st.ListenPort != port || len(st.Endpoints) != 1 {
		t.Errorf("-keep -no-obfuscate: obfuscation %+v, port %d, endpoints %v", st.Obfuscation, st.ListenPort, st.Endpoints)
	}
	if _, err := deck.do(t, keep, ""); err == nil {
		t.Error("-keep made a device that is no hub one")
	}
}

// TestAwayThroughForwarder makes the pi a hub that only a forwarder
// reaches, as behind carrier-grade NAT, and checks that the deck syncs with
// it through the forwarder: with plain WireGuard, as a hub serves by
// default, with AmneziaWG, and with VLESS.
func TestAwayThroughForwarder(t *testing.T) {
	t.Run("plain", func(t *testing.T) {
		testAwayThroughForwarder(t, awayWay{})
	})
	t.Run("obfuscated", func(t *testing.T) {
		testAwayThroughForwarder(t, awayWay{obfuscateOn: true, obfuscated: true})
	})
	// VLESS comes with AmneziaWG, which goes first over UDP.
	t.Run("vless", func(t *testing.T) {
		testAwayThroughForwarder(t, awayWay{vlessOn: true, vless: "xhttp", obfuscated: true, overVLESS: true})
	})
	// A forwarder without VLESS registers a hub that asked for it, which
	// then offers AmneziaWG over UDP alone.
	t.Run("a forwarder without VLESS", func(t *testing.T) {
		testAwayThroughForwarder(t, awayWay{vlessOn: true, obfuscated: true})
	})
	// Where no UDP passes, the deck, whose hub hides its tunnel with
	// AmneziaWG and tries UDP first, falls back to VLESS.
	t.Run("vless without UDP", func(t *testing.T) {
		testAwayThroughForwarder(t, awayWay{vlessOn: true, vless: "xhttp", obfuscated: true, overVLESS: true}, "CBB_TEST_DEAD_UDP="+deadUDP(t))
	})
	// A hub set with no switch at all, at a forwarder that takes VLESS,
	// serves plain WireGuard: strict networks are its user's choice.
	t.Run("a default hub at a forwarder with VLESS", func(t *testing.T) {
		testAwayThroughForwarder(t, awayWay{vless: "xhttp"})
	})
	// The hub moves to a new key, AmneziaWG settings and VLESS user ID with
	// the period while the deck is off; the deck, which got the next ones
	// ahead of time, reaches it over VLESS with them.
	t.Run("vless without UDP across a new period", func(t *testing.T) {
		testAwayThroughForwarder(t, awayWay{vlessOn: true, vless: "xhttp", obfuscated: true, overVLESS: true, rotate: true}, "CBB_TEST_DEAD_UDP="+deadUDP(t))
	})
}

// deadUDP is a UDP address that nobody answers.
func deadUDP(t *testing.T) string {
	dead, err := net.ListenUDP("udp", &net.UDPAddr{IP: net.IPv4(127, 0, 0, 1)})
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = dead.Close() })
	return dead.LocalAddr().String()
}

// awayWay is how testAwayThroughForwarder's hub hides its tunnel: its
// switches, the forwarder's VLESS ("" or "xhttp"), and what the deck's
// offer then says.
type awayWay struct {
	obfuscateOn, vlessOn  bool
	vless                 string
	obfuscated, overVLESS bool
	rotate                bool // the hub serves a new period while the deck is off
}

// testAwayThroughForwarder runs the deck, with deckEnv, over the internet
// through the hub's forwarder.
func testAwayThroughForwarder(t *testing.T, way awayWay, deckEnv ...string) {
	t.Setenv("CBB_DEBUG", "1")
	cert, err := forward.NewCert()
	if err != nil {
		t.Fatal(err)
	}
	state := filepath.Join(t.TempDir(), "state.json")
	cfg := forward.Config{Listen: "127.0.0.1:0", Cert: cert, Logf: t.Logf, StateFile: state}
	var vlessBack vlessAddr
	if way.vless != "" {
		// VLESS over XHTTP behind a TLS web server whose CA the deck
		// trusts through SSL_CERT_FILE.
		path, err := tunnel.NewVLESSPath()
		if err != nil {
			t.Fatal(err)
		}
		// The web server reaches the forwarder's VLESS listener, on a port of
		// its own once the forwarder listens.
		web, ca := vlesstest.WebServerCA(t, path, vlessBack.get)
		roots := filepath.Join(t.TempDir(), "roots.pem")
		if err := os.WriteFile(roots, ca, 0o600); err != nil {
			t.Fatal(err)
		}
		deckEnv = append(deckEnv, "SSL_CERT_FILE="+roots)
		cfg.VLESS = &forward.VLESSConfig{Listen: "127.0.0.1:0", XHTTP: &forward.XHTTPConfig{Host: vlesstest.WebName, Port: web.Port(), Path: path}}
	}
	f, err := forward.Listen(cfg)
	if err != nil {
		t.Fatal(err)
	}
	vlessBack.set(f)
	ctx, cancel := context.WithCancel(context.Background())
	served := make(chan struct{})
	go func() {
		defer close(served)
		_ = f.Serve(ctx)
	}()
	defer func() {
		cancel()
		<-served
	}()

	var h hub
	var clock *testClock
	var piEnv []string
	if way.rotate {
		every, ahead := renewEvery, hubKeyAhead
		renewEvery, hubKeyAhead = 200*time.Millisecond, 24*time.Hour
		t.Cleanup(func() { renewEvery, hubKeyAhead = every, ahead })
		clock = newTestClock(t, 0)
		// The deck's clock moves with the pi's: on the records of 0.6 a
		// copy is judged by its time, and one 25 hours behind is old.
		piEnv = append(piEnv, clock.env())
		deckEnv = append(deckEnv, clock.env())
	}
	pi := startEnv(t, &h, "pi", piEnv...)
	deck := startEnv(t, &h, "deck", deckEnv...)
	pairWith(t, pi, deck)
	nameHubs(t, pi, "pi")
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Forwarder: f.Addr().String(), ForwarderKey: "nope"}, ""); err == nil {
		t.Error("a forwarder with a bad key")
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: freeUDP(t), Forwarder: f.Addr().String(), ForwarderKey: forward.Pin(cert.Leaf),
		ObfuscateOn: way.obfuscateOn, VLESSOn: way.vlessOn}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the hub registers with the forwarder", func() bool {
		a := pi.status(t).Away
		return a != nil && a.Forwarder != nil && a.Forwarder.Registered && a.Forwarder.Seen != ""
	})
	// The pi, the group's root, registered with the period's hubs'
	// credential it signed, which the deck keeps too. The forwarder writes
	// its state a moment after a change.
	waitFor(t, "the forwarder's state after a registration with a credential", func() bool {
		var kept map[string]json.RawMessage
		b, err := os.ReadFile(state)
		return err == nil && json.Unmarshal(b, &kept) == nil && len(kept) == 1
	})
	// On the records of 0.6 the members keep the period's server
	// credentials in server-credentials.cbor (src/faces.rs in cbb).
	waitFor(t, "the deck keeps the credential", func() bool {
		_, err := os.Stat(filepath.Join(deck.dir, "server-credentials.cbor"))
		return err == nil
	})
	piID := pi.status(t).Device
	waitFor(t, "the deck keeps the hub's offer", func() bool {
		a := deck.status(t).Away
		return a != nil && a.HubDevice == piID && len(a.Endpoints) == 1 && a.Endpoints[0] == f.Addr().String() && a.Obfuscated == way.obfuscated &&
			a.VLESS == way.overVLESS
	})

	deckID := deck.status(t).Device
	var nextID string
	if way.rotate {
		waitFor(t, "the deck keeps the hub's next VLESS user ID", func() bool {
			nextID = keptNextVLESSID(t, deck, piID)
			return nextID != ""
		})
	}
	deck.stop()
	h.hide(deckID)
	if way.rotate {
		clock.set(t, 25*time.Hour)
		waitUpTo(t, 30*time.Second, "the hub serves with its next VLESS user ID at the forwarder", func() bool {
			var st struct {
				Forwarder *struct {
					VLESSID string `json:"vless_id"`
					VLESS   *struct {
						Path string `json:"path"`
					} `json:"vless"`
				} `json:"forwarder"`
			}
			raw, err := os.ReadFile(filepath.Join(pi.dir, tunnel.StateFile))
			if err != nil || json.Unmarshal(raw, &st) != nil || st.Forwarder == nil || st.Forwarder.VLESS == nil {
				return false
			}
			a := pi.status(t).Away
			return st.Forwarder.VLESSID == nextID && strings.HasSuffix(st.Forwarder.VLESS.Path, "/"+tunnel.GroupPath(nextID)) &&
				a != nil && a.Forwarder != nil && a.Forwarder.Registered
		})
	}
	deck = restartService(t, &h, deck)
	// Without UDP the deck waits out a window on each endpoint before
	// VLESS, which under the race detector on a slow runner takes a
	// while as well.
	waitUpTo(t, 90*time.Second, "the deck reaches the hub through the forwarder", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Through && len(st.Peers) == 1 && st.Peers[0].ID == piID
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "via the forwarder"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "via the forwarder" })
	if _, err := pi.do(t, control.Header{Op: control.OpCopy}, "back home"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the deck has it", func() bool { return deck.paste(t) == "back home" })
	if way.rotate {
		waitFor(t, "the deck keeps the hub's new offer", func() bool {
			id := keptNextVLESSID(t, deck, piID)
			return id != "" && id != nextID
		})
	}
}

// TestHubVLESSIDTaken has a hub find its VLESS user ID held at the
// forwarder by another group: it takes a new one and registers with it
// rather than lose its way over VLESS.
func TestHubVLESSIDTaken(t *testing.T) {
	t.Setenv("CBB_DEBUG", "1")
	cert, err := forward.NewCert()
	if err != nil {
		t.Fatal(err)
	}
	path, err := tunnel.NewVLESSPath()
	if err != nil {
		t.Fatal(err)
	}
	// The web server reaches the forwarder's VLESS listener, on a port of
	// its own once the forwarder listens.
	var vlessBack vlessAddr
	web, _ := vlesstest.WebServerCA(t, path, vlessBack.get)
	f, err := forward.Listen(forward.Config{Listen: "127.0.0.1:0", Cert: cert, Logf: t.Logf, StateFile: filepath.Join(t.TempDir(), "state.json"),
		VLESS: &forward.VLESSConfig{Listen: "127.0.0.1:0", XHTTP: &forward.XHTTPConfig{Host: vlesstest.WebName, Port: web.Port(), Path: path}}})
	if err != nil {
		t.Fatal(err)
	}
	vlessBack.set(f)
	ctx, cancel := context.WithCancel(context.Background())
	served := make(chan struct{})
	go func() {
		defer close(served)
		_ = f.Serve(ctx)
	}()
	defer func() {
		cancel()
		<-served
	}()

	// The hub's VLESS user ID and the path of its way, as its state keeps them.
	vlessOf := func(s *testService) (id, path string) {
		var st struct {
			Forwarder *struct {
				VLESSID string `json:"vless_id"`
				VLESS   *struct {
					Path string `json:"path"`
				} `json:"vless"`
			} `json:"forwarder"`
		}
		raw, err := os.ReadFile(filepath.Join(s.dir, tunnel.StateFile))
		if err != nil || json.Unmarshal(raw, &st) != nil || st.Forwarder == nil || st.Forwarder.VLESS == nil {
			return "", ""
		}
		return st.Forwarder.VLESSID, st.Forwarder.VLESS.Path
	}
	hubAt := func(s *testService) string {
		if _, err := s.do(t, control.Header{Op: control.OpNew}, ""); err != nil {
			t.Fatal(err)
		}
		nameHubs(t, s, s.name)
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: freeUDP(t), Forwarder: f.Addr().String(), ForwarderKey: forward.Pin(cert.Leaf), VLESSOn: true}, ""); err != nil {
			t.Fatal(err)
		}
		var id string
		waitFor(t, s.name+" registers with VLESS", func() bool {
			a := s.status(t).Away
			id, _ = vlessOf(s)
			return id != "" && a != nil && a.Forwarder != nil && a.Forwarder.Registered
		})
		return id
	}
	var h1, h2 hub
	pi := startService(t, &h1, "pi")
	taken := hubAt(pi)
	other := startService(t, &h2, "other")
	hubAt(other)

	// The other group's hub comes back with the pi's user ID.
	other.stop()
	file := filepath.Join(other.dir, tunnel.StateFile)
	raw, err := os.ReadFile(file)
	if err != nil {
		t.Fatal(err)
	}
	var st map[string]any
	if err := json.Unmarshal(raw, &st); err != nil {
		t.Fatal(err)
	}
	fw := st["forwarder"].(map[string]any)
	fw["vless_id"] = taken
	delete(fw, "vless")
	if raw, err = json.Marshal(st); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(file, raw, 0o600); err != nil {
		t.Fatal(err)
	}
	other = restartService(t, &h2, other)
	waitUpTo(t, 60*time.Second, "the other hub registers with a user ID of its own", func() bool {
		id, p := vlessOf(other)
		a := other.status(t).Away
		return id != "" && id != taken && strings.HasSuffix(p, "/"+tunnel.GroupPath(id)) && a != nil && a.Forwarder != nil && a.Forwarder.Registered
	})
	if !other.logged("takes a new one") {
		t.Error("the other hub did not say why it took a new user ID")
	}
	if id, _ := vlessOf(pi); id != taken || !pi.status(t).Away.Forwarder.Registered {
		t.Errorf("the pi's registration changed: %q", id)
	}
}

// keptNextVLESSID is the VLESS user ID that goes with the next key of hub's
// offer as s keeps it, "" for none.
func keptNextVLESSID(t *testing.T, s *testService, hub string) string {
	t.Helper()
	var st struct {
		Hubs []struct {
			Device    string `json:"device"`
			Next      string `json:"next"`
			NextVLESS *struct {
				ID string `json:"id"`
			} `json:"next_vless"`
		} `json:"hubs"`
	}
	raw, err := os.ReadFile(filepath.Join(s.dir, tunnel.StateFile))
	if err != nil || json.Unmarshal(raw, &st) != nil {
		return ""
	}
	for _, h := range st.Hubs {
		if h.Device == hub && h.Next != "" && h.NextVLESS != nil {
			return h.NextVLESS.ID
		}
	}
	return ""
}

// TestAwayThroughRelay checks a group without a hub: both devices meet at a
// blind relay, and once one leaves the local network they sync through it.
func TestAwayThroughRelay(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, deck)
	r, keys := startRelay(t, pi.status(t).RelayGroup)

	// The group's root names the relay in the group's settings, which the
	// deck takes from there; each turns sync over the internet on.
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "relay", Relay: r.Addr().String(), RelayKey: "nope", Consent: true}, ""); err == nil {
		t.Error("a relay with a bad key")
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "relay", Relay: r.Addr().String(), RelayKey: keys.Pin()}, ""); err == nil || !strings.Contains(err.Error(), "learns") {
		t.Errorf("a relay without consent: %v", err)
	}
	if _, err := deck.do(t, control.Header{Op: control.OpAway, Name: "relay", Relay: r.Addr().String(), RelayKey: keys.Pin(), Consent: true}, ""); err == nil || !strings.Contains(err.Error(), "only the group's root") {
		t.Errorf("a member naming the group's relay: %v", err)
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "relay", Relay: r.Addr().String(), RelayKey: keys.Pin(), Consent: true}, ""); err != nil {
		t.Fatal(err)
	}
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	piID, deckID := pi.status(t).Device, deck.status(t).Device
	// Two registrations, each with a tunnel of its own in the process: about
	// a second, but five under the race detector on a Mac, and longer still on
	// CI's Mac runners.
	waitUpTo(t, 60*time.Second, "both meet at the relay", func() bool {
		a, b := pi.status(t).Away, deck.status(t).Away
		return a != nil && a.Relay != nil && a.Relay.Connected && len(a.Relay.Online) == 1 && a.Relay.Online[0] == deckID &&
			b != nil && b.Relay != nil && b.Relay.Connected && len(b.Relay.Online) == 1 && b.Relay.Online[0] == piID
	})

	deck.stop()
	h.hide(deckID)
	deck = restartService(t, &h, deck)
	// Hidden from the pi on the local network, the deck's only way is the relay, which
	// Through (a hub's way) does not count on 0.6.
	waitUpTo(t, 30*time.Second, "the deck reaches the pi through the relay", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Relay != nil && st.Away.Relay.Connected &&
			slices.Equal(st.Away.Relay.Online, []string{piID}) && len(st.Peers) == 1 && st.Peers[0].ID == piID
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "via the relay"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "via the relay" })
	if _, err := pi.do(t, control.Header{Op: control.OpCopy}, "back home"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the deck has it", func() bool { return deck.paste(t) == "back home" })

	// Turning sync over the internet off leaves the relay.
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "off"}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the relay drops the pi", func() bool {
		_, n := r.Stats()
		return n == 1
	})
}

// freeUDP returns a UDP port that is free on all addresses, as the hub
// listens. It picks it below the systems' ephemeral ranges (Linux from
// 32768, macOS and Windows from 49152): a port the kernel handed out and
// took back could go to a socket of another test package before the hub
// binds it. It never hands out a port twice: a test that takes two ports
// before binding either, such as one for each of two hubs, would otherwise
// get the same port now and then, and one hub's packets would go to the
// other.
func freeUDP(t *testing.T) int {
	t.Helper()
	udpPorts.Lock()
	defer udpPorts.Unlock()
	for range 100 {
		port := 20000 + mrand.IntN(10000)
		if udpPorts.given[port] {
			continue
		}
		c, err := net.ListenUDP("udp4", &net.UDPAddr{Port: port})
		if err != nil {
			continue
		}
		_ = c.Close()
		udpPorts.given[port] = true
		return port
	}
	t.Fatal("no free UDP port")
	return 0
}

// udpPorts holds the ports freeUDP handed out.
var udpPorts = struct {
	sync.Mutex
	given map[int]bool
}{given: map[int]bool{}}

// TestJoinByAddress checks that a device that joined at an address, as
// through an SSH forward or a VPN, keeps a member connection to the member
// that admitted it although discovery cannot find it, and so meets the hub
// and learns its offer when sync over the internet is turned on.
func TestJoinByAddress(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	deck := startService(t, &h, "deck")
	// mDNS does not reach the deck: it joins with the link of the
	// window's QR code, at the address given.
	c, _, link := openWindowLink(t, pi)
	defer func() { _ = c.Close() }()
	piID := pi.status(t).Device
	h.hide(piID) // the deck is on another network
	addr := h.memberAddr(t, piID)
	if _, err := deck.do(t, control.Header{Op: control.OpJoin, Code: link, Address: addr}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the deck connects to the pi where it joined", func() bool {
		p := deck.status(t).Peers
		return len(p) == 1 && p[0].ID == piID
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "from the deck"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "from the deck" })

	// The root names the group's hubs (cbb global hubs) before one serves.
	if _, err := pi.do(t, control.Header{Op: control.OpHubs, Hubs: []string{"pi"}}, ""); err != nil {
		t.Fatal(err)
	}
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	port := freeUDP(t)
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: port, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", port)}}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the deck keeps the hub's offer", func() bool {
		a := deck.status(t).Away
		return a != nil && a.HubDevice == piID
	})
}

// TestMoveHub moves the hub from the pi to the Mac, an admin, while the
// deck is far away and reaches the pi through the tunnel, with the group's
// relay (docs/protocol.md, section 11, "Moving the hub"; D-122): the pi
// keeps serving until the Mac serves, the deck meets the Mac at the relay
// and takes its offer there, and once the pi stops, its `moved` sends the
// deck through the Mac's tunnel. A client away with a relay keeps working
// through the move.
func TestMoveHub(t *testing.T) {
	t.Setenv("CBB_DEBUG", "1")
	t.Setenv("CBB_TEST_STANDBY_GRACE", "2")
	t.Setenv("CBB_TEST_MOVE_LINGER", "10")
	t.Setenv("CBB_TEST_UP_CHECK", "20")
	var h hub
	pi := startService(t, &h, "pi")
	mac := startService(t, &h, "mac")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, mac)
	pairWith(t, pi, deck)
	makeAdmin(t, pi, mac)
	// The root names its hubs, in their order.
	if _, err := pi.do(t, control.Header{Op: control.OpHubs, Hubs: []string{"pi", "mac"}}, ""); err != nil {
		t.Fatal(err)
	}
	for _, s := range []*testService{pi, mac, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	piPort, macPort := freeUDP(t), freeUDP(t)
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: piPort, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", piPort)}}, ""); err != nil {
		t.Fatal(err)
	}
	piID, macID, deckID := pi.status(t).Device, mac.status(t).Device, deck.status(t).Device
	for _, s := range []*testService{mac, deck} {
		waitUpTo(t, 30*time.Second, s.name+" keeps the pi's offer", func() bool {
			a := s.status(t).Away
			return a != nil && a.HubDevice == piID
		})
	}

	deck.stop()
	h.hide(deckID)
	deck = restartService(t, &h, deck)
	waitUpTo(t, 30*time.Second, "the deck reaches the pi through the tunnel", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Through && st.Away.HubDevice == piID &&
			slices.ContainsFunc(st.Peers, func(p control.Device) bool { return p.ID == piID })
	})
	// The group's relay, which the root names now: the deck meets there
	// the devices it does not reach through the tunnel, the Mac among them.
	r, stopRelay := runRelay(t, relay.Keys{}, "", pi.status(t).RelayGroup)
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "relay", Relay: r.Addr().String(), RelayKey: r.Keys.Pin(), Consent: true}, ""); err != nil {
		t.Fatal(err)
	}
	waitUpTo(t, 60*time.Second, "the deck meets the Mac at the relay", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Relay != nil && slices.Contains(st.Away.Relay.Online, macID) &&
			slices.ContainsFunc(st.Peers, func(p control.Device) bool { return p.ID == macID })
	})

	if _, err := deck.do(t, control.Header{Op: control.OpAway, Name: "move", Device: "mac"}, ""); err == nil {
		t.Error("a device that is not the hub moved it")
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "move", Device: "mac", Addrs: []string{fmt.Sprintf("127.0.0.1:%d", macPort)}}, ""); err != nil {
		t.Fatal(err)
	}
	// The pi serves its clients until the Mac serves and hands them over.
	if a := pi.status(t).Away; a == nil || !a.Hub {
		t.Errorf("the pi right after the move: %+v", a)
	}
	waitUpTo(t, 30*time.Second, "the Mac serves", func() bool {
		a := mac.status(t).Away
		return a != nil && a.Hub && !a.Standby
	})
	// Meanwhile the deck syncs with the Mac it meets at the relay.
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "during the move"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the Mac has it", func() bool { return mac.paste(t) == "during the move" })

	waitUpTo(t, 60*time.Second, "the pi hands over and stops being the hub", func() bool {
		a := pi.status(t).Away
		return a != nil && !a.Hub
	})
	waitUpTo(t, 60*time.Second, "the deck reaches the Mac through the tunnel", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Through && st.Away.HubDevice == macID &&
			slices.ContainsFunc(st.Peers, func(p control.Device) bool { return p.ID == macID })
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "after the move"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the Mac has it", func() bool { return mac.paste(t) == "after the move" })
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "after the move" })

	// The pi, the root, is a hub again: the Mac gives way, and the deck,
	// which meets the pi at the relay and takes its offer there, reaches
	// the pi, at the relay or through its tunnel (section 11: a hub it is
	// connected to by any way is reached), and names it as its hub.
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: piPort, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", piPort)}}, ""); err != nil {
		t.Fatal(err)
	}
	waitUpTo(t, 60*time.Second, "the Mac gives way to the pi", func() bool {
		a := mac.status(t).Away
		return a != nil && a.Hub && a.Standby
	})
	waitUpTo(t, 90*time.Second, "the deck reaches the pi again", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.HubDevice == piID &&
			slices.ContainsFunc(st.Peers, func(p control.Device) bool { return p.ID == piID })
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "the root is the hub again"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "the root is the hub again" })

	// With no relay to meet it at, the deck, away, reaches the pi through
	// the pi's tunnel alone, with the offer it took after the move back.
	stopRelay()
	deck.stop()
	deck = restartService(t, &h, deck)
	waitUpTo(t, 90*time.Second, "the deck reaches the pi through the tunnel again", func() bool {
		st := deck.status(t)
		return st.Away != nil && st.Away.Through && st.Away.HubDevice == piID &&
			slices.ContainsFunc(st.Peers, func(p control.Device) bool { return p.ID == piID })
	})
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "through the tunnel again"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "through the tunnel again" })
}

// TestSeveralHubs runs two hubs, the pi, the root, above the Mac, an
// admin, with the deck far away: the deck keeps both offers and reaches the
// pi; the Mac waits as the pi's client; when the pi stops, the Mac serves
// and the deck reaches it; when the pi comes back, the Mac yields and the
// deck moves back to the pi (docs/protocol.md, section 11, "Several hubs").
func TestSeveralHubs(t *testing.T) {
	t.Setenv("CBB_DEBUG", "1")
	// The deck stays on the Mac, below the pi, for upCheck, then dials the
	// pi for up to handshakeTimeout: long enough to sync on a slow runner.
	t.Setenv("CBB_TEST_UP_CHECK", "20")
	t.Setenv("CBB_TEST_STANDBY_GRACE", "2")
	var h hub
	pi := startService(t, &h, "pi")
	mac := startService(t, &h, "mac")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, mac)
	pairWith(t, pi, deck)
	makeAdmin(t, pi, mac)
	nameHubs(t, pi, "pi", "mac")
	for _, s := range []*testService{pi, mac, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	piPort, macPort := freeUDP(t), freeUDP(t)
	for _, c := range []struct {
		s    *testService
		port int
	}{{pi, piPort}, {mac, macPort}} {
		if _, err := c.s.do(t, control.Header{Op: control.OpAway, Name: "hub", Port: c.port, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", c.port)}}, ""); err != nil {
			t.Fatal(err)
		}
	}
	piID, macID, deckID := pi.status(t).Device, mac.status(t).Device, deck.status(t).Device
	waitUpTo(t, 30*time.Second, "the deck keeps both hubs' offers", func() bool {
		st := tunnelState(t, deck)
		return st.Hub(piID) != nil && st.Hub(macID) != nil
	})
	waitUpTo(t, 30*time.Second, "the Mac waits as the pi's client", func() bool {
		a := mac.status(t).Away
		return a != nil && a.Hub && a.Standby && a.HubDevice == piID
	})
	if a := pi.status(t).Away; a == nil || a.Standby {
		t.Errorf("the pi, the first hub, does not serve: %+v", a)
	}
	// The pi shares the clients it admits with the Mac, so the deck may
	// fail over to the Mac even if the two never met.
	waitUpTo(t, 30*time.Second, "the Mac knows the deck", func() bool {
		_, ok := tunnelState(t, mac).Held[deckID]
		return ok
	})

	deck.stop()
	h.hide(deckID)
	deck = restartService(t, &h, deck)
	through := func(hub string) func() bool {
		return func() bool {
			st := deck.status(t)
			return st.Away != nil && st.Away.Through && st.Away.HubDevice == hub &&
				slices.ContainsFunc(st.Peers, func(p control.Device) bool { return p.ID == hub })
		}
	}
	waitUpTo(t, 30*time.Second, "the deck reaches the pi through the tunnel", through(piID))

	// The pi stops: the Mac serves, and the deck reaches it.
	pi.stop()
	waitUpTo(t, 60*time.Second, "the Mac serves", func() bool {
		a := mac.status(t).Away
		return a != nil && !a.Standby
	})
	waitUpTo(t, 60*time.Second, "the deck reaches the Mac through the tunnel", through(macID))
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "while the pi is off"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the Mac has it", func() bool { return mac.paste(t) == "while the pi is off" })

	// The pi comes back: the Mac yields, and the deck moves back.
	pi = restartService(t, &h, pi)
	waitUpTo(t, 60*time.Second, "the Mac yields to the pi", func() bool {
		a := mac.status(t).Away
		return a != nil && a.Standby
	})
	waitUpTo(t, 60*time.Second, "the deck reaches the pi again", through(piID))
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "the pi is back"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has it", func() bool { return pi.paste(t) == "the pi is back" })
}

// TestMakeHub has the pi, the group's root and not a hub, make the Mac, an
// admin, a hub of the group: the Mac refuses while sync over the internet is
// off there, then, once the root names it with cbb global hubs, becomes a hub and
// serves, and the pi keeps its offer. The root names the device it makes a
// hub, an admin or not; a device that is no admin makes no hub.
func TestMakeHub(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	mac := startService(t, &h, "mac")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, mac)
	pairWith(t, pi, deck)
	makeAdmin(t, pi, mac)
	macID := mac.status(t).Device

	// On the records of 0.6 every computer with the hub right may be
	// named one of the group's hubs.
	for _, d := range pi.devices(t) {
		if !d.MayHub {
			t.Errorf("%s: may_hub %v", d.Name, d.MayHub)
		}
	}
	syncOverInternetOff(t, mac)
	syncOverInternetOff(t, deck)
	port := freeUDP(t)
	addr := []string{fmt.Sprintf("127.0.0.1:%d", port)}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Device: "mac", Addrs: addr}, ""); err == nil || !strings.Contains(err.Error(), "sync over the internet is off here") {
		t.Errorf("a Mac without sync over the internet became a hub: %v", err)
	}
	// The root names a computer with the hub right in its hubs record as
	// it makes it a hub (D-141), so the deck, no admin, refuses as the Mac
	// does, once the deck is connected and the pi holds its keys statement.
	var err error
	waitUpTo(t, 30*time.Second, "the pi can command the deck", func() bool {
		_, err = pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Device: "deck", Addrs: addr}, "")
		return err == nil || !strings.Contains(err.Error(), "no keys statement here yet") && !strings.Contains(err.Error(), "the device is not connected")
	})
	if err == nil || !strings.Contains(err.Error(), "sync over the internet is off here") {
		t.Errorf("a device without sync over the internet became a hub: %v", err)
	}
	if _, err := deck.do(t, control.Header{Op: control.OpAway, Name: "hub", Device: "mac", Addrs: addr}, ""); err == nil {
		t.Error("a device that is no admin made another a hub")
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Device: "mac"}, ""); err == nil {
		t.Error("made a hub without addresses or a forwarder")
	}

	for _, s := range []*testService{pi, mac} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	mac.stop()
	mst := tunnelState(t, mac)
	mst.ListenPort = port
	if err := mst.Save(mac.dir); err != nil {
		t.Fatal(err)
	}
	mac = restartService(t, &h, mac)
	waitUpTo(t, 30*time.Second, "the pi and the Mac meet again", func() bool {
		return len(pi.status(t).Peers) == 2
	})
	nameHubs(t, pi, "mac")
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Device: "mac", Addrs: addr}, ""); err != nil {
		t.Fatal(err)
	}
	if a := mac.status(t).Away; a == nil || !a.Hub {
		t.Errorf("the Mac: %+v", a)
	}
	if a := pi.status(t).Away; a == nil || a.Hub {
		t.Errorf("the pi became a hub itself: %+v", a)
	}
	// The Mac offers its tunnel to the pi as a member, which takes it.
	piID := pi.status(t).Device
	waitUpTo(t, 30*time.Second, "the pi keeps the Mac's offer and the Mac admits the pi", func() bool {
		if tunnelState(t, pi).Hub(macID) == nil {
			return false
		}
		// The deck, with sync over the internet off, offers its key too
		// (D-150).
		_, ok := tunnelState(t, mac).Held[piID]
		return ok
	})
	// Both list the Mac as the group's hub, and only the Mac.
	for _, s := range []*testService{pi, mac} {
		for _, d := range s.devices(t) {
			if want := d.Name == "mac"; d.Hub != want {
				t.Errorf("on %s, %s: hub %v", s.name, d.Name, d.Hub)
			}
		}
	}
}

// TestForwardOnlyHub has the pi, the group's root, make the deck, which is
// no admin, a hub that only passes copies on: the pi signs the deck a record
// with forward_only, the deck becomes a hub, and from then on the copies are
// no longer sealed to it, so it passes them on without reading them, and
// it takes no paste. An admin is never made such a hub.
func TestForwardOnlyHub(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	mac := startService(t, &h, "mac")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, mac)
	pairWith(t, pi, deck)
	makeAdmin(t, pi, mac)
	port := freeUDP(t)
	addr := []string{fmt.Sprintf("127.0.0.1:%d", port)}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Device: "mac", Addrs: addr, ForwardOnly: true}, ""); err == nil || !strings.Contains(err.Error(), "neither an admin nor the root") {
		t.Errorf("an admin was made a hub that only passes copies on: %v", err)
	}
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	deck.stop()
	dst := tunnelState(t, deck)
	dst.ListenPort = port
	if err := dst.Save(deck.dir); err != nil {
		t.Fatal(err)
	}
	deck = restartService(t, &h, deck)
	waitUpTo(t, 30*time.Second, "the pi meets the Mac and the deck again", func() bool {
		return len(pi.status(t).Peers) == 2
	})
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub", Device: "deck", Addrs: addr, ForwardOnly: true}, ""); err != nil {
		t.Fatal(err)
	}
	if a := deck.status(t).Away; a == nil || !a.Hub {
		t.Errorf("the deck: %+v", a)
	}
	waitFor(t, "the Mac takes the deck's record", func() bool {
		for _, d := range mac.devices(t) {
			if d.Name == "deck" {
				return d.MayHub && d.ForwardOnly
			}
		}
		return false
	})
	if _, err := mac.do(t, control.Header{Op: control.OpCopy}, "sealed past the deck"); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the pi has the Mac's copy", func() bool { return pi.paste(t) == "sealed past the deck" })
	time.Sleep(500 * time.Millisecond)
	if got := deck.paste(t); got == "sealed past the deck" {
		t.Error("the deck reads a copy that is not sealed to it")
	}
	if _, err := deck.do(t, control.Header{Op: control.OpCopy}, "from the deck"); err == nil {
		t.Error("the deck made a copy")
	}
}

// TestStopHub has the pi, the group's root, and the Mac, an admin, both be
// hubs: the deck, no admin, cannot stop one; the pi makes the Mac stop
// being a hub, and every device forgets the Mac's offer; the pi, then the
// only hub, stops only with the user's word, and the deck forgets its offer
// too.
func TestStopHub(t *testing.T) {
	var h hub
	pi := startService(t, &h, "pi")
	mac := startService(t, &h, "mac")
	deck := startService(t, &h, "deck")
	pairWith(t, pi, mac)
	pairWith(t, pi, deck)
	makeAdmin(t, pi, mac)
	nameHubs(t, pi, "pi", "mac")
	for _, s := range []*testService{pi, deck} {
		if _, err := s.do(t, control.Header{Op: control.OpAway, Name: "on", Consent: true}, ""); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub-off"}, ""); err == nil || !strings.Contains(err.Error(), "no hub") {
		t.Errorf("a device that is no hub stopped being one: %v", err)
	}
	// The Mac, whose user turned sync over the internet off (on from the
	// join, D-152), turns it on with its hub, by its user's word (cbb
	// global hub -away-on), and not without it.
	if _, err := mac.do(t, control.Header{Op: control.OpAway, Name: "off"}, ""); err != nil {
		t.Fatal(err)
	}
	hubAt := func(port int) control.Header {
		return control.Header{Op: control.OpAway, Name: "hub", Port: port, Addrs: []string{fmt.Sprintf("127.0.0.1:%d", port)}}
	}
	if _, err := mac.do(t, hubAt(freeUDP(t)), ""); err == nil || !strings.Contains(err.Error(), "-away-on") {
		t.Errorf("a hub without sync over the internet: %v", err)
	}
	withAway := hubAt(freeUDP(t))
	withAway.Consent = true
	if _, err := mac.do(t, withAway, ""); err != nil {
		t.Fatal(err)
	}
	if _, err := pi.do(t, hubAt(freeUDP(t)), ""); err != nil {
		t.Fatal(err)
	}
	piID, macID := pi.status(t).Device, mac.status(t).Device
	waitUpTo(t, 30*time.Second, "the deck and the pi keep the Mac's offer", func() bool {
		return tunnelState(t, deck).Hub(macID) != nil && tunnelState(t, pi).Hub(macID) != nil && tunnelState(t, deck).Hub(piID) != nil
	})
	if _, err := deck.do(t, control.Header{Op: control.OpAway, Name: "hub-off", Device: "mac"}, ""); err == nil {
		t.Error("a device that is no admin stopped a hub")
	}
	// Stopping a computer that serves not turns its Hub setting off all
	// the same, so that it does not become one.
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub-off", Device: "deck", Force: true}, ""); err != nil {
		t.Errorf("stopped a device that is no hub: %v", err)
	}
	waitUpTo(t, 30*time.Second, "the deck's Hub setting is off", func() bool { return !deck.status(t).HubAllow })
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub-off", Device: "mac"}, ""); err != nil {
		t.Fatal(err)
	}
	waitUpTo(t, 30*time.Second, "the Mac is no hub", func() bool {
		a := mac.status(t).Away
		return a != nil && !a.Hub && tunnelState(t, mac).Retired
	})
	// Until it stopped, the Mac may share its offer again, so the others
	// forget it for good once it says it stopped.
	waitUpTo(t, 30*time.Second, "the pi and the deck forget the Mac's offer", func() bool {
		return tunnelState(t, pi).Hub(macID) == nil && tunnelState(t, deck).Hub(macID) == nil
	})
	// The deck's cards follow what the Mac says: that it stopped comes a
	// moment after the offer that it moved.
	waitUpTo(t, 30*time.Second, "the deck lists only the pi as a hub", func() bool {
		for _, d := range deck.devices(t) {
			if want := d.Name == "pi"; d.Hub != want {
				return false
			}
		}
		return true
	})

	// The pi is the only hub now.
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub-off"}, ""); err == nil || !strings.Contains(err.Error(), "no other hub") {
		t.Errorf("the only hub stopped without the user's word: %v", err)
	}
	if _, err := pi.do(t, control.Header{Op: control.OpAway, Name: "hub-off", Force: true}, ""); err != nil {
		t.Fatal(err)
	}
	if a := pi.status(t).Away; a == nil || a.Hub {
		t.Errorf("the pi: %+v", a)
	}
	waitUpTo(t, 30*time.Second, "the deck forgets the pi's offer", func() bool {
		return tunnelState(t, deck).Hub(piID) == nil
	})
	// It is a hub again at its user's word.
	if _, err := pi.do(t, hubAt(freeUDP(t)), ""); err != nil {
		t.Fatal(err)
	}
	if st := tunnelState(t, pi); !st.IsHub || st.Retired {
		t.Errorf("the pi as a hub again: hub %v, retired %v", st.IsHub, st.Retired)
	}
}

// vlessAddr is the forwarder's VLESS listener for a test's web server in
// front of it: the forwarder takes a port of its own, which the web server
// learns once the forwarder listens, so that no other test takes a port
// picked and freed before.
type vlessAddr struct{ addr atomic.Value }

func (v *vlessAddr) set(f *forward.Forwarder) {
	v.addr.Store(fmt.Sprintf("127.0.0.1:%d", f.VLESSPort()))
}

func (v *vlessAddr) get() string {
	s, _ := v.addr.Load().(string)
	return s
}
