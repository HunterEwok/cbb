// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package attest

import (
	"bytes"
	"crypto"
	"crypto/ecdsa"
	"crypto/ed25519"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/x509"
	"crypto/x509/pkix"
	"encoding/asn1"
	"encoding/pem"
	"errors"
	"math/big"
	"testing"
	"time"

	"github.com/google/go-tpm/tpm2"
)

// must returns v, and ends the test on an error.
func must[T any](t *testing.T) func(T, error) T {
	return func(v T, err error) T {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
}

// eccArea is a P-256 key's public area, as a TPM writes one.
func eccArea(k *ecdsa.PublicKey, a tpm2.TPMAObject) tpm2.TPMTPublic {
	point, err := k.Bytes()
	if err != nil {
		panic(err)
	}
	return tpm2.TPMTPublic{
		Type: tpm2.TPMAlgECC, NameAlg: tpm2.TPMAlgSHA256, ObjectAttributes: a,
		Parameters: tpm2.NewTPMUPublicParms(tpm2.TPMAlgECC, &tpm2.TPMSECCParms{
			CurveID: tpm2.TPMECCNistP256, Scheme: tpm2.TPMTECCScheme{Scheme: tpm2.TPMAlgNull},
		}),
		Unique: tpm2.NewTPMUPublicID(tpm2.TPMAlgECC, &tpm2.TPMSECCPoint{
			X: tpm2.TPM2BECCParameter{Buffer: point[1:33]}, Y: tpm2.TPM2BECCParameter{Buffer: point[33:]},
		}),
	}
}

// ekArea is an endorsement key's, which has a cipher for credentials too.
func ekArea(k *ecdsa.PublicKey) tpm2.TPMTPublic {
	p := eccArea(k, ekAttributes)
	p.Parameters = tpm2.ECCEKTemplate.Parameters
	return p
}

// rsaArea is an RSA key's public area.
func rsaArea(k *rsa.PublicKey, a tpm2.TPMAObject) tpm2.TPMTPublic {
	p := tpm2.RSAEKTemplate
	p.ObjectAttributes = a
	p.Unique = tpm2.NewTPMUPublicID(tpm2.TPMAlgRSA, &tpm2.TPM2BPublicKeyRSA{Buffer: k.N.Bytes()})
	return p
}

// broken is a public area whose key does not read.
func broken(p tpm2.TPMTPublic) tpm2.TPMTPublic {
	p.Unique = tpm2.NewTPMUPublicID(tpm2.TPMAlgECC, &tpm2.TPMSECCPoint{
		X: tpm2.TPM2BECCParameter{Buffer: []byte{1}}, Y: tpm2.TPM2BECCParameter{Buffer: []byte{1}},
	})
	return p
}

func area(p tpm2.TPMTPublic) []byte { return tpm2.Marshal(tpm2.New2B(p)) }

var (
	ekAttributes  = tpm2.TPMAObject{FixedTPM: true, FixedParent: true, SensitiveDataOrigin: true, Restricted: true, Decrypt: true}
	akAttributes  = tpm2.TPMAObject{FixedTPM: true, FixedParent: true, SensitiveDataOrigin: true, Restricted: true, SignEncrypt: true}
	keyAttributes = tpm2.TPMAObject{FixedTPM: true, FixedParent: true, SensitiveDataOrigin: true, SignEncrypt: true}
)

// certified is what TPM2_Certify gives for key, with f's change to it.
func certified(t *testing.T, key tpm2.TPMTPublic, challenge []byte, f func(*tpm2.TPMSAttest)) []byte {
	name := must[*tpm2.TPM2BName](t)(tpm2.ObjectName(&key))
	a := tpm2.TPMSAttest{
		Magic: tpm2.TPMGeneratedValue, Type: tpm2.TPMSTAttestCertify, ExtraData: tpm2.TPM2BData{Buffer: challenge},
		Attested: tpm2.NewTPMUAttest(tpm2.TPMSTAttestCertify, &tpm2.TPMSCertifyInfo{Name: *name}),
	}
	if f != nil {
		f(&a)
	}
	return tpm2.Marshal(a)
}

// signedBy is ak's signature of attest as a TPM writes it.
func signedBy(t *testing.T, ak *ecdsa.PrivateKey, attest []byte, hash tpm2.TPMIAlgHash) []byte {
	sum := sha256.Sum256(attest)
	r, s, err := ecdsa.Sign(rand.Reader, ak, sum[:])
	if err != nil {
		t.Fatal(err)
	}
	return tpm2.Marshal(tpm2.TPMTSignature{SigAlg: tpm2.TPMAlgECDSA, Signature: tpm2.NewTPMUSignature(tpm2.TPMAlgECDSA, &tpm2.TPMSSignatureECC{
		Hash: hash, SignatureR: tpm2.TPM2BECCParameter{Buffer: r.Bytes()}, SignatureS: tpm2.TPM2BECCParameter{Buffer: s.Bytes()},
	})})
}

// makersCA is a TPM maker's root and what issues EK certificates under it.
func makersCA(t *testing.T) (*x509.Certificate, func(pub crypto.PublicKey) []byte) {
	key := must[*ecdsa.PrivateKey](t)(ecdsa.GenerateKey(elliptic.P256(), rand.Reader))
	tmpl := &x509.Certificate{
		SerialNumber: big.NewInt(1), Subject: pkix.Name{CommonName: "maker"},
		NotBefore: time.Now().Add(-time.Hour), NotAfter: time.Now().Add(time.Hour),
		IsCA: true, BasicConstraintsValid: true, KeyUsage: x509.KeyUsageCertSign,
	}
	ca := must[*x509.Certificate](t)(x509.ParseCertificate(must[[]byte](t)(x509.CreateCertificate(rand.Reader, tmpl, tmpl, &key.PublicKey, key))))
	dn := must[[]byte](t)(asn1.Marshal(pkix.Name{ExtraNames: []pkix.AttributeTypeAndValue{{Type: oidTPMManufacturer, Value: "id:54455354"}}}.ToRDNSequence()))
	san := must[[]byte](t)(asn1.Marshal([]asn1.RawValue{{Class: asn1.ClassContextSpecific, Tag: 4, IsCompound: true, Bytes: dn}}))
	return ca, func(pub crypto.PublicKey) []byte {
		return must[[]byte](t)(x509.CreateCertificate(rand.Reader, &x509.Certificate{
			SerialNumber: big.NewInt(2), NotBefore: time.Now().Add(-time.Hour), NotAfter: time.Now().Add(time.Hour),
			KeyUsage:        x509.KeyUsageKeyAgreement | x509.KeyUsageKeyEncipherment,
			ExtraExtensions: []pkix.Extension{{Id: oidSubjectAltName, Critical: true, Value: san}},
		}, ca, pub, key))
	}
}

// Evidence that is well formed and signed still fails when one of its parts
// is not what a TPM's TPM2_Certify gives for the member's key.
func TestEvidenceMadeInSoftware(t *testing.T) {
	p256 := func() *ecdsa.PrivateKey {
		return must[*ecdsa.PrivateKey](t)(ecdsa.GenerateKey(elliptic.P256(), rand.Reader))
	}
	ek, ak, key := p256(), p256(), p256()
	rsaKey := must[*rsa.PrivateKey](t)(rsa.GenerateKey(rand.Reader, 2048))
	ca, issue := makersCA(t)
	challenge := bytes.Repeat([]byte{7}, 32)
	policy := TPMPolicy{Roots: []*x509.Certificate{ca}}
	spki := must[[]byte](t)(x509.MarshalPKIXPublicKey(&key.PublicKey))
	keyArea := eccArea(&key.PublicKey, keyAttributes)
	good := func(f func(*tpm2.TPMSAttest)) TPMEvidence {
		at := certified(t, keyArea, challenge, f)
		return TPMEvidence{
			EKCert: issue(&ek.PublicKey), EK: area(ekArea(&ek.PublicKey)), AK: area(eccArea(&ak.PublicKey, akAttributes)),
			Key: area(keyArea), Attest: at, Signature: signedBy(t, ak, at, tpm2.TPMAlgSHA256),
		}
	}
	if _, cred, err := CheckTPM(good(nil), spki, challenge, policy); err != nil || len(cred.Value) != 32 {
		t.Fatalf("the evidence as a TPM gives it: %v", err)
	}
	change := func(f func(*TPMEvidence)) TPMEvidence {
		ev := good(nil)
		f(&ev)
		return ev
	}
	nameless := keyArea
	nameless.NameAlg = tpm2.TPMAlgNull
	for name, ev := range map[string]TPMEvidence{
		"another EK's certificate":  change(func(ev *TPMEvidence) { ev.EKCert = issue(&ak.PublicKey) }),
		"an EK whose key is broken": change(func(ev *TPMEvidence) { ev.EK = area(broken(ekArea(&ek.PublicKey))) }),
		"an AK whose key is broken": change(func(ev *TPMEvidence) { ev.AK = area(broken(eccArea(&ak.PublicKey, akAttributes))) }),
		"a key that is broken":      change(func(ev *TPMEvidence) { ev.Key = area(broken(keyArea)) }),
		"an RSA AK":                 change(func(ev *TPMEvidence) { ev.AK = area(rsaArea(&rsaKey.PublicKey, akAttributes)) }),
		"a key without a name":      change(func(ev *TPMEvidence) { ev.Key = area(nameless) }),
		"a signature with SHA-384":  change(func(ev *TPMEvidence) { ev.Signature = signedBy(t, ak, ev.Attest, tpm2.TPMAlgSHA384) }),
		"signed bytes, no structure": change(func(ev *TPMEvidence) {
			ev.Attest = []byte("none")
			ev.Signature = signedBy(t, ak, ev.Attest, tpm2.TPMAlgSHA256)
		}),
		"not made by a TPM": good(func(a *tpm2.TPMSAttest) { a.Magic++ }),
		"another challenge": good(func(a *tpm2.TPMSAttest) { a.ExtraData.Buffer = []byte{1} }),
		"another name": good(func(a *tpm2.TPMSAttest) {
			a.Attested = tpm2.NewTPMUAttest(tpm2.TPMSTAttestCertify, &tpm2.TPMSCertifyInfo{Name: tpm2.TPM2BName{Buffer: []byte{1}}})
		}),
	} {
		if _, _, err := CheckTPM(ev, spki, challenge, policy); !errors.Is(err, ErrInvalid) {
			t.Errorf("%s: %v, want ErrInvalid", name, err)
		}
	}
	if _, _, err := CheckTPM(good(nil), []byte{0x30, 0}, challenge, policy); !errors.Is(err, ErrInvalid) {
		t.Errorf("a member key that is no SPKI: %v", err)
	}
}

// The EK is the certificate's, also of a maker that marks its RSA key as
// RSAES-OAEP, which x509 leaves unparsed.
func TestSameKey(t *testing.T) {
	k := must[*rsa.PrivateKey](t)(rsa.GenerateKey(rand.Reader, 2048))
	other := must[*rsa.PrivateKey](t)(rsa.GenerateKey(rand.Reader, 2048))
	pub := rsaArea(&k.PublicKey, ekAttributes)
	oaep := func(oid asn1.ObjectIdentifier, key []byte) *x509.Certificate {
		return &x509.Certificate{RawSubjectPublicKeyInfo: must[[]byte](t)(asn1.Marshal(struct {
			Algorithm pkix.AlgorithmIdentifier
			Key       asn1.BitString
		}{pkix.AlgorithmIdentifier{Algorithm: oid}, asn1.BitString{Bytes: key, BitLength: 8 * len(key)}}))}
	}
	pkcs1 := x509.MarshalPKCS1PublicKey(&k.PublicKey)
	_, ed, _ := ed25519.GenerateKey(rand.Reader)
	for name, c := range map[string]struct {
		cert *x509.Certificate
		same bool
	}{
		"RSA":                   {&x509.Certificate{PublicKey: &k.PublicKey}, true},
		"RSAES-OAEP":            {oaep(oidRSAESOAEP, pkcs1), true},
		"another RSA key":       {&x509.Certificate{PublicKey: &other.PublicKey}, false},
		"another OAEP key":      {oaep(oidRSAESOAEP, x509.MarshalPKCS1PublicKey(&other.PublicKey)), false},
		"OAEP without a key":    {oaep(oidRSAESOAEP, []byte{1}), false},
		"an algorithm we skip":  {oaep(asn1.ObjectIdentifier{1, 2, 3}, pkcs1), false},
		"no key at all":         {&x509.Certificate{}, false},
		"a key of another kind": {&x509.Certificate{PublicKey: ed.Public()}, false},
	} {
		if err := sameKey(&pub, c.cert); (err == nil) != c.same {
			t.Errorf("%s: %v, want the same %v", name, err, c.same)
		}
	}
	bad := broken(eccArea(&must[*ecdsa.PrivateKey](t)(ecdsa.GenerateKey(elliptic.P256(), rand.Reader)).PublicKey, ekAttributes))
	if sameKey(&bad, &x509.Certificate{PublicKey: &k.PublicKey}) == nil {
		t.Error("a broken public area is a certificate's key")
	}
}

// A subject alternative name that does not read names no maker.
func TestNamesTPMMaker(t *testing.T) {
	names := func(v ...asn1.RawValue) []byte { return must[[]byte](t)(asn1.Marshal(v)) }
	for name, san := range map[string][]byte{
		"no list":       {1, 2, 3},
		"a DNS name":    names(asn1.RawValue{Class: asn1.ClassContextSpecific, Tag: 2, Bytes: []byte("tpm")}),
		"a broken name": names(asn1.RawValue{Class: asn1.ClassContextSpecific, Tag: 4, IsCompound: true, Bytes: []byte{1}}),
		"empty":         names(),
	} {
		if namesTPMMaker(san) {
			t.Errorf("%s names a TPM's maker", name)
		}
	}
}

// A roots file holds certificates between other blocks, and one that does
// not read makes the whole file unusable.
func TestParseTPMRoots(t *testing.T) {
	ca, _ := makersCA(t)
	other := pem.EncodeToMemory(&pem.Block{Type: "PUBLIC KEY", Bytes: []byte{1}})
	file := append(bytes.Clone(other), pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: ca.Raw})...)
	if roots, err := ParseTPMRoots(file); err != nil || len(roots) != 1 || !roots[0].Equal(ca) {
		t.Errorf("a file with one root: %d, %v", len(roots), err)
	}
	if _, err := ParseTPMRoots(pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: []byte{1}})); err == nil {
		t.Error("a broken root read")
	}
}

