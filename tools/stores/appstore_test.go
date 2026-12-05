// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/sha256"
	"crypto/x509"
	"encoding/base64"
	"encoding/json"
	"encoding/pem"
	"fmt"
	"io"
	"math/big"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"strings"
	"sync"
	"testing"
)

// fakeASC answers the App Store Connect API as Apple's reference describes
// it, checks each token's ES256 signature, and logs what changed.
type fakeASC struct {
	srv *httptest.Server
	pub *ecdsa.PublicKey
	mu  sync.Mutex
	log []string

	buildLooks  int                       // the build is processed on the third look
	compliance  string                    // usesNonExemptEncryption's JSON
	versions    []map[string]string       // id, versionString, appVersionState
	versionLocs map[string]string         // locale → id
	bodies      map[string]map[string]any // what each PATCH and POST set, by "METHOD path"
	known       map[string]string         // referenceName → image id the library has
	parts       map[string]int            // image id → bytes uploaded
	sizes       map[string]int            // image id → declared size
	imageLooks  map[string]int
	placements  map[string][][2]string // localization → [placement id, image id]
	next        int
}

func (f *fakeASC) id(prefix string) string {
	f.next++
	return fmt.Sprintf("%s%d", prefix, f.next)
}

func data(w http.ResponseWriter, v any) { _ = json.NewEncoder(w).Encode(map[string]any{"data": v}) }

func res(typ, id string, attrs map[string]any) map[string]any {
	return map[string]any{"type": typ, "id": id, "attributes": attrs}
}

func (f *fakeASC) authorized(r *http.Request) bool {
	parts := strings.Split(strings.TrimPrefix(r.Header.Get("Authorization"), "Bearer "), ".")
	if len(parts) != 3 {
		return false
	}
	sig, _ := base64.RawURLEncoding.DecodeString(parts[2])
	sum := sha256.Sum256([]byte(parts[0] + "." + parts[1]))
	if len(sig) != 64 || !ecdsa.Verify(f.pub, sum[:], new(big.Int).SetBytes(sig[:32]), new(big.Int).SetBytes(sig[32:])) {
		return false
	}
	var head, claims map[string]any
	h, _ := base64.RawURLEncoding.DecodeString(parts[0])
	c, _ := base64.RawURLEncoding.DecodeString(parts[1])
	_ = json.Unmarshal(h, &head)
	_ = json.Unmarshal(c, &claims)
	return head["kid"] == "KEY123" && claims["iss"] == "issuer-1" && claims["aud"] == "appstoreconnect-v1" &&
		claims["exp"].(float64)-claims["iat"].(float64) <= 20*60
}

