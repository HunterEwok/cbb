// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha512"
	"crypto/x509"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"sync"
	"testing"
)

// fakeRuStore answers the calls of RuStore's publishing API as its pages
// describe them, checks the token's signature with the key's public half,
// refuses a call without the token it gave, and logs what it took.
type fakeRuStore struct {
	pub   *rsa.PublicKey
	mu    sync.Mutex
	log   []string
	draft map[string]string
	shots map[int64]string // id → "ORIENTATION/ordinal/TYPE file"
	next  int64
	// requests is every request that arrived, as "METHOD path".
	requests []string
	extra    []map[string]any // versions listed before the usual ones
}

// list is the version list: an approved version waiting for manual
// publication, the release version on sale, and an alpha version on sale,
// newest first; extra versions go first.
func (f *fakeRuStore) list() []map[string]any {
	return append(append([]map[string]any{}, f.extra...),
		map[string]any{"versionId": 4100, "versionCode": 604, "versionStatus": "READY_FOR_PUBLICATION", "publishType": "MANUAL", "testingType": nil},
		map[string]any{"versionId": 4050, "versionCode": 603, "versionStatus": "ACTIVE", "publishType": "MANUAL", "testingType": "alpha"},
		map[string]any{"versionId": 4000, "versionCode": 602, "versionStatus": "ACTIVE", "publishType": "MANUAL", "testingType": nil},
	)
}

func (f *fakeRuStore) ok(w http.ResponseWriter, body any) {
	_ = json.NewEncoder(w).Encode(map[string]any{"code": "OK", "message": nil, "body": body, "timestamp": "now"})
}

func (f *fakeRuStore) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.requests = append(f.requests, r.Method+" "+r.URL.Path)
	if r.URL.Path == "/public/auth" {
		var a struct{ KeyID, Timestamp, Signature string }
		_ = json.NewDecoder(r.Body).Decode(&a)
		sig, _ := base64.StdEncoding.DecodeString(a.Signature)
		sum := sha512.Sum512([]byte(a.KeyID + a.Timestamp))
		if rsa.VerifyPKCS1v15(f.pub, crypto.SHA512, sum[:], sig) != nil {
			w.WriteHeader(http.StatusUnauthorized)
			_ = json.NewEncoder(w).Encode(map[string]any{"code": "error", "message": "Signature encode error"})
			return
		}
		f.log = append(f.log, "auth "+a.KeyID)
		f.ok(w, map[string]any{"jwe": "fake-jwe", "ttl": 900})
		return
	}
	if r.Header.Get("Public-Token") != "fake-jwe" {
		w.WriteHeader(http.StatusUnauthorized)
		_ = json.NewEncoder(w).Encode(map[string]any{"code": "error", "message": "no token"})
		return
	}
	file := func() string {
		mf, h, err := r.FormFile("file")
		if err != nil {
			return "no file"
		}
		b, _ := io.ReadAll(mf)
		return fmt.Sprintf("%s %d", h.Filename, len(b))
	}
	p := strings.TrimPrefix(r.URL.Path, "/public/")
	switch {
	case r.Method == "GET" && p == "v1/application/tools.cbb/version":
		if r.URL.Query().Get("filterTestingType") != "ALL" {
			f.ok(w, map[string]any{"content": []any{}})
			return
		}
		f.ok(w, map[string]any{"content": f.list()})
	case r.Method == "GET" && p == "v2/application/tools.cbb/version/4000":
		f.ok(w, map[string]any{"versionId": 4000, "appName": "CBB: Connect Beyond Borders", "shortDescription": "Old words", "fullDescription": "How\n• One & two."})
	case r.Method == "GET" && p == "v2/application/tools.cbb/version/4000/image/screenshot":
		f.ok(w, map[string]any{"content": []map[string]any{{"id": 1, "orientation": "PORTRAIT", "type": "SCREENSHOT"}}})
	case r.Method == "POST" && p == "v1/application/tools.cbb/version":
		_ = json.NewDecoder(r.Body).Decode(&f.draft)
		f.log = append(f.log, "draft")
		f.ok(w, 4242)
	case r.Method == "POST" && p == "v1/application/tools.cbb/version/4242/image/icon":
		f.log = append(f.log, "icon "+file())
		f.ok(w, nil)
	case r.Method == "GET" && p == "v2/application/tools.cbb/version/4242/image/screenshot":
		var ids []int64
		for id := range f.shots {
			ids = append(ids, id)
		}
		sort.Slice(ids, func(i, j int) bool { return ids[i] < ids[j] })
		var list []map[string]any
		for _, id := range ids {
			// f.shots: "ORIENTATION/ordinal/TYPE file size"
			path, _, _ := strings.Cut(f.shots[id], " ")
			parts := strings.Split(path, "/")
			list = append(list, map[string]any{"id": id, "orientation": parts[0], "type": parts[len(parts)-1]})
		}
		f.ok(w, map[string]any{"content": list})
	case r.Method == "DELETE" && strings.HasPrefix(p, "v2/application/tools.cbb/version/4242/image/screenshot/"):
		var id int64
		_, _ = fmt.Sscan(strings.TrimPrefix(p, "v2/application/tools.cbb/version/4242/image/screenshot/"), &id)
		delete(f.shots, id)
		f.log = append(f.log, fmt.Sprintf("delete %d", id))
		f.ok(w, nil)
	case r.Method == "POST" && strings.HasPrefix(p, "v2/application/tools.cbb/version/4242/image/screenshot/"):
		shot := strings.TrimPrefix(p, "v2/application/tools.cbb/version/4242/image/screenshot/")
		// RuStore: "uploading screenshots of different orientations is
		// forbidden", read per device type as its own list example has it.
		for _, had := range f.shots {
			path, _, _ := strings.Cut(had, " ")
			o, _, _ := strings.Cut(path, "/")
			if strings.HasSuffix(path, "/"+shot[strings.LastIndex(shot, "/")+1:]) && !strings.HasPrefix(shot, o+"/") {
				w.WriteHeader(http.StatusBadRequest)
				_ = json.NewEncoder(w).Encode(map[string]any{"code": "error", "message": "different orientation"})
				return
			}
		}
		f.next++
		f.shots[f.next] = shot + " " + file()
		f.log = append(f.log, "screenshot "+f.shots[f.next])
		f.ok(w, nil)
	case r.Method == "POST" && p == "v1/application/tools.cbb/version/4242/aab":
		f.log = append(f.log, "aab "+file())
		f.ok(w, nil)
	case r.Method == "POST" && p == "v1/application/tools.cbb/version/4100/publish-settings":
		var body map[string]any
		_ = json.NewDecoder(r.Body).Decode(&body)
		f.log = append(f.log, fmt.Sprintf("publish-settings %v", body["partialValue"]))
		f.ok(w, nil)
	case r.Method == "POST" && p == "v1/application/tools.cbb/version/4100/publish":
		f.log = append(f.log, "publish 4100")
		f.ok(w, nil)
	case r.Method == "POST" && p == "v1/application/tools.cbb/version/4242/commit":
		f.log = append(f.log, strings.TrimSuffix("commit "+r.URL.RawQuery, " "))
		f.ok(w, nil)
	default:
		w.WriteHeader(http.StatusNotFound)
		_ = json.NewEncoder(w).Encode(map[string]any{"code": "error", "message": "unexpected " + r.Method + " " + p})
	}
}

