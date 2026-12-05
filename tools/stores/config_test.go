// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestReleaseLeavesStoresOut(t *testing.T) {
	f := setupRuStore(t)
	root := repoPages(t)
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[rustore]\nenabled = true",
		"[rustore]\nenabled = false\nreason = \"waiting for RuStore's answer\"", 1))
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	if err := rustoreCommand([]string{"-root", root, aab}); err != nil {
		t.Fatal(err)
	}
	if len(f.log) != 0 {
		t.Fatalf("a store the release leaves out was called: %v", f.log)
	}
	// -skip leaves one out for a run.
	if !leftOut(storeConfig{Enabled: true}, "appstore", "play,appstore") {
		t.Fatal("-skip did not leave the store out")
	}
	if leftOut(storeConfig{Enabled: true}, "play", "") {
		t.Fatal("an enabled store was left out")
	}
}

func TestWorkflowAsksWhetherAStoreIsOn(t *testing.T) {
	root := repoPages(t)
	write(t, filepath.Join(root, configFile), strings.Replace(strings.Replace(testConfig,
		"[appgallery]\nenabled = true", "[appgallery]\nenabled = false\nreason = \"no key yet\"", 1),
		"[rustore]\nenabled = true\nwrite = true", "[rustore]\nenabled = true\nwrite = false", 1))
	output := write(t, filepath.Join(t.TempDir(), "output"), "")
	t.Setenv("GITHUB_OUTPUT", output)
	for _, store := range []string{"appgallery", "rustore", "play"} {
		if err := settingCommand([]string{"-root", root, store}); err != nil {
			t.Fatal(err)
		}
	}
	got, err := os.ReadFile(output)
	if err != nil {
		t.Fatal(err)
	}
	if want := "enabled=false\nwrite=false\nenabled=true\nwrite=false\nenabled=true\nwrite=true\n"; string(got) != want {
		t.Fatalf("output %q, want %q", got, want)
	}
	if err := settingCommand([]string{"-root", root, "fdroid"}); err == nil {
		t.Fatal("an unknown store was taken")
	}
}

// Every store says what it does; the code has no defaults.
func TestConfigHasNoDefaults(t *testing.T) {
	for _, c := range []struct{ change, want string }{
		{"[appstore]\nenabled = true\nwrite = true\nrelease = \"at-once\"\n", "[appstore] is missing"},
		{"release = \"at-once\"\n[appstore]", "[rustore] release"},
		{"[play]\nenabled = true", "[play] has no enabled"},
		{"[harmony]\nenabled = true", "[harmony] is off without a reason"},
		{"[fdroid]\nenabled = true", "[fdroid] is no store"},
		{"[aurora]\nenabled = true\nwrite = true", "[aurora] has no publishing API"},
		{"[rustore]\nenabled = true\nwrite = true\nrelease = \"at-once\"", "percent is 30; RuStore takes"},
		{"tracks", `"play.tracks" is no setting`},
		{"track = \"internal\"", "production only by"},
	} {
		cfg := testConfig
		switch c.want {
		case "[appstore] is missing":
			cfg = strings.Replace(cfg, c.change, "", 1)
		case "[rustore] release":
			cfg = strings.Replace(cfg, "[rustore]\nenabled = true\nwrite = true\nrelease = \"at-once\"", "[rustore]\nenabled = true\nwrite = true", 1)
		case "[play] has no enabled":
			cfg = strings.Replace(cfg, c.change, "[play]", 1)
		case "[harmony] is off without a reason":
			cfg = strings.Replace(cfg, c.change, "[harmony]\nenabled = false", 1)
		case "[fdroid] is no store":
			cfg += c.change + "\n"
		case "[aurora] has no publishing API":
			cfg = strings.Replace(cfg, "[aurora]\nenabled = true", c.change, 1)
		case "percent is 30; RuStore takes":
			cfg = strings.Replace(cfg, c.change, "[rustore]\nenabled = true\nwrite = true\nrelease = \"staged\"\npercent = 30", 1)
		case `"play.tracks" is no setting`:
			cfg = strings.Replace(cfg, "track = \"internal\"", "track = \"internal\"\ntracks = \"x\"", 1)
		case "production only by":
			cfg = strings.Replace(cfg, c.change, "track = \"production\"", 1)
		}
		root := t.TempDir()
		write(t, filepath.Join(root, configFile), cfg)
		if _, err := loadConfig(root); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s: err %v", c.want, err)
		}
	}
	if _, err := loadConfig(t.TempDir()); err == nil {
		t.Error("no apps/stores.toml was taken")
	}
}

// A store whose first real run has not passed only plans, unless a person
// runs it with -first-write.
func TestFirstWriteIsByHand(t *testing.T) {
	c := storeConfig{Enabled: true}
	if _, err := mayWrite(c, "rustore", false, false); err == nil || !strings.Contains(err.Error(), "-first-write") {
		t.Fatalf("err %v", err)
	}
	if w, err := mayWrite(c, "rustore", true, false); w || err != nil {
		t.Fatalf("dry run: %v %v", w, err)
	}
	if w, err := mayWrite(c, "rustore", false, true); !w || err != nil {
		t.Fatalf("first write: %v %v", w, err)
	}
	c.Write = true
	if w, err := mayWrite(c, "rustore", true, false); w || err != nil {
		t.Fatalf("dry run with write = true: %v %v", w, err)
	}
}

