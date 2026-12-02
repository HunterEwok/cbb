// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"embed"
	"encoding/json"

	"github.com/HunterEwok/cbb/internal/l10n"
)

// catalogs are the translations of what cbb-helper says to a person,
// l10n/<language>.json, each an object from the English text to the
// translated one; tools/repocheck checks that every language translates
// every text.
//
//go:embed l10n/*.json
var catalogs embed.FS

// texts are the catalogs by language.
var texts = func() map[string]map[string]string {
	out := map[string]map[string]string{}
	for _, lang := range l10n.Languages {
		b, err := catalogs.ReadFile("l10n/" + lang + ".json")
		if err != nil {
			continue
		}
		m := map[string]string{}
		if json.Unmarshal(b, &m) == nil {
			out[lang] = m
		}
	}
	return out
}()

// tr is the English text in the user's language (internal/l10n).
func tr(english string) string {
	return l10n.Text(texts, english)
}
