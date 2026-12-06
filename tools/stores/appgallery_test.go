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
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"
)

// fakeGallery answers AppGallery Connect's token, the Publishing API and the
// file server, as Huawei's reference describes them, and logs what it took.
type fakeGallery struct {
	srv       *httptest.Server
	mu        sync.Mutex
	log       []string
	objects   map[string]int // object id → bytes received
	texts     map[string]map[string]string
	compiling int // how many submissions answer "being compiled"
	parsing   int // how many HarmonyOS compile-status reads answer 1 (parsing)
	pkgFailed bool
	submitted []string
	key       *rsa.PublicKey
	requests  []string // every request, as "METHOD path"
}

// verify checks the bearer token as AppGallery checks a Service Account's:
// a JWT signed by PS256 with the account's key, kid, iss and aud as set.
func (f *fakeGallery) verify(r *http.Request) error {
	tok, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
	parts := strings.Split(tok, ".")
	if !ok || len(parts) != 3 {
		return errors.New("no JWT")
	}
	var head, claims map[string]any
	for i, v := range []*map[string]any{&head, &claims} {
		b, err := base64.RawURLEncoding.DecodeString(parts[i])
		if err != nil {
			return err
		}
		if err := json.Unmarshal(b, v); err != nil {
			return err
		}
	}
	if head["alg"] != "PS256" || head["kid"] != "k1" || claims["iss"] != "10019" || claims["aud"] != galleryAudience {
		return fmt.Errorf("header %v, claims %v", head, claims)
	}
	if exp, _ := claims["exp"].(float64); exp-float64(time.Now().Unix()) > 3600 || exp < float64(time.Now().Unix()) {
		return errors.New("exp")
	}
	sig, err := base64.RawURLEncoding.DecodeString(parts[2])
	if err != nil {
		return err
	}
	sum := sha256.Sum256([]byte(parts[0] + "." + parts[1]))
	return rsa.VerifyPSS(f.key, crypto.SHA256, sum[:], sig, &rsa.PSSOptions{SaltLength: rsa.PSSSaltLengthEqualsHash})
}

// serviceAccount writes a key file as AppGallery Connect gives one.
func serviceAccount(t *testing.T, key *rsa.PrivateKey, kid string) string {
	t.Helper()
	der, err := x509.MarshalPKCS8PrivateKey(key)
	if err != nil {
		t.Fatal(err)
	}
	b, _ := json.Marshal(map[string]string{
		"key_id": kid, "private_key": string(pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: der})),
		"sub_account": "10019", "type": "team_client_id",
	})
	return string(b)
}

func (f *fakeGallery) ret(w http.ResponseWriter, code int, msg string, extra map[string]any) {
	out := map[string]any{"ret": map[string]any{"code": code, "msg": msg}}
	for k, v := range extra {
		out[k] = v
	}
	_ = json.NewEncoder(w).Encode(out)
}