func (f *fakeASC) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	f.mu.Lock()
	defer f.mu.Unlock()
	body, _ := io.ReadAll(r.Body)
	if r.URL.Path == "/blob" {
		id := r.URL.Query().Get("id")
		if r.Method != "PUT" || r.Header.Get("Content-Type") != "image/png" || r.Header.Get("Authorization") != "" {
			http.Error(w, "not the operation", http.StatusBadRequest)
			return
		}
		f.parts[id] += len(body)
		return
	}
	if !f.authorized(r) {
		w.WriteHeader(http.StatusUnauthorized)
		_, _ = fmt.Fprint(w, `{"errors":[{"status":"401","code":"NOT_AUTHORIZED"}]}`)
		return
	}
	var in struct {
		Data struct {
			Attributes    map[string]any `json:"attributes"`
			Relationships map[string]struct {
				Data json.RawMessage `json:"data"`
			} `json:"relationships"`
		} `json:"data"`
	}
	_ = json.Unmarshal(body, &in)
	key := r.Method + " " + r.URL.Path
	if r.Method == "PATCH" || r.Method == "POST" || r.Method == "DELETE" {
		f.log = append(f.log, key)
		f.bodies[key] = in.Data.Attributes
	}
	q := r.URL.Query()
	p := r.URL.Path
	switch {
	case key == "GET /v1/apps":
		if q.Get("filter[bundleId]") != "tools.cbb" {
			data(w, []any{})
			return
		}
		data(w, []any{res("apps", "app1", nil)})
	case key == "GET /v1/builds":
		f.buildLooks++
		if q.Get("filter[version]") != "77" || q.Get("filter[preReleaseVersion.version]") != "0.6.4" || q.Get("filter[app]") != "app1" {
			data(w, []any{})
			return
		}
		switch f.buildLooks {
		case 1:
			data(w, []any{})
		case 2:
			data(w, []any{res("builds", "b1", map[string]any{"processingState": "PROCESSING"})})
		default:
			_, _ = fmt.Fprintf(w, `{"data":[{"type":"builds","id":"b1","attributes":{"processingState":"VALID","usesNonExemptEncryption":%s}}]}`, f.compliance)
		}
	case key == "GET /v1/apps/app1/appStoreVersions":
		var list []any
		for _, v := range f.versions {
			if want := q.Get("filter[versionString]"); want != "" && v["versionString"] != want {
				continue
			}
			list = append(list, res("appStoreVersions", v["id"], map[string]any{"versionString": v["versionString"], "appVersionState": v["appVersionState"]}))
		}
		data(w, list)
	case key == "PATCH /v1/appStoreVersions/v2":
		data(w, res("appStoreVersions", "v2", in.Data.Attributes))
	case key == "GET /v1/appStoreVersions/v2/appStoreVersionLocalizations":
		var list []any
		for loc, id := range f.versionLocs {
			list = append(list, res("appStoreVersionLocalizations", id, map[string]any{"locale": loc}))
		}
		data(w, list)
	case key == "POST /v1/appStoreVersionLocalizations":
		id := f.id("L")
		f.versionLocs[in.Data.Attributes["locale"].(string)] = id
		data(w, res("appStoreVersionLocalizations", id, in.Data.Attributes))
	case r.Method == "PATCH" && strings.HasPrefix(p, "/v1/appStoreVersionLocalizations/"),
		r.Method == "PATCH" && strings.HasPrefix(p, "/v1/appInfoLocalizations/"):
		data(w, res("x", "y", in.Data.Attributes))
	case key == "GET /v1/apps/app1/appInfos":
		data(w, []any{res("appInfos", "i1", map[string]any{"state": "READY_FOR_DISTRIBUTION"}), res("appInfos", "i2", map[string]any{"state": "PREPARE_FOR_SUBMISSION"})})
	case key == "GET /v1/appInfos/i2/appInfoLocalizations":
		data(w, []any{res("appInfoLocalizations", "AI1", map[string]any{"locale": "en-US"})})
	case key == "POST /v1/appInfoLocalizations":
		data(w, res("appInfoLocalizations", f.id("AI"), in.Data.Attributes))
	case key == "GET /v1/appAssetLibraryRefData":
		data(w, []any{res("appAssetLibraryRefData", "r1", map[string]any{
			"imageSpecs": []any{
				map[string]any{"specId": "s1", "dimensions": map[string]int{"minWidth": 603, "maxWidth": 603, "minHeight": 1311, "maxHeight": 1311}},
				map[string]any{"specId": "s2", "dimensions": map[string]int{"minWidth": 2064, "maxWidth": 2064, "minHeight": 2752, "maxHeight": 2752}},
			},
			"placementTypes": []any{
				map[string]any{"placementTypeId": "APP_SCREENSHOT", "specMappings": []any{
					map[string]any{"placementGroupId": "IPHONE_DYNAMIC_ISLAND_MEDIUM_PROFILE", "specs": []string{"s1"}},
					map[string]any{"placementGroupId": "IPAD_PRO_13_PROFILE", "specs": []string{"s2"}},
				}},
				map[string]any{"placementTypeId": "IMESSAGE_APP_SCREENSHOT", "specMappings": []any{
					map[string]any{"placementGroupId": "IMESSAGE_IPHONE_DYNAMIC_ISLAND_MEDIUM_PROFILE", "specs": []string{"s1"}},
				}},
			},
		})})
	case key == "GET /v1/apps/app1/assetLibrary":
		data(w, res("appAssetLibraries", "lib1", nil))
	case key == "GET /v1/appAssetLibraries/lib1/images":
		if id, ok := f.known[q.Get("filter[referenceName]")]; ok {
			data(w, []any{res("appAssetLibraryImages", id, map[string]any{"state": "APPROVED"})})
			return
		}
		data(w, []any{})
	case key == "POST /v1/appAssetLibraryImages":
		id := f.id("img")
		size := int(in.Data.Attributes["fileSize"].(float64))
		f.sizes[id] = size
		f.known[in.Data.Attributes["referenceName"].(string)] = id
		half := size / 2
		op := func(off, n int) map[string]any {
			return map[string]any{"method": "PUT", "url": f.srv.URL + "/blob?id=" + id, "offset": off, "length": n,
				"requestHeaders": []map[string]string{{"name": "Content-Type", "value": "image/png"}}}
		}
		data(w, res("appAssetLibraryImages", id, map[string]any{"state": "AWAITING_UPLOAD", "uploadOperations": []any{op(0, half), op(half, size-half)}}))
	case r.Method == "PATCH" && strings.HasPrefix(p, "/v1/appAssetLibraryImages/"):
		id := strings.TrimPrefix(p, "/v1/appAssetLibraryImages/")
		if in.Data.Attributes["uploaded"] != true || f.parts[id] != f.sizes[id] {
			w.WriteHeader(http.StatusConflict)
			_, _ = fmt.Fprintf(w, `{"errors":[{"status":"409","detail":"got %d of %d bytes"}]}`, f.parts[id], f.sizes[id])
			return
		}
		data(w, res("appAssetLibraryImages", id, map[string]any{"state": "UPLOAD_COMPLETE"}))
	case r.Method == "GET" && strings.HasPrefix(p, "/v1/appAssetLibraryImages/"):
		id := strings.TrimPrefix(p, "/v1/appAssetLibraryImages/")
		f.imageLooks[id]++
		state := "UPLOAD_COMPLETE"
		if f.imageLooks[id] > 1 {
			state = "PREPARE_FOR_SUBMISSION"
		}
		data(w, res("appAssetLibraryImages", id, map[string]any{"state": state}))
	case r.Method == "GET" && strings.HasSuffix(p, "/placements"):
		loc := strings.TrimSuffix(strings.TrimPrefix(p, "/v1/appStoreVersionLocalizations/"), "/placements")
		var list []any
		for _, pl := range f.placements[loc] {
			list = append(list, map[string]any{"type": "appAssetLibraryPlacements", "id": pl[0],
				"relationships": map[string]any{"image": map[string]any{"data": map[string]string{"type": "appAssetLibraryImages", "id": pl[1]}}}})
		}
		data(w, list)
	case r.Method == "DELETE" && strings.HasPrefix(p, "/v1/appAssetLibraryPlacements/"):
		w.WriteHeader(http.StatusNoContent)
	case key == "POST /v1/appAssetLibraryPlacements":
		var img, loc struct{ ID string }
		_ = json.Unmarshal(in.Data.Relationships["image"].Data, &img)
		_ = json.Unmarshal(in.Data.Relationships["appStoreVersionLocalization"].Data, &loc)
		id := f.id("pl")
		f.log[len(f.log)-1] += " " + loc.ID + " " + img.ID + " " + in.Data.Attributes["placementGroup"].(string)
		data(w, res("appAssetLibraryPlacements", id, nil))
	case key == "POST /v1/appAssetLibraryPlacementOrderingRequests":
		data(w, res("appAssetLibraryPlacementOrderingRequests", f.id("o"), nil))
	case key == "PATCH /v1/appStoreVersions/v2/relationships/build":
		var b struct{ ID string }
		_ = json.Unmarshal(json.RawMessage(mustField(body, "data")), &b)
		f.log[len(f.log)-1] += " " + b.ID
		w.WriteHeader(http.StatusNoContent)
	case key == "GET /v1/builds/b1/betaBuildLocalizations":
		data(w, []any{res("betaBuildLocalizations", "BL0", map[string]any{"locale": "en-US"})})
	case key == "POST /v1/betaBuildLocalizations", key == "POST /v1/appStoreReviewDetails", key == "POST /v1/appStoreVersionPhasedReleases":
		data(w, res(strings.TrimPrefix(p, "/v1/"), f.id("x"), in.Data.Attributes))
	case key == "PATCH /v1/betaBuildLocalizations/BL0":
		data(w, res("betaBuildLocalizations", "BL0", in.Data.Attributes))
	case key == "GET /v1/appStoreVersions/v2/appStoreReviewDetail", key == "GET /v1/appStoreVersions/v2/appStoreVersionPhasedRelease":
		_, _ = fmt.Fprint(w, `{"data":null}`)
	case key == "POST /v1/appStoreVersionReleaseRequests":
		f.log = append(f.log, "release "+string(in.Data.Relationships["appStoreVersion"].Data))
		data(w, res("appStoreVersionReleaseRequests", f.id("rr"), nil))
	case key == "GET /v1/appStoreVersions/v3/appStoreVersionPhasedRelease":
		_, _ = fmt.Fprint(w, `{"data":null}`)
	case key == "GET /v1/reviewSubmissions":
		data(w, []any{})
	case key == "POST /v1/reviewSubmissions":
		data(w, res("reviewSubmissions", "sub1", in.Data.Attributes))
	case key == "GET /v1/reviewSubmissions/sub1/items":
		data(w, []any{})
	case key == "POST /v1/reviewSubmissionItems":
		data(w, res("reviewSubmissionItems", "it1", nil))
	case key == "PATCH /v1/reviewSubmissions/sub1":
		data(w, res("reviewSubmissions", "sub1", in.Data.Attributes))
	default:
		w.WriteHeader(http.StatusNotFound)
		_, _ = fmt.Fprintf(w, `{"errors":[{"status":"404","detail":"unexpected %s"}]}`, key)
	}
}