// rustoreKey makes a throwaway key as RuStore Console gives it: base64 of PKCS#8.
// sizes matches a picture's name and byte count in the fake's log.
var sizes = regexp.MustCompile(`\.png \d+`)

func rustoreKey(t *testing.T) (*rsa.PrivateKey, string) {
	t.Helper()
	k, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		t.Fatal(err)
	}
	der, _ := x509.MarshalPKCS8PrivateKey(k)
	return k, base64.StdEncoding.EncodeToString(der)
}

func setupRuStore(t *testing.T) *fakeRuStore {
	t.Helper()
	k := testKey()
	der, _ := x509.MarshalPKCS8PrivateKey(k)
	key := base64.StdEncoding.EncodeToString(der)
	f := &fakeRuStore{pub: &k.PublicKey, shots: map[int64]string{
		7: "PORTRAIT/0/SCREENSHOT old.png 1", 8: "PORTRAIT/1/SCREENSHOT old.png 1",
		9: "LANDSCAPE/0/TABLET_SCREENSHOT copied.png 1", 10: "LANDSCAPE/0/TV_SCREENSHOT copied.png 1",
	}, next: 100}
	srv := httptest.NewServer(faulty(f))
	t.Cleanup(srv.Close)
	old := rustoreAPI
	rustoreAPI = srv.URL
	t.Cleanup(func() { rustoreAPI = old })
	t.Setenv("RUSTORE_KEY_ID", "1275328")
	t.Setenv("RUSTORE_KEY", key)
	return f
}

func TestRuStoreKeyCheck(t *testing.T) {
	f := setupRuStore(t)
	if err := rustoreCommand([]string{"-root", repoPages(t), "-check"}); err != nil {
		t.Fatal(err)
	}
	if strings.Join(f.log, "\n") != "auth 1275328" {
		t.Fatalf("log %v", f.log)
	}
}

