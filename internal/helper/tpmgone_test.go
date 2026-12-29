// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package helper

import (
	"encoding/json"
	"testing"

	"github.com/HunterEwok/cbb/internal/group"
	"github.com/HunterEwok/cbb/internal/tpmkey/tpmtest"
)

// A TPM whose maker put no EK certificate into it gives an evidence that
// holds nothing, which is no error; a TPM that has one and goes meanwhile
// is one.
func TestEvidenceWithoutItsTPM(t *testing.T) {
	tpmtest.Start(t) // skips the test without swtpm
	for _, certified := range []bool{false, true} {
		sim, err := tpmtest.Launch(t.TempDir())
		if err != nil {
			t.Fatal(err)
		}
		t.Cleanup(sim.Stop)
		t.Setenv("CBB_TPM_SIMULATOR", sim.Addr)
		if certified {
			tpmtest.ProvisionEK(t)
		}
		group.ReopenTPM()
		t.Cleanup(group.ReopenTPM)
		s := New("test")
		s.HandleAttestation()
		held, _ := tpmKey(t)
		own := OwnEvidence{Held: held, Tag: "0123456789abcdef0123456789abcdef"}
		got := one(t, s, OpTPMEvidence, own)
		var ev Evidence
		if err := json.Unmarshal(got.Payload, &ev); err != nil || got.Error != "" || (ev.Format != "") != certified {
			t.Errorf("with an EK certificate %v: %+v, %v, %q", certified, ev, err, got.Error)
		}
		sim.Stop()
		if got := one(t, s, OpTPMEvidence, own); certified && got.Error == "" {
			t.Error("a TPM that is gone gave an evidence")
		}
	}
}
