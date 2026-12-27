// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bufio"
	"bytes"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"math/rand/v2"
	"os"
	"path/filepath"
	"sort"
)

// A Case is one line of the corpus.
type Case struct {
	Kind string `json:"kind"`
	Body []byte `json:"body,omitempty"`
}

// A vector is a body of strict-generated-*.json or strict-files.json.
type vector struct {
	Body  []byte `json:"body"`
	Pad   int    `json:"pad"`
	PadAt int    `json:"pad_at"`
	Kind  string `json:"kind"`
}

func (v vector) full() []byte {
	if v.Pad == 0 {
		return v.Body
	}
	b := append([]byte{}, v.Body[:v.PadAt]...)
	b = append(b, bytes.Repeat([]byte("a"), v.Pad)...)
	return append(b, v.Body[v.PadAt:]...)
}

// seeds reads the bodies the corpus starts from, by kind.
func seeds(dir string) ([]Case, error) {
	var out []Case
	load := func(file string) (map[string][]vector, error) {
		data, err := os.ReadFile(filepath.Join(dir, file))
		if err != nil {
			return nil, err
		}
		var v map[string][]vector
		if err := json.Unmarshal(data, &v); err != nil {
			return nil, fmt.Errorf("%s: %w", file, err)
		}
		return v, nil
	}
	take := func(file string, v map[string][]vector, sections map[string]string) error {
		names := make([]string, 0, len(sections))
		for s := range sections {
			names = append(names, s)
		}
		sort.Strings(names)
		for _, s := range names {
			if len(v[s]) == 0 {
				return fmt.Errorf("%s: no %s", file, s)
			}
			for _, c := range v[s] {
				kind := sections[s]
				if kind == "" {
					kind = c.Kind
				}
				out = append(out, Case{Kind: kind, Body: c.full()})
			}
		}
		return nil
	}
	read := func(file string, sections map[string]string) error {
		v, err := load(file)
		if err != nil {
			return err
		}
		return take(file, v, sections)
	}
	// The generated vectors, in as many files as they take.
	generated := map[string][]vector{}
	for i := 1; ; i++ {
		v, err := load(fmt.Sprintf("strict-generated-%d.json", i))
		if errors.Is(err, fs.ErrNotExist) && i > 1 {
			break
		}
		if err != nil {
			return nil, err
		}
		for s, l := range v {
			generated[s] = append(generated[s], l...)
		}
	}
	if err := take("strict-generated-*.json", generated, map[string]string{"manifests": "manifest"}); err != nil {
		return nil, err
	}
	if err := read("strict-files.json", map[string]string{"releases": ""}); err != nil {
		return nil, err
	}
	return out, nil
}

// maxSeed is the size of the largest body the corpus changes.
const maxSeed = 9 << 10

// generate returns the corpus: every seed body as it is and n changed
// bodies, from the seed.
func generate(dir string, seed uint64, n int) ([]Case, error) {
	base, err := seeds(dir)
	if err != nil {
		return nil, err
	}
	r := rand.New(rand.NewPCG(seed, seed^0x9e3779b97f4a7c15))
	m := mutator{r: r}
	out := append([]Case{}, base...)
	seen := map[string]bool{}
	for _, c := range base {
		seen[c.Kind+"\x00"+string(c.Body)] = true
	}
	// Each kind as often as the others, from its bodies of a few
	// kilobytes at most: the long ones are in the corpus as they are.
	byKind := map[string][]Case{}
	var kinds []string
	for _, c := range base {
		if len(c.Body) > maxSeed {
			continue
		}
		if byKind[c.Kind] == nil {
			kinds = append(kinds, c.Kind)
		}
		byKind[c.Kind] = append(byKind[c.Kind], c)
	}
	for tries := 0; len(out) < len(base)+n && tries < 4*n; tries++ {
		l := byKind[kinds[r.IntN(len(kinds))]]
		c := l[r.IntN(len(l))]
		body := c.Body
		for k := 1 + r.IntN(3); k > 0; k-- {
			body = m.mutate(body)
		}
		key := c.Kind + "\x00" + string(body)
		if seen[key] {
			continue
		}
		seen[key] = true
		out = append(out, Case{Kind: c.Kind, Body: body})
	}
	return out, nil
}

