// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"strings"
)

// keyGroups names, for each iPhone bundle's entitlements, the keychain access
// groups it may hold: the app keeps this phone's member, admin and root keys
// (tools.cbb.shared) and the push keys (tools.cbb.push); the notification
// extension reads only the push keys; the share extension signs nothing and
// holds none (docs/threat-model.md, threat 32). Every other bundle
// holds none either.
var keyGroups = map[string][]string{
	"apps/ios/CBB/CBB.entitlements":                                 {"tools.cbb.shared", "tools.cbb.push"},
	"apps/ios/NotificationService/NotificationService.entitlements": {"tools.cbb.push"},
}

// checkEntitlements reports an iPhone bundle that holds a keychain access
// group it does not need.
func checkEntitlements(contents map[string][]byte) []string {
	var problems []string
	for name, data := range contents {
		if !strings.HasPrefix(name, "apps/ios/") || !strings.HasSuffix(name, ".entitlements") {
			continue
		}
		allowed := map[string]bool{}
		for _, g := range keyGroups[name] {
			allowed[g] = true
		}
		for _, g := range keychainGroups(string(data)) {
			if !allowed[g] {
				problems = append(problems, fmt.Sprintf("%s: holds the keychain access group %s, which this bundle does not need (docs/threat-model.md, threat 32)", name, g))
			}
		}
	}
	return problems
}

// keychainGroups gives the groups of an entitlements file's
// keychain-access-groups array, without the team prefix.
func keychainGroups(plist string) []string {
	i := strings.Index(plist, "<key>keychain-access-groups</key>")
	if i < 0 {
		return nil
	}
	rest := plist[i:]
	end := strings.Index(rest, "</array>")
	if end < 0 {
		return []string{"(an unclosed array)"}
	}
	var groups []string
	for _, part := range strings.Split(rest[:end], "<string>")[1:] {
		g, _, _ := strings.Cut(part, "</string>")
		g = strings.TrimPrefix(strings.TrimSpace(g), "$(AppIdentifierPrefix)")
		groups = append(groups, g)
	}
	return groups
}
