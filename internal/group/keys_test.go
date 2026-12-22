// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package group

import (
	"bytes"
	"crypto"
	"encoding/json"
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
// held form loads the same key again, and that CBB_TPM=off keeps new keys
// in a file.
func TestKeysInTPM(t *testing.T) {
	useTPM(t)
	k, err := NewDeviceKey()
	if err != nil {
		t.Fatal(err)
	}
	if KeyStoreOf(k) != StoreHardware {
		t.Fatal("the device key is not in the TPM")
	}
	held, ok := HeldOf(k)
	if !ok {
		t.Fatal("a key in the TPM has no held form")
	}
	got, err := held.Load()
	if err != nil {
		t.Fatal(err)
	}
	if KeyStoreOf(got) != StoreHardware || !got.Public().(interface{ Equal(crypto.PublicKey) bool }).Equal(k.Public()) {
		t.Fatal("the loaded key is not the TPM's")
	}
	if NewHardwareKey() == nil {
		t.Errorf("no hardware key with a TPM: %s", WhyNotHardware())
	}

	t.Setenv(TPMEnv, "off")
	if k, err = NewDeviceKey(); err != nil || KeyStoreOf(k) != StoreFile {
		t.Errorf("CBB_TPM=off made a key in the %s", KeyStoreOf(k))
	}
}

// TestSealedInTPM checks that the TPM seals the bytes of a key, that they
// come back the same, and that the sealed form does not hold them.
func TestSealedInTPM(t *testing.T) {
	useTPM(t)
	key := []byte("thirty-two bytes of a secret key")
	b, err := (Sealer{}).Seal(key)
	if err != nil || b == nil || b.TPM == nil {
		t.Fatalf("Seal = %+v, %v", b, err)
	}
	held, err := json.Marshal(b)
	if err != nil {
		t.Fatal(err)
	}
	if bytes.Contains(held, key) {
		t.Fatal("the sealed form holds the key")
	}
	if got, err := (Sealer{}).Unseal(b); err != nil || !bytes.Equal(got, key) {
		t.Fatalf("Unseal = %q, %v", got, err)
	}
}
