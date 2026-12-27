<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Cryptography

For engineers and security reviewers: every cryptographic primitive Connect Beyond Borders uses,
the libraries that provide it in each implementation, and every key type with its size, lifetime,
and storage location. What passes between two devices is sealed by the
[Ciphered Private Bus](bus.md), whose own specification describes it; the forms CBB reads are in
[Protocol](protocol.md). Rationale and architecture are in [Design](design.md); security properties and threat mapping are in
[Threat model](threat-model.md). What release 0.6 uses between devices and on its servers is in its
[own page](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/cryptography.md).

## Rules

- **Standard constructions only**: Connect Beyond Borders uses published, standard algorithms and
  constructions.
- **Post-quantum protection**: the bus's one suite is all post-quantum but for the X25519 half of
  X-Wing; CBB's sealed box is X-Wing, and releases are signed with SLH-DSA-SHA2-128s beside ECDSA
  P-256.
- **One classical signature curve**: NIST P-256 with ECDSA and SHA-256, matching what phone security
  hardware (Secure Enclave, Android Keystore and StrongBox, OP-TEE, HUKS) and TPM 2.0 provide.
- **TLS 1.3 only** (RFC 8446): No earlier TLS version is accepted on any TCP connection.
- **Operating system randomness only**: `crypto/rand` (Go), `getrandom` (Rust),
  `SecRandomCopyBytes` (Apple), and `SecureRandom` (Android/JVM).
- **Keys stay on their device**: Private keys never leave the device that generated them.
  Hardware-backed keys cannot be exported.

## Primitives

