// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package l10n

import (
	"os"
	"os/exec"
)

// systemLanguage is the first of the user's languages in a Mac's settings,
// the user who ran sudo when root runs this.
func systemLanguage() string {
	cmd := exec.Command("/usr/bin/defaults", "read", "-g", "AppleLanguages")
	if u := os.Getenv("SUDO_USER"); u != "" && os.Geteuid() == 0 {
		cmd = exec.Command("/usr/bin/sudo", "-n", "-u", u, "/usr/bin/defaults", "read", "-g", "AppleLanguages")
	}
	out, err := cmd.Output()
	if err != nil {
		return ""
	}
	return firstAppleLanguage(string(out))
}