func (f *fakeGallery) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.requests = append(f.requests, r.Method+" "+r.URL.Path)
	body, _ := io.ReadAll(r.Body)
	if r.URL.Path == "/obs" {
		// The file server: the headers the upload address gave, and the declared size.
		obj := r.URL.Query().Get("object")
		if r.Header.Get("x-amz-date") != "20261204T150000Z" || r.Method != "PUT" || int64(len(body)) != r.ContentLength {
			http.Error(w, "not signed", http.StatusForbidden)
			return
		}
		f.objects[obj] = len(body)
		return
	}
	// The Publishing API takes the Service Account's JWT as the bearer token
	// and nothing else: no client_id header, no token exchange.
	if err := f.verify(r); err != nil || r.Header.Get("client_id") != "" {
		f.ret(w, 205524993, fmt.Sprintf("access token invalid: %v", err), nil)
		return
	}
	q := r.URL.Query()
	switch r.Method + " " + r.URL.Path {
	case "GET /api/publish/v2/appid-list":
		id := map[string]string{"tools.cbb": "1100", "tools.cbb.ark": "1200"}[q.Get("packageName")]
		if id == "" {
			f.ret(w, 0, "success", map[string]any{"appids": []any{}})
			return
		}
		f.ret(w, 0, "success", map[string]any{"appids": []map[string]string{{"key": "CBB", "value": id}}})
	case "GET /api/publish/v2/app-info", "GET /api/publish/v3/app-info":
		if (r.URL.Path == "/api/publish/v3/app-info") != (q.Get("appId") == "1200") {
			f.ret(w, 204144660, "the app's publishing API is the other one", nil)
			return
		}
		f.log = append(f.log, "app-info")
		f.ret(w, 0, "success", map[string]any{
			"appInfo": map[string]any{"versionCode": 604, "versionNumber": "0.6.4", "releaseState": 5},
			"languages": []map[string]string{
				{"lang": "en-US", "appName": "CBB: Connect Beyond Borders", "briefInfo": "Old words", "appDesc": "How\n• One & two.", "introPic": "a.png,b.png"},
			}})
	case "GET /api/publish/v2/upload-url/for-obs":
		obj := fmt.Sprintf("obj-%d-%s", len(f.objects)+len(f.log), q.Get("fileName"))
		f.log = append(f.log, "upload-url "+q.Get("fileName"))
		f.ret(w, 0, "success", map[string]any{"urlInfo": map[string]any{
			"objectId": obj, "url": f.srv.URL + "/obs?object=" + obj, "method": "PUT",
			"headers": map[string]string{"x-amz-date": "20261204T150000Z", "Content-Type": "application/octet-stream"},
		}})
	case "PUT /api/publish/v2/app-file-info":
		var info struct {
			Lang       string
			FileType   int
			DeviceType int
			Files      []struct{ FileName, FileDestURL string }
		}
		_ = json.Unmarshal(body, &info)
		names := []string{}
		for _, fl := range info.Files {
			if _, ok := f.objects[fl.FileDestURL]; !ok {
				f.ret(w, 204144647, "file not uploaded", nil)
				return
			}
			names = append(names, fl.FileName)
		}
		line := fmt.Sprintf("bind %d %s %s", info.FileType, info.Lang, strings.Join(names, ","))
		if info.DeviceType != 0 {
			line += fmt.Sprintf(" device %d", info.DeviceType)
		}
		f.log = append(f.log, line)
		f.ret(w, 0, "success", nil)
	case "PUT /api/publish/v3/app-file-info":
		// The HarmonyOS publishing API: lists by language, each with its
		// device types' object ids.
		var info map[string][]struct {
			Lang         string
			FileInfoList []struct {
				DeviceType   int
				ObjectIDList []string
				ShowType     *int
			}
		}
		_ = json.Unmarshal(body, &info)
		for _, list := range []string{"appIconList", "screenShotList"} {
			for _, lf := range info[list] {
				for _, fi := range lf.FileInfoList {
					for _, id := range fi.ObjectIDList {
						if _, ok := f.objects[id]; !ok {
							f.ret(w, 204144647, "file not uploaded", nil)
							return
						}
					}
					if list == "screenShotList" && fi.ShowType == nil {
						f.ret(w, 204144648, "no showType", nil)
						return
					}
					f.log = append(f.log, fmt.Sprintf("v3 %s %s device %d: %d", list, lf.Lang, fi.DeviceType, len(fi.ObjectIDList)))
				}
			}
		}
		f.ret(w, 0, "success", nil)
	case "PUT /api/publish/v3/app-package-info":
		var pk struct{ FileName, ObjectID string }
		_ = json.Unmarshal(body, &pk)
		if _, ok := f.objects[pk.ObjectID]; !ok || pk.FileName == "" {
			f.ret(w, 204144647, "file not uploaded", nil)
			return
		}
		f.log = append(f.log, "v3 package "+pk.FileName)
		f.ret(w, 0, "success", map[string]any{"packageId": "pkg-7"})
	case "GET /api/publish/v3/package/compile/status":
		st := 0
		switch {
		case f.pkgFailed:
			st = 2
		case f.parsing > 0:
			f.parsing--
			st = 1
		}
		f.log = append(f.log, fmt.Sprintf("compile status %s %d", q.Get("pkgIds"), st))
		f.ret(w, 0, "success", map[string]any{"pkgStateList": []map[string]any{{"pkgId": q.Get("pkgIds"), "successStatus": st}}})
	case "PUT /api/publish/v3/app-language-info":
		var t map[string]string
		_ = json.Unmarshal(body, &t)
		f.texts[t["lang"]] = t
		f.log = append(f.log, "v3 texts "+t["lang"])
		f.ret(w, 0, "success", nil)
	case "POST /api/publish/v3/app-submit":
		var b map[string]any
		if err := json.Unmarshal(body, &b); err != nil || q.Get("appId") != "1200" {
			f.ret(w, 204144649, "bad submission", nil)
			return
		}
		f.log = append(f.log, "v3 submit")
		f.submitted = append(f.submitted, string(body))
		f.ret(w, 0, "success", nil)
	case "PUT /api/publish/v2/app-language-info":
		var t map[string]string
		_ = json.Unmarshal(body, &t)
		f.texts[t["lang"]] = t
		f.log = append(f.log, "texts "+t["lang"])
		f.ret(w, 0, "success", nil)
	case "POST /api/publish/v2/app-submit":
		f.log = append(f.log, "submit")
		f.submitted = append(f.submitted, q.Encode()+" "+string(body))
		if f.compiling > 0 {
			f.compiling--
			f.ret(w, galleryCompiling, "The package is being compiled. Please try again 3 to 5 minutes later.", nil)
			return
		}
		f.ret(w, 0, "success", nil)
	default:
		http.Error(w, "unexpected", http.StatusNotFound)
	}
}