func mustField(body []byte, name string) []byte {
	var m map[string]json.RawMessage
	_ = json.Unmarshal(body, &m)
	return m[name]
}

func setupASC(t *testing.T) *fakeASC {
	t.Helper()
	k, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	der, _ := x509.MarshalPKCS8PrivateKey(k)
	f := &fakeASC{pub: &k.PublicKey, compliance: "false",
		versions: []map[string]string{
			{"id": "v1", "versionString": "0.6.3", "appVersionState": "READY_FOR_DISTRIBUTION"},
			{"id": "v2", "versionString": "0.6.9", "appVersionState": "PREPARE_FOR_SUBMISSION"},
		},
		versionLocs: map[string]string{"en-US": "L0"}, bodies: map[string]map[string]any{}, known: map[string]string{},
		parts: map[string]int{}, sizes: map[string]int{}, imageLooks: map[string]int{}, placements: map[string][][2]string{}}
	f.srv = httptest.NewServer(faulty(f))
	t.Cleanup(f.srv.Close)
	old := ascAPI
	ascAPI = f.srv.URL
	t.Cleanup(func() { ascAPI = old })
	t.Setenv("ASC_KEY", string(pem.EncodeToMemory(&pem.Block{Type: "PRIVATE KEY", Bytes: der})))
	t.Setenv("ASC_KEY_ID", "KEY123")
	t.Setenv("ASC_ISSUER_ID", "issuer-1")
	return f
}

