// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

// AppGallery: a package and the store page through AppGallery Connect's
// Publishing API (developer.huawei.com, "AppGallery Connect API"), signed in
// with a Service Account, which Huawei recommends over API clients.
//
// It finds the app by its package name, binds each language's icon and
// screenshots (the phone's, and for the HarmonyOS app the watch's) and sets
// its name, descriptions (plain text) and "What's new", uploads the package
// (the Android app's bundle, or the HarmonyOS app's signed .app from the
// maintainer's Mac) and, as apps/stores.toml says, submits the version for
// review: "at-once" released when it passes, "staged" released by phase,
// "manual" left for the release step, `-release` (release.go), which submits
// that same version: the Publishing API has no hold after approval and no
// open testing, so the submission is the release to everyone, as Huawei's
// "Releasing an App" describes it. AppGallery parses a package for a few minutes; the
// submission is tried again while it says so. -dry-run reads the app's page
// and prints what would change.
//
// Huawei's reference documents the Service Account on the file upload only;
// `-check` signs in and reads the app, so a first run shows whether the
// publishing methods take it too.
//
// The Service Account's key file (the private.json AppGallery Connect gave)
// comes from $APPGALLERY_SERVICE_ACCOUNT (the file's content) or -key FILE.
//
// The HarmonyOS app (tools.cbb.ark) goes through the HarmonyOS publishing
// API, as Huawei's HarmonyOS developer documentation gives it ("Publishing API
// 指南", doccenter-submission): /publish/v3/app-info, app-language-info,
// app-file-info (each picture list by language and device type: 4 phone, 12
// smart watch), app-package-info with the package's compile status
// (/publish/v3/package/compile/status), and app-submit with a JSON body, whose
// phased release (releasePhase 3) is a 7-day one with no share. The app id
// (/publish/v2/appid-list) and the upload address (/publish/v2/upload-url/for-obs)
// are the same for both apps, as that documentation names them. The Android
// app keeps the AppGallery Connect Publishing API (/publish/v2).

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
	"net/url"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"
)

// galleryAPI is AppGallery Connect's address; the tests point it at their own server.
var galleryAPI = "https://connect-api.cloud.huawei.com/api"

// The file types of app-file-info (Updating App File Information).
const (
	galleryIcon        = 0
	galleryScreenshots = 2
	galleryPackage     = 5
)

// galleryCompiling is the result code of app-submit while AppGallery still
// parses the package ("The package is being compiled. Please try again 3 to 5
// minutes later."); app-submit takes a call every two minutes at most.
const galleryCompiling = 204144727

var gallerySubmitTries, galleryRetryEvery = 10, 2 * time.Minute

