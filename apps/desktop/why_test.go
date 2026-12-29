// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// documentedReasons are the codes of docs/apps.md, "Why it does not sync",
// with their levels and parameters as the table gives them.
func documentedReasons(t *testing.T) []control.WhyReason {
	t.Helper()
	data, err := os.ReadFile("../../docs/apps.md")
	if err != nil {
		t.Fatal(err)
	}
	// A checkout on Windows may end its lines with CR LF.
	doc := strings.ReplaceAll(string(data), "\r\n", "\n")
	start := strings.Index(doc, "\n## Why it does not sync\n")
	if start < 0 {
		t.Fatal("docs/apps.md has no section Why it does not sync")
	}
	doc = doc[start+1:]
	if end := strings.Index(doc, "\n## "); end >= 0 {
		doc = doc[:end]
	}
	row := regexp.MustCompile("(?m)^\\| `([a-z_]+)` \\| `([a-z]+)`[^|]* \\| ([^|]*) \\|")
	var out []control.WhyReason
	for _, m := range row.FindAllStringSubmatch(doc, -1) {
		r := control.WhyReason{Code: m[1], Level: m[2]}
		params := m[3]
		if strings.Contains(params, "`until_ms`") {
			r.UntilMS = 1893456000000 // 2030-01-01
		}
		if strings.Contains(params, "`device`") {
			r.Device = "Home server"
		}
		if strings.Contains(params, "`devices`") {
			r.Devices = []string{"MacBook", "Pixel"}
		}
		if strings.Contains(params, "`value`") {
			r.Value = "0.9.1"
		}
		if strings.Contains(params, "`detail`") {
			r.Detail = "the detail of " + m[1]
		}
		out = append(out, r)
	}
	if len(out) < 20 {
		t.Fatalf("read %d codes from docs/apps.md", len(out))
	}
	return out
}

// named are the reasons whose sentence names the devices it is about, in
// the words every app shares (apps/ios WhyView.swift, apps/android Why.kt,
// apps/silica WhySection.qml): the main device that does not answer, and
// the devices that are offline, have sync off or are muted.
var named = map[string]bool{"host_silent": true, "devices_offline": true, "devices_sync_off": true, "devices_muted": true}

// why: the window's Why it does not sync shows every code of the table in
// words of its own, never the bare code, naming the devices where the
// apps' shared wording does; the first reason leads; with error details on
// each row shows its code and detail; with no reason it says everything
// syncs.
func (w *window) why(t *testing.T) {
	w.t = t
	reasons := documentedReasons(t)
	w.svc.mu.Lock()
	w.svc.status.Why = reasons
	w.svc.mu.Unlock()
	defer func() {
		w.svc.mu.Lock()
		w.svc.status.Why = nil
		w.svc.mu.Unlock()
	}()
	t.Setenv("CBB_DEBUG", "0")
	w.open("en")
	w.eval(`$click("#settings"); $click("#advanced-why")`, nil)
	w.wait(`$all("#why-list .why").length > 0`)
	type row struct {
		Code, Title, Text string
		Main              bool
	}
	read := func() []row {
		var rows []row
		w.eval(`$all("#why-list .why").map((e) => ({code: e.dataset.code, title: e.firstElementChild.textContent, text: e.textContent, main: e.classList.contains("main")}))`, &rows)
		return rows
	}
	rows := read()
	if len(rows) != len(reasons) {
		t.Fatalf("%d rows for %d reasons", len(rows), len(reasons))
	}
	titles := map[string]string{}
	for i, r := range reasons {
		got := rows[i]
		if got.Code != r.Code || got.Main != (i == 0) {
			t.Errorf("row %d: %+v for %s", i, got, r.Code)
		}
		if got.Title == r.Code || strings.Contains(got.Title, "_") || !strings.HasSuffix(got.Title, ".") {
			t.Errorf("%s has no words of its own: %q", r.Code, got.Title)
		}
		if other, ok := titles[got.Title]; ok {
			t.Errorf("%s and %s read the same: %q", r.Code, other, got.Title)
		}
		titles[got.Title] = r.Code
		for _, name := range append([]string{r.Device}, r.Devices...) {
			if named[r.Code] && name != "" && !strings.Contains(got.Title, name) {
				t.Errorf("%s does not name %q: %q", r.Code, name, got.Title)
			}
		}
		if r.UntilMS > 0 && !strings.Contains(got.Title, "2030") && !strings.Contains(got.Title, "Jan") {
			t.Errorf("%s does not say until when: %q", r.Code, got.Title)
		}
		if strings.Contains(got.Text, r.Detail) && r.Detail != "" {
			t.Errorf("%s shows its detail with error details off: %q", r.Code, got.Text)
		}
	}
	// With error details on, each row shows its code and its detail.
	t.Setenv("CBB_DEBUG", "1")
	w.eval(`$q("#why-dialog").close()`, nil)
	w.open("en")
	w.eval(`$click("#settings"); $click("#advanced-why")`, nil)
	w.wait(`$all("#why-list .why .mono").length > 0`)
	for i, got := range read() {
		r := reasons[i]
		want := r.Code
		if r.Detail != "" {
			want += ": " + r.Detail
		}
		if !strings.Contains(got.Text, want) {
			t.Errorf("%s with details on: %q, want %q in it", r.Code, got.Text, want)
		}
	}
	// No reason: everything syncs.
	w.svc.mu.Lock()
	w.svc.status.Why = nil
	w.svc.mu.Unlock()
	w.eval(`$q("#why-dialog").close()`, nil)
	w.open("en")
	w.eval(`$click("#settings"); $click("#advanced-why")`, nil)
	w.wait(`$q("#why-list").textContent === "Everything syncs."`)
}

