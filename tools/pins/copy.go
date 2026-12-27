// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"archive/tar"
	"bytes"
	"compress/gzip"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"net/http"
	"os"
	"os/exec"
	"path"
	"path/filepath"
	"slices"
	"strings"
)

// changedCrate is a crate copied whole under third_party with a change, which
// a patch beside it holds.
type changedCrate struct {
	name, dir string
	// left are the crate's files that the copy leaves out, and added those that
	// the crate does not have or has another text of.
	left, added []string
}

const patchFile = "cbb.patch"

var changedCrates = []changedCrate{{
	name:  "rustls",
	dir:   "core/third_party/rustls",
	left:  []string{".cargo_vcs_info.json", ".clippy.toml", "Cargo.lock", "Cargo.toml.orig", "README.md"},
	added: []string{"LICENSE", "README.md", patchFile},
}}

// maxCrate is the most that a crate may unpack to.
const maxCrate = 64 << 20

// tree is a directory's files by their path, with slashes.
type tree map[string][]byte

// check reports how the copy differs from the published crate with the patch.
func (c changedCrate) check(ctx context.Context) error {
	copied, err := c.copied()
	if err != nil {
		return err
	}
	want, err := c.published(ctx)
	if err != nil {
		return err
	}
	patch, err := os.ReadFile(filepath.Join(c.dir, patchFile))
	if err != nil {
		return err
	}
	if want, err = patched(ctx, want, patch); err != nil {
		return err
	}
	if d := differing(want, copied); len(d) > 0 {
		return fmt.Errorf("not the crate with %s: %s", patchFile, strings.Join(d, ", "))
	}
	return nil
}

// writePatch writes the patch anew from the copy.
func (c changedCrate) writePatch(ctx context.Context) error {
	copied, err := c.copied()
	if err != nil {
		return err
	}
	crate, err := c.published(ctx)
	if err != nil {
		return err
	}
	patch, err := diff(ctx, crate, copied)
	if err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(c.dir, patchFile), patch, 0o644)
}

// copied reads the copy without the files that are CBB's own.
func (c changedCrate) copied() (tree, error) {
	t, err := readTree(c.dir)
	if err != nil {
		return nil, err
	}
	for _, f := range c.added {
		delete(t, f)
	}
	return t, nil
}

// published fetches the crate of the copy's version from crates.io, checks its
// hash with the registry's, and leaves out what the copy leaves out.
func (c changedCrate) published(ctx context.Context) (tree, error) {
	manifest, err := os.ReadFile(filepath.Join(c.dir, "Cargo.toml"))
	if err != nil {
		return nil, err
	}
	version, err := packageVersion(string(manifest))
	if err != nil {
		return nil, err
	}
	var of struct {
		Version struct {
			Checksum string `json:"checksum"`
		} `json:"version"`
	}
	if err := getJSON(ctx, "https://crates.io/api/v1/crates/"+c.name+"/"+version, &of); err != nil {
		return nil, err
	}
	packed, err := getBytes(ctx, "https://static.crates.io/crates/"+c.name+"/"+c.name+"-"+version+".crate")
	if err != nil {
		return nil, err
	}
	if sum := sha256.Sum256(packed); hex.EncodeToString(sum[:]) != of.Version.Checksum {
		return nil, fmt.Errorf("the crate %s %s has another hash than the registry says", c.name, version)
	}
	t, err := unpackCrate(packed, c.name+"-"+version)
	if err != nil {
		return nil, err
	}
	for _, f := range c.left {
		delete(t, f)
	}
	return t, nil
}

// packageVersion returns the version in the [package] section of a manifest.
func packageVersion(manifest string) (string, error) {
	_, section, _ := strings.Cut("\n"+manifest, "\n[package]\n")
	section, _, _ = strings.Cut(section, "\n[")
	for line := range strings.Lines(section) {
		if v, ok := strings.CutPrefix(strings.TrimSpace(line), `version = "`); ok {
			return strings.TrimSuffix(v, `"`), nil
		}
	}
	return "", errors.New("no version in Cargo.toml")
}

