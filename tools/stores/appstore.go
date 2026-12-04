// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

// The App Store: the release's version through the App Store Connect API
// (developer.apple.com/documentation/appstoreconnectapi).
//
// The release workflow sent the build to TestFlight already
// (apps/ios/testflight.sh). This waits until Apple has processed that build,
// takes the App Store version of the release (the one being prepared, renamed,
// or a new one), writes every locale's texts of the App Store pages and the
// "What's new" of the Android pages' release notes (none on the first version,
// which Apple refuses), puts the screenshots through the App Asset Library
// (each file once, by its SHA-256, then a placement per locale and kind of
// device, in order), chooses the build and, with -submit, sends the version to
// App Review. A kind of device the pages have no screenshots for keeps what
// App Store Connect has. With release = "manual" the approved version waits
// ("Manually release this version") for the release step, `-release`
// (release.go), which releases that same version and build; "at-once" and
// "staged" (Apple's 7-day phased release) are released by Apple when
// approved.
//
// The key comes from the environment: ASC_KEY (the .p8 text), ASC_KEY_ID and
// ASC_ISSUER_ID, of a team key with the App Manager role.

import (
	"crypto/ecdsa"
	"crypto/rand"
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
	"sort"
	"strings"
	"time"
)

// ascAPI is App Store Connect's address; the tests point it at their own server.
var ascAPI = "https://api.appstoreconnect.apple.com"

// How long to wait for Apple to process a build and the screenshots.
var (
	ascBuildTries, ascBuildEvery = 60, 30 * time.Second
	ascImageTries, ascImageEvery = 40, 15 * time.Second
)

// A version in one of these states can still be changed.
var ascEditable = map[string]bool{
	"PREPARE_FOR_SUBMISSION": true, "DEVELOPER_REJECTED": true, "REJECTED": true,
	"METADATA_REJECTED": true, "INVALID_BINARY": true,
}

// A version in one of these states is or was on the App Store.
var ascReleased = map[string]bool{
	"READY_FOR_SALE": true, "READY_FOR_DISTRIBUTION": true, "PROCESSING_FOR_DISTRIBUTION": true,
	"REPLACED_WITH_NEW_VERSION": true, "REMOVED_FROM_SALE": true, "DEVELOPER_REMOVED_FROM_SALE": true,
}

func appstoreCommand(args []string) error {
	fs := flags("appstore")
	check := fs.Bool("check", false, "only find the app: the key works")
	bundleID := fs.String("bundle-id", "tools.cbb", "the app's bundle id")
	ver := fs.String("version", "", "the release's version, X.Y.Z")
	build := fs.String("build", "", "the build number TestFlight got")
	submit := fs.Bool("submit", false, "send the version to App Review")
	root := fs.String("root", ".", "the repository, with the store pages")
	dryRun := fs.Bool("dry-run", false, "read App Store Connect and print what a run would change; write nothing")
	firstWrite := fs.Bool("first-write", false, "write although apps/stores.toml has write = false: the owner's first real run; never with -submit")
	pages := fs.Bool("pages", false, "a dry run of the store page alone, without a build: from main, before a tag")
	skip := fs.String("skip", "", "stores this run leaves out, comma-separated")
	release := fs.Bool("release", false, "release to everyone: release the approved version of -version-code, which waits for its developer")
	versionCode := fs.Int64("version-code", 0, "with -release: the release's version code (X*10000+Y*100+Z)")
	percent := fs.Float64("percent", 0, "with -release: 100 (the App Store releases to everyone, or by -phased), always typed")
	phasedRelease := fs.Bool("phased", false, "with -release: Apple's 7-day phased release")
	if err := parse(fs, args); err != nil {
		return err
	}
	cfg, err := storeSetting(*root, "appstore")
	if err != nil {
		return err
	}
	if *phasedRelease && !*release {
		return usageError("-phased goes with -release")
	}
	if *release {
		if *check || *firstWrite || *submit || *pages || *ver != "" || *build != "" || fs.NArg() > 0 {
			return usageError("-release takes -version-code and -percent alone: it releases the version App Store Connect holds")
		}
		if leftOut(cfg, "appstore", *skip) {
			return nil
		}
		req := releaseRequest{*versionCode, *percent, *dryRun}
		if err := releaseCheck("appstore", cfg, req); err != nil {
			return err
		}
		readOnlyRun = readOnly(false, *dryRun)
		a, err := newASC()
		if err != nil {
			return err
		}
		app, err := a.appID(*bundleID)
		if err != nil {
			return err
		}
		return a.release(app, req, *phasedRelease)
	}
	if *firstWrite && *submit {
		return usageError("-first-write writes the page and the build and stops: the owner looks at them before App Review does, so no -submit")
	}
	if *pages {
		if *check || *firstWrite || *submit || *ver != "" || *build != "" {
			return usageError("-pages compares the store page alone: no -version, -build, -check, -submit or -first-write")
		}
		*dryRun = true
	}
	readOnlyRun = readOnly(*check, *dryRun)
	if !readOnlyRun && leftOut(cfg, "appstore", *skip) {
		return nil
	}
	if !*check && !*pages && (*ver == "" || *build == "") {
		return usageError("appstore takes -version and -build, -check or -pages")
	}
	if *ver != "" && strings.Trim(*ver, "0123456789.") != "" {
		return usageError("the App Store's version is numbers like 1.2.3, not " + *ver)
	}
	write := false
	if !*check {
		if write, err = mayWrite(cfg, "appstore", *dryRun, *firstWrite); err != nil {
			return err
		}
	}
	a, err := newASC()
	if err != nil {
		return err
	}
	app, err := a.appID(*bundleID)
	if err != nil {
		return err
	}
	if *check {
		fmt.Printf("App Store Connect takes the key: %s is the app %s.\n", *bundleID, app)
		return nil
	}
	if !write {
		return a.plan(*root, app)
	}
	return a.publish(*root, app, *ver, *build, cfg, *submit)
}

