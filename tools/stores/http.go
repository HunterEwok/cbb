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
	"strings"
	"time"
)

// A bundle of tens of megabytes on a slow runner still fits; a stuck
// connection does not hold the release for hours.
var httpClient = &http.Client{Timeout: 15 * time.Minute}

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
