// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package l10n

import "strings"

// firstAppleLanguage is the first language of `defaults read -g
// AppleLanguages`, a list such as (\n    "ru-GB",\n    "en-GB"\n).
func firstAppleLanguage(list string) string {
	for _, l := range strings.Split(list, "\n") {
		l = strings.TrimLeft(strings.TrimSpace(l), `"`)
		end := strings.IndexFunc(l, func(r rune) bool { return !(r == '-' || r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z') })
		if end < 0 {
			end = len(l)
		}
		if end > 0 && l[0] != '-' {
			return l[:end]
		}
	}
	return ""
}
