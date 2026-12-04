// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package l10n chooses the language of the Go programs' messages to the
// user as cbb (member/src/l10n.rs) and the installers (packaging/l10n.sh,
// packaging/windows/l10n.ps1) choose theirs: CBB_LANG when it is set; else
// the locale (LANGUAGE unless the locale is C, LC_ALL, LC_MESSAGES, LANG);
// else, when the locale is empty, the system's language (a Mac's first
// language in its settings, as the user who ran sudo has them; Windows'
// display language; the system locale of /etc/locale.conf or
// /etc/default/locale elsewhere); else English, as for a language the
// project has no translation for.
package l10n

import (
	"os"
	"strings"
	"sync"
)

// Languages are the project's languages besides English.
var Languages = []string{"ar", "es", "he", "hi", "ru", "sw", "zh"}

// Pick is the language of the first value set: one of Languages or "en".
// A value may be a list (LANGUAGE's ru:en), and C and POSIX mean English.
func Pick(values ...string) string {
	for _, v := range values {
		if v == "" {
			continue
		}
		for _, e := range strings.Split(v, ":") {
			code := e
			if i := strings.IndexAny(e, "_.@-"); i >= 0 {
				code = e[:i]
			}
			code = strings.ToLower(code)
			switch {
			case code == "c" || code == "posix" || code == "en":
				return "en"
			case contains(Languages, code):
				return code
			}
		}
		// The first value set decides, as in gettext.
		return "en"
	}
	return "en"
}

func contains(list []string, s string) bool {
	for _, l := range list {
		if l == s {
			return true
		}
	}
	return false
}

// isC tells a C or POSIX locale, in which LANGUAGE does not count.
func isC(locale string) bool {
	return locale == "C" || strings.HasPrefix(locale, "C.") || locale == "POSIX"
}

// choose is the language from CBB_LANG, the locale's variables (getenv)
// and, only when the locale is empty, the system's.
func choose(getenv func(string) string, system func() string) string {
	if l := getenv("CBB_LANG"); l != "" {
		return Pick(l)
	}
	locale := ""
	for _, k := range []string{"LC_ALL", "LC_MESSAGES", "LANG"} {
		if locale = getenv(k); locale != "" {
			break
		}
	}
	switch {
	case locale == "":
		return Pick(system())
	case isC(locale):
		return "en"
	}
	return Pick(getenv("LANGUAGE"), locale)
}

// systemLocale is the locale a system locale file sets (KEY=value lines,
// values maybe quoted), in the variables' order of precedence.
func systemLocale(text string) string {
	get := func(key string) string {
		for _, l := range strings.Split(text, "\n") {
			if v, ok := strings.CutPrefix(strings.TrimSpace(l), key+"="); ok {
				if v = strings.Trim(strings.TrimSpace(v), `"'`); v != "" {
					return v
				}
			}
		}
		return ""
	}
	for _, k := range []string{"LC_ALL", "LC_MESSAGES", "LANG"} {
		if v := get(k); v != "" {
			if list := get("LANGUAGE"); list != "" && !isC(v) {
				return list
			}
			return v
		}
	}
	return ""
}

var (
	once sync.Once
	lang string
)

// Lang is the user's language, chosen once.
func Lang() string {
	once.Do(func() { lang = choose(os.Getenv, systemLanguage) })
	return lang
}

// Text is the translation of the English text into the user's language
// that table holds (language, then English text), or the English text.
func Text(table map[string]map[string]string, english string) string {
	if t := table[Lang()][english]; t != "" {
		return t
	}
	return english
}
