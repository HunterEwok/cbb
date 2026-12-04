// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
)

const report = `{
  "code_analysis": {"findings": {
    "android_insecure_ssl": {"files": {"org/conscrypt/Conscrypt.java": "1"}, "metadata": {"severity": "high"}},
    "android_temp_file": {"files": {"com/sun/jna/Native.java": "1"}, "metadata": {"severity": "warning"}}}},
  "manifest_analysis": {"manifest_findings": [
    {"rule": "explicitly_exported", "severity": "high", "component": ["Activity", "a.B"], "title": "t"},
    {"rule": "x", "severity": "warning", "component": [], "title": "w"}]},
  "network_security": {"network_findings": [{"description": "cleartext to example.org", "severity": "high"}]},
  "certificate_analysis": {"certificate_findings": [["high", "d", "Signed with SHA1withRSA"], ["info", "d", "Signed"]]},
  "binary_analysis": [{"name": "lib/x86/libcbb_ffi.so", "nx": {"is_nx": false, "severity": "high"}, "pie": {"severity": "info"}},
    {"name": "lib/arm64-v8a/libcbb_ffi.so", "nx": {"is_nx": false, "severity": "high"}},
    {"name": "lib/x86_64/libgotatun-5a07f40f8b2133be.so", "stack_canary": {"has_canary": false, "severity": "high"}}]
}`

func TestHighFindings(t *testing.T) {
	got, err := highFindings([]byte(report))
	if err != nil {
		t.Fatal(err)
	}
	want := []string{
		"binary lib/*/libcbb_ffi.so nx",
		"binary lib/*/libgotatun.so stack_canary",
		"certificate Signed with SHA1withRSA",
		"code android_insecure_ssl org/conscrypt/Conscrypt.java",
		"manifest explicitly_exported Activity a.B",
		"network cleartext to example.org",
	}
	if !reflect.DeepEqual(got, want) {
		t.Errorf("highFindings = %q, want %q", got, want)
	}
	if _, err := highFindings([]byte("not json")); err == nil {
		t.Error("read a report that is not JSON")
	}
}

// fakeMobSF answers as MobSF's REST API does, with the key it is given.
func fakeMobSF(t *testing.T, report string) *httptest.Server {
	t.Helper()
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/" {
			return
		}
		if r.Header.Get("Authorization") != "k" {
			http.Error(w, "no key", http.StatusUnauthorized)
			return
		}
		switch r.URL.Path {
		case "/api/v1/upload":
			f, _, err := r.FormFile("file")
			if err != nil {
				http.Error(w, err.Error(), http.StatusBadRequest)
				return
			}
			data, _ := io.ReadAll(f)
			if string(data) != "apk" {
				http.Error(w, "wrong file", http.StatusBadRequest)
				return
			}
			_, _ = io.WriteString(w, `{"hash": "h1"}`)
		case "/api/v1/scan", "/api/v1/scorecard":
			if r.FormValue("hash") != "h1" {
				http.Error(w, "wrong hash", http.StatusBadRequest)
				return
			}
			if r.URL.Path == "/api/v1/scan" {
				_, _ = io.WriteString(w, report)
			} else {
				_, _ = io.WriteString(w, `{"security_score": 57}`)
			}
		default:
			http.NotFound(w, r)
		}
	}))
	t.Cleanup(s.Close)
	return s
}

func TestRun(t *testing.T) {
	t.Setenv("MOBSF_API_KEY", "k")
	dir := t.TempDir()
	apk := filepath.Join(dir, "app.apk")
	if err := os.WriteFile(apk, []byte("apk"), 0o644); err != nil {
		t.Fatal(err)
	}
	one := `{"code_analysis": {"findings": {"android_insecure_ssl": {"files": {"org/conscrypt/Conscrypt.java": "1"}, "metadata": {"severity": "high"}}}}}`
	s := fakeMobSF(t, one)
	exceptions := func(body string) string {
		p := filepath.Join(dir, "exceptions.toml")
		if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
		return p
	}
	listed := "[[exception]]\nkind = \"mobsf\"\nfile = \"apps/android/app\"\nwhat = \"code android_insecure_ssl org/conscrypt/Conscrypt.java\"\nreason = \"r\"\nreview = 2027-06-01\n"
	var out strings.Builder
	if err := run([]string{"-url", s.URL, "-exceptions", exceptions(listed), "-out", dir, apk}, &out); err != nil {
		t.Fatalf("%v\n%s", err, &out)
	}
	if _, err := os.Stat(filepath.Join(dir, "app.report.json")); err != nil {
		t.Error("no report written")
	}
	if !strings.Contains(out.String(), "accepted: code android_insecure_ssl") {
		t.Errorf("output: %s", &out)
	}
	// Not listed: the run fails and names it.
	err := run([]string{"-url", s.URL, "-exceptions", exceptions("# none\n"), apk}, io.Discard)
	if err == nil || !strings.Contains(err.Error(), "does not list: code android_insecure_ssl") {
		t.Errorf("an unlisted finding: %v", err)
	}
	// Listed and gone: the run fails too.
	gone := listed + "\n[[exception]]\nkind = \"mobsf\"\nfile = \"apps/android/app\"\nwhat = \"code android_webview x\"\nreason = \"r\"\nreview = 2027-06-01\n"
	err = run([]string{"-url", s.URL, "-exceptions", exceptions(gone), apk}, io.Discard)
	if err == nil || !strings.Contains(err.Error(), "no APK shows any more; remove it: code android_webview x") {
		t.Errorf("a finding gone: %v", err)
	}
	// A wrong key is MobSF's refusal.
	t.Setenv("MOBSF_API_KEY", "wrong")
	if err := run([]string{"-url", s.URL, "-exceptions", exceptions(listed), apk}, io.Discard); err == nil {
		t.Error("a refused key passed")
	}
	t.Setenv("MOBSF_API_KEY", "")
	if err := run([]string{"-url", s.URL, apk}, io.Discard); err == nil {
		t.Error("ran without a key")
	}
}
