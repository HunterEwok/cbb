// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package appletv

import (
	"errors"
	"testing"
)

// TestPairingError maps the TLV8 error codes of the HomeKit Accessory
// Protocol's pairing (HAP, "TLV Error Codes": 1 unknown, 2 authentication,
// 3 back-off, 4 max peers, 5 max tries, 6 unavailable, 7 busy), which the
// Companion protocol's pairing shares, to what the user is told.
func TestPairingError(t *testing.T) {
	for code, want := range map[byte]error{
		0x02: ErrCode,
		0x03: ErrBusy,
		0x04: ErrRefused,
		0x05: ErrBusy,
		0x06: ErrRefused,
		0x07: ErrBusy,
	} {
		if err := pairingError([]byte{code}); !errors.Is(err, want) {
			t.Errorf("code %d: %v, want %v", code, err, want)
		}
	}
	for _, code := range [][]byte{{0x01}, {0x09}, {}, {0x02, 0x00}} {
		err := pairingError(code)
		if err == nil || errors.Is(err, ErrCode) || errors.Is(err, ErrBusy) || errors.Is(err, ErrRefused) {
			t.Errorf("code %x: %v, want a plain failure", code, err)
		}
	}
}
