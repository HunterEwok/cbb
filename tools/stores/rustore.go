// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

// RuStore: the Android bundle and the store page through RuStore's
// publishing API (https://www.rustore.ru/help/work-with-rustore-api/api-upload-publication-app).
//
// It gets a token with the API key, creates a draft of a new version with
// the ru-RU page's name, descriptions (plain text) and "What's new" of the
// version code, the same texts for the Android TV app unless the page has
// its own (tv_short_description.txt, tv_full_description.txt), and the note
// for moderators (moderator_notes.txt), uploads the icon, replaces the
// screenshots of each device type the page has (the phone's standing, the
// tablet's and the TV's lying), uploads the bundle and sends the draft to
// moderation with apps/stores.toml's update priority. Once it passes, the
// release mode decides: "manual" waits (publication type MANUAL) for the
// release step, `-release`, which publishes that same approved version by
// the API's "Manual publication" (release.go); "at-once" goes on sale,
// "staged" goes to a share of users. RuStore's alpha and beta testing are
// RuStore Console's own: the API neither makes a testing version nor moves
// one on. Creating a draft
// replaces one left by an earlier try; -dry-run compares the version on sale. RuStore's API works
// only once a version is on sale: the first goes up in RuStore Console, as
// do the Aurora OS RPMs, which the API does not take.
//
// The key comes from the environment:
//
//	RUSTORE_KEY_ID  the key's id, as RuStore Console shows it
//	RUSTORE_KEY     the private key, as RuStore Console gives it (base64 of PKCS#8)

import (
	"bytes"
	"crypto"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha512"
	"crypto/x509"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"mime/multipart"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"
)

// rustoreAPI is RuStore's address; the tests point it at their own server.
var rustoreAPI = "https://public-api-m.rustore.ru"

// The kinds of screenshot RuStore takes, from the Android pages' pictures.
var rustoreShots = []struct{ kind, typ string }{
	{"phoneScreenshots", "SCREENSHOT"},
	{"tenInchScreenshots", "TABLET_SCREENSHOT"},
	{"tvScreenshots", "TV_SCREENSHOT"},
}

func rustoreCommand(args []string) error {
	fs := flags("rustore")
	check := fs.Bool("check", false, "only get a token: the key works")
	pkg := fs.String("package", "tools.cbb", "the application id")
	root := fs.String("root", ".", "the repository, with the store pages")
	dryRun := fs.Bool("dry-run", false, "read the version on sale and print what a run would change; write nothing")
	firstWrite := fs.Bool("first-write", false, "write although apps/stores.toml has write = false: the owner's first real run; the draft stays out of moderation")
	pages := fs.Bool("pages", false, "a dry run of the store page alone, without the bundle: from main, before a tag")
	skip := fs.String("skip", "", "stores this run leaves out, comma-separated")
	release := fs.Bool("release", false, "release to everyone: publish the approved version named by -version-code")
	versionCode := fs.Int64("version-code", 0, "with -release: the version code RuStore holds approved")
	percent := fs.Float64("percent", 0, "with -release: the share of users, 5, 10, 25, 50, 75 or 100, always typed")
	if err := parse(fs, args); err != nil {
		return err
	}
	cfg, err := storeSetting(*root, "rustore")
	if err != nil {
		return err
	}
	if *release {
		if fs.NArg() > 0 || *check || *firstWrite || *pages {
			return usageError("-release takes no bundle, -check, -first-write or -pages: it publishes the version RuStore has")
		}
		if leftOut(cfg, "rustore", *skip) {
			return nil
		}
		req := releaseRequest{*versionCode, *percent, *dryRun}
		if err := releaseCheck("rustore", cfg, req); err != nil {
			return err
		}
		readOnlyRun = readOnly(false, *dryRun)
		r := &rustore{pkg: *pkg, cfg: cfg}
		if err := r.signIn(); err != nil {
			return err
		}
		return r.release(req)
	}
	if *pages {
		if fs.NArg() > 0 || *check || *firstWrite {
			return usageError("-pages compares the store page alone: no bundle, -check or -first-write")
		}
		*dryRun = true
	}
	readOnlyRun = readOnly(*check, *dryRun)
	if !readOnlyRun && leftOut(cfg, "rustore", *skip) {
		return nil
	}
	if !*pages && (*check != (fs.NArg() == 0) || fs.NArg() > 1) {
		return usageError("rustore takes one bundle, -check or -pages")
	}
	write := false
	if !*check {
		if write, err = mayWrite(cfg, "rustore", *dryRun, *firstWrite); err != nil {
			return err
		}
	}
	r := &rustore{pkg: *pkg, cfg: cfg, review: !*firstWrite}
	if err := r.signIn(); err != nil {
		return err
	}
	if *check {
		fmt.Printf("RuStore takes the key: a token for %d seconds.\n", r.ttl)
		return nil
	}
	if !write {
		return r.plan(*root, fs.Arg(0))
	}
	return r.publish(*root, fs.Arg(0))
}

