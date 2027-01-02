// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package release

import (
	"encoding/base64"
	"encoding/json"
	"os"
	"path/filepath"
	"slices"
	"testing"
	"time"
)

// vapidVectors is testdata/interop/go-release-vapid.json: the public keys
// that a phone reads out of keys.json to register at a UnifiedPush
// distributor (docs/protocol.md, section 16).
type vapidVectors struct {
	Roots   []Key       `json:"roots"`
	NowMS   int64       `json:"now_ms"`
	Service string      `json:"service"`
	Cases   []vapidCase `json:"cases"`
}

type vapidCase struct {
	Name string   `json:"name"`
	Keys File     `json:"keys"`
	Seen Seen     `json:"seen"`
	OK   bool     `json:"ok"`
	List []string `json:"vapid"`
}

// points are the keys as a distributor takes them: each point, uncompressed,
// in base64url.
func points(spkis [][]byte) []string {
	out := []string{}
	for _, k := range spkis {
		out = append(out, base64.RawURLEncoding.EncodeToString(k[len(k)-65:]))
	}
	return out
}

func makeVapidVectors(t *testing.T) vapidVectors {
	root, other, rel, one, two := newSigner(t), newSigner(t), newSigner(t), newSigner(t), newSigner(t)
	v := vapidVectors{Roots: roots(root), NowMS: nowMS, Service: "cbb.tools"}
	key := func(s signer, name, use string) Key { return Key{Alg: AlgES256, Key: s.spki, Name: name, Use: use} }
	add := func(name string, by signer, age time.Duration, seen Seen, ok bool, want [][]byte, extra ...Key) {
		b := keysBody(3, nowMS-age.Milliseconds(), 90*24*time.Hour, rel)
		b.Keys = append(b.Keys, extra...)
		v.Cases = append(v.Cases, vapidCase{Name: name, Keys: sign(t, b, by), Seen: seen, OK: ok, List: points(want)})
	}
	first, second := key(one, "cbb.tools", UseVapid), key(two, "cbb.tools", UseVapid)
	push, elsewhere := key(two, "cbb.tools:8767", UsePush), key(two, "push.example", UseVapid)
	day := 24 * time.Hour
	add("one key", root, day, Seen{}, true, [][]byte{one.spki}, first)
	add("two keys while it changes", root, day, Seen{}, true, [][]byte{one.spki, two.spki}, first, second)
	add("beside the key of an older push service", root, day, Seen{KeysSeq: 3}, true, [][]byte{one.spki}, push, first)
	add("only the key of an older push service", root, day, Seen{}, true, nil, push)
	add("no push service", root, day, Seen{}, true, nil)
	add("a use that no reader knows", root, day, Seen{}, true, [][]byte{one.spki}, key(two, "cbb.tools", "later"), first)
	add("another service's key", root, day, Seen{}, true, nil, elsewhere)
	add("another root", other, day, Seen{}, false, nil, first)
	add("expired", root, 91*day, Seen{}, false, nil, first)
	add("older than one seen", root, day, Seen{KeysSeq: 4}, false, nil, first)
	return v
}

func TestVapidVectors(t *testing.T) {
	path := filepath.Join("..", "..", "testdata", "interop", "go-release-vapid.json")
	if *update {
		data, err := json.MarshalIndent(makeVapidVectors(t), "", "\t")
		if err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, append(data, '\n'), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	var v vapidVectors
	if err := json.Unmarshal(compacted(t, data), &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Cases) != 10 {
		t.Fatalf("%d cases", len(v.Cases))
	}
	for _, c := range v.Cases {
		k, err := VerifyKeys(c.Keys, v.Roots, time.UnixMilli(v.NowMS), c.Seen)
		if (err == nil) != c.OK {
			t.Errorf("%s: VerifyKeys = %v, the file says ok %v", c.Name, err, c.OK)
			continue
		}
		if got := points(k.Vapids(v.Service)); err == nil && !slices.Equal(got, c.List) {
			t.Errorf("%s: %v, the file has %v", c.Name, got, c.List)
		}
	}
}
