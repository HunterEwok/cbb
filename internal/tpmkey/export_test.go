// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tpmkey

import "github.com/google/go-tpm/tpm2/transport"

// Between puts send between t and its TPM: it gets each command and the way
// to the TPM.
func Between(t *TPM, send func(command []byte, tpm transport.TPM) ([]byte, error)) {
	t.t = between{t.t, send}
}

type between struct {
	transport.TPMCloser
	send func([]byte, transport.TPM) ([]byte, error)
}

func (b between) Send(command []byte) ([]byte, error) { return b.send(command, b.TPMCloser) }

// Transport is the way to t's TPM.
func Transport(t *TPM) transport.TPM { return t.t }

// In is the same key in t, opened anew.
func (k *Key) In(t *TPM) *Key { return &Key{tpm: t, blob: k.blob, pub: k.pub} }

// In is the same attestation key in t, opened anew.
func (ak *AK) In(t *TPM) *AK {
	again := *ak
	again.tpm = t
	return &again
}