func appgalleryCommand(args []string) error {
	fs := flags("appgallery")
	check := fs.Bool("check", false, "only sign in, find the app and read its page: the key works")
	pkg := fs.String("package", "tools.cbb", "the package name: tools.cbb for Android, tools.cbb.ark for HarmonyOS")
	key := fs.String("key", "", "the Service Account's key file, instead of $APPGALLERY_SERVICE_ACCOUNT")
	root := fs.String("root", ".", "the repository, with the store pages")
	dryRun := fs.Bool("dry-run", false, "read the app's page and print what a run would change; write nothing")
	firstWrite := fs.Bool("first-write", false, "write although apps/stores.toml has write = false: the owner's first real run; nothing is submitted for review")
	pagesOnly := fs.Bool("pages", false, "a dry run of the store page alone, without the package: from main, before a tag")
	skip := fs.String("skip", "", "stores this run leaves out, comma-separated")
	release := fs.Bool("release", false, "release to everyone: submit for review the version a release filled in, named by -version-code")
	versionCode := fs.Int64("version-code", 0, "with -release: the package's version code, as AppGallery holds it")
	percent := fs.Float64("percent", 0, "with -release: the share of users, 1 to 100 (100: everyone; less: a phased release), always typed; HarmonyOS: 100")
	phased := fs.Bool("phased", false, "with -release, HarmonyOS only: AppGallery's 7-day phased release")
	if err := parse(fs, args); err != nil {
		return err
	}
	if *release && (fs.NArg() > 0 || *check || *firstWrite || *pagesOnly) {
		return usageError("-release takes no package, -check, -first-write or -pages: it submits the version AppGallery has")
	}
	if *pagesOnly {
		if fs.NArg() > 0 || *check || *firstWrite {
			return usageError("-pages compares the store page alone: no package, -check or -first-write")
		}
		*dryRun = true
	}
	store := "appgallery"
	if *pkg != "tools.cbb" {
		store = "harmony"
	}
	cfg, err := storeSetting(*root, store)
	if err != nil {
		return err
	}
	if *phased && (!*release || store != "harmony") {
		return usageError("-phased goes with -release -package tools.cbb.ark: AppGallery's 7-day phased release of the HarmonyOS app")
	}
	if *release {
		if leftOut(cfg, store, *skip) {
			return nil
		}
		req := releaseRequest{*versionCode, *percent, *dryRun}
		if err := releaseCheck(store, cfg, req); err != nil {
			return err
		}
		readOnlyRun = readOnly(false, *dryRun)
		g, err := newGallery(*key)
		if err != nil {
			return err
		}
		g.harmony, g.phased = store == "harmony", *phased
		app, err := g.appID(*pkg)
		if err != nil {
			return err
		}
		notes, err := reviewerNotes(*root)
		if err != nil {
			return err
		}
		return g.release(app, req, notes)
	}
	readOnlyRun = readOnly(*check, *dryRun)
	if !readOnlyRun && leftOut(cfg, store, *skip) {
		return nil
	}
	if !*pagesOnly && (*check != (fs.NArg() == 0) || fs.NArg() > 1) {
		return usageError("appgallery takes one package, -check or -pages")
	}
	write := false
	if !*check {
		if write, err = mayWrite(cfg, store, *dryRun, *firstWrite); err != nil {
			return err
		}
	}
	g, err := newGallery(*key)
	if err != nil {
		return err
	}
	g.harmony = store == "harmony"
	app, err := g.appID(*pkg)
	if err != nil {
		return err
	}
	if *check {
		if _, err := g.call("the app's page", "GET", g.api("app-info"), url.Values{"appId": {app}}, nil, nil); err != nil {
			return err
		}
		fmt.Printf("AppGallery takes the Service Account: %s is the app %s, and its page reads.\n", *pkg, app)
		return nil
	}
	pages, err := galleryPages(*root, store)
	if err != nil {
		return err
	}
	if !write {
		for _, f := range fallbacks(*root, store) {
			fmt.Println("AppGallery", f)
		}
		return g.plan(app, fs.Arg(0), pages)
	}
	if *firstWrite {
		// The owner looks at the page in AppGallery Connect before any
		// reviewer sees it.
		cfg.Release = "manual"
	}
	return g.publish(*root, app, fs.Arg(0), pages, cfg)
}

// galleryPage is one language of an AppGallery page: its texts, its "What's
// new" and its pictures, by AppGallery's device type.
type galleryPage struct {
	lang              string // AppGallery's code
	name, brief, desc string
	notes             string
	icon              string
	shots             map[int][]string // device type → screenshots
}

// AppGallery's device types (app-file-info's FileInfo in the HarmonyOS
// publishing API): a phone and a smart watch.
const galleryPhone, galleryWatch = 4, 12

