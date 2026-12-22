// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"os"
	"path/filepath"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/release"
)

// releaseSigner signs releases under a root of its own, as
// tools/release-sign drill does.
type releaseSigner struct {
	root, key release.Signer
	keysSeq   uint64 // the seq of the keys.json it signs; 1 when 0
}

func newReleaseSigner(t *testing.T) *releaseSigner {
	t.Helper()
	var s releaseSigner
	var err error
	if s.root, err = release.GenerateSigner(); err != nil {
		t.Fatal(err)
	}
	if s.key, err = release.GenerateSigner(); err != nil {
		t.Fatal(err)
	}
	return &s
}

// rootsPEM is the signer's root as roots.pem pins one.
func (s *releaseSigner) rootsPEM(t *testing.T) []byte {
	t.Helper()
	p, err := release.PublicPEM(s.root, "root-1")
	if err != nil {
		t.Fatal(err)
	}
	return p
}

// keys are the release key's entries of keys.json.
func (s *releaseSigner) keys(t *testing.T) []release.Key {
	t.Helper()
	k, err := s.key.Keys("test", "")
	if err != nil {
		t.Fatal(err)
	}
	return k
}

// rootsEnv writes the signer's root as the PEM file CBB_RELEASE_ROOTS
// names and returns the variable.
func (s *releaseSigner) rootsEnv(t *testing.T) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "roots.pem")
	if err := os.WriteFile(path, s.rootsPEM(t), 0o644); err != nil {
		t.Fatal(err)
	}
	return "CBB_RELEASE_ROOTS=" + path
}

// sign returns the signed files of version on the stable channel at seq.
func (s *releaseSigner) sign(t *testing.T, version string, seq uint64) *control.Release {
	t.Helper()
	return s.signArchive(t, version, seq, []byte{0})
}

// signArchive is sign with data as the release's archive.
func (s *releaseSigner) signArchive(t *testing.T, version string, seq uint64, data []byte) *control.Release {
	t.Helper()
	at := time.Now().Add(-time.Minute).UnixMilli()
	life := (30 * 24 * time.Hour).Milliseconds()
	keys, err := release.Sign(release.Keys{V: 1, Type: release.TypeKeys, Seq: max(s.keysSeq, 1), TimeMS: at, ExpiresMS: at + life,
		Keys: s.keys(t)}, s.root)
	if err != nil {
		t.Fatal(err)
	}
	rel, err := release.Sign(release.Release{V: 1, Type: release.TypeRelease, Version: version, Channel: "stable", TimeMS: at,
		Files: []release.Asset{{Name: "cbb-linux-amd64.tar.gz", Size: int64(len(data)), SHA256: hexSum(data)}}}, s.key)
	if err != nil {
		t.Fatal(err)
	}
	h := rel.Hash()
	ch, err := release.Sign(release.Channel{V: 1, Type: release.TypeChannel, Channel: "stable", Seq: seq, TimeMS: at,
		ExpiresMS: at + life, Release: version, ReleaseSHA256: hex.EncodeToString(h[:])}, s.key)
	if err != nil {
		t.Fatal(err)
	}
	return &control.Release{Keys: keys, Channel: ch, Release: rel}
}

// TestReleaseSpreads: the service takes the signed release cbb update hands
// it, keeps it across a restart, and takes no older or forged one, nor one
// under other roots.
func TestReleaseSpreads(t *testing.T) {
	signer := newReleaseSigner(t)
	pi := startInGroup(t, "pi", signer.rootsEnv(t))
	hand := func(r *control.Release) error {
		_, err := pi.do(t, control.Header{Op: control.OpRelease}, releaseJSON(t, r))
		return err
	}
	if err := hand(signer.sign(t, "0.6.1", 2)); err != nil {
		t.Fatal(err)
	}
	if st := pi.status(t); st.Release != "0.6.1" || st.Update != "" {
		// A development build is offered nothing.
		t.Errorf("pi holds %q, offers %q", st.Release, st.Update)
	}
	if err := hand(signer.sign(t, "0.6.0", 1)); err == nil {
		t.Error("pi took an older channel file")
	}
	forged := signer.sign(t, "0.6.2", 3)
	forged.Release.Sigs[1].Sig[len(forged.Release.Sigs[1].Sig)-1] ^= 1
	if err := hand(forged); err == nil {
		t.Error("pi took a forged release")
	}
	if err := hand(newReleaseSigner(t).sign(t, "0.6.2", 3)); err == nil {
		t.Error("pi took a release under other roots")
	}
	pi = restartService(t, pi)
	if got := pi.status(t).Release; got != "0.6.1" {
		t.Errorf("pi holds %q after the refused ones and a restart", got)
	}
}