type rustore struct {
	pkg, token string
	ttl        int
	cfg        storeConfig
	review     bool // send the draft to moderation; not on the owner's first write
}

// signIn gets a token with the key of $RUSTORE_KEY_ID and $RUSTORE_KEY.
func (r *rustore) signIn() error {
	keyID, err := env("RUSTORE_KEY_ID")
	if err != nil {
		return err
	}
	key, err := env("RUSTORE_KEY")
	if err != nil {
		return err
	}
	if r.ttl, err = r.auth(keyID, key); err != nil {
		return fmt.Errorf("the token: %w", err)
	}
	return nil
}

// rustoreVersion is one version of RuStore's version list.
type rustoreVersion struct {
	VersionID     int64  `json:"versionId"`
	VersionCode   int64  `json:"versionCode"`
	VersionStatus string `json:"versionStatus"`
	PublishType   string `json:"publishType"`
	TestingType   string `json:"testingType"` // "" (null) for a release version, alpha for an alpha one
}

// versions lists the app's versions, release and alpha ones, newest first
// (Getting Application Version Status, filterTestingType=ALL).
func (r *rustore) versions() ([]rustoreVersion, error) {
	raw, err := r.call("the versions", "GET", "/public/v1/application/"+r.pkg+"/version?filterTestingType=ALL&page=0&size=100", nil, "")
	if err != nil {
		return nil, err
	}
	var list struct {
		Content []rustoreVersion `json:"content"`
	}
	if err := json.Unmarshal(raw, &list); err != nil {
		return nil, fmt.Errorf("the versions: %w", err)
	}
	return list.Content, nil
}

// release publishes the approved version of the version code: its share
// first (publish-settings, partialValue) when not everyone, then "Manual
// publication". RuStore publishes only a version it approved whose
// publication type is manual.
func (r *rustore) release(req releaseRequest) error {
	list, err := r.versions()
	if err != nil {
		return err
	}
	var v *rustoreVersion
	for i := range list {
		if list[i].VersionCode == req.code {
			if v != nil {
				return fmt.Errorf("RuStore holds two versions of version code %d (%d and %d); publish the one meant in RuStore Console", req.code, v.VersionID, list[i].VersionID)
			}
			v = &list[i]
		}
	}
	switch {
	case v == nil:
		return fmt.Errorf("RuStore holds no version of version code %d", req.code)
	case v.VersionStatus != "READY_FOR_PUBLICATION":
		return fmt.Errorf("RuStore's version %d (version code %d) is %s; only an approved one (READY_FOR_PUBLICATION) is published", v.VersionID, req.code, v.VersionStatus)
	case v.PublishType != "MANUAL":
		return fmt.Errorf("RuStore's version %d is published by RuStore itself (%s), not by this step", v.VersionID, v.PublishType)
	}
	path := fmt.Sprintf("/public/v1/application/%s/version/%d", r.pkg, v.VersionID)
	if req.dryRun {
		fmt.Printf("would publish RuStore's version %d (version code %d) to %v%% of users\n", v.VersionID, req.code, req.percent)
		fmt.Println("dry run: nothing was written to RuStore")
		return nil
	}
	if req.percent < 100 {
		body, _ := json.Marshal(map[string]any{"partialValue": req.percent})
		if _, err := r.call("the share", "POST", path+"/publish-settings", body, "application/json"); err != nil {
			return err
		}
	}
	if _, err := r.call("the publication", "POST", path+"/publish", nil, ""); err != nil {
		return err
	}
	fmt.Printf("RuStore publishes version %d (version code %d) to %v%% of users\n", v.VersionID, req.code, req.percent)
	return nil
}

