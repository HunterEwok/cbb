// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package release

import (
	"bytes"
	"crypto"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/sha256"
	"crypto/x509"
	"encoding/asn1"
	"errors"
	"io"
	"math/big"
	"strings"
	"testing"
)

// docs/protocol.md, "Two signatures": each entry of sigs has exactly
// alg, key and sig, alg an integer from 1 to 2^31 - 1, key and sig base64
// in its one form; any other shape refuses the file, and so does sigs
// that is not a list.
func TestEnvelopeShapesRefused(t *testing.T) {
	for name, s := range map[string]string{
		"not an object":       `[1]`,
		"a member twice":      `{"alg":1,"alg":1,"key":"","sig":""}`,
		"a member of another": `{"alg":1,"key":"","sig":"","x":1}`,
		"no sig":              `{"alg":1,"key":""}`,
		"alg 0":               `{"alg":0,"key":"","sig":""}`,
		"alg 2^31":            `{"alg":2147483648,"key":"","sig":""}`,
		"alg a string":        `{"alg":"1","key":"","sig":""}`,
		"key a number":        `{"alg":1,"key":1,"sig":""}`,
		"key not base64":      `{"alg":1,"key":"*","sig":""}`,
		"sig not base64":      `{"alg":1,"key":"","sig":"AA"}`,
		"cut after a name":    `{"alg":`,
		"no closing brace":    `{"alg":1,"key":"","sig":""`,
		"a name not a string": `{1:1}`,
	} {
		var sig Sig
		if err := sig.UnmarshalJSON([]byte(s)); err == nil {
			t.Errorf("%s: %s was read as %+v", name, s, sig)
		}
	}
	var sig Sig
	if err := sig.UnmarshalJSON([]byte(`{"alg":2147483647,"key":"AA==","sig":""}`)); err != nil || sig.Alg != MaxAlg || !bytes.Equal(sig.Key, []byte{0}) {
		t.Errorf("an entry of the highest algorithm: %+v %v", sig, err)
	}

	for name, s := range map[string]string{
		"sigs a number":  `{"body":"","sigs":1}`,
		"sigs a string":  `{"body":"","sigs":"x"}`,
		"sigs an object": `{"body":"","sigs":{}}`,
	} {
		var f File
		if err := f.UnmarshalJSON([]byte(s)); err == nil {
			t.Errorf("%s: %s was read", name, s)
		}
	}
	var f File
	huge := append(append([]byte(`{"body":"`), bytes.Repeat([]byte("A"), MaxFile)...), `","sigs":[]}`...)
	if err := f.UnmarshalJSON(huge); err == nil || !strings.Contains(err.Error(), "too large") {
		t.Errorf("a file over MaxFile: %v", err)
	}
}

// A half verifies only a signature of its own algorithm and form: ES256
// over P-256 with S in the lower half, SLH-DSA of its fixed size.
func TestVerifyHalfRefuses(t *testing.T) {
	body := []byte("body")
	ec, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	spki, err := x509.MarshalPKIXPublicKey(&ec.PublicKey)
	if err != nil {
		t.Fatal(err)
	}
	sig, err := signHalf(AlgES256, ec, body)
	if err != nil {
		t.Fatal(err)
	}
	if !verifyHalf(AlgES256, spki, body, sig) {
		t.Fatal("a good ES256 signature does not verify")
	}
	// The same signature with the other S verifies in ECDSA, not here.
	var rs struct{ R, S *big.Int }
	if _, err := asn1.Unmarshal(sig, &rs); err != nil {
		t.Fatal(err)
	}
	rs.S.Sub(elliptic.P256().Params().N, rs.S)
	high, err := asn1.Marshal(rs)
	if err != nil {
		t.Fatal(err)
	}
	sum := sha256.Sum256(body)
	if !ecdsa.VerifyASN1(&ec.PublicKey, sum[:], high) {
		t.Fatal("the signature with the other S does not verify in ECDSA")
	}
	if verifyHalf(AlgES256, spki, body, high) {
		t.Error("a signature with S in the upper half verifies")
	}
	if low, isLow := lowS(high); isLow || !bytes.Equal(low, sig) {
		t.Error("lowS does not give back the lower S")
	}
	if _, isLow := lowS(append(bytes.Clone(sig), 0)); isLow {
		t.Error("a signature with a byte after it is low")
	}

	p384, err := ecdsa.GenerateKey(elliptic.P384(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	spki384, err := x509.MarshalPKIXPublicKey(&p384.PublicKey)
	if err != nil {
		t.Fatal(err)
	}
	if verifyHalf(AlgES256, spki384, body, sig) {
		t.Error("a P-384 key verifies as ES256")
	}
	if verifyHalf(AlgES256, []byte("no key"), body, sig) {
		t.Error("a key that does not parse verifies")
	}

	s, err := GenerateSigner()
	if err != nil {
		t.Fatal(err)
	}
	pubs, err := s.PublicKeys()
	if err != nil {
		t.Fatal(err)
	}
	pq, err := signHalf(AlgSLHDSA, s[1], body)
	if err != nil {
		t.Fatal(err)
	}
	if !verifyHalf(AlgSLHDSA, pubs[AlgSLHDSA], body, pq) {
		t.Fatal("a good SLH-DSA signature does not verify")
	}
	if verifyHalf(AlgSLHDSA, pubs[AlgSLHDSA], body, pq[1:]) {
		t.Error("an SLH-DSA signature a byte short verifies")
	}
	if verifyHalf(AlgSLHDSA, spki, body, pq) {
		t.Error("an SLH-DSA signature verifies under a P-256 key")
	}
	if verifyHalf(2, spki, body, sig) {
		t.Error("an algorithm this version does not know verifies")
	}
}

// A half whose signature does not verify, or that does not sign, signs
// no file.
func TestSignDataRefusesABrokenHalf(t *testing.T) {
	s, err := GenerateSigner()
	if err != nil {
		t.Fatal(err)
	}
	ec := s[0].(*ecdsa.PrivateKey)
	for name, h := range map[string]crypto.Signer{
		"a wrong signature": badSigner{ec, nil},
		"no signature":      badSigner{ec, errors.New("the key is gone")},
	} {
		if _, err := SignUnchecked([]byte("body"), Signer{h, s[1]}); err == nil {
			t.Errorf("%s: the file was signed", name)
		}
	}
}

// badSigner is a P-256 half that signs other data, or fails.
type badSigner struct {
	k   *ecdsa.PrivateKey
	err error
}

func (b badSigner) Public() crypto.PublicKey { return &b.k.PublicKey }

func (b badSigner) Sign(r io.Reader, _ []byte, opts crypto.SignerOpts) ([]byte, error) {
	if b.err != nil {
		return nil, b.err
	}
	other := sha256.Sum256([]byte("other"))
	return b.k.Sign(r, other[:], opts)
}