func getBytes(ctx context.Context, url string) ([]byte, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("User-Agent", "cbb-pins")
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return nil, err
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("%s: %s", url, resp.Status)
	}
	return io.ReadAll(io.LimitReader(resp.Body, maxCrate))
}

// unpackCrate reads a .crate, whose files are all in the directory root.
func unpackCrate(packed []byte, root string) (tree, error) {
	z, err := gzip.NewReader(bytes.NewReader(packed))
	if err != nil {
		return nil, err
	}
	t := tree{}
	r := tar.NewReader(io.LimitReader(z, maxCrate))
	for {
		h, err := r.Next()
		if errors.Is(err, io.EOF) {
			return t, nil
		}
		if err != nil {
			return nil, err
		}
		if h.Typeflag != tar.TypeReg {
			continue
		}
		name, ok := strings.CutPrefix(path.Clean(h.Name), root+"/")
		if !ok || !filepath.IsLocal(filepath.FromSlash(name)) {
			return nil, fmt.Errorf("the crate has a file outside its directory: %q", h.Name)
		}
		if t[name], err = io.ReadAll(r); err != nil {
			return nil, err
		}
	}
}

func readTree(dir string) (tree, error) {
	t := tree{}
	err := filepath.WalkDir(dir, func(p string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		name, err := filepath.Rel(dir, p)
		if err != nil {
			return err
		}
		t[filepath.ToSlash(name)], err = os.ReadFile(p)
		return err
	})
	return t, err
}

func (t tree) write(dir string) error {
	for name, b := range t {
		p := filepath.Join(dir, filepath.FromSlash(name))
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(p, b, 0o644); err != nil {
			return err
		}
	}
	return nil
}

// differing names the files that only one tree has or that differ.
func differing(a, b tree) []string {
	var d []string
	for name, x := range a {
		if y, ok := b[name]; !ok || !bytes.Equal(x, y) {
			d = append(d, name)
		}
	}
	for name := range b {
		if _, ok := a[name]; !ok {
			d = append(d, name)
		}
	}
	slices.Sort(d)
	return d
}

// patched applies a patch to a tree with git.
func patched(ctx context.Context, t tree, patch []byte) (tree, error) {
	dir, err := os.MkdirTemp("", "cbb-pins-")
	if err != nil {
		return nil, err
	}
	defer func() { _ = os.RemoveAll(dir) }()
	if err := t.write(dir); err != nil {
		return nil, err
	}
	cmd := git(ctx, dir, "apply", "-")
	cmd.Stdin = bytes.NewReader(patch)
	if out, err := cmd.CombinedOutput(); err != nil {
		return nil, fmt.Errorf("the patch does not fit the crate: %w: %s", err, bytes.TrimSpace(out))
	}
	return readTree(dir)
}

// diff writes the patch that makes a into b.
func diff(ctx context.Context, a, b tree) ([]byte, error) {
	dir, err := os.MkdirTemp("", "cbb-pins-")
	if err != nil {
		return nil, err
	}
	defer func() { _ = os.RemoveAll(dir) }()
	if err := errors.Join(a.write(filepath.Join(dir, "a")), b.write(filepath.Join(dir, "b"))); err != nil {
		return nil, err
	}
	// The directories' names stand for git's own prefixes.
	out, err := git(ctx, dir, "diff", "--no-index", "--no-prefix", "--no-color", "--no-ext-diff", "--no-renames", "a", "b").Output()
	var exit *exec.ExitError
	if errors.As(err, &exit) && exit.ExitCode() == 1 {
		err = nil // 1 says that they differ
	}
	return out, err
}

// git runs git in a directory that belongs to no repository, whatever the
// person's own settings are.
func git(ctx context.Context, dir string, args ...string) *exec.Cmd {
	cmd := exec.CommandContext(ctx, "git", append([]string{"-c", "core.autocrlf=false", "-c", "core.safecrlf=false"}, args...)...)
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GIT_CEILING_DIRECTORIES="+filepath.Dir(dir), "GIT_CONFIG_GLOBAL="+os.DevNull, "GIT_CONFIG_NOSYSTEM=1")
	cmd.Env = slices.DeleteFunc(cmd.Env, func(v string) bool { return strings.HasPrefix(v, "GIT_DIR=") })
	return cmd
}
