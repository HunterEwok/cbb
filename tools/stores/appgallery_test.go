// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"strings"
	"sync"
	"testing"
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
	body, _ := io.ReadAll(r.Body)
	switch r.URL.Path {
	case "/api/oauth2/v1/token":
		var c map[string]string
		_ = json.Unmarshal(body, &c)
		if c["grant_type"] != "client_credentials" || c["client_id"] != "client-1" || c["client_secret"] != "secret-1" {
			f.ret(w, 203817216, "client token authentication failed", nil)
			return
		}
		_ = json.NewEncoder(w).Encode(map[string]any{"access_token": "tok", "expires_in": 172800})
		return
	case "/obs":
		// The file server: the headers the upload address gave, and the declared size.
		obj := r.URL.Query().Get("object")
		if r.Header.Get("x-amz-date") != "20261204T150000Z" || r.Method != "PUT" || int64(len(body)) != r.ContentLength {
			http.Error(w, "not signed", http.StatusForbidden)
			return
		}
		f.objects[obj] = len(body)
		return
	}
	if r.Header.Get("client_id") != "client-1" || r.Header.Get("Authorization") != "Bearer tok" {
		f.ret(w, 205524993, "access token invalid", nil)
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
	case "GET /api/publish/v2/upload-url/for-obs":
		obj := fmt.Sprintf("obj-%d-%s", len(f.objects)+len(f.log), q.Get("fileName"))
		f.log = append(f.log, "upload-url "+q.Get("fileName"))
		f.ret(w, 0, "success", map[string]any{"urlInfo": map[string]any{
			"objectId": obj, "url": f.srv.URL + "/obs?object=" + obj, "method": "PUT",
			"headers": map[string]string{"x-amz-date": "20261204T150000Z", "Content-Type": "application/octet-stream"},
		}})
	case "PUT /api/publish/v2/app-file-info":
		var info struct {
			Lang     string
			FileType int
			Files    []struct{ FileName, FileDestURL string }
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
		f.log = append(f.log, fmt.Sprintf("bind %d %s %s", info.FileType, info.Lang, strings.Join(names, ",")))
		f.ret(w, 0, "success", nil)
	case "PUT /api/publish/v2/app-language-info":
		var t map[string]string
		_ = json.Unmarshal(body, &t)
		f.texts[t["lang"]] = t
		f.log = append(f.log, "texts "+t["lang"])
		f.ret(w, 0, "success", nil)
	case "POST /api/publish/v2/app-submit":
		f.log = append(f.log, "submit")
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
	f.srv = httptest.NewServer(f)
	t.Cleanup(f.srv.Close)
	old := galleryAPI
	galleryAPI = f.srv.URL + "/api"
	t.Cleanup(func() { galleryAPI = old })
	t.Setenv("APPGALLERY_CLIENT_ID", "client-1")
	t.Setenv("APPGALLERY_CLIENT_SECRET", "secret-1")
	return f
}

func TestAppGalleryCheck(t *testing.T) {
	setupGallery(t)
	if err := appgalleryCommand([]string{"-check"}); err != nil {
		t.Fatal(err)
	}
	t.Setenv("APPGALLERY_CLIENT_SECRET", "wrong")
	if err := appgalleryCommand([]string{"-check"}); err == nil || !strings.Contains(err.Error(), "203817216") {
		t.Fatalf("a wrong secret: %v", err)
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
		"bind 0 en-US icon.png", "bind 2 en-US 1.png,2.png,3.png", "bind 0 ru-RU icon.png", "bind 2 ru-RU 1.png,2.png,3.png",
		"bind 5  cbb-appgallery-android-0.6.4.aab", "texts en-US", "texts ru-RU", "submit\nsubmit\nsubmit",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("no %q in\n%s", want, got)
		}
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
}

func TestAppGalleryHarmonyPackageOnly(t *testing.T) {
	f := setupGallery(t)
	noWaiting(t)
	root := repoPages(t)
	app := write(t, filepath.Join(t.TempDir(), "cbb-harmony-0.6.4.app"), "harmony")
	creds := write(t, filepath.Join(t.TempDir(), "api-client.json"), `{"client_id":"client-1","client_secret":"secret-1"}`)
	t.Setenv("APPGALLERY_CLIENT_ID", "") // -credentials, not the environment
	// The repository's pages are Android's: the HarmonyOS app never gets them.
	err := appgalleryCommand([]string{"-root", root, "-credentials", creds, "-package", "tools.cbb.ark", "-listing", app})
	if err == nil || !strings.Contains(err.Error(), "keeps its page in AppGallery Connect") || len(f.log) != 0 {
		t.Fatalf("err %v, calls %v", err, f.log)
	}
	// A package AppGallery Connect has not made is not found.
	err = appgalleryCommand([]string{"-root", root, "-credentials", creds, "-package", "tools.cbb.other", app})
	if err == nil || !strings.Contains(err.Error(), "0 apps tools.cbb.other") {
		t.Fatalf("err %v", err)
	}
	if err := appgalleryCommand([]string{"-root", root, "-credentials", creds, "-package", "tools.cbb.ark", "-submit=false", app}); err != nil {
		t.Fatal(err)
	}
	got := strings.Join(f.log, "\n")
	if strings.Contains(got, "bind 2") || strings.Contains(got, "submit") || !strings.Contains(got, "bind 5  cbb-harmony-0.6.4.app") {
		t.Fatalf("calls:\n%s", got)
	}
	if en := f.texts["en-US"]; en["newFeatures"] != "0.6.4 in en-US." || en["appName"] != "" {
		t.Fatalf("en-US %v", en)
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