func setupGallery(t *testing.T) *fakeGallery {
	t.Helper()
	f := &fakeGallery{objects: map[string]int{}, texts: map[string]map[string]string{}}
	f.srv = httptest.NewServer(faulty(f))
	t.Cleanup(f.srv.Close)
	old := galleryAPI
	galleryAPI = f.srv.URL + "/api"
	t.Cleanup(func() { galleryAPI = old })
	key := testKey()
	f.key = &key.PublicKey
	t.Setenv("APPGALLERY_SERVICE_ACCOUNT", serviceAccount(t, key, "k1"))
	return f
}

func TestAppGalleryCheck(t *testing.T) {
	f := setupGallery(t)
	root := repoPages(t)
	if err := appgalleryCommand([]string{"-root", root, "-check"}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, ","); got != "app-info" {
		t.Fatalf("calls %s", got)
	}
	// Another key under the same key id is refused.
	other, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("APPGALLERY_SERVICE_ACCOUNT", serviceAccount(t, other, "k1"))
	if err := appgalleryCommand([]string{"-root", root, "-check"}); err == nil || !strings.Contains(err.Error(), "205524993") {
		t.Fatalf("a wrong key: %v", err)
	}
	t.Setenv("APPGALLERY_SERVICE_ACCOUNT", `{"client_id":"client-1","client_secret":"secret-1"}`)
	if err := appgalleryCommand([]string{"-root", root, "-check"}); err == nil || !strings.Contains(err.Error(), "not an AppGallery Service Account key") {
		t.Fatalf("an API client's file: %v", err)
	}
}

