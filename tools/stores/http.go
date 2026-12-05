// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os"
	"regexp"
	"strings"
	"time"
)

// A bundle of tens of megabytes on a slow runner still fits; a stuck
// connection does not hold the release for hours. Every request of the tool
// goes through it, so a read-only run is guarded here, in one place.
var httpClient = &http.Client{Timeout: 15 * time.Minute, Transport: guard{http.DefaultTransport}}

// readOnlyRun is set by a run that only reads (-check, -dry-run): the
// transport then refuses every request that is not a read, but for the few
// that sign in or open and close Google Play's scratch edit.
var readOnlyRun bool

// guard is the transport that holds a read-only run to reading.
type guard struct{ next http.RoundTripper }

func (g guard) RoundTrip(r *http.Request) (*http.Response, error) {
	at := r.URL.Scheme + "://" + r.URL.Host + r.URL.Path
	if readOnlyRun && !readsOnly(r.Method, at) {
		return nil, fmt.Errorf("a read-only run refused %s %s: it would write to the store", r.Method, at)
	}
	return g.next.RoundTrip(r)
}

// signInURLs are the token addresses of the service account keys read in
// this run (their token_uri), where a read-only run may sign in.
var signInURLs = map[string]bool{}

// readsOnly tells a request a read-only run may make, by its address
// without the query (scheme, host and path): a read; a sign-in at its own
// address only (a key's token_uri, Workload Identity Federation's exchange
// at Google's Security Token Service and IAM Credentials, RuStore's
// /public/auth); and Google Play's edit under the Publishing API, which a
// read needs opened, validated and deleted, and which nothing is committed
// from.
func readsOnly(method, at string) bool {
	switch method {
	case http.MethodGet, http.MethodHead:
		return true
	case http.MethodPost:
		return signInURLs[at] || at == stsURL || at == rustoreAPI+"/public/auth" ||
			(strings.HasPrefix(at, iamCredentials) && strings.HasSuffix(at, ":generateAccessToken")) ||
			(strings.HasPrefix(at, apiBase) && (strings.HasSuffix(at, "/edits") || strings.HasSuffix(at, ":validate")))
	case http.MethodDelete:
		return strings.HasPrefix(at, apiBase) && playEdit.MatchString(at)
	}
	return false
}

// playEdit is the path of one Google Play edit, which DELETE throws away.
var playEdit = regexp.MustCompile(`/edits/[^/:]+$`)

// sleep waits between two looks at a store's state; the tests answer at once.
var sleep = time.Sleep

// send makes one request and returns the answer's body when it is 2xx; any
// other answer comes back as an error with the store's whole message, which
// never holds a key or a token.
func send(method, url string, body []byte, header map[string]string) ([]byte, error) {
	var r io.Reader
	if body != nil {
		r = bytes.NewReader(body)
	}
	req, err := http.NewRequest(method, url, r)
	if err != nil {
		return nil, err
	}
	for k, v := range header {
		if strings.EqualFold(k, "Host") {
			req.Host = v
			continue
		}
		req.Header.Set(k, v)
	}
	resp, err := httpClient.Do(req)
	if err != nil {
		return nil, err
	}
	defer func() { _ = resp.Body.Close() }()
	b, err := io.ReadAll(resp.Body)
	if err != nil {
		return nil, err
	}
	if resp.StatusCode/100 != 2 {
		return b, fmt.Errorf("%s: %s", resp.Status, strings.TrimSpace(string(b)))
	}
	return b, nil
}

// notFound tells an answer that the thing asked for does not exist (HTTP
// 404) from any other refusal, which stops a run.
func notFound(err error) bool {
	return err != nil && strings.Contains(err.Error(), "404 Not Found")
}

// sendJSON sends v as JSON (none when nil) and decodes a JSON answer into out.
func sendJSON(method, url string, v any, header map[string]string, out any) error {
	var body []byte
	h := map[string]string{"Accept": "application/json"}
	for k, x := range header {
		h[k] = x
	}
	if v != nil {
		var err error
		if body, err = json.Marshal(v); err != nil {
			return err
		}
		h["Content-Type"] = "application/json"
	}
	b, err := send(method, url, body, h)
	if err != nil {
		return err
	}
	if out != nil && len(bytes.TrimSpace(b)) > 0 {
		return json.Unmarshal(b, out)
	}
	return nil
}

// fileSHA256 returns a file's SHA-256 as hex.
func fileSHA256(path string) (string, error) {
	b, err := os.ReadFile(path)
	if err != nil {
		return "", err
	}
	s := sha256.Sum256(b)
	return hex.EncodeToString(s[:]), nil
}

// contentType names a picture's type by its extension.
func contentType(path string) string {
	if strings.HasSuffix(strings.ToLower(path), ".png") {
		return "image/png"
	}
	return "image/jpeg"
}