func TestRuStorePublish(t *testing.T) {
	f := setupRuStore(t)
	root := repoPages(t)
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), strings.Repeat("a", 3000))
	if err := rustoreCommand([]string{"-root", root, aab}); err != nil {
		t.Fatal(err)
	}
	want := []string{
		"auth 1275328", "draft", "icon icon.png 0",
		"delete 7", "delete 8", "delete 9",
		"screenshot PORTRAIT/0/SCREENSHOT 1.png 0", "screenshot PORTRAIT/1/SCREENSHOT 2.png 0", "screenshot PORTRAIT/2/SCREENSHOT 3.png 0",
		"screenshot LANDSCAPE/0/TABLET_SCREENSHOT 1.png 0",
		"aab cbb.aab 3000", "commit",
	}
	// The page has no TV pictures: the TV screenshot RuStore copied stays.
	if f.shots[10] != "LANDSCAPE/0/TV_SCREENSHOT copied.png 1" {
		t.Fatalf("the copied TV screenshot: %v", f.shots)
	}
	got := strings.Join(f.log, "\n")
	// The pictures' sizes vary with the encoder; compare without them.
	got = sizes.ReplaceAllString(got, ".png 0")
	if got != strings.Join(want, "\n") {
		t.Fatalf("calls:\n%s\nwant:\n%s", got, strings.Join(want, "\n"))
	}
	if f.draft["whatsNew"] != "0.6.4 in ru-RU." || f.draft["publishType"] != "INSTANTLY" ||
		f.draft["shortDescription"] != "One clipboard ru-RU" || f.draft["fullDescription"] != "How\n• One & two." ||
		f.draft["appName"] != "CBB: Connect Beyond Borders" {
		t.Fatalf("draft %v", f.draft)
	}
}

func TestRuStoreWrongKey(t *testing.T) {
	setupRuStore(t)
	_, other := rustoreKey(t)
	t.Setenv("RUSTORE_KEY", other)
	err := rustoreCommand([]string{"-root", repoPages(t), "-check"})
	if err == nil || !strings.Contains(err.Error(), "Signature encode error") {
		t.Fatalf("err %v", err)
	}
}

func TestRuStoreNeedsWhatsNew(t *testing.T) {
	f := setupRuStore(t)
	root := repoPages(t)
	write(t, filepath.Join(root, versionFile), "versionName=0.6.5\nversionCode=605\n")
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	err := rustoreCommand([]string{"-root", root, aab})
	if err == nil || !strings.Contains(err.Error(), "changelogs/605.txt") {
		t.Fatalf("err %v", err)
	}
	if strings.Contains(strings.Join(f.log, " "), "draft") {
		t.Fatalf("a draft without \"What's new\": %v", f.log)
	}
}

// apps/stores.toml's release mode and update priority, the TV texts and the
// note for moderators reach the draft and the commit.
func TestRuStoreDraftSettings(t *testing.T) {
	f := setupRuStore(t)
	root := repoPages(t)
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[rustore]\nenabled = true\nwrite = true\nrelease = \"at-once\"",
		"[rustore]\nenabled = true\nwrite = true\nrelease = \"staged\"\npercent = 25\nupdate-priority = 3", 1))
	write(t, filepath.Join(root, storeTexts, "ru-RU", "tv_short_description.txt"), "One clipboard on the TV\n")
	write(t, filepath.Join(root, storeTexts, "ru-RU", "moderator_notes.txt"), "Pair two devices by the QR code.\n")
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	if err := rustoreCommand([]string{"-root", root, aab}); err != nil {
		t.Fatal(err)
	}
	if got := f.log[len(f.log)-1]; got != "commit priorityUpdate=3" {
		t.Errorf("commit %q", got)
	}
	var d map[string]any
	raw, _ := rustoreDraft(root, 604, storeConfig{Release: "staged", Percent: 25})
	_ = json.Unmarshal(raw, &d)
	for k, want := range map[string]any{
		"publishType": "INSTANTLY", "partialValue": 25.0, "shortDescriptionTv": "One clipboard on the TV",
		"fullDescriptionTv": "How\n• One & two.", "whatsNewTv": "0.6.4 in ru-RU.", "moderInfo": "Pair two devices by the QR code.",
	} {
		if d[k] != want {
			t.Errorf("%s = %v, want %v", k, d[k], want)
		}
	}
	if f.draft["publishType"] != "INSTANTLY" || f.draft["shortDescriptionTv"] != "One clipboard on the TV" {
		t.Errorf("draft %v", f.draft)
	}
	raw, _ = rustoreDraft(root, 604, storeConfig{Release: "manual"})
	d = nil
	_ = json.Unmarshal(raw, &d)
	if _, ok := d["partialValue"]; d["publishType"] != "MANUAL" || ok {
		t.Errorf("manual %v", d)
	}
}

