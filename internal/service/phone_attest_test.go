// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/x509"
	"encoding/json"
	"encoding/pem"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/attest"
	"github.com/HunterEwok/cbb/internal/attest/attesttest"
	"github.com/HunterEwok/cbb/internal/group"
	"github.com/HunterEwok/cbb/internal/release"
)

// TestFFIPhoneAttest: a root phone whose app signs through the core keeps
// the Android evidence a peer sends (t 19), checks it with the core's
// checks and records what it proves when its app hands it the root key
// (manage action attest), takes the revocation list its app fetched, and
// records the peer's keys as only in hardware once the list revokes the
// chain's attestation key (docs/protocol.md, section 17, "Evidence on the
// records of 0.6"). The laptop plays the Android phone: a build for tests
// sends the evidence a file names as its own (CBB_TEST_OWN_EVIDENCE).
func TestFFIPhoneAttest(t *testing.T) {
	if os.Getenv("CBB_PHONE_ON_LINUX") == "" {
		t.Skip("CBB_PHONE_ON_LINUX is not set")
	}
	// The release root that signs the list's keys, and the attestation
	// roots in place of Google's, which the phone reads at each check.
	dir := t.TempDir()
	rootKey, err := release.GenerateSigner()
	if err != nil {
		t.Fatal(err)
	}
	statusKey, err := release.GenerateSigner()
	if err != nil {
		t.Fatal(err)
	}
	statusKeys, err := statusKey.Keys("status", release.UseStatus)
	if err != nil {
		t.Fatal(err)
	}
	rootPEM, err := release.PublicPEM(rootKey, "root-1")
	if err != nil {
		t.Fatal(err)
	}
	releaseRoots := filepath.Join(dir, "release-roots.pem")
	if err := os.WriteFile(releaseRoots, rootPEM, 0o644); err != nil {
		t.Fatal(err)
	}
	attestRoots := filepath.Join(dir, "attest-roots.pem")
	t.Setenv("CBB_RELEASE_ROOTS", releaseRoots)
	t.Setenv("CBB_TEST_ATTEST_ROOTS", attestRoots)

	var h hub
	next, in, _, laptop, _, laptopID := rootPhoneWithLaptop(t, &h)
	call := phoneCall(t, next, in)
	laptop.stop()
	member := memberKey06(t, laptop.dir)

	salt := make([]byte, 16)
	challenge, _ := attest.Challenge("", nil, salt)
	chain, root, err := attesttest.Android(member, challenge)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(attestRoots, pem.EncodeToMemory(&pem.Block{Type: "PUBLIC KEY", Bytes: root}), 0o644); err != nil {
		t.Fatal(err)
	}
	evidence, err := json.Marshal([]map[string]any{{"format": "android-key", "key": "member", "salt": salt, "chain": chain}})
	if err != nil {
		t.Fatal(err)
	}
	evidenceFile := filepath.Join(dir, "evidence.json")
	if err := os.WriteFile(evidenceFile, evidence, 0o600); err != nil {
		t.Fatal(err)
	}
	laptop.env = append(laptop.env, "CBB_TEST_OWN_EVIDENCE="+evidenceFile)
	laptop = restartService(t, &h, laptop)
	call("found", map[string]any{"key": "laptop", "addrs": []string{laptop.addr()}})
	waitUpTo(t, 30*time.Second, "the phone keeps the evidence", func() bool { return call("attest", nil)["pending"] == float64(1) })
	_, _ = fmt.Fprintln(in, `MANAGE {"action":"attest"}`)
	if got := next("MANAGED "); got != `{"ok":{"pending":0,"recorded":1}}` {
		t.Fatalf("recording the attestation: %s", got)
	}

	// The laptop takes the records and shows its keys proven.
	store := func() string {
		for _, d := range laptop.devices(t) {
			if d.ID == laptopID {
				return d.Store
			}
		}
		return ""
	}
	waitUpTo(t, 30*time.Second, "the laptop's keys are proven", func() bool { return store() == group.StoreProven })

	// The list revokes the chain's attestation key.
	ca, err := x509.ParseCertificate(chain[1])
	if err != nil {
		t.Fatal(err)
	}
	now := time.Now().UnixMilli()
	keys, err := release.Sign(release.Keys{V: 1, Type: release.TypeKeys, Seq: 1, TimeMS: now, ExpiresMS: now + 3600_000,
		Keys: statusKeys}, rootKey)
	if err != nil {
		t.Fatal(err)
	}
	status, err := release.Sign(release.Status{V: 1, Type: release.TypeStatus, Seq: 1, TimeMS: now, ExpiresMS: now + 3600_000,
		AndroidRevoked: []string{ca.SerialNumber.Text(16)}}, statusKey)
	if err != nil {
		t.Fatal(err)
	}
	if got := call("attest_status", map[string]any{"keys": keys, "status": status}); got["revoked"] != float64(1) || got["pending"] != float64(1) {
		t.Fatalf("taking the list: %v", got)
	}
	_, _ = fmt.Fprintln(in, `MANAGE {"action":"attest"}`)
	if got := next("MANAGED "); got != `{"ok":{"pending":0,"recorded":1}}` {
		t.Fatalf("recording the revoked attestation: %s", got)
	}
	waitUpTo(t, 30*time.Second, "the laptop's keys are only in hardware", func() bool { return store() == group.StoreHardware })
}

