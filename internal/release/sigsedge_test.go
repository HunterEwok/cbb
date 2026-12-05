// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package release

import (
	"bytes"
	"errors"
	"strings"
	"testing"
	"testing/iotest"

	"github.com/cloudflare/circl/sign/slhdsa"
)

// TestOnlyTheTwoAlgorithms checks that keys of other SLH-DSA parameter
// sets are no release keys (docs/protocol.md, "Two signatures": ES256 and
// SLH-DSA-SHA2-128s only).
func TestOnlyTheTwoAlgorithms(t *testing.T) {
	pub, _, err := slhdsa.GenerateKey(nil, slhdsa.SHA2_128f)
	if err != nil {
		t.Fatal(err)
	}
	if _, _, err := MarshalPublic(pub); err == nil || !strings.Contains(err.Error(), "not SLH-DSA-SHA2-128s") {
		t.Errorf("an SLH-DSA-SHA2-128f key: %v", err)
	}
	s, err := GenerateSigner()
	if err != nil {
		t.Fatal(err)
	}
	alg, spki, err := MarshalPublic(s[0].Public())
	if err != nil || alg != AlgES256 {
		t.Fatal(alg, err)
	}
	if _, err := ParsePublic(alg, spki); err == nil {
		t.Error("an ES256 key read as an SLH-DSA half")
	}
	alg, spki, err = MarshalPublic(s[1].Public())
	if err != nil || alg != AlgSLHDSA {
		t.Fatal(alg, err)
	}
	if k, err := ParsePublic(alg, spki); err != nil || !k.(slhdsa.PublicKey).Equal(s[1].Public()) {
		t.Errorf("the SLH-DSA half: %v", err)
	}
}

// TestBodyAndFileLimits checks that a body over MaxBody refuses the file
// before any signature is looked at, and that a reader's failure is no
// file.
func TestBodyAndFileLimits(t *testing.T) {
	f := File{Body: bytes.Repeat([]byte{' '}, MaxBody+1)}
	if err := f.verify(nil); err == nil || !strings.Contains(err.Error(), "too large") {
		t.Errorf("a body too large: %v", err)
	}
	broken := errors.New("the disk is gone")
	if _, err := ReadAll(iotest.ErrReader(broken)); !errors.Is(err, broken) {
		t.Errorf("a failed read: %v", err)
	}
}
