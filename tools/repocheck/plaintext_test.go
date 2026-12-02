// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import "testing"

func TestAuroraLabelsShowPlainText(t *testing.T) {
	page := "apps/silica/qml/pages/P.qml"
	plain := "Page {\n    Label {\n        textFormat: Text.PlainText\n        text: app.member.lastText\n    }\n" +
		"    Label {\n        id: count\n        textFormat: Text.PlainText\n    }\n}\n"
	if got := checkPlainLabels(map[string][]byte{page: []byte(plain)}); len(got) != 0 {
		t.Errorf("plain labels: %q", got)
	}
	guessed := "Page {\n    Label {\n        text: app.member.lastText\n    }\n}\n"
	if got := checkPlainLabels(map[string][]byte{page: []byte(guessed)}); len(got) != 1 {
		t.Errorf("a label left to guess: %q", got)
	}
	other := map[string][]byte{"apps/harmony/x.qml": []byte(guessed), "apps/silica/qml/a.js": []byte(guessed)}
	if got := checkPlainLabels(other); len(got) != 0 {
		t.Errorf("outside the Aurora app's QML: %q", got)
	}
}
