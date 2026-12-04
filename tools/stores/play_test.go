// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto"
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
	case r.Method == "GET" && strings.HasPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/listings/") && strings.Count(r.URL.Path, "/") == 6:
		l, ok := g.listings[strings.TrimPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/listings/")]
		if !ok {
			http.Error(w, `{"error":{"code":404}}`, http.StatusNotFound)
			return
		}
		_ = json.NewEncoder(w).Encode(l)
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
	case r.Method == "GET" && strings.HasPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/tracks/"):
		t, ok := g.tracks[strings.TrimPrefix(r.URL.Path, "/api/tools.cbb/edits/e1/tracks/")]
		if !ok {
			http.Error(w, `{"error":{"code":404}}`, http.StatusNotFound)
			return
		}
		_ = json.NewEncoder(w).Encode(t)
	case r.Method == "GET" && r.URL.Path == "/api/tools.cbb/edits/e1/details":
		_, _ = fmt.Fprint(w, `{"defaultLanguage":"en-US"}`)
	case r.Method == "POST" && r.URL.Path == "/api/tools.cbb/edits/e1:validate":
		_, _ = fmt.Fprint(w, `{"id":"e1"}`)
	case r.Method == "DELETE" && r.URL.Path == "/api/tools.cbb/edits/e1":
		w.WriteHeader(http.StatusNoContent)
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
	priv := testKey()
	der, _ := x509.MarshalPKCS8PrivateKey(priv)
	g := &fakeGoogle{t: t, pub: &priv.PublicKey, tracks: map[string]map[string]any{}, nextCode: 603,
		listings: map[string]map[string]string{}, images: map[string][]string{}}
	srv := httptest.NewServer(faulty(g))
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

// playIn runs the play command on root, whose apps/stores.toml it writes
// with the given track and release mode unless root has one.
func playIn(t *testing.T, root, key, track, release string, args ...string) error {
	t.Helper()
	if !exists(filepath.Join(root, configFile)) {
		cfg := strings.Replace(testConfig, `track = "internal"
release = "manual"`, fmt.Sprintf("track = %q\nrelease = %q", track, release), 1)
		write(t, filepath.Join(root, configFile), cfg)
	}
	return playCommand(append([]string{"-key", key, "-root", root}, args...))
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

	if err := playIn(t, root, key, "internal", "manual", "-listing=false", phone, wear); err != nil {
		t.Fatal(err)
	}
	want := []string{
		"POST /api/tools.cbb/edits",
		"POST /upload/tools.cbb/edits/e1/bundles",
		"POST /upload/tools.cbb/edits/e1/bundles",
		"PUT /api/tools.cbb/edits/e1/tracks/internal",
		"PUT /api/tools.cbb/edits/e1/tracks/wear:internal",
		"POST /api/tools.cbb/edits/e1:validate",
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
	if err := playIn(t, dir, key, "alpha", "manual", "-listing=false", phone); err != nil {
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
	err := playIn(t, t.TempDir(), key, "production", "manual", phone)
	if err == nil || !strings.Contains(err.Error(), "production only by the release step") {
		t.Fatalf("err %v", err)
	}
	if len(g.requests) != 0 {
		t.Fatalf("requests %v", g.requests)
	}
}

func TestGoogleErrorShown(t *testing.T) {
	_, key := setup(t)
	err := playIn(t, t.TempDir(), key, "internal", "manual", "-package", "another.app", "-listing=false", "missing.aab")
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

	if err := playIn(t, root, key, "internal", "manual", phone); err != nil {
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
	if len(g.images["en-US/phoneScreenshots"]) != 2 || !strings.HasSuffix(got, "POST /api/tools.cbb/edits/e1:validate\nPOST /api/tools.cbb/edits/e1:commit") {
		t.Fatalf("images %v, requests\n%s", g.images, got)
	}
}

func TestPlayListingNeedsStorePresence(t *testing.T) {
	g, key := setup(t)
	g.noPresence = true
	root := repoPages(t)
	phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
	err := playIn(t, root, key, "internal", "manual", phone)
	if err == nil || !strings.Contains(err.Error(), `"Manage store presence"`) || !strings.Contains(err.Error(), "-listing=false") {
		t.Fatalf("err %v", err)
	}
	if got := strings.Join(g.requests, "\n"); strings.Contains(got, ":commit") {
		t.Fatalf("the edit was committed without its page:\n%s", got)
	}
}

// The testing track's release is always complete, with the update priority;
// apps/stores.toml's release = "at-once" or "staged" then releases it to
// production by itself, "manual" leaves that to the owner.
func TestPlayReleaseModes(t *testing.T) {
	for _, c := range []struct{ cfg, production string }{
		{"release = \"manual\"\nupdate-priority = 4", ""},
		{"release = \"at-once\"\nupdate-priority = 4", `"status":"completed","versionCodes":["604"]`},
		{"release = \"staged\"\npercent = 10\nupdate-priority = 4", `"status":"inProgress","userFraction":0.1,"versionCodes":["604"]`},
	} {
		g, key := setup(t)
		g.nextCode = 604
		root := repoPages(t)
		configWith(t, root, "play", `release = "manual"`, c.cfg)
		phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
		if err := playIn(t, root, key, "", "", "-listing=false", phone); err != nil {
			t.Fatal(err)
		}
		got, _ := json.Marshal(g.tracks["internal"])
		if want := `"inAppUpdatePriority":4,"releaseNotes":[{"language":"en-US","text":"0.6.4 in en-US."},{"language":"ru-RU","text":"0.6.4 in ru-RU."}],"status":"completed"`; !strings.Contains(string(got), want) {
			t.Errorf("%s: track %s", c.cfg, got)
		}
		prod, ok := g.tracks["production"]
		if c.production == "" {
			if ok {
				t.Errorf("%s: production %v", c.cfg, prod)
			}
			continue
		}
		got, _ = json.Marshal(prod)
		if !strings.Contains(string(got), c.production) {
			t.Errorf("%s: production %s", c.cfg, got)
		}
	}
}

// A dry run reads the page, uploads nothing, and deletes its edit.
func TestPlayDryRun(t *testing.T) {
	g, key := setup(t)
	root := repoPages(t)
	phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
	if err := playIn(t, root, key, "", "", "-dry-run", phone); err != nil {
		t.Fatal(err)
	}
	for _, r := range g.requests {
		if (strings.HasPrefix(r, "PUT ") || strings.HasPrefix(r, "POST ") || strings.HasPrefix(r, "DELETE ")) &&
			r != "POST /api/tools.cbb/edits" && r != "DELETE /api/tools.cbb/edits/e1" {
			t.Errorf("a dry run wrote: %s", r)
		}
	}
	if last := g.requests[len(g.requests)-1]; last != "DELETE /api/tools.cbb/edits/e1" {
		t.Errorf("the edit was left open: %s", last)
	}
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[play]\nenabled = true\nwrite = true", "[play]\nenabled = true\nwrite = false", 1))
	if err := playIn(t, root, key, "", "", phone); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("err %v", err)
	}
}

// -release moves the internal track's release, the watch's too, to
// production: named by its version code, to a typed share, never with
// write = false.
func TestPlayPromote(t *testing.T) {
	g, key := setup(t)
	root := repoPages(t)
	rel := func(codes ...string) map[string]any {
		var list []any
		for _, c := range codes {
			list = append(list, map[string]any{"versionCodes": []any{c}, "status": "completed", "inAppUpdatePriority": 2,
				"releaseNotes": []any{map[string]any{"language": "en-US", "text": "Fixes."}}})
		}
		return map[string]any{"releases": list}
	}
	g.tracks["internal"], g.tracks["wear:internal"] = rel("604"), rel("1000000604")
	promote := func(args ...string) error {
		return playIn(t, root, key, "", "", append([]string{"-release"}, args...)...)
	}
	for _, c := range []struct {
		args []string
		want string
	}{
		{[]string{"-percent", "20"}, "-version-code"},
		{[]string{"-version-code", "604"}, "-percent 1 to 100"},
		{[]string{"-version-code", "604", "-percent", "120"}, "-percent 1 to 100"},
		{[]string{"-version-code", "603", "-percent", "20"}, "holds version [604], not 603"},
	} {
		if err := promote(c.args...); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%v: err %v, want %q", c.args, err, c.want)
		}
	}
	g.tracks["internal"] = rel("603", "604")
	if err := promote("-version-code", "604", "-percent", "20"); err == nil || !strings.Contains(err.Error(), "holds 2 releases") {
		t.Errorf("two releases: %v", err)
	}
	g.tracks["internal"] = rel("604")
	g.requests = nil
	if err := promote("-version-code", "604", "-percent", "20", "-dry-run"); err != nil {
		t.Fatal(err)
	}
	if _, ok := g.tracks["production"]; ok || strings.Contains(strings.Join(g.requests, ","), "PUT") {
		t.Fatalf("a dry run promoted: %v", g.requests)
	}
	if err := promote("-version-code", "604", "-percent", "20"); err != nil {
		t.Fatal(err)
	}
	for track, code := range map[string]string{"production": "604", "wear:production": "1000000604"} {
		got, _ := json.Marshal(g.tracks[track])
		want := fmt.Sprintf(`{"releases":[{"inAppUpdatePriority":2,"releaseNotes":[{"language":"en-US","text":"Fixes."}],"status":"inProgress","userFraction":0.2,"versionCodes":["%s"]}],"track":"%s"}`, code, track)
		if string(got) != want {
			t.Errorf("track %s:\n%s\nwant\n%s", track, got, want)
		}
	}
	if !strings.HasSuffix(strings.Join(g.requests, "\n"), "POST /api/tools.cbb/edits/e1:validate\nPOST /api/tools.cbb/edits/e1:commit") {
		t.Errorf("requests\n%s", strings.Join(g.requests, "\n"))
	}
	if err := promote("-version-code", "604", "-percent", "100"); err != nil {
		t.Fatal(err)
	}
	if got, _ := json.Marshal(g.tracks["production"]); !strings.Contains(string(got), `"status":"completed"`) || strings.Contains(string(got), "userFraction") {
		t.Errorf("100%%: %s", got)
	}
	phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
	if err := promote("-version-code", "604", "-percent", "20", phone); err == nil {
		t.Fatal("-release took a bundle")
	}
	// write = false: production waits for the first real run.
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[play]\nenabled = true\nwrite = true", "[play]\nenabled = true\nwrite = false", 1))
	if err := promote("-version-code", "604", "-percent", "20", "-first-write"); err == nil || !strings.Contains(err.Error(), "no -first-write") {
		t.Fatalf("err %v", err)
	}
	if err := promote("-version-code", "604", "-percent", "20"); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("err %v", err)
	}
}

// -pages compares the store page alone, without bundles, writing nothing.
func TestPlayPagesOnly(t *testing.T) {
	g, key := setup(t)
	root := repoPages(t)
	if err := playIn(t, root, key, "", "", "-pages"); err != nil {
		t.Fatal(err)
	}
	for _, r := range g.requests {
		if !readsOnly(strings.Fields(r)[0], strings.TrimSuffix(apiBase, "/api/")+strings.Fields(r)[1]) {
			t.Errorf("-pages wrote: %s", r)
		}
	}
	phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
	if err := playIn(t, root, key, "", "", "-pages", phone); err == nil {
		t.Fatal("-pages took a bundle")
	}
}

// Keyless sign-in: the access token Workload Identity Federation got.
func TestPlayKeyless(t *testing.T) {
	g, _ := setup(t)
	root := repoPages(t)
	t.Setenv("PLAY_ACCESS_TOKEN", "test-token")
	if err := playCommand([]string{"-root", root, "-check"}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(g.requests, ","); got != "POST /api/tools.cbb/edits,GET /api/tools.cbb/edits/e1/details,DELETE /api/tools.cbb/edits/e1" {
		t.Fatalf("requests %s", got)
	}
	t.Setenv("PLAY_ACCESS_TOKEN", "")
	if err := playCommand([]string{"-root", root, "-check"}); err == nil || !strings.Contains(err.Error(), "PLAY_ACCESS_TOKEN") {
		t.Fatalf("err %v", err)
	}
}

// Keyless sign-in through Workload Identity Federation: GitHub's OIDC token,
// Google's Security Token Service, then the service account's token.
func TestPlayWorkloadIdentity(t *testing.T) {
	g, _ := setup(t)
	root := repoPages(t)
	const provider = "projects/123/locations/global/workloadIdentityPools/github/providers/cbb"
	var seen []string
	wif := httptest.NewServer(faulty(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		seen = append(seen, r.Method+" "+r.URL.Path)
		switch r.URL.Path {
		case "/oidc":
			if r.Header.Get("Authorization") != "Bearer runner" || r.URL.Query().Get("audience") != "https://iam.googleapis.com/"+provider {
				http.Error(w, "audience", http.StatusForbidden)
				return
			}
			_, _ = fmt.Fprint(w, `{"value":"github-jwt"}`)
		case "/v1/token":
			var in map[string]string
			_ = json.Unmarshal(body, &in)
			if in["subjectToken"] != "github-jwt" || in["audience"] != "//iam.googleapis.com/"+provider ||
				in["grantType"] != "urn:ietf:params:oauth:grant-type:token-exchange" {
				http.Error(w, "exchange", http.StatusBadRequest)
				return
			}
			_, _ = fmt.Fprint(w, `{"access_token":"federated","token_type":"Bearer"}`)
		case "/iam/uploader@example.iam.gserviceaccount.com:generateAccessToken":
			if r.Header.Get("Authorization") != "Bearer federated" || !strings.Contains(string(body), scope) {
				http.Error(w, "impersonation", http.StatusForbidden)
				return
			}
			_, _ = fmt.Fprint(w, `{"accessToken":"test-token","expireTime":"later"}`)
		default:
			http.NotFound(w, r)
		}
	})))
	t.Cleanup(wif.Close)
	oldSTS, oldIAM := stsURL, iamCredentials
	stsURL, iamCredentials = wif.URL+"/v1/token", wif.URL+"/iam/"
	t.Cleanup(func() { stsURL, iamCredentials = oldSTS, oldIAM })
	t.Setenv("PLAY_ACCESS_TOKEN", "")
	t.Setenv("ACTIONS_ID_TOKEN_REQUEST_URL", wif.URL+"/oidc?x=1")
	t.Setenv("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "runner")
	t.Setenv("PLAY_WIF_PROVIDER", provider)
	t.Setenv("PLAY_WIF_SERVICE_ACCOUNT", "uploader@example.iam.gserviceaccount.com")
	if err := playCommand([]string{"-root", root, "-check"}); err != nil {
		t.Fatal(err)
	}
	if len(seen) != 3 || len(g.requests) != 3 {
		t.Fatalf("sign-in %v, Google Play %v", seen, g.requests)
	}
	// Any of the three steps refused, or Google Play after them: no sign-in.
	if n := refuseEach(t, func() error { return playCommand([]string{"-root", root, "-check"}) }); n != 6 {
		t.Errorf("%d requests, want 6", n)
	}
	t.Setenv("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "")
	if err := playCommand([]string{"-root", root, "-check"}); err == nil || !strings.Contains(err.Error(), "id-token: write") {
		t.Fatalf("err %v", err)
	}
}
