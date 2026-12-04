// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/x509"
	"encoding/base64"
	"encoding/json"
	"encoding/pem"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
)

// fakeGoogle answers the token exchange and the Publishing API, checking
// the JWT's signature with the key's public half, and records what it got.
type fakeGoogle struct {
	t   *testing.T
	pub *rsa.PublicKey

	mu       sync.Mutex
	requests []string
	uploads  [][]byte
	tracks   map[string]map[string]any
	nextCode int64
	listings map[string]map[string]string
	images   map[string][]string // "<lang>/<kind>" → the SHA-256 of each picture
	// noPresence: the service account lacks "Manage store presence".
	noPresence bool
}

func (g *fakeGoogle) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	g.mu.Lock()
	defer g.mu.Unlock()
	if r.URL.Path == "/token" {
		g.token(w, r)
		return
	}
	body, _ := io.ReadAll(r.Body)
	if r.Header.Get("Authorization") != "Bearer test-token" {
		http.Error(w, `{"error":"unauthenticated"}`, http.StatusUnauthorized)
		return
	}
	g.requests = append(g.requests, r.Method+" "+r.URL.Path)
	switch {
	case r.Method == "POST" && r.URL.Path == "/api/tools.cbb/edits":
		_, _ = fmt.Fprint(w, `{"id":"e1"}`)
	case r.Method == "POST" && r.URL.Path == "/upload/tools.cbb/edits/e1/bundles":
		if r.URL.Query().Get("uploadType") != "media" || r.ContentLength != int64(len(body)) {
			http.Error(w, "not a sized media upload", http.StatusBadRequest)
			return
		}
		g.uploads = append(g.uploads, body)
		_, _ = fmt.Fprintf(w, `{"versionCode":%d}`, g.nextCode)
		g.nextCode += 1_000_000_000
	case r.Method == "PUT" && strings.HasPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/tracks/"):
		var t map[string]any
		if err := json.Unmarshal(body, &t); err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		g.tracks[strings.TrimPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/tracks/")] = t
		_, _ = w.Write(body)
	case g.noPresence && strings.Contains(r.URL.Path, "/listings/"):
		http.Error(w, `{"error":{"code":403,"message":"The caller does not have permission"}}`, http.StatusForbidden)
	case strings.HasPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/listings/") && strings.Count(r.URL.Path, "/") == 6:
		var l map[string]string
		if r.Method != "PUT" || json.Unmarshal(body, &l) != nil {
			http.Error(w, "a listing is PUT as JSON", http.StatusBadRequest)
			return
		}
		g.listings[strings.TrimPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/listings/")] = l
		_, _ = w.Write(body)
	case strings.HasPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/listings/"):
		key := strings.TrimPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/listings/")
		switch r.Method {
		case "GET":
			var imgs []map[string]string
			for _, h := range g.images[key] {
				imgs = append(imgs, map[string]string{"id": "x", "sha256": h})
			}
			_ = json.NewEncoder(w).Encode(map[string]any{"images": imgs})
		case "DELETE":
			delete(g.images, key)
			_, _ = fmt.Fprint(w, `{"deleted":[]}`)
		}
	case r.Method == "POST" && strings.HasPrefix(r.URL.Path, "/upload/tools.cbb/edits/e1/listings/"):
		key := strings.TrimPrefix(r.URL.Path, "/upload/tools.cbb/edits/e1/listings/")
		if r.URL.Query().Get("uploadType") != "media" || r.Header.Get("Content-Type") != "image/png" {
			http.Error(w, "not a PNG media upload", http.StatusBadRequest)
			return
		}
		sum := sha256.Sum256(body)
		g.images[key] = append(g.images[key], fmt.Sprintf("%x", sum))
		_, _ = fmt.Fprint(w, `{"image":{"id":"y"}}`)
	case r.Method == "POST" && r.URL.Path == "/api/tools.cbb/edits/e1:commit":
		_, _ = fmt.Fprint(w, `{"id":"e1"}`)
	default:
		http.Error(w, `{"error":"unexpected"}`, http.StatusNotFound)
	}
}

func (g *fakeGoogle) token(w http.ResponseWriter, r *http.Request) {
	if r.FormValue("grant_type") != "urn:ietf:params:oauth:grant-type:jwt-bearer" {
		http.Error(w, "grant_type", http.StatusBadRequest)
		return
	}
	parts := strings.Split(r.FormValue("assertion"), ".")
	if len(parts) != 3 {
		http.Error(w, "not a JWT", http.StatusBadRequest)
		return
	}
	sig, _ := base64.RawURLEncoding.DecodeString(parts[2])
	sum := sha256.Sum256([]byte(parts[0] + "." + parts[1]))
	if err := rsa.VerifyPKCS1v15(g.pub, crypto.SHA256, sum[:], sig); err != nil {
		http.Error(w, "bad signature", http.StatusUnauthorized)
		return
	}
	raw, _ := base64.RawURLEncoding.DecodeString(parts[1])
	var claims map[string]any
	_ = json.Unmarshal(raw, &claims)
	if claims["iss"] != "uploader@example.iam.gserviceaccount.com" || claims["scope"] != scope {
		http.Error(w, "claims", http.StatusUnauthorized)
		return
	}
	_, _ = fmt.Fprint(w, `{"access_token":"test-token","token_type":"Bearer"}`)
}

// setup starts the fake and writes a service account's key pointing at it.
func setup(t *testing.T) (*fakeGoogle, string) {
	t.Helper()
	priv, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		t.Fatal(err)
	}
	der, _ := x509.MarshalPKCS8PrivateKey(priv)
	g := &fakeGoogle{t: t, pub: &priv.PublicKey, tracks: map[string]map[string]any{}, nextCode: 603,
		listings: map[string]map[string]string{}, images: map[string][]string{}}
	srv := httptest.NewServer(g)
	t.Cleanup(srv.Close)
	oldAPI, oldUpload := apiBase, uploadBase
	apiBase, uploadBase = srv.URL+"/api/", srv.URL+"/upload/"
	t.Cleanup(func() { apiBase, uploadBase = oldAPI, oldUpload })
	key, _ := json.Marshal(map[string]string{
		"type":         "service_account",
		"client_email": "uploader@example.iam.gserviceaccount.com",
		"private_key":  string(pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: der})),
		"token_uri":    srv.URL + "/token",
	})
	keyFile := filepath.Join(t.TempDir(), "key.json")
	if err := os.WriteFile(keyFile, key, 0o600); err != nil {
		t.Fatal(err)
	}
	return g, keyFile
}

