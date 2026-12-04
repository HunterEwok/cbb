// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command playupload sends a release's bundles to Google Play through the
// Google Play Developer API, as the release workflow does
// (docs/maintainers/maintaining.md, "Google Play"):
//
//	playupload -key service-account.json [-package tools.cbb] [-track internal] [-notes DIR] PHONE.aab [WEAR.aab]
//
// One edit uploads the phone's bundle to the phone's track and the Wear OS
// app's, when given, to the same track of the Wear OS form factor
// ("wear:internal"), which Google Play keeps apart since August 2023, then
// commits the edit. The release notes come from DIR/<locale>/changelogs/
// <versionCode>.txt (fastlane's layout), the phone's version code for both.
// The service account needs only "Release apps to testing tracks"; a track
// past testing, production, stays a person's choice in Play Console.
package main

import (
	"bytes"
	"crypto"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/x509"
	"encoding/base64"
	"encoding/json"
	"encoding/pem"
	"errors"
	"flag"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"time"
)

// The API's addresses; the tests point them at their own server.
var (
	apiBase    = "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/"
	uploadBase = "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/"
)

// A bundle of tens of megabytes on a slow runner still fits; a stuck
// connection does not hold the release for hours.
var httpClient = &http.Client{Timeout: 15 * time.Minute}

const scope = "https://www.googleapis.com/auth/androidpublisher"

func main() {
	key := flag.String("key", "", "the service account's JSON key")
	pkg := flag.String("package", "tools.cbb", "the application id")
	track := flag.String("track", "internal", "the testing track: internal, alpha (closed) or beta (open)")
	notes := flag.String("notes", "", "fastlane's metadata folder, for the release notes")
	flag.Parse()
	if *key == "" || flag.NArg() < 1 || flag.NArg() > 2 {
		fmt.Fprintln(os.Stderr, "usage: playupload -key KEY.json [-package ID] [-track internal] [-notes DIR] PHONE.aab [WEAR.aab]")
		os.Exit(2)
	}
	if err := run(*key, *pkg, *track, *notes, flag.Args()); err != nil {
		fmt.Fprintln(os.Stderr, "playupload:", err)
		os.Exit(1)
	}
}

func run(keyFile, pkg, track, notesDir string, bundles []string) error {
	if track == "production" {
		return errors.New("production is a person's choice in Play Console, not the release's")
	}
	raw, err := os.ReadFile(keyFile)
	if err != nil {
		return err
	}
	token, err := accessToken(raw)
	if err != nil {
		return fmt.Errorf("the service account's token: %w", err)
	}
	c := &client{token: token}
	var edit struct {
		ID string `json:"id"`
	}
	if err := c.call("POST", apiBase+pkg+"/edits", nil, "", &edit); err != nil {
		return fmt.Errorf("opening an edit: %w", err)
	}
	if edit.ID == "" {
		return errors.New("opening an edit: no id in the answer")
	}
	codes := make([]int64, len(bundles))
	for i, b := range bundles {
		// Read whole, so the request carries its length: Google's upload
		// takes a sized body, not a chunked one.
		data, err := os.ReadFile(b)
		if err != nil {
			return err
		}
		var up struct {
			VersionCode int64 `json:"versionCode"`
		}
		err = c.call("POST", uploadBase+pkg+"/edits/"+edit.ID+"/bundles?uploadType=media", bytes.NewReader(data), "application/octet-stream", &up)
		if err != nil {
			return fmt.Errorf("uploading %s: %w", filepath.Base(b), err)
		}
		codes[i] = up.VersionCode
		fmt.Printf("%s: version code %d\n", filepath.Base(b), up.VersionCode)
	}
	relNotes, err := releaseNotes(notesDir, codes[0])
	if err != nil {
		return err
	}
	if notesDir != "" && len(relNotes) == 0 {
		fmt.Fprintf(os.Stderr, "playupload: no %d.txt under %s/*/changelogs; the release has no notes\n", codes[0], notesDir)
	}
	tracks := []string{track, "wear:" + track}
	for i, code := range codes {
		release := map[string]any{
			"versionCodes": []string{fmt.Sprint(code)},
			"status":       "completed",
		}
		if len(relNotes) > 0 {
			release["releaseNotes"] = relNotes
		}
		body := map[string]any{"track": tracks[i], "releases": []map[string]any{release}}
		j, _ := json.Marshal(body)
		if err := c.call("PUT", apiBase+pkg+"/edits/"+edit.ID+"/tracks/"+url.PathEscape(tracks[i]), bytes.NewReader(j), "application/json", nil); err != nil {
			return fmt.Errorf("the track %s: %w", tracks[i], err)
		}
	}
	if err := c.call("POST", apiBase+pkg+"/edits/"+edit.ID+":commit", nil, "", nil); err != nil {
		return fmt.Errorf("committing the edit: %w", err)
	}
	fmt.Printf("on Google Play's %s track\n", track)
	return nil
}

