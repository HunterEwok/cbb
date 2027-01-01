// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import "testing"

func entitlements(groups ...string) []byte {
	s := "<plist><dict>"
	if groups != nil {
		s += "<key>keychain-access-groups</key>\n<array>\n"
		for _, g := range groups {
			s += "\t<string>$(AppIdentifierPrefix)" + g + "</string>\n"
		}
		s += "</array>"
	}
	return []byte(s + "</dict></plist>")
}

func TestTheShareExtensionHoldsNoKeys(t *testing.T) {
	share := "apps/ios/ShareExtension/ShareExtension.entitlements"
	if got := checkEntitlements(map[string][]byte{share: entitlements("tools.cbb.shared")}); len(got) != 1 {
		t.Errorf("the share extension with the app's keys: %q", got)
	}
	if got := checkEntitlements(map[string][]byte{share: entitlements()}); len(got) != 0 {
		t.Errorf("the share extension without a keychain group: %q", got)
	}
	widgets := "apps/ios/Widgets/Widgets.entitlements"
	if got := checkEntitlements(map[string][]byte{widgets: entitlements("tools.cbb.push", "tools.cbb.shared")}); len(got) != 2 {
		t.Errorf("the widgets with the app's keys: %q", got)
	}
	app := map[string][]byte{
		"apps/ios/CBB/CBB.entitlements": entitlements("tools.cbb.shared", "tools.cbb.push"),
		widgets:                         entitlements(),
		"apps/android/x.entitlements":   entitlements("tools.cbb.shared"),
	}
	if got := checkEntitlements(app); len(got) != 0 {
		t.Errorf("the groups each bundle needs: %q", got)
	}
}