func TestAppGalleryPublish(t *testing.T) {
	f := setupGallery(t)
	waited := noWaiting(t)
	f.compiling = 2
	root := repoPages(t)
	aab := write(t, filepath.Join(t.TempDir(), "cbb-appgallery-android-0.6.4.aab"), "bundle")
	if err := appgalleryCommand([]string{"-root", root, aab}); err != nil {
		t.Fatal(err)
	}
	got := strings.Join(f.log, "\n")
	for _, want := range []string{
		"bind 0 en-US icon.png", "bind 2 en-US 1.png,2.png,3.png\n", "bind 0 ru-RU icon.png", "bind 2 ru-RU 1.png,2.png,3.png\n",
		"bind 5  cbb-appgallery-android-0.6.4.aab", "texts en-US", "texts ru-RU", "submit\nsubmit\nsubmit",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("no %q in\n%s", want, got)
		}
	}
	// The Android app's pages: phone screenshots only, never the tablet's.
	if strings.Contains(got, "device") || strings.Contains(got, "tenInch") {
		t.Errorf("device types for a phone app:\n%s", got)
	}
	// The pictures before the texts, which binding them resets.
	if strings.Index(got, "texts") < strings.LastIndex(got, "bind 2") {
		t.Errorf("texts before pictures:\n%s", got)
	}
	ru := f.texts["ru-RU"]
	if ru["newFeatures"] != "0.6.4 in ru-RU." || ru["appDesc"] != "How\n• One & two." || ru["briefInfo"] != "One clipboard ru-RU" || ru["appName"] == "" {
		t.Errorf("ru-RU %v", ru)
	}
	if len(*waited) != 2 {
		t.Errorf("waited %v, want twice", *waited)
	}
	if s := f.submitted[len(f.submitted)-1]; !strings.Contains(s, "releaseType=1") || strings.Contains(s, "phased") {
		t.Errorf("submitted %s", s)
	}
}

// release = "manual" binds everything and submits nothing; "staged" asks
// for a phased release.
func TestAppGalleryReleaseModes(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	root := repoPages(t)
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	configWith(t, root, "appgallery", `release = "at-once"`, `release = "manual"`)
	if err := appgalleryCommand([]string{"-root", root, aab}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, "\n"); strings.Contains(got, "submit") || !strings.Contains(got, "texts ru-RU") {
		t.Fatalf("manual:\n%s", got)
	}
	configWith(t, root, "appgallery", `release = "at-once"`, "release = \"staged\"\npercent = 10")
	write(t, filepath.Join(root, storeTexts, "en-US", "reviewer_notes.txt"), "Pair two devices with the QR code on the first screen.\n")
	if err := appgalleryCommand([]string{"-root", root, aab}); err != nil {
		t.Fatal(err)
	}
	s := f.submitted[len(f.submitted)-1]
	for _, want := range []string{"releaseType=3", "remark=Pair+two", `"phasedReleasePercent":"10.00"`} {
		if !strings.Contains(s, want) {
			t.Errorf("no %s in %s", want, s)
		}
	}
}

// A dry run reads the page and writes nothing.
func TestAppGalleryDryRun(t *testing.T) {
	f := setupGallery(t)
	root := repoPages(t)
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	if err := appgalleryCommand([]string{"-root", root, "-dry-run", aab}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, ","); got != "app-info" || len(f.objects) != 0 {
		t.Fatalf("calls %s, objects %v", got, f.objects)
	}
	assertReadOnly(t, f.srv.URL, f.requests, 2)
	f.requests = nil
	if err := appgalleryCommand([]string{"-root", root, "-pages"}); err != nil {
		t.Fatal(err)
	}
	assertReadOnly(t, f.srv.URL, f.requests, 2)
	f.log = []string{"app-info"}
	// write = false: a run without -dry-run or -first-write is refused
	// before any call.
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[appgallery]\nenabled = true\nwrite = true", "[appgallery]\nenabled = true\nwrite = false", 1))
	if err := appgalleryCommand([]string{"-root", root, aab}); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("err %v", err)
	}
	if got := strings.Join(f.log, ","); got != "app-info" {
		t.Fatalf("calls %s", got)
	}
}

