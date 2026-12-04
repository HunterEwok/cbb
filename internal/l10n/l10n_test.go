// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package l10n

import "testing"

// The same cases as cbb's chooses_like_the_installers (member/src/l10n.rs):
// CBB_LANG first, then the locale, then the system's language only when the
// locale is empty; C is English and keeps the system out.
func TestChoose(t *testing.T) {
	for _, c := range []struct {
		env    map[string]string
		system string
		want   string
	}{
		{map[string]string{"CBB_LANG": "he", "LANG": "ru_RU.UTF-8"}, "ru-GB", "he"},
		{map[string]string{"CBB_LANG": "fr"}, "ru-GB", "en"},
		{map[string]string{"LANG": "es_ES.UTF-8"}, "ru-GB", "es"},
		{map[string]string{"LANG": "en_GB.UTF-8"}, "ru-GB", "en"},
		{map[string]string{"LANGUAGE": "zh:en", "LANG": "en_GB.UTF-8"}, "ru-GB", "zh"},
		{map[string]string{"LANGUAGE": "zh", "LANG": "C.UTF-8"}, "ru-GB", "en"},
		{map[string]string{"LANGUAGE": "zh", "LANG": "POSIX"}, "ru-GB", "en"},
		{map[string]string{}, "ru-GB", "ru"},
		{map[string]string{"LANGUAGE": "zh"}, "ru-GB", "ru"},
		{map[string]string{}, "", "en"},
		{map[string]string{}, "fr-FR", "en"},
		{map[string]string{"LANG": "ru:"}, "", "ru"},
	} {
		got := choose(func(k string) string { return c.env[k] }, func() string { return c.system })
		if got != c.want {
			t.Errorf("choose(%v, system %q) = %q, want %q", c.env, c.system, got, c.want)
		}
	}
}

// A Mac's list and a system locale file are read as the installers read
// them.
func TestSystemLanguage(t *testing.T) {
	for in, want := range map[string]string{
		"(\n    \"ru-GB\",\n    \"en-GB\"\n)\n": "ru-GB",
		"(\n    \"zh-Hans-CN\"\n)":              "zh-Hans-CN",
		"(\n    en\n)":                          "en",
		"":                                      "",
	} {
		if got := firstAppleLanguage(in); got != want {
			t.Errorf("firstAppleLanguage(%q) = %q, want %q", in, got, want)
		}
	}
	for in, want := range map[string]string{
		"# set by localectl\nLANG=\"ru_RU.UTF-8\"\n":  "ru_RU.UTF-8",
		"LANG=en_US.UTF-8\nLC_MESSAGES=he_IL.UTF-8\n": "he_IL.UTF-8",
		"LANG=es_ES.UTF-8\nLANGUAGE=sw:es\n":          "sw:es",
		"LANG=C.UTF-8\nLANGUAGE=ru\n":                 "C.UTF-8",
		"LC_TIME=ru_RU.UTF-8\n":                       "",
	} {
		if got := systemLocale(in); got != want {
			t.Errorf("systemLocale(%q) = %q, want %q", in, got, want)
		}
	}
}

func TestText(t *testing.T) {
	once.Do(func() {})
	lang = "es"
	table := map[string]map[string]string{"es": {"Hello": "Hola"}}
	if got := Text(table, "Hello"); got != "Hola" {
		t.Errorf("Text = %q", got)
	}
	if got := Text(table, "Bye"); got != "Bye" {
		t.Errorf("Text of an untranslated text = %q", got)
	}
}
