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
// code asks, a write never leaves the process, and each allowed sign-in or
// Google Play edit is allowed at its own address only.
func TestReadOnlyRunRefusesWrites(t *testing.T) {
	hits := 0
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { hits++ }))
	t.Cleanup(srv.Close)
	other := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { hits++ }))
	t.Cleanup(other.Close)
	oldAPI, oldRuStore, oldSTS, oldIAM := apiBase, rustoreAPI, stsURL, iamCredentials
	apiBase, rustoreAPI, stsURL, iamCredentials = srv.URL+"/applications/", srv.URL, srv.URL+"/v1/token", srv.URL+"/iam/"
	signInURLs[srv.URL+"/token"] = true
	t.Cleanup(func() {
		apiBase, rustoreAPI, stsURL, iamCredentials = oldAPI, oldRuStore, oldSTS, oldIAM
		delete(signInURLs, srv.URL+"/token")
	})
	readOnlyRun = true
	t.Cleanup(func() { readOnlyRun = false })
	for _, c := range []struct {
		method, at string
		ok         bool
	}{
		{"GET", srv.URL + "/anything", true},
		{"POST", srv.URL + "/token", true},
		{"POST", srv.URL + "/v1/token", true},
		{"POST", srv.URL + "/public/auth", true},
		{"POST", srv.URL + "/iam/a@b:generateAccessToken", true},
		{"POST", srv.URL + "/applications/tools.cbb/edits", true},
		{"POST", srv.URL + "/applications/tools.cbb/edits/e1:validate", true},
		{"DELETE", srv.URL + "/applications/tools.cbb/edits/e1", true},
		// The same paths on any other host are writes.
		{"POST", other.URL + "/token", false},
		{"POST", other.URL + "/public/auth", false},
		{"POST", other.URL + "/iam/a@b:generateAccessToken", false},
		{"POST", other.URL + "/applications/tools.cbb/edits", false},
		{"POST", other.URL + "/x/edits", false},
		{"DELETE", other.URL + "/applications/tools.cbb/edits/e1", false},
		// And the writes themselves.
		{"POST", srv.URL + "/applications/tools.cbb/edits/e1:commit", false},
		{"DELETE", srv.URL + "/applications/tools.cbb/edits/e1/listings/en-US/phoneScreenshots", false},
		{"PUT", srv.URL + "/applications/tools.cbb/edits/e1/tracks/internal", false},
		{"PATCH", srv.URL + "/v1/appStoreVersions/v2", false},
		{"POST", srv.URL + "/public/v1/application/tools.cbb/version/1/commit", false},
		{"POST", srv.URL + "/api/publish/v2/app-submit", false},
		{"POST", srv.URL + "/api/publish/v3/app-submit", false},
	} {
		before := hits
		_, err := send(c.method, c.at, nil, nil)
		if c.ok != (err == nil) || c.ok != (hits > before) {
			t.Errorf("%s %s: err %v, reached the server %t", c.method, c.at, err, hits > before)
		}
		if !c.ok && (err == nil || !strings.Contains(err.Error(), "read-only run refused")) {
			t.Errorf("%s %s: %v", c.method, c.at, err)
		}
	}
	readOnlyRun = false
	if _, err := send("POST", srv.URL+"/x", nil, nil); err != nil {
		t.Fatalf("a writing run was refused: %v", err)
	}
}
