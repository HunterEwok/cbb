// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package release

import (
	"bytes"
	"encoding/json"
	"os"
	"path/filepath"
	"testing"
	"time"
)

// TestEnvelopes writes every envelope of a release.json signed now and
// reads each as a program does (docs/protocol.md, section 16, "Two
// signatures"): read whole, decoded, checked. Each is taken exactly when
// the envelope says so, and the list is the one the committed vectors
// hold, which the other languages' readers check.
func TestEnvelopes(t *testing.T) {
	root1, rk1 := newSigner(t), newSigner(t)
	day := 24 * time.Hour
	keys := sign(t, keysBody(3, nowMS-day.Milliseconds(), 90*day, rk1), root1)
	rel := sign(t, releaseBody("0.6.0", "stable"), rk1)
	ch := sign(t, channelBody("stable", 7, nowMS-1000, 30*day, rel, "0.6.0"), rk1)
	envs, err := Envelopes(func() (File, error) { return sign(t, releaseBody("0.6.0", "stable"), rk1), nil }, true)
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range envs {
		data, err := ReadAll(bytes.NewReader(e.Raw))
		var f File
		if err == nil {
			err = json.Unmarshal(data, &f)
		}
		if err == nil {
			_, _, err = Check(keys, ch, f, roots(root1), "stable", time.UnixMilli(nowMS), Seen{})
		}
		if (err == nil) != e.OK {
			t.Errorf("%s: %v, the envelope says ok %v", e.Name, err, e.OK)
		}
	}

	data, err := os.ReadFile(filepath.Join("..", "..", "testdata", "interop", "go-release-envelopes.json"))
	if err != nil {
		t.Fatal(err)
	}
	var committed envelopesFile
	if err := json.Unmarshal(compacted(t, data), &committed); err != nil {
		t.Fatal(err)
	}
	// The vectors leave out the two files of about 1 MiB.
	var small []Envelope
	for _, e := range envs {
		if len(e.Raw) < MaxFile {
			small = append(small, e)
		}
	}
	if len(small) != len(committed.Envelopes) || len(envs) != len(small)+2 {
		t.Fatalf("%d envelopes, %d of them small; the vectors hold %d", len(envs), len(small), len(committed.Envelopes))
	}
	for i, c := range committed.Envelopes {
		if small[i].Name != c.Name || small[i].OK != c.OK {
			t.Errorf("envelope %d: %q ok %v; the vectors have %q ok %v", i, small[i].Name, small[i].OK, c.Name, c.OK)
		}
	}
}

// TestStrayBits: base64 with no padding has no stray bits to set, so the
// result is not base64 at all; with padding, the last character before it
// gains a bit the decoder must refuse (RFC 4648, section 3.5).
func TestStrayBits(t *testing.T) {
	if got := strayBits("QUJD"); got != "QUJD!" {
		t.Errorf("no padding: %q", got)
	}
	if got := strayBits("QQ=="); got != "QR==" {
		t.Errorf("one byte: %q", got)
	}
	if got := strayBits("QUI="); got != "QUJ=" {
		t.Errorf("two bytes: %q", got)
	}
}
