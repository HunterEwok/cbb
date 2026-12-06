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
// the page, "Manage store presence". A run first compares the page with
// Google Play's, has Google Play validate the edit before it commits it, and
// with -dry-run only prints the difference. Production is the release step
// (release.go), `-release`: the testing track's release moves on, never
// uploaded again; run by the owner, or right after the upload when
// apps/stores.toml's release is "at-once" or "staged".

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
	"strconv"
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
	key, pkg, root string
	listing        bool
	bundles        []string
	cfg            storeConfig
	write          bool // false: plan only, writing nothing
}

func playCommand(args []string) error {
	fs := flags("play")
	o := playOptions{}
	fs.StringVar(&o.key, "key", "", "the service account's JSON key; without it, $PLAY_ACCESS_TOKEN (keyless sign-in)")
	fs.StringVar(&o.pkg, "package", "tools.cbb", "the application id")
	fs.BoolVar(&o.listing, "listing", true, "send the store page too: texts and pictures")
	fs.StringVar(&o.root, "root", ".", "the repository, with the store pages")
	release := fs.Bool("release", false, "release to everyone: move the release of apps/stores.toml's track to production")
	percent := fs.Float64("percent", 0, "with -release: the share of users, 1 to 100 (100: everyone), always typed")
	versionCode := fs.Int64("version-code", 0, "with -release: the phone's version code to move, as the testing track has it")
	pages := fs.Bool("pages", false, "a dry run of the store page alone, without bundles: from main, before a tag")
	check := fs.Bool("check", false, "only sign in and read the app: the key works")
	dryRun := fs.Bool("dry-run", false, "read Google Play and print what a run would change; write nothing")
	firstWrite := fs.Bool("first-write", false, "write although apps/stores.toml has write = false: the owner's first real run")
	skip := fs.String("skip", "", "stores this run leaves out, comma-separated")
	if err := parse(fs, args); err != nil {
		return err
	}
	cfg, err := storeSetting(o.root, "play")
	if err != nil {
		return err
	}
	if *pages {
		if fs.NArg() > 0 || *release || *firstWrite {
			return usageError("-pages compares the store page alone: no bundle, -release or -first-write")
		}
		*dryRun = true
	}
	readOnlyRun = readOnly(*check, *dryRun)
	// A store that is off is left out of every write and of the release
	// step, its dry run too; only -check, -pages and -dry-run read it.
	if (*release || !readOnlyRun) && leftOut(cfg, "play", *skip) {
		return nil
	}
	o.cfg, o.bundles = cfg, fs.Args()
	// The command line first, the key after: a wrong line reads no key.
	switch {
	case *check:
	case *release:
		if len(o.bundles) > 0 || *firstWrite {
			return usageError("-release takes no bundle and no -first-write: it moves the release Google Play has")
		}
		if err := releaseCheck("play", cfg, releaseRequest{*versionCode, *percent, *dryRun}); err != nil {
			return err
		}
	default:
		if (len(o.bundles) < 1 && !*pages) || len(o.bundles) > 2 {
			return usageError("play takes one or two bundles, -check or -release")
		}
		if o.write, err = mayWrite(cfg, "play", *dryRun, *firstWrite); err != nil {
			return err
		}
	}
	c, err := playClient(o.key)
	if err != nil {
		return err
	}
	switch {
	case *check:
		return c.check(o.pkg)
	case *release:
		return c.promote(o, releaseRequest{*versionCode, *percent, *dryRun})
	}
	return c.run(o)
}

// playClient signs in with the service account's key, or takes the access
// token a keyless sign-in got (Workload Identity Federation in GitHub
// Actions: google-github-actions/auth with token_format access_token).
func playClient(key string) (*client, error) {
	if key == "" {
		if t := os.Getenv("PLAY_ACCESS_TOKEN"); t != "" {
			return &client{token: t}, nil
		}
		if p := os.Getenv("PLAY_WIF_PROVIDER"); p != "" {
			t, err := keylessToken(p, os.Getenv("PLAY_WIF_SERVICE_ACCOUNT"))
			if err != nil {
				return nil, fmt.Errorf("keyless sign-in: %w", err)
			}
			return &client{token: t}, nil
		}
		return nil, usageError("play takes -key, $PLAY_ACCESS_TOKEN or $PLAY_WIF_PROVIDER")
	}
	raw, err := os.ReadFile(key)
	if err != nil {
		return nil, err
	}
	token, err := accessToken(raw)
	if err != nil {
		return nil, fmt.Errorf("the service account's token: %w", err)
	}
	return &client{token: token}, nil
}

// The addresses of keyless sign-in; the tests point them at their own server.
var (
	stsURL         = "https://sts.googleapis.com/v1/token"
	iamCredentials = "https://iamcredentials.googleapis.com/v1/projects/-/serviceAccounts/"
)