// galleryPages reads the pages of the Android app (appgallery: the Android
// pages, by the language table) or of the HarmonyOS app (harmony).
func galleryPages(root, store string) ([]galleryPage, error) {
	_, code, err := version(root)
	if err != nil {
		return nil, err
	}
	var out []galleryPage
	if store == "appgallery" {
		locales, err := androidLocales(root)
		if err != nil {
			return nil, err
		}
		for _, loc := range locales {
			lang, err := byPlay(loc)
			if err != nil {
				return nil, err
			}
			if lang.appgallery == "" {
				notTaken("AppGallery", lang)
				continue
			}
			page, err := androidPage(root, loc)
			if err != nil {
				return nil, err
			}
			notes, err := releaseNote(root, loc, code)
			if err != nil {
				return nil, err
			}
			icon := androidImages(root, loc, "icon")
			if len(icon) == 0 {
				icon = androidImages(root, "en-US", "icon")
			}
			// AppGallery's Android app is a phone app: its API has no
			// tablet or TV device type.
			shots := androidImages(root, loc, "phoneScreenshots")
			if len(shots) == 0 {
				shots = androidImages(root, defaultLanguage[store], "phoneScreenshots") // pictureFallback
			}
			p := galleryPage{lang: lang.appgallery, name: page.Title, brief: page.Short, desc: plainText(page.Full), notes: notes,
				shots: map[int][]string{galleryPhone: shots}}
			if len(icon) == 1 {
				p.icon = icon[0]
			}
			out = append(out, p)
		}
		return out, nil
	}
	codes, err := harmonyCodes(root)
	if err != nil {
		return nil, err
	}
	if len(codes) == 0 {
		return nil, fmt.Errorf("no HarmonyOS page under %s", harmonyPages)
	}
	for _, c := range codes {
		page, err := harmonyPage(root, c)
		if err != nil {
			return nil, err
		}
		lang, _ := byAppGallery(c)
		notes, err := releaseNote(root, lang.play, code)
		if err != nil {
			return nil, err
		}
		pics := func(kind string) []string {
			if f := harmonyImages(root, c, kind); len(f) > 0 {
				return f
			}
			return harmonyImages(root, defaultLanguage[store], kind) // pictureFallback
		}
		p := galleryPage{lang: c, name: page.Title, brief: page.Short, desc: plainText(page.Full), notes: notes,
			shots: map[int][]string{galleryPhone: pics("phoneScreenshots"), galleryWatch: pics("watchScreenshots")}}
		if icon := pics("icon"); len(icon) == 1 {
			p.icon = icon[0]
		}
		out = append(out, p)
	}
	return out, nil
}

// galleryKey is the Service Account's key file, as AppGallery Connect gives it.
type galleryKey struct {
	KeyID      string `json:"key_id"`
	PrivateKey string `json:"private_key"`
	SubAccount string `json:"sub_account"`
}

type gallery struct {
	token string
	// harmony: the HarmonyOS app, through the HarmonyOS publishing API (v3);
	// phased: its release step by the 7-day phased release.
	harmony, phased bool
}

// api is the path of a Publishing API method for the app: the HarmonyOS
// app's /publish/v3, the Android app's /publish/v2.
func (g *gallery) api(method string) string {
	if g.harmony {
		return "/publish/v3/" + method
	}
	return "/publish/v2/" + method
}

// galleryAudience is the JWT's aud, as Huawei's "Getting Started" sets it.
const galleryAudience = "https://oauth-login.cloud.huawei.com/oauth2/v3/token"

// newGallery signs a Service Account token: a JWT signed with the key's
// private key by PS256, for an hour, sent as the bearer token as it is.
func newGallery(file string) (*gallery, error) {
	var raw []byte
	if file != "" {
		b, err := os.ReadFile(file)
		if err != nil {
			return nil, err
		}
		raw = b
	} else {
		v, err := env("APPGALLERY_SERVICE_ACCOUNT")
		if err != nil {
			return nil, err
		}
		raw = []byte(v)
	}
	var k galleryKey
	if err := json.Unmarshal(raw, &k); err != nil || k.KeyID == "" || k.PrivateKey == "" || k.SubAccount == "" {
		return nil, errors.New("not an AppGallery Service Account key: key_id, private_key or sub_account missing")
	}
	block, _ := pem.Decode([]byte(k.PrivateKey))
	if block == nil {
		return nil, errors.New("the Service Account's private_key is not PEM")
	}
	parsed, err := x509.ParsePKCS8PrivateKey(block.Bytes)
	if err != nil {
		return nil, fmt.Errorf("the Service Account's private_key: %w", err)
	}
	priv, ok := parsed.(*rsa.PrivateKey)
	if !ok {
		return nil, errors.New("the Service Account's private_key is not RSA")
	}
	now := time.Now().Unix()
	enc := func(v any) string {
		b, _ := json.Marshal(v)
		return base64.RawURLEncoding.EncodeToString(b)
	}
	unsigned := enc(map[string]string{"kid": k.KeyID, "typ": "JWT", "alg": "PS256"}) + "." +
		enc(map[string]any{"aud": galleryAudience, "iss": k.SubAccount, "iat": now, "exp": now + 3600})
	sum := sha256.Sum256([]byte(unsigned))
	sig, err := rsa.SignPSS(rand.Reader, priv, crypto.SHA256, sum[:], &rsa.PSSOptions{SaltLength: rsa.PSSSaltLengthEqualsHash})
	if err != nil {
		return nil, err
	}
	return &gallery{token: unsigned + "." + base64.RawURLEncoding.EncodeToString(sig)}, nil
}