func TestAppStorePublish(t *testing.T) {
	f := setupASC(t)
	waited := noWaiting(t)
	root := repoPages(t)
	// The library has en-US's first screenshot already, placed where it belongs,
	// and ru's second placement is another picture.
	f.known["sha256:"+sha(t, filepath.Join(root, iosShots, "en-US", "iphone", "1.png"))] = "imgOld"
	f.known["sha256:"+sha(t, filepath.Join(root, iosShots, "en-US", "iphone", "2.png"))] = "imgOld2"
	f.placements["L0"] = [][2]string{{"plA", "imgOld"}, {"plB", "imgOld2"}}
	write(t, filepath.Join(root, reviewNotesFile), "Pair two devices with the QR code on the first screen.\n")

	if err := appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77", "-submit"}); err != nil {
		t.Fatal(err)
	}
	got := strings.Join(f.log, "\n")
	want := []string{
		"PATCH /v1/appStoreVersions/v2",
		"PATCH /v1/appStoreVersionLocalizations/L0",
		"POST /v1/appStoreVersionLocalizations",
		"PATCH /v1/appInfoLocalizations/AI1",
		"POST /v1/appInfoLocalizations",
		"POST /v1/appAssetLibraryImages",
		"PATCH /v1/appAssetLibraryImages/img",
		"POST /v1/appAssetLibraryPlacements L1 img",
		"POST /v1/appAssetLibraryPlacementOrderingRequests",
		"PATCH /v1/appStoreVersions/v2/relationships/build b1",
		"POST /v1/reviewSubmissions",
		"POST /v1/reviewSubmissionItems",
		"PATCH /v1/reviewSubmissions/sub1",
	}
	at := 0
	for _, w := range want {
		i := strings.Index(got[at:], w)
		if i < 0 {
			t.Fatalf("no %q in order in\n%s", w, got)
		}
		at += i + len(w)
	}
	// en-US had its screenshots in place: nothing of it moved.
	if strings.Contains(got, "DELETE") || strings.Contains(got, "Placements L0") {
		t.Errorf("en-US's screenshots changed:\n%s", got)
	}
	v := f.bodies["PATCH /v1/appStoreVersions/v2"]
	if v["versionString"] != "0.6.4" || v["copyright"] != "2026 HunterEwok" || v["releaseType"] != "AFTER_APPROVAL" {
		t.Errorf("version %v", v)
	}
	if en := f.bodies["PATCH /v1/appStoreVersionLocalizations/L0"]; en["whatsNew"] != "0.6.4 for Apple in en-US." || en["description"] != "Copy here, paste there." {
		t.Errorf("en-US %v", en)
	}
	if ru := f.bodies["POST /v1/appStoreVersionLocalizations"]; ru["locale"] != "ru" || ru["whatsNew"] != "0.6.4 for Apple in ru." {
		t.Errorf("ru %v", ru)
	}
	if s := f.bodies["PATCH /v1/reviewSubmissions/sub1"]; s["submitted"] != true {
		t.Errorf("submission %v", s)
	}
	if strings.Count(got, "POST /v1/appAssetLibraryPlacements L") != 2 {
		t.Errorf("want ru's two placements:\n%s", got)
	}
	// App Review's notes, and TestFlight's "What to Test" in each locale.
	if n := f.bodies["POST /v1/appStoreReviewDetails"]; n["notes"] != "Pair two devices with the QR code on the first screen." {
		t.Errorf("review notes %v", n)
	}
	if en, ru := f.bodies["PATCH /v1/betaBuildLocalizations/BL0"], f.bodies["POST /v1/betaBuildLocalizations"]; en["whatsNew"] != "0.6.4 for Apple in en-US." || ru["whatsNew"] != "0.6.4 for Apple in ru." || ru["locale"] != "ru" {
		t.Errorf("What to Test: en-US %v, ru %v", en, ru)
	}
	if strings.Contains(got, "PhasedRelease") {
		t.Errorf("a phased release for release = at-once:\n%s", got)
	}
	// Two looks for the build, one more for each fresh screenshot.
	if len(*waited) != 4 {
		t.Errorf("waited %v", *waited)
	}
}

