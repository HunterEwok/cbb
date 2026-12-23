// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tpmkey

import (
	"errors"
	"fmt"
	"os"

	"github.com/google/go-tpm/tpm2/transport"
	"github.com/google/go-tpm/tpm2/transport/windowstpm"
	"github.com/google/go-tpm/tpmutil/tbs"
)

// openDevice opens the TPM 2.0 through Windows' TPM Base Services, which
// every program shares. Windows keeps the owner hierarchy's password, so
// the keys go under its storage root key at PersistentSRK.
func openDevice() (transport.TPMCloser, error) {
	info, err := tbs.GetDeviceInfo()
	var answer tbs.Error
	switch {
	case errors.Is(err, tbs.ErrTPMNotFound), err != nil && !errors.As(err, &answer):
		// Without an answer, Windows has no TPM Base Services here.
		return nil, ErrNoTPM
	case err != nil:
		return nil, opening(err)
	case info.TPMVersion != tbs.TPMVersion20:
		return nil, ErrNoTPM
	}
	t, err := windowstpm.Open()
	if err != nil {
		return nil, opening(err)
	}
	return t, nil
}

// opening is the error of a TPM that did not open; os.ErrPermission when this
// program may not use it.
func opening(err error) error {
	if errors.Is(err, tbs.ErrAccessDenied) {
		return fmt.Errorf("tpmkey: %w: %w", os.ErrPermission, err)
	}
	return fmt.Errorf("tpmkey: %w", err)
}