type asc struct {
	keyID, issuer string
	key           *ecdsa.PrivateKey
	token         string
	tokenAt       time.Time
}

func newASC() (*asc, error) {
	p8, err := env("ASC_KEY")
	if err != nil {
		return nil, err
	}
	a := &asc{}
	if a.keyID, err = env("ASC_KEY_ID"); err != nil {
		return nil, err
	}
	if a.issuer, err = env("ASC_ISSUER_ID"); err != nil {
		return nil, err
	}
	block, _ := pem.Decode([]byte(p8))
	if block == nil {
		return nil, errors.New("ASC_KEY is not the .p8 key's PEM text")
	}
	parsed, err := x509.ParsePKCS8PrivateKey(block.Bytes)
	if err != nil {
		return nil, fmt.Errorf("ASC_KEY: %w", err)
	}
	var ok bool
	if a.key, ok = parsed.(*ecdsa.PrivateKey); !ok {
		return nil, errors.New("ASC_KEY is not an EC key")
	}
	return a, nil
}

// bearer returns a token of the key: a JWT signed with ES256, good for 20
// minutes at most, made anew after 15.
func (a *asc) bearer() (string, error) {
	now := time.Now()
	if a.token != "" && now.Sub(a.tokenAt) < 15*time.Minute {
		return a.token, nil
	}
	seg := func(v any) string {
		j, _ := json.Marshal(v)
		return base64.RawURLEncoding.EncodeToString(j)
	}
	unsigned := seg(map[string]string{"alg": "ES256", "kid": a.keyID, "typ": "JWT"}) + "." +
		seg(map[string]any{"iss": a.issuer, "iat": now.Unix(), "exp": now.Add(19 * time.Minute).Unix(), "aud": "appstoreconnect-v1"})
	sum := sha256.Sum256([]byte(unsigned))
	r, s, err := ecdsa.Sign(rand.Reader, a.key, sum[:])
	if err != nil {
		return "", err
	}
	sig := make([]byte, 64)
	r.FillBytes(sig[:32])
	s.FillBytes(sig[32:])
	a.token, a.tokenAt = unsigned+"."+base64.RawURLEncoding.EncodeToString(sig), now
	return a.token, nil
}

// resource is a JSON:API resource of App Store Connect's answers.
type resource struct {
	Type          string                     `json:"type"`
	ID            string                     `json:"id"`
	Attributes    map[string]json.RawMessage `json:"attributes"`
	Relationships map[string]struct {
		Data json.RawMessage `json:"data"`
	} `json:"relationships"`
}

func (r resource) attr(name string) string {
	var s string
	_ = json.Unmarshal(r.Attributes[name], &s)
	return s
}

// related returns the id a to-one relationship names.
func (r resource) related(name string) string {
	var d struct {
		ID string `json:"id"`
	}
	_ = json.Unmarshal(r.Relationships[name].Data, &d)
	return d.ID
}

// call makes one request; path is below /v1 and may carry a query.
func (a *asc) call(what, method, path string, body any, out any) error {
	t, err := a.bearer()
	if err != nil {
		return err
	}
	if err := sendJSON(method, ascAPI+path, body, map[string]string{"Authorization": "Bearer " + t}, out); err != nil {
		return fmt.Errorf("%s: App Store Connect refused: %w", what, err)
	}
	return nil
}

// list returns a collection's resources, and what it included.
func (a *asc) list(what, path string, q url.Values) ([]resource, []resource, error) {
	if q == nil {
		q = url.Values{}
	}
	if q.Get("limit") == "" {
		q.Set("limit", "200")
	}
	var out struct {
		Data     []resource `json:"data"`
		Included []resource `json:"included"`
	}
	err := a.call(what, "GET", path+"?"+q.Encode(), nil, &out)
	return out.Data, out.Included, err
}

// one returns a single resource's answer.
func (a *asc) one(what, method, path string, body any) (resource, error) {
	var out struct {
		Data resource `json:"data"`
	}
	err := a.call(what, method, path, body, &out)
	return out.Data, err
}

