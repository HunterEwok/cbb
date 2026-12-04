// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

// A read-only run's guarantee lives in the transport: whatever a store's
// code asks, a write never leaves the process.
func TestReadOnlyRunRefusesWrites(t *testing.T) {
	hits := 0
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { hits++ }))
	t.Cleanup(srv.Close)
	readOnlyRun = true
	t.Cleanup(func() { readOnlyRun = false })
	for _, c := range []struct {
		method, path string
		ok           bool
	}{
		{"GET", "/anything", true},
		{"POST", "/token", true},
		{"POST", "/public/auth", true},
		{"POST", "/v1/projects/-/serviceAccounts/a@b:generateAccessToken", true},
		{"POST", "/applications/tools.cbb/edits", true},
		{"POST", "/applications/tools.cbb/edits/e1:validate", true},
		{"DELETE", "/applications/tools.cbb/edits/e1", true},
		{"POST", "/applications/tools.cbb/edits/e1:commit", false},
		{"DELETE", "/applications/tools.cbb/edits/e1/listings/en-US/phoneScreenshots", false},
		{"PUT", "/applications/tools.cbb/edits/e1/tracks/internal", false},
		{"PATCH", "/v1/appStoreVersions/v2", false},
		{"POST", "/public/v1/application/tools.cbb/version/1/commit", false},
		{"POST", "/api/publish/v2/app-submit", false},
	} {
		before := hits
		_, err := send(c.method, srv.URL+c.path, nil, nil)
		if c.ok != (err == nil) || c.ok != (hits > before) {
			t.Errorf("%s %s: err %v, reached the server %t", c.method, c.path, err, hits > before)
		}
		if !c.ok && (err == nil || !strings.Contains(err.Error(), "read-only run refused")) {
			t.Errorf("%s %s: %v", c.method, c.path, err)
		}
	}
	readOnlyRun = false
	if _, err := send("POST", srv.URL+"/x", nil, nil); err != nil {
		t.Fatalf("a writing run was refused: %v", err)
	}
}