func write(t *testing.T, path, text string) string {
	t.Helper()
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

func TestPhoneAndWatch(t *testing.T) {
	g, key := setup(t)
	dir := t.TempDir()
	phone := write(t, filepath.Join(dir, "phone.aab"), "phone bundle")
	wear := write(t, filepath.Join(dir, "wear.aab"), "wear bundle")
	root := filepath.Join(dir, "repo")
	notes := filepath.Join(root, androidPages)
	write(t, filepath.Join(notes, "en-US", "title.txt"), "CBB\n")
	write(t, filepath.Join(notes, "ru-RU", "title.txt"), "CBB\n")
	write(t, filepath.Join(notes, "en-US", "changelogs", "603.txt"), "Fixes.\n")
	write(t, filepath.Join(notes, "ru-RU", "changelogs", "603.txt"), "Fixes in Russian.\n")
	write(t, filepath.Join(notes, "en-US", "changelogs", "602.txt"), "An older release.\n")

	if err := run(playOptions{key: key, pkg: "tools.cbb", track: "internal", root: root, bundles: []string{phone, wear}}); err != nil {
		t.Fatal(err)
	}
	want := []string{
		"POST /api/tools.cbb/edits",
		"POST /upload/tools.cbb/edits/e1/bundles",
		"POST /upload/tools.cbb/edits/e1/bundles",
		"PUT /api/tools.cbb/edits/e1/tracks/internal",
		"PUT /api/tools.cbb/edits/e1/tracks/wear:internal",
		"POST /api/tools.cbb/edits/e1:commit",
	}
	if strings.Join(g.requests, "\n") != strings.Join(want, "\n") {
		t.Fatalf("requests:\n%s\nwant:\n%s", strings.Join(g.requests, "\n"), strings.Join(want, "\n"))
	}
	if string(g.uploads[0]) != "phone bundle" || string(g.uploads[1]) != "wear bundle" {
		t.Fatalf("uploads %q", g.uploads)
	}
	for track, code := range map[string]string{"internal": "603", "wear:internal": "1000000603"} {
		got, _ := json.Marshal(g.tracks[track])
		wantJSON := fmt.Sprintf(`{"releases":[{"releaseNotes":[{"language":"en-US","text":"Fixes."},{"language":"ru-RU","text":"Fixes in Russian."}],"status":"completed","versionCodes":["%s"]}],"track":"%s"}`, code, track)
		if string(got) != wantJSON {
			t.Errorf("track %s:\n%s\nwant\n%s", track, got, wantJSON)
		}
	}
}

func TestPhoneOnlyWithoutNotes(t *testing.T) {
	g, key := setup(t)
	dir := t.TempDir()
	phone := write(t, filepath.Join(dir, "phone.aab"), "phone bundle")
	write(t, filepath.Join(dir, androidPages, "en-US", "title.txt"), "CBB\n")
	if err := run(playOptions{key: key, pkg: "tools.cbb", track: "alpha", root: dir, bundles: []string{phone}}); err != nil {
		t.Fatal(err)
	}
	if _, ok := g.tracks["wear:alpha"]; ok || len(g.tracks) != 1 {
		t.Fatalf("tracks %v", g.tracks)
	}
	if _, ok := g.tracks["alpha"]["releases"].([]any)[0].(map[string]any)["releaseNotes"]; ok {
		t.Fatalf("release notes without a folder: %v", g.tracks["alpha"])
	}
}

func TestProductionRefused(t *testing.T) {
	g, key := setup(t)
	phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
	err := run(playOptions{key: key, pkg: "tools.cbb", track: "production", root: t.TempDir(), bundles: []string{phone}})
	if err == nil || !strings.Contains(err.Error(), "production") {
		t.Fatalf("err %v", err)
	}
	if len(g.requests) != 0 {
		t.Fatalf("requests %v", g.requests)
	}
}

func TestGoogleErrorShown(t *testing.T) {
	_, key := setup(t)
	err := run(playOptions{key: key, pkg: "another.app", track: "internal", root: t.TempDir(), bundles: []string{"missing.aab"}})
	if err == nil || !strings.Contains(err.Error(), "opening an edit: 404") {
		t.Fatalf("err %v", err)
	}
}

func TestNotAServiceAccountKey(t *testing.T) {
	if _, err := accessToken([]byte(`{"type":"authorized_user"}`)); err == nil {
		t.Fatal("a key without client_email was taken")
	}
}

func TestPlayListing(t *testing.T) {
	g, key := setup(t)
	root := t.TempDir()
	phone := write(t, filepath.Join(root, "phone.aab"), "phone bundle")
	pages := filepath.Join(root, androidPages)
	write(t, filepath.Join(pages, "en-US", "title.txt"), "CBB\n")
	write(t, filepath.Join(pages, "en-US", "short_description.txt"), "Short.\n")
	write(t, filepath.Join(pages, "en-US", "full_description.txt"), "For F-Droid.\n")
	write(t, filepath.Join(root, storeTexts, "en-US", "full_description.txt"), "For the stores.\n")
	shot1 := pngFile(t, filepath.Join(pages, "en-US", "images", "phoneScreenshots", "1.png"), 360, 640)
	pngFile(t, filepath.Join(pages, "en-US", "images", "phoneScreenshots", "2.png"), 361, 640)
	icon := pngFile(t, filepath.Join(pages, "en-US", "images", "icon.png"), 512, 512)
	// Google Play has the icon already, and only the first screenshot.
	g.images["en-US/icon"] = []string{sha(t, icon)}
	g.images["en-US/phoneScreenshots"] = []string{sha(t, shot1)}

	if err := run(playOptions{key: key, pkg: "tools.cbb", track: "internal", root: root, listing: true, bundles: []string{phone}}); err != nil {
		t.Fatal(err)
	}
	if l := g.listings["en-US"]; l["title"] != "CBB" || l["shortDescription"] != "Short." || l["fullDescription"] != "For the stores." {
		t.Fatalf("listing %v", l)
	}
	got := strings.Join(g.requests, "\n")
	for _, want := range []string{
		"DELETE /api/tools.cbb/edits/e1/listings/en-US/phoneScreenshots",
		"POST /upload/tools.cbb/edits/e1/listings/en-US/phoneScreenshots",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("no %s in\n%s", want, got)
		}
	}
	if strings.Contains(got, "DELETE /api/tools.cbb/edits/e1/listings/en-US/icon") {
		t.Errorf("the icon Google Play has was replaced:\n%s", got)
	}
	if len(g.images["en-US/phoneScreenshots"]) != 2 || !strings.HasSuffix(got, "POST /api/tools.cbb/edits/e1:commit") {
		t.Fatalf("images %v, requests\n%s", g.images, got)
	}
}

func TestPlayListingNeedsStorePresence(t *testing.T) {
	g, key := setup(t)
	g.noPresence = true
	root := repoPages(t)
	phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
	err := run(playOptions{key: key, pkg: "tools.cbb", track: "internal", root: root, listing: true, bundles: []string{phone}})
	if err == nil || !strings.Contains(err.Error(), `"Manage store presence"`) || !strings.Contains(err.Error(), "-listing=false") {
		t.Fatalf("err %v", err)
	}
	if got := strings.Join(g.requests, "\n"); strings.Contains(got, ":commit") {
		t.Fatalf("the edit was committed without its page:\n%s", got)
	}
}