// keylessToken signs in without a key, as google-github-actions/auth does
// with Workload Identity Federation: GitHub Actions' OIDC token for the
// pool's provider (a job with id-token: write), exchanged at Google's
// Security Token Service, then a short token of the service account it may
// impersonate, for the Publishing API.
//
//	PLAY_WIF_PROVIDER         projects/NUMBER/locations/global/workloadIdentityPools/POOL/providers/PROVIDER
//	PLAY_WIF_SERVICE_ACCOUNT  the service account's address
func keylessToken(provider, account string) (string, error) {
	reqURL, reqToken := os.Getenv("ACTIONS_ID_TOKEN_REQUEST_URL"), os.Getenv("ACTIONS_ID_TOKEN_REQUEST_TOKEN")
	if reqURL == "" || reqToken == "" || account == "" {
		return "", errors.New("needs a GitHub Actions job with id-token: write, and $PLAY_WIF_SERVICE_ACCOUNT")
	}
	var oidc struct {
		Value string `json:"value"`
	}
	if err := sendJSON("GET", reqURL+"&audience="+url.QueryEscape("https://iam.googleapis.com/"+provider), nil,
		map[string]string{"Authorization": "Bearer " + reqToken}, &oidc); err != nil {
		return "", fmt.Errorf("GitHub's OIDC token: %w", err)
	}
	var sts struct {
		AccessToken string `json:"access_token"`
	}
	if err := sendJSON("POST", stsURL, map[string]string{
		"grantType":          "urn:ietf:params:oauth:grant-type:token-exchange",
		"audience":           "//iam.googleapis.com/" + provider,
		"scope":              "https://www.googleapis.com/auth/cloud-platform",
		"requestedTokenType": "urn:ietf:params:oauth:token-type:access_token",
		"subjectTokenType":   "urn:ietf:params:oauth:token-type:jwt",
		"subjectToken":       oidc.Value,
	}, nil, &sts); err != nil {
		return "", fmt.Errorf("the exchange at Google's Security Token Service: %w", err)
	}
	var sa struct {
		AccessToken string `json:"accessToken"`
	}
	if err := sendJSON("POST", iamCredentials+url.PathEscape(account)+":generateAccessToken",
		map[string]any{"scope": []string{scope}, "lifetime": "3600s"},
		map[string]string{"Authorization": "Bearer " + sts.AccessToken}, &sa); err != nil {
		return "", fmt.Errorf("impersonating %s: %w", account, err)
	}
	if sa.AccessToken == "" {
		return "", errors.New("no access token in the answer")
	}
	return sa.AccessToken, nil
}

// openEdit opens an edit; the caller commits it or deletes it.
func (c *client) openEdit(pkg string) (string, error) {
	var edit struct {
		ID string `json:"id"`
	}
	if err := c.call("POST", apiBase+pkg+"/edits", nil, "", &edit); err != nil {
		return "", fmt.Errorf("opening an edit: %w", err)
	}
	if edit.ID == "" {
		return "", errors.New("opening an edit: no id in the answer")
	}
	return edit.ID, nil
}

// check signs in, opens an edit, reads the app's details and drops the edit.
func (c *client) check(pkg string) error {
	edit, err := c.openEdit(pkg)
	if err != nil {
		return err
	}
	var d struct {
		DefaultLanguage string `json:"defaultLanguage"`
	}
	err = c.call("GET", apiBase+pkg+"/edits/"+edit+"/details", nil, "", &d)
	deleted := c.call("DELETE", apiBase+pkg+"/edits/"+edit, nil, "", nil)
	if err != nil {
		return fmt.Errorf("reading the app's details: %w", err)
	}
	if deleted != nil {
		return fmt.Errorf("throwing the check's edit away: %w", deleted)
	}
	fmt.Printf("Google Play takes the sign-in: %s, default language %s.\n", pkg, d.DefaultLanguage)
	return nil
}

// playRelease is a track's release as apps/stores.toml's release mode makes it.
// playRelease is a release of a track: completed for everyone on it, or in
// progress to percent of its users.
func playRelease(cfg storeConfig, percent float64) map[string]any {
	r := map[string]any{"status": "completed"}
	if percent < 100 {
		r["status"], r["userFraction"] = "inProgress", percent/100
	}
	if cfg.UpdatePriority > 0 {
		r["inAppUpdatePriority"] = cfg.UpdatePriority
	}
	return r
}