func rel1(typ, id string) map[string]any {
	return map[string]any{"data": map[string]string{"type": typ, "id": id}}
}

func (a *asc) appID(bundleID string) (string, error) {
	apps, _, err := a.list("the app", "/v1/apps", url.Values{"filter[bundleId]": {bundleID}})
	if err != nil {
		return "", err
	}
	if len(apps) != 1 {
		return "", fmt.Errorf("the App Store Connect key sees %d apps %s", len(apps), bundleID)
	}
	return apps[0].ID, nil
}

func (a *asc) publish(root, app, ver, build string, cfg storeConfig, submit bool) error {
	_, code, err := version(root)
	if err != nil {
		return err
	}
	copyright, err := text(filepath.Join(root, iosPages, "copyright.txt"))
	if err != nil {
		return err
	}
	pages, err := iosPagesAll(root)
	if err != nil {
		return err
	}
	releaseType := map[string]string{"manual": "MANUAL", "at-once": "AFTER_APPROVAL", "staged": "AFTER_APPROVAL"}[cfg.Release]

	b, err := a.waitBuild(app, ver, build)
	if err != nil {
		return err
	}
	v, first, err := a.version(app, ver, copyright, releaseType)
	if err != nil {
		return err
	}
	if v == "" {
		return nil
	}
	if err := a.texts(root, app, v, pages, code, first); err != nil {
		return err
	}
	if cfg.Release == "staged" {
		if err := a.phased(v); err != nil {
			return err
		}
	}
	if err := a.reviewNotes(root, v); err != nil {
		return err
	}
	placed, err := a.screenshots(root, app, v, pages)
	if err != nil {
		return err
	}
	if err := a.call("choosing the build", "PATCH", "/v1/appStoreVersions/"+v+"/relationships/build",
		map[string]any{"data": map[string]string{"type": "builds", "id": b.ID}}, nil); err != nil {
		return err
	}
	fmt.Printf("the App Store's version %s has the build %s\n", ver, build)
	if err := a.whatToTest(root, b.ID, pages, code); err != nil {
		return err
	}
	if !submit {
		fmt.Println("not sent to App Review: send it in App Store Connect")
		return nil
	}
	if string(b.Attributes["usesNonExemptEncryption"]) == "null" || len(b.Attributes["usesNonExemptEncryption"]) == 0 {
		return fmt.Errorf("the build %s has no answer on encryption (Missing Compliance): answer it in App Store Connect, or set ITSAppUsesNonExemptEncryption in Info.plist, then send the version to App Review there", build)
	}
	if err := a.waitImages(placed); err != nil {
		return err
	}
	return a.submit(app, v)
}

// waitBuild waits until Apple has processed the build TestFlight got.
func (a *asc) waitBuild(app, ver, build string) (resource, error) {
	q := url.Values{
		"filter[app]": {app}, "filter[version]": {build},
		"filter[preReleaseVersion.version]": {ver}, "filter[preReleaseVersion.platform]": {"IOS"},
	}
	for try := 1; ; try++ {
		builds, _, err := a.list("the build", "/v1/builds", q)
		if err != nil {
			return resource{}, err
		}
		state := "not there yet"
		if len(builds) == 1 {
			state = builds[0].attr("processingState")
			switch state {
			case "VALID":
				return builds[0], nil
			case "FAILED", "INVALID":
				return resource{}, fmt.Errorf("the build %s (%s): Apple's processing ended %s", build, ver, state)
			}
		}
		if try >= ascBuildTries {
			return resource{}, fmt.Errorf("the build %s (%s) is %s after %s", build, ver, strings.ToLower(state), time.Duration(ascBuildTries)*ascBuildEvery)
		}
		sleep(ascBuildEvery)
	}
}

// version returns the App Store version to write into, and whether it is
// the app's first; "" when this version was sent already.
func (a *asc) version(app, ver, copyright, releaseType string) (string, bool, error) {
	versions, _, err := a.list("the versions", "/v1/apps/"+app+"/appStoreVersions", url.Values{"filter[platform]": {"IOS"}})
	if err != nil {
		return "", false, err
	}
	first := true
	editable := ""
	for _, v := range versions {
		state := v.attr("appVersionState")
		if state == "" {
			state = v.attr("appStoreState")
		}
		if ascReleased[state] {
			first = false
		}
		if v.attr("versionString") == ver && !ascEditable[state] {
			fmt.Printf("the App Store's version %s is %s already; nothing to do\n", ver, strings.ToLower(state))
			return "", false, nil
		}
		if ascEditable[state] {
			editable = v.ID
		}
	}
	attrs := map[string]any{"versionString": ver, "copyright": copyright, "releaseType": releaseType}
	if editable != "" {
		_, err := a.one("the version", "PATCH", "/v1/appStoreVersions/"+editable, map[string]any{
			"data": map[string]any{"type": "appStoreVersions", "id": editable, "attributes": attrs},
		})
		return editable, first, err
	}
	attrs["platform"] = "IOS"
	v, err := a.one("a new version", "POST", "/v1/appStoreVersions", map[string]any{
		"data": map[string]any{"type": "appStoreVersions", "attributes": attrs,
			"relationships": map[string]any{"app": rel1("apps", app)}},
	})
	return v.ID, first, err
}

