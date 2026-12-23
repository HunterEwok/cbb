<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Signed releases

For maintainers. Root keys and release keys, channel key and automatic renewal, publishing with
release-sign, entry points and server key pins, renewal reminders and key compromise, the status
key, TPM makers' certificates and two signatures.

`tools/release-sign` creates and signs the release metadata files specified in
[Protocol](../protocol.md), section 16, on the maintainer's Mac. Signing keys never enter CI.

## Root keys and release keys

- **Root keys** (one-time setup): generate one P-256 key on each of two YubiKeys kept in separate
  locations, in an unused retired PIV slot (slot `82`, confirmed empty with
  `ykman piv keys info 82`; nothing else on the YubiKey is reset):

  ```sh
  ykman piv keys generate --algorithm ECCP256 --pin-policy ALWAYS --touch-policy ALWAYS 82 root-N.pem
  ykman piv certificates generate --subject "CN=Connect Beyond Borders release signing root N" 82 root-N.pem
  ykman piv keys attest 82 > root-N-attest.pem
  ```

  Export the slot `f9` attestation certificate alongside `root-N-attest.pem` into
  `internal/release/roots/attestation/` (`internal/release/roots/README.md`). Create each root's
  post-quantum half beside it ([Two signatures](#two-signatures)). Commit both halves of `root-1`
  and `root-2` to `internal/release/roots/roots.pem` (read by Go's `internal/release.Roots` and
  Rust's `release::ROOTS_PEM`) and mirror them in `packaging/get.sh` (`release_roots`) and, for
  the P-256 halves, `packaging/windows/get.ps1` (`$releaseRoots`).
- **Release key**: create a P-256 key in the Mac's Secure Enclave requiring Touch ID per signature,
  or in retired PIV slot `83` on a YubiKey:

  ```sh
  swift tools/release-sign/se.swift create ~/.config/cbb-release/release.se
  ```

  Generate its post-quantum half sealed to the same hardware ([Two signatures](#two-signatures)). A
  root key certifies both halves in `keys.json` (valid for 90 days).
- **The `channel` branch**: stores the active `keys.json`, `stable.json`, and `entries.json`
  ([Protocol](../protocol.md), section 16, "Where the files are") because published GitHub releases
  are immutable. `release-sign publish` creates the branch on the first signed release; only
  `release-sign` and `.github/workflows/channel.yml` write to it.

## Channel key and automatic renewal

Generate the channel key once on `cbb.tools`, readable only by root:

```sh
openssl ecparam -name prime256v1 -genkey -noout -out /etc/cbb-channel/channel-key.pem
```

Create its post-quantum half as a systemd encrypted credential and export both public halves to
`channel.pem` ([Two signatures](#two-signatures)), then copy `channel.pem` to your Mac and certify
it once with `release-sign publish -channel cbb.tools=channel.pem` (or `release-sign renew`).

Build `release-sign` for `cbb.tools` with `GOOS=linux GOARCH=amd64 go build ./tools/release-sign`
and install it at `/usr/local/bin/release-sign`. A twice-weekly systemd timer
(`site/deploy/cbb-channel.service` and `site/deploy/cbb-channel.timer`, Monday and Thursday at
05:00 UTC, running as user `cbb-channel` with both key halves passed as systemd credentials) runs:

```sh
/usr/local/bin/release-sign extend \
  -key "file:$CREDENTIALS_DIRECTORY/channel-key.pem+slh:$CREDENTIALS_DIRECTORY/channel-pq.pem" \
  -out /srv/cbb.tools/channel
```

`extend` reads the `channel` branch, verifies it under the pinned roots, re-signs `stable.json`
for **14 days** with the same release and a higher sequence number, re-signs `entries.json` for
**30 days** with the same forwarders and relays if present, and writes them beside `keys.json` at
`https://cbb.tools/channel/`.

The daily `.github/workflows/channel.yml` workflow runs `release-sign take channel`, which commits
the renewed `stable.json` and `entries.json` to the `channel` branch only if they verify under the
pinned roots, advance the sequence number within bounds, and keep the same release, forwarders, and
relays. GitHub holds no signing key and `cbb.tools` holds no GitHub token.

## Publishing with release-sign

Once `release.yml` finishes the draft release and its `docker` job appends the image digest to the
draft notes, run on your Mac with `gh` authenticated:

```sh
release-sign publish -version X.Y.Z [-min-from X.Y.Z]
```

`publish` performs these steps:

1. Verifies that pinned roots are complete (`release.CompleteRoots`).
2. Downloads all draft files and verifies each file's Sigstore build provenance attestation—and the
   Docker image's attestation in `ghcr.io`—against `refs/tags/vX.Y.Z` and
   `.github/workflows/release.yml`.
3. Keeps the `channel` branch's `keys.json` if it has at least 45 days of validity left and already
   certifies the release key and any requested extra keys; otherwise signs a new `keys.json` (valid
   90 days) with a YubiKey root key (PIN and touch).
4. Signs `release.json`, `zxnext.json` (when `cbb-zxnext.tar.gz` is present), and `stable.json`
   (for non-prereleases, valid 14 days) with the release key (Touch ID per file).
5. Verifies all signed files and assets under the pinned roots as a client device would, and that
   `SHA256SUMS` gives every file of `release.json` its sum, as `verify` and `mirror` check later.
6. Refuses draft notes whose install line does not pin `get.sh` by the SHA-256 it signs
   (`packaging/release-notes.sh` writes that line).
7. Uploads `release.json` (and `zxnext.json`) to the draft, prompts for confirmation, compares the
   files GitHub serves (their digests from the API) with those it checked, publishes the release,
   compares them again and deletes the release if they changed, and commits `keys.json` and
   `stable.json` to the `channel` branch.

Useful flags:

- `-no-publish`: stops after uploading `release.json`, leaving the release as a draft.
- `-docker none`: signs a release with no Docker image.
- Manual subcommands for individual steps: `release-sign manifest`, `sign`, `channel`, `keys`, and
  `verify` (see usage comments in `tools/release-sign/main.go`).
- Test drill with throwaway keys in files: `release-sign drill -version X.Y.Z DIR ROOTS.pem`.

## Entry points and server key pins

- **Entry points** ([Protocol](../protocol.md), section 16, "Entry points"): to publish or update
  non-built-in server entry points without a release, check out the `channel` branch on your Mac
  and run:

  ```sh
  release-sign entries -key se:~/.config/cbb-release/release.se -in in.json channel
  ```

  `in.json` lists forwarder VLESS paths and optional relay endpoints:

  ```json
  {
    "forwarders": [
      {
        "name": "cbb.tools:8764",
        "vless": [
          {"transport": "xhttp", "server_name": "cbb.tools", "port": 443, "path": "/banMEJvnYJJap8S"}
        ]
      }
    ],
    "relays": [
      {"name": "cbb.tools:8765", "endpoints": ["relay.cbb.tools:8765"]}
    ]
  }
  ```

  Omitting `endpoints` defaults a relay to its `name`. `entries` signs `entries.json` valid for
  30 days (`-days`, maximum 100), verifies it under the pinned roots, and writes it to `channel`;
  commit and push the file. `release-sign extend` on `cbb.tools` renews it automatically, `take`
  accepts renewals only when both forwarders and relays match, `due` warns when expiry approaches,
  and `mirror` serves the newest verified copy.
- **Push service key**: the push service of release 0.6, `cbb-push`, has no built-in pin, so groups reach it only after `keys.json`
  lists its public key. On `cbb.tools`, `cbb-push` creates `/var/lib/private/cbb-push/push.pem` on
  first start (preserve this file). Extract its public key and certify it on your Mac:

  ```sh
  # On cbb.tools:
  sudo openssl pkey -in /var/lib/private/cbb-push/push.pem -pubout -out push-pub.pem

  # On the Mac:
  release-sign renew -push cbb.tools:8767=push-pub.pem
  ```

- **Rotating a forwarder, relay, or push service key** without a release:
  1. Generate the new server key beside the active key on `cbb.tools` and export its public key
     (`openssl pkey -in relay.pem -pubout -out relay-2.pem`; OpenSSL skips the WireGuard block of
     a relay key file).
  2. Add the new pin alongside the old pin on your Mac:
     `release-sign renew -relay cbb.tools:8765=relay-2.pem` (or `-forwarder cbb.tools:8764=...` or
     `-push cbb.tools:8767=...`).
  3. Wait for `dl.cbb.tools` and the `channel` branch to serve the new `keys.json` and allow a few
     days for devices to fetch it.
  4. Switch the server to the new key file and restart the service.
  5. After a few more days, remove the old pin with `release-sign renew -drop <old-pin>`.
     `keys.json` holds at most 64 key entries (`maxKeys` in `internal/release/release.go`), so drop
     retired keys before adding more.

## Renewal reminders and key compromise

- **Renewal reminders**: `.github/workflows/channel.yml` runs `release-sign due channel` daily and
  opens the issue **Release channel: renewal due** when:
  - `keys.json` expires within **21 days** (run `release-sign renew -new-keys` on your Mac with a
    YubiKey);
  - `stable.json` expires within **5 days** (check `cbb-channel.timer` on `cbb.tools`, or run
    `release-sign renew` on your Mac);
  - `entries.json` expires within **10 days** (check `cbb-channel.timer` on `cbb.tools`, or run
    `release-sign entries` on your Mac).
- **Lost or stolen Mac**: sign a new `keys.json` with a YubiKey root key certifying a new release
  key and dropping the old one (`-drop NAME`).
- **Lost YubiKey**: sign with the second YubiKey root key and pin a replacement second root in the
  next release.
- **Compromised channel key**: generate a new key on `cbb.tools`, copy its public PEM to your Mac,
  and run `release-sign renew -drop cbb.tools -channel cbb.tools-2=channel.pem`.

## The status key

`cbb-attest.service` on `cbb.tools` mirrors Google's Android key-attestation revocation list as
`attest-status.json` ([Protocol](../protocol.md), section 17, "Revoked attestations"). The status
key signs only `attest-status.json`, limiting compromise impact to serving a stale revocation list
until the key is dropped from `keys.json`.

Generate the key in `/etc/cbb-attest/`, readable only by root, with its post-quantum half stored as
a systemd encrypted credential:

```sh
openssl ecparam -name prime256v1 -genkey -noout -out /etc/cbb-attest/status-key.pem
release-sign pq-new -key file:/etc/cbb-attest/status-key.pem -out - -public /etc/cbb-attest/status.pem | \
  systemd-creds encrypt --name=status-pq.pem - /etc/cbb-attest/status-pq.cred
```

Certify both halves in `keys.json` with `-status mirror=status.pem`. A daily systemd timer
(`site/deploy/cbb-attest.service` and `site/deploy/cbb-attest.timer`, 04:00 UTC, running as user
`cbb-attest`) runs `/usr/local/bin/attest-status` into `/srv/cbb.tools/attest`, which signs the
list again on every daily run for 8 days, and copies `keys.json` beside it from `/srv/cbb.tools/channel`. Google removes
serial numbers from its list from time to time: `attest-status` follows it and logs the removed
ones. If more than half of the last list is gone, it stops; verify Google's list and run
`attest-status` once with `-allow-drop`.

## TPM makers' certificates

`internal/attest/tpmroots/roots.pem` lists the root and intermediate CA certificates trusted for
TPM endorsement key (EK) attestation ([Protocol](../protocol.md), section 17, "TPM evidence").
Before each release:

1. Download Microsoft's `TrustedTpm.cab` (URL in `internal/attest/tpmroots/README.md`).
2. Verify its Authenticode signature.
3. Extract the root and intermediate certificates as PEM into `internal/attest/tpmroots/roots.pem`.
4. Review the diff for added or removed manufacturers and record the source date in
   `internal/attest/tpmroots/README.md`.

## Two signatures

Every release signing key has an ECDSA P-256 half and an SLH-DSA-SHA2-128s half, and every signed
release file carries signatures from both ([Protocol](../protocol.md), section 16, "Two
signatures"). Devices accept a file only when both signatures verify under the two halves of the
same named key.

Because YubiKeys and the Mac Secure Enclave do not support SLH-DSA, each hardware key's
post-quantum half is sealed in two layers (`tools/release-sign/seal.go`):

1. Symmetric encryption under the maintainer's passphrase (`scrypt` + `XChaCha20-Poly1305`), which
   protects a copied file even against an adversary who breaks P-256.
2. `age` encryption to a P-256 key stored in the same hardware (a second retired PIV slot on the
   YubiKey, or the Mac Secure Enclave), which requires the hardware for every decryption.

Keep the encrypted files only on the Mac's encrypted disk and encrypted backup image—never in a
repository, message, or unencrypted cloud folder. `release-sign` prompts for the passphrase once
per run on `/dev/tty` (never via flag or environment variable, never logged), decrypts the
post-quantum half for each signature, and clears it from memory immediately afterward. The hardware
prompts twice per signed file: once for the P-256 signature and once to unwrap the post-quantum
half.

Every pinned root in `internal/release/roots/roots.pem` carries both halves (`root-1` and `root-2`).
Three checks enforce completeness: `release-sign publish` checks `release.CompleteRoots`,
`release.yml`'s `roots` job runs `TestPinnedRootsComplete` before building, and `publish` verifies
every signed output under the pinned roots.

Every signing key in `keys.json` pairs one P-256 half and one SLH-DSA half under one `(name, use)`.
Readers reject duplicate algorithms under the same `(name, use)` (except server TLS pins for
forwarders, relays, and push services). `release-sign` refuses reusing an existing key name, and
`-drop` with either half's pin drops both halves of a signing key.

### Hardware post-quantum halves (Mac)

1. Install tools on the Mac:

   ```sh
   brew install age age-plugin-yubikey age-plugin-se
   ```

2. Choose one strong passphrase shared across all hardware halves (at least 5 random words, 24
   characters, and 10 distinct characters; `pq-new` enforces length, word count, and character
   diversity). The first `pq-new` run prompts twice and writes `passphrase.check` in
   `~/.config/cbb-release/pq` (`CBB_RELEASE_PQ_DIR`) so later runs catch typos before touching the
   hardware. Store the passphrase in a password manager and on paper with your offline backup:
   `passphrase.check` is not hardware-wrapped (allowing offline scrypt guesses at ~1 s each), and
   losing the passphrase makes every hardware post-quantum half unrecoverable. If `passphrase.check`
   is missing beside existing `.age` files, restore it from backup before running `release-sign`.
3. Create an `age` key in an empty retired PIV slot on each YubiKey (for example slot 3 = PIV `84`,
   leaving `82` and `83` untouched):

   ```sh
   age-plugin-yubikey --generate --slot 3 --pin-policy always --touch-policy always > yubikey-K.identity
   ```

   Note the printed recipient (`age1yubikey1...`). The identity file points to the YubiKey and holds
   no secret key material.
4. Create the Mac Secure Enclave `age` key once:

   ```sh
   age-plugin-se keygen --access-control any-biometry -o release-se.identity
   ```

   Note the printed recipient (`age1se1...`).
5. Generate and verify each hardware key's post-quantum half (`piv:82` for a root, `piv:83` for a
   YubiKey release key, or `se:~/.config/cbb-release/release.se` for the Mac release key):

   ```sh
   release-sign pq-new -key piv:82 -to age1yubikey1... -identity yubikey-K.identity -name root-K -public root-K-public.pem
   release-sign pq-check -key piv:82 -public root-K-public.pem
   ```

   `pq-new` stores `HASH.age`, `HASH.identity`, and `HASH.pub` in `~/.config/cbb-release/pq` and
   test-decrypts the half once. `pq-check` signs a test body with both halves and prints
   `both halves sign, and the signatures check out under root-K-public.pem`.
6. Back up `~/.config/cbb-release/pq`, the `.identity` files, and the `.pub`/public PEM files in an
   AES-256 encrypted disk image (`pq-keys.dmg`) with an off-site copy. A lost YubiKey permanently
   loses its sealed halves; replace it by signing a new `keys.json` with the remaining root and
   pinning a new second root in the next release.

### Server post-quantum halves (`cbb.tools`)

Server keys (the channel key and status key) have no interactive passphrase; systemd encrypts their
post-quantum halves to the server host key with `systemd-creds`:

```sh
release-sign pq-new -key file:/etc/cbb-channel/channel-key.pem -out - -public /etc/cbb-channel/channel.pem | \
  systemd-creds encrypt --name=channel-pq.pem - /etc/cbb-channel/channel-pq.cred
```

(`-out -` writes only into a pipe; `-out FILE` creates a mode-`0600` file.) Verify the pair as the
systemd unit reads it (never via a pipe, because `pq-check` opens the half twice):

```sh
systemd-run --pipe --wait \
  -p LoadCredential=channel-key.pem:/etc/cbb-channel/channel-key.pem \
  -p LoadCredentialEncrypted=channel-pq.pem:/etc/cbb-channel/channel-pq.cred \
  /bin/sh -c 'exec release-sign pq-check -key "file:$CREDENTIALS_DIRECTORY/channel-key.pem+slh:$CREDENTIALS_DIRECTORY/channel-pq.pem" -public /etc/cbb-channel/channel.pem'
```

Install `site/deploy/cbb-channel.service`, `site/deploy/cbb-attest.service`, and their `.timer`
units in `/etc/systemd/system/` and run `systemctl daemon-reload`. Verify encrypted credential
loading with `systemctl cat cbb-attest.service | grep LoadCredentialEncrypted`, and confirm hybrid
signatures on served JSON with `jq -c '[.sigs[].alg]'` (expected output: `[1,4]`).
