// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

// AppGallery: a package and the store page through AppGallery Connect's
// Publishing API, in API client mode (developer.huawei.com, "AppGallery
// Connect API", Publishing API).
//
// It finds the app by its package name, binds each locale's icon and phone
// screenshots and sets its name, descriptions (plain text) and "What's new",
// uploads the package (the Android app's bundle, or the HarmonyOS app's
// signed .app from the maintainer's Mac) and submits the version for review,
// released as soon as it passes. AppGallery parses a package for a few
// minutes; the submission is tried again while it says so.
//
// The API client comes from the environment (APPGALLERY_CLIENT_ID and
// APPGALLERY_CLIENT_SECRET) or, on the Mac, from -credentials, a JSON file
// with client_id and client_secret.

import (
	"encoding/json"
	"errors"
	"flag"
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
	check := fs.Bool("check", false, "only get a token and find the app: the API client works")
	pkg := fs.String("package", "tools.cbb", "the package name: tools.cbb for Android, tools.cbb.ark for HarmonyOS")
	creds := fs.String("credentials", "", "a JSON file with client_id and client_secret, instead of the environment")
	listing := fs.Bool("listing", true, "send the store page: texts, icon and screenshots of the Android pages (tools.cbb only)")
	submit := fs.Bool("submit", true, "submit the version for review")
	root := fs.String("root", ".", "the repository, with the store pages")
	skip := fs.String("skip", "", "stores this run leaves out, comma-separated")
	if err := parse(fs, args); err != nil {
		return err
	}
	store := "appgallery"
	if *pkg != "tools.cbb" {
		// The repository's store pages are the Android app's: another
		// package gets its package and its release notes, never them.
		store = "harmony"
		asked := false
		fs.Visit(func(f *flag.Flag) { asked = asked || f.Name == "listing" })
		if asked && *listing {
			return usageError("-listing sends the Android app's store page; " + *pkg + " keeps its page in AppGallery Connect")
		}
		*listing = false
	}
	if out, err := leftOut(*root, store, *skip); out || err != nil {
		return err
	}
	if *check != (fs.NArg() == 0) || fs.NArg() > 1 {
		return usageError("appgallery takes one package, or -check")
	}
	id, secret, err := galleryCredentials(*creds)
	if err != nil {
		return err
	}
	g := &gallery{clientID: id}
	if err := g.auth(secret); err != nil {
		return fmt.Errorf("the token: %w", err)
	}
	app, err := g.appID(*pkg)
	if err != nil {
		return err
	}
	if *check {
		fmt.Printf("AppGallery takes the API client: %s is the app %s.\n", *pkg, app)
		return nil
	}
	return g.publish(*root, app, fs.Arg(0), *listing, *submit)
}

func galleryCredentials(file string) (string, string, error) {
	if file == "" {
		id, err := env("APPGALLERY_CLIENT_ID")
		if err != nil {
			return "", "", err
		}
		secret, err := env("APPGALLERY_CLIENT_SECRET")
		return id, secret, err
	}
	b, err := os.ReadFile(file)
	if err != nil {
		return "", "", err
	}
	var c struct {
		ID     string `json:"client_id"`
		Secret string `json:"client_secret"`
	}
	if err := json.Unmarshal(b, &c); err != nil || c.ID == "" || c.Secret == "" {
		return "", "", fmt.Errorf("%s has no client_id and client_secret", file)
	}
	return c.ID, c.Secret, nil
}

type gallery struct {
	clientID, token string
}

// galleryRet is the result every answer carries.
type galleryRet struct {
	Ret struct {
		Code int64  `json:"code"`
		Msg  string `json:"msg"`
	} `json:"ret"`
}