// writeCorpus writes the cases one to a line.
func writeCorpus(path string, cases []Case) (err error) {
	f := os.Stdout
	if path != "" {
		if f, err = os.Create(path); err != nil {
			return err
		}
		defer func() { err = errors.Join(err, f.Close()) }()
	}
	w := bufio.NewWriter(f)
	for _, c := range cases {
		line, err := json.Marshal(c)
		if err != nil {
			return err
		}
		// A bufio.Writer keeps its first error, which Flush returns.
		_, _ = w.Write(append(line, '\n'))
	}
	return w.Flush()
}

// readCorpus reads a corpus that writeCorpus wrote.
func readCorpus(path string) ([]Case, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var out []Case
	for i, line := range bytes.Split(bytes.TrimRight(data, "\n"), []byte("\n")) {
		var c Case
		if err := json.Unmarshal(line, &c); err != nil {
			return nil, fmt.Errorf("%s:%d: %w", path, i+1, err)
		}
		out = append(out, c)
	}
	return out, nil
}

var b64 = base64.StdEncoding

// fuzzTargets names the cargo fuzz target of each kind of body.
var fuzzTargets = map[string]string{
	"manifest": "wire",
	"keys":     "release", "release": "release", "channel": "release",
}

// writeSeeds writes every seed body to out/<target>/<n>.
func writeSeeds(dir, out string) error {
	base, err := seeds(dir)
	if err != nil {
		return err
	}
	n := map[string]int{}
	for _, c := range base {
		t := fuzzTargets[c.Kind]
		if t == "" || len(c.Body) > maxSeed {
			continue
		}
		if err := os.MkdirAll(filepath.Join(out, t), 0o755); err != nil {
			return err
		}
		n[t]++
		if err := os.WriteFile(filepath.Join(out, t, fmt.Sprint(n[t])), c.Body, 0o644); err != nil {
			return err
		}
	}
	if err := writeSheetSeeds(filepath.Join(filepath.Dir(dir), "sheet", "vectors.json"), out); err != nil {
		return err
	}
	if err := writeAnnouncementSeeds(filepath.Join(filepath.Dir(dir), "bus", "recognition.json"), filepath.Join(out, "announcement")); err != nil {
		return err
	}
	if err := writeMessageSeeds(filepath.Join(filepath.Dir(dir), "bus", "state.json"), filepath.Join(out, "message")); err != nil {
		return err
	}
	if err := writeChainSeeds(filepath.Join(out, "chain")); err != nil {
		return err
	}
	return writeAPISeeds(dir, filepath.Join(out, "api"), base)
}

// chains are texts compressed with Brotli behind their length in two bytes: one
// text repeated, and words of Brotli's dictionary with others.
var chains = []string{
	"05781b7705f825c20a19c3ea81774c4912",
	"028e1b8d02c0e448cf69bd2d05dfc15a681302ddb75340c8c581c3ef964806230c2d520829a81b2e3bd12b3697cc33c6" +
		"b000d125c61441bc8b6f435d0f55091be8d282c59250c68554264a870687063289cf3cc5b19c40df66f5ef3f031989a5" +
		"3321e242d9f6a4995f231bc0705c51a16eed6445a6e2941f8831b29f53bc9ddd7605e1d3cd4d3c38f63624fa7c3a6b12" +
		"6e6de78066ee3e4358b5eef986d3a73d32c8213f8929592576abb112ae63e405",
}

// writeChainSeeds writes the seeds of the reader of compressed certificates.
func writeChainSeeds(out string) error {
	if err := os.MkdirAll(out, 0o755); err != nil {
		return err
	}
	for i, s := range chains {
		b, err := hex.DecodeString(s)
		if err != nil {
			return err
		}
		if err := os.WriteFile(filepath.Join(out, fmt.Sprint(i+1)), b, 0o644); err != nil {
			return err
		}
	}
	return nil
}