// galleryRet is the result every answer carries.
type galleryRet struct {
	Ret struct {
		Code int64  `json:"code"`
		Msg  string `json:"msg"`
	} `json:"ret"`
}

// call makes one request of the Publishing API and decodes its answer into
// out; a ret.code other than 0 is an error, unless anyRet (app-submit's retries).
func (g *gallery) call(what, method, path string, query url.Values, body any, out any, anyRet ...bool) (galleryRet, error) {
	u := galleryAPI + path
	if len(query) > 0 {
		u += "?" + query.Encode()
	}
	var raw json.RawMessage
	err := sendJSON(method, u, body, map[string]string{"Authorization": "Bearer " + g.token}, &raw)
	var ret galleryRet
	if err == nil {
		if err = json.Unmarshal(raw, &ret); err == nil && out != nil {
			err = json.Unmarshal(raw, out)
		}
	}
	if err == nil && ret.Ret.Code != 0 && len(anyRet) == 0 {
		err = fmt.Errorf("%d %s", ret.Ret.Code, ret.Ret.Msg)
	}
	if err != nil {
		return ret, fmt.Errorf("%s: AppGallery refused: %w", what, err)
	}
	return ret, nil
}

// appID finds the app by its package name: AppGallery Connect made it first.
func (g *gallery) appID(pkg string) (string, error) {
	var a struct {
		AppIDs []struct {
			Value string `json:"value"`
		} `json:"appids"`
	}
	if _, err := g.call("the app's id", "GET", "/publish/v2/appid-list", url.Values{"packageName": {pkg}}, nil, &a); err != nil {
		return "", err
	}
	if len(a.AppIDs) != 1 || a.AppIDs[0].Value == "" {
		return "", fmt.Errorf("AppGallery has %d apps %s that this Service Account reaches: create it in AppGallery Connect, or give the account the app", len(a.AppIDs), pkg)
	}
	return a.AppIDs[0].Value, nil
}

// upload puts a file on Huawei's file server and returns its object id.
func (g *gallery) upload(app, file string) (string, error) {
	data, err := os.ReadFile(file)
	if err != nil {
		return "", err
	}
	sum, _ := fileSHA256(file)
	var u struct {
		URLInfo struct {
			ObjectID string            `json:"objectId"`
			URL      string            `json:"url"`
			Method   string            `json:"method"`
			Headers  map[string]string `json:"headers"`
		} `json:"urlInfo"`
	}
	q := url.Values{
		"appId": {app}, "fileName": {filepath.Base(file)}, "contentLength": {strconv.Itoa(len(data))},
		"sha256": {sum}, "chineseMainlandFlag": {"0"},
	}
	if _, err := g.call("the upload address of "+filepath.Base(file), "GET", "/publish/v2/upload-url/for-obs", q, nil, &u); err != nil {
		return "", err
	}
	if u.URLInfo.URL == "" || u.URLInfo.ObjectID == "" {
		return "", fmt.Errorf("the upload address of %s: no url or objectId in the answer", filepath.Base(file))
	}
	method := u.URLInfo.Method
	if method == "" {
		method = "PUT"
	}
	h := u.URLInfo.Headers
	if h == nil {
		h = map[string]string{}
	}
	if _, ok := h["Content-Type"]; !ok {
		h["Content-Type"] = "application/octet-stream"
	}
	if _, err := send(method, u.URLInfo.URL, data, h); err != nil {
		return "", fmt.Errorf("uploading %s: %w", filepath.Base(file), err)
	}
	return u.URLInfo.ObjectID, nil
}

// bind writes uploaded files into the version being prepared.
func (g *gallery) bind(what, app string, info map[string]any) error {
	_, err := g.call(what, "PUT", "/publish/v2/app-file-info", url.Values{"appId": {app}}, info, nil)
	return err
}

