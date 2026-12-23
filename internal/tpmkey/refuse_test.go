// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tpmkey_test

import (
	"bytes"
	"crypto"
	"crypto/rand"
	"encoding/binary"
	"errors"
	"testing"

	"github.com/HunterEwok/cbb/internal/tpmkey"
	"github.com/HunterEwok/cbb/internal/tpmkey/tpmtest"
	"github.com/google/go-tpm/tpm2"
	"github.com/google/go-tpm/tpm2/transport"
)

// Whatever command of an operation the TPM does not carry out, or answers
// with bytes cut short, the operation says so and gives nothing; only a key
// that stays loaded is no failure.
func TestEveryCommandMayFail(t *testing.T) {
	tpmtest.Start(t)
	tpmtest.ProvisionEK(t)
	tpm, err := tpmkey.Open()
	if err != nil {
		t.Fatal(err)
	}
	key, err := tpm.NewKey()
	if err != nil {
		t.Fatal(err)
	}
	ak, err := tpm.NewAK()
	if err != nil {
		t.Fatal(err)
	}
	sealed, err := tpm.Seal([]byte("a secret"))
	if err != nil {
		t.Fatal(err)
	}
	if err := tpm.Close(); err != nil {
		t.Fatal(err)
	}
	digest := make([]byte, 32)
	bad := errors.New("the TPM does not answer")
	ways := map[string]func(command []byte, tpm transport.TPM) ([]byte, error){
		"no answer": func([]byte, transport.TPM) ([]byte, error) { return nil, bad },
		"a short answer": func(command []byte, tpm transport.TPM) ([]byte, error) {
			answer, err := tpm.Send(command)
			return answer[:min(len(answer), 12)], err
		},
	}
	for what, do := range map[string]func(*tpmkey.TPM) error{
		"a new key":             func(t *tpmkey.TPM) error { _, err := t.NewKey(); return err },
		"a new attestation key": func(t *tpmkey.TPM) error { _, err := t.NewAK(); return err },
		"the endorsement key":   func(t *tpmkey.TPM) error { _, err := t.Endorsement(); return err },
		"sealing":               func(t *tpmkey.TPM) error { _, err := t.Seal([]byte("a secret")); return err },
		"unsealing":             func(t *tpmkey.TPM) error { _, err := t.Unseal(sealed); return err },
		"loading and signing": func(t *tpmkey.TPM) error {
			k, err := t.LoadKey(key.Blob())
			if err != nil {
				return err
			}
			_, err = k.Sign(rand.Reader, digest, crypto.SHA256)
			return err
		},
		"certifying": func(t *tpmkey.TPM) error {
			_, _, err := ak.In(t).Certify(key.In(t), digest)
			return err
		},
	} {
		for how, fail := range ways {
			for nth := 0; ; nth++ {
				tpm, err := tpmkey.Open()
				if err != nil {
					t.Fatal(err)
				}
				plain := tpmkey.Transport(tpm)
				at, flush := 0, false
				tpmkey.Between(tpm, func(command []byte, to transport.TPM) ([]byte, error) {
					at++
					if at-1 != nth {
						return to.Send(command)
					}
					flush = tpm2.TPMCC(binary.BigEndian.Uint32(command[6:])) == tpm2.TPMCCFlushContext
					return fail(command, to)
				})
				err = do(tpm)
				failed := at > nth
				if failed && !flush && err == nil {
					t.Errorf("%s: command %d with %s went unnoticed", what, nth, how)
				}
				if !failed && err != nil {
					t.Errorf("%s, with nothing failing: %v", what, err)
				}
				flushAll(t, plain)
				_ = tpm.Close()
				if !failed {
					break
				}
			}
		}
	}
}

// flushAll takes out of the TPM what an operation left there whose answer
// was lost: without the kernel's resource manager it stays.
func flushAll(t *testing.T, to transport.TPM) {
	t.Helper()
	for _, first := range []uint32{0x80000000, 0x02000000} { // objects, sessions
		c, err := tpm2.GetCapability{Capability: tpm2.TPMCapHandles, Property: first, PropertyCount: 16}.Execute(to)
		if err != nil {
			t.Fatal(err)
		}
		handles, err := c.CapabilityData.Data.Handles()
		if err != nil {
			t.Fatal(err)
		}
		for _, h := range handles.Handle {
			if _, err := (tpm2.FlushContext{FlushHandle: h}).Execute(to); err != nil {
				t.Fatal(err)
			}
		}
	}
}

// A blob that is not one of this package's is refused before the TPM sees it.
func TestStrangeBlobs(t *testing.T) {
	tpmtest.Start(t)
	tpm, err := tpmkey.Open()
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = tpm.Close() }()
	k, err := tpm.NewKey()
	if err != nil {
		t.Fatal(err)
	}
	key := k.Blob()
	sealed, err := tpm.Seal([]byte("a secret"))
	if err != nil {
		t.Fatal(err)
	}
	with := func(b tpmkey.Blob, f func(*tpmkey.Blob)) tpmkey.Blob {
		b.Public, b.Private = bytes.Clone(b.Public), bytes.Clone(b.Private)
		f(&b)
		return b
	}
	short := func(b *tpmkey.Blob) { b.Public = b.Public[:1] }
	cut := func(b *tpmkey.Blob) { b.Public = []byte{0, 2, 0, 0x23} }
	private := func(b *tpmkey.Blob) { b.Private = b.Private[:1] }
	parent := func(b *tpmkey.Blob) { b.Parent = 5 }
	for name, b := range map[string]tpmkey.Blob{
		"no public area": with(key, short), "a public area cut short": with(key, cut), "a sealed object": sealed,
		"no private area": with(key, private), "an unknown parent": with(key, parent),
	} {
		if _, err := tpm.LoadKey(b); err == nil {
			t.Errorf("%s loaded as a key", name)
		}
	}
	for name, b := range map[string]tpmkey.Blob{
		"no public area": with(sealed, short), "a public area cut short": with(sealed, cut), "a key": key,
		"no private area": with(sealed, private), "an unknown parent": with(sealed, parent),
	} {
		if _, err := tpm.Unseal(b); err == nil {
			t.Errorf("%s unsealed", name)
		}
	}
	for _, n := range []int{0, tpmkey.MaxSealed + 1} {
		if _, err := tpm.Seal(make([]byte, n)); err == nil {
			t.Errorf("%d bytes sealed", n)
		}
	}
}
