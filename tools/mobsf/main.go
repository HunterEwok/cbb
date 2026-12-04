// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command mobsf scans the Android apps' APKs with a running MobSF (Mobile
// Security Framework) through its REST API, as CI's mobsf job does
// (docs/testing.md, "MobSF"):
//
//	mobsf [-url http://localhost:8000] [-exceptions exceptions.toml] [-out DIR] APP.apk...
//
// The API key comes from MOBSF_API_KEY. Each APK is uploaded and scanned
// statically; its report and scorecard go to DIR. A finding of high
// severity fails the run unless exceptions.toml lists it (kind mobsf, its
// key as what, with a reason); a listed finding no APK shows any more fails
// it too, so the list stays current. A finding's key is its section and
// what names it: "code RULE FILE" for a rule in a file of the code,
// "manifest RULE COMPONENT", "network DESCRIPTION", "certificate TITLE" and
// "binary LIBRARY CHECK", where LIBRARY is the library's path with its
// processor as * and without the hash Cargo puts in a name
// ("lib/*/libgotatun.so"), so that one key covers the four processors and
// a new build.
package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"maps"
	"mime/multipart"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"sort"
	"strings"
	"time"

	"github.com/BurntSushi/toml"
)

func main() {
	if err := run(os.Args[1:], os.Stdout); err != nil {
		fmt.Fprintln(os.Stderr, "mobsf:", err)
		os.Exit(1)
	}
}

func run(args []string, out io.Writer) error {
	fs := flag.NewFlagSet("mobsf", flag.ContinueOnError)
	base := fs.String("url", "http://localhost:8000", "MobSF's address")
	exceptions := fs.String("exceptions", "exceptions.toml", "the list of accepted findings (kind mobsf)")
	dir := fs.String("out", "", "where the reports are written (none when empty)")
	wait := fs.Duration("wait", 3*time.Minute, "how long to wait for MobSF to answer")
	if err := fs.Parse(args); err != nil {
		return err
	}
	if fs.NArg() == 0 {
		return errors.New("usage: mobsf [-url URL] [-exceptions FILE] [-out DIR] APP.apk [APP.apk]")
	}
	key := os.Getenv("MOBSF_API_KEY")
	if key == "" {
		return errors.New("MOBSF_API_KEY is not set")
	}
	accepted, err := readAccepted(*exceptions)
	if err != nil {
		return err
	}
	c := &client{base: strings.TrimSuffix(*base, "/"), key: key, http: &http.Client{Timeout: 15 * time.Minute}}
	if err := c.ready(*wait); err != nil {
		return err
	}
	seen := map[string]bool{}
	unlisted := map[string]bool{}
	for _, apk := range fs.Args() {
		report, score, err := c.scan(apk)
		if err != nil {
			return fmt.Errorf("%s: %w", apk, err)
		}
		if *dir != "" {
			name := strings.TrimSuffix(filepath.Base(apk), ".apk")
			for suffix, data := range map[string][]byte{".report.json": report, ".scorecard.json": score} {
				if err := os.WriteFile(filepath.Join(*dir, name+suffix), data, 0o644); err != nil {
					return err
				}
			}
		}
		found, err := highFindings(report)
		if err != nil {
			return fmt.Errorf("%s: %w", apk, err)
		}
		_, _ = fmt.Fprintf(out, "%s: %d finding(s) of high severity\n", apk, len(found))
		for _, f := range found {
			seen[f] = true
			mark := "accepted"
			if !accepted[f] {
				mark = "NOT LISTED"
				unlisted[f] = true
			}
			_, _ = fmt.Fprintf(out, "  %s: %s\n", mark, f)
		}
	}
	var gone []string
	for f := range accepted {
		if !seen[f] {
			gone = append(gone, f)
		}
	}
	sort.Strings(gone)
	var problems []string
	for _, f := range slices.Sorted(maps.Keys(unlisted)) {
		problems = append(problems, "a finding of high severity that exceptions.toml does not list: "+f)
	}
	for _, f := range gone {
		problems = append(problems, "exceptions.toml lists a finding no APK shows any more; remove it: "+f)
	}
	if len(problems) > 0 {
		return errors.New(strings.Join(problems, "\n"))
	}
	return nil
}

// readAccepted reads the keys of the findings exceptions.toml accepts.
func readAccepted(path string) (map[string]bool, error) {
	var doc struct {
		Exception []struct {
			Kind   string `toml:"kind"`
			What   string `toml:"what"`
			Reason string `toml:"reason"`
		} `toml:"exception"`
	}
	if _, err := toml.DecodeFile(path, &doc); err != nil {
		return nil, err
	}
	out := map[string]bool{}
	for _, e := range doc.Exception {
		if e.Kind == "mobsf" {
			out[e.What] = true
		}
	}
	return out, nil
}

type client struct {
	base, key string
	http      *http.Client
}