func (g *gallery) publish(root, app, pkgFile string, pages []galleryPage, cfg storeConfig) error {
	if _, err := os.Stat(pkgFile); err != nil {
		return err
	}
	if g.harmony {
		if err := g.harmonyFiles(app, pkgFile, pages); err != nil {
			return err
		}
		return g.finish(root, app, pages, cfg)
	}
	// The pictures first: binding them resets the language's texts.
	for _, p := range pages {
		if p.icon != "" {
			id, err := g.upload(app, p.icon)
			if err != nil {
				return err
			}
			if err := g.bind("the icon in "+p.lang, app, map[string]any{
				"lang": p.lang, "fileType": galleryIcon,
				"files": []map[string]string{{"fileName": filepath.Base(p.icon), "fileDestUrl": id}},
			}); err != nil {
				return err
			}
		}
		for _, device := range []int{galleryPhone, galleryWatch} {
			var shots []map[string]string
			for _, f := range p.shots[device] {
				id, err := g.upload(app, f)
				if err != nil {
					return err
				}
				shots = append(shots, map[string]string{"fileName": filepath.Base(f), "fileDestUrl": id})
			}
			if len(shots) == 0 {
				continue
			}
			info := map[string]any{"lang": p.lang, "fileType": galleryScreenshots, "imgShowType": 0, "files": shots}
			if len(p.shots[galleryWatch]) > 0 {
				info["deviceType"] = device // an app of several device types names each
			}
			if err := g.bind(fmt.Sprintf("the screenshots (device type %d) in %s", device, p.lang), app, info); err != nil {
				return err
			}
		}
	}
	id, err := g.upload(app, pkgFile)
	if err != nil {
		return err
	}
	if err := g.bind("the package", app, map[string]any{
		"fileType": galleryPackage,
		"files":    []map[string]string{{"fileName": filepath.Base(pkgFile), "fileDestUrl": id}},
	}); err != nil {
		return err
	}
	fmt.Printf("AppGallery's app %s: %s\n", app, filepath.Base(pkgFile))
	return g.finish(root, app, pages, cfg)
}

// harmonyFiles binds the HarmonyOS app's pictures, each list by language
// and device type, and its package, once AppGallery has compiled it.
func (g *gallery) harmonyFiles(app, pkgFile string, pages []galleryPage) error {
	type fileInfo struct {
		DeviceType   int      `json:"deviceType"`
		ObjectIDList []string `json:"objectIdList"`
		ShowType     *int     `json:"showType,omitempty"`
	}
	type langFiles struct {
		Lang         string     `json:"lang"`
		FileInfoList []fileInfo `json:"fileInfoList"`
	}
	portrait := 0
	var icons, shots []langFiles
	for _, p := range pages {
		if p.icon != "" {
			id, err := g.upload(app, p.icon)
			if err != nil {
				return err
			}
			icons = append(icons, langFiles{p.lang, []fileInfo{{DeviceType: galleryPhone, ObjectIDList: []string{id}}}})
		}
		var list []fileInfo
		for _, device := range []int{galleryPhone, galleryWatch} {
			var ids []string
			for _, f := range p.shots[device] {
				id, err := g.upload(app, f)
				if err != nil {
					return err
				}
				ids = append(ids, id)
			}
			if len(ids) > 0 {
				list = append(list, fileInfo{DeviceType: device, ObjectIDList: ids, ShowType: &portrait})
			}
		}
		if len(list) > 0 {
			shots = append(shots, langFiles{p.lang, list})
		}
	}
	if len(icons)+len(shots) > 0 {
		info := map[string]any{}
		if len(icons) > 0 {
			info["appIconList"] = icons
		}
		if len(shots) > 0 {
			info["screenShotList"] = shots
		}
		if _, err := g.call("the icons and screenshots", "PUT", g.api("app-file-info"), url.Values{"appId": {app}}, info, nil); err != nil {
			return err
		}
	}
	id, err := g.upload(app, pkgFile)
	if err != nil {
		return err
	}
	var pkg struct {
		PackageID string `json:"packageId"`
	}
	if _, err := g.call("the package", "PUT", g.api("app-package-info"), url.Values{"appId": {app}},
		map[string]string{"fileName": filepath.Base(pkgFile), "objectId": id}, &pkg); err != nil {
		return err
	}
	if pkg.PackageID == "" {
		return errors.New("the package: AppGallery gave no packageId")
	}
	fmt.Printf("AppGallery's HarmonyOS app %s: %s\n", app, filepath.Base(pkgFile))
	return g.compiled(app, pkg.PackageID)
}