// The HarmonyOS app gets its own pages, with the phone's and the watch's
// screenshots by device type, never the Android app's pictures.
func TestAppGalleryHarmony(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	root := repoPages(t)
	app := write(t, filepath.Join(t.TempDir(), "cbb-harmony-0.6.4.app"), "harmony")
	// A package AppGallery Connect has not made is not found.
	err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.other", app})
	if err == nil || !strings.Contains(err.Error(), "0 apps tools.cbb.other") {
		t.Fatalf("err %v", err)
	}
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", app}); err != nil {
		t.Fatal(err)
	}
	got := strings.Join(f.log, "\n")
	for _, want := range []string{"v3 appIconList en-US device 4: 1", "v3 screenShotList en-US device 4: 1", "v3 screenShotList en-US device 12: 1",
		"v3 package cbb-harmony-0.6.4.app", "compile status pkg-7 0", "v3 texts en-US", "v3 submit"} {
		if !strings.Contains(got, want) {
			t.Errorf("no %q in\n%s", want, got)
		}
	}
	if strings.Contains(got, "ru-RU") || strings.Contains(got, "1.png,2.png") {
		t.Errorf("the Android app's pages went to HarmonyOS:\n%s", got)
	}
	// The HarmonyOS page's own texts, with the release's notes.
	if en := f.texts["en-US"]; en["newFeatures"] != "0.6.4 in en-US." || en["appName"] != "CBB: Connect Beyond Borders" || en["briefInfo"] != "One clipboard for phone and watch" {
		t.Fatalf("en-US %v", en)
	}
	// Without them, nothing goes: never the Android page's.
	if err := os.Remove(filepath.Join(root, harmonyPages, "en-US", "short_description.txt")); err != nil {
		t.Fatal(err)
	}
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", app}); err == nil || !strings.Contains(err.Error(), "never the Android page's") {
		t.Fatalf("err %v", err)
	}
	if problems, _ := checkAll(root); !strings.Contains(strings.Join(problems, "\n"), "no short_description.txt") {
		t.Fatalf("check with harmony on: %v", problems)
	}
	write(t, filepath.Join(root, harmonyPages, "en-US", "short_description.txt"), "One clipboard for phone and watch\n")
	// Off in apps/stores.toml: nothing is called.
	f.log = nil
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[harmony]\nenabled = true", "[harmony]\nenabled = false\nreason = \"by hand\"", 1))
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", app}); err != nil || len(f.log) != 0 {
		t.Fatalf("err %v, calls %v", err, f.log)
	}
	// A store that is off still takes -check and -dry-run: the owner tries
	// the key and the page before turning it on.
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", "-check"}); err != nil {
		t.Fatal(err)
	}
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", "-dry-run", app}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, ","); got != "app-info,app-info" {
		t.Fatalf("calls %s", got)
	}
}
func TestAppGalleryGivesUpWhileParsing(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	f.compiling = 100
	root := repoPages(t)
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	err := appgalleryCommand([]string{"-root", root, aab})
	if err == nil || !strings.Contains(err.Error(), "still parses") {
		t.Fatalf("err %v", err)
	}
	if n := strings.Count(strings.Join(f.log, "\n"), "submit"); n != gallerySubmitTries {
		t.Fatalf("%d submissions, want %d", n, gallerySubmitTries)
	}
}

// The owner's first write binds the page and the package and submits
// nothing, whatever the release mode.
func TestAppGalleryFirstWriteSubmitsNothing(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	root := repoPages(t)
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[appgallery]\nenabled = true\nwrite = true", "[appgallery]\nenabled = true\nwrite = false", 1))
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	if err := appgalleryCommand([]string{"-root", root, "-first-write", aab}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, "\n"); strings.Contains(got, "submit") || !strings.Contains(got, "bind 5  cbb.aab") {
		t.Fatalf("calls:\n%s", got)
	}
}