// An EK certificate may lead to a maker's intermediate that the roots hold,
// and one with a critical extension nobody knows fails.
func TestEKCertificateChain(t *testing.T) {
	ca, issue := makersCA(t)
	key := must[*ecdsa.PrivateKey](t)(ecdsa.GenerateKey(elliptic.P256(), rand.Reader))
	if _, err := checkEKCert(issue(&key.PublicKey), nil, []*x509.Certificate{}); !errors.Is(err, ErrInvalid) {
		t.Errorf("without roots: %v", err)
	}
	if _, err := checkEKCert([]byte{1}, nil, []*x509.Certificate{ca}); !errors.Is(err, ErrInvalid) {
		t.Errorf("no certificate: %v", err)
	}
	caKey := must[*ecdsa.PrivateKey](t)(ecdsa.GenerateKey(elliptic.P256(), rand.Reader))
	tmpl := &x509.Certificate{
		SerialNumber: big.NewInt(3), Subject: pkix.Name{CommonName: "maker 2"},
		NotBefore: time.Now().Add(-time.Hour), NotAfter: time.Now().Add(time.Hour),
		ExtraExtensions: []pkix.Extension{{Id: asn1.ObjectIdentifier{1, 2, 3, 4}, Critical: true, Value: []byte{5, 0}}},
	}
	strange := must[[]byte](t)(x509.CreateCertificate(rand.Reader, tmpl, tmpl, &caKey.PublicKey, caKey))
	own := must[*x509.Certificate](t)(x509.ParseCertificate(strange))
	if _, err := checkEKCert(strange, nil, []*x509.Certificate{own}); !errors.Is(err, ErrInvalid) {
		t.Errorf("a critical extension nobody knows: %v", err)
	}
}
