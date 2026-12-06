<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Signing for Aurora OS

For maintainers. Signing for Aurora OS.

Aurora OS installs an RPM only when signed with an Open Mobile Platform developer certificate
(profile `regular`, `CN=hunterewok`, GOST R 34.10-2012 key). Updates require the same certificate,
and uninstalling removes the app's OP-TEE key, so every build installed on a phone uses this
certificate.

CI's `Aurora app` jobs build unsigned RPMs. Each release builds the signed RPMs for RuStore and
publishes them (the `aurora` job; a rehearsal builds them unsigned). To build signed RPMs between
releases, run [`.github/workflows/aurora.yml`](../../.github/workflows/aurora.yml) manually from
`main` (**Actions → aurora → Run workflow**); the **aurora** environment admits only `main` and
release tags, so a run from another branch gets no key and fails. A branch's RPM can still be signed
on the maintainer's Mac.

Upload the three secrets from `ci-keys.dmg` on the maintainer's Mac:

```sh
base64 -i hunterewok_key.pem | gh secret set CBB_AURORA_KEY_BASE64 -R HunterEwok/cbb --env aurora
base64 -i hunterewok_cert.pem | gh secret set CBB_AURORA_CERT_BASE64 -R HunterEwok/cbb --env aurora
gh secret set CBB_AURORA_KEY_PASSWORD -R HunterEwok/cbb --env aurora
```

The signing job logs the SHA-256 of the certificate it signs with ("developer certificate:
sha256 …"); it matches `shasum -a 256 hunterewok_cert.pem` of the maintainer's copy when the
secrets hold the right certificate.

`apps/silica/ci.sh` signs the RPMs inside the Platform SDK using `rpmsign-external` (passing the
passphrase via `KEY_PASSPHRASE`); the workflow names them for RuStore's two fields and uploads them
as workflow artifacts: `cbb-rustore-aurora-X.Y.Z-32bit.rpm` (armv7hl) and
`cbb-rustore-aurora-X.Y.Z-64bit.rpm` (aarch64). A phone installs the same files.