// texts writes every locale's version texts and app information.
func (a *asc) texts(root, app, v string, pages []iosListing, code int64, first bool) error {
	have, _, err := a.list("the version's languages", "/v1/appStoreVersions/"+v+"/appStoreVersionLocalizations", nil)
	if err != nil {
		return err
	}
	ids := map[string]string{}
	for _, l := range have {
		ids[l.attr("locale")] = l.ID
	}
	for _, p := range pages {
		attrs := map[string]any{"description": p.Description, "keywords": p.Keywords, "supportUrl": p.SupportURL}
		if p.MarketingURL != "" {
			attrs["marketingUrl"] = p.MarketingURL
		}
		if p.Promo != "" {
			attrs["promotionalText"] = p.Promo
		}
		if !first {
			notes, err := iosReleaseNote(root, p.Locale, code)
			if err != nil {
				return err
			}
			if notes != "" {
				attrs["whatsNew"] = notes
			}
		}
		if err := a.upsert("appStoreVersionLocalizations", ids[p.Locale], p.Locale, attrs, "appStoreVersion", "appStoreVersions", v); err != nil {
			return err
		}
	}

	infos, _, err := a.list("the app's information", "/v1/apps/"+app+"/appInfos", nil)
	if err != nil {
		return err
	}
	info := editableInfo(infos)
	if info == "" {
		return errors.New("the app has no app information")
	}
	have, _, err = a.list("the app's languages", "/v1/appInfos/"+info+"/appInfoLocalizations", nil)
	if err != nil {
		return err
	}
	ids = map[string]string{}
	for _, l := range have {
		ids[l.attr("locale")] = l.ID
	}
	for _, p := range pages {
		attrs := map[string]any{"name": p.Name, "privacyPolicyUrl": p.PrivacyURL}
		if p.Subtitle != "" {
			attrs["subtitle"] = p.Subtitle
		}
		if err := a.upsert("appInfoLocalizations", ids[p.Locale], p.Locale, attrs, "appInfo", "appInfos", info); err != nil {
			return err
		}
	}
	fmt.Printf("the App Store's texts in %d languages\n", len(pages))
	return nil
}

// editableInfo picks the app information a new version edits: the one not
// on sale, or the only one.
func editableInfo(infos []resource) string {
	info := ""
	for _, i := range infos {
		state := i.attr("state")
		if state == "" {
			state = i.attr("appStoreState")
		}
		if info == "" || !ascReleased[state] && state != "ACCEPTED" {
			info = i.ID
		}
	}
	return info
}

// upsert changes a localization, or makes it for a locale App Store Connect lacks.
func (a *asc) upsert(typ, id, locale string, attrs map[string]any, parentRel, parentType, parent string) error {
	if id != "" {
		_, err := a.one(typ+" "+locale, "PATCH", "/v1/"+typ+"/"+id, map[string]any{
			"data": map[string]any{"type": typ, "id": id, "attributes": attrs},
		})
		return err
	}
	attrs["locale"] = locale
	_, err := a.one(typ+" "+locale, "POST", "/v1/"+typ, map[string]any{
		"data": map[string]any{"type": typ, "attributes": attrs,
			"relationships": map[string]any{parentRel: rel1(parentType, parent)}},
	})
	return err
}

// screenGroups maps each screenshot placement group to the sizes it takes,
// from the asset library's reference data, which Apple extends without notice.
func (a *asc) screenGroups() (map[string][][2]int, error) {
	var out struct {
		Data []struct {
			Attributes struct {
				ImageSpecs []struct {
					SpecID     string `json:"specId"`
					Dimensions struct {
						MinWidth, MaxWidth, MinHeight, MaxHeight int
					} `json:"dimensions"`
				} `json:"imageSpecs"`
				PlacementTypes []struct {
					PlacementTypeID string `json:"placementTypeId"`
					SpecMappings    []struct {
						PlacementGroupID string   `json:"placementGroupId"`
						Specs            []string `json:"specs"`
					} `json:"specMappings"`
				} `json:"placementTypes"`
			} `json:"attributes"`
		} `json:"data"`
	}
	q := url.Values{"fields[appAssetLibraryRefData]": {"imageSpecs,placementTypes"}}
	if err := a.call("the asset library's reference data", "GET", "/v1/appAssetLibraryRefData?"+q.Encode(), nil, &out); err != nil {
		return nil, err
	}
	groups := map[string][][2]int{}
	for _, d := range out.Data {
		sizes := map[string][2]int{}
		for _, s := range d.Attributes.ImageSpecs {
			if s.Dimensions.MinWidth == s.Dimensions.MaxWidth && s.Dimensions.MinHeight == s.Dimensions.MaxHeight {
				sizes[s.SpecID] = [2]int{s.Dimensions.MinWidth, s.Dimensions.MinHeight}
			}
		}
		for _, t := range d.Attributes.PlacementTypes {
			if t.PlacementTypeID != "APP_SCREENSHOT" {
				continue
			}
			for _, m := range t.SpecMappings {
				for _, id := range m.Specs {
					if wh, ok := sizes[id]; ok {
						groups[m.PlacementGroupID] = append(groups[m.PlacementGroupID], wh)
					}
				}
			}
		}
	}
	if len(groups) == 0 {
		return nil, errors.New("the asset library's reference data names no screenshot sizes")
	}
	return groups, nil
}