// writeAnnouncementSeeds writes the seeds of the announcements' reader from
// the vectors at path: a line with the name, then a TXT record with the
// version and the marks.
func writeAnnouncementSeeds(path, out string) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	var v struct {
		Marks []struct{ Name, Text string } `json:"marks"`
	}
	if err := json.Unmarshal(data, &v); err != nil {
		return err
	}
	if err := os.MkdirAll(out, 0o755); err != nil {
		return err
	}
	for i, m := range v.Marks {
		if len(m.Text) != 64 {
			return fmt.Errorf("%s: marks of %d characters", path, len(m.Text))
		}
		// Each string of a TXT record has its length before it.
		seed := []byte(m.Name + "\n" + "\x03v=3" + "\x42m=" + m.Text)
		if err := os.WriteFile(filepath.Join(out, fmt.Sprint(i+1)), seed, 0o644); err != nil {
			return err
		}
	}
	return nil
}

// stateProtocol is the place of the protocol of a device's state in PROTOCOLS
// (core/src/bus/message.rs).
const stateProtocol = 1

// writeMessageSeeds writes the seeds of the reader of messages between
// devices: the examples of a device's state at path, each after the place of
// its protocol among the core's.
func writeMessageSeeds(path, out string) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	var v []struct{ Message string }
	if err := json.Unmarshal(data, &v); err != nil {
		return err
	}
	if err := os.MkdirAll(out, 0o755); err != nil {
		return err
	}
	for i, m := range v {
		b, err := hex.DecodeString(m.Message)
		if err != nil {
			return err
		}
		if err := os.WriteFile(filepath.Join(out, fmt.Sprint(i+1)), append([]byte{stateProtocol}, b...), 0o644); err != nil {
			return err
		}
	}
	return nil
}

// writeSheetSeeds writes the seeds of the recovery sheet's readers from the
// vectors at path: sheet (each sheet's text and QR code, and the inputs read
// and refused) and yubikey_object (the objects sealed and refused).
func writeSheetSeeds(path, out string) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	var v struct {
		Take []struct {
			Text string `json:"text"`
			QR   string `json:"qr"`
		} `json:"take"`
		Read   []struct{ Input string } `json:"read"`
		Refuse []struct{ Input string } `json:"refuse"`
		Yubi   struct {
			Take   []struct{ Object string } `json:"take"`
			Refuse []struct{ Object string } `json:"refuse"`
		} `json:"yubikey"`
	}
	if err := json.Unmarshal(data, &v); err != nil {
		return err
	}
	seeds := map[string][][]byte{}
	add := func(target string, b []byte) { seeds[target] = append(seeds[target], b) }
	for _, t := range v.Take {
		add("sheet", []byte(t.Text))
		add("sheet", []byte(t.QR))
	}
	for _, t := range append(v.Read, v.Refuse...) {
		add("sheet", []byte(t.Input))
	}
	for _, o := range append(v.Yubi.Take, v.Yubi.Refuse...) {
		b, err := hex.DecodeString(o.Object)
		if err != nil {
			return err
		}
		add("yubikey_object", b)
	}
	for target, list := range seeds {
		if err := os.MkdirAll(filepath.Join(out, target), 0o755); err != nil {
			return err
		}
		for i, b := range list {
			if err := os.WriteFile(filepath.Join(out, target, fmt.Sprint(i+1)), b, 0o644); err != nil {
				return err
			}
		}
	}
	return nil
}

// writeAPISeeds writes the seeds of the cargo fuzz target api, requests to
// the core's entry point (docs/core-api.md): the version, and each body of
// the corpus's seeds of a kind parse_body reads.
func writeAPISeeds(dir, out string, base []Case) error {
	var reqs [][]byte
	add := func(op string, args any) error {
		b, err := json.Marshal(map[string]any{"abi": 1, "op": op, "args": args})
		if err != nil {
			return err
		}
		reqs = append(reqs, b)
		return nil
	}
	if err := add("version", nil); err != nil {
		return err
	}
	bodies := map[string]int{}
	for _, c := range base {
		if len(c.Body) > maxSeed || bodies[c.Kind] >= 50 {
			continue
		}
		bodies[c.Kind]++
		if err := add("parse_body", map[string]any{"kind": c.Kind, "body": c.Body}); err != nil {
			return err
		}
	}
	if err := os.MkdirAll(out, 0o755); err != nil {
		return err
	}
	for i, r := range reqs {
		if err := os.WriteFile(filepath.Join(out, fmt.Sprint(i+1)), r, 0o644); err != nil {
			return err
		}
	}
	return nil
}
