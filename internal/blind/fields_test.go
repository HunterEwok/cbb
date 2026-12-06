// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package blind

import (
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"errors"
	"math/big"
	"slices"
	"testing"
)

// TestCredentialFieldRules signs credentials with one field broken each,
// so the signature holds and the field is what fails, and checks the rule
// the server names: the core's names (core/src/blind/credential.rs), one
// per kind and field.
func TestCredentialFieldRules(t *testing.T) {
	key, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	es := func(p []byte) Value { return Array(Uint(AlgES256), Bytes(p)) }
	signer := es(Point(&key.PublicKey))
	hashes := func(n int) Value {
		a := make([]Value, n)
		for i := range a {
			a[i] = Bytes(make([]byte, 32))
		}
		return Array(a...)
	}
	base := func(kind uint64) []Pair {
		return []Pair{P(1, Uint(kind)), P(2, Bytes(make([]byte, 16))), P(3, signer), P(4, Uint(1)), P(7, Uint(1<<50))}
	}
	period := func() []Pair { return append(base(TypePeriod), P(10, Bytes(make([]byte, 16))), P(11, signer)) }
	set := func(m []Pair, k uint16, v Value) []Pair {
		out := append([]Pair(nil), m...)
		for i := range out {
			if out[i].Key == k {
				out[i].Value = v
				return out
			}
		}
		return append(out, P(k, v))
	}
	drop := func(m []Pair, k uint16) []Pair {
		var out []Pair
		for _, p := range m {
			if p.Key != k {
				out = append(out, p)
			}
		}
		return out
	}
	sign := func(m []Pair) []byte {
		// Canonical CBOR: the keys in order.
		slices.SortFunc(m, func(a, b Pair) int { return int(a.Key) - int(b.Key) })
		body := Encode(Map(m...))
		sig, err := SignES256(key, LabelCredential, body)
		if err != nil {
			t.Fatal(err)
		}
		env := []Value{Bytes(body), Bytes(sig)}
		if slices.ContainsFunc(m, func(p Pair) bool { return p.Key == fieldSigner2 }) {
			env = append(env, Bytes([]byte{1})) // the second signature its signer needs
		}
		return Encode(Array(env...))
	}
	if _, err := ReadCredential(sign(period())); err != nil {
		t.Fatalf("the valid period credential: %v", err)
	}
	for _, c := range []struct {
		name, rule string
		m          []Pair
	}{
		{"no type", "credentials/type", drop(period(), 1)},
		{"a type that is text", "credentials/type", set(period(), 1, Text("period"))},
		{"type 9", "credentials/type", set(period(), 1, Uint(9))},
		{"a second signer of 31 bytes", "credentials/signer2", set(period(), fieldSigner2, Bytes(make([]byte, 31)))},
		{"a group of 15 bytes", "credentials/group", set(period(), 2, Bytes(make([]byte, 15)))},
		{"no signer", "credentials/signer", drop(period(), 3)},
		{"a signer of another algorithm", "credentials/signer", set(period(), 3, Array(Uint(9), Bytes(Point(&key.PublicKey))))},
		{"version 0", "credentials/version", set(period(), 4, Uint(0))},
		{"no expiry", "credentials/expires", drop(period(), 7)},
		{"a tag of 15 bytes", "credentials/period/tag", set(period(), 10, Bytes(make([]byte, 15)))},
		{"no period key", "credentials/period/key", drop(period(), 11)},
		{"a period key that is text", "credentials/period/key", set(period(), 11, Text("key"))},
		{"a server credential with no tag", "credentials/server/tag", drop(set(period(), 1, Uint(TypeServer)), 10)},
		{"a period credential with hubs", "credentials/hubs/hubs", set(period(), 12, hashes(8))},
		{"a hubs credential with a tag", "credentials/hubs/tag", append(base(TypeHubs), P(10, Bytes(make([]byte, 16))))},
		{"a hubs credential with 7 hubs", "credentials/hubs/hubs", append(base(TypeHubs), P(12, hashes(7)), P(13, hashes(4)))},
		{"a hubs credential with 3 admins", "credentials/hubs/admins", append(base(TypeHubs), P(12, hashes(8)), P(13, hashes(3)))},
		{"a hub that is no hash", "credentials/hubs/hubs", append(base(TypeHubs), P(12, Array(append(hashes(7).Array, Uint(1))...)), P(13, hashes(4)))},
		{"a members credential with a key", "credentials/members/key", append(base(TypeMembers), P(11, signer))},
		{"a members credential with no list", "credentials/members/members", base(TypeMembers)},
		{"a field of a later version", string(RuleCritical), set(period(), 20, Uint(1))},
	} {
		_, err := ReadCredential(sign(c.m))
		if ruleOf(err) != c.rule {
			t.Errorf("%s: %v, want %s", c.name, err, c.rule)
		}
	}
	if _, err := SignCredential(Credential{Kind: 9}, key); err == nil {
		t.Error("a credential of kind 9 written")
	}
	other, err := ecdsa.GenerateKey(elliptic.P384(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := SignCredential(Credential{Kind: TypeMembers}, other); err == nil {
		t.Error("a credential signed with a P-384 key")
	}
}

// TestEnvelopeRules: an envelope is [body, sig] or [body, sig, sig2] of
// byte strings, its body a map no larger than the limit, the third entry
// there exactly when the body names a second signer, and a second
// signature at most 8 KiB, 32 KiB for a recovery head (docs/format.md);
// an ES256 signature has 64 bytes, r and s in range and s low, by a key
// that is an uncompressed P-256 point.
func TestEnvelopeRules(t *testing.T) {
	body := Encode(Map(P(1, Uint(TypeMembers))))
	sig := make([]byte, 64)
	for _, c := range []struct {
		name string
		rule Rule
		v    Value
	}{
		{"a map", RuleEnvShape, Map()},
		{"one entry", RuleEnvShape, Array(Bytes(body))},
		{"four entries", RuleEnvShape, Array(Bytes(body), Bytes(sig), Bytes(sig), Bytes(sig))},
		{"a signature that is a number", RuleEnvShape, Array(Bytes(body), Uint(1))},
		{"a body that is an array", RuleEnvShape, Array(Bytes(Encode(Array())), Bytes(sig))},
		{"a third entry with no second signer", RuleEnvShape, Array(Bytes(body), Bytes(sig), Bytes(sig))},
		{"a second signer with no third entry", RuleEnvShape, Array(Bytes(Encode(Map(P(1, Uint(TypeMembers)), P(fieldSigner2, Bytes(make([]byte, 32)))))), Bytes(sig))},
		{"a second signature past 8 KiB", RuleEnvSig2, Array(Bytes(Encode(Map(P(1, Uint(TypeMembers)), P(fieldSigner2, Bytes(make([]byte, 32)))))), Bytes(sig), Bytes(make([]byte, MaxSig2+1)))},
	} {
		if _, err := EnvelopeOf(c.v); !errors.Is(err, c.rule) {
			t.Errorf("%s: %v, want %s", c.name, err, c.rule)
		}
	}
	head := Encode(Map(P(1, Uint(typeRecoveryHead)), P(fieldSigner2, Bytes(make([]byte, 32)))))
	if _, err := EnvelopeOf(Array(Bytes(head), Bytes(sig), Bytes(make([]byte, MaxSig2Head)))); err != nil {
		t.Errorf("a recovery head's second signature of 32 KiB: %v", err)
	}
	if _, err := EnvelopeOf(Array(Bytes(head), Bytes(sig), Bytes(make([]byte, MaxSig2Head+1)))); !errors.Is(err, RuleEnvSig2) {
		t.Errorf("a recovery head's second signature past 32 KiB: %v", err)
	}
	if _, err := ParseEnvelope(Encode(Array(Bytes(body), Bytes(sig))), len(body)-1); !errors.Is(err, RuleEnvSize) {
		t.Errorf("a body past the limit: %v", err)
	}

	n := curveN.Bytes()
	half := new(big.Int).Add(halfN, big.NewInt(1)).FillBytes(make([]byte, 32))
	one := big.NewInt(1).FillBytes(make([]byte, 32))
	for _, c := range []struct {
		name string
		rule Rule
		sig  []byte
	}{
		{"63 bytes", RuleSigSize, make([]byte, 63)},
		{"r zero", RuleSigRange, append(make([]byte, 32), one...)},
		{"s zero", RuleSigRange, append(slices.Clone(one), make([]byte, 32)...)},
		{"r the order", RuleSigRange, append(slices.Clone(n), one...)},
		{"s high", RuleSigLowS, append(slices.Clone(one), half...)},
	} {
		if err := CheckSigForm(c.sig); !errors.Is(err, c.rule) {
			t.Errorf("%s: %v, want %s", c.name, err, c.rule)
		}
	}
	key, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	good, err := SignES256(key, LabelCredential, body)
	if err != nil {
		t.Fatal(err)
	}
	if err := VerifyES256(Point(&key.PublicKey), LabelCredential, body, good); err != nil {
		t.Fatalf("a good signature: %v", err)
	}
	if err := VerifyES256(Point(&key.PublicKey), "another label", body, good); !errors.Is(err, RuleSigVerify) {
		t.Errorf("under another label: %v", err)
	}
	compressed := append([]byte{2}, Point(&key.PublicKey)[1:33]...)
	if err := VerifyES256(compressed, LabelCredential, body, good); !errors.Is(err, RuleSigVerify) {
		t.Errorf("by a compressed point: %v", err)
	}
	offCurve := slices.Clone(Point(&key.PublicKey))
	offCurve[64] ^= 1
	if _, err := PublicKey(offCurve); !errors.Is(err, RuleKeysES256) {
		t.Errorf("a point off the curve: %v", err)
	}
}