// groupFor chooses a set's placement group: its folder's name when that is a
// group, else the one group that takes the size of every file in it.
func groupFor(set iosSet, groups map[string][][2]int) (string, error) {
	if _, ok := groups[set.Name]; ok {
		return set.Name, nil
	}
	var sizes [][2]int
	for _, f := range set.Files {
		w, h, err := imageSize(f)
		if err != nil {
			return "", err
		}
		sizes = append(sizes, [2]int{w, h})
	}
	var fit []string
	for g, takes := range groups {
		all := true
		for _, s := range sizes {
			found := false
			for _, t := range takes {
				found = found || t == s
			}
			all = all && found
		}
		if all {
			fit = append(fit, g)
		}
	}
	sort.Strings(fit)
	switch len(fit) {
	case 1:
		return fit[0], nil
	case 0:
		return "", fmt.Errorf("screenshots %s: no placement group takes their size %v; App Store Connect's reference data lists the sizes", set.Name, sizes)
	}
	return "", fmt.Errorf("screenshots %s: the groups %s all take their size; name the folder after one of them", set.Name, strings.Join(fit, ", "))
}

// screenshots places every locale's sets on the version and returns the
// images placed anew, for waitImages.
func (a *asc) screenshots(root, app, v string, pages []iosListing) ([]string, error) {
	some := false
	for _, p := range pages {
		some = some || len(p.Sets) > 0
	}
	if !some {
		return nil, nil
	}
	groups, err := a.screenGroups()
	if err != nil {
		return nil, err
	}
	lib, err := a.one("the asset library", "GET", "/v1/apps/"+app+"/assetLibrary", nil)
	if err != nil {
		return nil, err
	}
	locs, _, err := a.list("the version's languages", "/v1/appStoreVersions/"+v+"/appStoreVersionLocalizations", nil)
	if err != nil {
		return nil, err
	}
	locID := map[string]string{}
	for _, l := range locs {
		locID[l.attr("locale")] = l.ID
	}
	images := map[string]string{} // file → image id
	var fresh []string
	for _, p := range pages {
		for _, set := range p.Sets {
			group, err := groupFor(set, groups)
			if err != nil {
				return nil, err
			}
			want := make([]string, len(set.Files))
			for i, f := range set.Files {
				id, ok := images[f]
				if !ok {
					var made bool
					if id, made, err = a.image(lib.ID, f); err != nil {
						return nil, err
					}
					images[f] = id
					if made {
						fresh = append(fresh, id)
					}
				}
				want[i] = id
			}
			if err := a.place(locID[p.Locale], p.Locale, group, want); err != nil {
				return nil, err
			}
		}
	}
	return fresh, nil
}

// image returns the library's image of the file, found by its SHA-256 in
// its reference name, or uploads it; made tells it was uploaded now.
func (a *asc) image(lib, file string) (string, bool, error) {
	sum, err := fileSHA256(file)
	if err != nil {
		return "", false, err
	}
	name := "sha256:" + sum
	found, _, err := a.list("the asset library", "/v1/appAssetLibraries/"+lib+"/images", url.Values{"filter[referenceName]": {name}})
	if err != nil {
		return "", false, err
	}
	for _, im := range found {
		switch im.attr("state") {
		case "FAILED", "REJECTED", "ARCHIVED", "AWAITING_UPLOAD":
		default:
			return im.ID, false, nil
		}
	}
	data, err := os.ReadFile(file)
	if err != nil {
		return "", false, err
	}
	var res struct {
		Data struct {
			ID         string `json:"id"`
			Attributes struct {
				UploadOperations []struct {
					Method         string `json:"method"`
					URL            string `json:"url"`
					Offset, Length int
					RequestHeaders []struct {
						Name, Value string
					} `json:"requestHeaders"`
				} `json:"uploadOperations"`
			} `json:"attributes"`
		} `json:"data"`
	}
	err = a.call("reserving "+filepath.Base(file), "POST", "/v1/appAssetLibraryImages", map[string]any{
		"data": map[string]any{"type": "appAssetLibraryImages",
			"attributes": map[string]any{"fileName": filepath.Base(file), "fileSize": len(data),
				"category": "APP_SCREENSHOTS_AND_PREVIEWS", "referenceName": name},
			"relationships": map[string]any{"assetLibrary": rel1("appAssetLibraries", lib)}},
	}, &res)
	if err != nil {
		return "", false, err
	}
	for _, op := range res.Data.Attributes.UploadOperations {
		if op.Offset < 0 || op.Length < 0 || op.Offset+op.Length > len(data) {
			return "", false, fmt.Errorf("uploading %s: a part beyond the file", filepath.Base(file))
		}
		h := map[string]string{}
		for _, x := range op.RequestHeaders {
			h[x.Name] = x.Value
		}
		if _, err := send(op.Method, op.URL, data[op.Offset:op.Offset+op.Length], h); err != nil {
			return "", false, fmt.Errorf("uploading %s: %w", filepath.Base(file), err)
		}
	}
	id := res.Data.ID
	_, err = a.one("committing "+filepath.Base(file), "PATCH", "/v1/appAssetLibraryImages/"+id, map[string]any{
		"data": map[string]any{"type": "appAssetLibraryImages", "id": id, "attributes": map[string]any{"uploaded": true}},
	})
	return id, true, err
}

