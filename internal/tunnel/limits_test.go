// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tunnel

import (
	"errors"
	"fmt"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/keyseal"
)

// devN is the id of the n-th test device.
func devN(n int) string { return fmt.Sprintf("%032x", n+1) }

// TestHubLimits checks that a hub keeps at most maxMembers clients,
// whether they come to it or another hub hands them over, and a client at
// most maxMembers hubs.
func TestHubLimits(t *testing.T) {
	s, err := NewState()
	if err != nil {
		t.Fatal(err)
	}
	psk, err := NewPresharedKey()
	if err != nil {
		t.Fatal(err)
	}
	for i := range maxMembers {
		if _, err := s.Take(devN(i), pubKey(t), psk); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := s.Take(devN(maxMembers), pubKey(t), psk); err == nil || !strings.Contains(err.Error(), "too many clients") {
		t.Errorf("one client handed over too many: %v", err)
	}
	chain := [][]byte{{1}}
	if _, _, err := s.Admit(devN(maxMembers), pubKey(t), Key{}, chain); err == nil || !strings.Contains(err.Error(), "too many clients") {
		t.Errorf("one client too many: %v", err)
	}
	for i := range maxMembers {
		s.Hubs = append(s.Hubs, HubLink{Device: devN(i), PublicKey: pubKey(t), PresharedKey: psk})
	}
	if _, err := s.SetHub(HubLink{Device: devN(maxMembers), PublicKey: pubKey(t), PresharedKey: psk}); err == nil || !strings.Contains(err.Error(), "too many hubs") {
		t.Errorf("one hub too many: %v", err)
	}
}

// TestPeersRefuseTheHubsKey checks that a client the hub keeps with the
// hub's own key makes no peers at all.
func TestPeersRefuseTheHubsKey(t *testing.T) {
	s, err := NewState()
	if err != nil {
		t.Fatal(err)
	}
	psk, err := NewPresharedKey()
	if err != nil {
		t.Fatal(err)
	}
	s.Members = []Member{{Device: devN(0), PublicKey: s.Key.Public(), PresharedKey: psk}}
	if _, err := s.peers(); err == nil || !strings.Contains(err.Error(), "the hub's key") {
		t.Errorf("peers: %v", err)
	}
	if p := s.Peers(); p != nil {
		t.Errorf("Peers: %+v", p)
	}
}

// TestOptKeyEmpty checks that a key a file may leave empty is written
// empty when zero and read back as zero (the records of 0.6).
func TestOptKeyEmpty(t *testing.T) {
	if b, err := (optKey{}).MarshalText(); err != nil || len(b) != 0 {
		t.Errorf("a zero key: %q, %v", b, err)
	}
	k := optKey(pubKey(t))
	if err := k.UnmarshalText(nil); err != nil || !Key(k).IsZero() {
		t.Errorf("an empty key: %v, %v", k, err)
	}
}

type badSealer struct {
	data []byte
	err  error
}

func (b badSealer) Seal([]byte) (*keyseal.Blob, error)   { return nil, nil }
func (b badSealer) Unseal(*keyseal.Blob) ([]byte, error) { return b.data, b.err }

// TestUnsealKeyRefuses checks that a sealed key the hardware does not
// give back whole is an error, never a short key.
func TestUnsealKeyRefuses(t *testing.T) {
	defer func(s Sealer) { KeySealer = s }(KeySealer)
	KeySealer = badSealer{data: []byte{1, 2, 3}}
	if _, err := unsealKey(&keyseal.Blob{}); err == nil || !strings.Contains(err.Error(), "wrong length") {
		t.Errorf("a short key: %v", err)
	}
	gone := errors.New("the chip is gone")
	KeySealer = badSealer{err: gone}
	if _, err := unsealKey(&keyseal.Blob{}); !errors.Is(err, gone) {
		t.Errorf("a failed unseal: %v", err)
	}
}
