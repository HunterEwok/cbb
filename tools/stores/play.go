// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

// Google Play: the bundles to a testing track and the store page, in one
// edit of the Google Play Developer API (docs/maintainers/maintaining.md,
// "Google Play").
//
// The phone's bundle goes to the track, and the Wear OS app's, when given,
// to the same track of the Wear OS form factor ("wear:internal"), which
// Google Play keeps apart since August 2023. The release notes are each
// locale's changelogs/<versionCode>.txt of the phone's version code. With the
// page, every locale's title and descriptions, and each kind of picture
// whose files differ from what Google Play has (by SHA-256), replaced as a
// whole. The service account needs "Release apps to testing tracks" and, for
// the page, "Manage store presence"; production stays a person's choice in
// Play Console.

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
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"strings"
	"time"
)

// The API's addresses; the tests point them at their own server.
var (
	apiBase    = "https://androidpublisher.googleapis.com/androidpublisher/v3/applications/"
	uploadBase = "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/"
)

const scope = "https://www.googleapis.com/auth/androidpublisher"

// playOptions is what one run sends.
type playOptions struct {
	key, pkg, track, root string
	listing               bool
	bundles               []string
}

func playCommand(args []string) error {
	fs := flags("play")
	o := playOptions{}
	fs.StringVar(&o.key, "key", "", "the service account's JSON key")
	fs.StringVar(&o.pkg, "package", "tools.cbb", "the application id")
	fs.StringVar(&o.track, "track", "internal", "the testing track: internal, alpha (closed) or beta (open)")
	fs.BoolVar(&o.listing, "listing", true, "send the store page too: texts and pictures")
	fs.StringVar(&o.root, "root", ".", "the repository, with the store pages")
	skip := fs.String("skip", "", "stores this run leaves out, comma-separated")
	if err := parse(fs, args); err != nil {
		return err
	}
	if out, err := leftOut(o.root, "play", *skip); out || err != nil {
		return err
	}
	o.bundles = fs.Args()
	if o.key == "" || len(o.bundles) < 1 || len(o.bundles) > 2 {
		return usageError("play takes -key and one or two bundles")
	}
	return run(o)
}

func run(o playOptions) error {
	if o.track == "production" {
		return errors.New("production is a person's choice in Play Console, not the release's")
	}
	raw, err := os.ReadFile(o.key)
	if err != nil {
		return err
	}
	token, err := accessToken(raw)
	if err != nil {
		return fmt.Errorf("the service account's token: %w", err)
	}
	c := &client{token: token}
	pkg := o.pkg
	var edit struct {
		ID string `json:"id"`
	}
	if err := c.call("POST", apiBase+pkg+"/edits", nil, "", &edit); err != nil {
		return fmt.Errorf("opening an edit: %w", err)
	}
	if edit.ID == "" {
		return errors.New("opening an edit: no id in the answer")
	}
	codes := make([]int64, len(o.bundles))
	for i, b := range o.bundles {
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
	relNotes, err := releaseNotes(o.root, codes[0])
	if err != nil {
		return err
	}
	if len(relNotes) == 0 {
		fmt.Fprintf(os.Stderr, "stores play: no changelogs/%d.txt in the store pages; the release has no notes\n", codes[0])
	}
	tracks := []string{o.track, "wear:" + o.track}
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
	if o.listing {
		if err := c.listing(o.root, apiBase+pkg+"/edits/"+edit.ID, uploadBase+pkg+"/edits/"+edit.ID); err != nil {
			// The page goes in the bundles' edit: a refused page leaves
			// the bundles out too, so say what lets it through.
			if strings.Contains(" "+err.Error(), " 403 ") {
				return fmt.Errorf("%w\nthe service account needs Play Console's \"Manage store presence\" permission for the app; nothing went up (-listing=false sends the bundles alone)", err)
			}
			return err
		}
	}
	if err := c.call("POST", apiBase+pkg+"/edits/"+edit.ID+":commit", nil, "", nil); err != nil {
		return fmt.Errorf("committing the edit: %w", err)
	}
	fmt.Printf("on Google Play's %s track\n", o.track)
	return nil
}

// listing sends every locale's texts, and each kind of picture that differs
// from Google Play's, into the edit.
func (c *client) listing(root, edit, upload string) error {
	pages, err := androidPagesAll(root)
	if err != nil {
		return err
	}
	for _, l := range pages {
		lang := url.PathEscape(l.Locale)
		j, _ := json.Marshal(map[string]string{
			"language": l.Locale, "title": l.Title, "shortDescription": l.Short, "fullDescription": l.Full,
		})
		if err := c.call("PUT", edit+"/listings/"+lang, bytes.NewReader(j), "application/json", nil); err != nil {
			return fmt.Errorf("the page in %s: %w", l.Locale, err)
		}
		changed := 0
		for _, k := range androidKinds {
			files := androidImages(root, l.Locale, k.kind)
			if len(files) == 0 {
				continue
			}
			want := make([]string, len(files))
			for i, f := range files {
				if want[i], err = fileSHA256(f); err != nil {
					return err
				}
			}
			var have struct {
				Images []struct {
					SHA256 string `json:"sha256"`
				} `json:"images"`
			}
			if err := c.call("GET", edit+"/listings/"+lang+"/"+k.kind, nil, "", &have); err != nil {
				return fmt.Errorf("the %s of %s: %w", k.kind, l.Locale, err)
			}
			same := len(have.Images) == len(want)
			for i := 0; same && i < len(want); i++ {
				same = strings.EqualFold(have.Images[i].SHA256, want[i])
			}
			if same {
				continue
			}
			if err := c.call("DELETE", edit+"/listings/"+lang+"/"+k.kind, nil, "", nil); err != nil {
				return fmt.Errorf("the %s of %s: %w", k.kind, l.Locale, err)
			}
			for _, f := range files {
				data, err := os.ReadFile(f)
				if err != nil {
					return err
				}
				if err := c.call("POST", upload+"/listings/"+lang+"/"+k.kind+"?uploadType=media", bytes.NewReader(data), contentType(f), nil); err != nil {
					return fmt.Errorf("uploading %s: %w", rel(root, f), err)
				}
			}
			changed++
		}
		fmt.Printf("the page in %s: the texts, and the pictures of %d kinds anew\n", l.Locale, changed)
	}
	return nil
}

// releaseNotes returns every locale's changelogs/<code>.txt of the store pages.
func releaseNotes(root string, code int64) ([]map[string]string, error) {
	locales, err := androidLocales(root)
	if err != nil {
		return nil, err
	}
	var out []map[string]string
	for _, loc := range locales {
		n, err := releaseNote(root, loc, code)
		if err != nil {
			return nil, err
		}
		if n != "" {
			out = append(out, map[string]string{"language": loc, "text": n})
		}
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
	if out != nil && len(bytes.TrimSpace(b)) > 0 {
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