// answer is the envelope of every RuStore answer.
type answer struct {
	Code    string          `json:"code"`
	Message string          `json:"message"`
	Body    json.RawMessage `json:"body"`
}

// call makes one request; anything but HTTP 2xx with "code": "OK" is an error.
func (r *rustore) call(what, method, path string, body []byte, contentType string) (json.RawMessage, error) {
	h := map[string]string{"Accept": "application/json"}
	if r.token != "" {
		h["Public-Token"] = r.token
	}
	if contentType != "" {
		h["Content-Type"] = contentType
	}
	b, err := send(method, rustoreAPI+path, body, h)
	var a answer
	if json.Unmarshal(b, &a) != nil && err == nil {
		err = fmt.Errorf("not RuStore's answer: %s", b)
	}
	if err == nil && a.Code != "OK" {
		err = fmt.Errorf("%s: %s", a.Code, a.Message)
	}
	if err != nil {
		return nil, fmt.Errorf("%s: RuStore refused: %w", what, err)
	}
	return a.Body, nil
}

// auth gets a token: SHA512withRSA over the key's id and the time, good for 60 seconds.
func (r *rustore) auth(keyID, keyB64 string) (int, error) {
	der, err := base64.StdEncoding.DecodeString(keyB64)
	if err != nil {
		return 0, errors.New("RUSTORE_KEY is not base64")
	}
	parsed, err := x509.ParsePKCS8PrivateKey(der)
	if err != nil {
		return 0, fmt.Errorf("RUSTORE_KEY: %w", err)
	}
	priv, ok := parsed.(*rsa.PrivateKey)
	if !ok {
		return 0, errors.New("RUSTORE_KEY is not an RSA key")
	}
	ts := time.Now().UTC().Format("2006-01-02T15:04:05.000-07:00")
	sum := sha512.Sum512([]byte(keyID + ts))
	sig, err := rsa.SignPKCS1v15(rand.Reader, priv, crypto.SHA512, sum[:])
	if err != nil {
		return 0, err
	}
	body, _ := json.Marshal(map[string]string{"keyId": keyID, "timestamp": ts, "signature": base64.StdEncoding.EncodeToString(sig)})
	raw, err := r.call("the token", "POST", "/public/auth", body, "application/json")
	if err != nil {
		return 0, err
	}
	var t struct {
		JWE string `json:"jwe"`
		TTL int    `json:"ttl"`
	}
	if json.Unmarshal(raw, &t) != nil || t.JWE == "" {
		return 0, errors.New("no jwe in RuStore's answer")
	}
	r.token = t.JWE
	return t.TTL, nil
}

func (r *rustore) publish(root, bundle string) error {
	if _, err := os.Stat(bundle); err != nil {
		return err
	}
	_, code, err := version(root)
	if err != nil {
		return err
	}
	draft, err := rustoreDraft(root, code, r.cfg)
	if err != nil {
		return err
	}
	base := "/public/v1/application/" + r.pkg + "/version"
	raw, err := r.call("the draft", "POST", base, draft, "application/json")
	if err != nil {
		return err
	}
	v, err := versionID(raw)
	if err != nil {
		return fmt.Errorf("the draft: %w", err)
	}
	fmt.Printf("RuStore's draft: version %d\n", v)
	vpath := fmt.Sprintf("%s/%d", base, v)

	if icon := androidImages(root, "en-US", "icon"); len(icon) == 1 {
		if err := r.upload("the icon", vpath+"/image/icon", icon[0]); err != nil {
			return err
		}
	}
	if err := r.screenshots(root, v); err != nil {
		return err
	}
	if err := r.upload("the bundle", vpath+"/aab", bundle); err != nil {
		return err
	}
	if !r.review {
		fmt.Printf("RuStore's draft %d has the page and the bundle; a first write stops here, so look at it in RuStore Console: the next release (write = true) sends its own draft to moderation\n", v)
		return nil
	}
	commit := vpath + "/commit"
	if r.cfg.UpdatePriority > 0 {
		commit += "?priorityUpdate=" + strconv.Itoa(r.cfg.UpdatePriority)
	}
	if _, err := r.call("moderation", "POST", commit, nil, ""); err != nil {
		return err
	}
	fmt.Printf("RuStore has version %d for moderation; once it passes: %s.\n", v, map[string]string{
		"manual": fmt.Sprintf("it waits for the release step (stores rustore -release -version-code %d)", code), "at-once": "it goes on sale",
		"staged": fmt.Sprintf("it goes to %v%% of users", r.cfg.Percent),
	}[r.cfg.Release])
	return nil
}