// place makes the locale's screenshots of a group the images given, in
// their order, unless they are already.
func (a *asc) place(loc, locale, group string, want []string) error {
	if loc == "" {
		return fmt.Errorf("the version has no %s", locale)
	}
	q := url.Values{
		"filter[placementType]": {"APP_SCREENSHOT"}, "filter[placementGroup]": {group},
		"sort": {"placementGroupPosition"}, "include": {"image"},
	}
	have, _, err := a.list("the screenshots of "+locale, "/v1/appStoreVersionLocalizations/"+loc+"/placements", q)
	if err != nil {
		return err
	}
	same := len(have) == len(want)
	for i := 0; same && i < len(want); i++ {
		same = have[i].related("image") == want[i]
	}
	if same {
		return nil
	}
	for _, p := range have {
		if err := a.call("removing a screenshot of "+locale, "DELETE", "/v1/appAssetLibraryPlacements/"+p.ID, nil, nil); err != nil {
			return err
		}
	}
	var order []map[string]string
	for _, im := range want {
		p, err := a.one("a screenshot of "+locale, "POST", "/v1/appAssetLibraryPlacements", map[string]any{
			"data": map[string]any{"type": "appAssetLibraryPlacements",
				"attributes": map[string]any{"placementType": "APP_SCREENSHOT", "placementGroup": group},
				"relationships": map[string]any{
					"image":                       rel1("appAssetLibraryImages", im),
					"appStoreVersionLocalization": rel1("appStoreVersionLocalizations", loc),
				}},
		})
		if err != nil {
			return err
		}
		order = append(order, map[string]string{"type": "appAssetLibraryPlacements", "id": p.ID})
	}
	_, err = a.one("the order of the screenshots of "+locale, "POST", "/v1/appAssetLibraryPlacementOrderingRequests", map[string]any{
		"data": map[string]any{"type": "appAssetLibraryPlacementOrderingRequests",
			"attributes": map[string]any{"placementGroup": group},
			"relationships": map[string]any{
				"orderedPlacements":           map[string]any{"data": order},
				"appStoreVersionLocalization": rel1("appStoreVersionLocalizations", loc),
			}},
	})
	if err == nil {
		fmt.Printf("the App Store's screenshots of %s, %s: %d\n", locale, group, len(want))
	}
	return err
}

// waitImages waits until Apple has processed the images uploaded now.
func (a *asc) waitImages(ids []string) error {
	for _, id := range ids {
		for try := 1; ; try++ {
			im, err := a.one("a screenshot", "GET", "/v1/appAssetLibraryImages/"+id, nil)
			if err != nil {
				return err
			}
			state := im.attr("state")
			if state == "FAILED" {
				return fmt.Errorf("the screenshot %s: Apple could not process it: %s", im.attr("fileName"), string(im.Attributes["stateDetails"]))
			}
			if state != "UPLOAD_COMPLETE" && state != "AWAITING_UPLOAD" {
				break
			}
			if try >= ascImageTries {
				return fmt.Errorf("the screenshot %s is still being processed", im.attr("fileName"))
			}
			sleep(ascImageEvery)
		}
	}
	return nil
}

// submit sends the version to App Review in a review submission: the one
// being put together, or a new one.
func (a *asc) submit(app, v string) error {
	open, _, err := a.list("the review submissions", "/v1/reviewSubmissions", url.Values{
		"filter[app]": {app}, "filter[platform]": {"IOS"}, "filter[state]": {"READY_FOR_REVIEW"},
	})
	if err != nil {
		return err
	}
	sub := ""
	if len(open) > 0 {
		sub = open[0].ID
	} else {
		s, err := a.one("a review submission", "POST", "/v1/reviewSubmissions", map[string]any{
			"data": map[string]any{"type": "reviewSubmissions", "attributes": map[string]any{"platform": "IOS"},
				"relationships": map[string]any{"app": rel1("apps", app)}},
		})
		if err != nil {
			return err
		}
		sub = s.ID
	}
	items, _, err := a.list("the submission's items", "/v1/reviewSubmissions/"+sub+"/items", url.Values{"include": {"appStoreVersion"}})
	if err != nil {
		return err
	}
	inside := false
	for _, it := range items {
		inside = inside || it.related("appStoreVersion") == v
	}
	if !inside {
		if _, err := a.one("the version in the submission", "POST", "/v1/reviewSubmissionItems", map[string]any{
			"data": map[string]any{"type": "reviewSubmissionItems", "relationships": map[string]any{
				"reviewSubmission": rel1("reviewSubmissions", sub),
				"appStoreVersion":  rel1("appStoreVersions", v),
			}},
		}); err != nil {
			return err
		}
	}
	if _, err := a.one("sending to App Review", "PATCH", "/v1/reviewSubmissions/"+sub, map[string]any{
		"data": map[string]any{"type": "reviewSubmissions", "id": sub, "attributes": map[string]any{"submitted": true}},
	}); err != nil {
		return err
	}
	fmt.Println("the version is with App Review")
	return nil
}