// ready waits until MobSF answers.
func (c *client) ready(wait time.Duration) error {
	end := time.Now().Add(wait)
	for {
		resp, err := c.http.Get(c.base + "/")
		if err == nil {
			_ = resp.Body.Close()
			if resp.StatusCode == http.StatusOK {
				return nil
			}
		}
		if time.Now().After(end) {
			return fmt.Errorf("MobSF at %s did not answer within %s", c.base, wait)
		}
		time.Sleep(2 * time.Second)
	}
}

// scan uploads the APK, scans it and returns its report and scorecard.
func (c *client) scan(apk string) (report, score []byte, err error) {
	data, err := os.ReadFile(apk)
	if err != nil {
		return nil, nil, err
	}
	var body bytes.Buffer
	w := multipart.NewWriter(&body)
	part, err := w.CreateFormFile("file", filepath.Base(apk))
	if err != nil {
		return nil, nil, err
	}
	if _, err := part.Write(data); err != nil {
		return nil, nil, err
	}
	if err := w.Close(); err != nil {
		return nil, nil, err
	}
	up, err := c.post("/api/v1/upload", w.FormDataContentType(), &body)
	if err != nil {
		return nil, nil, err
	}
	var uploaded struct {
		Hash string `json:"hash"`
	}
	if err := json.Unmarshal(up, &uploaded); err != nil || uploaded.Hash == "" {
		return nil, nil, fmt.Errorf("the upload's answer names no hash: %.200s", up)
	}
	form := url.Values{"hash": {uploaded.Hash}}.Encode()
	if report, err = c.post("/api/v1/scan", "application/x-www-form-urlencoded", strings.NewReader(form)); err != nil {
		return nil, nil, err
	}
	if score, err = c.post("/api/v1/scorecard", "application/x-www-form-urlencoded", strings.NewReader(form)); err != nil {
		return nil, nil, err
	}
	return report, score, nil
}

func (c *client) post(path, contentType string, body io.Reader) ([]byte, error) {
	req, err := http.NewRequest(http.MethodPost, c.base+path, body)
	if err != nil {
		return nil, err
	}
	req.Header.Set("Authorization", c.key)
	req.Header.Set("Content-Type", contentType)
	resp, err := c.http.Do(req)
	if err != nil {
		return nil, err
	}
	defer func() { _ = resp.Body.Close() }()
	data, err := io.ReadAll(resp.Body)
	if err != nil {
		return nil, err
	}
	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("%s: %s: %.300s", path, resp.Status, data)
	}
	return data, nil
}

// highFindings returns the keys of a report's findings of high severity,
// sorted, each once.
func highFindings(report []byte) ([]string, error) {
	var r struct {
		Code struct {
			Findings map[string]struct {
				Files    map[string]any `json:"files"`
				Metadata struct {
					Severity string `json:"severity"`
				} `json:"metadata"`
			} `json:"findings"`
		} `json:"code_analysis"`
		Manifest struct {
			Findings []struct {
				Rule      string   `json:"rule"`
				Severity  string   `json:"severity"`
				Component []string `json:"component"`
				Title     string   `json:"title"`
			} `json:"manifest_findings"`
		} `json:"manifest_analysis"`
		Network struct {
			Findings []struct {
				Description string `json:"description"`
				Severity    string `json:"severity"`
			} `json:"network_findings"`
		} `json:"network_security"`
		Certificate struct {
			Findings [][]string `json:"certificate_findings"`
		} `json:"certificate_analysis"`
		Binary []map[string]json.RawMessage `json:"binary_analysis"`
	}
	if err := json.Unmarshal(report, &r); err != nil {
		return nil, fmt.Errorf("the report does not read: %w", err)
	}
	var out []string
	add := func(parts ...string) { out = append(out, strings.Join(parts, " ")) }
	for rule, f := range r.Code.Findings {
		if f.Metadata.Severity == "high" {
			for file := range f.Files {
				add("code", rule, file)
			}
		}
	}
	for _, f := range r.Manifest.Findings {
		if f.Severity == "high" {
			what := strings.Join(f.Component, " ")
			if what == "" {
				what = f.Title
			}
			add("manifest", f.Rule, what)
		}
	}
	for _, f := range r.Network.Findings {
		if f.Severity == "high" {
			add("network", f.Description)
		}
	}
	for _, f := range r.Certificate.Findings {
		if len(f) == 3 && f[0] == "high" {
			add("certificate", f[2])
		}
	}
	for _, lib := range r.Binary {
		var name string
		_ = json.Unmarshal(lib["name"], &name)
		name = libraryName(name)
		for check, raw := range lib {
			var v struct {
				Severity string `json:"severity"`
			}
			if json.Unmarshal(raw, &v) == nil && v.Severity == "high" {
				add("binary", name, check)
			}
		}
	}
	sort.Strings(out)
	return slices.Compact(out), nil
}

var (
	abiDir    = regexp.MustCompile(`^lib/[^/]+/`)
	cargoHash = regexp.MustCompile(`-[0-9a-f]{16}(\.so)$`)
)

// libraryName is a library's path without its processor and Cargo's hash.
func libraryName(path string) string {
	return cargoHash.ReplaceAllString(abiDir.ReplaceAllString(path, "lib/*/"), "$1")
}