func (g *gallery) auth(secret string) error {
	var t struct {
		AccessToken string `json:"access_token"`
		galleryRet
	}
	err := sendJSON("POST", galleryAPI+"/oauth2/v1/token", map[string]string{
		"grant_type": "client_credentials", "client_id": g.clientID, "client_secret": secret,
	}, nil, &t)
	if err != nil {
		return err
	}
	if t.AccessToken == "" {
		return fmt.Errorf("no access_token: %d %s", t.Ret.Code, t.Ret.Msg)
	}
	g.token = t.AccessToken
	return nil
}

// call makes one request of the Publishing API and decodes its answer into
// out; a ret.code other than 0 is an error, unless anyRet (app-submit's retries).
func (g *gallery) call(what, method, path string, query url.Values, body any, out any, anyRet ...bool) (galleryRet, error) {
	u := galleryAPI + path
	if len(query) > 0 {
		u += "?" + query.Encode()
	}
	var raw json.RawMessage
	err := sendJSON(method, u, body, map[string]string{"client_id": g.clientID, "Authorization": "Bearer " + g.token}, &raw)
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
		return "", fmt.Errorf("AppGallery has %d apps %s for this API client: create it in AppGallery Connect", len(a.AppIDs), pkg)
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

func (g *gallery) publish(root, app, pkgFile string, listing, submit bool) error {
	if _, err := os.Stat(pkgFile); err != nil {
		return err
	}
	_, code, err := version(root)
	if err != nil {
		return err
	}
	locales, err := androidLocales(root)
	if err != nil {
		return err
	}
	// The pictures first: binding them resets the language's texts.
	if listing {
		for _, loc := range locales {
			files := androidImages(root, loc, "icon")
			if len(files) == 0 {
				files = androidImages(root, "en-US", "icon")
			}
			if len(files) == 1 {
				id, err := g.upload(app, files[0])
				if err != nil {
					return err
				}
				if err := g.bind("the icon in "+loc, app, map[string]any{
					"lang": loc, "fileType": galleryIcon,
					"files": []map[string]string{{"fileName": filepath.Base(files[0]), "fileDestUrl": id}},
				}); err != nil {
					return err
				}
			}
			var shots []map[string]string
			for _, f := range androidImages(root, loc, "phoneScreenshots") {
				id, err := g.upload(app, f)
				if err != nil {
					return err
				}
				shots = append(shots, map[string]string{"fileName": filepath.Base(f), "fileDestUrl": id})
			}
			if len(shots) > 0 {
				if err := g.bind("the screenshots in "+loc, app, map[string]any{
					"lang": loc, "fileType": galleryScreenshots, "imgShowType": 0, "files": shots,
				}); err != nil {
					return err
				}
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
	for _, loc := range locales {
		notes, err := releaseNote(root, loc, code)
		if err != nil {
			return err
		}
		info := map[string]string{"lang": loc}
		if notes != "" {
			info["newFeatures"] = notes
		}
		if listing {
			page, err := androidPage(root, loc)
			if err != nil {
				return err
			}
			info["appName"], info["briefInfo"], info["appDesc"] = page.Title, page.Short, plainText(page.Full)
		}
		if len(info) == 1 {
			continue
		}
		if _, err := g.call("the texts in "+loc, "PUT", "/publish/v2/app-language-info", url.Values{"appId": {app}}, info, nil); err != nil {
			return err
		}
	}
	if !submit {
		fmt.Println("AppGallery: not submitted; submit the version in AppGallery Connect")
		return nil
	}
	return g.submit(app)
}

// submit asks for review, again while AppGallery still parses the package.
func (g *gallery) submit(app string) error {
	for try := 1; ; try++ {
		ret, err := g.call("the submission", "POST", "/publish/v2/app-submit", url.Values{"appId": {app}, "releaseType": {"1"}}, nil, nil, true)
		if err != nil {
			return err
		}
		switch {
		case ret.Ret.Code == 0:
			fmt.Println("AppGallery has the version for review; it is released when it passes.")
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

func parsing(r galleryRet) bool {
	m := strings.ToLower(r.Ret.Msg)
	return r.Ret.Code == galleryCompiling || strings.Contains(m, "being compiled") || strings.Contains(m, "being processed")
}