// rustoreDraft is the new version's draft: the ru-RU page's texts, its TV
// texts (tv_*.txt beside them, else the same texts), the notes for the
// moderator (moderator_notes.txt, if any) and apps/stores.toml's release mode.
func rustoreDraft(root string, code int64, cfg storeConfig) ([]byte, error) {
	page, err := androidPage(root, "ru-RU")
	if err != nil {
		return nil, err
	}
	notes, err := releaseNote(root, "ru-RU", code)
	if err != nil {
		return nil, err
	}
	if notes == "" {
		return nil, fmt.Errorf("no ru-RU changelogs/%d.txt: RuStore's \"What's new\"", code)
	}
	d := map[string]any{
		"appName":          page.Title,
		"shortDescription": page.Short,
		"fullDescription":  plainText(page.Full),
		"whatsNew":         notes,
		// The bundle is also the Android TV app, and RuStore asks a TV
		// version for its TV texts.
		"shortDescriptionTv": page.Short,
		"fullDescriptionTv":  plainText(page.Full),
		"whatsNewTv":         notes,
		"publishType":        map[string]string{"manual": "MANUAL", "at-once": "INSTANTLY", "staged": "INSTANTLY"}[cfg.Release],
	}
	dir := filepath.Join(root, storeTexts, "ru-RU")
	for _, f := range []struct{ file, field string }{
		{"tv_short_description.txt", "shortDescriptionTv"}, {"tv_full_description.txt", "fullDescriptionTv"},
		{"moderator_notes.txt", "moderInfo"},
	} {
		if p := filepath.Join(dir, f.file); exists(p) {
			v, err := text(p)
			if err != nil {
				return nil, err
			}
			d[f.field] = plainText(v)
		}
	}
	if cfg.Release == "staged" {
		d["partialValue"] = cfg.Percent
	}
	return json.Marshal(d)
}

// plan prints what a run would change against the version on sale, which a
// new draft starts from, and writes nothing.
func (r *rustore) plan(root, bundle string) error {
	if bundle != "" {
		if _, err := os.Stat(bundle); err != nil {
			return err
		}
	}
	_, code, err := version(root)
	if err != nil {
		return err
	}
	raw, err := rustoreDraft(root, code, r.cfg)
	if err != nil {
		return err
	}
	var want map[string]any
	_ = json.Unmarshal(raw, &want)
	list, err := r.versions()
	if err != nil {
		return err
	}
	var v int64
	for _, c := range list {
		if c.TestingType == "" && (c.VersionStatus == "ACTIVE" || c.VersionStatus == "PARTIAL_ACTIVE") {
			v = c.VersionID
			break
		}
	}
	if v == 0 {
		return errors.New("the versions: no release version on sale in RuStore's list; the API works only once one is")
	}
	detail, err := r.call("the version on sale", "GET", fmt.Sprintf("/public/v2/application/%s/version/%d", r.pkg, v), nil, "")
	if err != nil {
		return err
	}
	var have map[string]any
	if err := json.Unmarshal(detail, &have); err != nil {
		return fmt.Errorf("the version on sale: %w", err)
	}
	for _, f := range []string{"appName", "shortDescription", "fullDescription", "shortDescriptionTv", "fullDescriptionTv", "moderInfo"} {
		w, ok := want[f]
		if !ok {
			continue
		}
		if h, _ := have[f].(string); h != w {
			fmt.Printf("RuStore: %s changes (%d → %d characters)\n", f, chars(h), chars(fmt.Sprint(w)))
		}
	}
	fmt.Printf("RuStore: \"What's new\" is version %d's notes; release: %s\n", code, r.cfg.Release)
	shots, err := r.call("the screenshots", "GET", fmt.Sprintf("/public/v2/application/%s/version/%d/image/screenshot?size=100&page=0", r.pkg, v), nil, "")
	if err != nil {
		return err
	}
	var on struct {
		Content []struct {
			Type string `json:"type"`
		} `json:"content"`
	}
	_ = json.Unmarshal(shots, &on)
	count := map[string]int{}
	for _, c := range on.Content {
		count[c.Type]++
	}
	for _, k := range rustoreShots {
		if n := len(androidImages(root, "ru-RU", k.kind)); n > 0 {
			fmt.Printf("RuStore: %s: %d on sale, %d from the page would replace them\n", k.typ, count[k.typ], min(n, 10))
		} else {
			fmt.Printf("RuStore: %s: %d on sale, kept (the page has none)\n", k.typ, count[k.typ])
		}
	}
	if bundle != "" {
		fmt.Printf("would upload %s and send the draft to moderation\n", filepath.Base(bundle))
	}
	fmt.Println("dry run: nothing was written to RuStore")
	return nil
}