// TestFFIPhoneOwnEvidence: a phone of 0.6 sends the attestation of its own
// member key its app made (`evidence`, t 19) to each peer that connects,
// as a computer sends its TPM's; a root phone keeps it and records what it
// proves (docs/protocol.md, section 17, "Evidence on the records of 0.6").
// Both phones are phone-on-linux: the member phone runs with -keys 1, whose
// member key is the P-256 scalar of 32 bytes 9.
func TestFFIPhoneOwnEvidence(t *testing.T) {
	bin := os.Getenv("CBB_PHONE_ON_LINUX")
	if bin == "" {
		t.Skip("CBB_PHONE_ON_LINUX is not set")
	}
	dir := t.TempDir()
	attestRoots := filepath.Join(dir, "attest-roots.pem")
	t.Setenv("CBB_TEST_ATTEST_ROOTS", attestRoots)

	next, in := phoneOnLinux(t, bin, "-name", "root phone", "-group06", "-dir", filepath.Join(dir, "root"))
	next("Group ")
	call := phoneCall(t, next, in)
	_, _ = fmt.Fprintln(in, "WINDOW")
	link := next("WINDOW ")
	if !strings.HasPrefix(link, "cbb://pair?") {
		t.Fatalf("the root phone's window: %q", link)
	}
	mnext, min := phoneOnLinux(t, bin, "-name", "member phone", "-keys", "1", "-dir", filepath.Join(dir, "member"), "-join-window", link)
	mnext("Joined ")
	if got := next("WINDOW DONE "); got != "member phone" {
		t.Fatalf("the root phone's window admitted %q", got)
	}
	mcall := phoneCall(t, mnext, min)
	port := call("listen", map[string]any{"port": 0})["port"]
	mcall("found", map[string]any{"key": "root", "addrs": []string{fmt.Sprintf("127.0.0.1:%v", port)}})
	waitFor(t, "the phones connected", func() bool {
		_, _ = fmt.Fprintln(min, "PEERS")
		return mnext("PEERS ") == "1"
	})

	// The member phone's app hands its member the attestation it made.
	key, err := ecdsa.ParseRawPrivateKey(elliptic.P256(), bytes.Repeat([]byte{9}, 32))
	if err != nil {
		t.Fatal(err)
	}
	salt := make([]byte, 16)
	challenge, _ := attest.Challenge("", nil, salt)
	chain, root, err := attesttest.Android(&key.PublicKey, challenge)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(attestRoots, pem.EncodeToMemory(&pem.Block{Type: "PUBLIC KEY", Bytes: root}), 0o644); err != nil {
		t.Fatal(err)
	}
	mcall("evidence", map[string]any{"evidence": []map[string]any{{"format": "android-key", "key": "member", "salt": salt, "chain": chain}}})
	waitUpTo(t, 30*time.Second, "the root phone keeps the evidence", func() bool { return call("attest", nil)["pending"] == float64(1) })
	_, _ = fmt.Fprintln(in, `MANAGE {"action":"attest"}`)
	if got := next("MANAGED "); got != `{"ok":{"pending":0,"recorded":1}}` {
		t.Fatalf("recording the attestation: %s", got)
	}
}
