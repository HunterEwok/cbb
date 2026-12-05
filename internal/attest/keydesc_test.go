// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package attest

import (
	"encoding/asn1"
	"strings"
	"testing"
)

// TestParseKeyDescriptionRefuses reads KeyDescriptions that break the
// schema of Android's key attestation (KeyDescription: attestationVersion
// INTEGER, attestationSecurityLevel ENUMERATED, keyMintVersion INTEGER,
// keyMintSecurityLevel ENUMERATED, attestationChallenge OCTET STRING,
// uniqueId OCTET STRING, softwareEnforced and hardwareEnforced
// AuthorizationList; origin [702] INTEGER, rootOfTrust [704] RootOfTrust).
func TestParseKeyDescriptionRefuses(t *testing.T) {
	m := func(v any) []byte {
		b, err := asn1.Marshal(v)
		if err != nil {
			t.Fatal(err)
		}
		return b
	}
	seq := func(parts ...[]byte) []byte {
		var body []byte
		for _, p := range parts {
			body = append(body, p...)
		}
		return m(asn1.RawValue{Tag: asn1.TagSequence, IsCompound: true, Bytes: body})
	}
	tagged := func(tag int, v []byte) []byte {
		return m(asn1.RawValue{Class: asn1.ClassContextSpecific, Tag: tag, IsCompound: true, Bytes: v})
	}
	level := m(asn1.Enumerated(levelTEE))
	desc := func(attLevel, kmLevel, challenge, hw []byte) []byte {
		return seq(m(300), attLevel, m(300), kmLevel, challenge, m([]byte{}), seq(), hw)
	}
	good := desc(level, level, m([]byte("c")), seq())
	if _, err := parseKeyDescription(good); err != nil {
		t.Fatalf("a valid description: %v", err)
	}
	for _, c := range []struct {
		name, want string
		der        []byte
	}{
		{"an integer", "not a sequence", m(1)},
		{"a sequence and more", "not a sequence", append(good, 0)},
		{"seven fields", "7 fields", seq(m(300), level, m(300), level, m([]byte("c")), m([]byte{}), seq())},
		{"a field cut short", "", seq(m(300), []byte{0x02, 0x05})},
		{"an attestation level that is a string", "attestationSecurityLevel", desc(m("tee"), level, m([]byte("c")), seq())},
		{"a KeyMint level that is a string", "keyMintSecurityLevel", desc(level, m("tee"), m([]byte("c")), seq())},
		{"a challenge that is an integer", "attestationChallenge", desc(level, level, m(1), seq())},
		{"a hardware list that is an integer", "hardwareEnforced is no sequence", desc(level, level, m([]byte("c")), m(1))},
		{"a hardware list cut short", "hardwareEnforced", desc(level, level, m([]byte("c")), seq([]byte{0xa1, 0x05}))},
		{"an origin that is a string", "origin", desc(level, level, m([]byte("c")), seq(tagged(tagOrigin, m("generated"))))},
		{"a negative origin", "origin", desc(level, level, m([]byte("c")), seq(tagged(tagOrigin, m(-1))))},
		{"a root of trust that is an integer", "rootOfTrust", desc(level, level, m([]byte("c")), seq(tagged(tagRootOfTrust, m(1))))},
	} {
		_, err := parseKeyDescription(c.der)
		if err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s: %v, want an error naming %q", c.name, err, c.want)
		}
	}
	// Fields of other classes and tags are passed over.
	other := desc(level, level, m([]byte("c")), seq(m(5), tagged(1, m([]int{2}))))
	if kd, err := parseKeyDescription(other); err != nil || kd.origin != -1 || kd.root != nil {
		t.Errorf("other fields: %+v, %v", kd, err)
	}
}

// TestChallengeRefuses: the salt has 16 bytes and each field fits its
// two-byte length (docs/protocol.md, section 17).
func TestChallengeRefuses(t *testing.T) {
	salt := make([]byte, 16)
	if _, err := Challenge("tag", []byte("key"), salt[:15]); err == nil {
		t.Error("a salt of 15 bytes")
	}
	if _, err := Challenge("tag", make([]byte, 0x10000), salt); err == nil {
		t.Error("a member key of 65536 bytes")
	}
	if _, err := Challenge("tag", make([]byte, 0xffff), salt); err != nil {
		t.Errorf("a member key of 65535 bytes: %v", err)
	}
}
