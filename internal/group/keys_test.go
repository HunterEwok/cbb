// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package group

import (
	"crypto"
	"testing"

	"github.com/HunterEwok/cbb/internal/tpmkey/tpmtest"
)

// useTPM points the package at the TPM that tpmtest started, for one test.
func useTPM(t *testing.T) {
	tpmtest.Start(t)
	ReopenTPM()
	t.Cleanup(ReopenTPM)
}

// TestKeysInTPM checks that a new device key goes into the TPM, that its
// held form loads the same key again, and that CBB_TPM=off makes none there.
func TestKeysInTPM(t *testing.T) {
	useTPM(t)
	k := NewHardwareKey()
	if k == nil {
		t.Fatalf("no hardware key with a TPM: %s", WhyNotHardware())
	}
	if why := WhyNotHardware(); why != "" {
		t.Errorf("the TPM made a key, and yet: %s", why)
	}
	held, ok := HeldOf(k)
	if !ok || held.TPM == nil {
		t.Fatalf("the held form of a key in the TPM: %+v, %v", held, ok)
	}
	got, err := held.Load()
	if err != nil {
		t.Fatal(err)
	}
	if again, ok := HeldOf(got); !ok || again.TPM == nil || !got.Public().(interface{ Equal(crypto.PublicKey) bool }).Equal(k.Public()) {
		t.Fatal("the loaded key is not the TPM's")
	}

	t.Setenv(TPMEnv, "off")
	if NewHardwareKey() != nil {
		t.Error("CBB_TPM=off made a key in hardware")
	}
}
