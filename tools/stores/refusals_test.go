// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"net/http"
	"path/filepath"
	"strings"
	"sync"
	"testing"
)

// failAt makes the stand-ins refuse their failAt-th request (0: none), as a
// store does when it is down or turns a request away.
var (
	failMu         sync.Mutex
	failAt, served int
)

// faulty wraps a stand-in so that the failAt-th request it gets is refused.
func faulty(h http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		failMu.Lock()
		served++
		refuse := failAt > 0 && served == failAt
		failMu.Unlock()
		if refuse {
			w.WriteHeader(http.StatusServiceUnavailable)
			_, _ = w.Write([]byte(`{"error":"the stand-in refused this request"}`))
			return
		}
		h.ServeHTTP(w, r)
	})
}

// refuseEach runs a store's run once for each request it makes, the store
// refusing that request: every refusal stops the run with an error, and
// none is taken for success. It returns how many requests the run makes.
func refuseEach(t *testing.T, run func() error) int {
	t.Helper()
	t.Cleanup(func() { failAt = 0 })
	for n := 1; n < 400; n++ {
		failMu.Lock()
		failAt, served = n, 0
		failMu.Unlock()
		err := run()
		failMu.Lock()
		reached := served >= n
		failMu.Unlock()
		if !reached {
			if err != nil {
				t.Fatalf("with no request refused, the run failed: %v", err)
			}
			return n - 1
		}
		if err == nil {
			t.Errorf("request %d refused, and the run went on to succeed", n)
		}
	}
	t.Fatal("the run makes more than 400 requests")
	return 0
}

func TestEveryRefusalStopsTheRun(t *testing.T) {
	noWaiting(t)
	t.Run("play", func(t *testing.T) {
		n := refuseEach(t, func() error {
			g, key := setup(t)
			g.nextCode = 604
			root := repoPages(t)
			phone := write(t, filepath.Join(t.TempDir(), "phone.aab"), "phone bundle")
			wear := write(t, filepath.Join(t.TempDir(), "wear.aab"), "wear bundle")
			return playIn(t, root, key, "", "", phone, wear)
		})
		if n < 10 {
			t.Errorf("only %d requests", n)
		}
	})
	t.Run("play release", func(t *testing.T) {
		refuseEach(t, func() error {
			g, key := setup(t)
			g.tracks["internal"] = map[string]any{"releases": []any{map[string]any{"versionCodes": []any{"604"}}}}
			g.tracks["wear:internal"] = map[string]any{"releases": []any{map[string]any{"versionCodes": []any{"1000000604"}}}}
			return playIn(t, repoPages(t), key, "", "", "-release", "-version-code", "604", "-percent", "10")
		})
	})
	t.Run("rustore", func(t *testing.T) {
		refuseEach(t, func() error {
			setupRuStore(t)
			aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
			return rustoreCommand([]string{"-root", repoPages(t), aab})
		})
		refuseEach(t, func() error {
			setupRuStore(t)
			return rustoreCommand([]string{"-root", repoPages(t), "-pages"})
		})
		refuseEach(t, func() error {
			setupRuStore(t)
			return rustoreCommand([]string{"-root", repoPages(t), "-release", "-version-code", "604", "-percent", "25"})
		})
	})
	t.Run("appgallery", func(t *testing.T) {
		refuseEach(t, func() error {
			setupGallery(t)
			aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
			return appgalleryCommand([]string{"-root", repoPages(t), aab})
		})
		refuseEach(t, func() error {
			setupGallery(t)
			app := write(t, filepath.Join(t.TempDir(), "cbb.app"), "harmony")
			return appgalleryCommand([]string{"-root", repoPages(t), "-package", "tools.cbb.ark", app})
		})
		refuseEach(t, func() error {
			setupGallery(t)
			return appgalleryCommand([]string{"-root", repoPages(t), "-pages"})
		})
		refuseEach(t, func() error {
			setupGallery(t)
			return appgalleryCommand([]string{"-root", repoPages(t), "-release", "-version-code", "604", "-percent", "20"})
		})
	})
	t.Run("appstore", func(t *testing.T) {
		refuseEach(t, func() error {
			f := setupASC(t)
			root := repoPages(t)
			write(t, filepath.Join(root, reviewNotesFile), "Pair two devices.\n")
			_ = f
			return appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77", "-submit"})
		})
		refuseEach(t, func() error {
			setupASC(t)
			return appstoreCommand([]string{"-root", repoPages(t), "-pages"})
		})
		refuseEach(t, func() error {
			f := setupASC(t)
			f.versions = append(f.versions, map[string]string{"id": "v3", "versionString": "0.6.4", "appVersionState": "PENDING_DEVELOPER_RELEASE"})
			return appstoreCommand([]string{"-root", repoPages(t), "-release", "-version-code", "604", "-percent", "100", "-phased"})
		})
	})
}