// compiled waits while AppGallery compiles the HarmonyOS package (successStatus
// 0 normal, 1 parsing, 2 failed).
func (g *gallery) compiled(app, pkgID string) error {
	for try := 1; ; try++ {
		var st struct {
			PkgStateList []struct {
				PkgID         string `json:"pkgId"`
				SuccessStatus int    `json:"successStatus"`
			} `json:"pkgStateList"`
		}
		if _, err := g.call("the package's compile status", "GET", g.api("package/compile/status"), url.Values{"appId": {app}, "pkgIds": {pkgID}}, nil, &st); err != nil {
			return err
		}
		status := -1
		for _, s := range st.PkgStateList {
			if s.PkgID == pkgID {
				status = s.SuccessStatus
			}
		}
		switch {
		case status == 0:
			return nil
		case status == 2:
			return fmt.Errorf("the package: AppGallery could not compile package %s; it cannot be released", pkgID)
		case status != 1:
			return fmt.Errorf("the package's compile status: AppGallery does not list package %s", pkgID)
		case try >= gallerySubmitTries:
			return errors.New("the package: AppGallery still compiles it; once it has, submit the version in AppGallery Connect")
		}
		fmt.Printf("AppGallery still compiles the package; looking again in %s\n", galleryRetryEvery)
		sleep(galleryRetryEvery)
	}
}

// finish sets every language's texts and, as the release mode says,
// submits the version.
func (g *gallery) finish(root, app string, pages []galleryPage, cfg storeConfig) error {
	for _, p := range pages {
		info := map[string]string{"lang": p.lang, "appName": p.name, "briefInfo": p.brief, "appDesc": p.desc}
		if p.notes != "" {
			info["newFeatures"] = p.notes
		}
		if _, err := g.call("the texts in "+p.lang, "PUT", g.api("app-language-info"), url.Values{"appId": {app}}, info, nil); err != nil {
			return err
		}
	}
	if cfg.Release == "manual" {
		fmt.Println("AppGallery: everything is bound and nothing submitted (release = manual, or the owner's first write): the release step submits it (stores appgallery -release)")
		return nil
	}
	notes, err := reviewerNotes(root)
	if err != nil {
		return err
	}
	return g.submit(app, cfg, notes)
}

// reviewerNotes is the note for AppGallery's reviewers (10 to 300
// characters), if the pages have one.
func reviewerNotes(root string) (string, error) {
	p := filepath.Join(root, storeTexts, "en-US", "reviewer_notes.txt")
	if !exists(p) {
		return "", nil
	}
	return text(p)
}

// plan prints what a run would change on the app's page, and writes nothing.
func (g *gallery) plan(app, pkgFile string, pages []galleryPage) error {
	if pkgFile != "" {
		if _, err := os.Stat(pkgFile); err != nil {
			return err
		}
	}
	var info struct {
		Languages []struct {
			Lang        string `json:"lang"`
			AppName     string `json:"appName"`
			AppDesc     string `json:"appDesc"`
			BriefInfo   string `json:"briefInfo"`
			NewFeatures string `json:"newFeatures"`
			IntroPic    string `json:"introPic"`
		} `json:"languages"`
	}
	if _, err := g.call("the app's page", "GET", g.api("app-info"), url.Values{"appId": {app}}, nil, &info); err != nil {
		return err
	}
	have := map[string]int{}
	for i, l := range info.Languages {
		have[l.Lang] = i
	}
	for _, p := range pages {
		i, ok := have[p.lang]
		if !ok {
			fmt.Printf("AppGallery %s: a new language\n", p.lang)
			continue
		}
		l := info.Languages[i]
		for _, f := range []struct{ name, have, want string }{
			{"name", l.AppName, p.name}, {"brief introduction", l.BriefInfo, p.brief},
			{"introduction", l.AppDesc, p.desc}, {"\"What's new\"", l.NewFeatures, p.notes},
		} {
			if f.have != f.want {
				fmt.Printf("AppGallery %s: the %s changes (%d → %d characters)\n", p.lang, f.name, chars(f.have), chars(f.want))
			}
		}
		n := 0
		if l.IntroPic != "" {
			n = len(strings.Split(l.IntroPic, ","))
		}
		fmt.Printf("AppGallery %s: %d screenshots there, %d from the page would replace them\n", p.lang, n, len(p.shots[galleryPhone])+len(p.shots[galleryWatch]))
	}
	if pkgFile != "" {
		fmt.Printf("would upload %s and bind it\n", filepath.Base(pkgFile))
	}
	fmt.Println("dry run: nothing was written to AppGallery")
	return nil
}