// appStoreLang is the language of an App Store pages' folder; check refuses
// a folder of no language.
func appStoreLang(code string) language {
	l, _ := byAppStore(code)
	return l
}

// iosPagesAll reads every App Store locale's page; a folder of no language
// of the app is an error.
func iosPagesAll(root string) ([]iosListing, error) {
	locales, err := iosLocales(root)
	if err != nil {
		return nil, err
	}
	pages := make([]iosListing, 0, len(locales))
	for _, loc := range locales {
		if _, err := byAppStore(loc); err != nil {
			return nil, err
		}
		p, err := iosPage(root, loc)
		if err != nil {
			return nil, err
		}
		pages = append(pages, p)
	}
	return pages, nil
}

// release releases the approved version of the version code, which waits
// for its developer (PENDING_DEVELOPER_RELEASE), with Apple's phased release
// first when asked.
func (a *asc) release(app string, req releaseRequest, phased bool) error {
	ver := versionName(req.code)
	versions, _, err := a.list("the versions", "/v1/apps/"+app+"/appStoreVersions", url.Values{"filter[platform]": {"IOS"}, "filter[versionString]": {ver}})
	if err != nil {
		return err
	}
	if len(versions) != 1 {
		return fmt.Errorf("App Store Connect holds %d versions %s, not one", len(versions), ver)
	}
	v := versions[0]
	state := v.attr("appVersionState")
	if state == "" {
		state = v.attr("appStoreState")
	}
	if state != "PENDING_DEVELOPER_RELEASE" {
		return fmt.Errorf("the App Store's version %s is %s; only an approved one that waits for its developer (PENDING_DEVELOPER_RELEASE) is released", ver, state)
	}
	how := "to everyone"
	if phased {
		how = "by Apple's 7-day phased release"
	}
	if req.dryRun {
		fmt.Printf("would release the App Store's version %s %s\n", ver, how)
		fmt.Println("dry run: nothing was written to App Store Connect")
		return nil
	}
	if phased {
		if err := a.phased(v.ID); err != nil {
			return err
		}
	}
	if _, err := a.one("the release", "POST", "/v1/appStoreVersionReleaseRequests", map[string]any{
		"data": map[string]any{"type": "appStoreVersionReleaseRequests",
			"relationships": map[string]any{"appStoreVersion": rel1("appStoreVersions", v.ID)}},
	}); err != nil {
		return err
	}
	fmt.Printf("the App Store releases version %s %s\n", ver, how)
	return nil
}

// phased turns on Apple's phased release (7 days) for the version, once.
func (a *asc) phased(v string) error {
	var have struct {
		Data *struct {
			ID string `json:"id"`
		} `json:"data"`
	}
	err := a.call("the phased release", "GET", "/v1/appStoreVersions/"+v+"/appStoreVersionPhasedRelease", nil, &have)
	switch {
	case err != nil && !notFound(err):
		return err
	case err == nil && have.Data != nil:
		return nil
	}
	_, err = a.one("the phased release", "POST", "/v1/appStoreVersionPhasedReleases", map[string]any{
		"data": map[string]any{"type": "appStoreVersionPhasedReleases",
			"attributes":    map[string]any{"phasedReleaseState": "ACTIVE"},
			"relationships": map[string]any{"appStoreVersion": rel1("appStoreVersions", v)}},
	})
	return err
}

// reviewNotesFile is the note for App Review; the contact and any demo
// account stay as App Store Connect has them, out of the public repository.
const reviewNotesFile = "apps/ios/fastlane/review_information/notes.txt"

// reviewNotes writes the notes for App Review, if the pages have them.
func (a *asc) reviewNotes(root, v string) error {
	p := filepath.Join(root, reviewNotesFile)
	if !exists(p) {
		return nil
	}
	notes, err := text(p)
	if err != nil {
		return err
	}
	var have struct {
		Data *struct {
			ID string `json:"id"`
		} `json:"data"`
	}
	if err := a.call("the review details", "GET", "/v1/appStoreVersions/"+v+"/appStoreReviewDetail", nil, &have); err != nil && !notFound(err) {
		return err
	} else if err == nil && have.Data != nil {
		_, err := a.one("the review notes", "PATCH", "/v1/appStoreReviewDetails/"+have.Data.ID, map[string]any{
			"data": map[string]any{"type": "appStoreReviewDetails", "id": have.Data.ID, "attributes": map[string]any{"notes": notes}},
		})
		return err
	}
	_, err = a.one("the review notes", "POST", "/v1/appStoreReviewDetails", map[string]any{
		"data": map[string]any{"type": "appStoreReviewDetails", "attributes": map[string]any{"notes": notes},
			"relationships": map[string]any{"appStoreVersion": rel1("appStoreVersions", v)}},
	})
	return err
}