// The read-only runs and the other release modes stop at a refusal too.
func TestEveryRefusalStopsAReadingRun(t *testing.T) {
	noWaiting(t)
	staged := func(root, store string) {
		percent := "\npercent = 10"
		if store == "appstore" {
			percent = "" // Apple's phased release has its own steps
		}
		write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "["+store+"]\nenabled = true\nwrite = true\nrelease = \"at-once\"",
			"["+store+"]\nenabled = true\nwrite = true\nrelease = \"staged\""+percent, 1))
	}
	for name, run := range map[string]func() error{
		"play -pages": func() error { _, key := setup(t); return playIn(t, repoPages(t), key, "", "", "-pages") },
		"play -check": func() error { _, key := setup(t); return playIn(t, repoPages(t), key, "", "", "-check") },
		"rustore -check": func() error {
			setupRuStore(t)
			return rustoreCommand([]string{"-root", repoPages(t), "-check"})
		},
		"appgallery -check": func() error {
			setupGallery(t)
			return appgalleryCommand([]string{"-root", repoPages(t), "-check"})
		},
		"appgallery staged": func() error {
			setupGallery(t)
			root := repoPages(t)
			staged(root, "appgallery")
			return appgalleryCommand([]string{"-root", root, write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")})
		},
		"appstore -check": func() error {
			setupASC(t)
			return appstoreCommand([]string{"-root", repoPages(t), "-check"})
		},
		"appstore staged": func() error {
			setupASC(t)
			root := repoPages(t)
			staged(root, "appstore")
			return appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77"})
		},
		"appstore dry run": func() error {
			setupASC(t)
			return appstoreCommand([]string{"-root", repoPages(t), "-version", "0.6.4", "-build", "77", "-dry-run"})
		},
	} {
		t.Run(name, func(t *testing.T) { refuseEach(t, run) })
	}
}

// A refusal comes back with the store's own words.
func TestRefusalNamesTheStoresWords(t *testing.T) {
	setupRuStore(t)
	failAt, served = 1, 0
	t.Cleanup(func() { failAt = 0 })
	err := rustoreCommand([]string{"-root", repoPages(t), "-check"})
	if err == nil || !strings.Contains(err.Error(), "the stand-in refused this request") {
		t.Fatalf("err %v", err)
	}
}

// A store that is off is left out of the release step, its dry run too:
// with no key and no stand-in, any call to the store would fail the run.
func TestReleaseLeavesOutAStoreThatIsOff(t *testing.T) {
	for _, env := range []string{"PLAY_ACCESS_TOKEN", "RUSTORE_KEY_ID", "RUSTORE_KEY", "APPGALLERY_SERVICE_ACCOUNT", "ASC_KEY", "ASC_KEY_ID", "ASC_ISSUER_ID"} {
		t.Setenv(env, "")
	}
	for _, c := range []struct {
		store string
		run   func([]string) error
		extra []string
	}{
		{"play", playCommand, nil},
		{"rustore", rustoreCommand, nil},
		{"appgallery", appgalleryCommand, nil},
		{"harmony", appgalleryCommand, []string{"-package", "tools.cbb.ark"}},
		{"appstore", appstoreCommand, nil},
	} {
		for _, dry := range []bool{false, true} {
			root := repoPages(t)
			configWith(t, root, c.store, "enabled = true", "enabled = false\nreason = \"off for the test\"")
			args := append([]string{"-root", root, "-release", "-version-code", "604", "-percent", "100"}, c.extra...)
			if dry {
				args = append(args, "-dry-run")
			}
			if err := c.run(args); err != nil {
				t.Errorf("%s (dry run %v), off: %v", c.store, dry, err)
			}
		}
	}
}