// A dry run reads the version on sale and writes nothing: every request
// that reached RuStore was a read or the sign-in.
func TestRuStoreDryRun(t *testing.T) {
	f := setupRuStore(t)
	root := repoPages(t)
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	for _, args := range [][]string{{"-dry-run", aab}, {"-pages"}} {
		f.requests = nil
		if err := rustoreCommand(append([]string{"-root", root}, args...)); err != nil {
			t.Fatal(err)
		}
		assertReadOnly(t, rustoreAPI, f.requests, 4)
	}
	if err := rustoreCommand([]string{"-root", root, "-pages", aab}); err == nil {
		t.Fatal("-pages took a bundle")
	}
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[rustore]\nenabled = true\nwrite = true", "[rustore]\nenabled = true\nwrite = false", 1))
	if err := rustoreCommand([]string{"-root", root, aab}); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("err %v", err)
	}
	// The owner's first write fills the draft and leaves it out of moderation.
	f.log = nil
	if err := rustoreCommand([]string{"-root", root, "-first-write", aab}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, "\n"); strings.Contains(got, "commit") || !strings.Contains(got, "aab cbb.aab") {
		t.Fatalf("first write:\n%s", got)
	}
}

// assertReadOnly fails unless every request a stand-in took is one a
// read-only run may make, and at least min of them arrived.
func assertReadOnly(t *testing.T, base string, requests []string, min int) {
	t.Helper()
	if len(requests) < min {
		t.Errorf("%d requests, want at least %d: %v", len(requests), min, requests)
	}
	for _, r := range requests {
		method, path, _ := strings.Cut(r, " ")
		if !readsOnly(method, base+path) {
			t.Errorf("a read-only run made %s", r)
		}
	}
}

// -release publishes the approved version of the version code, its share
// first when not everyone, and refuses anything else.
func TestRuStoreRelease(t *testing.T) {
	f := setupRuStore(t)
	root := repoPages(t)
	rel := func(args ...string) error {
		return rustoreCommand(append([]string{"-root", root, "-release"}, args...))
	}
	for _, c := range []struct {
		args []string
		want string
	}{
		{[]string{"-percent", "100"}, "-version-code N and -percent"},
		{[]string{"-version-code", "604"}, "-version-code N and -percent"},
		{[]string{"-version-code", "604", "-percent", "30"}, "5, 10, 25, 50, 75 or 100"},
		{[]string{"-version-code", "604", "-percent", "100", "cbb.aab"}, "takes no bundle"},
		{[]string{"-version-code", "605", "-percent", "100"}, "no version of version code 605"},
		{[]string{"-version-code", "602", "-percent", "100"}, "is ACTIVE; only an approved one"},
	} {
		if err := rel(c.args...); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Fatalf("%v: %v, want %q", c.args, err, c.want)
		}
	}
	f.log, f.requests = nil, nil
	if err := rel("-version-code", "604", "-percent", "25", "-dry-run"); err != nil {
		t.Fatal(err)
	}
	assertReadOnly(t, rustoreAPI, f.requests, 2)
	if strings.Join(f.log, "\n") != "auth 1275328" {
		t.Fatalf("a dry run wrote: %v", f.log)
	}
	f.log = nil
	if err := rel("-version-code", "604", "-percent", "25"); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, "\n"); got != "auth 1275328\npublish-settings 25\npublish 4100" {
		t.Fatalf("calls: %s", got)
	}
	f.log = nil
	if err := rel("-version-code", "604", "-percent", "100"); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, "\n"); got != "auth 1275328\npublish 4100" {
		t.Fatalf("calls: %s", got)
	}
	f.extra = []map[string]any{{"versionId": 4200, "versionCode": 606, "versionStatus": "READY_FOR_PUBLICATION", "publishType": "INSTANTLY"},
		{"versionId": 4199, "versionCode": 607, "versionStatus": "READY_FOR_PUBLICATION", "publishType": "MANUAL"},
		{"versionId": 4198, "versionCode": 607, "versionStatus": "DRAFT", "publishType": "MANUAL"}}
	if err := rel("-version-code", "606", "-percent", "100"); err == nil || !strings.Contains(err.Error(), "published by RuStore itself") {
		t.Fatalf("an INSTANTLY version: %v", err)
	}
	if err := rel("-version-code", "607", "-percent", "100"); err == nil || !strings.Contains(err.Error(), "two versions of version code 607") {
		t.Fatalf("two versions: %v", err)
	}
	configWith(t, root, "rustore", "write = true", "write = false")
	if err := rel("-version-code", "604", "-percent", "100"); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("write = false: %v", err)
	}
}