// whatToTest gives the build TestFlight's "What to Test" in every locale:
// the release's notes, as the App Store's "What's new".
func (a *asc) whatToTest(root, build string, pages []iosListing, code int64) error {
	have, _, err := a.list("the build's TestFlight notes", "/v1/builds/"+build+"/betaBuildLocalizations", nil)
	if err != nil {
		return err
	}
	ids := map[string]string{}
	for _, l := range have {
		ids[l.attr("locale")] = l.ID
	}
	for _, p := range pages {
		notes, err := iosReleaseNote(root, p.Locale, code)
		if err != nil {
			return err
		}
		if notes == "" {
			continue
		}
		if err := a.upsert("betaBuildLocalizations", ids[p.Locale], p.Locale, map[string]any{"whatsNew": notes}, "build", "builds", build); err != nil {
			return err
		}
	}
	return nil
}

// plan prints what a run would change in App Store Connect: the app's and
// the version's texts against the version being prepared (or the one on
// sale), and the screenshots the asset library lacks; it writes nothing.
func (a *asc) plan(root, app string) error {
	pages, err := iosPagesAll(root)
	if err != nil {
		return err
	}
	versions, _, err := a.list("the versions", "/v1/apps/"+app+"/appStoreVersions", url.Values{"filter[platform]": {"IOS"}})
	if err != nil {
		return err
	}
	v := ""
	for _, x := range versions {
		state := x.attr("appVersionState")
		if state == "" {
			state = x.attr("appStoreState")
		}
		if ascEditable[state] || v == "" && ascReleased[state] {
			v = x.ID
		}
	}
	compare := func(what string, have []resource, fields map[string]func(iosListing) string) {
		byLocale := map[string]resource{}
		for _, l := range have {
			byLocale[l.attr("locale")] = l
		}
		for _, p := range pages {
			l, ok := byLocale[p.Locale]
			if !ok {
				fmt.Printf("App Store %s: a new language (%s)\n", p.Locale, what)
				continue
			}
			for f, want := range fields {
				if h := l.attr(f); h != want(p) && want(p) != "" {
					fmt.Printf("App Store %s: %s changes (%d → %d characters)\n", p.Locale, f, chars(h), chars(want(p)))
				}
			}
		}
	}
	if v != "" {
		have, _, err := a.list("the version's languages", "/v1/appStoreVersions/"+v+"/appStoreVersionLocalizations", nil)
		if err != nil {
			return err
		}
		compare("the version", have, map[string]func(iosListing) string{
			"description": func(p iosListing) string { return p.Description }, "keywords": func(p iosListing) string { return p.Keywords },
			"promotionalText": func(p iosListing) string { return p.Promo }, "supportUrl": func(p iosListing) string { return p.SupportURL },
			"marketingUrl": func(p iosListing) string { return p.MarketingURL },
		})
	}
	infos, _, err := a.list("the app's information", "/v1/apps/"+app+"/appInfos", nil)
	if err != nil {
		return err
	}
	if info := editableInfo(infos); info != "" {
		have, _, err := a.list("the app's languages", "/v1/appInfos/"+info+"/appInfoLocalizations", nil)
		if err != nil {
			return err
		}
		compare("the app", have, map[string]func(iosListing) string{
			"name": func(p iosListing) string { return p.Name }, "subtitle": func(p iosListing) string { return p.Subtitle },
			"privacyPolicyUrl": func(p iosListing) string { return p.PrivacyURL },
		})
	}
	var lib struct {
		Data struct {
			ID string `json:"id"`
		} `json:"data"`
	}
	if err := a.call("the asset library", "GET", "/v1/apps/"+app+"/assetLibrary", nil, &lib); err != nil {
		return err
	}
	missing := 0
	for _, p := range pages {
		for _, set := range p.Sets {
			for _, f := range set.Files {
				sum, err := fileSHA256(f)
				if err != nil {
					return err
				}
				found, _, err := a.list("the asset library", "/v1/appAssetLibraries/"+lib.Data.ID+"/images", url.Values{"filter[referenceName]": {"sha256:" + sum}})
				if err != nil {
					return err
				}
				if len(found) == 0 {
					missing++
				}
			}
		}
	}
	for _, f := range fallbacks(root, "appstore") {
		fmt.Println("App Store", f)
	}
	fmt.Printf("App Store: %d screenshots are not in the asset library yet and would be uploaded\ndry run: nothing was written to App Store Connect\n", missing)
	return nil
}