// TestReleaseUnderNewKeys: a release under a newer keys.json, which only a
// root signs, is newer than the one held whatever its channel file's seq, so
// a channel file signed as far ahead as a device takes holds it only until
// the root signs keys.json again.
func TestReleaseUnderNewKeys(t *testing.T) {
	signer := newReleaseSigner(t)
	pi := startInGroup(t, "pi", signer.rootsEnv(t))
	pi.must(t, control.Header{Op: control.OpRelease}, releaseJSON(t, signer.sign(t, "0.6.1", release.MaxSeqStep)))
	signer.keysSeq = 2
	pi.must(t, control.Header{Op: control.OpRelease}, releaseJSON(t, signer.sign(t, "0.6.2", 1)))
	if got := pi.status(t).Release; got != "0.6.2" {
		t.Errorf("pi holds %q under a newer keys.json", got)
	}
	signer.keysSeq = 1
	if _, err := pi.do(t, control.Header{Op: control.OpRelease}, releaseJSON(t, signer.sign(t, "0.6.3", release.MaxSeqStep+1))); err == nil {
		t.Error("pi took a release under an older keys.json")
	}
}

// TestReleaseArchives: the service keeps the archive cbb update installed
// and hands it out again; a file the release does not list and a short one
// are refused, and a newer release drops it.
func TestReleaseArchives(t *testing.T) {
	signer := newReleaseSigner(t)
	pi := startInGroup(t, "pi", signer.rootsEnv(t))
	data := bytes.Repeat([]byte("cbb 0.6.1 "), 300_000) // three chunks of the control socket
	sum := hexSum(data)
	pi.must(t, control.Header{Op: control.OpRelease}, releaseJSON(t, signer.signArchive(t, "0.6.1", 2, data)))
	if _, err := getArchive(t, pi, sum); err == nil {
		t.Fatal("pi gave an archive it does not hold")
	}
	if err := putArchive(t, pi, hexSum([]byte("other")), []byte("other")); err == nil {
		t.Error("pi took a file the release does not list")
	}
	if err := putArchive(t, pi, sum, data[1:]); err == nil {
		t.Error("pi took a short archive")
	}
	if err := putArchive(t, pi, sum, data); err != nil {
		t.Fatal(err)
	}
	got, err := getArchive(t, pi, sum)
	if err != nil || !bytes.Equal(got, data) {
		t.Fatalf("pi gave %d bytes, %v", len(got), err)
	}
	if m := pi.must(t, control.Header{Op: control.OpReleaseWant}, ""); string(m.Payload) != "null" {
		t.Errorf("pi wants %q", m.Payload)
	}
	pi.must(t, control.Header{Op: control.OpRelease}, releaseJSON(t, signer.sign(t, "0.6.2", 3)))
	if left, err := os.ReadDir(filepath.Join(pi.dir, "release-files")); err != nil || len(left) != 0 {
		t.Errorf("pi keeps %v of 0.6.1, %v", left, err)
	}
}

// putArchive hands s an archive as cbb update does after an install.
func putArchive(t *testing.T, s *testService, sum string, data []byte) error {
	t.Helper()
	c := s.dial(t)
	defer func() { _ = c.Close() }()
	if err := c.Send(&control.Message{Header: control.Header{Op: control.OpReleaseFile, Value: sum, Part: &control.Part{Size: int64(len(data))}}}); err != nil {
		return err
	}
	for len(data) > 0 {
		n := min(len(data), 1<<20)
		if err := c.Send(&control.Message{Header: control.Header{Op: control.OpData}, Payload: data[:n]}); err != nil {
			return err
		}
		data = data[n:]
	}
	_, err := c.Receive()
	return err
}

// getArchive asks s for an archive as cbb update does before downloading.
func getArchive(t *testing.T, s *testService, sum string) ([]byte, error) {
	t.Helper()
	c := s.dial(t)
	defer func() { _ = c.Close() }()
	m, err := c.Do(&control.Message{Header: control.Header{Op: control.OpReleaseGet, Value: sum}})
	if err != nil {
		return nil, err
	}
	var out []byte
	for !m.Done {
		if m, err = c.Receive(); err != nil {
			return nil, err
		}
		out = append(out, m.Payload...)
	}
	return out, nil
}

func hexSum(data []byte) string {
	h := sha256.Sum256(data)
	return hex.EncodeToString(h[:])
}

func releaseJSON(t *testing.T, r *control.Release) string {
	t.Helper()
	data, err := json.Marshal(r)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}