// releaseNotes reads DIR/<locale>/changelogs/<code>.txt for every locale that has one.
func releaseNotes(dir string, code int64) ([]map[string]string, error) {
	if dir == "" {
		return nil, nil
	}
	matches, err := filepath.Glob(filepath.Join(dir, "*", "changelogs", fmt.Sprintf("%d.txt", code)))
	if err != nil {
		return nil, err
	}
	sort.Strings(matches)
	var out []map[string]string
	for _, m := range matches {
		b, err := os.ReadFile(m)
		if err != nil {
			return nil, err
		}
		locale := filepath.Base(filepath.Dir(filepath.Dir(m)))
		out = append(out, map[string]string{"language": locale, "text": strings.TrimSpace(string(b))})
	}
	return out, nil
}

type client struct {
	token string
}

// call sends one request and decodes its JSON answer into out; an answer
// that is not 2xx comes back as an error with Google's message.
func (c *client) call(method, u string, body io.Reader, contentType string, out any) error {
	req, err := http.NewRequest(method, u, body)
	if err != nil {
		return err
	}
	req.Header.Set("Authorization", "Bearer "+c.token)
	if contentType != "" {
		req.Header.Set("Content-Type", contentType)
	}
	resp, err := httpClient.Do(req)
	if err != nil {
		return err
	}
	defer func() { _ = resp.Body.Close() }()
	b, err := io.ReadAll(resp.Body)
	if err != nil {
		return err
	}
	if resp.StatusCode/100 != 2 {
		return fmt.Errorf("%s: %s", resp.Status, strings.TrimSpace(string(b)))
	}
	if out != nil {
		return json.Unmarshal(b, out)
	}
	return nil
}

// accessToken trades the service account's key for an OAuth access token:
// a JWT signed with its private key (RS256), as Google's OAuth for service
// accounts takes it.
func accessToken(raw []byte) (string, error) {
	var k struct {
		ClientEmail string `json:"client_email"`
		PrivateKey  string `json:"private_key"`
		TokenURI    string `json:"token_uri"`
	}
	if err := json.Unmarshal(raw, &k); err != nil {
		return "", err
	}
	if k.ClientEmail == "" || k.PrivateKey == "" || k.TokenURI == "" {
		return "", errors.New("not a service account's key: client_email, private_key or token_uri missing")
	}
	block, _ := pem.Decode([]byte(k.PrivateKey))
	if block == nil {
		return "", errors.New("the private key is not PEM")
	}
	parsed, err := x509.ParsePKCS8PrivateKey(block.Bytes)
	if err != nil {
		return "", err
	}
	priv, ok := parsed.(*rsa.PrivateKey)
	if !ok {
		return "", errors.New("the private key is not RSA")
	}
	now := time.Now()
	seg := func(v any) string {
		j, _ := json.Marshal(v)
		return base64.RawURLEncoding.EncodeToString(j)
	}
	unsigned := seg(map[string]string{"alg": "RS256", "typ": "JWT"}) + "." + seg(map[string]any{
		"iss":   k.ClientEmail,
		"scope": scope,
		"aud":   k.TokenURI,
		"iat":   now.Unix(),
		"exp":   now.Add(time.Hour).Unix(),
	})
	sum := sha256.Sum256([]byte(unsigned))
	sig, err := rsa.SignPKCS1v15(rand.Reader, priv, crypto.SHA256, sum[:])
	if err != nil {
		return "", err
	}
	form := url.Values{
		"grant_type": {"urn:ietf:params:oauth:grant-type:jwt-bearer"},
		"assertion":  {unsigned + "." + base64.RawURLEncoding.EncodeToString(sig)},
	}
	resp, err := httpClient.PostForm(k.TokenURI, form)
	if err != nil {
		return "", err
	}
	defer func() { _ = resp.Body.Close() }()
	b, err := io.ReadAll(resp.Body)
	if err != nil {
		return "", err
	}
	if resp.StatusCode != http.StatusOK {
		return "", fmt.Errorf("%s: %s", resp.Status, strings.TrimSpace(string(b)))
	}
	var t struct {
		AccessToken string `json:"access_token"`
	}
	if err := json.Unmarshal(b, &t); err != nil {
		return "", err
	}
	if t.AccessToken == "" {
		return "", errors.New("no access_token in the answer")
	}
	return t.AccessToken, nil
}
