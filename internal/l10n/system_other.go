// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !darwin && !windows

package l10n

import "os"

// systemLanguage is the system locale, which systemd and the distributions
// keep in one of these files.
func systemLanguage() string {
	for _, f := range []string{"/etc/locale.conf", "/etc/default/locale"} {
		if b, err := os.ReadFile(f); err == nil {
			if l := systemLocale(string(b)); l != "" {
				return l
			}
		}
	}
	return ""
}