// release submits the version a release filled in, once AppGallery's draft
// holds the package of the version code: to everyone, or by phase to a share.
func (g *gallery) release(app string, req releaseRequest, remark string) error {
	var info struct {
		AppInfo struct {
			VersionCode  int64  `json:"versionCode"`
			VersionNum   string `json:"versionNumber"`
			ReleaseState int    `json:"releaseState"`
		} `json:"appInfo"`
	}
	if _, err := g.call("the app's page", "GET", g.api("app-info"), url.Values{"appId": {app}}, nil, &info); err != nil {
		return err
	}
	if info.AppInfo.VersionCode != req.code {
		return fmt.Errorf("AppGallery's version being prepared holds version code %d (%s), not %d", info.AppInfo.VersionCode, info.AppInfo.VersionNum, req.code)
	}
	cfg := storeConfig{Release: "at-once"}
	switch {
	case g.phased:
		cfg = storeConfig{Release: "staged"}
	case req.percent < 100:
		cfg = storeConfig{Release: "staged", Percent: req.percent}
	}
	if req.dryRun {
		how := fmt.Sprintf("released to %v%% of users when it passes", req.percent)
		if g.phased {
			how = "released by AppGallery's 7-day phased release when it passes"
		}
		fmt.Printf("would submit AppGallery's version %s (version code %d) for review, %s\n", info.AppInfo.VersionNum, req.code, how)
		fmt.Println("dry run: nothing was written to AppGallery")
		return nil
	}
	return g.submit(app, cfg, remark)
}

// submit asks for review, again while AppGallery still parses the package.
func (g *gallery) submit(app string, cfg storeConfig, remark string) error {
	if g.harmony {
		return g.submitHarmony(app, cfg, remark)
	}
	q := url.Values{"appId": {app}, "releaseType": {"1"}}
	if remark != "" {
		q.Set("remark", remark)
	}
	var body any
	if cfg.Release == "staged" {
		now := time.Now().UTC()
		q.Set("releaseType", "3")
		body = map[string]string{
			"phasedReleaseStartTime":   now.Format("2006-01-02T15:04:05-0700"),
			"phasedReleaseEndTime":     now.AddDate(0, 0, 7).Format("2006-01-02T15:04:05-0700"),
			"phasedReleasePercent":     strconv.FormatFloat(cfg.Percent, 'f', 2, 64),
			"phasedReleaseDescription": "Staged release",
		}
	}
	for try := 1; ; try++ {
		ret, err := g.call("the submission", "POST", "/publish/v2/app-submit", q, body, nil, true)
		if err != nil {
			return err
		}
		switch {
		case ret.Ret.Code == 0:
			fmt.Printf("AppGallery has the version for review; once it passes: %s.\n", map[string]string{
				"at-once": "it is released", "staged": fmt.Sprintf("it goes to %v%% of users", cfg.Percent),
			}[cfg.Release])
			return nil
		case !parsing(ret):
			return fmt.Errorf("the submission: AppGallery refused: %d %s", ret.Ret.Code, ret.Ret.Msg)
		case try >= gallerySubmitTries:
			return errors.New("the submission: AppGallery still parses the package; the package is bound, submit the version in AppGallery Connect")
		}
		fmt.Printf("AppGallery still parses the package (%s); trying again in %s\n", ret.Ret.Msg, galleryRetryEvery)
		sleep(galleryRetryEvery)
	}
}

// submitHarmony submits the HarmonyOS app's version: the body carries the
// release type (1, the whole network) and the phase (0, or 3: the 7-day
// phased release, which takes no share).
func (g *gallery) submitHarmony(app string, cfg storeConfig, remark string) error {
	body := map[string]any{"releaseType": 1, "releasePhase": 0}
	if remark != "" {
		body["remark"] = remark
	}
	if cfg.Release == "staged" {
		body["releasePhase"] = 3
		body["phasedReleaseDescription"] = "Staged release"
	}
	if _, err := g.call("the submission", "POST", g.api("app-submit"), url.Values{"appId": {app}}, body, nil); err != nil {
		return err
	}
	fmt.Printf("AppGallery has the HarmonyOS version for review; once it passes: %s.\n", map[string]string{
		"at-once": "it is released", "staged": "AppGallery's 7-day phased release",
	}[cfg.Release])
	return nil
}

func parsing(r galleryRet) bool {
	m := strings.ToLower(r.Ret.Msg)
	return r.Ret.Code == galleryCompiling || strings.Contains(m, "being compiled") || strings.Contains(m, "being processed")
}
