// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/x509"
	"encoding/base64"
	"encoding/json"
	"encoding/pem"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// Each rule of `stores check`, broken once on good pages, is named.
func TestCheckCatchesEachProblem(t *testing.T) {
	for _, c := range []struct {
		name   string
		break_ func(root string)
		want   string
	}{
		{"Play's short text", func(r string) {
			write(t, filepath.Join(r, androidPages, "en-US", "short_description.txt"), strings.Repeat("a", 81)+"\n")
		}, "short_description.txt: 81 characters, Google Play takes 80"},
		{"a release without notes", func(r string) {
			_ = os.Remove(filepath.Join(r, androidPages, "ru-RU", "changelogs", "604.txt"))
		}, "ru-RU/changelogs/604.txt is missing"},
		{"notes over the tightest limit", func(r string) {
			write(t, filepath.Join(r, androidPages, "en-US", "changelogs", "604.txt"), strings.Repeat("a", 501)+"\n")
		}, "501 characters, Google Play, AppGallery (the tightest) takes 500"},
		{"App Store notes missing", func(r string) {
			_ = os.Remove(filepath.Join(r, iosPages, "ru", "changelogs", "604.txt"))
		}, "ru/changelogs/604.txt is missing: the release's \"What's new\""},
		{"App Store notes too long", func(r string) {
			write(t, filepath.Join(r, iosPages, "en-US", "changelogs", "604.txt"), strings.Repeat("a", 4001)+"\n")
		}, "en-US/changelogs/604.txt: 4001 characters, the App Store takes 4000"},
		{"a language no store has", func(r string) {
			write(t, filepath.Join(r, androidPages, "xx-YY", "title.txt"), "CBB\n")
		}, "xx-YY"},
		{"too many screenshots", func(r string) {
			for i := 1; i <= 9; i++ {
				pngFile(t, filepath.Join(r, androidPages, "en-US", "images", "phoneScreenshots", string(rune('0'+i))+".png"), 360, 640)
			}
		}, "phoneScreenshots: 9 pictures, Google Play takes 2 to 8"},
		{"a picture too small", func(r string) {
			pngFile(t, filepath.Join(r, androidPages, "en-US", "images", "phoneScreenshots", "1.png"), 300, 640)
		}, "the stores take sides of 320 to 3840"},
		{"RuStore's page missing", func(r string) {
			_ = os.RemoveAll(filepath.Join(r, androidPages, "ru-RU"))
		}, "ru-RU is missing: RuStore's page"},
		{"RuStore's three screenshots", func(r string) {
			_ = os.Remove(filepath.Join(r, androidPages, "ru-RU", "images", "phoneScreenshots", "3.png"))
		}, "RuStore takes 3 or more"},
		{"RuStore's name", func(r string) {
			write(t, filepath.Join(r, storeTexts, "ru-RU", "moderator_notes.txt"), strings.Repeat("a", 181)+"\n")
		}, "RuStore's moderInfo takes 1 to 180"},
		{"AppGallery's remark", func(r string) {
			write(t, filepath.Join(r, storeTexts, "en-US", "reviewer_notes.txt"), "Short.\n")
		}, "AppGallery's remark takes 10 to 300"},
		{"App Review's notes in bytes", func(r string) {
			write(t, filepath.Join(r, reviewNotesFile), strings.Repeat("é", 2001)+"\n")
		}, "4002 bytes, App Review takes 1 to 4000"},
		{"Apple's keywords in bytes", func(r string) {
			write(t, filepath.Join(r, iosPages, "ru", "keywords.txt"), strings.Repeat("ééééé,", 10)+"\n")
		}, "keywords.txt: 110 bytes, the App Store takes 100 bytes"},
		{"Apple's short keyword", func(r string) {
			write(t, filepath.Join(r, iosPages, "en-US", "keywords.txt"), "copy,go\n")
		}, `"go", the App Store takes keywords of more than two characters`},
		{"Apple's name", func(r string) {
			write(t, filepath.Join(r, iosPages, "en-US", "name.txt"), strings.Repeat("a", 31)+"\n")
		}, "name.txt: 31 characters, the App Store takes 30"},
		{"an App Store locale Apple lacks", func(r string) {
			write(t, filepath.Join(r, iosPages, "sw", "name.txt"), "CBB\n")
		}, "sw"},
		{"a transparent App Store screenshot", func(r string) {
			p := filepath.Join(r, iosShots, "en-US", "iphone", "1.png")
			f, _ := os.Create(p)
			_, _ = f.Write(transparentPNG())
			_ = f.Close()
		}, "has transparency, which the App Store refuses"},
		{"no copyright", func(r string) {
			_ = os.Remove(filepath.Join(r, iosPages, "copyright.txt"))
		}, "copyright.txt"},
		{"the HarmonyOS name", func(r string) {
			write(t, filepath.Join(r, harmonyPages, "en-US", "title.txt"), strings.Repeat("a", 65)+"\n")
		}, "title.txt: 65 characters, AppGallery takes 64"},
		{"another platform on the HarmonyOS page", func(r string) {
			write(t, filepath.Join(r, harmonyPages, "en-US", "full_description.txt"), "Also on Android.\n")
		}, "AppGallery's HarmonyOS page names Android"},
		{"no version file", func(r string) {
			_ = os.Remove(filepath.Join(r, versionFile))
		}, "version.properties"},
	} {
		t.Run(c.name, func(t *testing.T) {
			root := repoPages(t)
			c.break_(root)
			problems, notes := checkAll(root)
			got := strings.Join(append(problems, notes...), "\n")
			if !strings.Contains(got, c.want) {
				t.Errorf("no %q in\n%s", c.want, got)
			}
		})
	}
}