// versionID reads the draft's id, which RuStore's pages give both bare and as body.versionId.
func versionID(raw json.RawMessage) (int64, error) {
	var n int64
	if json.Unmarshal(raw, &n) == nil && n > 0 {
		return n, nil
	}
	var o struct {
		VersionID int64 `json:"versionId"`
	}
	if json.Unmarshal(raw, &o) == nil && o.VersionID > 0 {
		return o.VersionID, nil
	}
	return 0, fmt.Errorf("no version id in RuStore's answer: %s", raw)
}

// screenshots replaces, for each device type the ru-RU page has pictures
// of, the draft's screenshots of that type, which RuStore copied from the
// version on sale; a type the page has none of keeps what RuStore copied.
// RuStore refuses "screenshots of different orientations"; its own list
// example holds a portrait phone and a landscape tablet screenshot in one
// version, so the tool reads the rule per device type and sends each type in
// the orientation of its first picture.
func (r *rustore) screenshots(root string, v int64) error {
	base := fmt.Sprintf("/public/v2/application/%s/version/%d/image/screenshot", r.pkg, v)
	send := map[string][]string{}
	for _, k := range rustoreShots {
		if files := androidImages(root, "ru-RU", k.kind); len(files) > 0 {
			send[k.typ] = files
		}
	}
	for round := 0; ; round++ {
		if round == 10 {
			return errors.New("the screenshots: RuStore still lists the old ones after deleting them")
		}
		raw, err := r.call("the screenshots", "GET", base+"?size=100&page=0", nil, "")
		if err != nil {
			return err
		}
		var list struct {
			Content []struct {
				ID   int64  `json:"id"`
				Type string `json:"type"`
			} `json:"content"`
		}
		if err := json.Unmarshal(raw, &list); err != nil {
			return fmt.Errorf("the screenshots: %w", err)
		}
		deleted := 0
		for _, s := range list.Content {
			if _, ok := send[s.Type]; !ok {
				continue
			}
			if _, err := r.call("a screenshot", "DELETE", fmt.Sprintf("%s/%d", base, s.ID), nil, ""); err != nil {
				return err
			}
			deleted++
		}
		if deleted == 0 {
			break
		}
	}
	n := 0
	var left []string
	for _, k := range rustoreShots {
		orientation, ordinal := "", 0
		for _, f := range send[k.typ] {
			if ordinal > 9 {
				break
			}
			w, h, err := imageSize(f)
			if err != nil {
				return err
			}
			o := "PORTRAIT"
			if w > h {
				o = "LANDSCAPE"
			}
			if orientation == "" {
				orientation = o
			}
			if o != orientation {
				left = append(left, rel(root, f))
				continue
			}
			if err := r.upload(rel(root, f), base+"/"+o+"/"+strconv.Itoa(ordinal)+"/"+k.typ, f); err != nil {
				return err
			}
			ordinal++
			n++
		}
	}
	if len(left) > 0 {
		fmt.Printf("RuStore takes one orientation for each device type; not sent: %s\n", strings.Join(left, ", "))
	}
	fmt.Printf("RuStore's draft: %d screenshots\n", n)
	return nil
}

// upload sends a file as the form field "file".
func (r *rustore) upload(what, path, file string) error {
	f, err := os.Open(file)
	if err != nil {
		return err
	}
	defer func() { _ = f.Close() }()
	var buf bytes.Buffer
	w := multipart.NewWriter(&buf)
	part, err := w.CreateFormFile("file", filepath.Base(file))
	if err != nil {
		return err
	}
	if _, err := io.Copy(part, f); err != nil {
		return err
	}
	if err := w.Close(); err != nil {
		return err
	}
	_, err = r.call(what, "POST", path, buf.Bytes(), w.FormDataContentType())
	return err
}