// invite: Device far away? in the add dialog sends an invitation
// (docs/protocol.md, section 12): the dialog shows its QR code, its text
// and until when it holds, then the device that used it with its
// fingerprint, which the user admits; the service hears the yes, and the dialog
// closes once the invitation ends.
func (w *window) invite(t *testing.T) {
	w.t = t
	old := adminRun
	// Opening the add dialog begins to add a device too.
	adminRun = func(args []string, input string, details bool) error {
		if args[0] == "invite" {
			return w.svc.invites(args)
		}
		return w.fakeDangerousRun(args, input, details)
	}
	defer func() { adminRun = old }()
	own := func(path bool) {
		w.svc.mu.Lock()
		defer w.svc.mu.Unlock()
		w.svc.status.Away = &control.Away{On: true, Address: "server.example:443", SecretPath: path}
	}
	own(true)
	defer func() {
		w.svc.mu.Lock()
		defer w.svc.mu.Unlock()
		w.svc.status.Away = nil
	}()
	w.open("en")
	w.eval(`$click("#add"); $click("#invite")`, nil)
	w.wait(`!$q("#invite-code").hidden && !$q("#invite-own-server").hidden`)
	w.svc.uses()
	w.wait(`!$q("#invite-ask").hidden`)
	var shown struct{ Code, Text, Ends, Ask, Fingerprint string }
	w.eval(`({code: $q("#invite-qr").src.slice(0, 22), text: $q("#invite-text").textContent, ends: $q("#invite-ends").textContent,
		ask: $q("#invite-ask-title").textContent, fingerprint: $q("#invite-fingerprint").textContent})`, &shown)
	if shown.Code != "data:image/png;base64," || shown.Text != testInvite || !strings.HasPrefix(shown.Ends, "The invitation is valid until ") {
		t.Errorf("the invitation: %+v", shown)
	}
	if !strings.Contains(shown.Ask, "Anna's laptop (Computer)") || shown.Fingerprint != testFingerprint {
		t.Errorf("the device that used it: %+v", shown)
	}
	w.eval(`$click("#invite-yes")`, nil)
	w.wait(`$q("#invite-ask").hidden && $q("#invite-wait").textContent === "Waiting for Anna's laptop…"`)
	if got := w.svc.did(); got[len(got)-1] != "yes" {
		t.Errorf("the service heard %q", got)
	}
	w.svc.stands(pairingState{State: "done", Name: "Anna's laptop"})
	w.wait(`!$q("#invite-dialog").open`)
}