// -release submits the version a release filled in, once it holds the
// named version code: to everyone, or by phase; never with write = false.
func TestAppGalleryRelease(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	root := repoPages(t)
	rel := func(args ...string) error {
		return appgalleryCommand(append([]string{"-root", root, "-release"}, args...))
	}
	for _, c := range []struct {
		args []string
		want string
	}{
		{[]string{"-percent", "100"}, "-version-code N and -percent"},
		{[]string{"-version-code", "604", "-percent", "0"}, "-version-code N and -percent"},
		{[]string{"-version-code", "604", "-percent", "100", "-pages"}, "takes no package"},
		{[]string{"-version-code", "605", "-percent", "100"}, "holds version code 604 (0.6.4), not 605"},
	} {
		if err := rel(c.args...); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Fatalf("%v: %v, want %q", c.args, err, c.want)
		}
	}
	f.requests = nil
	if err := rel("-version-code", "604", "-percent", "100", "-dry-run"); err != nil {
		t.Fatal(err)
	}
	assertReadOnly(t, f.srv.URL, f.requests, 2)
	if len(f.submitted) != 0 {
		t.Fatalf("a dry run submitted: %v", f.submitted)
	}
	if err := rel("-version-code", "604", "-percent", "100"); err != nil {
		t.Fatal(err)
	}
	if s := f.submitted[len(f.submitted)-1]; !strings.Contains(s, "releaseType=1") || strings.Contains(s, "phased") {
		t.Errorf("everyone: %s", s)
	}
	if err := rel("-version-code", "604", "-percent", "20"); err != nil {
		t.Fatal(err)
	}
	if s := f.submitted[len(f.submitted)-1]; !strings.Contains(s, "releaseType=3") || !strings.Contains(s, `"phasedReleasePercent":"20.00"`) {
		t.Errorf("by phase: %s", s)
	}
	configWith(t, root, "appgallery", "write = true", "write = false")
	if err := rel("-version-code", "604", "-percent", "100"); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("write = false: %v", err)
	}
}

// The HarmonyOS app's release step goes through the HarmonyOS publishing
// API: everyone, or the 7-day phased release, never a share.
func TestHarmonyRelease(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	root := repoPages(t)
	rel := func(args ...string) error {
		return appgalleryCommand(append([]string{"-root", root, "-package", "tools.cbb.ark", "-release", "-version-code", "604"}, args...))
	}
	if err := rel("-percent", "20"); err == nil || !strings.Contains(err.Error(), "7-day phased release") {
		t.Fatalf("a share: %v", err)
	}
	if err := appgalleryCommand([]string{"-root", root, "-release", "-version-code", "604", "-percent", "100", "-phased"}); err == nil || !strings.Contains(err.Error(), "-phased goes with") {
		t.Fatalf("-phased for the Android app: %v", err)
	}
	f.requests = nil
	if err := rel("-percent", "100", "-phased", "-dry-run"); err != nil {
		t.Fatal(err)
	}
	assertReadOnly(t, f.srv.URL, f.requests, 2)
	if err := rel("-percent", "100"); err != nil {
		t.Fatal(err)
	}
	if err := rel("-percent", "100", "-phased"); err != nil {
		t.Fatal(err)
	}
	if len(f.submitted) != 2 || !strings.Contains(f.submitted[0], `"releasePhase":0`) || !strings.Contains(f.submitted[1], `"releasePhase":3`) {
		t.Fatalf("submissions %v", f.submitted)
	}
	cfg := strings.Replace(testConfig, "[harmony]\nenabled = true\nwrite = true\nrelease = \"at-once\"", "[harmony]\nenabled = true\nwrite = true\nrelease = \"staged\"\npercent = 20", 1)
	write(t, filepath.Join(root, configFile), cfg)
	if _, err := loadConfig(root); err == nil || !strings.Contains(err.Error(), "takes no percent") {
		t.Fatalf("a HarmonyOS share in the config: %v", err)
	}
}

// The HarmonyOS package is submitted only once AppGallery compiled it.
func TestHarmonyPackageCompiles(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	root := repoPages(t)
	app := write(t, filepath.Join(t.TempDir(), "cbb-harmony-0.6.4.app"), "harmony")
	f.parsing = 2
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", app}); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, "\n"); strings.Count(got, "compile status pkg-7 1") != 2 || !strings.Contains(got, "v3 submit") {
		t.Fatalf("calls:\n%s", got)
	}
	f.log, f.submitted, f.pkgFailed = nil, nil, true
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", app}); err == nil || !strings.Contains(err.Error(), "could not compile") {
		t.Fatalf("a failed package: %v", err)
	}
	if len(f.submitted) != 0 {
		t.Fatal("a failed package was submitted")
	}
	f.pkgFailed, f.parsing = false, 100
	if err := appgalleryCommand([]string{"-root", root, "-package", "tools.cbb.ark", app}); err == nil || !strings.Contains(err.Error(), "still compiles") {
		t.Fatalf("a package that never compiles: %v", err)
	}
}