| Use | Primitive | Standard | Where |
|---|---|---|---|
| The group and what passes between two devices | Suite `0x0003`: ML-DSA-65 for devices, ML-DSA-87 for the owner of the group, X-Wing, ChaCha20-Poly1305, SHA-256 | FIPS 204, FIPS 203, RFC 8439 | [On the bus](bus.md) |
| Connections to servers and the push platforms | TLS 1.3 with public CA certificates; key exchange `X25519MLKEM768` first, then `X25519`, P-256 or P-384 where the server asks for them; ChaCha20-Poly1305, AES-128-GCM and AES-256-GCM; RSA, P-256 and P-384 verification | RFC 8446, draft-ietf-tls-ecdhe-mlkem | `core/src/tls` |
| Connections between two devices on the local network | TLS 1.3 with the key exchange `X25519MLKEM768` alone and certificates for one connection; who is of the group: HMAC-SHA256 under keys from HKDF-SHA256, bound to the TLS exporter | RFC 8446, RFC 2104, RFC 5869 | [On the bus](bus.md#the-local-secret) |
| Release files (`keys.json`, `release.json`, `stable.json`, `zxnext.json`) | Dual signatures required from both halves of one key: ECDSA P-256 (ASN.1 DER) and SLH-DSA-SHA2-128s (pure, context `cbb release v1`) | FIPS 186-5, FIPS 205, RFC 9909 | [Protocol](protocol.md), section 16 |
| The copy of the group for a device outside | The same HPKE as the bug reports; the associated data are `cbb group copy answer v1` and what the TLS exporter `EXPORTER-cbb-group-copy-v1` gives, so an answer opens on its own connection alone; the key pair is made of the recovery key with HKDF-SHA256 | RFC 9180, RFC 5869, RFC 8446 | `core/src/bus/group_copy.rs` |
| The lock of an admin on the owner key | ChaCha20-Poly1305 twice, under the 32 random bytes of the admin and under a random key that the hardware of the host wraps | RFC 8439 | `engine/src/cpb/locks.rs` |
| Bug reports | HPKE base mode with X-Wing (KEM `0x647a`, 32-byte secret, 1,216-byte public key, 1,120-byte encapsulated key), HKDF-SHA256, ChaCha20-Poly1305, info `cbb seal v1` | RFC 9180, draft-connolly-cfrg-xwing-kem, FIPS 203 | `core/src/seal.rs` |
| The recovery secret on a YubiKey | P-256 ECDH with the card's key, HKDF-SHA256, ChaCha20-Poly1305 | NIST SP 800-56A, RFC 5869, RFC 8439 | [Protocol](protocol.md), section 9 |
| A YubiKey's management key | AES-128/192/256 (firmware 5.7+) or Triple DES (up to 5.6), for the challenge only | NIST SP 800-73 | `member/src/piv/recovery.rs` |
| Secrets sealed by a TPM | Session: P-256 ECDH, KDFe and KDFa with SHA-256, HMAC-SHA-256, AES-128-CFB | TPM 2.0 Library Specification, version 185 | [Keys in the TPM](tpm.md) |
| Secrets sealed by a Mac | Secure Enclave: P-256 ECDH, HKDF-SHA256, AES-256-GCM | NIST SP 800-56A, SP 800-38D | [Protocol](protocol.md), section 17 |
| The key of the group owner's keys on Aurora OS | HMAC-SHA256 under a secret `K` of OP-TEE: `nonce ‖ s ‖ HMAC(K, "cbb owner check" ‖ nonce ‖ s)` with `s = key ⊕ HMAC(K, "cbb owner seal" ‖ nonce)`; the nonce is 32 random bytes, the key too | RFC 2104 | `apps/silica/src/ownerseal.h` |
| Hardware key attestation | Android Key Attestation, TPM 2.0 quotes and credential activation | Android, TCG | [Protocol](protocol.md), section 17 |
| The push platforms | ES256 JWT for APNs, RS256 OAuth assertion for FCM, RFC 8291 P-256 ECDH for UnifiedPush with a VAPID signature (ES256 JWT) | RFC 7515, RFC 8291, RFC 8292 | `member/src/pushd` |
| Copy and file identity, fingerprints | SHA-256 | FIPS 180-4 | [Protocol](protocol.md) |

## Libraries

| Implementation | Libraries |
|---|---|
| `cbb-helper` and release tools (Go) | Go standard library (`crypto/tls`, `crypto/ecdsa`, `crypto/ecdh`, `crypto/hkdf`, `crypto/sha256`, `crypto/hpke`), `github.com/cloudflare/circl` (`sign/slhdsa` for SLH-DSA-SHA2-128s), and `go-tpm` for TPM 2.0 |
| `cbb`, `cbb-bug`, `cbb-digest`, and the phones' core (Rust) | RustCrypto (`p256`, `p384`, `sha2`, `hmac`, `hkdf`, `x25519-dalek`, `chacha20`, `chacha20poly1305`, `aes`, `aes-gcm`, `des`, `rsa`, `crypto-bigint`, `ml-kem`, `ml-dsa` (in the bus, [On the bus](bus.md)), `slh-dsa`, `x509-cert`, `subtle`, `zeroize`), `hpke` (X-Wing KEM in `core/src/seal.rs`), `rustls` with custom RustCrypto provider (`core/src/tls/provider.rs`), copied with a small change (`core/third_party/rustls`), `brotli-decompressor` for certificates, and `member/src/third_party/pcsclite` (plus system PC/SC on macOS and Windows) for YubiKey PIV |
| iPhone kit (`apps/ios/CBBKit`) | `swift-crypto` (CryptoKit on Apple platforms, BoringSSL on Linux), Security framework (Keychain and Secure Enclave), Network.framework, and the Rust core through `ffi/` |
| Android kit (`apps/android/kit`) | `java.security`, `javax.crypto`, Android Keystore (StrongBox/TEE), and the Rust core through `ffi/` (JNA) |
| Aurora OS and Sailfish OS app (`apps/silica`) | OP-TEE via PKCS#11 (`libckteec`) and QCA (`qca-aurora-pkcs11`) on Aurora OS 5, file keys on Aurora OS 4 and Sailfish OS, and the Rust core through `ffi/` |
| HarmonyOS app (`apps/harmony`) | HUKS (Hardware Universal KeyStore) via Node-API (`entry/src/main/cpp/keys.cpp`) and the Rust core through `ffi/` |

Interoperability vectors in `testdata/interop` pin the exact bytes of signed objects and
sealed messages (`seal-go.json`, `seal-rust.json`) across implementations
([Testing](testing.md)). External reference vectors ensure implementations cannot agree on a
shared mistake:

- X-Wing HPKE (KEM `0x647a`) against `draft-ietf-hpke-pq-05` (`testdata/interop/xwing-hpke-pq.json`)
- SLH-DSA-SHA2-128s against NIST vectors (`testdata/interop/nist-slh-dsa-sha2-128s.json`)

## Keys

| Key | Algorithm and size | Generated by | Storage | Lifetime |
|---|---|---|---|---|
| Keys of the group and its devices | ML-DSA-65, ML-DSA-87, X-Wing | The bus | The records of `cbb_core::bus`, or outside behind its `Signer`; no record is on a disk yet ([On the bus](bus.md#not-built)) | The bus's rules |
| Local secret, return secret and return keys | 32 bytes each: the local secret random, the return secret by HKDF-SHA256 of the recovery key, the return keys by HKDF-SHA256 of the return secret | The host | The sealed record `Local` of each device ([On the bus](bus.md#the-local-secret)) | Until a removal or a new owner key; the return keys until another host |
| Owner key | ML-DSA-87 | The host, at the group's creation and at each move to it | The sealed record `Owner` of the host, sealed once more under a key of its own, which the hardware of the host wraps, on a phone after its person confirms ([The owner of a group](bus-owner.md)) | Until the next move, which has another one |
| First confirming key | ML-DSA-87 | The host, at the group's creation | Memory alone; it confirms the owner key of the new group | The creation |
| Recovery key | ML-DSA-87, made from 32 random bytes | The host, at the group's creation | Those bytes on a printed recovery sheet or sealed in a retired PIV slot on a YubiKey; not stored on devices | Until the next move; the person destroys it once another device has the new copy of the group |
| Release root keys | Hybrid ECDSA P-256 + SLH-DSA-SHA2-128s (`root-1`, `root-2`) | Maintainer | Two offline YubiKey 5C NFC devices (PIV slot 82, PIN + touch always; SLH-DSA half encrypted to each YubiKey) | Until replaced in a release |
| Release, status, and channel keys | Hybrid ECDSA P-256 + SLH-DSA-SHA2-128s | Maintainer | YubiKey PIV slot 83 or Mac Secure Enclave (never CI); channel key on `cbb.tools` renews `stable.json` only | Listed in `keys.json`; `keys.json` and `release.json` valid at most 100 days, `stable.json` at most 8 days |
| Bug report robot key | X-Wing (32-byte secret, 1,216-byte public key) | Maintainer (`cbb-bug keygen`) | Secret on the maintainer's host and, encrypted by `systemd-creds`, for the collector on `cbb.tools`; public key in `core/src/bug.rs` (`ROBOT_KEY_B64`) | Until replaced in a release |

For exact lifetimes, see [Limits and lifetimes](reference/limits.md#keys-and-signed-files). For
storage paths by operating system, see [Devices, ports and files](reference/devices.md). For key
levels and hardware attestation, see [Keys and attestation](guide/keys.md) and
[protocol.md](protocol.md), section 17.

## A hello like a browser's

The first message of a TLS connection, the `ClientHello`, goes unencrypted and names what the
client can do. Its list differs from program to program, so a network can tell programs
apart by it. `core/src/tls/hello.rs` makes a client whose hello has the content and the form of
Chrome's on a computer. The connections to a [server with mailboxes](mailbox-client.md#like-a-browser) begin with it. The
hello of every other connection, on the local network too, is rustls's own.

- **One template.** `core/src/tls/hello/chrome.rs` lists the cipher suites and extensions as data.
  What Chrome draws for each connection is drawn for each here too: the order of the extensions, the
  numbers of GREASE (RFC 8701) and the encrypted hello that nobody can read (GREASE ECH, RFC 9849).
- **Named, but not done.** The hello names TLS 1.2 and its cipher suites, signatures with ML-DSA
  and the application settings of HTTP/2, as Chrome's does. A server that picks one of
  them gets an alert and no connection: it is TLS 1.3 or nothing.
- **Allowed answers.** A server may answer the certificate transparency and trust anchors
  extensions, which nobody reads. rustls refuses any other answer that it did not ask for.
- **Compressed certificates.** A server may compress its certificate chain with Brotli. It unpacks to
  the length that the server announced, 64 KiB at most, with 1 MiB of memory for each kind of table.
- **The change to rustls.** rustls makes the random bytes, the session ID and the keys; the layout
  only puts them in place (`core/third_party/rustls/README.md`).

The reference is `core/src/tls/hello/chrome.json`, taken from Chrome by `go run ./tools/clienthello
capture`. Tests compare 200 hellos with it, and `go run ./tools/clienthello compare` says how the
Chrome of this computer differs from it. A new Chrome may send another hello, and a connection has other traits
than its hello, so this makes no promise that a network cannot tell the two apart.

## What is not encrypted

- **Opt-in Roku remote**: Roku's External Control Protocol runs over plain HTTP on the local network and requires explicit `-consent` ([Privacy: who sees what](guide/privacy.md)).

## Changing an algorithm

Introducing a new algorithm requires a new registry value ([protocol.md](protocol.md), section 19), coordinated updates across implementations and
interoperability vectors. For cross-version
upgrade guarantees, see [Versions and compatibility](reference/compatibility.md).