// transparentPNG is a 2 × 2 picture with a see-through pixel.
func transparentPNG() []byte {
	b, _ := base64.StdEncoding.DecodeString("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEklEQVR4nGP4z8DwHwyBNAMDAF3NBfuDo9ZCAAAAAElFTkSuQmCC")
	return b
}

func TestCheckCommand(t *testing.T) {
	root := repoPages(t)
	// The test repository lacks pictures some stores require: turn them off.
	cfg := testConfig
	for _, s := range []string{"play", "appstore"} {
		cfg = strings.Replace(cfg, "["+s+"]\nenabled = true", "["+s+"]\nenabled = false\nreason = \"pictures to come\"", 1)
	}
	write(t, filepath.Join(root, configFile), cfg)
	if err := checkCommand([]string{"-root", root}); err != nil {
		t.Fatal(err)
	}
	write(t, filepath.Join(root, androidPages, "en-US", "title.txt"), strings.Repeat("a", 31)+"\n")
	if err := checkCommand([]string{"-root", root}); err == nil || !strings.Contains(err.Error(), "31 characters") {
		t.Fatalf("err %v", err)
	}
	if err := checkCommand([]string{"-nope"}); err == nil {
		t.Fatal("a wrong flag was taken")
	}
	write(t, filepath.Join(root, configFile), "[play]\n")
	if err := checkCommand([]string{"-root", root}); err == nil {
		t.Fatal("a broken apps/stores.toml was taken")
	}
}

func TestSettingCommandRefuses(t *testing.T) {
	if err := settingCommand([]string{}); err == nil {
		t.Fatal("no store")
	}
	if err := settingCommand([]string{"-root", t.TempDir(), "play"}); err == nil {
		t.Fatal("no apps/stores.toml")
	}
	t.Setenv("GITHUB_OUTPUT", filepath.Join(t.TempDir(), "missing", "out"))
	if err := settingCommand([]string{"-root", repoPages(t), "play"}); err == nil {
		t.Fatal("an output file that cannot be opened")
	}
}

func TestVersionID(t *testing.T) {
	for raw, want := range map[string]int64{`42`: 42, `{"versionId":7}`: 7, `"x"`: 0, `{}`: 0} {
		got, err := versionID(json.RawMessage(raw))
		if got != want || (want == 0) != (err != nil) {
			t.Errorf("%s: %d %v", raw, got, err)
		}
	}
}

// Keys that are not what a store gives are refused before any request.
func TestWrongKeys(t *testing.T) {
	ec, _ := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	ecDER, _ := x509.MarshalPKCS8PrivateKey(ec)
	ecPEM := string(pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: ecDER}))
	rsaDER, _ := x509.MarshalPKCS8PrivateKey(testKey())
	rsaPEM := string(pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: rsaDER}))
	account := func(key string) string {
		b, _ := json.Marshal(map[string]string{"key_id": "k1", "private_key": key, "sub_account": "1"})
		return string(b)
	}
	for _, c := range []struct{ name, key, want string }{
		{"not JSON", "x", "not an AppGallery Service Account key"},
		{"not PEM", account("x"), "not PEM"},
		{"not PKCS#8", account(string(pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: []byte{1}}))), "private_key"},
		{"not RSA", account(ecPEM), "not RSA"},
	} {
		t.Setenv("APPGALLERY_SERVICE_ACCOUNT", c.key)
		if _, err := newGallery(""); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("AppGallery, %s: %v", c.name, err)
		}
	}
	if _, err := newGallery(filepath.Join(t.TempDir(), "missing.json")); err == nil {
		t.Error("AppGallery: a missing key file")
	}
	t.Setenv("ASC_KEY_ID", "K")
	t.Setenv("ASC_ISSUER_ID", "I")
	for _, c := range []struct{ name, key, want string }{
		{"not PEM", "x", "not the .p8 key's PEM text"},
		{"not PKCS#8", string(pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: []byte{1}})), "ASC_KEY"},
		{"not EC", rsaPEM, "not an EC key"},
	} {
		t.Setenv("ASC_KEY", c.key)
		if _, err := newASC(); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("App Store, %s: %v", c.name, err)
		}
	}
	t.Setenv("ASC_ISSUER_ID", "")
	if _, err := newASC(); err == nil || !strings.Contains(err.Error(), "ASC_ISSUER_ID is not set") {
		t.Errorf("App Store without an issuer: %v", err)
	}
	r := &rustore{}
	for _, c := range []struct{ name, key, want string }{
		{"not base64", "%%", "not base64"},
		{"not PKCS#8", base64.StdEncoding.EncodeToString([]byte{1}), "RUSTORE_KEY"},
		{"not RSA", base64.StdEncoding.EncodeToString(ecDER), "not an RSA key"},
	} {
		if _, err := r.auth("1", c.key); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("RuStore, %s: %v", c.name, err)
		}
	}
	for _, c := range []struct{ name, key string }{
		{"not JSON", "x"},
		{"not PEM", `{"client_email":"a","private_key":"x","token_uri":"https://t"}`},
		{"not RSA", `{"client_email":"a","private_key":` + strings.ReplaceAll(strconvQuote(ecPEM), "\n", `\n`) + `,"token_uri":"https://t"}`},
	} {
		if _, err := accessToken([]byte(c.key)); err == nil {
			t.Errorf("Google Play, %s: taken", c.name)
		}
	}
}