func TestAppStoreFirstVersionHasNoWhatsNew(t *testing.T) {
	f := setupASC(t)
	noWaiting(t)
	f.versions = []map[string]string{{"id": "v2", "versionString": "0.6.0", "appVersionState": "PREPARE_FOR_SUBMISSION"}}
	root := repoPages(t)
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[appstore]\nenabled = true\nwrite = true\nrelease = \"at-once\"", "[appstore]\nenabled = true\nwrite = true\nrelease = \"manual\"", 1))
	if err := appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77"}); err != nil {
		t.Fatal(err)
	}
	if _, ok := f.bodies["PATCH /v1/appStoreVersionLocalizations/L0"]["whatsNew"]; ok {
		t.Errorf("the first version got a What's new: %v", f.bodies)
	}
	if f.bodies["PATCH /v1/appStoreVersions/v2"]["releaseType"] != "MANUAL" {
		t.Errorf("version %v", f.bodies["PATCH /v1/appStoreVersions/v2"])
	}
	if strings.Contains(strings.Join(f.log, "\n"), "reviewSubmissions") {
		t.Errorf("sent to review without -submit:\n%s", strings.Join(f.log, "\n"))
	}
}

// release = "staged" turns on Apple's phased release.
func TestAppStoreStaged(t *testing.T) {
	f := setupASC(t)
	noWaiting(t)
	root := repoPages(t)
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[appstore]\nenabled = true\nwrite = true\nrelease = \"at-once\"", "[appstore]\nenabled = true\nwrite = true\nrelease = \"staged\"", 1))
	if err := appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77"}); err != nil {
		t.Fatal(err)
	}
	if p := f.bodies["POST /v1/appStoreVersionPhasedReleases"]; p["phasedReleaseState"] != "ACTIVE" {
		t.Fatalf("phased release %v", p)
	}
	if f.bodies["PATCH /v1/appStoreVersions/v2"]["releaseType"] != "AFTER_APPROVAL" {
		t.Errorf("version %v", f.bodies["PATCH /v1/appStoreVersions/v2"])
	}
}