// The repository's apps/stores.toml is complete.
func TestRepositoryConfig(t *testing.T) {
	if _, err := loadConfig(filepath.Join("..", "..")); err != nil {
		t.Fatal(err)
	}
}

// A required kind of picture the repository lacks keeps the store off.
func TestRequiredKinds(t *testing.T) {
	root := repoPages(t)
	cfg, err := loadConfig(root)
	if err != nil {
		t.Fatal(err)
	}
	problems, _ := checkKinds(root, cfg)
	got := strings.Join(problems, "\n")
	for _, want := range []string{"play: no featureGraphic", "play: no wearScreenshots", "appstore: no watch", "appstore: no ipad"} {
		if !strings.Contains(got, want) {
			t.Errorf("no %q in\n%s", want, got)
		}
	}
	if strings.Contains(got, "rustore") || strings.Contains(got, "harmony") {
		t.Errorf("a store with every kind was named:\n%s", got)
	}
	cfg["appstore"] = storeConfig{Reason: "no watch screenshots"}
	problems, notes := checkKinds(root, cfg)
	if strings.Contains(strings.Join(problems, "\n"), "appstore") {
		t.Error("a store that is off failed the check")
	}
	// What a store that is off still lacks is a note.
	if n := strings.Join(notes, "\n"); !strings.Contains(n, "appstore: no watch pictures in en-US") || !strings.Contains(n, "(before appstore is turned on)") {
		t.Errorf("notes of a store that is off:\n%s", n)
	}
	// RuStore sends the ru-RU pictures, so it needs them in ru-RU, whatever
	// en-US has.
	if err := os.RemoveAll(filepath.Join(root, androidPages, "ru-RU", "images", "phoneScreenshots")); err != nil {
		t.Fatal(err)
	}
	if problems, _ := checkKinds(root, cfg); !strings.Contains(strings.Join(problems, "\n"), "rustore: no phoneScreenshots pictures in ru-RU") {
		t.Errorf("RuStore without ru-RU screenshots:\n%s", got)
	}
	// A language without its own screenshots: what each store shows instead.
	for store, want := range map[string]string{
		"play":       "ru-RU: no screenshots of its own; Google Play shows the default language's pictures",
		"appgallery": "ru-RU: no screenshots of its own; AppGallery's reference does not say",
	} {
		if got := strings.Join(fallbacks(root, store), "\n"); !strings.Contains(got, want) {
			t.Errorf("%s: %q", store, got)
		}
	}
	if err := os.RemoveAll(filepath.Join(root, iosShots, "ru")); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(fallbacks(root, "appstore"), "\n"); !strings.Contains(got, "ru: no screenshots of its own; the App Store shows the primary language's") {
		t.Errorf("appstore: %q", got)
	}
	write(t, filepath.Join(root, harmonyPages, "ru-RU", "title.txt"), "CBB\n")
	if got := strings.Join(fallbacks(root, "harmony"), "\n"); !strings.Contains(got, "ru-RU: no screenshots of its own") || fallbacks(root, "rustore") != nil {
		t.Errorf("harmony: %q", got)
	}
}

func TestLanguages(t *testing.T) {
	he, err := byPlay("iw-IL")
	if err != nil || he.appstore != "he" || he.appgallery != "he_IL" {
		t.Fatalf("Hebrew %+v %v", he, err)
	}
	sw, _ := byPlay("sw")
	if sw.appstore != "" || sw.appgallery != "" {
		t.Fatalf("Swahili %+v", sw)
	}
	if _, err := byPlay("he"); err == nil {
		t.Fatal("he, which Google Play calls iw-IL, was taken")
	}
	if l, err := byAppStore("zh-Hans"); err != nil || l.play != "zh-CN" {
		t.Fatalf("zh-Hans %+v %v", l, err)
	}
	seen := map[string]bool{}
	for _, l := range languages {
		if seen[l.play] {
			t.Fatalf("%s twice", l.play)
		}
		seen[l.play] = true
	}
	if len(languages) != 8 {
		t.Fatalf("%d languages; the app ships 8", len(languages))
	}
}

func TestPrecheck(t *testing.T) {
	// The placeholder is put together here, so the repository's own rule
	// against such notes does not read this test as one.
	left := "TO" + "DO"
	got := strings.Join(precheck("appstore", "x", "Works with Android phones and Huawei's HarmonyOS. "+left), "\n")
	if p := precheck("play", "es-ES", "Todo lo que copias, en todos tus dispositivos."); len(p) != 0 {
		t.Errorf("Spanish \"todo\" taken for a placeholder: %v", p)
	}
	for _, want := range []string{"precheck:appstore x: the App Store's page names Android, HarmonyOS, Huawei", "placeholder (" + left + ")"} {
		if !strings.Contains(got, want) {
			t.Errorf("no %q in %s", want, got)
		}
	}
	if p := precheck("appstore", "x", "Androids"); len(p) != 0 {
		t.Errorf("a longer word was taken for a name: %v", p)
	}
	if p := precheck("play", "x", "Works on Android phones"); len(p) != 0 {
		t.Errorf("Google Play's page may name Android: %v", p)
	}
}