func strconvQuote(s string) string {
	b, _ := json.Marshal(s)
	return string(b)
}

func TestKeylessRefusals(t *testing.T) {
	t.Setenv("ACTIONS_ID_TOKEN_REQUEST_URL", "")
	if _, err := keylessToken("p", "a"); err == nil || !strings.Contains(err.Error(), "id-token: write") {
		t.Fatalf("err %v", err)
	}
	t.Setenv("PLAY_ACCESS_TOKEN", "")
	t.Setenv("PLAY_WIF_PROVIDER", "p")
	if _, err := playClient(""); err == nil || !strings.Contains(err.Error(), "keyless sign-in") {
		t.Fatalf("err %v", err)
	}
	t.Setenv("PLAY_WIF_PROVIDER", "")
	if _, err := playClient(filepath.Join(t.TempDir(), "missing.json")); err == nil {
		t.Fatal("a missing key file")
	}
}

func TestLanguageLookups(t *testing.T) {
	if _, err := byAppStore("sw"); err == nil {
		t.Error("Apple has no Swahili")
	}
	if _, err := byAppGallery("sw"); err == nil {
		t.Error("AppGallery has no Swahili")
	}
	if l, err := byAppGallery("he_IL"); err != nil || l.play != "iw-IL" {
		t.Errorf("Hebrew %+v %v", l, err)
	}
	notTaken("AppGallery", language{name: "Swahili"})
}

// Wrong command lines are usage errors (exit 2), before any store is called.
func TestCommandLines(t *testing.T) {
	root := repoPages(t)
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	for _, args := range [][]string{
		{},
		{"nope"},
		{"check", "-nope"},
		{"setting"},
		{"play", "-root", root, "-nope"},
		{"play", "-root", root, "-key", "k", "a.aab", "b.aab", "c.aab"},
		{"play", "-root", root, "-key", "k", "-pages", aab},
		{"play", "-root", root, "-key", "k", "-promote", "production"},
		{"rustore", "-root", root, "-nope"},
		{"rustore", "-root", root, "-check", aab},
		{"rustore", "-root", root, "-pages", "-check"},
		{"appgallery", "-root", root, "-nope"},
		{"appgallery", "-root", root, "-check", aab},
		{"appgallery", "-root", root, "-pages", aab},
		{"appstore", "-root", root, "-nope"},
		{"appstore", "-root", root},
		{"appstore", "-root", root, "-version", "v1", "-build", "1"},
		{"appstore", "-root", root, "-version", "1.0", "-build", "1", "-first-write", "-submit"},
		{"appstore", "-root", root, "-pages", "-build", "1"},
	} {
		if code := run(args); code != 2 {
			t.Errorf("%v: exit %d, want 2", args, code)
		}
	}
	t.Setenv("RUSTORE_KEY_ID", "")
	if code := run([]string{"rustore", "-root", root, "-check"}); code != 1 {
		t.Errorf("RuStore without a key: exit %d, want 1", code)
	}
	cfg := testConfig
	for _, s := range []string{"play", "appstore"} {
		cfg = strings.Replace(cfg, "["+s+"]\nenabled = true", "["+s+"]\nenabled = false\nreason = \"pictures to come\"", 1)
	}
	write(t, filepath.Join(root, configFile), cfg)
	if code := run([]string{"check", "-root", root}); code != 0 {
		t.Errorf("check on good pages: exit %d", code)
	}
	if code := run([]string{"setting", "-root", root, "play"}); code != 0 {
		t.Errorf("setting: exit %d", code)
	}
}
