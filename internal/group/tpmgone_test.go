// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package group

import (
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/keyseal"
	"github.com/HunterEwok/cbb/internal/tpmkey"
	"github.com/HunterEwok/cbb/internal/tpmkey/tpmtest"
)

// A TPM that is there and fails is no missing TPM: no key goes into it, a
// key it holds does not load, a secret is not left in the open as if there
// were no hardware, and the reason names the TPM.
func TestTPMThatFails(t *testing.T) {
	useTPM(t)
	k := NewHardwareKey()
	if k == nil {
		t.Fatalf("no key in the TPM: %s", WhyNotHardware())
	}
	held, _ := HeldOf(k)
	sealed, err := (Sealer{}).Seal([]byte("secret"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { keyErr = nil })
	fails := func(when, why string) {
		t.Helper()
		if NewHardwareKey() != nil {
			t.Errorf("%s: a new key", when)
		}
		if got := WhyNotHardware(); !strings.HasPrefix(got, why) || got == why {
			t.Errorf("%s: WhyNotHardware() = %q, want %q and the cause", when, got, why)
		}
		if _, err := held.Load(); err == nil || strings.Contains(err.Error(), "not there") {
			t.Errorf("%s: loading the key: %v", when, err)
		}
		if _, err := (Sealer{}).Unseal(sealed); err == nil || strings.Contains(err.Error(), "not there") {
			t.Errorf("%s: opening the secret: %v", when, err)
		}
	}

	// It goes while in use.
	sim, err := tpmtest.Launch(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("CBB_TPM_SIMULATOR", sim.Addr)
	ReopenTPM()
	if _, err := theTPM(); err != nil {
		t.Fatal(err)
	}
	sim.Stop()
	fails("gone while in use", "a key in the TPM: ")
	if b, err := (Sealer{}).Seal([]byte("secret")); err == nil {
		t.Errorf("sealed by a TPM that is gone: %+v", b)
	}

	// It does not open at all.
	ReopenTPM()
	fails("does not open", "the TPM: ")

	if _, err := (Sealer{}).Unseal(&keyseal.Blob{TPM: &tpmkey.Blob{}}); err == nil {
		t.Error("an empty blob opened")
	}
}