// A dry run reads App Store Connect and writes nothing; write = false
// refuses a run without -dry-run or -first-write.
func TestAppStoreDryRun(t *testing.T) {
	f := setupASC(t)
	noWaiting(t)
	root := repoPages(t)
	if err := appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77", "-dry-run"}); err != nil {
		t.Fatal(err)
	}
	if len(f.log) != 0 {
		t.Fatalf("a dry run wrote: %v", f.log)
	}
	if err := appstoreCommand([]string{"-root", root, "-pages"}); err != nil {
		t.Fatal(err)
	}
	if len(f.log) != 0 {
		t.Fatalf("-pages wrote: %v", f.log)
	}
	if err := appstoreCommand([]string{"-root", root, "-pages", "-version", "0.6.4"}); err == nil {
		t.Fatal("-pages took a version")
	}
	write(t, filepath.Join(root, configFile), strings.Replace(testConfig, "[appstore]\nenabled = true\nwrite = true", "[appstore]\nenabled = true\nwrite = false", 1))
	if err := appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77"}); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("err %v", err)
	}
	if err := appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77", "-first-write", "-submit"}); err == nil || !strings.Contains(err.Error(), "no -submit") {
		t.Fatalf("first write with -submit: %v", err)
	}
	if err := appstoreCommand([]string{"-root", root, "-version", "0.6.4", "-build", "77", "-first-write"}); err != nil {
		t.Fatal(err)
	}
	if len(f.log) == 0 {
		t.Fatal("-first-write wrote nothing")
	}
}

func TestAppStoreVersionSentAlready(t *testing.T) {
	f := setupASC(t)
	noWaiting(t)
	f.versions = append(f.versions, map[string]string{"id": "v3", "versionString": "0.6.4", "appVersionState": "WAITING_FOR_REVIEW"})
	if err := appstoreCommand([]string{"-root", repoPages(t), "-version", "0.6.4", "-build", "77", "-submit"}); err != nil {
		t.Fatal(err)
	}
	if len(f.log) != 0 {
		t.Fatalf("changed a version sent already: %v", f.log)
	}
}