func (c *client) run(o playOptions) error {
	pkg := o.pkg
	edit, err := c.openEdit(pkg)
	if err != nil {
		return err
	}
	base := apiBase + pkg + "/edits/" + edit
	// Whatever fails before the commit leaves nothing behind.
	committed := false
	defer func() {
		if !committed {
			_ = c.call("DELETE", base, nil, "", nil)
		}
	}()
	if o.listing {
		changes, err := c.listing(o.root, base, uploadBase+pkg+"/edits/"+edit, o.write)
		if err != nil {
			// The page goes in the bundles' edit: a refused page leaves
			// the bundles out too, so say what lets it through.
			if strings.Contains(" "+err.Error(), " 403 ") {
				return fmt.Errorf("%w\nthe service account needs Play Console's \"Manage store presence\" permission for the app; nothing went up (-listing=false sends the bundles alone)", err)
			}
			return err
		}
		for _, ch := range changes {
			fmt.Println(ch)
		}
	}
	if !o.write {
		for _, f := range fallbacks(o.root, "play") {
			fmt.Println("Google Play", f)
		}
		for _, b := range o.bundles {
			fmt.Printf("would upload %s to the %s track\n", filepath.Base(b), o.cfg.Track)
		}
		if _, ok := autoRelease(o.cfg, 0); ok {
			fmt.Printf("then release it to everyone by itself (release = %q)\n", o.cfg.Release)
		} else {
			fmt.Println("release to everyone stays the owner's step (release = \"manual\")")
		}
		committed = true // thrown away here, where a refusal is reported
		if err := c.call("DELETE", base, nil, "", nil); err != nil {
			return fmt.Errorf("throwing the dry run's edit away: %w", err)
		}
		fmt.Println("dry run: nothing was written to Google Play")
		return nil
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
		err = c.call("POST", uploadBase+pkg+"/edits/"+edit+"/bundles?uploadType=media", bytes.NewReader(data), "application/octet-stream", &up)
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
	tracks := []string{o.cfg.Track, "wear:" + o.cfg.Track}
	for i, code := range codes {
		release := playRelease(o.cfg, 100)
		release["versionCodes"] = []string{fmt.Sprint(code)}
		if len(relNotes) > 0 {
			release["releaseNotes"] = relNotes
		}
		body := map[string]any{"track": tracks[i], "releases": []map[string]any{release}}
		j, _ := json.Marshal(body)
		if err := c.call("PUT", base+"/tracks/"+url.PathEscape(tracks[i]), bytes.NewReader(j), "application/json", nil); err != nil {
			return fmt.Errorf("the track %s: %w", tracks[i], err)
		}
	}
	if err := c.call("POST", base+":validate", nil, "", nil); err != nil {
		return fmt.Errorf("the edit's validation at Google Play: %w", err)
	}
	if err := c.call("POST", base+":commit", nil, "", nil); err != nil {
		return fmt.Errorf("committing the edit: %w", err)
	}
	committed = true
	fmt.Printf("on Google Play's %s track\n", o.cfg.Track)
	if r, ok := autoRelease(o.cfg, codes[0]); ok {
		fmt.Printf("release = %q: releasing version %d to everyone by itself\n", o.cfg.Release, codes[0])
		return c.promote(o, r)
	}
	return nil
}

// promote moves the release of apps/stores.toml's track to production, with
// its notes: the same bundles Google Play has, never uploaded again.
func (c *client) promote(o playOptions, req releaseRequest) error {
	code, percent, write := req.code, req.percent, !req.dryRun
	edit, err := c.openEdit(o.pkg)
	if err != nil {
		return err
	}
	base := apiBase + o.pkg + "/edits/" + edit
	committed := false
	defer func() {
		if !committed {
			_ = c.call("DELETE", base, nil, "", nil)
		}
	}()
	rel := playRelease(storeConfig{}, percent)
	// The phone's release, and the watch's with its version code, as the
	// android job numbers it.
	for _, f := range []struct {
		form string
		code int64
	}{{"", code}, {"wear:", code + 1_000_000_000}} {
		from := f.form + o.cfg.Track
		var t struct {
			Releases []map[string]any `json:"releases"`
		}
		if err := c.call("GET", base+"/tracks/"+url.PathEscape(from), nil, "", &t); err != nil {
			if f.form != "" && notFound(err) {
				continue // no Wear OS release on that track
			}
			return fmt.Errorf("the track %s: %w", from, err)
		}
		if f.form != "" && len(t.Releases) == 0 {
			continue
		}
		if len(t.Releases) != 1 {
			return fmt.Errorf("the track %s holds %d releases; promote moves one, named by its version code", from, len(t.Releases))
		}
		have, _ := t.Releases[0]["versionCodes"].([]any)
		if len(have) != 1 || fmt.Sprint(have[0]) != strconv.FormatInt(f.code, 10) {
			return fmt.Errorf("the track %s holds version %v, not %d", from, have, f.code)
		}
		r := map[string]any{}
		for k, v := range rel {
			r[k] = v
		}
		for _, k := range []string{"versionCodes", "releaseNotes", "inAppUpdatePriority"} {
			if v, ok := t.Releases[0][k]; ok {
				r[k] = v
			}
		}
		to := f.form + "production"
		if !write {
			fmt.Printf("would move version %d from %s to %s, to %v%% of users\n", f.code, from, to, percent)
			continue
		}
		j, _ := json.Marshal(map[string]any{"track": to, "releases": []map[string]any{r}})
		if err := c.call("PUT", base+"/tracks/"+url.PathEscape(to), bytes.NewReader(j), "application/json", nil); err != nil {
			return fmt.Errorf("the track %s: %w", to, err)
		}
		fmt.Printf("version %d to %s, to %v%% of users\n", f.code, to, percent)
	}
	if !write {
		committed = true // thrown away here, where a refusal is reported
		if err := c.call("DELETE", base, nil, "", nil); err != nil {
			return fmt.Errorf("throwing the dry run's edit away: %w", err)
		}
		fmt.Println("dry run: nothing was written to Google Play")
		return nil
	}
	if err := c.call("POST", base+":validate", nil, "", nil); err != nil {
		return fmt.Errorf("the edit's validation at Google Play: %w", err)
	}
	if err := c.call("POST", base+":commit", nil, "", nil); err != nil {
		return fmt.Errorf("committing the edit: %w", err)
	}
	committed = true
	return nil
}

// listing compares every locale's texts, and each kind of picture, with
// Google Play's in the edit, and with write replaces what differs. It
// returns one line for each change.
func (c *client) listing(root, edit, upload string, write bool) ([]string, error) {
	pages, err := androidPagesAll(root)
	if err != nil {
		return nil, err
	}
	var changes []string
	for _, l := range pages {
		if _, err := byPlay(l.Locale); err != nil {
			return nil, err
		}
		lang := url.PathEscape(l.Locale)
		var have struct {
			Title            string `json:"title"`
			ShortDescription string `json:"shortDescription"`
			FullDescription  string `json:"fullDescription"`
		}
		if err := c.call("GET", edit+"/listings/"+lang, nil, "", &have); err != nil && !notFound(err) {
			return nil, fmt.Errorf("the page in %s: %w", l.Locale, err)
		}
		for _, f := range []struct{ name, have, want string }{
			{"title", have.Title, l.Title}, {"short description", have.ShortDescription, l.Short}, {"full description", have.FullDescription, l.Full},
		} {
			if f.have != f.want {
				changes = append(changes, fmt.Sprintf("Google Play %s: the %s changes (%d → %d characters)", l.Locale, f.name, chars(f.have), chars(f.want)))
			}
		}
		if write && (have.Title != l.Title || have.ShortDescription != l.Short || have.FullDescription != l.Full) {
			j, _ := json.Marshal(map[string]string{
				"language": l.Locale, "title": l.Title, "shortDescription": l.Short, "fullDescription": l.Full,
			})
			if err := c.call("PUT", edit+"/listings/"+lang, bytes.NewReader(j), "application/json", nil); err != nil {
				return nil, fmt.Errorf("the page in %s: %w", l.Locale, err)
			}
		}
		for _, k := range androidKinds {
			files := androidImages(root, l.Locale, k.kind)
			if len(files) == 0 {
				continue
			}
			want := make([]string, len(files))
			for i, f := range files {
				if want[i], err = fileSHA256(f); err != nil {
					return nil, err
				}
			}
			var have struct {
				Images []struct {
					SHA256 string `json:"sha256"`
				} `json:"images"`
			}
			if err := c.call("GET", edit+"/listings/"+lang+"/"+k.kind, nil, "", &have); err != nil {
				return nil, fmt.Errorf("the %s of %s: %w", k.kind, l.Locale, err)
			}
			same := len(have.Images) == len(want)
			for i := 0; same && i < len(want); i++ {
				same = strings.EqualFold(have.Images[i].SHA256, want[i])
			}
			if same {
				continue
			}
			changes = append(changes, fmt.Sprintf("Google Play %s: %s change (%d → %d pictures)", l.Locale, k.kind, len(have.Images), len(want)))
			if !write {
				continue
			}
			if err := c.call("DELETE", edit+"/listings/"+lang+"/"+k.kind, nil, "", nil); err != nil {
				return nil, fmt.Errorf("the %s of %s: %w", k.kind, l.Locale, err)
			}
			for _, f := range files {
				data, err := os.ReadFile(f)
				if err != nil {
					return nil, err
				}
				if err := c.call("POST", upload+"/listings/"+lang+"/"+k.kind+"?uploadType=media", bytes.NewReader(data), contentType(f), nil); err != nil {
					return nil, fmt.Errorf("uploading %s: %w", rel(root, f), err)
				}
			}
		}
	}
	if len(changes) == 0 {
		changes = append(changes, "Google Play: the store page is as in the repository")
	}
	return changes, nil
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
	signInURLs[k.TokenURI] = true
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