func TestAppStoreNeedsEncryptionAnswer(t *testing.T) {
	f := setupASC(t)
	noWaiting(t)
	f.compliance = "null"
	err := appstoreCommand([]string{"-root", repoPages(t), "-version", "0.6.4", "-build", "77", "-submit"})
	if err == nil || !strings.Contains(err.Error(), "Missing Compliance") {
		t.Fatalf("err %v", err)
	}
	if strings.Contains(strings.Join(f.log, "\n"), "reviewSubmissions") {
		t.Fatalf("sent without an answer on encryption")
	}
}

func TestScreenshotGroup(t *testing.T) {
	root := t.TempDir()
	a := pngFile(t, filepath.Join(root, "a", "1.png"), 603, 1311)
	groups := map[string][][2]int{"PHONE_A": {{603, 1311}}, "PHONE_B": {{603, 1311}}, "PAD": {{2064, 2752}}}
	if _, err := groupFor(iosSet{"iphone", []string{a}}, groups); err == nil || !strings.Contains(err.Error(), "PHONE_A, PHONE_B") {
		t.Fatalf("two groups fit: %v", err)
	}
	if g, err := groupFor(iosSet{"PHONE_B", []string{a}}, groups); err != nil || g != "PHONE_B" {
		t.Fatalf("named: %q %v", g, err)
	}
	b := pngFile(t, filepath.Join(root, "b", "1.png"), 700, 700)
	if _, err := groupFor(iosSet{"odd", []string{b}}, groups); err == nil || !strings.Contains(err.Error(), "no placement group") {
		t.Fatalf("no group fits: %v", err)
	}
}

// -release releases the approved version of the version code that waits for
// its developer, everyone at once or by Apple's phased release, and refuses
// anything else.
func TestAppStoreRelease(t *testing.T) {
	f := setupASC(t)
	root := repoPages(t)
	f.versions = append(f.versions, map[string]string{"id": "v3", "versionString": "0.6.4", "appVersionState": "PENDING_DEVELOPER_RELEASE"})
	rel := func(args ...string) error {
		return appstoreCommand(append([]string{"-root", root, "-release"}, args...))
	}
	for _, c := range []struct {
		args []string
		want string
	}{
		{[]string{"-percent", "100"}, "-version-code N and -percent"},
		{[]string{"-version-code", "604", "-percent", "20"}, "takes no other share"},
		{[]string{"-version-code", "604", "-percent", "100", "-submit"}, "-version-code and -percent alone"},
		{[]string{"-version-code", "605", "-percent", "100"}, "holds 0 versions 0.6.5"},
		{[]string{"-version-code", "609", "-percent", "100"}, "is PREPARE_FOR_SUBMISSION"},
	} {
		if err := rel(c.args...); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Fatalf("%v: %v, want %q", c.args, err, c.want)
		}
	}
	if err := appstoreCommand([]string{"-root", root, "-phased"}); err == nil || !strings.Contains(err.Error(), "-phased goes with -release") {
		t.Fatalf("-phased alone: %v", err)
	}
	f.log = nil
	if err := rel("-version-code", "604", "-percent", "100", "-dry-run"); err != nil {
		t.Fatal(err)
	}
	if len(f.log) != 0 {
		t.Fatalf("a dry run wrote: %v", f.log)
	}
	if err := rel("-version-code", "604", "-percent", "100", "-phased"); err != nil {
		t.Fatal(err)
	}
	if got := strings.Join(f.log, "\n"); got != "POST /v1/appStoreVersionPhasedReleases\nPOST /v1/appStoreVersionReleaseRequests\nrelease {\"id\":\"v3\",\"type\":\"appStoreVersions\"}" {
		t.Fatalf("calls:\n%s", got)
	}
	configWith(t, root, "appstore", "write = true", "write = false")
	if err := rel("-version-code", "604", "-percent", "100"); err == nil || !strings.Contains(err.Error(), "no first real run") {
		t.Fatalf("write = false: %v", err)
	}
}
